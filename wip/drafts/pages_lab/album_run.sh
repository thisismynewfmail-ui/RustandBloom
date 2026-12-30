#!/bin/bash
# album.sh <list> <log> [<size> [<further words>]]: pictures out of the running game, in a world that has been put away; two at a time and out again
S=/tmp/claude-0/s/988394540130/scratchpad
env SHOT_TIMEOUT=1450 $S/play_pages/tools/shot.sh $S/shots/pages/game/x.png ${3:-1280x720} res://scenes/main.tscn -- shot=$S/shots/pages/game/x.png play open=works5 seed=5 view=2 culture=2 album=$S/pages_lab/$1 ${@:4} > $S/pages_lab/$2 2>&1
echo "exit $?" >> $S/pages_lab/$2
