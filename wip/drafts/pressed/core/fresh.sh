#!/bin/sh
# body and droid as they are in the tree now, with my lines in them
cd /tmp/claude-0/s/988394540130/scratchpad/mill/pressed/core; T=/home/user/RustandBloom/rust/crates/bloom_core/src
rm -rf src/droid src/body; cp -r $T/droid src/droid; cp -r $T/body src/body; cat pressed.rs tests_tail.rs > src/droid/pressed.rs; python3 wire.py $PWD/src droid | grep -v wired
