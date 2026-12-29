#!/bin/sh
# lab.sh: body and droid as they are in src, as a library (out: deps/liblab.rlib)
cd /tmp/claude-0/s/988394540130/scratchpad/mill/pressed/core
D=deps
if [ -n "$(find ../mini/src -newer $D/libbloom_mill_mine.rlib 2>/dev/null)" ] || [ ! -f $D/libbloom_mill_mine.rlib ]; then
  rustc --edition 2021 -A warnings -C opt-level=2 -C codegen-units=16 --crate-type rlib --crate-name bloom_mill ../mini/src/lib.rs -o $D/libbloom_mill_mine.rlib --extern glam=$D/libglam-e2a16a1d55371eae.rlib --extern serde=$D/libserde-bbceebaaeb900ec0.rlib --extern rustc_hash=$D/librustc_hash-68e25e1b6d4df004.rlib -L dependency=$D || exit 1
fi
rustc --edition 2021 -A warnings -C opt-level=${OPT:-2} -C codegen-units=64 -C incremental=${INC:-inc} $* --crate-name lab src/lab.rs --extern bloom_core=$D/libbloom_core-66413e34ca8e0548.rlib --extern bloom_mill=$D/libbloom_mill_mine.rlib --extern glam=$D/libglam-e2a16a1d55371eae.rlib --extern serde=$D/libserde-bbceebaaeb900ec0.rlib --extern bloom_arms=$(ls $D/libbloom_arms-388e*.rlib) --extern rustc_hash=$D/librustc_hash-68e25e1b6d4df004.rlib --extern serde_json=$D/libserde_json-ebad57dc38eca13f.rlib -L dependency=$D
