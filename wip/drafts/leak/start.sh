#!/bin/bash
# start.sh <name> <words..>: the game with the libraries for handing out, out of the very tree that goes out, without a window ($S/leak/start_<name>.log)
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; shift; P=$S/play_up; export XDG_DATA_HOME=$P/data_$n
nice -n -4 timeout ${LONG:-420} $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path $P/godot --fixed-fps 20 -- "$@" > $S/leak/start_$n.log 2>&1; echo "exit $?" >> $S/leak/start_$n.log
