#!/bin/bash
# hc.sh tests | <program>: my drawing of the house, compiled against the ready-made core of today. `tests`: its own tests (./tests words..); a program: root.rs + <program>.rs
S=/tmp/claude-0/s/988394540130/scratchpad; H=$S/mill/house2; C=$S/copy/house/rust/crates; cd $H
D=b_$1; rm -rf $D; mkdir -p $D/civ/own $D/life $D/world && cp -r $C/bloom_core/src/world/tex $C/bloom_core/src/world/tex.rs $C/bloom_core/src/world/block.rs $D/world/ && cp -r $C/bloom_core/src/civ/own/mill $C/bloom_core/src/civ/own/mill.rs $D/civ/own/ && cp $C/bloom_core/src/civ/ways.rs $D/civ/ && cp $C/bloom_core/src/life/space.rs $D/life/
python3 cuttests.py $D/life/space.rs $D/civ/ways.rs $D/world/block.rs $D/world/tex.rs
[ $1 = route -o $1 = spansat ] && cat ways_more.rs >> $D/civ/ways.rs
# (the router out of my copy too)
cp $C/bloom_mill/src/lay.rs $D/lay.rs; sed -i 's/crate::flow/bloom_mill::flow/g' $D/lay.rs; python3 cuttests.py $D/lay.rs
sed -i 's/^use bloom_mill::{lay, plan};/use crate::lay; use bloom_mill::plan;/; s/bloom_mill::lay::/crate::lay::/g' $D/civ/own/mill/*.rs $D/civ/own/mill.rs
CORE=$(ls deps/libbloom_core-*.rlib | head -1); RH=deps/librustc_hash-2d95dbb753b7e1df.rlib; T=""
if [ $1 = tests ]; then cp root.rs $D/main.rs; T=--test; else cat root.rs $1.rs > $D/main.rs; fi; sed -i 's/bloom_mill::lay::/crate::lay::/g' $D/main.rs; sed -i 's/^pub mod civ {/pub mod lay;\npub mod civ {/' $D/main.rs
nice -n 5 rustc $T --crate-name house_$1 --edition 2021 -A warnings -C opt-level=${OPT:-2} -C codegen-units=8 $D/main.rs -o $1.new --extern bloom_core=$CORE --extern glam=deps/libglam-1231a5c528253405.rlib --extern bloom_mill=$([ -f own/libbloom_mill.rlib ] && echo own/libbloom_mill.rlib || ls deps/libbloom_mill-*.rlib) --extern parking_lot=$(ls deps/libparking_lot-*.rlib | tail -1) --extern rustc_hash=$RH -L dependency=deps > $D/log 2>&1 && mv -f $1.new $1 && echo "$1 ready" || { grep -A9 "^error" $D/log | head -${N:-60}; exit 1; }
