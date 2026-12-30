#!/bin/bash
# cmp.sh before|after house: the ten places from which the light of a town house is judged, and what a picture costs there
S=/tmp/claude-0/s/988394540130/scratchpad; w=$1; h=$2; P=$([ $w = before ] && echo $S/light/before || echo $S/play_light); mkdir -p $S/light/cmp
cd $P && SHOT_FPS=20 SHOT_TIMEOUT=1450 tools/shot.sh $S/light/cmp/${h}_$w.png 800x450 -- mode=works house=$h at=ten hour=23 t=4 cost=1 cols=5 "${@:3}" > $S/light/cmp/${h}_$w.log 2>&1; tail -3 $S/light/cmp/${h}_$w.log
