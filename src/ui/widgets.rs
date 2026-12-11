// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use egui::{Color32, Frame, Margin, RichText, Rounding, Stroke, Ui};
use egui_plot::{Line, Plot, PlotPoints};
use std::collections::VecDeque;

use crate::ipc::protocol::DriverPreset;
use crate::ui::theme::{
    ACCENT_CYAN, ACCENT_EMERALD, ACCENT_RED, BG_CARD, BORDER_CYAN, BORDER_EMERALD, BORDER_RED,
    BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
};

pub fn status_badge(ui: &mut Ui, label: &str, active: bool) {
    let (bg, border, text_color) = if active {
        (
            Color32::from_rgba_premultiplied(6, 78, 92, 40),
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

pub fn stat_tile(ui: &mut Ui, label: &str, value: String, unit: &str, unit_color: Color32) {
    Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(16.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(label)
                    .size(10.0)
                    .strong()
                    .monospace()
                    .color(TEXT_MUTED),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(value)
                        .size(26.0)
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
        });
}

pub fn status_panel(ui: &mut Ui, label: &str, value: &str, active: bool) {
    let (bg, border, label_color) = if active {
        (
            Color32::from_rgba_premultiplied(6, 60, 45, 36),
            BORDER_EMERALD,
            ACCENT_EMERALD,
        )
    } else {
        (BG_CARD, BORDER_SUBTLE, TEXT_MUTED)
    };

    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(14.0))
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
                    .size(12.0)
                    .strong()
                    .monospace()
                    .color(if active { TEXT_PRIMARY } else { TEXT_MUTED }),
            );
        });
}

pub fn preset_card(ui: &mut Ui, preset: DriverPreset, active: bool) -> bool {
    let (bg, border, title_color) = if active {
        (
            Color32::from_rgba_premultiplied(8, 60, 74, 64),
            BORDER_CYAN,
            ACCENT_CYAN,
        )
    } else {
        (BG_CARD, BORDER_SUBTLE, TEXT_PRIMARY)
    };

    let response = Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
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
                if active {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(">").strong().monospace().color(ACCENT_CYAN));
                    });
                }
            });
            ui.label(
                RichText::new(preset.description())
                    .size(10.0)
                    .monospace()
                    .color(TEXT_MUTED),
            );
        })
        .response
        .interact(egui::Sense::click());

    response.clicked()
}

pub fn latency_plot(ui: &mut Ui, samples: &VecDeque<f64>) {
    Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(16.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new("REAL-TIME BRIDGE LATENCY (μs)")
                    .size(11.0)
                    .strong()
                    .monospace()
                    .color(TEXT_MUTED),
            );
            ui.add_space(8.0);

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
                .height(ui.available_height().max(220.0))
                .show(ui, |plot_ui| {
                    plot_ui.line(Line::new(points).color(ACCENT_CYAN).width(2.5));
                });
        });
}
