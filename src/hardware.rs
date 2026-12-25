//! hardware.rs — System CPU, RAM, and NVIDIA GPU detection for Whisper model scoring.

use std::mem::size_of;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Detected host hardware capabilities used for model recommendations and CPU thread tuning.
#[derive(Debug, Clone)]
pub struct HardwareProfile {
    pub logical_cores: usize,
    pub total_ram_gb: f64,
    pub gpu_name: Option<String>,
    pub gpu_vram_gb: f64,
    pub gpu_backend_available: bool,
}

/// Hardware suitability tier for a given Whisper GGML model size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardwareFit {
    Recommended,
    Good,
    Heavy,
}

impl HardwareFit {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Recommended => "Recommended",
            Self::Good => "Good Fit",
            Self::Heavy => "May Be Slow",
        }
    }
}

impl HardwareProfile {
    /// Queries Windows physical RAM, CPU logical cores, NVIDIA GPU, and local CUDA DLL availability.
    pub fn detect(base_dir: &Path) -> Self {
        let logical_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);

        let total_ram_gb = query_total_ram_gb().unwrap_or(8.0);
        let (gpu_name, gpu_vram_gb) = query_nvidia_gpu();
        let gpu_backend_available = gpu_name.is_some()
            && (base_dir
                .join("engine")
                .join("Release")
                .join("ggml-cuda.dll")
                .exists()
                || base_dir.join("engine").join("ggml-cuda.dll").exists());

        Self {
            logical_cores,
            total_ram_gb,
            gpu_name,
            gpu_vram_gb,
            gpu_backend_available,
        }
    }

    /// Optimal worker thread count for `whisper-cli.exe` CPU fallback / preprocessing.
    pub fn recommended_threads(&self) -> usize {
        (self.logical_cores / 2).clamp(4, 8)
    }

    /// Scores how well a GGML model of `size_bytes` will run on this machine's GPU or CPU.
    pub fn evaluate_model(&self, size_bytes: u64) -> HardwareFit {
        let mb = size_bytes as f64 / 1_000_000.0;
        let gb = size_bytes as f64 / 1_000_000_000.0;

        if self.gpu_backend_available && self.gpu_vram_gb >= 4.0 {
            if mb >= 450.0 && gb <= self.gpu_vram_gb * 0.45 {
                return HardwareFit::Recommended;
            }
            if gb <= self.gpu_vram_gb * 0.72 {
                return HardwareFit::Good;
            }
            return HardwareFit::Heavy;
        }

        if mb <= 160.0 {
            if self.total_ram_gb < 12.0 || self.logical_cores < 8 {
                HardwareFit::Recommended
            } else {
                HardwareFit::Good
            }
        } else if mb <= 620.0 {
            if self.total_ram_gb >= 12.0 && self.logical_cores >= 8 {
                HardwareFit::Recommended
            } else if self.total_ram_gb >= 8.0 && self.logical_cores >= 4 {
                HardwareFit::Good
            } else {
                HardwareFit::Heavy
            }
        } else if self.total_ram_gb >= 16.0 && self.logical_cores >= 12 {
            HardwareFit::Good
        } else {
            HardwareFit::Heavy
        }
    }

    pub fn summary_badge(&self) -> String {
        if self.gpu_backend_available {
            if let Some(name) = &self.gpu_name {
                let short = name.trim_start_matches("NVIDIA ").trim();
                return format!("{short} · {:.0} GB CUDA", self.gpu_vram_gb);
            }
        }
        format!(
            "{:.0} GB RAM · {} Cores",
            self.total_ram_gb, self.logical_cores
        )
    }
}

fn query_nvidia_gpu() -> (Option<String>, f64) {
    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out) = output else {
        return (None, 0.0);
    };
    if !out.status.success() {
        return (None, 0.0);
    }

    let line = String::from_utf8_lossy(&out.stdout);
    let Some(first_line) = line.lines().next() else {
        return (None, 0.0);
    };

    let mut parts = first_line.split(',');
    let name = parts
        .next()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let vram_mib = parts
        .next()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(0.0);

    (name, vram_mib / 1024.0)
}

fn query_total_ram_gb() -> Option<f64> {
    unsafe {
        let mut status = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut status).is_ok() {
            Some(status.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_machine_recommends_turbo_and_distil_models() {
        let hw = HardwareProfile {
            logical_cores: 8,
            total_ram_gb: 16.0,
            gpu_name: Some("Quadro P3000".to_string()),
            gpu_vram_gb: 6.0,
            gpu_backend_available: true,
        };
        assert_eq!(hw.evaluate_model(1_624_555_275), HardwareFit::Recommended);
        assert_eq!(hw.evaluate_model(574_041_195), HardwareFit::Recommended);
        assert_eq!(hw.evaluate_model(77_704_715), HardwareFit::Good);
    }

    #[test]
    fn entry_laptop_cpu_only_recommends_compact_models() {
        let hw = HardwareProfile {
            logical_cores: 4,
            total_ram_gb: 8.0,
            gpu_name: None,
            gpu_vram_gb: 0.0,
            gpu_backend_available: false,
        };
        assert_eq!(hw.evaluate_model(78_000_000), HardwareFit::Recommended);
        assert_eq!(hw.evaluate_model(1_500_000_000), HardwareFit::Heavy);
        assert_eq!(hw.recommended_threads(), 4);
    }
}
