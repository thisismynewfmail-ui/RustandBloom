#!/bin/bash
# town.sh <play folder> <name> <culture> <hour> words..: ten places of a works in the real town
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/$1; O=$S/mill/light/town/$2; c=$3; h=$4; shift 4; cd $P
SHOT_FPS=20 SHOT_TIMEOUT=1480 tools/shot.sh $O.png 640x360 res://scenes/main.tscn -- shot=$O.png play open=works5 seed=5 culture=$c hour=$h view=2 tour at=ten t=0 cols=2 settle=6 "$@" > $O.log 2>&1
grep -c "SHADER ERROR" $O.log; tail -3 $O.log | cut -c1-200
