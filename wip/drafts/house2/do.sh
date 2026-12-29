#!/bin/bash
# do.sh metro|kuro [seconds] < lines
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/house2/live_$1; t=${2:-110}
[ -f $D/ready ] || { echo "not open yet"; tail -3 $D/log; exit 1; }
rm -f $D/done; cat > $D/.cmd && mv $D/.cmd $D/cmd
for i in $(seq $((t*2))); do [ -f $D/done ] && break; sleep 0.5; done; [ -f $D/done ] && echo done || echo "still at it"; tail -6 $D/log | cut -c1-200
