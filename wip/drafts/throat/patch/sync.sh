#!/bin/bash
# the newest of everybody else's into my copy; mine stay as they are; patches again
S=/tmp/claude-0/s/988394540130/scratchpad; T=$S/mill/throat; R=/home/user/RustandBloom/rust/crates/bloom_mill
cd $R || exit 1
for f in $(ls src/*.rs src/station/*.rs examples/*.rs); do
  case "$f" in src/station/throat.rs|src/station/head_lamp.rs|src/station/head_signal.rs|src/station/head_try.rs) [ -f $T/$f ] && continue;; esac
  cmp -s $R/$f $T/$f || cp $R/$f $T/$f
done
cd $T
python3 patch/degrees.py . || exit 1
python3 patch/arc.py . || exit 1
python3 patch/mods.py . head_try
python3 patch/trim.py
