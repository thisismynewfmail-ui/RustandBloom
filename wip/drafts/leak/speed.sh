#!/bin/bash
# speed.sh <culture>: what the works costs the main thread for a picture, floor by floor, by that thread's own clock, with the library that was handed out (leak/speed_<culture>.log)
S=/tmp/claude-0/s/988394540130/scratchpad; export XDG_DATA_HOME=$S/play_up/data_speed$1
nice -n 0 timeout 1700 $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path $S/play_up/godot res://scenes/main.tscn --fixed-fps 60 -- shot=/tmp/claude-0/s/988394540130/scratchpad/leak/none.png play open=works5 seed=5 culture=$1 hour=14 view=2 tour descent cost=1 ear=1 pace=5 tune=laps.own:1 > $S/leak/speed_$1.log 2>&1; echo "exit $?" >> $S/leak/speed_$1.log
