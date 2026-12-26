#!/usr/bin/env bash
# Render a scene off-screen and save a PNG. Works on machines with no GPU.
#   tools/shot.sh out.png [width height] -- mode=turn ...
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$1"; shift
w=1600; h=900; scene="res://scenes/studio.tscn"
while [[ $# -gt 0 && "$1" != "--" ]]; do
  case "$1" in
    *.tscn) scene="$1" ;;
    *x*) w="${1%x*}"; h="${1#*x}" ;;
  esac
  shift
done
[[ $# -gt 0 ]] && shift
# BLOOM_DEBUG=1 tries the debug library (do not commit it: the one in godot/bin is the release)
[[ -n "${BLOOM_DEBUG:-}" ]] && cp -u "$root/rust/target/debug/libbloom_godot.so" "$root/godot/bin/"
export LP_NUM_THREADS="${LP_NUM_THREADS:-4}"
exec timeout "${SHOT_TIMEOUT:-150}" xvfb-run -a -s "-screen 0 ${w}x${h}x24" \
  godot --path "$root/godot" --rendering-driver vulkan --audio-driver Dummy --resolution "${w}x${h}" "$scene" -- "out=$out" "$@"
