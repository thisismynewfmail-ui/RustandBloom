#!/bin/bash
# clash.sh: with whom of those who stand before the gate would I be in dispute?
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/copy/order; H=$(git rev-parse HEAD)
for f in $S/tb/train/*.waits; do n=$(basename $f .waits); [ $n = order ] && continue; c=$(sed -n 2p $f); x=$(git merge-tree --write-tree --name-only $H $c 2>/dev/null | grep CONFLICT | sed 's/.*conflict in //' | tr '\n' ' '); echo "$n: ${x:-no}"; done
