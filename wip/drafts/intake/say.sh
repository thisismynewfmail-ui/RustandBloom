#!/bin/bash
# say.sh <folder> <secs> : what comes in goes to the open window; waits until it has been done
D=/tmp/claude-0/s/988394540130/scratchpad/mill/intake/$1; rm -f $D/done; cat > $D/cmd.new; mv $D/cmd.new $D/cmd; n=$(wc -l < $D/log)
for i in $(seq 1 $2); do [ -f $D/done ] && break; sleep 1; done; tail -n +$((n+1)) $D/log | grep -v "^$" | cut -c1-300 | tail -30; [ -f $D/done ] || echo "(still at it)"
