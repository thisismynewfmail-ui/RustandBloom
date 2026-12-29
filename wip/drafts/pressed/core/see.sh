#!/bin/sh
cd /tmp/claude-0/s/988394540130/scratchpad/mill/pressed/core; D=deps
rustc --edition 2021 -A warnings -C opt-level=2 -C codegen-units=8 see.rs -o see --extern lab=$D/liblab.rlib --extern glam=$D/libglam-e2a16a1d55371eae.rlib --extern bloom_mill=$D/libbloom_mill_mine.rlib -L dependency=$D
