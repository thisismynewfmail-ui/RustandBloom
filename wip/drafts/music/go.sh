#!/bin/bash
# go.sh <name> [words for band play]: build, render, draw, measure
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/music/lab; export CARGO_TARGET_DIR=$S/music/target
nice -n 3 cargo build --offline --example band 2>&1 | grep -E "^(error|warning)" -A 9 | head -${ERR:-60}
cd $S/music; n=$1; shift; B=target/debug/examples/band; mkdir -p out/p; rm -f out/p/$n.*wav out/p/$n.wav
$B play out/p/$n.wav each=1 hangs=6 "$@" && $B notes out/p/$n.csv "$@" && python3 ear/great.py sheet out/p/$n.png out/p/$n.wav notes=out/p/$n.csv && python3 ear/great.py table out/p/$n.wav out/p/$n.*.wav
