// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

use eframe::egui::{self, RichText};

use crate::config::constants::MAX_USB_CREDITS;
use crate::ipc::protocol::DriverPreset;
use crate::state::dashboard_state::DashboardState;
use crate::ui::theme::{
    apply_cyber_theme, ACCENT_CYAN, ACCENT_EMERALD, ACCENT_RED, ACCENT_VIOLET, BG_CARD, BG_CONSOLE,
    BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
};
use crate::ui::widgets::{latency_plot, preset_card, stat_tile, status_badge, status_panel};

pub struct OptiFiApp {
    state: Arc<Mutex<DashboardState>>,
    cmd_tx: mpsc::UnboundedSender<String>,
}

impl OptiFiApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: Arc<Mutex<DashboardState>>,
        cmd_tx: mpsc::UnboundedSender<String>,
    ) -> Self {
        apply_cyber_theme(&cc.egui_ctx);
        Self { state, cmd_tx }
    }

    fn select_preset(&self, preset: DriverPreset) {
        if self.cmd_tx.send(preset.to_ipc_command().to_string()).is_ok() {
            if let Ok(mut s) = self.state.lock() {
                s.current_preset = preset;
                s.push_log(format!("PRESET: Changed to {}", preset.label()));
            }
        }
    }
}

impl eframe::App for OptiFiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let snapshot = {
            let guard = self.state.lock().expect("DashboardState mutex poisoned");
            (
                guard.is_connected,
                guard.current_preset,
                guard.bridge_stats,
                guard.avg_latency_us,
                guard.rolling_pps,
                guard.latency_history.clone(),
                guard.logs.front().cloned(),
                guard.platform_info,
            )
        };

        let (
            is_connected,
            current_preset,
            bridge_stats,
            avg_latency_us,
            rolling_pps,
            latency_history,
            latest_log,
            platform_info,
        ) = snapshot;

        let has_traffic = bridge_stats.tx > 0 || bridge_stats.rx > 0;

        egui::CentralPanel::default().show(ctx, |ui| {
            // HEADER BAR
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("OPTIFI")
                        .size(22.0)
                        .strong()
                        .italics()
                        .monospace()
                        .color(TEXT_PRIMARY),
                );
                ui.label(
                    RichText::new("CORE")
                        .size(22.0)
                        .strong()
                        .italics()
                        .monospace()
                        .color(ACCENT_CYAN),
                );
                ui.add_space(16.0);
                status_badge(ui, "ENGINE", is_connected);
                status_badge(ui, "BRIDGE", is_connected && has_traffic);
                status_badge(ui, "NAT", is_connected && bridge_stats.rx > 0);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(if is_connected {
                                "ENGINE LINK ACTIVE"
                            } else {
                                "SEARCHING FOR ENGINE..."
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
                                "{} ({})",
                                platform_info.adapter_name, platform_info.static_ip
                            ))
                            .size(11.0)
                            .strong()
                            .monospace()
                            .color(ACCENT_CYAN),
                        );
                    });
                });
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(12.0);

            // MAIN GRID: LEFT (3/4) + SIDEBAR (1/4)
            let total_width = ui.available_width();
            let sidebar_width = (total_width * 0.25).clamp(240.0, 320.0);
            let main_width = (total_width - sidebar_width - 16.0).max(400.0);

            ui.horizontal_top(|ui| {
                // LEFT DASHBOARD COLUMN
                ui.allocate_ui_with_layout(
                    egui::vec2(main_width, ui.available_height()),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.columns(4, |cols| {
                            stat_tile(
                                &mut cols[0],
                                "HOST TO ESP",
                                bridge_stats.tx.to_string(),
                                "TX",
                                ACCENT_CYAN,
                            );
                            stat_tile(
                                &mut cols[1],
                                "ESP TO HOST",
                                bridge_stats.rx.to_string(),
                                "RX",
                                ACCENT_EMERALD,
                            );
                            stat_tile(
                                &mut cols[2],
                                "USB CREDITS",
                                bridge_stats.credits.to_string(),
                                &format!("/{}", MAX_USB_CREDITS),
                                if bridge_stats.credits > 0 {
                                    ACCENT_EMERALD
                                } else {
                                    ACCENT_RED
                                },
                            );
                            stat_tile(
                                &mut cols[3],
                                "LATENCY",
                                avg_latency_us.to_string(),
                                "μs",
                                ACCENT_VIOLET,
                            );
                        });

                        ui.add_space(12.0);

                        ui.columns(3, |cols| {
                            status_panel(
                                &mut cols[0],
                                "INTERNAL PATH",
                                &format!(
                                    "{} -> {}",
                                    platform_info.static_ip, platform_info.gateway_ip
                                ),
                                is_connected,
                            );
                            status_panel(
                                &mut cols[1],
                                "NAT STATE",
                                if bridge_stats.rx > 0 {
                                    "MASQUERADE ACTIVE"
                                } else {
                                    "WAITING FOR TRAFFIC"
                                },
                                bridge_stats.rx > 0,
                            );
                            status_panel(
                                &mut cols[2],
                                "PACKET FREQ",
                                &format!("{} PPS", rolling_pps),
                                rolling_pps > 0,
                            );
                        });

                        ui.add_space(12.0);
                        latency_plot(ui, &latency_history);
                    },
                );

                ui.add_space(16.0);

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
                        ui.add_space(6.0);

                        for preset in [
                            DriverPreset::Performance,
                            DriverPreset::Balanced,
                            DriverPreset::Battery,
                        ] {
                            if preset_card(ui, preset, current_preset == preset) {
                                self.select_preset(preset);
                            }
                            ui.add_space(6.0);
                        }

                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("SYSTEM STATUS")
                                .size(10.0)
                                .strong()
                                .monospace()
                                .color(TEXT_MUTED),
                        );
                        ui.add_space(4.0);

                        egui::Frame::none()
                            .fill(BG_CONSOLE)
                            .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::same(10.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                match latest_log {
                                    Some(line) => {
                                        let color = if line.contains("ERROR") {
                                            ACCENT_RED
                                        } else if line.contains("SYSTEM") {
                                            ACCENT_CYAN
                                        } else {
                                            TEXT_PRIMARY
                                        };
                                        ui.label(
                                            RichText::new(line)
                                                .size(10.0)
                                                .monospace()
                                                .color(color),
                                        );
                                    }
                                    None => {
                                        ui.label(
                                            RichText::new("Waiting for events...")
                                                .size(10.0)
                                                .italics()
                                                .monospace()
                                                .color(TEXT_MUTED),
                                        );
                                    }
                                }
                            });

                        ui.add_space(12.0);
                        egui::Frame::none()
                            .fill(BG_CARD)
                            .stroke(egui::Stroke::new(1.0, BORDER_SUBTLE))
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::same(12.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(
                                    RichText::new("LIVE PATH")
                                        .size(10.0)
                                        .strong()
                                        .monospace()
                                        .color(ACCENT_CYAN),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!(
                                        "TCP/UDP/ICMP traffic flowing through {} -> USB -> ESP32 NAT -> Internet.",
                                        platform_info.adapter_name
                                    ))
                                    .size(10.0)
                                    .monospace()
                                    .color(TEXT_MUTED),
                                );
                            });
                    },
                );
            });
        });
    }
}
