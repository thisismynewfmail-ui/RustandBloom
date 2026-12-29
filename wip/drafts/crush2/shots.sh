#!/bin/bash
# one picture after another out of a list; the binary is copied first, so that a build does not get in the way
cd /tmp/claude-0/s/988394540130/scratchpad/mill/crush2
B=./mill_$1; shift
while read -r line; do [ -z "$line" ] && continue; set -- $line; out=$2; $B one $1 pic/$out.png "${@:3}" >> pic/log.txt 2>&1; echo "$(date +%H:%M:%S) $out" >> pic/log.txt; done
echo "$(date +%H:%M:%S) all" >> pic/log.txt
