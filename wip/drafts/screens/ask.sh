#!/bin/bash
# ask.sh <name> <seconds>: reads the body of `func go()` (and whatever functions follow) from stdin, has the open game do it, and shows what it says
S=/tmp/claude-0/s/988394540130/scratchpad; M=$S/mill/screens; f=$M/live/now_$1.gd
cat $M/live/head.txt - > $f
D=$M/live/$1; n=$(wc -l < $D/log); rm -f $D/done; cp $f $D/cmd.new && mv $D/cmd.new $D/cmd.gd
for i in $(seq 1 $(( ${2:-100} * 2 ))); do [ -f $D/done ] && break; sleep 0.5; done
tail -n +$((n+1)) $D/log | grep -v "^$" | tail -${LINES_:-90} | cut -c1-${WIDE_:-420}
[ -f $D/done ] || echo "(still at it)"
