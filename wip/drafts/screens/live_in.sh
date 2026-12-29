#!/bin/bash
# live_in.sh <window|still> <name> <culture> <minutes> [world]: the running game with the scripts of my copy, that does what is written into live/<name>/cmd.gd
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/screens/live/$2; P=$S/play_screens; G=$P/godot/scripts
src=$S/copy/screens; [ -d $src/godot ] || src=/home/user/RustandBloom
cp -r $src/godot/scripts/. $G/; cp -r $src/godot/scenes/. $P/godot/scenes/; cp -r $src/godot/shaders/. $P/godot/shaders/
cp $S/mill/screens/live/live.gd $G/live.gd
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
# (whatever is written on a page is noted down as well, while somebody proof-reads: src/proof.gd)
python3 $S/mill/screens/noted.py $G/ui/ui.gd
# (a library that is older than the scripts)
sed -i 's/world\.face_way(_sitting)$/world.face_way(_sitting) if world.has_method("face_way") else Vector3.ZERO/' $G/ui/works_page.gd
cd $P; export XDG_DATA_HOME=$P/data
w=${5:-works5}; if [ "$w" = new ]; then open=""; else open="open=$w"; fi
words="play $open drill=mill_live seed=5 view=2 culture=$3 hour=14 patience=1500 by_file=$D"
if [ $1 = window ]; then export LP_NUM_THREADS=3; exec nice -n 6 timeout $(( $4 * 60 )) xvfb-run -a -s "-screen 0 1280x720x24" godot --path godot --rendering-driver vulkan --audio-driver Dummy --fixed-fps 20 --resolution ${RES:-480x270} -- $words
else exec nice -n 4 timeout $(( $4 * 60 )) xvfb-run -a -s "-screen 0 1280x720x24" godot --display-driver x11 --rendering-driver dummy --audio-driver Dummy --path godot --fixed-fps 20 --resolution 1280x720 -- $words; fi
