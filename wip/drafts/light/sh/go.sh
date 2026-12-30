#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/light/sh; export XDG_DATA_HOME=$P/data LP_NUM_THREADS=2
$S/bin/mem run 900 game timeout 900 xvfb-run -a -s "-screen 0 640x360x24" godot --path $P --rendering-driver vulkan --audio-driver Dummy --resolution 640x360 -- "$@" > $P/log.txt 2>&1
grep -E "SHADER ERROR|ERROR|error|NOT THERE|drawn" -A4 $P/log.txt | head -60
