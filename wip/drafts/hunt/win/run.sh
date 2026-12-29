#!/bin/bash
# run.sh <name> <words..>: the Windows engine with the Windows library ($S/win/<name>.log). LONG=seconds, ENG=<engine words, instead of --headless>
S=/tmp/claude-0/s/988394540130/scratchpad; W=$S/win; n=$1; shift; cd $W/play
timeout ${LONG:-300} xvfb-run -a -s "-screen 0 ${SCR:-640x360x24}" $W/w.sh $W/godot/Godot_v4.8-stable_win64.exe ${ENG:---headless --fixed-fps 20} --path 'Z:\tmp\claude-0\s\988394540130\scratchpad\win\play\godot' "$@" > $W/$n.log 2>&1; echo "exit $?" >> $W/$n.log
