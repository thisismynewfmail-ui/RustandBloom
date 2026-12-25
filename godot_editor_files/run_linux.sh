#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
bin="$here/Godot_v4.8-stable_linux.x86_64"
if [[ ! -x "$bin" ]]; then
  if command -v unzip >/dev/null; then
    unzip -oq "$bin.zip" -d "$here"
  else
    python3 -m zipfile -e "$bin.zip" "$here"
  fi
  chmod +x "$bin"
fi
if [[ ! -f "$here/../godot/bin/libbloom_godot.so" ]]; then
  echo "The simulation library is missing. Build it with: tools/build.sh" >&2
  exit 1
fi
exec "$bin" --path "$here/../godot" "$@"
