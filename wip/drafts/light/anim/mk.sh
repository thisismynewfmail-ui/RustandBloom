#!/bin/bash
# the part about movement by itself, with its tests, against the newest ready-made core: mk.sh, then ./anim_tests held::
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/light/anim; C=$S/copy/light/rust/crates/bloom_core/src
rm -rf src/anim && cp -r $C/anim src/
# (the one test that takes its movements from another part of the core: two of the same name are not the same here)
sed -i 's/(d.act, d.stance) = (s.act, s.stance);/(d.act, d.stance) = unsafe { (std::mem::transmute(s.act), std::mem::transmute(s.stance)) };/' src/anim/mod.rs
n() { ls -t deps/lib$1-*.rlib 2>/dev/null | head -1; }
X="--extern bloom_core=$(n bloom_core) --extern bloom_mill=$(n bloom_mill) --extern bloom_arms=$(n bloom_arms) --extern glam=deps/libglam-1231a5c528253405.rlib --extern rustc_hash=deps/librustc_hash-2d95dbb753b7e1df.rlib"
for x in parking_lot serde serde_json; do f=$(n $x); [ -n "$f" ] && X="$X --extern $x=$f"; done
nice -n 5 rustc --test --crate-name anim_only --edition 2021 -A warnings -C opt-level=2 -C codegen-units=8 src/main.rs -o anim_tests $X -L dependency=deps
