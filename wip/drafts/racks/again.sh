#!/bin/bash
# asks for the core's tests until it compiles: again.sh words..
S=/tmp/claude-0/s/988394540130/scratchpad
for i in 1 2 3 4 5 6; do
  $S/bin/tb "$@" > $S/mill/racks/tb.log 2>&1
  grep -q "IT DOES NOT COMPILE" $S/mill/racks/tb.log || break
  grep -E "station/head_(rack|frame|post|niche|heap)" $S/mill/racks/tb.log && break
  sleep 60
done
echo "asked $i times" >> $S/mill/racks/tb.log
