@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>nul
if errorlevel 1 (
    echo Rust not found. Install Rust from https://rustup.rs/ and restart this script.
    pause
    exit /b 1
)
rustup target add x86_64-pc-windows-msvc
if errorlevel 1 goto failed
cargo build --release --target x86_64-pc-windows-msvc
if errorlevel 1 goto failed
copy /y "target\x86_64-pc-windows-msvc\release\YouTubeMusic.exe" "YouTubeMusic.exe" >nul
if errorlevel 1 goto failed
echo Build successful: %CD%\YouTubeMusic.exe
pause
exit /b 0
:failed
echo Build failed. See the messages above.
pause
exit /b 1
