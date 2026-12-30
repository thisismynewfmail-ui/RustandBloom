#!/bin/bash
# go.sh <name> <seconds> [game arguments ..]: the game in a window as on a player's machine (Vulkan, a real sound server), under the validation layer unless VAL=0; GUARD=scudo|trap|"" ; log: logs/<name>.log
S=/tmp/claude-0/s/988394540130/scratchpad; R=$S/real; P=$S/play_hunt_real
name=$1; secs=$2; shift 2
export XDG_DATA_HOME=${DATA:-$P/data} PULSE_SERVER=unix:$R/run/pulse/native VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json SWIFTSHADER_ANY_CHROMIUM_OFF=1 LP_NUM_THREADS=${LP:-3}
export HOME=$R/home; mkdir -p $HOME/.cache; unset SANDBOX_GODOT_CPU_NOTE
V=--gpu-validation; [ "${VAL:-1}" = 0 ] && V=
[ "${SYNC:-0}" = 1 ] && export VK_LAYER_ENABLES=VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT
if [ "$GUARD" = scudo ]; then unset GLIBC_TUNABLES; export SCUDO_OPTIONS="GWP_ASAN_Enabled=1:GWP_ASAN_SampleRate=${RATE:-300}:GWP_ASAN_MaxSimultaneousAllocations=${SLOTS:-60000}:GWP_ASAN_InstallSignalHandlers=1:GWP_ASAN_Recoverable=1"; PRE=/usr/lib/llvm-18/lib/clang/18/lib/linux/libclang_rt.scudo_standalone-x86_64.so; fi
if [ "$GUARD" = trap ]; then export TRAP_LO=${LO:-200} TRAP_HI=${HI:-4080} TRAP_AFTER=${AFTER:-90} TRAP_LOG=$R/logs/$name.trap; rm -f $TRAP_LOG; PRE=$S/leak/libtrap.so; fi
[ -n "$PERTURB" ] && export GLIBC_TUNABLES=glibc.malloc.perturb=$PERTURB:glibc.malloc.arena_max=3:glibc.malloc.mmap_threshold=2097152:glibc.malloc.trim_threshold=33554432
ulimit -c 0
cd $R
xvfb-run -a -s "-screen 0 ${SIZE:-640x360}x24 -nolisten tcp" env LD_PRELOAD=$PRE timeout $secs $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --rendering-driver ${DRIVER:-vulkan} --audio-driver ${SOUND:-PulseAudio} $V $EXTRA --resolution ${SIZE:-640x360} --path ${PROJ:-$P/godot} -- "$@" > $R/logs/$name.log 2>&1
echo "exit $?" >> $R/logs/$name.log
# (what comes next in the same place in the line, if there is anything)
[ -x $R/after_$name.sh ] && exec $R/after_$name.sh
