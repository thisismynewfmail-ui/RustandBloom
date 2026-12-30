#!/bin/bash
# open_in.sh <still|window> <name> <culture> <minutes> [words ..]: a new world, a town of that people, and it does what is written into live/<name>/cmd.gd (tell.sh <name> <seconds> <<'E' .. E)
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/mill/ways/live; D=$S/mill/heads/live/$2; G=$S/play_heads/godot/scripts; how=$1; c=$3; m=$4; shift 4
cp -r $S/copy/heads/godot/scripts/. $G/; cp $L/live.gd $G/live.gd
sed -i 's/^const LONGEST := .*/const LONGEST := 99999.0/; s/^func _ready() -> void:$/func _ready() -> void:\n\tget_viewport().disable_3d = game.args.has("by_file")/' $G/drill.gd
python3 - $G/drill_mill.gd <<'P'
import sys
p=sys.argv[1]; s=open(p).read()
s=s.replace("_mill_seams]","_mill_seams, _mill_live]",1)
s+='''

func _mill_live() -> void:
	await load("res://scripts/live.gd").run(d, game)
'''
open(p,'w').write(s)
P
cd $S/play_heads; export XDG_DATA_HOME=$S/play_heads/data
words="play drill=mill_live seed=5 view=${VIEW:-3} culture=$c hour=${HOUR:-13} patience=${PATIENCE:-1500} by_file=$D $*"
if [ $how = window ]; then export LP_NUM_THREADS=3; exec nice -n 6 timeout $(( m * 60 )) xvfb-run -a -s "-screen 0 1280x720x24" godot --path godot --rendering-driver vulkan --audio-driver Dummy --fixed-fps ${FPS:-10} --resolution ${RES:-480x270} -- $words
else exec nice -n 4 timeout $(( m * 60 )) godot --headless --path godot --fixed-fps ${FPS:-10} -- $words; fi
