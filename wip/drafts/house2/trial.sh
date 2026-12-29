#!/bin/bash
# trial.sh 2 3 ..: my copy, with these pieces on top of it, in a folder of its own
cd /tmp/claude-0/s/988394540130/scratchpad/mill/house2; rm -rf try && mkdir -p try && (cd ../../copy/house && tar cf - rust/crates/bloom_core/src/world rust/crates/bloom_core/src/civ rust/crates/bloom_core/src/life rust/crates/bloom_core/src/save.rs rust/crates/bloom_core/src/llm rust/crates/bloom_mill rust/crates/bloom_godot/src godot/shaders godot/scripts/ui) | (cd try && tar xf -)
for i in "$@"; do python3 next/apply$i.py $PWD/try/ || exit 1; done
