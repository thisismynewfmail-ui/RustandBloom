#!/bin/bash
# the ten places in the house by itself, before anything was changed
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/play_light; O=$S/mill/light/before; cd $P
for h in "metro 14" "kuro 14"; do set -- $h
  [ -s $O/s_$1_$2.png ] && continue
  SHOT_TIMEOUT=900 nice -n 5 tools/shot.sh $O/s_$1_$2.png 800x450 -- mode=works house=$1 hour=$2 at=ten t=6 cols=2 cost=1 ahead=900 > $O/s_$1_$2.log 2>&1
done
