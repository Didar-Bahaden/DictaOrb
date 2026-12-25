# Security Policy

## Supported Versions

| Version | Supported |
| --- | --- |
| `0.1.x` | Yes |

## Reporting a Vulnerability

Please **do not** open a public issue for security vulnerabilities.

Instead, report vulnerabilities privately through GitHub Security Advisories:
https://github.com/Didar-Bahaden/dictaorb/security/advisories/new

Include:
- A clear description of the issue and its impact
- Steps to reproduce or a minimal proof of concept
- Your Windows version and DictaOrb build/commit hash

## Security & Privacy Model

- **Local-only audio:** Recorded audio is captured locally, written temporarily to the OS temp directory (`%TEMP%`), and deleted immediately after transcription, cancellation, or app exit. DictaOrb never sends microphone audio over the network.
- **Model downloads:** Direct URL imports and downloads require HTTPS. Remote filenames are sanitized against path traversal and Windows reserved characters before writing to `models/`.
- **Global input simulation:** DictaOrb registers `F8` globally via Win32 `RegisterHotKey` and injects transcribed text via `SendInput`. It does not read keystrokes from other applications beyond listening for `F8` and (only while recording) `Esc`.
- **No telemetry:** There are zero analytics, crash reporters, or API keys.
