#!/bin/bash
# t.sh <words of tests..> : builds the tests of the small workshop and runs those with the words in their names; log in t.log
S=/tmp/claude-0/s/988394540130/scratchpad
MB=${MB:-700} $S/motion/lab.sh test --profile quick -p bloom_core --lib --no-run --message-format short > $S/motion/tbuild.log 2>&1; e=$?
grep -E "error" $S/motion/tbuild.log | sed 's/core\/src\/anim\///' | cut -c1-300 | head -30
[ $e = 0 ] || { echo "exit $e"; exit $e; }
b=$(grep -oE '/tmp/[^)]*bloom_core-[0-9a-f]*' $S/motion/tbuild.log | tail -1); echo $b > $S/motion/tbin
nice -n 3 $b --test-threads=3 "$@" > $S/motion/t.log 2>&1; grep -E 'FAILED|panicked|test result' $S/motion/t.log | cut -c1-300 | head -60
