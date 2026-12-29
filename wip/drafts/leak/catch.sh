#!/bin/bash
# the same with a debugger beside it: where exactly, and what it was about to do (leak/catch.log)
S=/tmp/claude-0/s/988394540130/scratchpad; SO=/usr/lib/llvm-18/lib/clang/18/lib/linux/libclang_rt.scudo_standalone-x86_64.so
cd $S/play_dbg || exit 1; export XDG_DATA_HOME=$S/play_dbg/data; unset GLIBC_TUNABLES
timeout 900 gdb -q -batch -x $S/leak/catch.gdb -iex "set debuginfod enabled off" -ex "" --args env LD_PRELOAD=$SO SCUDO_OPTIONS="GWP_ASAN_Enabled=0" $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path godot --fixed-fps 20 -- play open=mine5 drill=mill_round seed=5 view=2 culture=3 hour=14 patience=450 pad > $S/leak/catch.log 2>&1
