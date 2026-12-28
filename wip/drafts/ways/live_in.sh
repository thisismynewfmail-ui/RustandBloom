#!/bin/bash
# live_in.sh <window|still> <name> <culture> <minutes>: what live.sh and still.sh start as soon as there is room for it
S=/tmp/claude-0/s/988394540130/scratchpad; W=${WHO:-ways}; L=$S/mill/ways/live; D=$S/mill/$W/live/$2; G=$S/play_$W/godot/scripts
cp $S/copy/$W/godot/scripts/drill_mill.gd $S/copy/$W/godot/scripts/drill.gd $G/; cp $L/live.gd $G/live.gd
sed -i 's/^const LONGEST := .*/const LONGEST := 99999.0/; s/^func _ready() -> void:$/func _ready() -> void:\n\tget_viewport().disable_3d = game.args.has("by_file")/' $G/drill.gd
python3 - $G/drill_mill.gd <<'P'
import sys
p=sys.argv[1]; s=open(p).read()
s=s.replace("_mill_cubes, _mill_seams]","_mill_cubes, _mill_seams, _mill_live]")
s+='''

func _mill_live() -> void:
	await load("res://scripts/live.gd").run(d, game)
'''
open(p,'w').write(s)
P
cd $S/play_$W; export XDG_DATA_HOME=$S/play_$W/data
words="play open=works5 drill=mill_live seed=5 view=2 culture=$3 hour=14 patience=450 by_file=$D"
if [ $1 = window ]; then export LP_NUM_THREADS=3; exec nice -n 6 timeout $(( $4 * 60 )) xvfb-run -a -s "-screen 0 1280x720x24" godot --path godot --rendering-driver vulkan --audio-driver Dummy --fixed-fps 20 --resolution 480x270 -- $words
else exec nice -n 4 timeout $(( $4 * 60 )) godot --headless --path godot --fixed-fps 20 -- $words; fi
