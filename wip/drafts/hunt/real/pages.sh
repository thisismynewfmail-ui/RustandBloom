#!/bin/bash
# pages.sh <name> <luck> <frames>: the pages without the game, under validation (VAL=0 without) and GUARD=scudo
S=/tmp/claude-0/s/988394540130/scratchpad; R=$S/real; export XDG_DATA_HOME=$R/tinydata HOME=$R/home VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json SWIFTSHADER_ANY_CHROMIUM_OFF=1 LP_NUM_THREADS=${LP:-2}; unset SANDBOX_GODOT_CPU_NOTE
V=--gpu-validation; [ "${VAL:-1}" = 0 ] && V=
if [ "$GUARD" = scudo ]; then unset GLIBC_TUNABLES; export SCUDO_OPTIONS="GWP_ASAN_Enabled=1:GWP_ASAN_SampleRate=${RATE:-50}:GWP_ASAN_MaxSimultaneousAllocations=${SLOTS:-60000}:GWP_ASAN_InstallSignalHandlers=1:GWP_ASAN_Recoverable=1"; PRE=/usr/lib/llvm-18/lib/clang/18/lib/linux/libclang_rt.scudo_standalone-x86_64.so; fi
[ -n "$PERTURB" ] && export GLIBC_TUNABLES=glibc.malloc.perturb=$PERTURB:glibc.malloc.arena_max=3
timeout ${LONG:-900} xvfb-run -a -s "-screen 0 320x180x24" env LD_PRELOAD=$PRE $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --rendering-driver ${DRIVER:-vulkan} --audio-driver Dummy $V --resolution 320x180 --path $R/pages -- luck=$2 frames=$3 crowd=${CROWD:-0} > $R/logs/pages_$1.log 2>&1; echo "exit $?" >> $R/logs/pages_$1.log
