//! main.rs — Application bootstrapping and transparent desktop window setup.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod downloader;
mod focus;
mod hardware;
mod hotkey;
mod injector;
mod stt;
mod theme;
mod types;
mod ui_launcher;
mod ui_pet;

use app::DictaOrbApp;
use eframe::egui::{IconData, ViewportBuilder};
use std::env;
use std::path::PathBuf;
use types::{LAUNCHER_HEIGHT, LAUNCHER_WIDTH};

fn load_app_icon() -> Option<IconData> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn resolve_base_dir() -> PathBuf {
    if let Ok(exe_path) = env::current_exe() {
        if let Some(parent) = exe_path.parent() {
            if parent.join("assets").exists() {
                return parent.to_path_buf();
            }
        }
    }

    if let Ok(cwd) = env::current_dir() {
        if cwd.join("assets").exists() {
            return cwd;
        }
    }

    env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn main() -> eframe::Result<()> {
    let base_dir = resolve_base_dir();

    let mut viewport = ViewportBuilder::default()
        .with_title("DictaOrb")
        .with_inner_size([LAUNCHER_WIDTH, LAUNCHER_HEIGHT])
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "DictaOrb",
        native_options,
        Box::new(move |cc| Ok(Box::new(DictaOrbApp::new(cc, base_dir)))),
    )
}
