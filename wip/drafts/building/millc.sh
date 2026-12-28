#!/bin/sh
# the machines as they are in the tree now, as a library for my small programs (quickly made and slow to run: nothing in it is needed often)
cd /tmp/claude-0/s/988394540130/scratchpad/mill/building
rm -rf millsrc && cp -r /home/user/RustandBloom/rust/crates/bloom_mill/src millsrc
cp mine/line.rs mine/lay.rs millsrc/ 2>/dev/null
RH=$(ls deps/librustc_hash-*.rlib | head -1); SE=$(ls deps/libserde-bbceebaaeb900ec0.rlib)
rustc --edition 2021 -A warnings -C opt-level=${O:-0} -C codegen-units=16 --crate-type rlib --crate-name bloom_mill millsrc/lib.rs -o deps/libbloom_mill.rlib.new --extern glam=deps/libglam-e2a16a1d55371eae.rlib --extern serde=$SE --extern rustc_hash=$RH -L dependency=deps && mv -f deps/libbloom_mill.rlib.new deps/libbloom_mill.rlib && echo "machines ready"
