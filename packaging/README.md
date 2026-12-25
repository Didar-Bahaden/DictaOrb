# Packaging DictaOrb for Windows

## 1. Portable App & Release Archive (built-in)

Requires only Rust and PowerShell:

```powershell
./scripts/package-windows.ps1 -Version "v0.1.0"
```

Outputs inside `dist/`:
- `dictaorb-v0.1.0-windows-x64-portable/` — runnable portable folder
- `dictaorb-v0.1.0-windows-x64-portable.zip` — release archive ready for GitHub Releases
- `SHA256SUMS.txt` — SHA-256 checksum for download verification

## 2. Windows Setup Installer (Optional — Inno Setup 6)

Install [Inno Setup 6](https://jrsoftware.org/isinfo.php), then run:

```powershell
iscc /DAppVersion=0.1.0 packaging\dictaorb.iss
```

Produces `dist/DictaOrb-Setup-v0.1.0-x64.exe`, installing cleanly into `%LOCALAPPDATA%\Programs\DictaOrb` so no administrator rights are required to download Whisper models into `models/`.
