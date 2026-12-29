@echo off
cd /d "%~dp0"
if exist "rust-launcher\target\release\KZ-Luncher.exe" (
    start "" "rust-launcher\target\release\KZ-Luncher.exe"
) else (
    echo Executable introuvable : rust-launcher\target\release\KZ-Luncher.exe
    echo Compile-le d'abord avec : cd rust-launcher ^&^& cargo build --release
    pause
)
