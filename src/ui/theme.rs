// Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
// Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
// External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.

use egui::{Color32, Rounding, Stroke, Visuals};

pub const BG_PRIMARY: Color32 = Color32::from_rgb(7, 8, 12);
pub const BG_CARD: Color32 = Color32::from_rgb(16, 17, 25);
pub const BG_CARD_HOVER: Color32 = Color32::from_rgb(24, 27, 38);
pub const BG_CONSOLE: Color32 = Color32::from_rgb(5, 6, 10);

pub const BORDER_SUBTLE: Color32 = Color32::from_rgba_premultiplied(255, 255, 255, 24);
pub const BORDER_CYAN: Color32 = Color32::from_rgba_premultiplied(34, 211, 238, 145);
pub const BORDER_EMERALD: Color32 = Color32::from_rgba_premultiplied(52, 211, 153, 90);
pub const BORDER_AMBER: Color32 = Color32::from_rgba_premultiplied(251, 191, 36, 120);
pub const BORDER_RED: Color32 = Color32::from_rgba_premultiplied(239, 68, 68, 140);

pub const ACCENT_CYAN: Color32 = Color32::from_rgb(34, 211, 238);
pub const ACCENT_EMERALD: Color32 = Color32::from_rgb(52, 211, 153);
pub const ACCENT_VIOLET: Color32 = Color32::from_rgb(167, 139, 250);
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(251, 191, 36);
pub const ACCENT_RED: Color32 = Color32::from_rgb(248, 113, 113);

pub const TEXT_PRIMARY: Color32 = Color32::WHITE;
pub const TEXT_MUTED: Color32 = Color32::from_rgb(138, 143, 158);

pub fn apply_cyber_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = BG_PRIMARY;
    visuals.window_fill = BG_PRIMARY;
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0);
    visuals.widgets.inactive.bg_fill = BG_CARD;
    visuals.widgets.hovered.bg_fill = BG_CARD_HOVER;
    visuals.widgets.active.bg_fill = Color32::from_rgb(14, 48, 62);
    ctx.set_visuals(visuals);
}
