# Changelog

All notable changes to DictaOrb will be documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-25

### Added
- Rebranded project to **DictaOrb** to clearly communicate its purpose as an offline voice-to-text floating orb companion and avoid confusion with existing pet-translation apps.
- Always-on-top, non-activating (`WS_EX_NOACTIVATE`) circular 3D animated orb overlay with live audio ripple and status rings (`Idle`, `Listening`, `Processing`, `Typing`).
- Hardware-aware desktop launcher detecting CPU cores, RAM, NVIDIA GPU VRAM, and local CUDA DLL availability.
- Curated catalog of 9 verified GGML Whisper models (Tiny through Large-v3 Turbo and Distil-Large-v3) plus live Hugging Face search and direct HTTPS `.bin` URL import.
- Local microphone peak-level checker and built-in voice-typing test sandbox.
- Global `F8` toggle and `Esc` cancel hotkeys with automatic foreground focus restoration and paced Win32 `SendInput` Unicode typing.
- Portable Windows packaging script (`scripts/package-windows.ps1`), Inno Setup installer script (`packaging/dictaorb.iss`), and GitHub Actions CI/Release workflows.
- Complete open-source community documentation (`LICENSE`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, issue & PR templates).

### Fixed
- Removed all hardcoded `d:\voxpet` paths from `src/main.rs` and `build_voxpet_master_3d.py`.
- Moved temporary recording WAV to `%TEMP%` with automatic deletion after transcription, cancellation, and app exit.
- Enforced HTTPS-only direct model URLs, path-traversal filename sanitization, and cleanup of failed `.part` downloads in `src/downloader.rs`.
- Resolved `clippy::absurd_extreme_comparisons` error in `src/audio.rs` tests and eliminated mutex-poison panics in real-time audio callbacks.
- Returned explicit errors on non-UTF-8 paths in `src/stt.rs` instead of silently passing empty strings.
- Stopped re-applying `WS_EX_NOACTIVATE` every frame in pet overlay mode and added shutdown handling for the hotkey listener thread.
