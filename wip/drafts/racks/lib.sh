#!/bin/bash
# asks for the game's library until it compiles
S=/tmp/claude-0/s/988394540130/scratchpad
for i in 1 2 3 4 5 6 7 8; do
  $S/bin/lb racks > $S/mill/racks/lib.log 2>&1
  grep -q "^ready" $S/mill/racks/lib.log && break
  sleep 90
done
echo "asked $i times" >> $S/mill/racks/lib.log
