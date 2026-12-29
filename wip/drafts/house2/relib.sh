#!/bin/bash
# relib.sh: take the newest ready-made libraries of the core and the machines into deps
L=/home/user/RustandBloom/rust/target/libs/quick; cd /tmp/claude-0/s/988394540130/scratchpad/mill/house2
c=$(ls -t $L/build/bloom_core/*/out/libbloom_core-*.rlib | head -1); m=$(ls -t $L/build/bloom_mill/*/out/libbloom_mill-*.rlib | head -1)
rm -f deps/libbloom_core-* deps/libbloom_mill-*; for f in $c ${c%.rlib}.rmeta $m ${m%.rlib}.rmeta; do cp -l $f deps/; done; ls -la deps/libbloom_* ; strings -n 9 $c | grep -c "lamplight"
