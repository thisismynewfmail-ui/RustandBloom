#!/bin/bash
# build.sh [tries]: the library for my own play folder; tries again when somebody else is in the middle of something
S=/tmp/claude-0/s/988394540130/scratchpad
for i in $(seq 1 ${1:-6}); do
  if $S/bin/lb stage > $S/mill/stage/lb.log 2>&1; then echo "ok $(date +%T)" >> $S/mill/stage/lb.log; exit 0; fi
  # (my own mistakes are not mended by waiting)
  if grep -q "works.rs\|works_trial.rs\|src/cast.rs\|src/sim.rs\|src/world.rs\|toy.rs" $S/mill/stage/lb.log; then echo "MINE $(date +%T)" >> $S/mill/stage/lb.log; exit 1; fi
  echo "again after $(date +%T)" >> $S/mill/stage/lb.log
  sleep 75
done
exit 1
