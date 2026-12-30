#!/usr/bin/env bash
# Render a scene off-screen and save a PNG. Works on machines with no GPU.
#   tools/shot.sh out.png [width height] -- mode=turn ...
# SHOT_FPS=20 lets every picture be a twentieth of a second of its own time, however long it takes to draw.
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
export XDG_DATA_HOME=/tmp/claude-0/s/988394540130/scratchpad/light/before/data LP_NUM_THREADS=2
exec /tmp/claude-0/s/988394540130/scratchpad/bin/room nice -n 6 timeout "${SHOT_TIMEOUT:-150}" xvfb-run -a -s "-screen 0 ${w}x${h}x24" \
  godot --path "$root/godot" --rendering-driver vulkan --audio-driver Dummy ${SHOT_FPS:+--fixed-fps "$SHOT_FPS"} --resolution "${w}x${h}" "$scene" -- "out=$out" "$@"
