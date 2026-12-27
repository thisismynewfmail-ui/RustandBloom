#!/usr/bin/env bash
# Unpacks Godot the first time, lets it import the pictures and sounds, starts the game.
#   ./run_linux.sh            play
#   ./run_linux.sh --editor   open the project in the Godot editor
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
bin="$here/Godot_v4.8-stable_linux.x86_64"
game="$here/../godot"
if [[ ! -x "$bin" ]]; then
  if command -v unzip >/dev/null; then
    unzip -oq "$bin.zip" -d "$here"
  else
    python3 -m zipfile -e "$bin.zip" "$here"
  fi
  chmod +x "$bin"
fi
if [[ ! -f "$game/bin/libbloom_godot.so" ]]; then
  echo "The simulation library is missing. Build it with: tools/build.sh" >&2
  exit 1
fi
# is it the one these scripts belong to?
want="$(grep -oE 'bloom-bridge-[0-9a-f]+' "$game/scripts/game.gd" | head -n 1 || true)"
if [[ -n "$want" ]] && ! grep -aqF "$want" "$game/bin/libbloom_godot.so"; then
  echo "The simulation library in godot/bin is older or newer than the scripts. Build it with: tools/build.sh" >&2
  exit 1
fi
# anything new since the last import? then import again
stamp="$game/.godot/imported.stamp"
if [[ ! -f "$stamp" ]] || [[ -n "$(find "$game" -path "$game/.godot" -prune -o -type f \( -name '*.png' -o -name '*.glb' -o -name '*.ttf' -o -name '*.gd' -o -name '*.gdshader*' -o -name '*.tscn' \) -newer "$stamp" -print -quit)" ]]; then
  echo "Getting everything ready. This happens once, and after updates."
  "$bin" --headless --path "$game" --import >/dev/null
  touch "$stamp"
fi
exec "$bin" --path "$game" "$@"
