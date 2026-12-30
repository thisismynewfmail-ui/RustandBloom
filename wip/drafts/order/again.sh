#!/bin/bash
# again.sh: takes my own waiting hand-in back out of the line and hands in what stands in the copy now
S=/tmp/claude-0/s/988394540130/scratchpad
for p in $(pgrep -f 'bin/handin order'); do [ $p != $$ ] && kill $p 2>/dev/null; done; sleep 1; rm -f $S/tb/train/order.waits
x=$($S/bin/takein order 2>&1 | tail -8); echo "$x" | cut -c1-160
cd $S/copy/order; git diff --name-only --diff-filter=U | grep . && exit 1
n=$(ls $S/order/handin*.log | wc -l); n=$((n+1))
nohup $S/bin/handin order "$(cat $S/order/what.txt)" > $S/order/handin$n.log 2>&1 &
echo "handin$n.log"
