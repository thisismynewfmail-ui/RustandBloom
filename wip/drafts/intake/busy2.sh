#!/bin/bash
# how many more people are to be under way because of the row: 0 to 6, both houses, five worlds, three hours each
S=/tmp/claude-0/s/988394540130/scratchpad
MB=1200 J=2 N=400 $S/mill/intake/w.sh build --offline --profile quick -p bloom_mill --example busy > $S/mill/intake/busy2.build 2>&1
B=$S/copy/intake/target/quick/examples/busy; [ -f $B ] || B=$(find $S/copy/intake/target/quick -name "busy*" -type f -executable | head -1)
for n in 0 2 3 4 6; do for h in 0 1; do for s in 5 6 7 8 9; do ROWN=$n FULL=1 LAID=$S/mill/intake/laid.txt nice -n 2 $B $h 6 $s > $S/mill/intake/b2_${n}_${h}_$s.txt 2>&1; done; done; done
echo done > $S/mill/intake/busy2.done
