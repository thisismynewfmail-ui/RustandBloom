#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/play_copyist; G=$P/godot/scripts
cp -r $S/copy/copyist/godot/scripts/. $G/
# (a library from before the notches have a price each: then the page goes by what it knows)
if ! grep -q steps_there $S/double/lib_has 2>/dev/null; then sed -i 's/return o\["steps"\]\[notch - 1\]/return o["price"]/' $G/ui/another.gd; fi
sed -i 's/^const LONGEST := .*/const LONGEST := 99999.0/; s/^func _ready() -> void:$/func _ready() -> void:\n\tget_viewport().disable_3d = true/' $G/drill.gd
cd $P; export XDG_DATA_HOME=$P/data LP_NUM_THREADS=3
exec nice -n 2 timeout 2700 xvfb-run -a -s "-screen 0 1280x720x24" godot --path godot --rendering-driver vulkan --audio-driver Dummy --fixed-fps 20 --resolution 960x540 -- "$@"
