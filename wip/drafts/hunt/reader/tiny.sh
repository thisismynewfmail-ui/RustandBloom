#!/bin/bash
# tiny.sh <name> <seconds> [arguments ..]: the little scene in a window with the software card; VAL=1 under the validation layer; TRAP=1 in the memory trap (LO, HI, AFTER)
S=/tmp/claude-0/s/988394540130/scratchpad; H=$S/play_hunt_reader
name=$1; secs=$2; shift 2
export XDG_DATA_HOME=$H/data VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json LP_NUM_THREADS=${LP:-2} HOME=$H/home; unset SANDBOX_GODOT_CPU_NOTE
V=; [ "${VAL:-0}" = 1 ] && V=--gpu-validation
P=; if [ "${TRAP:-0}" = 1 ]; then export TRAP_LO=${LO:-16} TRAP_HI=${HI:-4080} TRAP_AFTER=${AFTER:-20} TRAP_LOG=$H/logs/$name.trap; rm -f $TRAP_LOG; P=$S/leak/libtrap.so; fi
ulimit -c 0
xvfb-run -a -s "-screen 0 ${SIZE:-240x180}x24 -nolisten tcp" env LD_PRELOAD=$P timeout $secs $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --rendering-driver vulkan --audio-driver Dummy $V $EXTRA --resolution ${SIZE:-240x180} --path ${PROJ:-$H/e} ${SCENE:-res://hunt.tscn} -- "$@" > $H/logs/$name.log 2>&1
echo "exit $?" >> $H/logs/$name.log
