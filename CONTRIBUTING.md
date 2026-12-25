# Contributing to DictaOrb

Thank you for your interest in contributing to DictaOrb. Bug reports, UX polish, documentation improvements, and pull requests are all welcome.

> **Note on authorship:** This project was originally built with AI-assisted coding and tested manually on Windows. Code reviews, idiomatic Rust/Win32 refactors, and architecture feedback from experienced developers are especially appreciated.

## Development Setup

1. **Prerequisites**
   - Windows 10/11 (x64)
   - Rust stable toolchain (`1.78+`) — install via [rustup](https://rustup.rs/)
   - Prebuilt `whisper.cpp` Windows binaries (`whisper-cli.exe` and its DLLs) from [ggml-org/whisper.cpp releases](https://github.com/ggml-org/whisper.cpp/releases) extracted into `engine/Release/`

2. **Build & Run**
   ```powershell
   git clone https://github.com/Didar-Bahaden/dictaorb.git
   cd dictaorb
   cargo run
   ```

3. **Verify Before Submitting a PR**
   ```powershell
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

## Repository Layout

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | Window creation and portable base-directory resolution |
| `src/app.rs` | Top-level state machine coordinating audio, STT, hotkeys, and views |
| `src/audio.rs` | `cpal` capture, 16 kHz mono resampling, WAV writing |
| `src/stt.rs` | `whisper-cli.exe` runner and transcript cleanup |
| `src/hardware.rs` | CPU core, RAM, and NVIDIA CUDA VRAM detection + model scoring |
| `src/downloader.rs` | HTTPS streaming downloader, Hugging Face search, filename validation |
| `src/hotkey.rs` | Win32 global `F8` toggle and `Esc` cancel listener |
| `src/focus.rs` | `WS_EX_NOACTIVATE` overlay style and foreground focus restoration |
| `src/injector.rs` | Win32 `SendInput` Unicode keystroke injection |
| `src/theme.rs` | Centralized color tokens and drawing helpers |
| `src/types.rs` | Shared types, constants, and curated model catalog |
| `src/ui_launcher.rs` | Hardware-aware launcher, model browser, mic check, and sandbox |
| `src/ui_pet.rs` | Circular always-on-top floating orb overlay |
| `build_voxpet_master_3d.py` | Blender script to regenerate the 3D character and animation frames |

## Coding Guidelines

- Keep changes focused and minimal; avoid bundling unrelated refactors with bug fixes.
- Prefer pure, unit-testable functions for logic like parsing, resampling, sanitization, and scoring.
- Never silently swallow errors with empty catches; surface actionable errors to the user or logs.
- Never commit downloaded models (`models/`), engine binaries (`engine/`), or audio recordings (`*.wav`).
- Remote filenames and URLs must stay HTTPS-only and pass `sanitize_model_filename`.

## Good First Contributions

- Fix header badge overlap in `src/ui_launcher.rs` (`1. Speech Model` hardware pill vs. language toggle on narrower rows)
- Configurable global hotkeys (push-to-talk + custom toggle key) persisted in a JSON config file
- System tray icon and start-with-Windows toggle
- Low-pass anti-aliasing filter before downsampling in `src/audio.rs`
- Transcription history drawer in the launcher (opt-in, local-only)
- SHA-256 verification for curated model downloads

## Pull Request Process

1. Open an issue first for larger features or architectural changes.
2. Create a short, descriptive branch (e.g., `fix/escape-hotkey-idle`).
3. Ensure CI checks (`fmt`, `clippy`, `test`, `build`) pass.
4. Keep your PR description concise with what changed, why, and how you tested it on Windows.
