# Builds the optimized Windows release binary and packages a clean portable distribution zip.
param(
    [string]$Version = "v0.1.0",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Push-Location $Root

try {
    if (-not $SkipBuild) {
        Write-Host "Building DictaOrb release executable..." -ForegroundColor Cyan
        cargo build --release --locked
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --release failed with exit code $LASTEXITCODE"
        }
    }

    $ExeSource = Join-Path $Root "target\release\dictaorb.exe"
    if (-not (Test-Path $ExeSource)) {
        throw "Executable not found at $ExeSource. Run without -SkipBuild first."
    }

    $DistRoot = Join-Path $Root "dist"
    $PackageName = "dictaorb-$Version-windows-x64-portable"
    $StageDir = Join-Path $DistRoot $PackageName
    $ZipPath = Join-Path $DistRoot "$PackageName.zip"

    if (Test-Path $StageDir) { Remove-Item -Recurse -Force $StageDir }
    if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
    New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

    # Core executable and launcher
    Copy-Item $ExeSource -Destination (Join-Path $StageDir "dictaorb.exe")
    Copy-Item (Join-Path $Root "run.bat") -Destination (Join-Path $StageDir "run.bat")
    Copy-Item (Join-Path $Root "README.md") -Destination (Join-Path $StageDir "README.md")
    Copy-Item (Join-Path $Root "LICENSE") -Destination (Join-Path $StageDir "LICENSE")

    # Runtime visual assets (exclude Blender source/backup files and docs banner)
    $AssetsDest = Join-Path $StageDir "assets"
    New-Item -ItemType Directory -Force -Path $AssetsDest | Out-Null
    Copy-Item (Join-Path $Root "assets\pet_*.jpg") -Destination $AssetsDest
    Copy-Item (Join-Path $Root "assets\icon.ico") -Destination $AssetsDest
    Copy-Item (Join-Path $Root "assets\icon.png") -Destination $AssetsDest
    Copy-Item (Join-Path $Root "assets\animations") -Destination (Join-Path $AssetsDest "animations") -Recurse

    # Placeholder folders with clear user setup instructions
    New-Item -ItemType Directory -Force -Path (Join-Path $StageDir "models") | Out-Null
    $EngineDir = Join-Path $StageDir "engine\Release"
    New-Item -ItemType Directory -Force -Path $EngineDir | Out-Null

    $EngineNote = @"
Place whisper-cli.exe and its DLLs from https://github.com/ggml-org/whisper.cpp/releases
inside this folder (engine\Release\) before using dictation in DictaOrb.

- CPU users: download whisper-bin-x64.zip
- NVIDIA GPU users: download the CUDA/cuBLAS Windows x64 build (requires matching CUDA runtime DLLs)
"@
    Set-Content -Path (Join-Path $EngineDir "PUT_WHISPER_CLI_HERE.txt") -Value $EngineNote -Encoding UTF8

    # Create portable zip and SHA-256 checksum manifest
    Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -CompressionLevel Optimal
    $Hash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    $SumLine = "$Hash  $(Split-Path -Leaf $ZipPath)"
    Set-Content -Path (Join-Path $DistRoot "SHA256SUMS.txt") -Value $SumLine -Encoding ASCII

    Write-Host "Packaged portable app:" -ForegroundColor Green
    Write-Host "  Folder : $StageDir"
    Write-Host "  Zip    : $ZipPath"
    Write-Host "  SHA256 : $Hash"
}
finally {
    Pop-Location
}
