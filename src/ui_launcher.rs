//! ui_launcher.rs — Guided Desktop Companion & Hybrid Hardware-Aware Model Browser.

use eframe::egui::{self, Color32, Pos2, Rounding, Stroke, Vec2};
use std::collections::HashMap;

use crate::hardware::{HardwareFit, HardwareProfile};
use crate::theme::{
    self, ACCENT_AMBER, ACCENT_CYAN, ACCENT_CYAN_DARK, ACCENT_EMERALD, ACCENT_ROSE, BG_CANVAS,
    BG_INPUT, BG_SURFACE_ALT, BORDER_BRIGHT, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
};
use crate::types::{DownloadState, LanguageMode, ModelSpec, PetMood};

/// Active tab inside the Speech Model Browser card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelTab {
    Curated,
    Search,
}

/// Actions emitted by the Launcher view for the app coordinator to handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LauncherAction {
    None,
    Minimize,
    Close,
    LaunchPet,
    SelectModel(String),
    DownloadModel(ModelSpec),
    DeleteModel(String),
    SwitchTab(ModelTab),
    SearchModels(String),
    SetLanguage(LanguageMode),
}

/// Read-only snapshot passed into the Launcher renderer.
pub struct LauncherViewState<'a> {
    pub mood: PetMood,
    pub hardware: HardwareProfile,
    pub language: LanguageMode,
    pub active_tab: ModelTab,
    pub selected_model_id: &'a str,
    pub curated_models: &'a [ModelSpec],
    pub search_results: &'a [ModelSpec],
    pub is_searching: bool,
    pub model_states: &'a HashMap<String, DownloadState>,
    pub mic_device_name: Option<&'a str>,
    pub audio_level: f32,
    pub status_message: &'a str,
    pub pet_texture: Option<&'a egui::TextureHandle>,
    pub any_model_ready: bool,
    pub selected_model_ready: bool,
}

/// Renders the full Desktop Companion Launcher window and returns any triggered user action.
pub fn render_launcher(
    ctx: &egui::Context,
    state: &LauncherViewState<'_>,
    search_query: &mut String,
    test_text: &mut String,
) -> LauncherAction {
    let mut action = LauncherAction::None;

    let shell_frame = egui::Frame::none()
        .fill(BG_CANVAS)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(14.0))
        .inner_margin(egui::Margin::same(0.0));

    egui::CentralPanel::default()
        .frame(shell_frame)
        .show(ctx, |ui| {
            if let Some(tb_action) = render_titlebar(ctx, ui) {
                action = tb_action;
            }

            ui.painter().line_segment(
                [
                    Pos2::new(ui.max_rect().left() + 1.0, ui.cursor().top()),
                    Pos2::new(ui.max_rect().right() - 1.0, ui.cursor().top()),
                ],
                Stroke::new(1.0_f32, BORDER_SUBTLE),
            );

            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(18.0, 14.0))
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(260.0, ui.available_height()),
                            egui::Layout::top_down(egui::Align::Center),
                            |ui| {
                                if let Some(act) = render_hero_column(ui, state) {
                                    action = act;
                                }
                            },
                        );

                        ui.add_space(12.0);

                        ui.vertical(|ui| {
                            if let Some(act) = render_models_card(ui, state, search_query) {
                                action = act;
                            }
                            ui.add_space(10.0);
                            render_mic_check_card(ui, state);
                            ui.add_space(10.0);
                            render_sandbox_card(ui, state, test_text);
                        });
                    });
                });
        });

    action
}

fn render_titlebar(ctx: &egui::Context, ui: &mut egui::Ui) -> Option<LauncherAction> {
    let mut action = None;
    let bar_height = 44.0;
    let total_w = ui.available_width();
    let (bar_rect, _) =
        ui.allocate_exact_size(Vec2::new(total_w, bar_height), egui::Sense::hover());

    let drag_rect = egui::Rect::from_min_max(
        bar_rect.min,
        Pos2::new(bar_rect.right() - 72.0, bar_rect.bottom()),
    );
    let drag_resp = ui.interact(
        drag_rect,
        ui.id().with("win_drag"),
        egui::Sense::click_and_drag(),
    );
    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }

    let painter = ui.painter();
    let dot_center = Pos2::new(bar_rect.left() + 22.0, bar_rect.center().y);
    painter.circle_filled(dot_center, 5.0, ACCENT_CYAN);
    painter.circle_stroke(
        dot_center,
        8.5,
        Stroke::new(
            1.2_f32,
            Color32::from_rgba_unmultiplied(ACCENT_CYAN.r(), ACCENT_CYAN.g(), ACCENT_CYAN.b(), 80),
        ),
    );

    painter.text(
        Pos2::new(bar_rect.left() + 38.0, bar_rect.center().y),
        egui::Align2::LEFT_CENTER,
        "DictaOrb",
        egui::FontId::proportional(15.0),
        TEXT_PRIMARY,
    );
    painter.text(
        Pos2::new(bar_rect.left() + 112.0, bar_rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Offline Voice-to-Text Companion",
        egui::FontId::proportional(12.0),
        TEXT_MUTED,
    );

    let close_rect = egui::Rect::from_center_size(
        Pos2::new(bar_rect.right() - 24.0, bar_rect.center().y),
        Vec2::new(26.0, 26.0),
    );
    let min_rect = egui::Rect::from_center_size(
        Pos2::new(bar_rect.right() - 56.0, bar_rect.center().y),
        Vec2::new(26.0, 26.0),
    );

    let min_resp = ui.interact(min_rect, ui.id().with("win_min"), egui::Sense::click());
    if min_resp.hovered() {
        painter.rect_filled(min_rect, Rounding::same(6.0), BG_SURFACE_ALT);
    }
    painter.line_segment(
        [
            Pos2::new(min_rect.center().x - 5.0, min_rect.center().y + 2.0),
            Pos2::new(min_rect.center().x + 5.0, min_rect.center().y + 2.0),
        ],
        Stroke::new(1.6_f32, TEXT_SECONDARY),
    );
    if min_resp.clicked() {
        action = Some(LauncherAction::Minimize);
    }

    let close_resp = ui.interact(close_rect, ui.id().with("win_close"), egui::Sense::click());
    if close_resp.hovered() {
        painter.rect_filled(
            close_rect,
            Rounding::same(6.0),
            Color32::from_rgba_unmultiplied(ACCENT_ROSE.r(), ACCENT_ROSE.g(), ACCENT_ROSE.b(), 45),
        );
    }
    let c = close_rect.center();
    let cross_col = if close_resp.hovered() {
        ACCENT_ROSE
    } else {
        TEXT_SECONDARY
    };
    painter.line_segment(
        [c + Vec2::new(-4.5, -4.5), c + Vec2::new(4.5, 4.5)],
        Stroke::new(1.6_f32, cross_col),
    );
    painter.line_segment(
        [c + Vec2::new(4.5, -4.5), c + Vec2::new(-4.5, 4.5)],
        Stroke::new(1.6_f32, cross_col),
    );
    if close_resp.clicked() {
        action = Some(LauncherAction::Close);
    }

    action
}

fn render_hero_column(ui: &mut egui::Ui, state: &LauncherViewState<'_>) -> Option<LauncherAction> {
    let mut action = None;

    theme::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.add_space(6.0);

            let disc_size = 130.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(disc_size), egui::Sense::hover());
            let c = rect.center();
            let radius = 56.0;
            let painter = ui.painter();

            let ring_col = match state.mood {
                PetMood::Idle => ACCENT_CYAN,
                PetMood::Listening => ACCENT_EMERALD,
                PetMood::Processing => ACCENT_AMBER,
                PetMood::Typing => ACCENT_EMERALD,
            };

            painter.circle_filled(
                c,
                radius + 5.0,
                Color32::from_rgba_unmultiplied(ring_col.r(), ring_col.g(), ring_col.b(), 20),
            );
            painter.circle_filled(c, radius, BG_INPUT);
            painter.circle_stroke(
                c,
                radius,
                Stroke::new(
                    2.0_f32,
                    Color32::from_rgba_unmultiplied(ring_col.r(), ring_col.g(), ring_col.b(), 150),
                ),
            );

            if let Some(tex) = state.pet_texture {
                let img_rect = egui::Rect::from_center_size(c, Vec2::splat(92.0));
                egui::Image::new(tex)
                    .rounding(Rounding::same(46.0))
                    .paint_at(ui, img_rect);
            }

            ui.add_space(6.0);
            theme::status_pill(ui, state.mood.status_text(), ring_col);
            ui.add_space(12.0);
        });

        ui.separator();
        ui.add_space(8.0);

        ui.label(
            egui::RichText::new("SYSTEM READINESS")
                .size(10.5)
                .color(TEXT_MUTED)
                .strong(),
        );
        ui.add_space(8.0);

        let model_ok = state.selected_model_ready || state.any_model_ready;
        render_check_row(
            ui,
            "Voice Model",
            if model_ok { "Ready" } else { "Download Needed" },
            model_ok,
        );
        ui.add_space(6.0);

        let mic_ok = state.mic_device_name.is_some();
        render_check_row(
            ui,
            "Microphone",
            if mic_ok { "Connected" } else { "Not Found" },
            mic_ok,
        );
        ui.add_space(6.0);

        render_check_row(ui, "Global Shortcut", "F8 Active", true);
        ui.add_space(6.0);
        let compute_label = if state.hardware.gpu_backend_available {
            ("GPU Compute", "CUDA Active")
        } else {
            ("CPU Threads", "CPU Workers")
        };
        let compute_badge = if state.hardware.gpu_backend_available {
            "CUDA Active".to_string()
        } else {
            format!("{} Workers", state.hardware.recommended_threads())
        };
        render_check_row(ui, compute_label.0, &compute_badge, true);
        ui.add_space(14.0);

        let can_launch = model_ok;
        let btn_size = Vec2::new(ui.available_width(), 44.0);
        let (btn_rect, btn_resp) = ui.allocate_exact_size(
            btn_size,
            if can_launch {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );

        let painter = ui.painter();
        let (fill, text_col, stroke) = if !can_launch {
            (
                BG_SURFACE_ALT,
                TEXT_MUTED,
                Stroke::new(1.0_f32, BORDER_SUBTLE),
            )
        } else if btn_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            (
                Color32::from_rgb(56, 236, 255),
                ACCENT_CYAN_DARK,
                Stroke::new(1.0_f32, Color32::WHITE),
            )
        } else {
            (ACCENT_CYAN, ACCENT_CYAN_DARK, Stroke::NONE)
        };

        painter.rect_filled(btn_rect, Rounding::same(10.0), fill);
        if stroke != Stroke::NONE {
            painter.rect_stroke(btn_rect, Rounding::same(10.0), stroke);
        }

        let cta_label = if can_launch {
            "Launch Floating Orb"
        } else {
            "Download a Model First"
        };
        painter.text(
            btn_rect.center(),
            egui::Align2::CENTER_CENTER,
            cta_label,
            egui::FontId::proportional(14.0),
            text_col,
        );

        if can_launch && btn_resp.clicked() {
            action = Some(LauncherAction::LaunchPet);
        }

        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("Minimizes into a draggable circular overlay.")
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
        });
    });

    action
}

fn render_check_row(ui: &mut egui::Ui, label: &str, badge: &str, ok: bool) {
    let color = if ok { ACCENT_EMERALD } else { ACCENT_AMBER };
    ui.horizontal(|ui| {
        let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
        ui.painter().circle_filled(dot_rect.center(), 4.5, color);
        ui.label(egui::RichText::new(label).size(12.5).color(TEXT_PRIMARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(badge).size(11.5).color(color).strong());
        });
    });
}

fn render_models_card(
    ui: &mut egui::Ui,
    state: &LauncherViewState<'_>,
    search_query: &mut String,
) -> Option<LauncherAction> {
    let mut action = None;

    theme::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());

        // Header Row: Title + Hardware Profile Pill + Language Toggle + Tabs
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("1. Speech Model")
                    .size(14.0)
                    .color(TEXT_PRIMARY)
                    .strong(),
            );
            theme::status_pill(ui, &state.hardware.summary_badge(), TEXT_SECONDARY);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Tab Buttons (Curated vs HF Search)
                let search_active = state.active_tab == ModelTab::Search;
                let curated_active = state.active_tab == ModelTab::Curated;

                if tab_button(ui, "HF Search / URL", search_active).clicked() {
                    action = Some(LauncherAction::SwitchTab(ModelTab::Search));
                }
                if tab_button(ui, "Recommended", curated_active).clicked() {
                    action = Some(LauncherAction::SwitchTab(ModelTab::Curated));
                }

                // Language Toggle Pill
                let next_lang = match state.language {
                    LanguageMode::EnglishOnly => LanguageMode::AutoDetect,
                    LanguageMode::AutoDetect => LanguageMode::EnglishOnly,
                };
                if ui
                    .button(
                        egui::RichText::new(state.language.label())
                            .size(11.0)
                            .color(ACCENT_CYAN),
                    )
                    .on_hover_text("Click to switch between English-only and Auto-Detect multilingual")
                    .clicked()
                {
                    action = Some(LauncherAction::SetLanguage(next_lang));
                }
            });
        });

        ui.add_space(8.0);

        if state.active_tab == ModelTab::Search {
            ui.horizontal(|ui| {
                let input_w = (ui.available_width() - 92.0).max(160.0);
                let resp = ui.add_sized(
                    Vec2::new(input_w, 28.0),
                    egui::TextEdit::singleline(search_query)
                        .hint_text("Search Whisper GGML (e.g. turbo, distil, q5) or paste .bin URL..."),
                );
                let enter_pressed =
                    resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                let btn_label = if state.is_searching { "Searching..." } else { "Search" };
                let btn = ui.add_enabled(
                    !state.is_searching,
                    egui::Button::new(
                        egui::RichText::new(btn_label)
                            .size(12.0)
                            .color(TEXT_PRIMARY)
                            .strong(),
                    )
                    .min_size(Vec2::new(82.0, 28.0)),
                );
                if (btn.clicked() || enter_pressed) && !state.is_searching {
                    action = Some(LauncherAction::SearchModels(search_query.clone()));
                }
            });
            ui.add_space(6.0);
        }

        let models_to_show = match state.active_tab {
            ModelTab::Curated => state.curated_models,
            ModelTab::Search => state.search_results,
        };

        let scroll_h = if state.active_tab == ModelTab::Search {
            126.0
        } else {
            160.0
        };

        egui::ScrollArea::vertical()
            .max_height(scroll_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if models_to_show.is_empty() {
                    ui.add_space(18.0);
                    ui.vertical_centered(|ui| {
                        let msg = if state.is_searching {
                            "Querying Hugging Face Hub for compatible GGML .bin models..."
                        } else {
                            "Click Search to browse official & community Whisper GGML .bin models, or paste a direct .bin URL."
                        };
                        ui.label(egui::RichText::new(msg).size(12.0).color(TEXT_MUTED));
                    });
                } else {
                    for spec in models_to_show {
                        if let Some(row_act) = render_model_row(ui, state, spec) {
                            action = Some(row_act);
                        }
                        ui.add_space(6.0);
                    }
                }
            });
    });

    action
}

fn tab_button(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let fill = if active { BG_SURFACE_ALT } else { BG_INPUT };
    let text_col = if active { ACCENT_CYAN } else { TEXT_SECONDARY };
    let stroke = if active {
        Stroke::new(1.0_f32, ACCENT_CYAN)
    } else {
        Stroke::new(1.0_f32, BORDER_SUBTLE)
    };
    let resp = ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(11.0)
                .color(text_col)
                .strong(),
        )
        .fill(fill)
        .stroke(stroke),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn render_model_row(
    ui: &mut egui::Ui,
    state: &LauncherViewState<'_>,
    spec: &ModelSpec,
) -> Option<LauncherAction> {
    let mut action = None;
    let is_selected = state.selected_model_id == spec.id;
    let dl_state = state
        .model_states
        .get(&spec.id)
        .cloned()
        .unwrap_or(DownloadState::NotDownloaded);

    let card_bg = if is_selected {
        BG_SURFACE_ALT
    } else {
        BG_INPUT
    };
    let card_stroke = if is_selected {
        Stroke::new(1.5_f32, ACCENT_CYAN)
    } else {
        Stroke::new(1.0_f32, BORDER_SUBTLE)
    };

    egui::Frame::none()
        .fill(card_bg)
        .stroke(card_stroke)
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let select_w = (ui.available_width() - 142.0).max(200.0);
                let left_resp = ui
                    .allocate_ui_with_layout(
                        Vec2::new(select_w, 38.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let (rad_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                            let rc = rad_rect.center();
                            ui.painter().circle_stroke(
                                rc,
                                7.0,
                                Stroke::new(
                                    1.5_f32,
                                    if is_selected {
                                        ACCENT_CYAN
                                    } else {
                                        BORDER_BRIGHT
                                    },
                                ),
                            );
                            if is_selected {
                                ui.painter().circle_filled(rc, 3.8, ACCENT_CYAN);
                            }

                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(truncate_str(&spec.title, 26))
                                            .size(12.5)
                                            .color(TEXT_PRIMARY)
                                            .strong(),
                                    );
                                    theme::status_pill(ui, &spec.size_label(), TEXT_SECONDARY);

                                    if spec.size_bytes > 0 {
                                        let fit = state.hardware.evaluate_model(spec.size_bytes);
                                        let fit_col = match fit {
                                            HardwareFit::Recommended => ACCENT_EMERALD,
                                            HardwareFit::Good => ACCENT_CYAN,
                                            HardwareFit::Heavy => ACCENT_AMBER,
                                        };
                                        theme::status_pill(ui, fit.label(), fit_col);
                                    }
                                });
                                ui.label(
                                    egui::RichText::new(truncate_str(&spec.subtitle, 54))
                                        .size(11.0)
                                        .color(TEXT_SECONDARY),
                                );
                            });
                        },
                    )
                    .response
                    .interact(egui::Sense::click());

                if left_resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if left_resp.clicked() {
                    action = Some(LauncherAction::SelectModel(spec.id.clone()));
                }

                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| match dl_state {
                        DownloadState::Ready => {
                            let del_btn = ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("×").size(12.0).color(TEXT_MUTED),
                                    )
                                    .fill(BG_INPUT)
                                    .min_size(Vec2::new(22.0, 22.0)),
                                )
                                .on_hover_text("Delete local model file");
                            if del_btn.clicked() {
                                action = Some(LauncherAction::DeleteModel(spec.id.clone()));
                            }

                            if is_selected {
                                theme::status_pill(ui, "Active", ACCENT_EMERALD);
                            } else if ui.button("Use").clicked() {
                                action = Some(LauncherAction::SelectModel(spec.id.clone()));
                            }
                        }
                        DownloadState::Downloading {
                            progress,
                            downloaded_bytes,
                            total_bytes,
                        } => {
                            ui.vertical(|ui| {
                                ui.add(
                                    egui::ProgressBar::new(progress)
                                        .desired_width(120.0)
                                        .show_percentage(),
                                );
                                let label = if total_bytes > 0 {
                                    format!(
                                        "{:.1} / {:.1} MB",
                                        downloaded_bytes as f64 / 1_000_000.0,
                                        total_bytes as f64 / 1_000_000.0
                                    )
                                } else {
                                    format!("{:.1} MB", downloaded_bytes as f64 / 1_000_000.0)
                                };
                                ui.label(
                                    egui::RichText::new(label).size(10.5).color(TEXT_SECONDARY),
                                );
                            });
                        }
                        DownloadState::NotDownloaded => {
                            let dl_btn = ui.add(
                                egui::Button::new(
                                    egui::RichText::new("Download")
                                        .size(12.0)
                                        .color(TEXT_PRIMARY)
                                        .strong(),
                                )
                                .fill(BG_SURFACE_ALT),
                            );
                            if dl_btn.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if dl_btn.clicked() {
                                action = Some(LauncherAction::DownloadModel(spec.clone()));
                            }
                        }
                        DownloadState::Error(err) => {
                            let btn = ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("Retry")
                                            .size(12.0)
                                            .color(ACCENT_ROSE)
                                            .strong(),
                                    )
                                    .fill(BG_SURFACE_ALT),
                                )
                                .on_hover_text(err);
                            if btn.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if btn.clicked() {
                                action = Some(LauncherAction::DownloadModel(spec.clone()));
                            }
                        }
                    },
                );
            });
        });

    action
}

fn render_mic_check_card(ui: &mut egui::Ui, state: &LauncherViewState<'_>) {
    theme::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("2. Microphone Input Check")
                    .size(14.0)
                    .color(TEXT_PRIMARY)
                    .strong(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mic_text = state.mic_device_name.unwrap_or("No microphone detected");
                ui.label(
                    egui::RichText::new(truncate_str(mic_text, 34))
                        .size(11.0)
                        .color(if state.mic_device_name.is_some() {
                            ACCENT_EMERALD
                        } else {
                            ACCENT_ROSE
                        }),
                );
            });
        });

        ui.add_space(6.0);

        let bars = 24usize;
        let level = (state.audio_level * 4.5).clamp(0.0, 1.0);
        let active_bars = (level * bars as f32).round() as usize;

        let (meter_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), egui::Sense::hover());
        let gap = 4.0;
        let bar_w = (meter_rect.width() - gap * (bars as f32 - 1.0)) / bars as f32;

        for i in 0..bars {
            let x = meter_rect.left() + i as f32 * (bar_w + gap);
            let bar_rect = egui::Rect::from_min_size(
                Pos2::new(x, meter_rect.top()),
                Vec2::new(bar_w.max(2.0), meter_rect.height()),
            );
            let color = if i < active_bars {
                if i > 18 {
                    ACCENT_AMBER
                } else if i > 11 {
                    ACCENT_EMERALD
                } else {
                    ACCENT_CYAN
                }
            } else {
                BG_INPUT
            };
            ui.painter()
                .rect_filled(bar_rect, Rounding::same(3.0), color);
        }

        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(
                "Speak normally — bars light up live when your microphone is receiving audio.",
            )
            .size(11.0)
            .color(TEXT_MUTED),
        );
    });
}

fn render_sandbox_card(ui: &mut egui::Ui, state: &LauncherViewState<'_>, test_text: &mut String) {
    theme::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("3. Try Voice Typing Here")
                    .size(14.0)
                    .color(TEXT_PRIMARY)
                    .strong(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                theme::status_pill(ui, "Esc cancels", TEXT_SECONDARY);
                theme::status_pill(ui, "F8 starts & stops", ACCENT_CYAN);
            });
        });

        ui.add_space(6.0);

        egui::Frame::none()
            .fill(BG_INPUT)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .rounding(Rounding::same(8.0))
            .inner_margin(egui::Margin::same(8.0))
            .show(ui, |ui| {
                ui.add_sized(
                    Vec2::new(ui.available_width(), 48.0),
                    egui::TextEdit::multiline(test_text).frame(false).hint_text(
                        "Click inside this box, press F8, speak a sentence, then press F8 again...",
                    ),
                );
            });

        ui.add_space(5.0);
        ui.label(
            egui::RichText::new(state.status_message)
                .size(11.5)
                .color(TEXT_SECONDARY),
        );
    });
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
