#!/bin/bash
# open.sh house [size] [more words..]: a hall that stays open; what is to be done with it is written into live/cmd
S=/tmp/claude-0/s/988394540130/scratchpad; h=${1:-meridian}; z=${2:-960x540}; shift 2 2>/dev/null; rm -rf $S/light/live/done $S/light/live/ready; mkdir -p $S/light/live
cd $S/play_light && SHOT_FPS=20 SHOT_TIMEOUT=1450 tools/shot.sh $S/light/p/none.png $z -- mode=hall house=$h at="46,9.1,28.2>46,-22,72" cost=1 beat=500 wait=${WAIT:-420} live=$S/light/live "$@" > $S/light/live_$h.log 2>&1; echo "it has been shut" >> $S/light/live_$h.log
