#!/bin/bash
# go.sh out.png k cols words..: paint and show
cd /tmp/claude-0/s/988394540130/scratchpad/mill/house2/paint; D=../deps
[ sheet -nt tex.rs -a sheet -nt tex/soot.rs -a sheet -nt main.rs ] || { rustc --edition 2021 -A warnings -C opt-level=1 -C codegen-units=8 main.rs -o sheet --extern bloom_core=$(ls $D/libbloom_core-*.rlib | head -1) --extern rustc_hash=$D/librustc_hash-2d95dbb753b7e1df.rlib -L dependency=$D > log 2>&1 || { grep -A8 "^error" log | head -${N:-50}; exit 1; }; }
o=$1; shift; ./sheet /tmp/house_sheet.ppm "$@" && python3 -c "
from PIL import Image
Image.open('/tmp/house_sheet.ppm').save('$o')"
