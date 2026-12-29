#!/bin/bash
# run.sh <old|lead> <words ..>: a game without a window, and how its memory goes, every twenty seconds
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; shift
[ $n = old ] && P=$S/leak/old || P=$S/play_$n
cd $P; export XDG_DATA_HOME=$S/leak/data_$n; mkdir -p $XDG_DATA_HOME
[ $n = old ] && [ ! -d godot/.godot/imported ] && timeout 170 xvfb-run -a godot --headless --path godot --import > import.log 2>&1
timeout 1500 godot --headless --path godot -- "$@" > $S/leak/$n.log 2>&1 &
sleep 1; p=$(pgrep -P $! godot || pgrep -f "path godot -- $*" | tail -1); : > $S/leak/$n.rss
while kill -0 $p 2>/dev/null; do echo "$(ps -o etimes= -p $p | tr -d ' ') $(awk '/RssAnon/{print int($2/1024)}' /proc/$p/status 2>/dev/null)" >> $S/leak/$n.rss; sleep 20; done
echo "ended" >> $S/leak/$n.rss
