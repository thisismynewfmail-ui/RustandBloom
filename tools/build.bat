@echo off
rem Builds the simulation library and puts it where Godot looks for it.
rem Rust comes from https://rustup.rs
setlocal
cd /d "%~dp0..\rust"
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Get it from https://rustup.rs
  pause
  exit /b 1
)
cargo build --release -p bloom_godot
if errorlevel 1 (
  echo The library did not build. What went wrong is above.
  pause
  exit /b 1
)
copy /y target\release\bloom_godot.dll ..\godot\bin\ >nul
echo Built godot\bin\bloom_godot.dll
