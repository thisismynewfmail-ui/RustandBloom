#!/bin/bash
# p.sh <name> <size> words..: one picture of mode=works into $S/mill/stage/<name>.png, and what was said into <name>.log
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; size=$2; shift 2
cp -u /home/user/RustandBloom/godot/scripts/studio_works.gd $S/play_stage/godot/scripts/studio_works.gd
cd $S/play_stage && SHOT_TIMEOUT=${LIMIT:-560} nice -n 5 tools/shot.sh $S/mill/stage/$n.png $size -- mode=works "$@" > $S/mill/stage/$n.log 2>&1
echo "exit $? $(date +%T)" >> $S/mill/stage/$n.log
