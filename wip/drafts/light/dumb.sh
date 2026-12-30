#!/bin/bash
# dumb.sh name words..: the hall without a picture: does it stand, and what does it cost the processor
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; shift; export XDG_DATA_HOME=$S/play_light/data
$S/bin/room nice -n 2 timeout 900 godot --headless --path $S/play_light/godot --audio-driver Dummy --fixed-fps 20 res://scenes/studio.tscn -- "$@" out=$S/light/p/$n.png > $S/light/p/$n.log 2>&1
