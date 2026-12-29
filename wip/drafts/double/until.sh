#!/bin/bash
# until.sh <log> : builds the tests until somebody else's half-written files have been finished (or the fault is mine), and then runs mine in one process
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/double/$1; W="${2:-life::double life::twins}"
for i in $(seq 1 14); do
  $S/bin/tb --check > $L.build 2>&1
  grep -q "it compiles" $L.build && break
  grep -q "life/double.rs\|life/twins.rs\|droid/pieces.rs" $S/tb/build.log && { echo "MINE"; grep -A9 "life/double.rs\|life/twins.rs\|droid/pieces.rs" $S/tb/build.log | cut -c1-300 | head -80; exit 1; }
  sleep 90
done
grep -q "it compiles" $L.build || { echo "it never compiled"; exit 1; }
cp $(readlink -f $S/tb/current) $S/double/tests.bin.new && mv -f $S/double/tests.bin.new $S/double/tests.bin
cd /home/user/RustandBloom/rust/crates/bloom_core && timeout 3400 $S/double/tests.bin $W --test-threads=1 --show-output > $L 2>&1
grep "^test \|^test result" $L | sort -u | tail -60
