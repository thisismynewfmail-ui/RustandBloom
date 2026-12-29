#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/screens/live/$1
while true; do
  rm -f $D/ready $D/done $D/cmd.gd $D/stop $D/again
  $S/mill/screens/live_in.sh still $1 $(cat $D/culture) $2 $3 > $D/log 2>&1
  [ -e $D/again ] || break
done
