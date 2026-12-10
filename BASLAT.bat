@echo off
cd /d "%~dp0"
set "BIN=%~dp0src-tauri\target\release\Studai.exe"
if not exist "%BIN%" (
    echo Studai derleniyor...
    cargo build --release --manifest-path "%~dp0src-tauri\Cargo.toml"
    if errorlevel 1 (
        pause
        exit /b 1
    )
)
start "" "%BIN%"
