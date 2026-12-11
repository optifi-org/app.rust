// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use egui::{Color32, CursorIcon, Frame, Margin, Pos2, RichText, Rounding, Sense, Stroke, Ui, UiBuilder};
use egui_plot::{Line, Plot, PlotPoints};
use std::collections::VecDeque;
use std::f32::consts::PI;

use crate::ipc::protocol::{DriverPreset, PacketEvent, PacketStats};
use crate::ui::theme::{
    ACCENT_AMBER, ACCENT_CYAN, ACCENT_EMERALD, ACCENT_RED, ACCENT_VIOLET, BG_CARD, BG_CARD_HOVER,
    BG_CONSOLE, BORDER_AMBER, BORDER_CYAN, BORDER_EMERALD, BORDER_RED, BORDER_SUBTLE, TEXT_MUTED,
    TEXT_PRIMARY,
};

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
            Color32::from_rgba_premultiplied(6, 78, 92, 50),
            BORDER_CYAN,
            ACCENT_CYAN,
        )
    } else {
        (
            Color32::from_rgba_premultiplied(90, 18, 26, 40),
            BORDER_RED,
            ACCENT_RED,
        )
    };

    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .rounding(Rounding::same(4.0))
        .inner_margin(Margin::symmetric(10.0, 4.0))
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
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(14.0))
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
            Color32::from_rgba_premultiplied(6, 60, 45, 40),
            BORDER_EMERALD,
            ACCENT_EMERALD,
        )
    } else if warn {
        (
            Color32::from_rgba_premultiplied(60, 42, 6, 36),
            BORDER_AMBER,
            ACCENT_AMBER,
        )
    } else {
        (BG_CARD, BORDER_SUBTLE, TEXT_MUTED)
    };

    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(label)
                    .size(10.0)
                    .strong()
                    .monospace()
                    .color(label_color),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(value)
                    .size(11.0)
                    .strong()
                    .monospace()
                    .color(if active || warn { TEXT_PRIMARY } else { TEXT_MUTED }),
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
                        Color32::from_rgba_premultiplied(8, 60, 74, 80),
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
                    .stroke(Stroke::new(if active { 1.5 } else { 1.0 }, border))
                    .rounding(Rounding::same(8.0))
                    .inner_margin(Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(preset.label())
                                    .size(12.0)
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
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(preset.description())
                                .size(10.0)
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
    let (rect, _resp) = ui.allocate_exact_size(egui::vec2(104.0, 96.0), Sense::hover());
    let center = Pos2::new(rect.center().x, rect.center().y + 4.0);
    let radius = 38.0;
    let start_deg = 135.0_f32;
    let sweep_deg = 270.0_f32;

    let painter = ui.painter();
    let segments = 32;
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

    draw_arc(1.0, Color32::from_rgb(30, 41, 59), 6.0);
    let arc_color = if pct > 0.6 {
        ACCENT_CYAN
    } else if pct > 0.25 {
        ACCENT_AMBER
    } else {
        ACCENT_RED
    };
    draw_arc(pct, arc_color, 6.0);

    painter.text(
        Pos2::new(center.x, center.y - 4.0),
        egui::Align2::CENTER_CENTER,
        value.to_string(),
        egui::FontId::monospace(18.0),
        TEXT_PRIMARY,
    );
    painter.text(
        Pos2::new(center.x, center.y + 13.0),
        egui::Align2::CENTER_CENTER,
        format!("/ {}", max),
        egui::FontId::monospace(9.0),
        TEXT_MUTED,
    );
}

pub fn latency_plot(ui: &mut Ui, samples: &VecDeque<f64>) {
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
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(14.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("REAL-TIME BRIDGE LATENCY (μs)")
                        .size(11.0)
                        .strong()
                        .monospace()
                        .color(TEXT_MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
                });
            });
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
                .height(175.0)
                .show(ui, |plot_ui| {
                    plot_ui.line(Line::new(points).color(ACCENT_CYAN).width(2.5));
                });
        });
}

fn proto_pill(ui: &mut Ui, name: &str, count: u64, color: Color32) {
    Frame::none()
        .fill(Color32::from_rgba_premultiplied(255, 255, 255, 8))
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .rounding(Rounding::same(5.0))
        .inner_margin(Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(name).size(10.0).strong().monospace().color(color));
                ui.label(
                    RichText::new(count.to_string())
                        .size(10.0)
                        .strong()
                        .monospace()
                        .color(TEXT_PRIMARY),
                );
            });
        });
}

pub fn packet_details_panel(ui: &mut Ui, stats: &PacketStats, events: &VecDeque<PacketEvent>) {
    Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("PACKET & PROTOCOL TELEMETRY")
                        .size(11.0)
                        .strong()
                        .monospace()
                        .color(TEXT_MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    proto_pill(ui, "DROP", stats.dropped, ACCENT_RED);
                    proto_pill(ui, "OTHER", stats.other, TEXT_MUTED);
                    proto_pill(ui, "IPV6", stats.ipv6, TEXT_MUTED);
                    proto_pill(ui, "ARP", stats.arp, ACCENT_AMBER);
                    proto_pill(ui, "ICMP", stats.icmp, ACCENT_VIOLET);
                    proto_pill(ui, "DNS", stats.dns, ACCENT_CYAN);
                    proto_pill(ui, "UDP", stats.udp, ACCENT_EMERALD);
                    proto_pill(ui, "TCP", stats.tcp, ACCENT_CYAN);
                });
            });

            ui.add_space(8.0);
            Frame::none()
                .fill(BG_CONSOLE)
                .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                .rounding(Rounding::same(6.0))
                .inner_margin(Margin::same(8.0))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .max_height(130.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if events.is_empty() {
                                ui.label(
                                    RichText::new("No packet events captured yet...")
                                        .size(10.0)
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
                                                .size(10.0)
                                                .strong()
                                                .monospace()
                                                .color(dir_color),
                                        );
                                        ui.label(
                                            RichText::new(format!("{:<5}", ev.proto))
                                                .size(10.0)
                                                .strong()
                                                .monospace()
                                                .color(ACCENT_VIOLET),
                                        );
                                        ui.label(
                                            RichText::new(format!("{:>4} B", ev.bytes))
                                                .size(10.0)
                                                .monospace()
                                                .color(TEXT_PRIMARY),
                                        );
                                        if !ports.is_empty() {
                                            ui.label(
                                                RichText::new(ports)
                                                    .size(10.0)
                                                    .monospace()
                                                    .color(TEXT_MUTED),
                                            );
                                        }
                                    });
                                }
                            }
                        });
                });
        });
}
