#!/bin/sh
# my files of the crate into the tree, and my lines into other people's
P=/tmp/claude-0/s/988394540130/scratchpad/mill/pressed; T=/home/user/RustandBloom/rust/crates/bloom_mill
mkdir -p $T/tests
cmp -s $P/src/squash.rs $T/src/squash.rs || cp $P/src/squash.rs $T/src/squash.rs
cmp -s $P/src/bale.rs $T/src/bale.rs || cp $P/src/bale.rs $T/src/bale.rs
cmp -s $P/tests/twin.rs $T/tests/twin.rs || cp $P/tests/twin.rs $T/tests/twin.rs
python3 $P/patch_tool.py $T
G=/home/user/RustandBloom/godot/shaders
for f in pressed.gdshaderinc person.gdshaderinc pressed.gdshader person.gdshader; do cmp -s $P/shaders/$f $G/$f || { cp $P/shaders/$f $G/$f; echo "put $f"; }; done
