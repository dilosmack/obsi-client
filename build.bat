@echo off
setlocal
cd /d "%~dp0"
echo === Obsi Client build (Tauri 2 + Rust, MSVC release) ===
REM Avoid spaces-in-path issues with resource compilers:
if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=%TEMP%\ObsiClient-target"
echo CARGO_TARGET_DIR=%CARGO_TARGET_DIR%
REM --features tauri/custom-protocol is REQUIRED for plain cargo builds:
REM without it Tauri stays in dev mode and loads http://localhost:1420
REM instead of the embedded frontend. (The Tauri CLI enables it itself.)
cargo +stable-x86_64-pc-windows-msvc build --release --features tauri/custom-protocol --manifest-path src-tauri\Cargo.toml
if errorlevel 1 (
  echo.
  echo BUILD GAGAL. Pastikan: 1^) VS Build Tools 2022 terinstall ^(C++ tools + Windows SDK^),
  echo 2^) rustup target MSVC sudah ditambah: rustup target add x86_64-pc-windows-msvc
  pause
  exit /b 1
)
if not exist dist mkdir dist
copy /Y "%CARGO_TARGET_DIR%\release\obsiclient.exe" "dist\ObsiClient.exe" >nul
echo.
echo SELESAI: dist\ObsiClient.exe
pause
