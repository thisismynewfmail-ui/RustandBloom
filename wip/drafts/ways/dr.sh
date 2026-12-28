#!/bin/bash
# dr.sh <name> <words..>: the self-test without a window, from my play folder; what it says is in pics/<name>.log
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/mill/ways/pics; n=$1; shift
cd $S/play_ways && XDG_DATA_HOME=$S/play_ways/data $S/bin/room nice -n 6 timeout ${LIMIT:-1500} godot --headless --path godot -- play seed=5 view=2 patience=600 tell "$@" > $P/$n.log 2>&1
echo "$n: $(grep -c '^FAILED' $P/$n.log) failed, $(tail -1 $P/$n.log | cut -c1-200)"
