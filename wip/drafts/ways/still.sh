#!/bin/bash
# still.sh <name> <culture> [minutes]: the same without a window: for whoever tries things out, and takes no pictures. Orders go into live/<name>/cmd.gd (ask.sh <name> ..)
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/${WHO:-ways}/live/$1; mkdir -p $D; rm -f $D/ready $D/done $D/cmd.gd
$S/bin/mem run ${MB:-3300} test $S/mill/ways/live_in.sh still $1 $2 ${3:-40} ${4:-works5} > $D/log 2>&1
echo "still $1 is over: $(tail -1 $D/log | cut -c1-200)"
