#!/bin/bash
# nan.sh <seed> <culture>: one is carried to the counter and to where androids are made, over and over (leak/nan_<seed>.log)
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/play_nan || exit 1; export XDG_DATA_HOME=$S/play_nan/data
nice -n 0 timeout 1500 $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path godot --fixed-fps 20 -- play open=mine5 drill=mill_round seed=$1 view=2 culture=$2 hour=14 patience=450 pad > $S/leak/nan_$1.log 2>&1; echo "exit $?" >> $S/leak/nan_$1.log
