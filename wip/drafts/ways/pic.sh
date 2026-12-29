#!/bin/bash
# pic.sh <name> <size> <words..>: one picture out of the running game, from my play folder; log beside it
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/mill/ways/pics; n=$1; size=$2; shift 2
cd $S/play_ways && SHOT_FPS=20 SHOT_TIMEOUT=${LIMIT:-900} tools/shot.sh $P/$n.png $size res://scenes/main.tscn -- shot=$P/$n.png play seed=5 "$@" > $P/$n.log 2>&1
echo "$n: $(tail -1 $P/$n.log | cut -c1-200)"
