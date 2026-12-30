#!/bin/bash
# the scene in which a game died of memory that somebody had written on where they should not, over and over, with every piece of memory watched (leak/dbg.log)
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/play_dbg || exit 1; export XDG_DATA_HOME=$S/play_dbg/data; unset GLIBC_TUNABLES
LD_PRELOAD=/usr/lib/x86_64-linux-gnu/libtcmalloc_debug.so.4 nice -n 3 timeout 3600 $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path godot --fixed-fps 20 -- play open=mine5 drill=mill_feeton seed=5 view=2 culture=3 hour=14 patience=450 > $S/leak/dbg.log 2>&1; echo "exit $?" >> $S/leak/dbg.log
