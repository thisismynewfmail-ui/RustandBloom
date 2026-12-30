#!/bin/bash
# session.sh house cmdfile [words..]: as soon as the library is there, the shaders of my copy into the game, the orders into live/cmd, and open it
S=/tmp/claude-0/s/988394540130/scratchpad; h=$1; c=$2; shift 2
until tail -1 ${LB:-$S/light/lb.log} | grep -q "^ready\|NOT COMPILE"; do sleep 3; done
for f in mill_halo mill_shaft great_window; do cp $S/copy/light/godot/shaders/$f.gdshader $S/play_light/godot/shaders/; done
for f in $S/light/p7/*.gd; do cp $f $S/play_light/godot/scripts/; done
while pgrep -f "play_light/godot --rendering-driver" > /dev/null; do sleep 3; done
rm -rf $S/light/live; mkdir -p $S/light/live; cp $c $S/light/live/cmd
$S/light/open.sh $h 960x540 "$@"
mkdir -p $S/light/pics/${h}_$(date -u +%H%M); cp $S/light/live/*.png $S/light/pics/${h}_$(date -u +%H%M)/ 2>/dev/null
