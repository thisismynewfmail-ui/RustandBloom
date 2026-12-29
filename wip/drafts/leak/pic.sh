#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; export XDG_DATA_HOME=$S/play_pic/data LP_NUM_THREADS=3
nice -n 2 timeout 600 xvfb-run -a -s "-screen 0 1280x720x24" $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --path $S/play_pic/godot --rendering-driver vulkan --audio-driver Dummy --fixed-fps 20 --resolution 1280x720 -- play open=$1 drill=mill_photo seed=5 view=1 hour=14 patience=450 culture=$2 > $S/leak/pic_$1.log 2>&1; echo "exit $?" >> $S/leak/pic_$1.log
