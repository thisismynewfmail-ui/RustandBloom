#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad
for i in $(seq 1 14); do
  $S/bin/lb double > $S/double/lb.log 2>&1
  grep -q "^ready" $S/double/lb.log && { tail -2 $S/double/lb.log; exit 0; }
  grep -q "src/another.rs\|life/double.rs\|life/twins.rs" $S/tb/lib.log && { echo MINE; grep -A9 "src/another.rs\|life/double.rs\|life/twins.rs" $S/tb/lib.log | cut -c1-300 | head -60; exit 1; }
  sleep 120
done
echo "it never compiled"; tail -5 $S/double/lb.log
