// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio::time::{interval, sleep, Duration, MissedTickBehavior};

use crate::config::constants::{IPC_RECONNECT_DELAY_SECS, UI_BATCH_INTERVAL_MS};
use crate::ipc::create_platform_bridge;
use crate::ipc::protocol::parse_ipc_line;
use crate::state::dashboard_state::DashboardState;

pub async fn run_ipc_worker(
    state: Arc<Mutex<DashboardState>>,
    mut cmd_rx: mpsc::UnboundedReceiver<String>,
    ctx: egui::Context,
) {
    let mut bridge = create_platform_bridge();
    let mut batch_tick = interval(Duration::from_millis(UI_BATCH_INTERVAL_MS));
    batch_tick.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        if !bridge.is_connected() {
            match bridge.connect().await {
                Ok(()) => {
                    if let Ok(mut s) = state.lock() {
                        s.set_connected(true);
                    }
                    ctx.request_repaint();
                }
                Err(err) => {
                    eprintln!(
                        "[IPC] Connection failed: {}. Retrying in {}s...",
                        err, IPC_RECONNECT_DELAY_SECS
                    );
                    if let Ok(mut s) = state.lock() {
                        s.set_connected(false);
                    }
                    ctx.request_repaint();

                    // Drain stale commands and keep 20Hz flush ticking while disconnected.
                    let reconnect_sleep = sleep(Duration::from_secs(IPC_RECONNECT_DELAY_SECS));
                    tokio::pin!(reconnect_sleep);
                    loop {
                        tokio::select! {
                            _ = &mut reconnect_sleep => break,
                            _ = batch_tick.tick() => {
                                if let Ok(mut s) = state.lock() {
                                    s.flush_20hz_batch();
                                }
                                ctx.request_repaint();
                            }
                            maybe_cmd = cmd_rx.recv() => {
                                if maybe_cmd.is_none() {
                                    return;
                                }
                                if let Ok(mut s) = state.lock() {
                                    s.push_log("ERROR: Engine offline; command dropped".to_string());
                                }
                                ctx.request_repaint();
                            }
                        }
                    }
                    continue;
                }
            }
        }

        tokio::select! {
            read_res = bridge.read_line() => {
                match read_res {
                    Ok(line) => {
                        if let Some(event) = parse_ipc_line(&line) {
                            if let Ok(mut s) = state.lock() {
                                s.apply_ipc_event(event);
                            }
                        }
                    }
                    Err(err) => {
                        eprintln!("[IPC] Read error: {}. Resetting link...", err);
                        bridge.disconnect();
                        if let Ok(mut s) = state.lock() {
                            s.set_connected(false);
                        }
                        ctx.request_repaint();
                    }
                }
            }
            maybe_cmd = cmd_rx.recv() => {
                match maybe_cmd {
                    Some(cmd) => {
                        if let Err(err) = bridge.write_command(&cmd).await {
                            eprintln!("[IPC] Write error: {}", err);
                            if let Ok(mut s) = state.lock() {
                                s.set_connected(false);
                                s.push_log("ERROR: Failed to send command".to_string());
                            }
                            ctx.request_repaint();
                        } else if let Ok(mut s) = state.lock() {
                            s.push_log(format!("IPC: Sent '{}'", cmd.trim()));
                        }
                    }
                    None => return,
                }
            }
            _ = batch_tick.tick() => {
                if let Ok(mut s) = state.lock() {
                    s.flush_20hz_batch();
                }
                ctx.request_repaint();
            }
        }
    }
}
