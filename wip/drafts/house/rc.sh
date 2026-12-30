#!/bin/bash
# rc.sh <file.rs> <out>: compiles a small program against the untouched library
S=/tmp/claude-0/s/988394540130/scratchpad; B=$S/house/base_lib
x="--extern bloom_mill=$B/libbloom_mill-1caf72db28a1616a.rlib --extern serde_json=$(ls $B/libserde_json-*.rlib | head -1)"
nice -n 4 rustc --edition 2021 -C opt-level=1 $1 -o $2 $x -L dependency=$B 
