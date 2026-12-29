#!/bin/bash
# do.sh <culture> <file.gd> [seconds]: has the running game do that, and shows what it says
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/${WHO:-ways}/live/$1; n=$(wc -l < $D/log); rm -f $D/done; cp $2 $D/cmd.new && mv $D/cmd.new $D/cmd.gd
for i in $(seq 1 $(( ${3:-100} * 2 ))); do [ -f $D/done ] && break; sleep 0.5; done
tail -n +$((n+1)) $D/log | grep -v "^$" | tail -${LINES_:-70} | cut -c1-${WIDE_:-400}
[ -f $D/done ] || echo "(still at it)"
