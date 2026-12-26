#!/usr/bin/env bash
# Builds the simulation library and puts it where Godot looks for it.
#
#   tools/build.sh             for this machine
#   tools/build.sh windows     for Windows, from Linux or macOS (needs mingw-w64)
#   tools/build.sh debug       quicker to build, slower to run
#
# Rust comes from https://rustup.rs
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../rust"
command -v cargo >/dev/null || { echo "Rust is not installed. Get it from https://rustup.rs" >&2; exit 1; }
bin="../godot/bin"
out="${CARGO_TARGET_DIR:-target}"

# replace the file rather than write into it, so a running game keeps the one it opened
put() { cp "$1" "$bin/.new" && mv -f "$bin/.new" "$bin/$(basename "$1")" && echo "built godot/bin/$(basename "$1")"; }

case "${1:-}" in
  windows)
    rustup target add x86_64-pc-windows-gnu >/dev/null
    cargo build --release -p bloom_godot --target x86_64-pc-windows-gnu
    put "$out/x86_64-pc-windows-gnu/release/bloom_godot.dll"
    ;;
  debug | "")
    flags=(); dir=debug
    [[ -z "${1:-}" ]] && { flags=(--release); dir=release; }
    cargo build "${flags[@]}" -p bloom_godot
    case "$(uname -s)" in
      Darwin) put "$out/$dir/libbloom_godot.dylib" ;;
      MINGW* | MSYS* | CYGWIN*) put "$out/$dir/bloom_godot.dll" ;;
      *) put "$out/$dir/libbloom_godot.so" ;;
    esac
    ;;
  *) echo "usage: tools/build.sh [windows|debug]" >&2; exit 2 ;;
esac
