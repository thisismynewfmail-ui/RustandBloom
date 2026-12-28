#!/bin/bash
# still.sh <name> <culture> [minutes] [world]
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/screens/live/$1; mkdir -p $D; rm -f $D/ready $D/done $D/cmd.gd
$S/bin/mem run 1700 test $S/mill/screens/live_in.sh still $1 $2 ${3:-40} ${4:-works5} > $D/log 2>&1
echo "still $1 is over: $(tail -1 $D/log | cut -c1-200)"
