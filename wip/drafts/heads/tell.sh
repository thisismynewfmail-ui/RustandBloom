#!/bin/bash
# tell.sh <name> <seconds>: the body of `func go()` (and whatever functions follow) from stdin; what it prints comes back
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/heads/live/$1; n=$(wc -l < $D/log); rm -f $D/done
cat $S/mill/ways/live/c/head.txt - > $D/cmd.new && mv $D/cmd.new $D/cmd.gd
for i in $(seq 1 $(( ${2:-100} * 2 ))); do [ -f $D/done ] && break; sleep 0.5; done
tail -n +$((n+1)) $D/log | grep -v "^$" | tail -${LINES_:-90} | cut -c1-${WIDE_:-420}
[ -f $D/done ] || echo "(still at it)"
