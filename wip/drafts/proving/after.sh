#!/bin/bash
# When the tool has been built: my tests, every place of Pickup's, the check, and what goes through whom.
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/proving
export DOLLS=$S/mill/dolls WARES=$S/mill/wares
until grep -aq "^exit" lite.log; do sleep 4; done
grep -aq "^exit 0" lite.log || { echo "it does not build"; grep -a "error" -A7 lite.log | head -40; exit 1; }
cp target/quick/ptry ptry_a
(nice -n 2 ./ptry_a tests 2>&1 | cut -c1-300 > tests.log; echo "tests are through" >> tests.log) &
(N=60 K=3 W=300 T=600 ./ck.sh parlour proof pickup > check.log 2>&1) &
(N=60 K=3 W=300 T=500 ./ck.sh graver doorward nightwatch journeyman wireless > check2.log 2>&1) &
wait
nice -n 2 ./ptry_a reach pickup places=0-26 kinds=0 many=0,1,2 seeds=1 2>&1 | cut -c1-200 > reach.log; echo through >> reach.log
echo "all through"
