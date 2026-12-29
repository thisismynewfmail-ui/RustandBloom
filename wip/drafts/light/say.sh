#!/bin/bash
# say.sh <live folder name> <seconds to wait at most> 'line' 'line' ..: give a running session something to do, and wait until it has done it
S=/tmp/claude-0/s/988394540130/scratchpad/mill/light/live/$1; w=$2; shift 2
rm -f $S/done; n=$(wc -l < $S/log); printf '%s\n' "$@" > $S/.cmd; mv $S/.cmd $S/cmd
for i in $(seq 1 $w); do [ -f $S/done ] && break; sleep 1; done
[ -f $S/done ] || echo "(not done yet)"
tail -n +$((n+1)) $S/log | grep -v "jumps\|^ *at:\|backtrace\|^ *\[[0-9]\|^$" | tail -${LINES_:-25} | cut -c1-240
