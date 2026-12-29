#!/bin/bash
# queue.sh <program> <list> : draws one picture after another, a line each: name, and the words for the tool; stops at a line "end"
cd /tmp/claude-0/s/988394540130/scratchpad/mill/racks
i=0
while true; do
  i=$((i+1)); l=$(sed -n "${i}p" $2)
  if [ -z "$l" ]; then i=$((i-1)); sleep 3; [ -e $2.stop ] && break; continue; fi
  [ "$l" = end ] && break
  set -- $1 $2 $l
  p=$1; f=$2; n=$3; shift 3
  timeout 400 nice -n 5 $p one $1 pics/$n.png "${@:2}" > pics/$n.log 2>&1
  echo "$n $(date +%H:%M:%S)" >> $f.done
  set -- $p $f
done
echo over >> $2.done
