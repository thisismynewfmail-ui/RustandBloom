# Godot editor

Official, unmodified builds of **Godot 4.8 stable**, the engine this project runs on.

| File | For |
|---|---|
| `Godot_v4.8-stable_win64.exe.zip` | Windows 64-bit |
| `Godot_v4.8-stable_linux.x86_64.zip` | Linux 64-bit |

macOS is not included. Get the editor from <https://godotengine.org/download/macos/>, and
build the simulation library with `tools/build.sh`, which has not been tried on a Mac.

## Run the game

* **Windows:** double-click `run_windows.bat`
* **Linux:** `./run_linux.sh`

The first time, either script unpacks the editor next to itself and lets it import the
project's pictures, models and fonts, which takes a minute. Then it starts the game.
Add `--editor` to open the project in the Godot editor instead.

Downloaded from <https://github.com/godotengine/godot/releases/tag/4.8-stable>.
`SHA512-SUMS.txt` holds Godot's published checksums (`sha512sum -c SHA512-SUMS.txt`).
Godot is MIT licensed; see `LICENSE.txt` and `COPYRIGHT.txt`.
