#!/bin/bash
# alone.sh metro|kuro out.png cols "x,y,z>x,y,z|..": the house by itself, from these places, on one sheet
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/play_house; export XDG_DATA_HOME=$S/play_house/data LP_NUM_THREADS=3
exec nice -n 5 timeout 900 xvfb-run -a -s "-screen 0 800x450x24" godot --path godot --rendering-driver vulkan --audio-driver Dummy --fixed-fps 20 --resolution 800x450 res://scenes/studio.tscn -- "out=$2" mode=works house=$1 "at=$4" t=${5:-1} cols=$3 ahead=600 hour=14
