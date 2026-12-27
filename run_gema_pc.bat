@echo off
setlocal EnableDelayedExpansion
cd /d "%~dp0"
if not exist ".venv\Scripts\python.exe" (
    echo Creating Python virtual environment...
    rem Dependencies ship wheels for Python 3.10-3.12 only; prefer a
    rem compatible interpreter over a too-new default "python".
    set "ROSE_PY=python"
    py -3.10 --version >nul 2>&1 && set "ROSE_PY=py -3.10"
    py -3.11 --version >nul 2>&1 && set "ROSE_PY=py -3.11"
    py -3.12 --version >nul 2>&1 && set "ROSE_PY=py -3.12"
    !ROSE_PY! -m venv .venv
    if errorlevel 1 (
        echo Failed to create Python virtual environment ^(.venv^).
        exit /b 1
    )
    .venv\Scripts\python.exe -m pip install --upgrade pip
    if errorlevel 1 (
        echo Failed to upgrade pip.
        exit /b 1
    )
    .venv\Scripts\python.exe -m pip install -r requirements.txt
    if errorlevel 1 (
        echo Failed to install Python dependencies.
        exit /b 1
    )
)
if not exist "rust-app\target\release\Rose.exe" (
    cargo build --locked --release --manifest-path "rust-app\Cargo.toml"
    if errorlevel 1 (
        echo Rose needs Rust and MSVC Build Tools. Build failed.
        exit /b 1
    )
)
start "" "rust-app\target\release\Rose.exe"
