#!/bin/bash
# live.sh <culture> [minutes]: the running game with a window, that does what is written into live/cmd.gd (see do.sh)
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/mill/ways/live; D=$L/$1; mkdir -p $D; rm -f $D/ready $D/done $D/cmd.gd
G=$S/play_ways/godot/scripts
cp $S/copy/ways/godot/scripts/drill_mill.gd $S/copy/ways/godot/scripts/drill.gd $G/; cp $L/live.gd $G/live.gd
python3 - $G/drill_mill.gd <<'P'
import sys
p=sys.argv[1]; s=open(p).read()
s=s.replace("_mill_cubes, _mill_seams]","_mill_cubes, _mill_seams, _mill_live]")
s+='''

func _mill_live() -> void:
	await load("res://scripts/live.gd").run(d, game)
'''
open(p,'w').write(s)
import os
q=os.path.dirname(p)+"/drill.gd"; s=open(q).read()
if "by_file" not in s:
    s=s.replace("func _ready() -> void:\n","func _ready() -> void:\n\tif game.args.has(\"by_file\"):\n\t\tget_viewport().disable_3d = true\n",1)
    open(q,'w').write(s)
P
cd $S/play_ways && XDG_DATA_HOME=$S/play_ways/data LP_NUM_THREADS=3 $S/bin/room nice -n 6 timeout $(( ${2:-40} * 60 )) xvfb-run -a -s "-screen 0 1280x720x24" godot --path godot --rendering-driver vulkan --audio-driver Dummy --fixed-fps 20 --resolution 480x270 -- play tune=laps.own:1 open=works5 drill=mill_live seed=5 view=2 culture=$1 hour=14 patience=4000 by_file=$D > $D/log 2>&1
echo "live $1 is over: $(tail -1 $D/log | cut -c1-200)"
