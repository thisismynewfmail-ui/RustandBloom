#!/bin/bash
# waits for the next build of anybody that has read what is in the tree since now, and says how it went
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/tb; H=$S/mill/flow/core
touch $H/since; t=$(date +%s)
while [ $(( $(date +%s) - t )) -lt 3000 ]; do
  sleep 3
  for f in $(find $D -maxdepth 1 -name 'fail_*.log' -newer $H/since); do
    echo "FAILED: $f at $(date -u +%T)"; python3 $S/bin/errs $f 700 14000; exit 1
  done
  if [ $D/stamp -nt $H/since ]; then echo "tests built at $(date -u +%T), begun $(cat $D/began)"; exit 0; fi
  if [ $D/libbegan -nt $H/since ]; then echo "library built at $(date -u +%T)"; touch $H/since2; fi
done
