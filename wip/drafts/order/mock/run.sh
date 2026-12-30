#!/bin/bash
# run.sh [words]: both pages on a paper world, without a screen
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/order/mock; mkdir -p data
for f in ui/works_order.gd ui/works_pickup.gd ui/works_store.gd ui/works_iron.gd ui/works_intake.gd; do cp $S/copy/order/godot/scripts/$f godot/scripts/$f; done; cp $S/copy/order/godot/scripts/ui/chart.gdshader* godot/scripts/ui/
cp $S/copy/order/godot/scripts/{drill_order,drill,studio_windows,game}.gd godot/scripts/
XDG_DATA_HOME=$PWD/data exec $S/bin/mem run 620 test timeout 100 godot --headless --path godot res://mock/mock.tscn -- "$@"
