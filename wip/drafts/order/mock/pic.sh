#!/bin/bash
# pic.sh <out without .png> [words]: both pages on a paper world, in a window, and pictures of them
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/order/mock; mkdir -p data; out=$1; shift
for f in ui/works_order.gd ui/works_pickup.gd ui/works_store.gd ui/works_iron.gd ui/works_intake.gd; do cp $S/copy/order/godot/scripts/$f godot/scripts/$f; done; cp $S/copy/order/godot/scripts/ui/chart.gdshader* godot/scripts/ui/
export XDG_DATA_HOME=$PWD/data LP_NUM_THREADS=3
exec $S/bin/mem run 1500 game timeout 600 nice -n 4 xvfb-run -a -s "-screen 0 1600x900x24" godot --path godot --rendering-driver vulkan --audio-driver Dummy --resolution 1600x900 res://mock/mock.tscn -- "out=$out" "$@"
