#!/bin/bash
# album.sh <name> <size> "<plan>": several studio pictures in one go, into out/<name>/
S=/tmp/claude-0/s/988394540130/scratchpad; O=$S/mill/pressed/out/$1; mkdir -p $O
cd $S/play_pressed && SHOT_TIMEOUT=${SECS:-3000} nice -n -2 timeout $((${SECS:-3000}+100)) tools/shot.sh $O/last.png $2 -- mode=pressed show=album into=$O "plan=$3" > $O/log 2>&1
echo "exit $?" >> $O/log
