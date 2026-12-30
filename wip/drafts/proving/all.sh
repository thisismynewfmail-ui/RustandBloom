#!/bin/bash
# When the tool has been built: check all of mine, what goes through whom, where the weight is. Everything into all.log.
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/proving
export DOLLS=$S/mill/dolls WARES=$S/mill/wares
until grep -aq "^exit 0" lite.log; do sleep 4; done
tail -1 lite.log > all.log
grep -q "^exit 0" lite.log || { grep -E "error" -A7 lite.log | head -60 >> all.log; exit 1; }
cp target/quick/ptry ptry_a
for m in parlour proof graver; do ./ptry_a weigh $m top=34 >> all.log 2>&1; done
N=60 K=3 W=300 T=500 ./ck.sh parlour doorward nightwatch journeyman wireless pickup proof graver >> all.log 2>&1
echo "checked" >> all.log
