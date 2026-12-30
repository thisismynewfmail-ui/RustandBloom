#!/bin/bash
# the trial copy anew: what stands in my copy, and over it whatever is staged (next/ and the numbered changes)
S=/tmp/claude-0/s/988394540130/scratchpad; T=/tmp/claude-0/s/988394540130/scratchpad/riders/trial; C=$S/copy/riders
rm -rf /tmp/claude-0/s/988394540130/scratchpad/riders/trial; mkdir -p $T/rust $T/godot
cp -a $C/rust/crates $T/rust/crates; cp -a $C/godot/scripts $T/godot/scripts; cp -a $C/docs $T/docs
cp -r $S/riders/next/life $S/riders/next/droid $T/rust/crates/bloom_core/src/
for n in ${ED:-6 7 8 9 10}; do python3 $S/riders/edit$n.py $T || echo "edit$n fell"; done
