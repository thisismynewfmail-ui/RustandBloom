#!/bin/bash
# the previewer alone, against the crate as it was built last
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/light/see; python3 take.py || exit 1
T=$S/copy/light/target/see/debug/build; L=$(find $T \( -name "*.rlib" -o -name "*.so" \) -printf '%h\n' | sort -u | sed 's/^/-L dependency=/' | tr '\n' ' '); x() { ls -t $(find $T -name "lib$1-*.rlib") | head -1; }
$S/bin/mem run 700 test nice -n 2 rustc --edition 2021 -C opt-level=2 --crate-name see src/main.rs -o see $L --extern bloom_mill=$(x bloom_mill) --extern glam=$(x glam) --extern rustc_hash=$(x rustc_hash) > rc.log 2>&1; grep -E "^error" -A7 rc.log | head -${N:-60} | cut -c1-200; tail -1 rc.log; ls -la see | cut -c20-80
