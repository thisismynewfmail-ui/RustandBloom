#!/bin/bash
# the trial copy anew, for the lab: what stands in my copy just now, and over it whatever of the shapes is newer outside of it
S=/tmp/claude-0/s/988394540130/scratchpad; T=/tmp/claude-0/s/988394540130/scratchpad/riders/trial; C=$S/copy/riders
pgrep -f "cargo build --offline --profile quick" | while read p; do [ "$(readlink /proc/$p/cwd)" = "$S/riders/lab" ] && echo "THE LAB IS BUILDING ($p): not now" && exit 1; done || exit 1
for c in bloom_core bloom_arms; do ( cd $C/rust/crates && tar cf - $c ) | ( cd $T/rust/crates && tar xf - ); done
cp $S/riders/home/droid/wrought/borne.rs $T/rust/crates/bloom_core/src/droid/wrought/borne.rs
