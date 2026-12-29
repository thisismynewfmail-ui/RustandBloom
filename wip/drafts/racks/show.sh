#!/bin/bash
# show.sh <program> <name> words.. : a picture, quietly, in the background; says when it is there
cd /tmp/claude-0/s/988394540130/scratchpad/mill/racks
p=$1; n=$2; shift 2
nice -n 5 $p one "$@" > $n.log 2>&1; echo "$n $(cat $n.log | tr '\n' ' ' | cut -c1-160)"
