#!/bin/sh
# the machines as they are in the tree now
cd /tmp/claude-0/s/988394540130/scratchpad/mill/held/lab
rm -rf millsrc && cp -r /home/user/RustandBloom/rust/crates/bloom_mill/src millsrc
rustc --edition 2021 -A warnings -C opt-level=2 --crate-type rlib --crate-name bloom_mill millsrc/lib.rs -o out/libbloom_mill.rlib --extern glam=deps/libglam-e2a16a1d55371eae.rlib --extern serde=$(ls deps/libserde-bbceebaaeb900ec0.rlib) --extern rustc_hash=deps/librustc_hash-68e25e1b6d4df004.rlib -L dependency=deps 2>&1 | grep -v "^warning" | head -40
