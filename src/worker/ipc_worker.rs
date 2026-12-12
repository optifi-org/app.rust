// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio::time::{interval, sleep, Duration, Instant, MissedTickBehavior};

use crate::config::constants::{IPC_CMD_CONNECT_WIFI, IPC_RECONNECT_DELAY_SECS, UI_BATCH_INTERVAL_MS};
use crate::ipc::create_platform_bridge;
use crate::ipc::protocol::parse_ipc_line;
use crate::state::dashboard_state::DashboardState;
use crate::worker::visibility::{hyprland_socket_path, query_hyprland_window_visible};

const HYPR_VISIBILITY_POLL_MS: u64 = 200;

pub(crate) fn format_sent_ipc_log(cmd: &str) -> String {
    let trimmed = cmd.trim();
    if trimmed.starts_with(IPC_CMD_CONNECT_WIFI) {
        return format!("IPC: Sent '{}'", IPC_CMD_CONNECT_WIFI);
    }
    format!("IPC: Sent '{}'", trimmed)
}

pub(crate) fn compute_should_repaint(
    focused: bool,
    minimized: bool,
    is_wayland: bool,
    compositor_visible: Option<bool>,
) -> bool {
    if minimized {
        return false;
    }
    if focused || !is_wayland {
        return true;
    }
    compositor_visible.unwrap_or(false)
}

fn trigger_repaint_now(ctx_slot: &Arc<Mutex<Option<egui::Context>>>) {
    if let Ok(guard) = ctx_slot.lock() {
        if let Some(ctx) = guard.as_ref() {
            ctx.request_repaint();
        }
    }
}

struct RepaintPolicy {
    hypr_sock: Option<PathBuf>,
    my_pid: u32,
    is_wayland: bool,
    was_focused: bool,
    cached_visible: Option<bool>,
    last_probe: Instant,
}

impl RepaintPolicy {
    fn new(is_wayland: bool) -> Self {
        Self {
            hypr_sock: hyprland_socket_path(),
            my_pid: std::process::id(),
            is_wayland,
            was_focused: true,
            cached_visible: None,
            last_probe: Instant::now() - Duration::from_millis(HYPR_VISIBILITY_POLL_MS),
        }
    }

    async fn should_repaint(&mut self, focused: bool, minimized: bool) -> bool {
        if minimized {
            self.was_focused = focused;
            return false;
        }
        if focused || !self.is_wayland {
            self.was_focused = focused;
            self.cached_visible = Some(true);
            return true;
        }

        let focus_just_lost = self.was_focused && !focused;
        self.was_focused = false;

        if let Some(sock) = self.hypr_sock.as_deref() {
            if focus_just_lost || self.last_probe.elapsed() >= Duration::from_millis(HYPR_VISIBILITY_POLL_MS) {
                if let Some(vis) = query_hyprland_window_visible(sock, self.my_pid).await {
                    self.cached_visible = Some(vis);
                }
                self.last_probe = Instant::now();
            }
        }

        compute_should_repaint(focused, minimized, self.is_wayland, self.cached_visible)
    }
}

async fn maybe_request_repaint(
    policy: &mut RepaintPolicy,
    ctx_slot: &Arc<Mutex<Option<egui::Context>>>,
    window_focused: &AtomicBool,
    window_minimized: &AtomicBool,
) {
    if policy
        .should_repaint(
            window_focused.load(Ordering::Relaxed),
            window_minimized.load(Ordering::Relaxed),
        )
        .await
    {
        trigger_repaint_now(ctx_slot);
    }
}

pub async fn run_ipc_worker(
    state: Arc<Mutex<DashboardState>>,
    mut cmd_rx: mpsc::UnboundedReceiver<String>,
    ctx_slot: Arc<Mutex<Option<egui::Context>>>,
    window_focused: Arc<AtomicBool>,
    window_minimized: Arc<AtomicBool>,
    is_wayland: bool,
) {
    eprintln!("[IPC] Worker loop started.");
    let mut bridge = create_platform_bridge();
    let mut batch_tick = interval(Duration::from_millis(UI_BATCH_INTERVAL_MS));
    batch_tick.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut repaint_policy = RepaintPolicy::new(is_wayland);

    loop {
        if !bridge.is_connected() {
            match bridge.connect().await {
                Ok(()) => {
                    eprintln!("[IPC] Connected to OptiFi Core Engine.");
                    if let Ok(mut s) = state.lock() {
                        s.set_connected(true);
                    }
                    maybe_request_repaint(&mut repaint_policy, &ctx_slot, &window_focused, &window_minimized).await;
                }
                Err(err) => {
                    eprintln!(
                        "[IPC] Connection failed: {}. Retrying in {}s...",
                        err, IPC_RECONNECT_DELAY_SECS
                    );
                    if let Ok(mut s) = state.lock() {
                        s.set_connected(false);
                    }
                    maybe_request_repaint(&mut repaint_policy, &ctx_slot, &window_focused, &window_minimized).await;

                    let reconnect_sleep = sleep(Duration::from_secs(IPC_RECONNECT_DELAY_SECS));
                    tokio::pin!(reconnect_sleep);
                    loop {
                        tokio::select! {
                            _ = &mut reconnect_sleep => break,
                            _ = batch_tick.tick() => {
                                if let Ok(mut s) = state.lock() {
                                    s.flush_20hz_batch();
                                }
                                maybe_request_repaint(&mut repaint_policy, &ctx_slot, &window_focused, &window_minimized).await;
                            }
                            maybe_cmd = cmd_rx.recv() => {
                                if maybe_cmd.is_none() {
                                    return;
                                }
                                if let Ok(mut s) = state.lock() {
                                    s.push_log("ERROR: Engine offline; command dropped".to_string());
                                }
                                maybe_request_repaint(&mut repaint_policy, &ctx_slot, &window_focused, &window_minimized).await;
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
                        maybe_request_repaint(&mut repaint_policy, &ctx_slot, &window_focused, &window_minimized).await;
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
                            maybe_request_repaint(&mut repaint_policy, &ctx_slot, &window_focused, &window_minimized).await;
                        } else if let Ok(mut s) = state.lock() {
                            s.push_log(format_sent_ipc_log(&cmd));
                        }
                    }
                    None => return,
                }
            }
            _ = batch_tick.tick() => {
                if let Ok(mut s) = state.lock() {
                    s.flush_20hz_batch();
                }
                maybe_request_repaint(&mut repaint_policy, &ctx_slot, &window_focused, &window_minimized).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{compute_should_repaint, format_sent_ipc_log};

    #[test]
    fn redacts_connect_wifi_credentials_in_ui_log() {
        assert_eq!(
            format_sent_ipc_log("CONNECT_WIFI|486f6d65|736563726574\n"),
            "IPC: Sent 'CONNECT_WIFI'"
        );
        assert_eq!(
            format_sent_ipc_log("SET_PERFORMANCE"),
            "IPC: Sent 'SET_PERFORMANCE'"
        );
    }

    #[test]
    fn keeps_updating_side_by_side_when_visible_and_pauses_in_background() {
        // Active & focused on Wayland
        assert!(compute_should_repaint(true, false, true, Some(false)));
        // Unfocused side-by-side on same workspace (visible = true) -> keeps live 20Hz!
        assert!(compute_should_repaint(false, false, true, Some(true)));
        // Unfocused in background workspace or fullscreen occluded (visible = false) -> pauses!
        assert!(!compute_should_repaint(false, false, true, Some(false)));
        // Unfocused on non-Hyprland Wayland without visibility probe -> pauses safely
        assert!(!compute_should_repaint(false, false, true, None));
        // Minimized -> always pauses
        assert!(!compute_should_repaint(true, true, true, Some(true)));
        assert!(!compute_should_repaint(true, true, false, None));
        // X11 / Windows unfocused -> keeps live
        assert!(compute_should_repaint(false, false, false, None));
    }
}
