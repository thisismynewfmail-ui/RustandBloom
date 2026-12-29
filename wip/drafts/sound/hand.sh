#!/bin/bash
# from the bench into the tree, my files only, if they differ
B=/tmp/claude-0/s/988394540130/scratchpad/mill/sound/bench/src/sound/arms; C=/home/user/RustandBloom/rust/crates/bloom_core/src/sound/arms
(cd $B/../../.. && cargo build --profile quick --examples 2>&1 | grep -E "^(error|warning)" -A 6 | head -20)
for f in mill.rs $(cd $B && ls mill/*.rs); do cmp -s $B/$f $C/$f || { cp $B/$f $C/$f; echo "handed in $f"; }; done
