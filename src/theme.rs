//! theme.rs — Centralized semantic design tokens and custom egui drawing primitives.

use eframe::egui::{self, Color32, Pos2, Rounding, Stroke, Vec2};

// Semantic surface & text palette
pub const BG_CANVAS: Color32 = Color32::from_rgb(11, 15, 23);
pub const BG_SURFACE: Color32 = Color32::from_rgb(18, 24, 36);
pub const BG_SURFACE_ALT: Color32 = Color32::from_rgb(24, 33, 50);
pub const BG_INPUT: Color32 = Color32::from_rgb(9, 13, 20);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(35, 46, 66);
pub const BORDER_BRIGHT: Color32 = Color32::from_rgb(54, 72, 102);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(148, 163, 184);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(100, 116, 139);

// Semantic accent colors
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(0, 229, 255);
pub const ACCENT_CYAN_DARK: Color32 = Color32::from_rgb(7, 22, 32);
pub const ACCENT_EMERALD: Color32 = Color32::from_rgb(16, 185, 129);
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 158, 11);
pub const ACCENT_ROSE: Color32 = Color32::from_rgb(244, 63, 94);

/// Applies consistent dark-obsidian styling across all egui widgets.
pub fn configure_egui_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    let mut visuals = egui::Visuals::dark();

    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = BG_SURFACE;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0, 229, 255, 55);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_CYAN);

    let rounding = Rounding::same(8.0);
    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.rounding = rounding;

    visuals.widgets.inactive.bg_fill = BG_SURFACE_ALT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.rounding = rounding;

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(33, 45, 68);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_BRIGHT);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.2_f32, Color32::WHITE);
    visuals.widgets.hovered.rounding = rounding;

    visuals.widgets.active.bg_fill = Color32::from_rgb(42, 58, 86);
    visuals.widgets.active.bg_stroke = Stroke::new(1.2_f32, ACCENT_CYAN);
    visuals.widgets.active.fg_stroke = Stroke::new(1.2_f32, Color32::WHITE);
    visuals.widgets.active.rounding = rounding;

    style.visuals = visuals;
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    ctx.set_style(style);
}

/// Standard elevated card container.
pub fn card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(BG_SURFACE)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::same(14.0))
}

/// Draws a small status pill badge with soft tinted background.
pub fn status_pill(ui: &mut egui::Ui, label: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 26);
    let border = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 95);
    egui::Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(20.0))
        .inner_margin(egui::Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).size(11.0).color(color).strong());
        });
}

/// Draws a smooth circular arc polyline for animated progress & processing rings.
pub fn draw_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_angle: f32,
    sweep_angle: f32,
    stroke: Stroke,
) {
    const SEGMENTS: usize = 36;
    let mut points = Vec::with_capacity(SEGMENTS + 1);
    for i in 0..=SEGMENTS {
        let t = i as f32 / SEGMENTS as f32;
        let ang = start_angle + t * sweep_angle;
        points.push(Pos2::new(
            center.x + radius * ang.cos(),
            center.y + radius * ang.sin(),
        ));
    }
    painter.add(egui::Shape::line(points, stroke));
}
