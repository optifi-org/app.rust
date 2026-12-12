// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio::time::{interval, sleep, Duration, MissedTickBehavior};

use crate::config::constants::{IPC_RECONNECT_DELAY_SECS, UI_BATCH_INTERVAL_MS};
use crate::ipc::create_platform_bridge;
use crate::ipc::protocol::parse_ipc_line;
use crate::state::dashboard_state::DashboardState;

pub(crate) fn should_request_repaint(ui_active: &AtomicBool) -> bool {
    ui_active.load(Ordering::Relaxed)
}

fn request_ui_repaint(ctx_slot: &Arc<Mutex<Option<egui::Context>>>, ui_active: &AtomicBool) {
    if !should_request_repaint(ui_active) {
        return;
    }
    if let Ok(guard) = ctx_slot.lock() {
        if let Some(ctx) = guard.as_ref() {
            ctx.request_repaint();
        }
    }
}

pub async fn run_ipc_worker(
    state: Arc<Mutex<DashboardState>>,
    mut cmd_rx: mpsc::UnboundedReceiver<String>,
    ctx_slot: Arc<Mutex<Option<egui::Context>>>,
    ui_active: Arc<AtomicBool>,
) {
    eprintln!("[IPC] Worker loop started.");
    let mut bridge = create_platform_bridge();
    let mut batch_tick = interval(Duration::from_millis(UI_BATCH_INTERVAL_MS));
    batch_tick.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        if !bridge.is_connected() {
            match bridge.connect().await {
                Ok(()) => {
                    eprintln!("[IPC] Connected to OptiFi Core Engine.");
                    if let Ok(mut s) = state.lock() {
                        s.set_connected(true);
                    }
                    request_ui_repaint(&ctx_slot, &ui_active);
                }
                Err(err) => {
                    eprintln!(
                        "[IPC] Connection failed: {}. Retrying in {}s...",
                        err, IPC_RECONNECT_DELAY_SECS
                    );
                    if let Ok(mut s) = state.lock() {
                        s.set_connected(false);
                    }
                    request_ui_repaint(&ctx_slot, &ui_active);

                    let reconnect_sleep = sleep(Duration::from_secs(IPC_RECONNECT_DELAY_SECS));
                    tokio::pin!(reconnect_sleep);
                    loop {
                        tokio::select! {
                            _ = &mut reconnect_sleep => break,
                            _ = batch_tick.tick() => {
                                if let Ok(mut s) = state.lock() {
                                    s.flush_20hz_batch();
                                }
                                request_ui_repaint(&ctx_slot, &ui_active);
                            }
                            maybe_cmd = cmd_rx.recv() => {
                                if maybe_cmd.is_none() {
                                    return;
                                }
                                if let Ok(mut s) = state.lock() {
                                    s.push_log("ERROR: Engine offline; command dropped".to_string());
                                }
                                request_ui_repaint(&ctx_slot, &ui_active);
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
                        request_ui_repaint(&ctx_slot, &ui_active);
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
                            request_ui_repaint(&ctx_slot, &ui_active);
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
                request_ui_repaint(&ctx_slot, &ui_active);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppresses_background_repaint_when_inactive() {
        let active = AtomicBool::new(true);
        assert!(should_request_repaint(&active));

        active.store(false, Ordering::Relaxed);
        assert!(!should_request_repaint(&active));
    }
}
