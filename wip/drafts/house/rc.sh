#!/bin/sh
# rc.sh file.rs : builds a small program against the ready-made core
cd /tmp/claude-0/s/988394540130/scratchpad/mill/house
rustc --edition 2021 -A warnings -C opt-level=${OPT:-2} -C codegen-units=8 $1.rs -o $1 --extern bloom_core=deps/libbloom_core-66413e34ca8e0548.rlib --extern glam=deps/libglam-e2a16a1d55371eae.rlib $EXTRA -L dependency=deps
