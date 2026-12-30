#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/light/rust/crates; cd $S/light/p5
for f in p_*.py; do t=$(head -1 $f | sed 's/^# //'); python3 $S/light/sub.py $C/$t < $f || echo "LOOK at $f"; done
cp voxel_solid.gdshaderinc $S/copy/light/godot/shaders/voxel_solid.gdshaderinc
