#!/bin/bash
# my files into the tree, and my few lines into everybody's, as they stand at this moment
S=/tmp/claude-0/s/988394540130/scratchpad; T=$S/mill/throat; R=/home/user/RustandBloom/rust/crates/bloom_mill
python3 $T/patch/degrees.py $R && python3 $T/patch/arc.py $R || exit 1
for m in throat head_lamp head_signal; do [ -f $T/src/station/$m.rs ] && { cmp -s $T/src/station/$m.rs $R/src/station/$m.rs || { cp $T/src/station/$m.rs $R/src/station/$m.rs; echo "handed in $m"; }; }; done
python3 $T/patch/mods.py $R
