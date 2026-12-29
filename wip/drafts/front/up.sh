#!/bin/bash
# one of my stations into the tree
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/front; T=/home/user/RustandBloom/rust/crates/bloom_mill
for i in "$@"; do case $i in weigh|tally|receive|hang) cp $D/src/station/$i.rs $T/src/station/$i.rs && echo "handed in $i";; *) echo "not mine: $i";; esac; done
