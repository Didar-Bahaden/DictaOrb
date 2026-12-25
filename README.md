<div align="center">

<img src="assets/docs/banner.png" alt="DictaOrb — Offline Voice-to-Text Orb for Windows" width="100%" />

# DictaOrb — Free Offline Voice-to-Text for Windows

<br />

[![CI](https://github.com/Didar-Bahaden/DictaOrb/actions/workflows/ci.yml/badge.svg)](https://github.com/Didar-Bahaden/DictaOrb/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Didar-Bahaden/DictaOrb?include_prereleases&style=flat-square&color=00E5FF)](https://github.com/Didar-Bahaden/DictaOrb/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-10B981?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-1E293B?style=flat-square)](#requirements)
[![Built with Rust](https://img.shields.io/badge/Rust-1.78%2B-F59E0B?style=flat-square)](https://www.rust-lang.org/)

**Press `F8`, speak, press `F8` again — DictaOrb transcribes locally with Whisper and types straight into whichever app your cursor is in.**

No subscriptions. No API keys. No audio leaving your machine.

[Website](https://didar-bahaden.github.io/DictaOrb/) · [Quick Start](#quick-start) · [Screenshots](#screenshots) · [Features](#features) · [Model Catalog](#model-catalog) · [FAQ](#faq) · [Contributing](#contributing)

</div>

---

## Screenshots

<table>
<tr>
<td width="72%" align="center" valign="middle">
<img src="assets/DictaOrbUI.PNG" alt="DictaOrb Desktop Launcher UI" width="100%" />
<br />
<sub><b>Desktop Launcher</b> — hardware-aware Whisper model browser, mic level check, and built-in dictation sandbox</sub>
</td>
<td width="28%" align="center" valign="middle">
<img src="assets/FloatingOrb.PNG" alt="DictaOrb Floating 3D Orb Overlay" width="210" />
<br />
<sub><b>Floating Orb</b> — borderless, draggable, always-on-top indicator that never steals focus</sub>
</td>
</tr>
</table>

---

## Why DictaOrb?

Most dictation tools either send your voice to a cloud API, lock you into a monthly subscription, or ship a sluggish background daemon with no visual feedback. DictaOrb gives you a fast, native Rust desktop app with an expressive always-on-top orb that tells you at a glance when it is idle, listening, thinking, or typing — without stealing keyboard focus from your editor, browser, or chat window.

| | DictaOrb | Cloud Dictation Apps | Raw CLI (`whisper.cpp`) |
| --- | :---: | :---: | :---: |
| Audio stays on device | Yes | No | Yes |
| Zero API keys or subscriptions | Yes | No | Yes |
| Global hotkey (`F8` / `Esc`) | Yes | Yes | No |
| Direct cursor typing (`SendInput`) | Yes | Yes | No |
| Non-activating floating indicator | Yes | Sometimes | No |
| Hardware-aware model browser + HF search | Yes | No | No |
| NVIDIA CUDA + CPU auto-detection | Yes | N/A | Manual flags |

---

## Features

<table>
<tr>
<td width="62%" valign="top">

- **Always-on-top floating 3D orb:** Compact, borderless circular companion with animated states (`Idle`, `Listening`, `Thinking`, `Typing`) and a live microphone ripple ring.
- **Zero focus stealing:** Uses Win32 `WS_EX_NOACTIVATE` and foreground restoration so clicking or dragging the orb never knocks focus out of your text box.
- **Direct Unicode typing:** Paced Win32 `SendInput` (2 ms delay) types accurately across VS Code, Chrome, Discord, Slack, Notepad, and terminals.
- **Hardware-aware model scoring:** Automatically detects CPU cores, system RAM, NVIDIA GPU VRAM, and local CUDA DLLs to tag each model as `Recommended`, `Good Fit`, or `May Be Slow`.
- **Curated catalog + live Hugging Face search:** Download 9 verified GGML models with one click, search community Whisper GGML repos, or paste any direct HTTPS `.bin` URL.
- **English-only & Multilingual:** Toggle between `English (EN)` and `Auto-Detect` inside the launcher.
- **Privacy by design:** Audio is recorded to `%TEMP%` and deleted immediately after transcription, cancellation, or app exit. Zero telemetry.
- **Built-in mic check & test sandbox:** Verify input levels and try dictating inside the launcher before launching the floating orb.

</td>
<td width="38%" align="center" valign="middle">
<img src="assets/docs/dictaorb-states.gif" alt="DictaOrb animated 3D states: Idle, Listening, Thinking, Typing" width="290" />
<br />
<sub>Real 3D animation frames rendered from <code>assets/3d/voxpet_character.blend</code></sub>
</td>
</tr>
</table>

---

## Quick Start

### Option 1: Portable Release (Recommended)

1. Download the latest `dictaorb-v*-windows-x64-portable.zip` from [GitHub Releases](https://github.com/Didar-Bahaden/DictaOrb/releases) and extract it to any writable folder.
2. Add the **`whisper.cpp` inference engine** into `engine/Release/`:
   - Download the latest Windows x64 release from [ggml-org/whisper.cpp releases](https://github.com/ggml-org/whisper.cpp/releases) (`whisper-bin-x64.zip` for CPU, or the CUDA/cuBLAS build if you have an NVIDIA GPU).
   - Extract `whisper-cli.exe` and its DLLs into `engine/Release/`.
   - *(NVIDIA CUDA builds require the matching CUDA runtime DLLs.)*
3. Run **`dictaorb.exe`** (or double-click `run.bat`).
4. In the launcher, pick a `Recommended` model and click **Download**.
5. Test dictation in the **Try Voice Typing Here** sandbox, then click **Launch Floating Orb**.

### Option 2: Build from Source

Prefer compiling locally? Jump to [Build from Source](#build-from-source).

### Controls

| Action | Shortcut / Gesture |
| --- | --- |
| Start listening / Stop & type | `F8` (or left-click the floating orb) |
| Cancel current recording | `Esc` (or click the red `×` badge on hover) |
| Move the floating orb | Drag with left mouse button |
| Open launcher / Quit | Hover top-right menu badge or right-click the orb |

---

## Model Catalog

DictaOrb ships with 9 verified GGML models in the **Recommended** tab, plus live Hugging Face search in **HF Search / URL**:

| Model | Size | Language | Best For |
| --- | :---: | :---: | --- |
| Whisper Tiny (EN) | ~78 MB | EN | Ultra-fast latency, low-RAM laptops |
| Whisper Base (EN) | ~148 MB | EN | Everyday speed/accuracy balance on CPU |
| Whisper Small Q5 (EN) | ~190 MB | EN | Quantized Small, sharp accuracy at low RAM |
| Whisper Small (EN) | ~488 MB | EN | High-precision English technical dictation |
| Whisper Medium Q5 (EN) | ~539 MB | EN | Deep English comprehension on CPU or GPU |
| Large-v3 Turbo Q5 (Multi) | ~574 MB | Multi | Fast flagship multilingual (CPU & GPU) |
| Distil-Large-v3 (EN GPU) | ~1.52 GB | EN | Fast distilled specialist for NVIDIA GPUs |
| Large-v3 Q5 (Multi GPU) | ~1.08 GB | Multi | Maximum multilingual accuracy (6 GB+ VRAM) |
| Large-v3 Turbo (GPU) | ~1.62 GB | Multi | Full FP16 Turbo speed & accuracy on GPU |

You can also drop existing Whisper GGML `.bin` files directly into `models/` — DictaOrb detects them automatically on startup.

---

## Architecture

```mermaid
flowchart LR
    HK["Global Hotkey<br>(F8 / Esc)"] --> APP["DictaOrbApp<br>State Machine"]
    UI["eframe / egui<br>Launcher and 3D Orb"] --> APP
    APP --> UI
    APP --> AUD["AudioRecorder<br>cpal to 16 kHz WAV (TEMP)"]
    AUD --> STT["SttEngine<br>whisper-cli.exe (CPU / CUDA)"]
    STT --> CLEAN["Transcript Cleanup<br>Delete temp WAV"]
    CLEAN --> FOC["Win32 Focus Guard<br>WS_EX_NOACTIVATE + restore"]
    FOC --> INJ["SendInput Injector<br>Unicode, 2 ms pacing"]
    HW["HardwareProfile<br>CPU / RAM / CUDA VRAM"] --> UI
    DL["Downloader<br>HTTPS + HF API + sanitize"] --> APP
```

| Module | Purpose |
| --- | --- |
| `src/main.rs` | Portable base-directory resolution and transparent window setup |
| `src/app.rs` | Core state machine connecting audio, STT, hotkeys, downloads, and views |
| `src/audio.rs` | `cpal` microphone capture, 16 kHz mono resampling, WAV writing |
| `src/stt.rs` | `whisper-cli.exe` subprocess runner and output sanitization |
| `src/hardware.rs` | Windows RAM, CPU core, NVIDIA GPU VRAM, and CUDA DLL detection |
| `src/downloader.rs` | HTTPS streaming downloads, Hugging Face search, filename validation |
| `src/hotkey.rs` | Win32 `RegisterHotKey` (`F8`) and low-overhead `Esc` cancel listener |
| `src/focus.rs` | `WS_EX_NOACTIVATE` overlay management and foreground restoration |
| `src/injector.rs` | Win32 `SendInput` Unicode keystroke injection |
| `src/ui_launcher.rs` | Hardware-aware launcher, model browser, mic check, and test box |
| `src/ui_pet.rs` | Draggable circular always-on-top orb with state rings and context menu |
| `src/theme.rs` | Centralized color palette and custom `egui` drawing primitives |
| `src/types.rs` | Constants, enums, events, and curated GGML model catalog |

---

## Requirements

- **OS:** Windows 10 or Windows 11 (x64)
- **Audio:** Any default input microphone
- **Inference Engine:** `whisper-cli.exe` from [ggml-org/whisper.cpp](https://github.com/ggml-org/whisper.cpp/releases) placed in `engine/Release/`
- **Optional GPU Acceleration:** NVIDIA GPU with CUDA runtime DLLs and a CUDA-enabled `whisper.cpp` build (`ggml-cuda.dll`)

> **Why aren't `engine/` binaries or models committed to git?**
> Prebuilt CUDA DLLs and Whisper weights are 500 MB–1.6 GB each (above GitHub's 100 MB file limit) and NVIDIA CUDA binaries carry separate redistribution terms.

---

## Build from Source

```powershell
git clone https://github.com/Didar-Bahaden/DictaOrb.git
cd DictaOrb

# Build optimized release binary (~3-5 MB with LTO + strip)
cargo build --release

# Run tests, formatting check, and Clippy
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Package portable Windows release zip (+ SHA256SUMS.txt) into dist/
./scripts/package-windows.ps1 -Version "v0.1.0"
```

See [packaging/README.md](packaging/README.md) for creating an optional Windows setup installer with Inno Setup.

### Regenerating 3D Assets & README Visuals

- **Blender character & animation frames:** `blender --background --python build_voxpet_master_3d.py`
- **README banner & animated GIF:** `python scripts/generate_readme_assets.py` (requires `pillow`)

---

## Roadmap & Good First Issues

- [ ] Configurable global hotkeys (custom toggle key + push-to-talk mode)
- [ ] System tray icon and optional launch on Windows startup
- [ ] Low-pass anti-aliasing filter before downsampling in `src/audio.rs`
- [ ] SHA-256 verification for curated GGML model downloads
- [ ] Local, opt-in transcription history inside the launcher
- [ ] One-click `whisper.cpp` engine downloader (CPU / CUDA) on first launch

Interested in tackling one? Check [CONTRIBUTING.md](CONTRIBUTING.md) or open an issue!

---

## FAQ

**Is DictaOrb a free offline alternative to Wispr Flow or Dragon on Windows?**
Yes. DictaOrb is MIT-licensed, free, and transcribes speech locally with `whisper.cpp` — no monthly subscription, API key, or cloud upload required.

**How is DictaOrb different from Windows Voice Typing (`Win+H`)?**
Windows Voice Typing relies on cloud speech processing. DictaOrb runs 100% locally with selectable GGML Whisper models, supports NVIDIA CUDA acceleration, searches Hugging Face for compatible models, and provides a non-activating floating 3D orb.

**Does DictaOrb send audio to the cloud or collect telemetry?**
No. Recordings are saved briefly to `%TEMP%`, transcribed locally by `whisper-cli.exe`, and deleted immediately after transcription, cancellation, or app exit. Zero telemetry.

**Which Whisper model should I pick for CPU vs. NVIDIA GPU?**
DictaOrb detects your CPU cores, RAM, NVIDIA VRAM, and CUDA DLLs automatically and tags each model as `Recommended`, `Good Fit`, or `May Be Slow`. Tiny, Base, and Small Q5 run quickly on CPU-only laptops; Large-v3 Turbo and Distil-Large-v3 excel on NVIDIA GPUs.

**Which apps does DictaOrb type into?**
Paced Win32 `SendInput` Unicode typing works across VS Code, Chrome, Discord, Slack, Notepad, and Windows terminals without stealing focus.

---

## Security & Privacy

- Microphone audio is written to `%TEMP%` only during transcription and deleted immediately afterward.
- Direct model URL imports require `https://`, and remote filenames are strictly validated against path traversal and invalid Windows characters.
- See [SECURITY.md](SECURITY.md) for vulnerability reporting details.

---

## About This Project

DictaOrb started as a personal utility built with **AI-assisted coding** and hands-on testing on Windows. It works well for daily dictation, and I actively welcome experienced Rust and Win32 developers to review the code, point out rough edges, open issues, or help co-maintain future improvements.

---

## Credits & License

- Built with [eframe / egui](https://github.com/emilk/egui), [cpal](https://github.com/RustAudio/cpal), [reqwest](https://github.com/seanmonstar/reqwest), and [windows-rs](https://github.com/microsoft/windows-rs).
- Offline speech recognition powered by [whisper.cpp](https://github.com/ggml-org/whisper.cpp) (MIT License) and GGML Whisper models.
- DictaOrb is released under the [MIT License](LICENSE) — Copyright (c) 2026 Didar-Bahaden.
