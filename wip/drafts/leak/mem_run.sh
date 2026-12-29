#!/bin/bash
# a game without a window that stands in the works for a good half hour, with every piece of memory written down by who asked for it: a picture of it every three minutes in leak/hp
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/leak; cd $S/play_mem || exit 1; export XDG_DATA_HOME=$S/play_mem/data; mkdir -p $XDG_DATA_HOME
export HEAPPROFILE=$L/hp/h HEAP_PROFILE_ALLOCATION_INTERVAL=0 HEAP_PROFILE_INUSE_INTERVAL=0 HEAP_PROFILE_TIME_INTERVAL=180
( for i in $(seq 1 400); do p=$(pgrep -f "leak/none2.png" | tail -1); [ -n "$p" ] && echo "$(date -u +%H:%M:%S) $(awk '/RssAnon/{print int($2/1024)}' /proc/$p/status 2>/dev/null)" >> $L/mem_run.rss; sleep 15; done ) & w=$!
LD_PRELOAD=/usr/lib/x86_64-linux-gnu/libtcmalloc.so.4 nice -n 5 timeout ${1:-3000} $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path godot --fixed-fps 20 res://scenes/main.tscn -- shot=$L/none2.png play seed=5 culture=2 hour=14 view=2 tour at=undoer.a t=0 settle=100000 > $L/mem_run.log 2>&1
kill $w
