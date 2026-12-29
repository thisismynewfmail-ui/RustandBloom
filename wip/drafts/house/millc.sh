#!/bin/sh
cd /tmp/claude-0/s/988394540130/scratchpad/mill/house
rm -rf millsrc && cp -r /home/user/RustandBloom/rust/crates/bloom_mill/src millsrc
RH=$(ls deps/librustc_hash-*.rlib | head -1); SE=$(ls deps/libserde-8c80a6938904eb49.rlib)
rustc --edition 2021 -A warnings -C opt-level=2 --crate-type rlib --crate-name bloom_mill millsrc/lib.rs -o deps/libbloom_mill.rlib --extern glam=deps/libglam-e2a16a1d55371eae.rlib --extern serde=$SE --extern rustc_hash=$RH -L dependency=deps
