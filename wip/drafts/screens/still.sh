#!/bin/bash
# still.sh <name> <culture> [minutes] [world]: the open game, without a window. `again.sh <name> [culture]` starts it anew in the same place in the queue
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/screens/live/$1; mkdir -p $D; rm -f $D/again
echo ${2:-2} > $D/culture
$S/bin/mem run 3300 test $S/mill/screens/loop.sh $1 ${3:-40} ${4:-works5}
echo "still $1 is over: $(tail -1 $D/log | cut -c1-200)"
