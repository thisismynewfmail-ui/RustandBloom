#!/bin/bash
# on.sh <pid> <what..>: when that round of asking is over and it has not gone through, ask on
S=/tmp/claude-0/s/988394540130/scratchpad; H=$S/mill/held; P=$1; O=$2; shift 2
while kill -0 $P 2>/dev/null; do sleep 15; done
for i in 1 2 3 4 5 6; do
  tail -1 $O | grep -q "exit 0" && exit 0
  $H/again.sh $O "$@"
  sleep 60
done
