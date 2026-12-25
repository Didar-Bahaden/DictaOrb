//! stt.rs — Local Whisper inference runner using whisper-cli.exe (CPU or CUDA).

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::types::LanguageMode;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct SttEngine {
    engine_path: PathBuf,
}

impl SttEngine {
    pub fn new(base_dir: &Path) -> Result<Self, String> {
        let candidate_paths = [
            base_dir
                .join("engine")
                .join("Release")
                .join("whisper-cli.exe"),
            base_dir.join("engine").join("whisper-cli.exe"),
            base_dir.join("whisper-cli.exe"),
        ];

        for path in candidate_paths {
            if path.exists() {
                return Ok(Self { engine_path: path });
            }
        }

        Err("whisper-cli.exe not found in engine directory.".to_string())
    }

    /// Transcribes a 16 kHz mono WAV file using the selected GGML model, language, and thread count.
    pub fn transcribe(
        &self,
        model_path: &Path,
        wav_path: &Path,
        language: LanguageMode,
        threads: usize,
    ) -> Result<String, String> {
        if !model_path.exists() {
            return Err(format!("Model file not found at: {}", model_path.display()));
        }
        if !wav_path.exists() {
            return Err(format!("Audio file not found at: {}", wav_path.display()));
        }

        let model_arg = model_path
            .to_str()
            .ok_or_else(|| "Model path contains non-UTF-8 characters.".to_string())?;
        let wav_arg = wav_path
            .to_str()
            .ok_or_else(|| "Audio path contains non-UTF-8 characters.".to_string())?;

        let thread_str = threads.clamp(1, 16).to_string();
        let output = Command::new(&self.engine_path)
            .args([
                "-m",
                model_arg,
                "-f",
                wav_arg,
                "-l",
                language.cli_flag(),
                "-nt",
                "-np",
                "-t",
                &thread_str,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to execute whisper-cli: {e}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Whisper inference error: {stderr}"));
        }

        let raw_text = String::from_utf8_lossy(&output.stdout);
        Ok(clean_transcription(&raw_text))
    }
}

/// Cleans raw whisper output by stripping `[BLANK_AUDIO]`, bracketed tags, and excess whitespace.
fn clean_transcription(input: &str) -> String {
    let mut result = String::new();

    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed == "[BLANK_AUDIO]"
            || (trimmed.starts_with('[') && trimmed.ends_with(']'))
        {
            continue;
        }

        if !result.is_empty() {
            result.push(' ');
        }
        result.push_str(trimmed);
    }

    result.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_transcription_strips_tags_and_collapses_lines() {
        let raw = "\n  [BLANK_AUDIO] \nHello world.\n[MUSIC]\n  How are you?  \n";
        assert_eq!(clean_transcription(raw), "Hello world. How are you?");
    }

    #[test]
    fn clean_transcription_handles_empty_and_blank_audio() {
        assert_eq!(clean_transcription(""), "");
        assert_eq!(clean_transcription("[BLANK_AUDIO]\n[SILENCE]"), "");
    }
}
