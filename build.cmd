@echo off
setlocal
cd /d "%~dp0" || exit /b 1
if not exist "stage\7z.dll" exit /b 2
powershell.exe -NoProfile -NonInteractive -File "%~dp0icons.ps1" || exit /b 1
if not exist "artifacts" mkdir artifacts
if not exist "tmp" mkdir tmp
set "TEMP=%CD%\tmp"
set "TMP=%TEMP%"
set "CARGO_NET_OFFLINE=true"
set "CARGO_BUILD_JOBS=2"
set "CARGO_TARGET_DIR=%CD%\artifacts"
set "RUSTFLAGS=--remap-path-prefix=%USERPROFILE%=/build -Ctarget-feature=+crt-static -Clink-arg=/Brepro"
cargo build --release --locked --offline --manifest-path app\Cargo.toml --bins || exit /b 1
cargo build --release --locked --offline --manifest-path menu\Cargo.toml || exit /b 1
copy /b /y "artifacts\release\Dadbazip.exe" "stage\Dadbazip.exe" >nul || exit /b 1
copy /b /y "artifacts\release\dadbazip_cli.exe" "stage\Dadbazip.Cli.exe" >nul || exit /b 1
copy /b /y "artifacts\release\DadbazipMenu.dll" "stage\DadbazipMenu.dll" >nul || exit /b 1
exit /b 0
