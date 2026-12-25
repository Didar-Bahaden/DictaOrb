//! ui_pet.rs — True circular, smoothly draggable floating 3D Pet overlay.

use eframe::egui::{self, Color32, Pos2, Rounding, Stroke, Vec2};

use crate::theme::{
    self, ACCENT_AMBER, ACCENT_CYAN, ACCENT_EMERALD, ACCENT_ROSE, BG_SURFACE, BG_SURFACE_ALT,
    BORDER_BRIGHT, BORDER_SUBTLE, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::types::{PetMood, PET_DISC_RADIUS};

/// Actions emitted by the Circular Pet overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PetAction {
    None,
    ToggleRecording,
    CancelRecording,
    OpenLauncher,
    Quit,
}

/// Renders the borderless circular Pet widget with 60fps dragging and reactive state rings.
pub fn render_pet_circle(
    ctx: &egui::Context,
    mood: PetMood,
    audio_level: f32,
    elapsed_secs: f32,
    pet_texture: Option<&egui::TextureHandle>,
) -> PetAction {
    let mut action = PetAction::None;

    let transparent_frame = egui::Frame::none().fill(Color32::TRANSPARENT);
    egui::CentralPanel::default()
        .frame(transparent_frame)
        .show(ctx, |ui| {
            let full_rect = ui.max_rect();
            let c = full_rect.center();
            let disc_r = PET_DISC_RADIUS;
            let is_area_hovered = ui.rect_contains_pointer(full_rect);

            // 1. Primary Circle Interaction (Drag + Left-Click + Right-Click Context Menu)
            let circle_rect = egui::Rect::from_center_size(c, Vec2::splat(disc_r * 2.0));
            let circle_resp = ui.interact(
                circle_rect,
                ui.id().with("pet_circle_orb"),
                egui::Sense::click_and_drag(),
            );

            if circle_resp.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            } else if circle_resp.clicked_by(egui::PointerButton::Primary) {
                action = PetAction::ToggleRecording;
            }

            if circle_resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::Grab);
            }

            circle_resp.context_menu(|ui| {
                let toggle_label = match mood {
                    PetMood::Idle => "Start Listening (F8)",
                    PetMood::Listening => "Stop & Type (F8)",
                    PetMood::Processing => "Transcribing...",
                    PetMood::Typing => "Typing...",
                };
                if ui.button(toggle_label).clicked() {
                    action = PetAction::ToggleRecording;
                    ui.close_menu();
                }
                if mood == PetMood::Listening && ui.button("Cancel Recording (Esc)").clicked() {
                    action = PetAction::CancelRecording;
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Open Desktop Launcher").clicked() {
                    action = PetAction::OpenLauncher;
                    ui.close_menu();
                }
                if ui.button("Quit DictaOrb").clicked() {
                    action = PetAction::Quit;
                    ui.close_menu();
                }
            });

            // 2. Paint Outer Ambient Halo & Audio Ripple
            let painter = ui.painter();
            let ring_color = match mood {
                PetMood::Idle => {
                    if is_area_hovered {
                        ACCENT_CYAN
                    } else {
                        Color32::from_rgb(72, 118, 145)
                    }
                }
                PetMood::Listening => ACCENT_EMERALD,
                PetMood::Processing => ACCENT_AMBER,
                PetMood::Typing => ACCENT_EMERALD,
            };

            match mood {
                PetMood::Idle => {
                    let breath = (elapsed_secs * 2.2).sin() * 0.5 + 0.5;
                    let halo_alpha = if is_area_hovered {
                        48
                    } else {
                        (14.0 + breath * 14.0) as u8
                    };
                    painter.circle_filled(
                        c,
                        disc_r + 5.0,
                        Color32::from_rgba_unmultiplied(
                            ACCENT_CYAN.r(),
                            ACCENT_CYAN.g(),
                            ACCENT_CYAN.b(),
                            halo_alpha,
                        ),
                    );
                }
                PetMood::Listening => {
                    let pulse = (audio_level * 3.8).clamp(0.0, 1.0);
                    let ripple_r = disc_r + 4.0 + pulse * 10.0;
                    painter.circle_filled(
                        c,
                        ripple_r,
                        Color32::from_rgba_unmultiplied(
                            ACCENT_EMERALD.r(),
                            ACCENT_EMERALD.g(),
                            ACCENT_EMERALD.b(),
                            38,
                        ),
                    );
                    painter.circle_stroke(
                        c,
                        ripple_r + 2.0,
                        Stroke::new(
                            1.2_f32,
                            Color32::from_rgba_unmultiplied(
                                ACCENT_EMERALD.r(),
                                ACCENT_EMERALD.g(),
                                ACCENT_EMERALD.b(),
                                (60.0 + pulse * 120.0) as u8,
                            ),
                        ),
                    );
                }
                PetMood::Processing => {
                    painter.circle_filled(
                        c,
                        disc_r + 5.0,
                        Color32::from_rgba_unmultiplied(
                            ACCENT_AMBER.r(),
                            ACCENT_AMBER.g(),
                            ACCENT_AMBER.b(),
                            28,
                        ),
                    );
                }
                PetMood::Typing => {
                    painter.circle_filled(
                        c,
                        disc_r + 6.0,
                        Color32::from_rgba_unmultiplied(
                            ACCENT_EMERALD.r(),
                            ACCENT_EMERALD.g(),
                            ACCENT_EMERALD.b(),
                            46,
                        ),
                    );
                }
            }

            // 3. Translucent Dark Obsidian Glass Circle Backdrop
            painter.circle_filled(c, disc_r, Color32::from_rgba_unmultiplied(12, 16, 26, 232));
            painter.circle_stroke(
                c,
                disc_r - 1.5,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 22)),
            );

            // 4. Animated 3D DictaOrb Character Face Inside Circle
            if let Some(tex) = pet_texture {
                let avatar_size = Vec2::splat(disc_r * 1.62);
                let img_rect = egui::Rect::from_center_size(c, avatar_size);
                egui::Image::new(tex)
                    .rounding(Rounding::same(disc_r * 0.81))
                    .paint_at(ui, img_rect);
            }

            // 5. Crisp Perimeter State Ring (or Spinning Processing Arc)
            if mood == PetMood::Processing {
                painter.circle_stroke(
                    c,
                    disc_r,
                    Stroke::new(
                        2.0_f32,
                        Color32::from_rgba_unmultiplied(
                            ACCENT_AMBER.r(),
                            ACCENT_AMBER.g(),
                            ACCENT_AMBER.b(),
                            55,
                        ),
                    ),
                );
                theme::draw_arc(
                    painter,
                    c,
                    disc_r,
                    elapsed_secs * 4.2,
                    2.2,
                    Stroke::new(3.0_f32, ACCENT_AMBER),
                );
            } else {
                let stroke_w = if mood == PetMood::Idle && !is_area_hovered {
                    1.8_f32
                } else {
                    2.6_f32
                };
                painter.circle_stroke(c, disc_r, Stroke::new(stroke_w, ring_color));
            }

            // 6. Subtle Corner Launcher Badge & Bottom Compact Status Pill (Hover or Active)
            if is_area_hovered || mood != PetMood::Idle {
                let pill_rect = egui::Rect::from_center_size(
                    Pos2::new(c.x, c.y + disc_r + 11.0),
                    Vec2::new(68.0, 17.0),
                );
                painter.rect_filled(
                    pill_rect,
                    Rounding::same(9.0),
                    Color32::from_rgba_unmultiplied(11, 15, 23, 235),
                );
                painter.rect_stroke(
                    pill_rect,
                    Rounding::same(9.0),
                    Stroke::new(1.0_f32, BORDER_SUBTLE),
                );
                painter.text(
                    pill_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    mood.compact_label(),
                    egui::FontId::proportional(10.0),
                    if mood == PetMood::Idle {
                        TEXT_SECONDARY
                    } else {
                        ring_color
                    },
                );
            }

            if is_area_hovered {
                // Top-Right Micro Launcher Button
                let corner_center = Pos2::new(c.x + disc_r * 0.78, c.y - disc_r * 0.78);
                let corner_rect = egui::Rect::from_center_size(corner_center, Vec2::splat(22.0));
                let corner_resp = ui
                    .interact(
                        corner_rect,
                        ui.id().with("pet_open_launcher"),
                        egui::Sense::click(),
                    )
                    .on_hover_text("Open Desktop Launcher");

                let btn_fill = if corner_resp.hovered() {
                    BG_SURFACE_ALT
                } else {
                    BG_SURFACE
                };
                let btn_border = if corner_resp.hovered() {
                    ACCENT_CYAN
                } else {
                    BORDER_BRIGHT
                };
                painter.circle_filled(corner_center, 11.0, btn_fill);
                painter.circle_stroke(corner_center, 11.0, Stroke::new(1.2_f32, btn_border));

                // Clean 3-bar menu lines inside the badge
                let line_col = if corner_resp.hovered() {
                    ACCENT_CYAN
                } else {
                    TEXT_PRIMARY
                };
                for dy in [-3.0f32, 0.0, 3.0] {
                    painter.line_segment(
                        [
                            Pos2::new(corner_center.x - 4.5, corner_center.y + dy),
                            Pos2::new(corner_center.x + 4.5, corner_center.y + dy),
                        ],
                        Stroke::new(1.4_f32, line_col),
                    );
                }

                if corner_resp.clicked() {
                    action = PetAction::OpenLauncher;
                }

                // Bottom-Right Quick Cancel button while Listening
                if mood == PetMood::Listening {
                    let cancel_center = Pos2::new(c.x - disc_r * 0.78, c.y - disc_r * 0.78);
                    let cancel_rect =
                        egui::Rect::from_center_size(cancel_center, Vec2::splat(22.0));
                    let cancel_resp = ui
                        .interact(
                            cancel_rect,
                            ui.id().with("pet_cancel"),
                            egui::Sense::click(),
                        )
                        .on_hover_text("Cancel Recording (Esc)");

                    painter.circle_filled(cancel_center, 11.0, BG_SURFACE);
                    painter.circle_stroke(cancel_center, 11.0, Stroke::new(1.2_f32, ACCENT_ROSE));
                    painter.line_segment(
                        [
                            cancel_center + Vec2::new(-3.5, -3.5),
                            cancel_center + Vec2::new(3.5, 3.5),
                        ],
                        Stroke::new(1.5_f32, ACCENT_ROSE),
                    );
                    painter.line_segment(
                        [
                            cancel_center + Vec2::new(3.5, -3.5),
                            cancel_center + Vec2::new(-3.5, 3.5),
                        ],
                        Stroke::new(1.5_f32, ACCENT_ROSE),
                    );
                    if cancel_resp.clicked() {
                        action = PetAction::CancelRecording;
                    }
                }
            }
        });

    action
}
