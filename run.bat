@echo off
cd /d "%~dp0"
if exist "%~dp0dictaorb.exe" (
    start "" "%~dp0dictaorb.exe"
) else if exist "%~dp0target\release\dictaorb.exe" (
    start "" "%~dp0target\release\dictaorb.exe"
) else (
    echo dictaorb.exe not found. Build it with: cargo build --release
    pause
)
