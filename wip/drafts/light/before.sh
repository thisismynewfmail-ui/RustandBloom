#!/bin/bash
# the ten places in a real town, before anything was changed
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/play_light; O=$S/mill/light/before; cd $P
for h in "2 metro 14" "2 metro 22" "3 kuro 14" "3 kuro 22"; do set -- $h
  [ -s $O/$2_$3.png ] && continue
  SHOT_FPS=20 SHOT_TIMEOUT=900 nice -n 5 tools/shot.sh $O/$2_$3.png 800x450 res://scenes/main.tscn -- shot=$O/$2_$3.png play seed=5 culture=$1 hour=$3 tour at=ten t=0 cols=2 settle=6 cost=1 > $O/$2_$3.log 2>&1
done
