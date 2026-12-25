//! app.rs — Core state machine coordinator connecting audio, hardware profile, STT, hotkeys, Launcher, and Pet UI.

use crossbeam_channel::{Receiver, Sender};
use eframe::egui::{self, Pos2};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use crate::audio::AudioRecorder;
use crate::downloader::Downloader;
use crate::focus;
use crate::hardware::HardwareProfile;
use crate::hotkey::HotkeyManager;
use crate::injector;
use crate::stt::SttEngine;
use crate::theme;
use crate::types::{
    curated_catalog, AppEvent, DownloadState, LanguageMode, ModelSpec, PetMood, LAUNCHER_HEIGHT,
    LAUNCHER_WIDTH, PET_WINDOW_SIZE,
};
use crate::ui_launcher::{self, LauncherAction, LauncherViewState, ModelTab};
use crate::ui_pet::{self, PetAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UIMode {
    Launcher,
    Pet,
}

const ANIMATION_FPS: u64 = 9;

pub struct DictaOrbApp {
    mode: UIMode,
    mood: PetMood,
    hardware: HardwareProfile,
    language: LanguageMode,
    active_tab: ModelTab,

    curated_models: Vec<ModelSpec>,
    search_results: Vec<ModelSpec>,
    search_query: String,
    is_searching: bool,

    selected_model_id: String,
    model_states: HashMap<String, DownloadState>,
    test_text: String,
    status_message: String,
    audio_level: f32,

    models_dir: PathBuf,
    temp_wav_path: PathBuf,
    last_pet_pos: Option<Pos2>,
    last_external_hwnd: Option<isize>,

    audio_recorder: Option<Arc<AudioRecorder>>,
    hotkey_manager: Arc<HotkeyManager>,
    stt_engine: Option<Arc<SttEngine>>,

    event_sender: Sender<AppEvent>,
    event_receiver: Receiver<AppEvent>,

    pet_textures: HashMap<PetMood, egui::TextureHandle>,
    anim_frames: HashMap<PetMood, Vec<egui::TextureHandle>>,
    anim_start_time: Instant,
}

impl DictaOrbApp {
    pub fn new(cc: &eframe::CreationContext<'_>, base_dir: PathBuf) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        theme::configure_egui_theme(&cc.egui_ctx);

        let models_dir = base_dir.join("models");
        let assets_dir = base_dir.join("assets");
        let anim_dir = assets_dir.join("animations");
        let temp_wav_path =
            std::env::temp_dir().join(format!("dictaorb_recording_{}.wav", std::process::id()));

        let (event_sender, event_receiver) = crossbeam_channel::unbounded();
        let hardware = HardwareProfile::detect(&base_dir);

        let audio_recorder = AudioRecorder::new().map(Arc::new).ok();
        let hotkey_manager = Arc::new(HotkeyManager::new());
        hotkey_manager.start(event_sender.clone());
        let stt_engine = SttEngine::new(&base_dir).map(Arc::new).ok();

        let mut curated_models = curated_catalog();
        let known_filenames: HashSet<String> =
            curated_models.iter().map(|m| m.filename.clone()).collect();
        let custom_local = Downloader::scan_custom_local_models(&models_dir, &known_filenames);
        curated_models.extend(custom_local);

        let mut model_states = HashMap::new();
        let mut first_ready_id: Option<String> = None;

        for spec in &curated_models {
            let ready = Downloader::is_model_present(&models_dir, &spec.filename);
            if ready && first_ready_id.is_none() {
                first_ready_id = Some(spec.id.clone());
            }
            model_states.insert(
                spec.id.clone(),
                if ready {
                    DownloadState::Ready
                } else {
                    DownloadState::NotDownloaded
                },
            );
        }

        let selected_model_id = first_ready_id.unwrap_or_else(|| curated_models[0].id.clone());

        let mut pet_textures = HashMap::new();
        for &mood in &[
            PetMood::Idle,
            PetMood::Listening,
            PetMood::Processing,
            PetMood::Typing,
        ] {
            let img_path = assets_dir.join(mood.asset_filename());
            if let Ok(color_img) = load_color_image(&img_path) {
                let handle = cc.egui_ctx.load_texture(
                    format!("pet_{:?}", mood),
                    color_img,
                    Default::default(),
                );
                pet_textures.insert(mood, handle);
            }
        }

        let mut anim_frames = HashMap::new();
        for (mood, folder) in [
            (PetMood::Idle, "idle"),
            (PetMood::Listening, "listening"),
            (PetMood::Processing, "processing"),
            (PetMood::Typing, "typing"),
        ] {
            let mut frames = Vec::new();
            let state_path = anim_dir.join(folder);
            for i in 0..12 {
                let frame_path = state_path.join(format!("frame_{:02}.png", i));
                if let Ok(color_img) = load_color_image(&frame_path) {
                    let handle = cc.egui_ctx.load_texture(
                        format!("anim_{}_{}", folder, i),
                        color_img,
                        Default::default(),
                    );
                    frames.push(handle);
                }
            }
            if !frames.is_empty() {
                anim_frames.insert(mood, frames);
            }
        }

        Self {
            mode: UIMode::Launcher,
            mood: PetMood::Idle,
            hardware,
            language: LanguageMode::EnglishOnly,
            active_tab: ModelTab::Curated,
            curated_models,
            search_results: Vec::new(),
            search_query: String::new(),
            is_searching: false,
            selected_model_id,
            model_states,
            test_text: String::new(),
            status_message: "Ready. Choose a recommended model or search Hugging Face.".to_string(),
            audio_level: 0.0,
            models_dir,
            temp_wav_path,
            last_pet_pos: None,
            last_external_hwnd: focus::current_external_foreground(),
            audio_recorder,
            hotkey_manager,
            stt_engine,
            event_sender,
            event_receiver,
            pet_textures,
            anim_frames,
            anim_start_time: Instant::now(),
        }
    }

    fn find_spec_by_id(&self, id: &str) -> Option<&ModelSpec> {
        self.curated_models
            .iter()
            .chain(self.search_results.iter())
            .find(|m| m.id == id)
    }

    fn process_events(&mut self, ctx: &egui::Context) {
        if let Some(ext_hwnd) = focus::current_external_foreground() {
            self.last_external_hwnd = Some(ext_hwnd);
        }

        while let Ok(event) = self.event_receiver.try_recv() {
            match event {
                AppEvent::HotkeyToggle => self.toggle_recording(ctx),
                AppEvent::HotkeyCancel => self.cancel_recording(),
                AppEvent::TranscriptionComplete(text) => {
                    self.mood = PetMood::Typing;
                    self.status_message = format!("Typed: \"{text}\"");

                    let to_type = text.clone();
                    let restore_target = if self.mode == UIMode::Pet {
                        self.last_external_hwnd
                    } else {
                        None
                    };
                    std::thread::spawn(move || {
                        if restore_target.is_some() {
                            focus::restore_foreground_if_needed(restore_target);
                        }
                        injector::type_text(&to_type);
                    });

                    let sender = self.event_sender.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(1400));
                        let _ = sender.send(AppEvent::ResetToIdle);
                    });
                }
                AppEvent::TranscriptionFailed(err) => {
                    self.mood = PetMood::Idle;
                    self.status_message = format!("Transcription error: {err}");
                }
                AppEvent::ResetToIdle => {
                    if self.mood == PetMood::Typing {
                        self.mood = PetMood::Idle;
                    }
                }
                AppEvent::DownloadProgress {
                    model_id,
                    downloaded,
                    total,
                } => {
                    let progress = if total > 0 {
                        downloaded as f32 / total as f32
                    } else {
                        0.0
                    };
                    self.model_states.insert(
                        model_id,
                        DownloadState::Downloading {
                            progress,
                            downloaded_bytes: downloaded,
                            total_bytes: total,
                        },
                    );
                }
                AppEvent::DownloadFinished(model_id) => {
                    self.model_states
                        .insert(model_id.clone(), DownloadState::Ready);
                    self.selected_model_id = model_id.clone();
                    // Add custom/search model into curated list so it remains visible everywhere
                    if !self.curated_models.iter().any(|m| m.id == model_id) {
                        if let Some(spec) = self
                            .search_results
                            .iter()
                            .find(|m| m.id == model_id)
                            .cloned()
                        {
                            self.curated_models.push(spec);
                        }
                    }
                    if let Some(spec) = self.find_spec_by_id(&model_id).cloned() {
                        if spec.multilingual {
                            self.language = LanguageMode::AutoDetect;
                        }
                        self.status_message = format!("{} downloaded and active.", spec.title);
                    }
                }
                AppEvent::DownloadFailed { model_id, error } => {
                    self.status_message = format!("Download failed: {error}");
                    self.model_states
                        .insert(model_id, DownloadState::Error(error));
                }
                AppEvent::SearchCompleted(results) => {
                    self.is_searching = false;
                    for spec in &results {
                        if Downloader::is_model_present(&self.models_dir, &spec.filename) {
                            self.model_states
                                .insert(spec.id.clone(), DownloadState::Ready);
                        } else {
                            self.model_states
                                .entry(spec.id.clone())
                                .or_insert(DownloadState::NotDownloaded);
                        }
                    }
                    self.status_message =
                        format!("Found {} compatible GGML .bin model(s).", results.len());
                    self.search_results = results;
                }
                AppEvent::SearchFailed(err) => {
                    self.is_searching = false;
                    self.status_message = format!("Search error: {err}");
                }
            }
            ctx.request_repaint();
        }

        if let Some(recorder) = &self.audio_recorder {
            let live = recorder.get_peak_level();
            self.audio_level = self.audio_level * 0.55 + live * 0.45;
        }
    }

    fn toggle_recording(&mut self, ctx: &egui::Context) {
        match self.mood {
            PetMood::Idle => {
                let Some(spec) = self.find_spec_by_id(&self.selected_model_id).cloned() else {
                    self.switch_to_launcher(ctx);
                    return;
                };
                let spec_ready = Downloader::is_model_present(&self.models_dir, &spec.filename);
                if !spec_ready {
                    self.status_message =
                        "Please download a Whisper model first to enable voice typing.".to_string();
                    self.switch_to_launcher(ctx);
                    return;
                }

                if let Some(recorder) = &self.audio_recorder {
                    recorder.start();
                    self.mood = PetMood::Listening;
                    self.hotkey_manager.set_listening(true);
                    self.status_message =
                        format!("Listening ({})... Press F8 to stop.", spec.title);
                } else {
                    self.status_message = "Microphone device not available.".to_string();
                }
            }
            PetMood::Listening => {
                let Some(spec) = self.find_spec_by_id(&self.selected_model_id).cloned() else {
                    self.cancel_recording();
                    return;
                };

                if let Some(recorder) = &self.audio_recorder {
                    let wav_path = self.temp_wav_path.clone();
                    if let Err(e) = recorder.stop_and_save_wav(&wav_path) {
                        self.mood = PetMood::Idle;
                        self.hotkey_manager.set_listening(false);
                        self.status_message = format!("Audio error: {e}");
                        return;
                    }

                    self.mood = PetMood::Processing;
                    self.hotkey_manager.set_listening(false);
                    self.status_message = "Transcribing speech...".to_string();

                    let stt = self.stt_engine.clone();
                    let model_path = Downloader::get_model_path(&self.models_dir, &spec.filename);
                    let language = self.language;
                    let threads = self.hardware.recommended_threads();
                    let sender = self.event_sender.clone();

                    std::thread::spawn(move || {
                        let result = if let Some(engine) = stt {
                            engine.transcribe(&model_path, &wav_path, language, threads)
                        } else {
                            Err("STT engine not initialized.".to_string())
                        };
                        // Delete captured audio immediately so spoken audio is never retained on disk.
                        let _ = std::fs::remove_file(&wav_path);

                        match result {
                            Ok(text) => {
                                let _ = sender.send(AppEvent::TranscriptionComplete(text));
                            }
                            Err(e) => {
                                let _ = sender.send(AppEvent::TranscriptionFailed(e));
                            }
                        }
                    });
                }
            }
            PetMood::Processing | PetMood::Typing => {}
        }
    }

    fn cancel_recording(&mut self) {
        if self.mood == PetMood::Listening {
            if let Some(recorder) = &self.audio_recorder {
                recorder.cancel();
            }
            let _ = std::fs::remove_file(&self.temp_wav_path);
            self.mood = PetMood::Idle;
            self.hotkey_manager.set_listening(false);
            self.status_message = "Recording cancelled.".to_string();
        }
    }

    fn switch_to_pet(&mut self, ctx: &egui::Context) {
        let selected_ready = self
            .find_spec_by_id(&self.selected_model_id)
            .map(|s| Downloader::is_model_present(&self.models_dir, &s.filename))
            .unwrap_or(false);

        if !selected_ready {
            if let Some(first_ready) = self
                .curated_models
                .iter()
                .find(|s| Downloader::is_model_present(&self.models_dir, &s.filename))
            {
                self.selected_model_id = first_ready.id.clone();
            }
        }

        self.mode = UIMode::Pet;
        focus::set_no_activate_style(true);
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::AlwaysOnTop,
        ));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            PET_WINDOW_SIZE,
            PET_WINDOW_SIZE,
        )));
        if let Some(pos) = self.last_pet_pos {
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
        }
    }

    fn switch_to_launcher(&mut self, ctx: &egui::Context) {
        if self.mode == UIMode::Pet {
            if let Some(rect) = ctx.input(|i| i.viewport().outer_rect) {
                self.last_pet_pos = Some(rect.min);
            }
        }
        self.mode = UIMode::Launcher;
        focus::set_no_activate_style(false);
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::Normal,
        ));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            LAUNCHER_WIDTH,
            LAUNCHER_HEIGHT,
        )));
    }

    fn current_pet_texture(&self) -> Option<&egui::TextureHandle> {
        let elapsed_ms = self.anim_start_time.elapsed().as_millis();
        let frame_duration_ms = 1000 / ANIMATION_FPS as u128;
        let frame_idx = ((elapsed_ms / frame_duration_ms) % 12) as usize;

        if let Some(frames) = self.anim_frames.get(&self.mood) {
            if !frames.is_empty() {
                return Some(&frames[frame_idx.min(frames.len() - 1)]);
            }
        }
        self.pet_textures.get(&self.mood)
    }
}

impl Drop for DictaOrbApp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.temp_wav_path);
    }
}

impl eframe::App for DictaOrbApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_events(ctx);

        match self.mode {
            UIMode::Launcher => {
                let any_ready = self
                    .model_states
                    .values()
                    .any(|s| matches!(s, DownloadState::Ready));
                let selected_ready = matches!(
                    self.model_states.get(&self.selected_model_id),
                    Some(DownloadState::Ready)
                );

                let pet_texture = self.current_pet_texture().cloned();
                let view_state = LauncherViewState {
                    mood: self.mood,
                    hardware: self.hardware.clone(),
                    language: self.language,
                    active_tab: self.active_tab,
                    selected_model_id: &self.selected_model_id,
                    curated_models: &self.curated_models,
                    search_results: &self.search_results,
                    is_searching: self.is_searching,
                    model_states: &self.model_states,
                    mic_device_name: self.audio_recorder.as_ref().map(|r| r.device_name()),
                    audio_level: self.audio_level,
                    status_message: &self.status_message,
                    pet_texture: pet_texture.as_ref(),
                    any_model_ready: any_ready,
                    selected_model_ready: selected_ready,
                };

                let action = ui_launcher::render_launcher(
                    ctx,
                    &view_state,
                    &mut self.search_query,
                    &mut self.test_text,
                );

                match action {
                    LauncherAction::None => {}
                    LauncherAction::Minimize => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                    LauncherAction::Close => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    LauncherAction::LaunchPet => {
                        self.switch_to_pet(ctx);
                    }
                    LauncherAction::SwitchTab(tab) => {
                        self.active_tab = tab;
                    }
                    LauncherAction::SetLanguage(lang) => {
                        self.language = lang;
                        self.status_message = format!("Language mode set to {}.", lang.label());
                    }
                    LauncherAction::SearchModels(query) => {
                        self.is_searching = true;
                        self.status_message =
                            "Searching Hugging Face for Whisper GGML models...".to_string();
                        Downloader::search_ggml_models_async(query, self.event_sender.clone());
                    }
                    LauncherAction::SelectModel(id) => {
                        self.selected_model_id = id.clone();
                        if let Some(spec) = self.find_spec_by_id(&id) {
                            let title = spec.title.clone();
                            if spec.multilingual {
                                self.language = LanguageMode::AutoDetect;
                            }
                            self.status_message = format!("Selected {title}.");
                        }
                    }
                    LauncherAction::DownloadModel(spec) => {
                        let already_downloading = matches!(
                            self.model_states.get(&spec.id),
                            Some(DownloadState::Downloading { .. })
                        );
                        if !already_downloading {
                            self.selected_model_id = spec.id.clone();
                            self.model_states.insert(
                                spec.id.clone(),
                                DownloadState::Downloading {
                                    progress: 0.0,
                                    downloaded_bytes: 0,
                                    total_bytes: spec.size_bytes,
                                },
                            );
                            self.status_message =
                                format!("Connecting to Hugging Face to download {}...", spec.title);
                            Downloader::download_model_async(
                                self.models_dir.clone(),
                                spec,
                                self.event_sender.clone(),
                            );
                        }
                    }
                    LauncherAction::DeleteModel(id) => {
                        if let Some(spec) = self.find_spec_by_id(&id).cloned() {
                            match Downloader::delete_model(&self.models_dir, &spec.filename) {
                                Ok(()) => {
                                    self.model_states
                                        .insert(id.clone(), DownloadState::NotDownloaded);
                                    self.status_message = format!("Deleted {}.", spec.title);
                                }
                                Err(e) => {
                                    self.status_message = e;
                                }
                            }
                        }
                    }
                }

                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
            UIMode::Pet => {
                let elapsed_secs = self.anim_start_time.elapsed().as_secs_f32();
                let action = ui_pet::render_pet_circle(
                    ctx,
                    self.mood,
                    self.audio_level,
                    elapsed_secs,
                    self.current_pet_texture(),
                );

                match action {
                    PetAction::None => {}
                    PetAction::ToggleRecording => self.toggle_recording(ctx),
                    PetAction::CancelRecording => self.cancel_recording(),
                    PetAction::OpenLauncher => self.switch_to_launcher(ctx),
                    PetAction::Quit => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }

                let interval_ms = if self.mood == PetMood::Idle {
                    1000 / ANIMATION_FPS
                } else {
                    40
                };
                ctx.request_repaint_after(std::time::Duration::from_millis(interval_ms));
            }
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
}

fn load_color_image(path: &Path) -> Result<egui::ColorImage, String> {
    let img = image::open(path).map_err(|e| format!("Failed to open image: {e}"))?;
    let size = [img.width() as usize, img.height() as usize];
    let rgba = img.to_rgba8();
    let pixels = rgba.as_flat_samples();
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        size,
        pixels.as_slice(),
    ))
}
