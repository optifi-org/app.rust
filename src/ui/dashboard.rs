// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

use eframe::egui::{self, Button, CursorIcon, RichText};

use crate::config::constants::{IPC_CMD_SCAN_WIFI, MAX_USB_CREDITS};
use crate::ipc::protocol::DriverPreset;
use crate::state::dashboard_state::DashboardState;
use crate::ui::theme::{
    apply_cyber_theme, ACCENT_AMBER, ACCENT_CYAN, ACCENT_EMERALD, ACCENT_RED, ACCENT_VIOLET,
    BG_CARD, BG_CONSOLE, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
};
use crate::ui::widgets::{
    arc_gauge, esp_resources_panel, format_bytes, format_latency, latency_plot,
    packet_details_panel, preset_card, stat_tile, status_badge, status_panel,
};

pub struct OptiFiApp {
    state: Arc<Mutex<DashboardState>>,
    cmd_tx: mpsc::UnboundedSender<String>,
    ui_active: Arc<AtomicBool>,
    pause_when_unfocused: bool,
    show_event_log: bool,
    show_packet_trace: bool,
}

impl OptiFiApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: Arc<Mutex<DashboardState>>,
        cmd_tx: mpsc::UnboundedSender<String>,
        ui_active: Arc<AtomicBool>,
        pause_when_unfocused: bool,
    ) -> Self {
        apply_cyber_theme(&cc.egui_ctx);
        Self {
            state,
            cmd_tx,
            ui_active,
            pause_when_unfocused,
            show_event_log: false,
            show_packet_trace: false,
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
}

impl eframe::App for OptiFiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (focused, minimized) = ctx.input(|i| {
            (i.focused, i.viewport().minimized.unwrap_or(false))
        });
        self.ui_active.store(
            should_keep_ui_active(focused, minimized, self.pause_when_unfocused),
            Ordering::Relaxed,
        );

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
                self.show_packet_trace = !self.show_packet_trace;
            }
        });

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
            is_scanning,
            logs,
            platform_info,
        ) = snapshot;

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

        egui::CentralPanel::default().show(ctx, |ui| {
            // HEADER BAR
            ui.horizontal(|ui| {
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
                ui.add_space(12.0);
                status_badge(ui, "ENGINE", is_connected);
                status_badge(ui, "USB", is_connected && usb_connected);
                status_badge(ui, "BRIDGE", is_connected && has_traffic);
                status_badge(ui, "WIFI", is_connected && wifi_status.connected);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.vertical(|ui| {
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
                    });
                });
            });

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(8.0);

            // MAIN GRID: LEFT (flexible) + SIDEBAR (compact fixed clamp)
            let total_width = ui.available_width();
            let sidebar_width = (total_width * 0.25).clamp(250.0, 320.0);
            let main_width = (total_width - sidebar_width - 14.0).max(480.0);

            ui.horizontal_top(|ui| {
                // LEFT DASHBOARD COLUMN
                ui.allocate_ui_with_layout(
                    egui::vec2(main_width, ui.available_height()),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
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
                                &format!(
                                    "fw rx:{} tx:{}",
                                    wifi_status.fw_rx, wifi_status.fw_tx
                                ),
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
                        } else if wifi_status.reason != 0 {
                            format!(
                                "RETRY '{}' (ERR {})",
                                wifi_status.ssid, wifi_status.reason
                            )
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
                        let bottom_reserved = if self.show_packet_trace { 182.0 } else { 52.0 };
                        let plot_height = (ui.available_height() - bottom_reserved - 42.0).max(180.0);
                        latency_plot(ui, &latency_history, plot_height);

                        ui.add_space(8.0);
                        if packet_details_panel(
                            ui,
                            &packet_stats,
                            &packet_events,
                            self.show_packet_trace,
                        ) {
                            self.show_packet_trace = !self.show_packet_trace;
                        }
                    },
                );

                ui.add_space(14.0);

                // RIGHT SIDEBAR COLUMN
                ui.allocate_ui_with_layout(
                    egui::vec2(sidebar_width, ui.available_height()),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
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
                            .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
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
                        esp_resources_panel(ui, &esp_sys);

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("WI-FI AIRSPACE")
                                    .size(10.0)
                                    .strong()
                                    .monospace()
                                    .color(TEXT_MUTED),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let scan_btn = ui
                                    .add_enabled(
                                        !is_scanning,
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
                            });
                        });

                        if !wifi_list.is_empty() {
                            egui::Frame::none()
                                .fill(BG_CONSOLE)
                                .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
                                .rounding(egui::Rounding::same(6.0))
                                .inner_margin(egui::Margin::same(6.0))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(
                                        RichText::new(wifi_list.join("  |  "))
                                            .size(9.5)
                                            .monospace()
                                            .color(ACCENT_EMERALD),
                                    );
                                });
                        }

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("EVENT LOG")
                                    .size(10.0)
                                    .strong()
                                    .monospace()
                                    .color(TEXT_MUTED),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
                            });
                        });
                        ui.add_space(3.0);

                        egui::Frame::none()
                            .fill(BG_CONSOLE)
                            .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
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
                                    let log_h = (ui.available_height() - 78.0).clamp(70.0, 160.0);
                                    egui::ScrollArea::vertical()
                                        .max_height(log_h)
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

                        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                            egui::Frame::none()
                                .fill(BG_CARD)
                                .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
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
                                    ui.label(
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
                                    );
                                });
                        });
                    },
                );
            });
        });
    }
}

fn should_keep_ui_active(focused: bool, minimized: bool, pause_when_unfocused: bool) -> bool {
    !minimized && (!pause_when_unfocused || focused)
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

#[cfg(test)]
mod tests {
    use super::should_keep_ui_active;

    #[test]
    fn pauses_repaints_when_unfocused_on_wayland_or_minimized() {
        assert!(should_keep_ui_active(true, false, true));
        assert!(!should_keep_ui_active(false, false, true));
        assert!(!should_keep_ui_active(true, true, true));

        assert!(should_keep_ui_active(false, false, false));
        assert!(!should_keep_ui_active(true, true, false));
    }
}
