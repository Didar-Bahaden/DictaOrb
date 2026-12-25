//! types.rs — Core data structures, flexible Whisper model catalog, and configuration constants.

/// Audio & typing configuration constants.
pub const DEFAULT_SAMPLE_RATE: u32 = 16_000;
pub const KEYSTROKE_DELAY_MS: u64 = 2;

/// Window geometry constants.
pub const LAUNCHER_WIDTH: f32 = 840.0;
pub const LAUNCHER_HEIGHT: f32 = 600.0;
pub const PET_WINDOW_SIZE: f32 = 128.0;
pub const PET_DISC_RADIUS: f32 = 44.0;

/// Speech recognition language mode passed to `whisper-cli.exe`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LanguageMode {
    EnglishOnly,
    AutoDetect,
}

impl LanguageMode {
    pub fn cli_flag(&self) -> &'static str {
        match self {
            Self::EnglishOnly => "en",
            Self::AutoDetect => "auto",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::EnglishOnly => "English (EN)",
            Self::AutoDetect => "Auto-Detect",
        }
    }
}

/// Metadata describing any Whisper GGML `.bin` model (curated, HF search result, or custom URL).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSpec {
    pub id: String,
    pub title: String,
    pub filename: String,
    pub download_url: String,
    pub size_bytes: u64,
    pub subtitle: String,
    pub multilingual: bool,
    pub is_custom: bool,
}

impl ModelSpec {
    pub fn size_label(&self) -> String {
        if self.size_bytes == 0 {
            "Unknown size".to_string()
        } else if self.size_bytes >= 1_000_000_000 {
            format!("{:.2} GB", self.size_bytes as f64 / 1_000_000_000.0)
        } else {
            format!("~{:.0} MB", self.size_bytes as f64 / 1_000_000.0)
        }
    }
}

/// Curated, verified GGML Whisper models hosted on `ggerganov/whisper.cpp`.
pub fn curated_catalog() -> Vec<ModelSpec> {
    vec![
        ModelSpec {
            id: "ggml-tiny.en.bin".to_string(),
            title: "Whisper Tiny (EN)".to_string(),
            filename: "ggml-tiny.en.bin".to_string(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en.bin".to_string(),
            size_bytes: 77_704_715,
            subtitle: "Ultra-fast latency, minimal memory footprint.".to_string(),
            multilingual: false,
            is_custom: false,
        },
        ModelSpec {
            id: "ggml-base.en.bin".to_string(),
            title: "Whisper Base (EN)".to_string(),
            filename: "ggml-base.en.bin".to_string(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.en.bin".to_string(),
            size_bytes: 147_964_211,
            subtitle: "Great everyday balance of speed and accuracy.".to_string(),
            multilingual: false,
            is_custom: false,
        },
        ModelSpec {
            id: "ggml-small.en-q5_1.bin".to_string(),
            title: "Whisper Small Q5 (EN)".to_string(),
            filename: "ggml-small.en-q5_1.bin".to_string(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.en-q5_1.bin".to_string(),
            size_bytes: 190_085_000,
            subtitle: "Quantized Small model — sharp accuracy at low RAM.".to_string(),
            multilingual: false,
            is_custom: false,
        },
        ModelSpec {
            id: "ggml-small.en.bin".to_string(),
            title: "Whisper Small (EN)".to_string(),
            filename: "ggml-small.en.bin".to_string(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.en.bin".to_string(),
            size_bytes: 487_601_967,
            subtitle: "High-precision English dictation for technical terms.".to_string(),
            multilingual: false,
            is_custom: false,
        },
        ModelSpec {
            id: "ggml-large-v3-turbo-q5_0.bin".to_string(),
            title: "Large-v3 Turbo Q5 (Multi)".to_string(),
            filename: "ggml-large-v3-turbo-q5_0.bin".to_string(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin".to_string(),
            size_bytes: 574_041_195,
            subtitle: "Fast quantized flagship multilingual model (CPU & GPU).".to_string(),
            multilingual: true,
            is_custom: false,
        },
        ModelSpec {
            id: "ggml-large-v3-turbo.bin".to_string(),
            title: "Large-v3 Turbo (GPU)".to_string(),
            filename: "ggml-large-v3-turbo.bin".to_string(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo.bin".to_string(),
            size_bytes: 1_624_555_275,
            subtitle: "Full FP16 Turbo — top speed & accuracy on NVIDIA GPU.".to_string(),
            multilingual: true,
            is_custom: false,
        },
        ModelSpec {
            id: "ggml-distil-large-v3.bin".to_string(),
            title: "Distil-Large-v3 (EN GPU)".to_string(),
            filename: "ggml-distil-large-v3.bin".to_string(),
            download_url: "https://huggingface.co/distil-whisper/distil-large-v3-ggml/resolve/main/ggml-distil-large-v3.bin".to_string(),
            size_bytes: 1_520_000_000,
            subtitle: "Distilled English specialist — ultra-fast on GPU.".to_string(),
            multilingual: false,
            is_custom: false,
        },
        ModelSpec {
            id: "ggml-large-v3-q5_0.bin".to_string(),
            title: "Large-v3 Q5 (Multi GPU)".to_string(),
            filename: "ggml-large-v3-q5_0.bin".to_string(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-q5_0.bin".to_string(),
            size_bytes: 1_081_140_203,
            subtitle: "Maximum multilingual accuracy quantized for 6 GB+ GPUs.".to_string(),
            multilingual: true,
            is_custom: false,
        },
        ModelSpec {
            id: "ggml-medium.en-q5_0.bin".to_string(),
            title: "Whisper Medium Q5 (EN)".to_string(),
            filename: "ggml-medium.en-q5_0.bin".to_string(),
            download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-medium.en-q5_0.bin".to_string(),
            size_bytes: 539_212_467,
            subtitle: "Deep English comprehension for complex speech.".to_string(),
            multilingual: false,
            is_custom: false,
        },
    ]
}

/// Dynamic state of a model download.
#[derive(Debug, Clone)]
pub enum DownloadState {
    NotDownloaded,
    Downloading {
        progress: f32, // 0.0 to 1.0
        downloaded_bytes: u64,
        total_bytes: u64,
    },
    Ready,
    Error(String),
}

/// Visual and behavioral mood of the Floating Pet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PetMood {
    Idle,
    Listening,
    Processing,
    Typing,
}

impl PetMood {
    pub fn status_text(&self) -> &'static str {
        match self {
            Self::Idle => "Idle · Press F8",
            Self::Listening => "Listening · F8 stop / Esc cancel",
            Self::Processing => "Transcribing speech...",
            Self::Typing => "Typing into cursor...",
        }
    }

    pub fn compact_label(&self) -> &'static str {
        match self {
            Self::Idle => "Idle · F8",
            Self::Listening => "Listening",
            Self::Processing => "Thinking",
            Self::Typing => "Typing",
        }
    }

    pub fn asset_filename(&self) -> &'static str {
        match self {
            Self::Idle => "pet_idle.jpg",
            Self::Listening => "pet_listening.jpg",
            Self::Processing => "pet_processing.jpg",
            Self::Typing => "pet_typing.jpg",
        }
    }
}

/// Messages sent from background threads to the UI.
#[derive(Debug, Clone)]
pub enum AppEvent {
    HotkeyToggle,
    HotkeyCancel,
    TranscriptionComplete(String),
    TranscriptionFailed(String),
    ResetToIdle,
    DownloadProgress {
        model_id: String,
        downloaded: u64,
        total: u64,
    },
    DownloadFinished(String),
    DownloadFailed {
        model_id: String,
        error: String,
    },
    SearchCompleted(Vec<ModelSpec>),
    SearchFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curated_catalog_urls_and_filenames_match() {
        let catalog = curated_catalog();
        assert!(catalog.len() >= 5);
        for spec in catalog {
            assert!(spec.download_url.starts_with("https://huggingface.co/"));
            assert!(spec.download_url.ends_with(&spec.filename));
            assert!(spec.filename.ends_with(".bin"));
        }
    }

    #[test]
    fn pet_mood_labels_are_non_empty() {
        for mood in [
            PetMood::Idle,
            PetMood::Listening,
            PetMood::Processing,
            PetMood::Typing,
        ] {
            assert!(!mood.status_text().is_empty());
            assert!(!mood.compact_label().is_empty());
            assert!(mood.asset_filename().ends_with(".jpg"));
        }
    }
}
