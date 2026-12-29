#!/bin/sh
cd /tmp/claude-0/s/988394540130/scratchpad/mill/house
PL=deps/libparking_lot-45b30a7288486c59.rlib
rustc --edition 2021 -A warnings -C opt-level=3 -C codegen-units=4 hall.rs -o hall --extern bloom_core=deps/libbloom_core-66413e34ca8e0548.rlib --extern glam=deps/libglam-e2a16a1d55371eae.rlib --extern bloom_mill=deps/libbloom_mill.rlib --extern parking_lot=${PLX:-$PL} -L dependency=deps
