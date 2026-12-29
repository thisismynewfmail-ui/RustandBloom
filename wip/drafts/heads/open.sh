#!/bin/bash
# open.sh <still|window> <name> <culture> <minutes> [words ..]
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/heads/live/$2; mkdir -p $D; rm -f $D/ready $D/done $D/cmd.gd
kind=test; [ $1 = window ] && kind=game
$S/bin/mem run ${MB:-3300} $kind $S/mill/heads/open_in.sh "$@" > $D/log 2>&1
echo "$1 $2 is over: $(tail -1 $D/log | cut -c1-200)"
