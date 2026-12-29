#!/bin/bash
# the guard rests as soon as the round it is in is over (its own process only; `kill -CONT` wakes it)
S=/tmp/claude-0/s/988394540130/scratchpad
for i in $(seq 1 400); do
  if ! pgrep -f "tb/guard/bin life::mill::" > /dev/null; then sleep 25; pgrep -f "tb/guard/bin life::mill::" > /dev/null || { for p in $(pgrep -f "$S/bin/guard"); do kill -STOP $p; echo "$(date -u +%H:%M:%S) $p rests"; done; exit 0; }; fi
  sleep 5
done
