//! audio.rs — Audio capture, linear resampling, and 16 kHz mono WAV encoding.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use hound::{WavSpec, WavWriter};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::types::DEFAULT_SAMPLE_RATE;

/// Recovers safely from a poisoned mutex so the real-time audio callback never panics.
fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Resamples an interleaved f32 audio buffer to 16,000 Hz mono PCM.
pub fn resample_to_16k_mono(input: &[f32], channels: u16, source_sample_rate: u32) -> Vec<i16> {
    if input.is_empty() || channels == 0 || source_sample_rate == 0 {
        return Vec::new();
    }

    let ch = channels as usize;
    let mono_len = input.len() / ch;
    let mut mono = Vec::with_capacity(mono_len);

    for i in 0..mono_len {
        let mut sum = 0.0f32;
        for c in 0..ch {
            sum += input[i * ch + c];
        }
        mono.push(sum / channels as f32);
    }

    let ratio = source_sample_rate as f64 / DEFAULT_SAMPLE_RATE as f64;
    let target_len = (mono.len() as f64 / ratio).floor() as usize;
    let mut output = Vec::with_capacity(target_len);

    for i in 0..target_len {
        let src_idx = i as f64 * ratio;
        let idx0 = src_idx.floor() as usize;
        let idx1 = (idx0 + 1).min(mono.len().saturating_sub(1));
        let frac = (src_idx - idx0 as f64) as f32;

        let sample = mono[idx0] * (1.0 - frac) + mono[idx1] * frac;
        let clamped = sample.clamp(-1.0, 1.0);
        let pcm = (clamped * 32767.0).round() as i16;
        output.push(pcm);
    }

    output
}

/// Thread-safe audio recorder backed by the system default input device.
pub struct AudioRecorder {
    is_recording: Arc<AtomicBool>,
    audio_buffer: Arc<Mutex<Vec<f32>>>,
    peak_level: Arc<Mutex<f32>>,
    source_rate: u32,
    channels: u16,
    device_name: String,
    #[allow(dead_code)]
    stream: Option<cpal::Stream>,
}

impl AudioRecorder {
    pub fn new() -> Result<Self, String> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| "No default audio input device found.".to_string())?;
        let device_name = device
            .name()
            .unwrap_or_else(|_| "Default Microphone".to_string());

        let default_config = device
            .default_input_config()
            .map_err(|e| format!("Failed to query default audio config: {e}"))?;

        let source_rate = default_config.sample_rate().0;
        let channels = default_config.channels();
        let sample_format = default_config.sample_format();

        let is_recording = Arc::new(AtomicBool::new(false));
        let audio_buffer = Arc::new(Mutex::new(Vec::with_capacity(
            DEFAULT_SAMPLE_RATE as usize * 30,
        )));
        let peak_level = Arc::new(Mutex::new(0.0f32));

        let is_rec_clone = is_recording.clone();
        let buf_clone = audio_buffer.clone();
        let peak_clone = peak_level.clone();

        let config: StreamConfig = default_config.into();
        let err_fn = |err| eprintln!("Audio stream error: {err}");

        let stream = match sample_format {
            SampleFormat::F32 => device.build_input_stream(
                &config,
                move |data: &[f32], _| {
                    let max_val = data.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
                    *lock_unpoisoned(&peak_clone) = max_val;

                    if is_rec_clone.load(Ordering::Relaxed) {
                        lock_unpoisoned(&buf_clone).extend_from_slice(data);
                    }
                },
                err_fn,
                Some(Duration::from_millis(100)),
            ),
            SampleFormat::I16 => device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    let max_val = data
                        .iter()
                        .map(|&s| (s as f32 / 32768.0).abs())
                        .fold(0.0f32, f32::max);
                    *lock_unpoisoned(&peak_clone) = max_val;

                    if is_rec_clone.load(Ordering::Relaxed) {
                        let mut buf = lock_unpoisoned(&buf_clone);
                        for &s in data {
                            buf.push(s as f32 / 32768.0);
                        }
                    }
                },
                err_fn,
                Some(Duration::from_millis(100)),
            ),
            SampleFormat::U16 => device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    let max_val = data
                        .iter()
                        .map(|&s| ((s as f32 - 32768.0) / 32768.0).abs())
                        .fold(0.0f32, f32::max);
                    *lock_unpoisoned(&peak_clone) = max_val;

                    if is_rec_clone.load(Ordering::Relaxed) {
                        let mut buf = lock_unpoisoned(&buf_clone);
                        for &s in data {
                            buf.push((s as f32 - 32768.0) / 32768.0);
                        }
                    }
                },
                err_fn,
                Some(Duration::from_millis(100)),
            ),
            _ => return Err("Unsupported audio format".to_string()),
        }
        .map_err(|e| format!("Failed to build audio stream: {e}"))?;

        stream
            .play()
            .map_err(|e| format!("Failed to start audio stream: {e}"))?;

        Ok(Self {
            is_recording,
            audio_buffer,
            peak_level,
            source_rate,
            channels,
            device_name,
            stream: Some(stream),
        })
    }

    /// Starts recording audio into the buffer.
    pub fn start(&self) {
        lock_unpoisoned(&self.audio_buffer).clear();
        *lock_unpoisoned(&self.peak_level) = 0.0;
        self.is_recording.store(true, Ordering::SeqCst);
    }

    /// Stops recording and writes the resampled 16 kHz mono WAV to `output_path`.
    pub fn stop_and_save_wav(&self, output_path: &Path) -> Result<(), String> {
        self.is_recording.store(false, Ordering::SeqCst);

        let raw_samples = {
            let mut buf = lock_unpoisoned(&self.audio_buffer);
            std::mem::take(&mut *buf)
        };

        if raw_samples.is_empty() {
            return Err("No audio captured.".to_string());
        }

        let pcm_16k = resample_to_16k_mono(&raw_samples, self.channels, self.source_rate);
        if pcm_16k.is_empty() {
            return Err("Captured audio was too short to transcribe.".to_string());
        }

        let spec = WavSpec {
            channels: 1,
            sample_rate: DEFAULT_SAMPLE_RATE,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };

        let mut writer = WavWriter::create(output_path, spec)
            .map_err(|e| format!("Failed to create WAV file: {e}"))?;

        for sample in pcm_16k {
            writer
                .write_sample(sample)
                .map_err(|e| format!("Failed to write sample: {e}"))?;
        }

        writer
            .finalize()
            .map_err(|e| format!("Failed to finalize WAV: {e}"))?;

        Ok(())
    }

    /// Immediately cancels recording and discards the audio buffer.
    pub fn cancel(&self) {
        self.is_recording.store(false, Ordering::SeqCst);
        lock_unpoisoned(&self.audio_buffer).clear();
        *lock_unpoisoned(&self.peak_level) = 0.0;
    }

    /// Returns the current peak audio level (0.0 to 1.0).
    pub fn get_peak_level(&self) -> f32 {
        *lock_unpoisoned(&self.peak_level)
    }

    /// Returns the detected system input microphone name.
    pub fn device_name(&self) -> &str {
        &self.device_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resample_empty_or_invalid_params_returns_empty() {
        assert!(resample_to_16k_mono(&[], 2, 48_000).is_empty());
        assert!(resample_to_16k_mono(&[0.5, 0.5], 0, 48_000).is_empty());
        assert!(resample_to_16k_mono(&[0.5, 0.5], 2, 0).is_empty());
    }

    #[test]
    fn resample_48k_stereo_to_16k_mono_scales_length_and_clamps() {
        let mut input = Vec::with_capacity(4800 * 2);
        for i in 0..4800 {
            let val = if i == 12 { 2.5 } else { 0.5 };
            input.push(val);
            input.push(val);
        }

        let output = resample_to_16k_mono(&input, 2, 48_000);

        assert_eq!(output.len(), 1600);
        assert_eq!(output[0], (0.5_f32 * 32767.0).round() as i16);
        // Frame 12 at 48 kHz maps directly to output index 4 at 16 kHz, verifying clamping to +1.0.
        assert_eq!(output[4], i16::MAX);
    }
}
