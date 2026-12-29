#!/bin/bash
# live.sh metro|kuro [seconds] [words..]: a house by itself that stays open (studio_live.gd); do.sh gives it lines to do
S=/tmp/claude-0/s/988394540130/scratchpad; h=$1; t=${2:-1500}; shift 2; D=$S/mill/house2/live_$h; mkdir -p $D; rm -f $D/ready $D/done $D/cmd
cd $S/play_house && SHOT_TIMEOUT=$t tools/shot.sh $D/first.png 960x600 -- mode=works house=$h ahead=600 view=2 hour=14 at=undoer.a live=$D "$@" > $D/log 2>&1
echo "$h is over"
