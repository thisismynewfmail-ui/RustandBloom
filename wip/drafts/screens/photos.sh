#!/bin/bash
# photos.sh: one set of photographs of every page in the running game, ten minutes at the most, with a window
S=/tmp/claude-0/s/988394540130/scratchpad; M=$S/mill/screens; D=$M/live/p1; mkdir -p $D; rm -f $D/ready $D/done $D/cmd.gd $D/stop
( while [ ! -e $D/ready ]; do sleep 2; done; $M/ask.sh p1 600 < $M/src/pics.gd > $M/photos.log 2>&1 ) &
RES=1280x720 $S/bin/mem run 4100 game $M/live_in.sh window p1 2 10 desks1 > $D/log 2>&1
