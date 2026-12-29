#!/bin/bash
# fence.sh <name> <culture> <one in so many> [pad]: the scenes before the crash over and over, with a fence round one in so many pieces of memory: whoever writes beside one, or on one that has been given back, is caught in the act (leak/fence_<name>.log)
S=/tmp/claude-0/s/988394540130/scratchpad; SO=/usr/lib/llvm-18/lib/clang/18/lib/linux/libclang_rt.scudo_standalone-x86_64.so
cd $S/play_dbg || exit 1; export XDG_DATA_HOME=$S/play_dbg/data; unset GLIBC_TUNABLES
export SCUDO_OPTIONS="GWP_ASAN_Enabled=1:GWP_ASAN_SampleRate=$3:GWP_ASAN_MaxSimultaneousAllocations=${SLOTS:-120000}:GWP_ASAN_InstallSignalHandlers=1:GWP_ASAN_Recoverable=1"
LD_PRELOAD=$SO nice -n 2 timeout ${LONG:-5400} $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path godot --fixed-fps 20 -- play open=mine5 drill=mill_round seed=5 view=2 culture=$2 hour=14 patience=450 $4 > $S/leak/fence_$1.log 2>&1; echo "exit $?" >> $S/leak/fence_$1.log
