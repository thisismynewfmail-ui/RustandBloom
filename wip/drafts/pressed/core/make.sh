#!/bin/sh
# make.sh [program]: my copy of the crate as a library, and a small program against the ready-made core
cd /tmp/claude-0/s/988394540130/scratchpad/mill/pressed/core
D=deps
if [ -n "$(find ../src -newer $D/libbloom_mill_mine.rlib 2>/dev/null)" ] || [ ! -f $D/libbloom_mill_mine.rlib ]; then
  rm -f $D/libbloom_mill.rlib
  rustc --edition 2021 -A warnings -C opt-level=2 -C codegen-units=8 --crate-type rlib --crate-name bloom_mill ../src/lib.rs -o $D/libbloom_mill_mine.rlib --extern glam=$D/libglam-e2a16a1d55371eae.rlib --extern serde=$D/libserde-8c80a6938904eb49.rlib --extern rustc_hash=$(ls $D/librustc_hash-*.rlib | head -1) -L dependency=$D || exit 1
fi
P=${1:-pic}
rustc --edition 2021 -A warnings -C opt-level=2 -C codegen-units=8 $P.rs -o $P --extern bloom_core=$D/libbloom_core-66413e34ca8e0548.rlib --extern glam=$D/libglam-e2a16a1d55371eae.rlib --extern bloom_mill=$D/libbloom_mill_mine.rlib -L dependency=$D
