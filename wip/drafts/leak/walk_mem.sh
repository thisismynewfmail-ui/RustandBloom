#!/bin/bash
# three times down through all of a works on foot, without a window: what it holds, written down as it goes, and by whom (leak/walk)
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/leak; cd $S/play_mem || exit 1; export XDG_DATA_HOME=$S/play_mem/data; mkdir -p $XDG_DATA_HOME $L/walk; rm -f $L/walk/*
export MALLOC_CONF="prof:true,prof_active:true,lg_prof_sample:18,lg_prof_interval:31,prof_final:true,prof_prefix:$L/walk/j,narenas:4"
LD_PRELOAD=/usr/lib/x86_64-linux-gnu/libjemalloc.so.2 nice -n 3 timeout ${1:-1500} $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path godot --fixed-fps 20 res://scenes/main.tscn -- shot=$L/none6.png play seed=5 culture=${2:-2} hour=14 view=2 tour descent pace=6 rounds=${3:-3} > $L/walk.log 2>&1
