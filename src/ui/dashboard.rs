// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

use eframe::egui::{self, Button, CursorIcon, RichText};

use crate::config::constants::{IPC_CMD_SCAN_WIFI, MAX_USB_CREDITS};
use crate::ipc::protocol::{
    format_connect_wifi_command, format_forget_wifi_command, format_set_trace_command,
    format_shutdown_bridge_command, DriverPreset,
};
use crate::state::dashboard_state::DashboardState;
use crate::ui::theme::{
    apply_cyber_theme, ACCENT_AMBER, ACCENT_CYAN, ACCENT_EMERALD, ACCENT_RED, ACCENT_VIOLET,
    BG_CARD, BG_CARD_HOVER, BG_CONSOLE, BG_PRIMARY, BORDER_CYAN, BORDER_RED, BORDER_SUBTLE,
    TEXT_MUTED, TEXT_PRIMARY,
};
use crate::ui::widgets::{
    arc_gauge, esp_resources_panel, format_bytes, format_latency, latency_plot,
    packet_details_panel, preset_card, split_row, stat_tile, status_badge, status_panel,
};
use crate::worker::service_ctl::{
    probe_host_bridge_status, spawn_delete_service, spawn_restore_host_network,
    spawn_start_service, HostBridgeStatus,
};

pub struct OptiFiApp {
    state: Arc<Mutex<DashboardState>>,
    cmd_tx: mpsc::UnboundedSender<String>,
    window_focused: Arc<AtomicBool>,
    window_minimized: Arc<AtomicBool>,
    show_event_log: bool,
    show_packet_trace: bool,
    show_esp_details: bool,
    wifi_ssid_input: String,
    wifi_pass_input: String,
    wifi_selected_open: bool,
    show_wifi_pass: bool,
    host_status: HostBridgeStatus,
    probe_after: Instant,
    confirm_delete_service: bool,
}

impl OptiFiApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: Arc<Mutex<DashboardState>>,
        cmd_tx: mpsc::UnboundedSender<String>,
        window_focused: Arc<AtomicBool>,
        window_minimized: Arc<AtomicBool>,
    ) -> Self {
        apply_cyber_theme(&cc.egui_ctx);
        Self {
            state,
            cmd_tx,
            window_focused,
            window_minimized,
            show_event_log: false,
            show_packet_trace: false,
            show_esp_details: false,
            wifi_ssid_input: String::new(),
            wifi_pass_input: String::new(),
            wifi_selected_open: false,
            show_wifi_pass: false,
            host_status: probe_host_bridge_status(),
            probe_after: Instant::now() + Duration::from_secs(2),
            confirm_delete_service: false,
        }
    }

    fn select_preset(&self, preset: DriverPreset) {
        if let Ok(mut s) = self.state.lock() {
            s.current_preset = preset;
            s.push_log(format!("PRESET: Selected {}", preset.label()));
        }
        let _ = self.cmd_tx.send(preset.to_ipc_command().to_string());
    }

    fn trigger_wifi_scan(&self) {
        if let Ok(mut s) = self.state.lock() {
            s.is_scanning = true;
            s.push_log("WIFI: Scanning nearby 2.4GHz networks...".to_string());
        }
        let _ = self.cmd_tx.send(IPC_CMD_SCAN_WIFI.to_string());
    }

    fn connect_wifi(&mut self) {
        let ssid = self.wifi_ssid_input.trim().to_string();
        if ssid.is_empty() {
            if let Ok(mut s) = self.state.lock() {
                s.push_log("WIFI ERROR: Enter or select a network SSID first".to_string());
            }
            return;
        }
        let pass = if self.wifi_selected_open && self.wifi_pass_input.is_empty() {
            String::new()
        } else {
            self.wifi_pass_input.clone()
        };
        if let Ok(mut s) = self.state.lock() {
            s.push_log(format!("WIFI: Saving to NVS & connecting '{}'...", ssid));
        }
        let _ = self.cmd_tx.send(format_connect_wifi_command(&ssid, &pass));
        self.wifi_pass_input.clear();
    }

    fn forget_wifi(&self) {
        if let Ok(mut s) = self.state.lock() {
            s.push_log("WIFI: Clearing saved NVS credentials...".to_string());
        }
        let _ = self.cmd_tx.send(format_forget_wifi_command().to_string());
    }

    fn toggle_packet_trace(&mut self) {
        self.show_packet_trace = !self.show_packet_trace;
        if let Ok(mut s) = self.state.lock() {
            s.push_log(format!(
                "DIAG: On-demand packet trace -> {}",
                if self.show_packet_trace { "ON" } else { "OFF" }
            ));
        }
        let _ = self.cmd_tx.send(format_set_trace_command(self.show_packet_trace));
    }

    pub fn draw_dashboard(
        &mut self,
        ctx: &egui::Context,
    ) -> (egui::Rect, egui::Rect, egui::Rect, egui::Rect, egui::Rect, egui::Rect) {
        let snapshot = {
            let guard = self.state.lock().expect("DashboardState mutex poisoned");
            (
                guard.is_connected,
                guard.connected_since,
                guard.usb_connected,
                guard.current_preset,
                guard.bridge_stats,
                guard.packet_stats,
                guard.wifi_status.clone(),
                guard.esp_sys,
                guard.avg_latency_us,
                guard.rolling_pps,
                guard.latency_history.clone(),
                guard.packet_events.clone(),
                guard.wifi_list.clone(),
                guard.wifi_networks.clone(),
                guard.is_scanning,
                guard.logs.clone(),
                guard.platform_info,
            )
        };

        let (
            is_connected,
            connected_since,
            usb_connected,
            current_preset,
            bridge_stats,
            packet_stats,
            wifi_status,
            esp_sys,
            avg_latency_us,
            rolling_pps,
            latency_history,
            packet_events,
            wifi_list,
            wifi_networks,
            is_scanning,
            logs,
            platform_info,
        ) = snapshot;

        let now = Instant::now();
        if now >= self.probe_after {
            self.host_status = probe_host_bridge_status();
            self.probe_after = now + Duration::from_secs(2);
        }
        let has_traffic = bridge_stats.tx > 0 || bridge_stats.rx > 0;
        let uptime_str = match connected_since {
            Some(ts) => {
                let secs = ts.elapsed().as_secs();
                format!(
                    "{:02}:{:02}:{:02}",
                    secs / 3600,
                    (secs % 3600) / 60,
                    secs % 60
                )
            }
            None => "00:00:00".to_string(),
        };

        let screen_w = ctx.screen_rect().width().max(720.0);
        let sidebar_width = (screen_w * 0.25).clamp(250.0, 320.0);
        let header_right_width = (screen_w * 0.30).clamp(250.0, 320.0);
        let mut hdr_left_clip_rect = egui::Rect::NOTHING;

        let header_resp = egui::TopBottomPanel::top("optifi_header_bar")
            .show_separator_line(false)
            .frame(
                egui::Frame::none()
                    .fill(BG_PRIMARY)
                    .inner_margin(egui::Margin {
                        left: 12.0,
                        right: 12.0,
                        top: 8.0,
                        bottom: 4.0,
                    }),
            )
            .show(ctx, |ui| {
                split_row(
                    ui,
                    32.0,
                    |ui| {
                        hdr_left_clip_rect = ui.clip_rect().intersect(ui.max_rect());
                        ui.label(
                            RichText::new("OPTIFI")
                                .size(21.0)
                                .strong()
                                .italics()
                                .monospace()
                                .color(TEXT_PRIMARY),
                        );
                        ui.label(
                            RichText::new("CORE")
                                .size(21.0)
                                .strong()
                                .italics()
                                .monospace()
                                .color(ACCENT_CYAN),
                        );
                        ui.add_space(10.0);
                        status_badge(ui, "ENGINE", is_connected);
                        status_badge(ui, "USB", is_connected && usb_connected);
                        status_badge(ui, "BRIDGE", is_connected && has_traffic);
                        status_badge(ui, "WIFI", is_connected && wifi_status.connected);
                    },
                    |ui| {
                        ui.allocate_ui_with_layout(
                            egui::vec2(header_right_width, 32.0),
                            egui::Layout::top_down(egui::Align::Max),
                            |ui| {
                                ui.label(
                                    RichText::new(if is_connected {
                                        format!("ENGINE ACTIVE | UP {}", uptime_str)
                                    } else {
                                        "SEARCHING FOR ENGINE (/tmp/optifi.sock)...".to_string()
                                    })
                                    .size(10.0)
                                    .strong()
                                    .monospace()
                                    .color(if is_connected {
                                        ACCENT_EMERALD
                                    } else {
                                        ACCENT_RED
                                    }),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} ({}) -> {}",
                                        platform_info.adapter_name,
                                        platform_info.static_ip,
                                        platform_info.gateway_ip
                                    ))
                                    .size(10.5)
                                    .strong()
                                    .monospace()
                                    .color(ACCENT_CYAN),
                                );
                            },
                        );
                    },
                );
                ui.add_space(6.0);
                ui.separator();
            });

        let side_resp = egui::SidePanel::right("optifi_control_sidebar")
            .resizable(false)
            .exact_width(sidebar_width)
            .show_separator_line(false)
            .frame(
                egui::Frame::none()
                    .fill(BG_PRIMARY)
                    .inner_margin(egui::Margin {
                        left: 6.0,
                        right: 12.0,
                        top: 6.0,
                        bottom: 10.0,
                    }),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width((sidebar_width - 24.0).max(200.0));
                        ui.label(
                            RichText::new("DRIVER PRESETS")
                                .size(10.0)
                                .strong()
                                .monospace()
                                .color(TEXT_MUTED),
                        );
                        ui.add_space(5.0);

                        for preset in [
                            DriverPreset::Performance,
                            DriverPreset::Balanced,
                            DriverPreset::Battery,
                        ] {
                            if preset_card(ui, preset, current_preset == preset) {
                                self.select_preset(preset);
                            }
                            ui.add_space(5.0);
                        }

                        ui.add_space(3.0);
                        egui::Frame::none()
                            .fill(BG_CARD)
                            .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new("USB FLOW CREDITS")
                                            .size(9.5)
                                            .strong()
                                            .monospace()
                                            .color(TEXT_MUTED),
                                    );
                                    arc_gauge(ui, bridge_stats.credits, MAX_USB_CREDITS);
                                });
                            });

                        ui.add_space(6.0);
                        split_row(
                            ui,
                            22.0,
                            |ui| {
                                ui.label(
                                    RichText::new("DYNAMIC WI-FI")
                                        .size(10.0)
                                        .strong()
                                        .monospace()
                                        .color(TEXT_MUTED),
                                );
                            },
                            |ui| {
                                let scan_btn = ui
                                    .add_enabled(
                                        !is_scanning && is_connected && usb_connected,
                                        Button::new(
                                            RichText::new(if is_scanning {
                                                "SCANNING..."
                                            } else {
                                                "SCAN [S]"
                                            })
                                            .size(9.5)
                                            .monospace()
                                            .color(ACCENT_CYAN),
                                        ),
                                    )
                                    .on_hover_cursor(CursorIcon::PointingHand);
                                if scan_btn.clicked() {
                                    self.trigger_wifi_scan();
                                }
                                if esp_sys.cred_source == 2 {
                                    let forget_btn = ui
                                        .add_enabled(
                                            is_connected && usb_connected,
                                            Button::new(
                                                RichText::new("FORGET")
                                                    .size(9.0)
                                                    .monospace()
                                                    .color(ACCENT_AMBER),
                                            ),
                                        )
                                        .on_hover_cursor(CursorIcon::PointingHand);
                                    if forget_btn.clicked() {
                                        self.forget_wifi();
                                    }
                                }
                            },
                        );
                        ui.add_space(4.0);

                        egui::Frame::none()
                            .fill(BG_CARD)
                            .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::same(8.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                if !wifi_networks.is_empty() {
                                    egui::ScrollArea::vertical()
                                        .id_salt("wifi_scan_list")
                                        .max_height(124.0)
                                        .auto_shrink([false, true])
                                        .show(ui, |ui| {
                                            for net in &wifi_networks {
                                                let selected = self.wifi_ssid_input == net.ssid;
                                                let active = wifi_status.connected && wifi_status.ssid == net.ssid;
                                                let sig_color = if net.rssi >= -62 {
                                                    ACCENT_EMERALD
                                                } else if net.rssi >= -76 {
                                                    ACCENT_AMBER
                                                } else {
                                                    ACCENT_RED
                                                };
                                                let row = egui::Frame::none()
                                                    .fill(if selected {
                                                        BG_CARD_HOVER
                                                    } else {
                                                        BG_CONSOLE
                                                    })
                                                    .stroke(egui::Stroke::new(
                                                        if active || selected { 1.0_f32 } else { 0.5_f32 },
                                                        if active {
                                                            ACCENT_EMERALD
                                                        } else if selected {
                                                            BORDER_CYAN
                                                        } else {
                                                            BORDER_SUBTLE
                                                        },
                                                    ))
                                                    .rounding(egui::Rounding::same(5.0))
                                                    .inner_margin(egui::Margin::symmetric(7.0, 4.0))
                                                    .show(ui, |ui| {
                                                        ui.set_min_width(ui.available_width());
                                                        split_row(
                                                            ui,
                                                            16.0,
                                                            |ui| {
                                                                ui.add(
                                                                    egui::Label::new(
                                                                        RichText::new(if active {
                                                                            format!("* {}", net.ssid)
                                                                        } else {
                                                                            net.ssid.clone()
                                                                        })
                                                                        .size(9.5)
                                                                        .strong()
                                                                        .monospace()
                                                                        .color(if active {
                                                                            ACCENT_EMERALD
                                                                        } else {
                                                                            TEXT_PRIMARY
                                                                        }),
                                                                    )
                                                                    .truncate(),
                                                                );
                                                            },
                                                            |ui| {
                                                                ui.label(
                                                                    RichText::new(format!("{}dBm", net.rssi))
                                                                        .size(8.6)
                                                                        .monospace()
                                                                        .color(sig_color),
                                                                );
                                                                ui.label(
                                                                    RichText::new(format!(
                                                                        "{} c{}",
                                                                        net.auth_label(),
                                                                        net.channel
                                                                    ))
                                                                    .size(8.3)
                                                                    .monospace()
                                                                    .color(TEXT_MUTED),
                                                                );
                                                            },
                                                        );
                                                    });
                                                if row
                                                    .response
                                                    .interact(egui::Sense::click())
                                                    .on_hover_cursor(CursorIcon::PointingHand)
                                                    .clicked()
                                                {
                                                    if self.wifi_ssid_input != net.ssid {
                                                        self.wifi_pass_input.clear();
                                                    }
                                                    self.wifi_ssid_input = net.ssid.clone();
                                                    self.wifi_selected_open = net.is_open();
                                                }
                                                ui.add_space(3.0);
                                            }
                                        });
                                    ui.add_space(4.0);
                                } else if !wifi_list.is_empty() {
                                    ui.horizontal_wrapped(|ui| {
                                        for ssid in &wifi_list {
                                            if ui.small_button(ssid).clicked() {
                                                self.wifi_ssid_input = ssid.clone();
                                                self.wifi_selected_open = false;
                                            }
                                        }
                                    });
                                    ui.add_space(4.0);
                                } else {
                                    ui.label(
                                        RichText::new("Click SCAN [S] to list nearby 2.4GHz Wi-Fi APs or enter SSID below.")
                                            .size(9.0)
                                            .monospace()
                                            .color(TEXT_MUTED),
                                    );
                                    ui.add_space(4.0);
                                }

                                let mut submit_connect = false;
                                let ssid_resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.wifi_ssid_input)
                                        .hint_text("Wi-Fi SSID")
                                        .desired_width(f32::INFINITY)
                                        .font(egui::TextStyle::Monospace),
                                );
                                if ssid_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    submit_connect = true;
                                }
                                ui.add_space(3.0);
                                ui.horizontal(|ui| {
                                    let pass_w = (ui.available_width() - 60.0).max(80.0);
                                    let pass_resp = ui.add_sized(
                                        [pass_w, 22.0],
                                        egui::TextEdit::singleline(&mut self.wifi_pass_input)
                                            .hint_text(if self.wifi_selected_open {
                                                "Open network (optional)"
                                            } else {
                                                "Passphrase"
                                            })
                                            .password(!self.show_wifi_pass)
                                            .font(egui::TextStyle::Monospace),
                                    );
                                    if pass_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                        submit_connect = true;
                                    }
                                    if ui
                                        .small_button(if self.show_wifi_pass { "HIDE" } else { "SHOW" })
                                        .on_hover_cursor(CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        self.show_wifi_pass = !self.show_wifi_pass;
                                    }
                                });
                                ui.add_space(4.0);
                                let can_connect = is_connected
                                    && usb_connected
                                    && !self.wifi_ssid_input.trim().is_empty();
                                if ui
                                    .add_enabled(
                                        can_connect,
                                        Button::new(
                                            RichText::new("CONNECT & SAVE (NVS)")
                                                .size(9.5)
                                                .strong()
                                                .monospace()
                                                .color(ACCENT_EMERALD),
                                        )
                                        .min_size(egui::vec2(ui.available_width(), 24.0)),
                                    )
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .clicked()
                                    || (submit_connect && can_connect)
                                {
                                    self.connect_wifi();
                                }
                            });

                        ui.add_space(6.0);
                        split_row(
                            ui,
                            22.0,
                            |ui| {
                                ui.label(
                                    RichText::new("EVENT LOG")
                                        .size(10.0)
                                        .strong()
                                        .monospace()
                                        .color(TEXT_MUTED),
                                );
                            },
                            |ui| {
                                if ui
                                    .button(
                                        RichText::new(if self.show_event_log {
                                            "HIDE [L]"
                                        } else {
                                            "EXPAND [L]"
                                        })
                                        .size(9.5)
                                        .monospace()
                                        .color(TEXT_MUTED),
                                    )
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    self.show_event_log = !self.show_event_log;
                                }
                            },
                        );
                        ui.add_space(3.0);

                        egui::Frame::none()
                            .fill(BG_CONSOLE)
                            .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::same(8.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                if logs.is_empty() {
                                    ui.label(
                                        RichText::new("Waiting for events...")
                                            .size(9.5)
                                            .italics()
                                            .monospace()
                                            .color(TEXT_MUTED),
                                    );
                                } else if self.show_event_log {
                                    egui::ScrollArea::vertical()
                                        .id_salt("event_log_scroll")
                                        .max_height(130.0)
                                        .show(ui, |ui| {
                                            for line in &logs {
                                                ui.label(
                                                    RichText::new(line)
                                                        .size(9.5)
                                                        .monospace()
                                                        .color(log_color(line)),
                                                );
                                            }
                                        });
                                } else if let Some(line) = logs.front() {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(line)
                                                .size(9.5)
                                                .monospace()
                                                .color(log_color(line)),
                                        )
                                        .truncate(),
                                    );
                                }
                            });

                        ui.add_space(6.0);
                        egui::Frame::none()
                            .fill(BG_CARD)
                            .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(
                                    RichText::new("LIVE PATH")
                                        .size(9.5)
                                        .strong()
                                        .monospace()
                                        .color(ACCENT_AMBER),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!(
                                            "{} ({}) -> USB 303A:4001 -> {}",
                                            platform_info.adapter_name,
                                            platform_info.static_ip,
                                            if wifi_status.connected {
                                                wifi_status.ssid.as_str()
                                            } else {
                                                "Wi-Fi"
                                            }
                                        ))
                                        .size(9.5)
                                        .monospace()
                                        .color(TEXT_MUTED),
                                    )
                                    .wrap(),
                                );
                            });

                        ui.add_space(6.0);
                        egui::Frame::none()
                            .fill(BG_CARD)
                            .stroke(egui::Stroke::new(
                                1.0_f32,
                                if self.host_status.stale_dns_detected
                                    || (self.host_status.tap_present && !is_connected)
                                {
                                    BORDER_RED
                                } else {
                                    BORDER_SUBTLE
                                },
                            ))
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                split_row(
                                    ui,
                                    18.0,
                                    |ui| {
                                        ui.label(
                                            RichText::new("BRIDGE & SERVICE")
                                                .size(9.5)
                                                .strong()
                                                .monospace()
                                                .color(TEXT_MUTED),
                                        );
                                    },
                                    |ui| {
                                        let (tag, col) =
                                            if self.host_status.stale_dns_detected && !is_connected {
                                                ("DNS NEEDS CLEANUP", ACCENT_RED)
                                            } else if self.host_status.service_installed {
                                                ("SVC INSTALLED", ACCENT_EMERALD)
                                            } else {
                                                ("PORTABLE", TEXT_MUTED)
                                            };
                                        ui.label(
                                            RichText::new(tag)
                                                .size(8.8)
                                                .strong()
                                                .monospace()
                                                .color(col),
                                        );
                                    },
                                );
                                ui.add_space(4.0);

                                let stop_label = if is_connected {
                                    "SHUTDOWN BRIDGE & RESTORE NET"
                                } else {
                                    "RESTORE HOST NET / CLEANUP"
                                };
                                if ui
                                    .add(
                                        Button::new(
                                            RichText::new(stop_label)
                                                .size(9.2)
                                                .strong()
                                                .monospace()
                                                .color(ACCENT_AMBER),
                                        )
                                        .min_size(egui::vec2(ui.available_width(), 24.0))
                                        .fill(BG_CARD_HOVER)
                                        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE)),
                                    )
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    if is_connected {
                                        if let Ok(mut s) = self.state.lock() {
                                            s.push_log("SYSTEM: Stopping bridge & restoring host network...".to_string());
                                        }
                                        let _ = self.cmd_tx.send(format_shutdown_bridge_command().to_string());
                                    }
                                    spawn_restore_host_network(Arc::clone(&self.state), is_connected);
                                    self.probe_after = Instant::now() + Duration::from_secs(1);
                                }

                                if self.host_status.service_installed {
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        if !is_connected
                                            && ui
                                                .add(
                                                    Button::new(
                                                        RichText::new("START SVC")
                                                            .size(9.0)
                                                            .strong()
                                                            .monospace()
                                                            .color(ACCENT_CYAN),
                                                    )
                                                    .min_size(egui::vec2(96.0, 22.0))
                                                    .fill(BG_CARD_HOVER)
                                                    .stroke(egui::Stroke::new(1.0_f32, BORDER_CYAN)),
                                                )
                                                .on_hover_cursor(CursorIcon::PointingHand)
                                                .clicked()
                                        {
                                            spawn_start_service(Arc::clone(&self.state));
                                            self.probe_after = Instant::now() + Duration::from_secs(1);
                                        }

                                        let del_label = if self.confirm_delete_service {
                                            "CONFIRM DELETE?"
                                        } else {
                                            "DELETE SERVICE"
                                        };
                                        if ui
                                            .add(
                                                Button::new(
                                                    RichText::new(del_label)
                                                        .size(9.0)
                                                        .strong()
                                                        .monospace()
                                                        .color(ACCENT_RED),
                                                )
                                                .min_size(egui::vec2(108.0, 22.0))
                                                .fill(BG_CONSOLE)
                                                .stroke(egui::Stroke::new(1.0_f32, BORDER_RED)),
                                            )
                                            .on_hover_cursor(CursorIcon::PointingHand)
                                            .clicked()
                                        {
                                            if self.confirm_delete_service {
                                                self.confirm_delete_service = false;
                                                if is_connected {
                                                    let _ = self
                                                        .cmd_tx
                                                        .send(format_shutdown_bridge_command().to_string());
                                                }
                                                spawn_delete_service(Arc::clone(&self.state));
                                                self.probe_after = Instant::now() + Duration::from_secs(1);
                                            } else {
                                                self.confirm_delete_service = true;
                                            }
                                        }

                                        if self.confirm_delete_service
                                            && ui
                                                .small_button(
                                                    RichText::new("CANCEL")
                                                        .size(8.8)
                                                        .monospace()
                                                        .color(TEXT_MUTED),
                                                )
                                                .clicked()
                                        {
                                            self.confirm_delete_service = false;
                                        }
                                    });
                                }
                            });
                    });
            });

        let mut proto_rect = egui::Rect::NOTHING;
        let mut esp_rect = egui::Rect::NOTHING;
        let central_resp = egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BG_PRIMARY)
                    .inner_margin(egui::Margin {
                        left: 12.0,
                        right: 6.0,
                        top: 6.0,
                        bottom: 10.0,
                    }),
            )
            .show(ctx, |ui| {
                let (tx_val, tx_unit) = format_bytes(packet_stats.tx_bytes);
                let (rx_val, rx_unit) = format_bytes(packet_stats.rx_bytes);
                let (lat_val, lat_unit, lat_color) = format_latency(avg_latency_us);

                ui.columns(4, |cols| {
                    stat_tile(
                        &mut cols[0],
                        "HOST TO ESP",
                        tx_val,
                        tx_unit,
                        &format!("{} pkts", bridge_stats.tx),
                        ACCENT_CYAN,
                    );
                    stat_tile(
                        &mut cols[1],
                        "ESP TO HOST",
                        rx_val,
                        rx_unit,
                        &format!("{} pkts", bridge_stats.rx),
                        ACCENT_EMERALD,
                    );
                    stat_tile(
                        &mut cols[2],
                        "PACKET RATE",
                        rolling_pps.to_string(),
                        "PPS",
                        &format!("fw rx:{} tx:{}", wifi_status.fw_rx, wifi_status.fw_tx),
                        ACCENT_CYAN,
                    );
                    stat_tile(
                        &mut cols[3],
                        "BRIDGE LATENCY",
                        lat_val,
                        lat_unit,
                        &format!("mode: {}", current_preset.label()),
                        lat_color,
                    );
                });

                ui.add_space(8.0);

                let wifi_summary = if !is_connected || !usb_connected {
                    "WAITING FOR USB BRIDGE".to_string()
                } else if !wifi_status.updated_once {
                    "WAITING FOR ESP32 STATUS".to_string()
                } else if wifi_status.connected {
                    format!(
                        "{} | {} | {} dBm",
                        wifi_status.ssid, wifi_status.ip, wifi_status.rssi
                    )
                } else if wifi_status.ssid.is_empty() {
                    "NO WI-FI CONFIGURED — SCAN & CONNECT ->".to_string()
                } else if wifi_status.reason != 0 {
                    format!("RETRY '{}' (ERR {})", wifi_status.ssid, wifi_status.reason)
                } else {
                    format!("CONNECTING '{}'...", wifi_status.ssid)
                };

                ui.columns(3, |cols| {
                    status_panel(
                        &mut cols[0],
                        "USB HARDWARE (303A:4001)",
                        if usb_connected {
                            "BRIDGE INTERFACE CLAIMED"
                        } else {
                            "PLUG NATIVE USB PORT"
                        },
                        is_connected && usb_connected,
                        is_connected && !usb_connected,
                    );
                    status_panel(
                        &mut cols[1],
                        "ESP32 WI-FI UPLINK",
                        &wifi_summary,
                        wifi_status.connected,
                        is_connected && usb_connected && !wifi_status.connected,
                    );
                    status_panel(
                        &mut cols[2],
                        "NAT STATE",
                        if bridge_stats.rx > 0 {
                            "MASQUERADE ACTIVE"
                        } else {
                            "WAITING FOR RX REPLY"
                        },
                        bridge_stats.rx > 0,
                        false,
                    );
                });

                ui.add_space(8.0);
                let narrow_pills = ui.available_width() < 560.0;
                let proto_reserved = (if self.show_packet_trace { 174.0 } else { 52.0 })
                    + (if narrow_pills { 34.0 } else { 0.0 });
                let esp_reserved = if !esp_sys.updated_once {
                    62.0
                } else if self.show_esp_details {
                    174.0
                } else {
                    84.0
                };
                let plot_chrome_reserved = 54.0;
                let bottom_reserved = proto_reserved + esp_reserved + plot_chrome_reserved;
                let plot_height = (ui.available_height() - bottom_reserved).max(130.0);
                latency_plot(ui, &latency_history, plot_height);

                ui.add_space(8.0);
                let proto_start_y = ui.cursor().min.y;
                if packet_details_panel(
                    ui,
                    &packet_stats,
                    &packet_events,
                    self.show_packet_trace,
                ) {
                    self.toggle_packet_trace();
                }
                proto_rect = egui::Rect::from_min_max(
                    egui::pos2(ui.max_rect().min.x, proto_start_y),
                    egui::pos2(ui.max_rect().max.x, ui.cursor().min.y),
                );

                ui.add_space(8.0);
                let esp_start_y = ui.cursor().min.y;
                if esp_resources_panel(ui, &esp_sys, self.show_esp_details) {
                    self.show_esp_details = !self.show_esp_details;
                }
                esp_rect = egui::Rect::from_min_max(
                    egui::pos2(ui.max_rect().min.x, esp_start_y),
                    egui::pos2(ui.max_rect().max.x, ui.cursor().min.y),
                );
            });

        (
            hdr_left_clip_rect,
            header_resp.response.rect,
            side_resp.response.rect,
            central_resp.response.rect,
            proto_rect,
            esp_rect,
        )
    }
}

impl eframe::App for OptiFiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (focused, minimized) = ctx.input(|i| {
            (i.focused, i.viewport().minimized.unwrap_or(false))
        });
        self.window_focused.store(focused, Ordering::Relaxed);
        self.window_minimized.store(minimized, Ordering::Relaxed);

        if !ctx.wants_keyboard_input() {
            ctx.input(|i| {
                if i.key_pressed(egui::Key::Num1) {
                    self.select_preset(DriverPreset::Performance);
                } else if i.key_pressed(egui::Key::Num2) {
                    self.select_preset(DriverPreset::Balanced);
                } else if i.key_pressed(egui::Key::Num3) {
                    self.select_preset(DriverPreset::Battery);
                } else if i.key_pressed(egui::Key::S) {
                    self.trigger_wifi_scan();
                } else if i.key_pressed(egui::Key::L) {
                    self.show_event_log = !self.show_event_log;
                } else if i.key_pressed(egui::Key::P) {
                    self.toggle_packet_trace();
                } else if i.key_pressed(egui::Key::M) {
                    self.show_esp_details = !self.show_esp_details;
                }
            });
        }

        let _ = self.draw_dashboard(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::protocol::{BridgeStats, EspSystemStats, PacketStats, WifiNetworkEntry, WifiStatus};

    fn make_test_app() -> OptiFiApp {
        let state = Arc::new(Mutex::new(DashboardState::default()));
        {
            let mut s = state.lock().unwrap();
            s.set_connected(true);
            s.usb_connected = true;
            s.bridge_stats = BridgeStats { tx: 111, rx: 96, credits: 32 };
            s.packet_stats = PacketStats {
                tx_bytes: 20_582,
                rx_bytes: 67_686,
                tcp: 45,
                udp: 12,
                dns: 4,
                icmp: 2,
                arp: 1,
                dropped: 0,
                usb_connected: true,
                ..PacketStats::default()
            };
            s.wifi_status = WifiStatus {
                connected: true,
                ssid: "Vista Urban Living 1st Floor".to_string(),
                ip: "192.168.88.2".to_string(),
                rssi: -58,
                reason: 0,
                fw_rx: 114,
                fw_tx: 97,
                updated_once: true,
            };
            s.wifi_networks = vec![WifiNetworkEntry {
                ssid: "Vista Urban Living 1st Floor".to_string(),
                rssi: -47,
                channel: 9,
                authmode: 3,
            }];
            s.esp_sys = EspSystemStats {
                int_free: 180_000,
                int_total: 339_400,
                psram_free: 7_800_000,
                psram_total: 8_388_608,
                app_bytes: 797_000,
                part_bytes: 1_048_576,
                flash_bytes: 2_097_152,
                cpu_mhz: 240,
                usb_pool_free: 270,
                usb_pool_total: 272,
                nat_active: 4,
                cred_source: 2,
                updated_once: true,
                ..EspSystemStats::default()
            };
            s.latency_history.push_back(25.0);
        }
        let (cmd_tx, _cmd_rx) = mpsc::unbounded_channel();
        OptiFiApp {
            state,
            cmd_tx,
            window_focused: Arc::new(AtomicBool::new(true)),
            window_minimized: Arc::new(AtomicBool::new(false)),
            show_event_log: false,
            show_packet_trace: false,
            show_esp_details: false,
            wifi_ssid_input: String::new(),
            wifi_pass_input: String::new(),
            wifi_selected_open: false,
            show_wifi_pass: false,
            host_status: HostBridgeStatus {
                service_installed: true,
                service_active: true,
                stale_dns_detected: false,
                tap_present: true,
            },
            probe_after: Instant::now() + Duration::from_secs(3600),
            confirm_delete_service: false,
        }
    }

    #[test]
    fn renders_all_panels_cleanly_at_fullscreen_and_halfscreen() {
        for (w, h) in [(1920.0, 1080.0), (960.0, 1040.0), (1320.0, 840.0)] {
            for details in [false, true] {
                let mut app = make_test_app();
                app.show_esp_details = details;
                app.show_packet_trace = details;
                let ctx = egui::Context::default();
                apply_cyber_theme(&ctx);
                let mut latest = None;

                for _ in 0..2 {
                    let raw_input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(w, h),
                        )),
                        ..Default::default()
                    };
                    let mut rects = None;
                    let full_out = ctx.run(raw_input, |ctx| {
                        rects = Some(app.draw_dashboard(ctx));
                    });
                    assert!(!full_out.shapes.is_empty());
                    latest = rects;
                }

                let (hdr_left_r, hdr_r, side_r, cen_r, proto_r, esp_r) =
                    latest.expect("layout rects missing");
                eprintln!(
                    "[LAYOUT {}x{} details={}] hdr_left={:?} hdr={:?} side={:?} cen={:?} proto={:?} esp={:?}",
                    w, h, details, hdr_left_r, hdr_r, side_r, cen_r, proto_r, esp_r
                );
                assert!(
                    hdr_left_r.width() >= 540.0,
                    "header left brand+badges clipped at {}x{}: {:?}",
                    w,
                    h,
                    hdr_left_r
                );
                assert!(hdr_r.width() >= w - 2.0, "header width invalid: {:?}", hdr_r);
                assert!(side_r.width() >= 240.0, "sidebar crushed at {}x{}: {:?}", w, h, side_r);
                assert!(side_r.right() <= w + 1.0, "sidebar overflow at {}x{}: {:?}", w, h, side_r);
                assert!(side_r.height() >= 400.0, "sidebar collapsed at {}x{}: {:?}", w, h, side_r);
                assert!(cen_r.width() >= 400.0, "central crushed at {}x{}: {:?}", w, h, cen_r);
                assert!(cen_r.right() <= side_r.left() + 1.0, "central overlapped sidebar: cen={:?} side={:?}", cen_r, side_r);
                assert!(proto_r.height() < (if details { 190.0 } else { 85.0 }), "protocols wrapped vertically: {:?}", proto_r);
                assert!(esp_r.bottom() <= h + 2.0, "esp panel clipped below {} at {}x{}: {:?}", h, w, h, esp_r);
            }
        }
    }
}

fn log_color(line: &str) -> egui::Color32 {
    if line.contains("ERROR") {
        ACCENT_RED
    } else if line.contains("SYSTEM") {
        ACCENT_CYAN
    } else if line.contains("PRESET") {
        ACCENT_VIOLET
    } else if line.contains("WIFI") || line.contains("USB") {
        ACCENT_EMERALD
    } else {
        TEXT_PRIMARY
    }
}
