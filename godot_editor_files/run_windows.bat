@echo off
setlocal
cd /d "%~dp0"
set EXE=Godot_v4.8-stable_win64.exe
if not exist "%EXE%" powershell -NoProfile -Command "Expand-Archive -Force -Path %EXE%.zip -DestinationPath ."
if not exist "..\godot\bin\bloom_godot.dll" (
  echo The simulation library is missing. Build it with tools\build.bat
  pause
  exit /b 1
)
start "" "%EXE%" --path "..\godot" %*
