#!/bin/bash
# live.sh <culture> [minutes]: the running game with a window, that does what is written into live/<culture>/cmd.gd (ask.sh); twenty-five minutes at the longest
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/${WHO:-ways}/live/$1; mkdir -p $D; rm -f $D/ready $D/done $D/cmd.gd
$S/bin/mem run 3500 game $S/mill/ways/live_in.sh window $1 $1 ${2:-25} ${3:-works5} > $D/log 2>&1
echo "live $1 is over: $(tail -1 $D/log | cut -c1-200)"
