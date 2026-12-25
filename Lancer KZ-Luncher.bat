@echo off
cd /d "%~dp0"
if exist "rust-launcher\target\release\KZ-Luncher.exe" (
    start "" "rust-launcher\target\release\KZ-Luncher.exe"
) else (
    start "" pythonw main.py
)
