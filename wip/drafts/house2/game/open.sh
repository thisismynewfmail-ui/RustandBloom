#!/bin/bash
# open.sh <still|window> <name> <culture> <minutes> <world>: a game that does what one writes (WHO=house $S/mill/ways/ask.sh <name> <secs> < body.gd), in that world of my own copy of the game
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/house/live/$2; mkdir -p $D; rm -f $D/ready $D/done $D/cmd.gd
if [ $1 = window ]; then exec $S/bin/mem run 4100 game $S/mill/house2/game/open_in.sh "$@" > $D/log 2>&1; else exec $S/bin/mem run 2600 test $S/mill/house2/game/open_in.sh "$@" > $D/log 2>&1; fi
