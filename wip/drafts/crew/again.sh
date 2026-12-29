#!/bin/bash
# again.sh <log> <tb arguments..>: asks again for as long as somebody else is in the middle of something
S=/tmp/claude-0/s/988394540130/scratchpad; log=$1; shift
for i in $(seq 1 25); do
  $S/bin/tb "$@" > $log 2>&1
  if ! grep -q "IT DOES NOT COMPILE" $log; then break; fi
  # (if the slip is one of mine there is no use in waiting)
  if [ -n "$MINE" ] && grep -qE "$MINE" $log; then break; fi
  sleep 60
done
tail -${TAIL:-40} $log
