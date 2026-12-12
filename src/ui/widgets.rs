// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use egui::{Color32, CursorIcon, Frame, Margin, Pos2, RichText, Rounding, Sense, Stroke, Ui, UiBuilder};
use egui_plot::{Line, Plot, PlotPoints};
use std::collections::VecDeque;
use std::f32::consts::PI;

use crate::ipc::protocol::{DriverPreset, EspSystemStats, PacketEvent, PacketStats};
use crate::ui::theme::{
    ACCENT_AMBER, ACCENT_CYAN, ACCENT_EMERALD, ACCENT_RED, ACCENT_VIOLET, BG_CARD, BG_CARD_HOVER,
    BG_CONSOLE, BORDER_AMBER, BORDER_CYAN, BORDER_EMERALD, BORDER_RED, BORDER_SUBTLE, TEXT_MUTED,
    TEXT_PRIMARY,
};

pub fn split_row(
    ui: &mut Ui,
    min_height: f32,
    add_left: impl FnOnce(&mut Ui),
    add_right: impl FnOnce(&mut Ui),
) {
    let avail = ui.available_rect_before_wrap();
    let row_height = min_height.max(ui.spacing().interact_size.y);
    let row_rect = egui::Rect::from_min_max(
        avail.min,
        Pos2::new(avail.max.x, avail.min.y + row_height),
    );

    let right_rect = {
        let mut right_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(row_rect)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        add_right(&mut right_ui);
        right_ui.min_rect()
    };

    let gap = ui.spacing().item_spacing.x;
    let left_max_x = (right_rect.min.x - gap).max(avail.min.x + 24.0);
    let left_bounds = egui::Rect::from_min_max(
        avail.min,
        Pos2::new(left_max_x, row_rect.max.y.max(right_rect.max.y)),
    );

    let left_rect = {
        let mut left_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(left_bounds)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        let prev_clip = left_ui.clip_rect();
        left_ui.set_clip_rect(prev_clip.intersect(left_bounds));
        add_left(&mut left_ui);
        left_ui.min_rect()
    };

    let final_bottom = row_rect.max.y.max(left_rect.max.y).max(right_rect.max.y);
    let final_rect = egui::Rect::from_min_max(avail.min, Pos2::new(avail.max.x, final_bottom));
    ui.advance_cursor_after_rect(final_rect);
}

pub fn format_bytes(bytes: u64) -> (String, &'static str) {
    if bytes >= 1_073_741_824 {
        (format!("{:.2}", bytes as f64 / 1_073_741_824.0), "GB")
    } else if bytes >= 1_048_576 {
        (format!("{:.1}", bytes as f64 / 1_048_576.0), "MB")
    } else if bytes >= 1024 {
        (format!("{:.1}", bytes as f64 / 1024.0), "KB")
    } else {
        (bytes.to_string(), "B")
    }
}

pub fn format_latency(usec: u64) -> (String, &'static str, Color32) {
    if usec >= 1000 {
        let color = if usec > 5000 { ACCENT_RED } else { ACCENT_AMBER };
        (format!("{:.1}", usec as f64 / 1000.0), "ms", color)
    } else {
        let color = if usec > 0 && usec < 200 {
            ACCENT_EMERALD
        } else {
            ACCENT_VIOLET
        };
        (usec.to_string(), "μs", color)
    }
}

pub fn status_badge(ui: &mut Ui, label: &str, active: bool) {
    let (bg, border, text_color) = if active {
        (
            Color32::from_rgb(8, 34, 44),
            BORDER_CYAN,
            ACCENT_CYAN,
        )
    } else {
        (
            Color32::from_rgb(40, 14, 18),
            BORDER_RED,
            ACCENT_RED,
        )
    };

    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(4.0))
        .inner_margin(Margin::symmetric(9.0, 4.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "{}: {}",
                    label,
                    if active { "ONLINE" } else { "OFFLINE" }
                ))
                .size(10.0)
                .strong()
                .monospace()
                .color(text_color),
            );
        });
}

pub fn stat_tile(
    ui: &mut Ui,
    label: &str,
    value: String,
    unit: &str,
    sub_label: &str,
    unit_color: Color32,
) {
    Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(label)
                    .size(10.0)
                    .strong()
                    .monospace()
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(value)
                        .size(24.0)
                        .strong()
                        .monospace()
                        .color(TEXT_PRIMARY),
                );
                ui.label(
                    RichText::new(unit)
                        .size(12.0)
                        .strong()
                        .monospace()
                        .color(unit_color),
                );
            });
            ui.label(
                RichText::new(sub_label)
                    .size(10.0)
                    .monospace()
                    .color(TEXT_MUTED),
            );
        });
}

pub fn status_panel(ui: &mut Ui, label: &str, value: &str, active: bool, warn: bool) {
    let (bg, border, label_color) = if active {
        (
            Color32::from_rgb(8, 29, 24),
            BORDER_EMERALD,
            ACCENT_EMERALD,
        )
    } else if warn {
        (
            Color32::from_rgb(36, 26, 8),
            BORDER_AMBER,
            ACCENT_AMBER,
        )
    } else {
        (BG_CARD, BORDER_SUBTLE, TEXT_MUTED)
    };

    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.set_min_size(egui::vec2(ui.available_width(), 44.0));
            ui.label(
                RichText::new(label)
                    .size(9.5)
                    .strong()
                    .monospace()
                    .color(label_color),
            );
            ui.add_space(3.0);
            ui.add(
                egui::Label::new(
                    RichText::new(value)
                        .size(11.0)
                        .strong()
                        .monospace()
                        .color(if active || warn { TEXT_PRIMARY } else { TEXT_MUTED }),
                )
                .truncate(),
            );
        });
}

pub fn preset_card(ui: &mut Ui, preset: DriverPreset, active: bool) -> bool {
    let card_resp = ui
        .scope_builder(
            UiBuilder::new()
                .id_salt(("preset_card", preset.label()))
                .sense(Sense::click()),
            |ui| {
                let hovered = ui.rect_contains_pointer(ui.max_rect());
                let (bg, border, title_color) = if active {
                    (
                        Color32::from_rgb(10, 42, 54),
                        BORDER_CYAN,
                        ACCENT_CYAN,
                    )
                } else if hovered {
                    (BG_CARD_HOVER, BORDER_CYAN, TEXT_PRIMARY)
                } else {
                    (BG_CARD, BORDER_SUBTLE, TEXT_PRIMARY)
                };

                Frame::none()
                    .fill(bg)
                    .stroke(Stroke::new(if active { 1.5_f32 } else { 1.0_f32 }, border))
                    .rounding(Rounding::same(8.0))
                    .inner_margin(Margin::symmetric(12.0, 9.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(preset.label())
                                    .size(11.5)
                                    .strong()
                                    .monospace()
                                    .color(title_color),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("[{}]", preset.shortcut()))
                                        .size(10.0)
                                        .monospace()
                                        .color(if active { ACCENT_CYAN } else { TEXT_MUTED }),
                                );
                                if active {
                                    ui.label(
                                        RichText::new("ACTIVE")
                                            .size(9.0)
                                            .strong()
                                            .monospace()
                                            .color(ACCENT_EMERALD),
                                    );
                                }
                            });
                        });
                        ui.label(
                            RichText::new(preset.description())
                                .size(9.5)
                                .monospace()
                                .color(TEXT_MUTED),
                        );
                    });
            },
        )
        .response
        .on_hover_cursor(CursorIcon::PointingHand);

    card_resp.clicked()
}

pub fn arc_gauge(ui: &mut Ui, value: i64, max: i64) {
    let pct = (value.max(0) as f32 / max.max(1) as f32).clamp(0.0, 1.0);
    let (rect, _resp) = ui.allocate_exact_size(egui::vec2(88.0, 78.0), Sense::hover());
    let center = Pos2::new(rect.center().x, rect.center().y + 3.0);
    let radius = 31.0;
    let start_deg = 135.0_f32;
    let sweep_deg = 270.0_f32;

    let painter = ui.painter();
    let segments = 28;
    let draw_arc = |frac: f32, color: Color32, width: f32| {
        let end_seg = ((segments as f32) * frac).round() as usize;
        if end_seg == 0 {
            return;
        }
        let mut pts = Vec::with_capacity(end_seg + 1);
        for i in 0..=end_seg {
            let deg = start_deg + sweep_deg * (i as f32 / segments as f32);
            let rad = deg * PI / 180.0;
            pts.push(Pos2::new(
                center.x + radius * rad.cos(),
                center.y + radius * rad.sin(),
            ));
        }
        painter.add(egui::Shape::line(pts, Stroke::new(width, color)));
    };

    draw_arc(1.0, Color32::from_rgb(30, 41, 59), 5.5);
    let arc_color = if pct > 0.6 {
        ACCENT_CYAN
    } else if pct > 0.25 {
        ACCENT_AMBER
    } else {
        ACCENT_RED
    };
    draw_arc(pct, arc_color, 5.5);

    painter.text(
        Pos2::new(center.x, center.y - 3.0),
        egui::Align2::CENTER_CENTER,
        value.to_string(),
        egui::FontId::monospace(16.0),
        TEXT_PRIMARY,
    );
    painter.text(
        Pos2::new(center.x, center.y + 11.0),
        egui::Align2::CENTER_CENTER,
        format!("/ {}", max),
        egui::FontId::monospace(8.5),
        TEXT_MUTED,
    );
}

fn resource_bar_card(
    ui: &mut Ui,
    title: &str,
    pct_badge: &str,
    usage_line: &str,
    detail: &str,
    frac: f32,
    accent: Color32,
) {
    Frame::none()
        .fill(BG_CONSOLE)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(6.0))
        .inner_margin(Margin::symmetric(9.0, 7.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            split_row(
                ui,
                18.0,
                |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(title)
                                .size(9.3)
                                .strong()
                                .monospace()
                                .color(accent),
                        )
                        .truncate(),
                    );
                },
                |ui| {
                    ui.label(
                        RichText::new(pct_badge)
                            .size(9.5)
                            .strong()
                            .monospace()
                            .color(TEXT_PRIMARY),
                    );
                },
            );
            ui.add_space(3.0);
            let bar = egui::ProgressBar::new(frac.clamp(0.0, 1.0))
                .desired_height(5.0)
                .fill(accent);
            ui.add(bar);
            ui.add_space(3.0);
            ui.add(
                egui::Label::new(RichText::new(usage_line).size(9.0).strong().monospace().color(TEXT_PRIMARY))
                    .truncate(),
            );
            ui.add(
                egui::Label::new(RichText::new(detail).size(8.6).monospace().color(TEXT_MUTED))
                    .truncate(),
            );
        });
}

fn format_uptime_short(ms: u64) -> String {
    let total_sec = ms / 1000;
    let h = total_sec / 3600;
    let m = (total_sec % 3600) / 60;
    let s = total_sec % 60;
    if h > 0 {
        format!("{}h{:02}m", h, m)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}

pub fn esp_resources_panel(ui: &mut Ui, sys: &EspSystemStats, show_details: bool) -> bool {
    let mut toggled = false;
    Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::symmetric(12.0, 9.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            split_row(
                ui,
                22.0,
                |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new("ESP32 HARDWARE TIERS")
                                .size(10.0)
                                .strong()
                                .monospace()
                                .color(TEXT_MUTED),
                        )
                        .truncate(),
                    );
                },
                |ui| {
                    if ui
                        .button(
                            RichText::new(if show_details {
                                "HIDE [M]"
                            } else {
                                "DETAILS [M]"
                            })
                            .size(9.2)
                            .monospace()
                            .color(ACCENT_CYAN),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        toggled = true;
                    }
                    if sys.updated_once {
                        let ps_str = match sys.power_mode {
                            0 => "PS:NONE",
                            1 => "PS:MIN",
                            2 => "PS:MAX",
                            _ => "PS:?",
                        };
                        let cred_str = match sys.cred_source {
                            1 => "CRED:BUILD",
                            2 => "CRED:NVS",
                            3 => "CRED:DYN",
                            _ => "CRED:NONE",
                        };
                        ui.label(
                            RichText::new(format!(
                                "{}MHz | UP {} | CH {} | {} | {}",
                                sys.cpu_mhz,
                                format_uptime_short(sys.uptime_ms),
                                sys.wifi_channel,
                                ps_str,
                                cred_str
                            ))
                            .size(9.0)
                            .monospace()
                            .color(ACCENT_CYAN),
                        );
                    }
                },
            );
            ui.add_space(5.0);
            if !sys.updated_once {
                ui.label(
                    RichText::new("Waiting for ESP32 sys stats...")
                        .size(9.5)
                        .italics()
                        .monospace()
                        .color(TEXT_MUTED),
                );
                return;
            }

            let int_used = sys.int_total.saturating_sub(sys.int_free);
            let psram_used = sys.psram_total.saturating_sub(sys.psram_free);
            let part_free = sys.part_bytes.saturating_sub(sys.app_bytes);

            let (int_u_v, int_u_u) = format_bytes(int_used);
            let (int_t_v, int_t_u) = format_bytes(sys.int_total);
            let (int_min_v, int_min_u) = format_bytes(sys.int_min_free);
            let (int_blk_v, int_blk_u) = format_bytes(sys.int_largest_blk);
            let (dma_v, dma_u) = format_bytes(sys.dma_free);

            let (ps_u_v, ps_u_u) = format_bytes(psram_used);
            let (ps_t_v, ps_t_u) = format_bytes(sys.psram_total);
            let (ps_min_v, ps_min_u) = format_bytes(sys.psram_min_free);

            let (app_v, app_u) = format_bytes(sys.app_bytes);
            let (part_v, part_u) = format_bytes(sys.part_bytes);
            let (pfree_v, pfree_u) = format_bytes(part_free);
            let (fl_v, fl_u) = format_bytes(sys.flash_bytes);

            let int_frac = if sys.int_total > 0 {
                int_used as f32 / sys.int_total as f32
            } else {
                0.0
            };
            let ps_frac = if sys.psram_total > 0 {
                psram_used as f32 / sys.psram_total as f32
            } else {
                0.0
            };
            let app_frac = if sys.part_bytes > 0 {
                sys.app_bytes as f32 / sys.part_bytes as f32
            } else {
                0.0
            };

            if !show_details {
                ui.horizontal_wrapped(|ui| {
                    proto_pill_text(
                        ui,
                        "HOT SRAM",
                        &format!("{}{}/{} ({:.0}%)", int_u_v, int_u_u, format!("{}{}", int_t_v, int_t_u), int_frac * 100.0),
                        if int_frac > 0.85 { ACCENT_RED } else { ACCENT_CYAN },
                    );
                    proto_pill_text(
                        ui,
                        "PSRAM BURST",
                        &format!("{}{}/{} ({:.1}%)", ps_u_v, ps_u_u, format!("{}{}", ps_t_v, ps_t_u), ps_frac * 100.0),
                        ACCENT_EMERALD,
                    );
                    proto_pill_text(
                        ui,
                        "FLASH",
                        &format!("{:.0}%", app_frac * 100.0),
                        if app_frac > 0.85 { ACCENT_AMBER } else { ACCENT_VIOLET },
                    );
                    proto_pill_text(
                        ui,
                        "POOL",
                        &format!("{}/{}", sys.usb_pool_free, sys.usb_pool_total),
                        if sys.usb_pool_free < 16 { ACCENT_AMBER } else { ACCENT_CYAN },
                    );
                    proto_pill(ui, "NAT", sys.nat_active as u64, ACCENT_EMERALD);
                });
                return;
            }

            ui.columns(3, |cols| {
                resource_bar_card(
                    &mut cols[0],
                    "HOT SRAM (DMA)",
                    &format!("{:.0}%", int_frac * 100.0),
                    &format!("{}{} / {}{}", int_u_v, int_u_u, int_t_v, int_t_u),
                    &format!("min:{}{} blk:{}{} dma:{}{}", int_min_v, int_min_u, int_blk_v, int_blk_u, dma_v, dma_u),
                    int_frac,
                    if int_frac > 0.85 { ACCENT_RED } else { ACCENT_CYAN },
                );
                resource_bar_card(
                    &mut cols[1],
                    "COLD PSRAM (BURST)",
                    &format!("{:.1}%", ps_frac * 100.0),
                    &format!("{}{} / {}{}", ps_u_v, ps_u_u, ps_t_v, ps_t_u),
                    &format!("min-free:{}{}", ps_min_v, ps_min_u),
                    ps_frac,
                    ACCENT_EMERALD,
                );
                resource_bar_card(
                    &mut cols[2],
                    "ROM / FLASH",
                    &format!("{:.0}%", app_frac * 100.0),
                    &format!("{}{} / {}{}", app_v, app_u, part_v, part_u),
                    &format!("free:{}{} | chip:{}{}", pfree_v, pfree_u, fl_v, fl_u),
                    app_frac,
                    if app_frac > 0.85 { ACCENT_AMBER } else { ACCENT_VIOLET },
                );
            });

            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                proto_pill(
                    ui,
                    "POOL FREE",
                    sys.usb_pool_free as u64,
                    if sys.usb_pool_free < 16 { ACCENT_AMBER } else { ACCENT_CYAN },
                );
                proto_pill(
                    ui,
                    "POOL CAP",
                    sys.usb_pool_total as u64,
                    TEXT_MUTED,
                );
                proto_pill(
                    ui,
                    "DROPS",
                    sys.pool_drops as u64,
                    if sys.pool_drops > 0 { ACCENT_RED } else { ACCENT_EMERALD },
                );
                proto_pill(ui, "NAT ACTIVE", sys.nat_active as u64, ACCENT_EMERALD);
                proto_pill(
                    ui,
                    "STACK URX",
                    sys.urx_stack_hwm as u64,
                    if sys.urx_stack_hwm > 0 && sys.urx_stack_hwm < 768 { ACCENT_AMBER } else { ACCENT_CYAN },
                );
                proto_pill(
                    ui,
                    "UTX",
                    sys.utx_stack_hwm as u64,
                    if sys.utx_stack_hwm > 0 && sys.utx_stack_hwm < 768 { ACCENT_AMBER } else { ACCENT_CYAN },
                );
                proto_pill(
                    ui,
                    "CTRL",
                    sys.main_stack_hwm as u64,
                    if sys.main_stack_hwm > 0 && sys.main_stack_hwm < 768 { ACCENT_AMBER } else { ACCENT_CYAN },
                );
            });
        });
    toggled
}

pub fn latency_plot(ui: &mut Ui, samples: &VecDeque<f64>, plot_height: f32) {
    let has_samples = !samples.is_empty();
    let min_us = samples.iter().copied().fold(f64::INFINITY, f64::min);
    let max_us = samples.iter().copied().fold(0.0_f64, f64::max);
    let avg_us = if has_samples {
        samples.iter().sum::<f64>() / samples.len() as f64
    } else {
        0.0
    };

    Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            split_row(
                ui,
                18.0,
                |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new("REAL-TIME BRIDGE LATENCY (μs)")
                                .size(10.5)
                                .strong()
                                .monospace()
                                .color(TEXT_MUTED),
                        )
                        .truncate(),
                    );
                },
                |ui| {
                    if has_samples {
                        ui.label(
                            RichText::new(format!("PEAK: {:.0}μs", max_us))
                                .size(10.0)
                                .monospace()
                                .color(ACCENT_VIOLET),
                        );
                        ui.label(
                            RichText::new(format!("AVG: {:.0}μs", avg_us))
                                .size(10.0)
                                .monospace()
                                .color(TEXT_MUTED),
                        );
                        ui.label(
                            RichText::new(format!(
                                "MIN: {:.0}μs",
                                if min_us.is_finite() { min_us } else { 0.0 }
                            ))
                            .size(10.0)
                            .monospace()
                            .color(ACCENT_EMERALD),
                        );
                    }
                },
            );
            ui.add_space(6.0);

            let points: PlotPoints = samples
                .iter()
                .enumerate()
                .map(|(idx, val)| [idx as f64, *val])
                .collect();

            Plot::new("optifi_latency_plot")
                .show_axes([false, true])
                .show_grid([false, true])
                .allow_drag(false)
                .allow_zoom(false)
                .allow_scroll(false)
                .include_y(0.0)
                .height(plot_height.max(130.0))
                .show(ui, |plot_ui| {
                    plot_ui.line(Line::new(points).color(ACCENT_CYAN).width(2.5_f32));
                });
        });
}

fn proto_pill_text(ui: &mut Ui, name: &str, value: &str, color: Color32) {
    Frame::none()
        .fill(Color32::from_rgb(20, 24, 34))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(44, 50, 68)))
        .rounding(Rounding::same(5.0))
        .inner_margin(Margin::symmetric(7.0, 3.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(RichText::new(name).size(9.2).strong().monospace().color(color));
                ui.label(
                    RichText::new(value)
                        .size(9.2)
                        .strong()
                        .monospace()
                        .color(TEXT_PRIMARY),
                );
            });
        });
}

fn proto_pill(ui: &mut Ui, name: &str, count: u64, color: Color32) {
    proto_pill_text(ui, name, &count.to_string(), color);
}

pub fn packet_details_panel(
    ui: &mut Ui,
    stats: &PacketStats,
    events: &VecDeque<PacketEvent>,
    show_trace: bool,
) -> bool {
    let mut toggled = false;

    Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let inline_pills = ui.available_width() >= 560.0;
            split_row(
                ui,
                22.0,
                |ui| {
                    ui.label(
                        RichText::new("PROTOCOLS")
                            .size(10.0)
                            .strong()
                            .monospace()
                            .color(TEXT_MUTED),
                    );
                    if inline_pills {
                        ui.add_space(4.0);
                        proto_pill(ui, "TCP", stats.tcp, ACCENT_CYAN);
                        proto_pill(ui, "UDP", stats.udp, ACCENT_EMERALD);
                        proto_pill(ui, "DNS", stats.dns, ACCENT_CYAN);
                        proto_pill(ui, "ICMP", stats.icmp, ACCENT_VIOLET);
                        proto_pill(ui, "ARP", stats.arp, ACCENT_AMBER);
                        proto_pill(ui, "DROP", stats.dropped, ACCENT_RED);
                    }
                },
                |ui| {
                    if ui
                        .button(
                            RichText::new(if show_trace { "HIDE [P]" } else { "TRACE [P]" })
                                .size(9.5)
                                .monospace()
                                .color(ACCENT_CYAN),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        toggled = true;
                    }
                },
            );
            if !inline_pills {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    proto_pill(ui, "TCP", stats.tcp, ACCENT_CYAN);
                    proto_pill(ui, "UDP", stats.udp, ACCENT_EMERALD);
                    proto_pill(ui, "DNS", stats.dns, ACCENT_CYAN);
                    proto_pill(ui, "ICMP", stats.icmp, ACCENT_VIOLET);
                    proto_pill(ui, "ARP", stats.arp, ACCENT_AMBER);
                    proto_pill(ui, "DROP", stats.dropped, ACCENT_RED);
                });
            }

            if show_trace {
                ui.add_space(6.0);
                Frame::none()
                    .fill(BG_CONSOLE)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(Margin::same(8.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        egui::ScrollArea::vertical()
                            .max_height(105.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if events.is_empty() {
                                    ui.label(
                                        RichText::new("No packet events captured yet...")
                                            .size(9.5)
                                            .italics()
                                            .monospace()
                                            .color(TEXT_MUTED),
                                    );
                                } else {
                                    for ev in events {
                                        let dir_color = if ev.direction == "TX" {
                                            ACCENT_CYAN
                                        } else {
                                            ACCENT_EMERALD
                                        };
                                        let ports = if ev.src_port > 0 || ev.dst_port > 0 {
                                            format!(":{} -> :{}", ev.src_port, ev.dst_port)
                                        } else {
                                            String::new()
                                        };
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(&ev.direction)
                                                    .size(9.5)
                                                    .strong()
                                                    .monospace()
                                                    .color(dir_color),
                                            );
                                            ui.label(
                                                RichText::new(format!("{:<5}", ev.proto))
                                                    .size(9.5)
                                                    .strong()
                                                    .monospace()
                                                    .color(ACCENT_VIOLET),
                                            );
                                            ui.label(
                                                RichText::new(format!("{:>4} B", ev.bytes))
                                                    .size(9.5)
                                                    .monospace()
                                                    .color(TEXT_PRIMARY),
                                            );
                                            if !ports.is_empty() {
                                                ui.label(
                                                    RichText::new(ports)
                                                        .size(9.5)
                                                        .monospace()
                                                        .color(TEXT_MUTED),
                                                );
                                            }
                                        });
                                    }
                                }
                            });
                    });
            }
        });

    toggled
}
