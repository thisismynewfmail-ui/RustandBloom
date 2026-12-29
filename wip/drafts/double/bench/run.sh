#!/bin/bash
# compile and draw: run.sh [models] [grade]
B=/tmp/claude-0/s/988394540130/scratchpad/double/bench; cd $B
CARGO_TARGET_DIR=$B/target nice -n 5 cargo test --offline --profile quick --no-run 2>&1 | grep -E "^(error|warning: unused)|-->|^ +\||panicked" | head -${ERR:-40}
T=$(ls -t target/quick/build/headbench/*/out/headbench-* | grep -v '\.' | head -1)
rm -f pics/*.ppm; MODELS=$1 GRADE=$2 KIT=$B/pics $T droid::pieces::tests::pictures --ignored --nocapture 2>&1 | grep -E "panicked|result|sees" -A3
$T droid::pieces --nocapture 2>&1 | grep -vE "^running|^$" | tail -${TAIL:-24}
cd pics && for f in *.ppm; do convert $f ${f%.ppm}.png && rm $f; done
convert $(ls face_*.png) -append -filter point -resize 300% faces.png; rm -f face_*.png
