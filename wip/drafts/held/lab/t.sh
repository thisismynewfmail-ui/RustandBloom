#!/bin/sh
# the tests of the animation module: t.sh [names..]
cd /tmp/claude-0/s/988394540130/scratchpad/mill/held/lab
nice -n 4 rustc --edition 2021 -A warnings -C opt-level=1 -C codegen-units=64 -C incremental=out/inc_t -C overflow-checks=on --test --crate-name lab src/lab.rs -o out/t --extern bloom_core=deps/libbloom_core-66413e34ca8e0548.rlib --extern bloom_mill=out/libbloom_mill.rlib --extern glam=deps/libglam-e2a16a1d55371eae.rlib --extern serde=deps/libserde-bbceebaaeb900ec0.rlib --extern bloom_arms=$(ls deps/libbloom_arms-388e*.rlib) --extern rustc_hash=deps/librustc_hash-68e25e1b6d4df004.rlib --extern serde_json=deps/libserde_json-ebad57dc38eca13f.rlib -L dependency=deps 2>&1 | grep -v "^warning" | head -${ERR:-60}
