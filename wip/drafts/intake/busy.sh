#!/bin/bash
# how much of the time each station is at work, with as many people in the pipe as before and with two more
S=/tmp/claude-0/s/988394540130/scratchpad; W=$S/mill/intake/next2/w; F=$W/crates/bloom_mill/src/works.rs; cd $W
for v in new old; do
  cp $S/copy/intake/rust/crates/bloom_mill/src/works.rs $F; [ $v = old ] && sed -i 's/new(false) + coming - row.min(2)/new(false) + coming/' $F
  MB=1200 J=2 N=400 $S/mill/intake/w.sh build --offline --profile quick -p bloom_mill --example busy > $S/mill/intake/busy_$v.build 2>&1
  B=$(ls -t $S/copy/intake/target/quick/examples/busy 2>/dev/null | head -1); [ -z "$B" ] && B=$(find $S/copy/intake/target/quick -name "busy*" -type f -executable -printf '%T@ %p\n' | sort -rn | head -1 | cut -d' ' -f2)
  cp $B $S/mill/intake/busy_$v
  for h in 0 1; do for s in 5 6 7; do FULL=1 LAID=$S/mill/intake/laid.txt nice -n 2 $S/mill/intake/busy_$v $h 6 $s > $S/mill/intake/busy_${v}_${h}_$s.txt 2>&1; done; done
done
echo done > $S/mill/intake/busy.done
