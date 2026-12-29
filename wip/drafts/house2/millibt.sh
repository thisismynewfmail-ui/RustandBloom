#!/bin/bash
# millib.sh: the machines crate out of my copy as a library of its own (another name for the linker than the one the ready-made core was built against)
S=/tmp/claude-0/s/988394540130/scratchpad; H=$S/mill/house2; cd $H
SERDE=${SERDE:-libserde-8c80a6938904eb49.rlib}
nice -n 3 rustc --crate-name bloom_mill --crate-type rlib --edition 2021 -A warnings -C opt-level=1 -C codegen-units=16 -C metadata=house $S/mill/house2/try/rust/crates/bloom_mill/src/lib.rs --extern glam=deps/libglam-1231a5c528253405.rlib --extern rustc_hash=deps/librustc_hash-2d95dbb753b7e1df.rlib --extern serde=deps/$SERDE -L dependency=deps -o own/libbloom_mill_try.new.rlib > own/log_try 2>&1 && mv own/libbloom_mill_try.new.rlib own/libbloom_mill_try.rlib && echo "machines ready" || { grep -A9 "^error" own/log_try | head -60; exit 1; }
