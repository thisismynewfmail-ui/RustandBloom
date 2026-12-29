#!/bin/bash
# the walk down through a works, twice: with the memory as the system hands it out, and with fewer heaps for all the threads together; what is held at the end of each round (leak/arena_*.log)
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/leak; cd $S/play_mem2 || exit 1; export XDG_DATA_HOME=$S/play_mem2/data; mkdir -p $XDG_DATA_HOME
one() { nice -n 3 timeout 900 $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path godot --fixed-fps 20 res://scenes/main.tscn -- shot=$L/arena.png play seed=5 culture=2 hour=14 view=2 tour descent pace=8 rounds=3 cost=1 tune=laps.own:1 > $L/arena_$1.log 2>&1 &
  p=$!; : > $L/arena_$1.rss; while kill -0 $p 2>/dev/null; do g=$(pgrep -f "leak/arena.png" | tail -1); [ -n "$g" ] && echo "$(date -u +%H:%M:%S) $(awk '/RssAnon/{print int($2/1024)}' /proc/$g/status 2>/dev/null)" >> $L/arena_$1.rss; sleep 10; done; }
one plain
export GLIBC_TUNABLES=glibc.malloc.arena_max=3:glibc.malloc.mmap_threshold=2097152:glibc.malloc.trim_threshold=33554432
one few
