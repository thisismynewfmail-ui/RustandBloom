#!/bin/bash
# waits until the municipal one is there, then takes the black one with the old library
S=/tmp/claude-0/s/988394540130/scratchpad; O=$S/mill/light/before
until [ -s $O/s_metro_14.png ] || ! pgrep -f "s_metro_14.png" >/dev/null; do sleep 2; done
pkill -f "mill/light/before2.sh"
cd $S/play_light0
SHOT_TIMEOUT=900 nice -n 5 tools/shot.sh $O/s_kuro_14.png 800x450 -- mode=works house=kuro hour=14 at=ten t=6 cols=2 cost=1 ahead=900 view=2 > $O/s_kuro_14.log 2>&1
