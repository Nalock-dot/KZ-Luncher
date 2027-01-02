# Build KZ-Luncher v2.3 Native Rust Release + Portable ZIP package
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$RustDir = Join-Path $Root "rust-launcher"
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\.cargo\w64devkit\bin;$env:PATH"

Write-Host "[1/2] Compilation Rust (--release avec LTO)..." -ForegroundColor Cyan
Push-Location $RustDir
cargo build --release
Pop-Location

$RelDir = Join-Path $RustDir "target\release"
$Exe = Join-Path $RelDir "KZ-Luncher.exe"
$Dll = Join-Path $RelDir "WebView2Loader.dll"
$DistDir = Join-Path $Root "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

$ZipPath = Join-Path $DistDir "KZ-Luncher-v2.3.11-Windows-x64-Portable.zip"
if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }

Write-Host "[2/2] Création du pack portable : $ZipPath" -ForegroundColor Cyan
Compress-Archive -Path $Exe, $Dll -DestinationPath $ZipPath -CompressionLevel Optimal
$Info = Get-Item $ZipPath
Write-Host ("Pack prêt : {0} ({1:N2} Mo)" -f $Info.FullName, ($Info.Length / 1MB)) -ForegroundColor Green
