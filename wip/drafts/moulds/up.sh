#!/bin/bash
# my stations into the tree
S=/tmp/claude-0/s/988394540130/scratchpad; ME=$S/mill/moulds; R=/home/user/RustandBloom/rust/crates/bloom_mill
for i in "$@"; do case $i in cast|book|stacker) cp $ME/src/station/$i.rs $R/src/station/$i.rs && echo "handed in $i";; *) echo "not mine: $i";; esac; done
