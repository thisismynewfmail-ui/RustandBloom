#!/bin/sh
# the core's half into a tree: handin_core.sh <src folder of bloom_core>
P=/tmp/claude-0/s/988394540130/scratchpad/mill/pressed/core; T=${1:-/home/user/RustandBloom/rust/crates/bloom_core/src}
cat $P/pressed.rs $P/tests_tail.rs > $P/.whole.rs
cmp -s $P/.whole.rs $T/droid/pressed.rs || { cp $P/.whole.rs $T/droid/pressed.rs; echo "put droid/pressed.rs"; }
cmp -s $P/new/life_pressed.rs $T/life/pressed.rs || { cp $P/new/life_pressed.rs $T/life/pressed.rs; echo "put life/pressed.rs"; }
python3 $P/wire.py $T all
