#!/bin/bash
# somebody pulls one lever after the other at every desk of the municipal house, without a window: does what the game holds go on growing, and who has it? (leak/levers)
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/leak; cd $S/play_mem || exit 1; export XDG_DATA_HOME=$S/play_mem/data; mkdir -p $XDG_DATA_HOME $L/levers "$XDG_DATA_HOME/godot/app_userdata/Rust & Bloom/worlds"; rm -f $L/levers/* $L/levers.rss
ln -sfn $S/worlds/works5 "$XDG_DATA_HOME/godot/app_userdata/Rust & Bloom/worlds/works5"
sed -i 's/^const LONGEST := .*/const LONGEST := 99999.0/' godot/scripts/drill.gd
export MALLOC_CONF="prof:true,prof_active:true,lg_prof_sample:18,lg_prof_interval:31,prof_final:true,prof_prefix:$L/levers/j,narenas:4"
( for i in $(seq 1 200); do p=$(pgrep -f "drill=mill_levers.*leakrun=1" | tail -1); [ -n "$p" ] && echo "$(date -u +%H:%M:%S) $(awk '/RssAnon/{print int($2/1024)}' /proc/$p/status 2>/dev/null)" >> $L/levers.rss; sleep 15; done ) & w=$!
LD_PRELOAD=/usr/lib/x86_64-linux-gnu/libjemalloc.so.2 nice -n 3 timeout ${1:-1200} $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path godot --fixed-fps 20 -- play open=works5 drill=mill_levers seed=5 view=2 culture=2 hour=14 patience=400 leakrun=1 > $L/levers.log 2>&1
kill $w
