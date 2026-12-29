#!/bin/bash
# drill.sh <log> <words for the game..> : the self-test of the copyist without a window, in my own play folder
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/play_copyist; L=$1; shift
export XDG_DATA_HOME=$P/data
cd $P && $S/bin/room timeout ${T:-1500} godot --headless --path godot -- play "$@" > $S/double/$L.log 2>&1
grep -E "^(ok|FAILED|drilled|SCRIPT|ERROR|   +)" $S/double/$L.log | tail -${TAIL:-120} | cut -c1-500
