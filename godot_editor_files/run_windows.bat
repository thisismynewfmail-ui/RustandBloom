@echo off
rem Unpacks Godot the first time, lets it import the pictures and sounds, starts the game.
rem   run_windows.bat            play
rem   run_windows.bat --editor   open the project in the Godot editor
setlocal
cd /d "%~dp0"
set EXE=Godot_v4.8-stable_win64.exe
if not exist "%EXE%" powershell -NoProfile -Command "Expand-Archive -Force -Path '%EXE%.zip' -DestinationPath ."
if not exist "%EXE%" (
  echo Godot could not be unpacked. Unzip %EXE%.zip into this folder by hand.
  pause
  exit /b 1
)
if not exist "..\godot\bin\bloom_godot.dll" (
  echo The simulation library is missing. Build it with tools\build.bat
  pause
  exit /b 1
)
rem is it the one these scripts belong to?
powershell -NoProfile -Command "$m=Select-String -Path '..\godot\scripts\game.gd' -Pattern 'bloom-bridge-[0-9a-f]+' | Select-Object -First 1; if (!$m) { exit 0 }; $b=[Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes((Resolve-Path '..\godot\bin\bloom_godot.dll'))); if ($b.Contains($m.Matches[0].Value)) { exit 0 } else { exit 1 }"
if errorlevel 1 (
  echo The simulation library in godot\bin is older or newer than the scripts. Build it with tools\build.bat
  pause
  exit /b 1
)
rem anything new since the last import? then import again
powershell -NoProfile -Command "$s='..\godot\.godot\imported.stamp'; if (!(Test-Path $s)) { exit 1 }; $t=(Get-Item $s).LastWriteTime; if (Get-ChildItem ..\godot -Recurse -File -Include *.png,*.glb,*.ttf,*.gd,*.gdshader,*.gdshaderinc,*.tscn | Where-Object { $_.LastWriteTime -gt $t } | Select-Object -First 1) { exit 1 }"
if errorlevel 1 (
  echo Getting everything ready. This happens once, and after updates.
  start "" /wait "%EXE%" --headless --path "..\godot" --import
  echo done> "..\godot\.godot\imported.stamp"
)
start "" "%EXE%" --path "..\godot" %*
