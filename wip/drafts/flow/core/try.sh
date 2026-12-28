#!/bin/bash
# puts it in, waits for whichever build reads it first, and takes it out again at once if it does not compile: try.sh [stay]
S=/tmp/claude-0/s/988394540130/scratchpad; H=$S/mill/flow/core; D=$S/tb
rm -f $H/check.log $H/first.log
python3 $H/hand.py in; touch $H/since
$S/bin/tb --check > $H/check.log 2>&1 & pid=$!
r=1
while kill -0 $pid 2>/dev/null; do
  sleep 2
  for f in $(find $D -maxdepth 1 -name 'fail_*.log' -newer $H/since); do
    if grep -qE -- '--> crates/bloom_core/src/life/(mill/(run|deeds|routes|fitted|copies|look|mod|ledger)|scrap|society|made|bay|stage)\.rs' $f; then cp $f $H/first.log; break 2; fi
  done
done
if [ -f $H/first.log ]; then r=101; else wait $pid; r=$?; [ $r -ne 0 ] && cp $D/build.log $H/first.log; fi
if [ $r -ne 0 ] && [ "$1" != stay ]; then python3 $H/hand.py out; fi
echo "exit $r at $(date -u +%T)" | tee -a $H/check.log
