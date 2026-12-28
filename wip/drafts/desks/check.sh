#!/usr/bin/env bash
# do my scripts parse?
S=/tmp/claude-0/s/988394540130/scratchpad/mill/desks; G=$S/godot; W=/home/user/RustandBloom
cp $W/godot/scripts/ui/works_*.gd $G/scripts/ui/; cp $S/mock/*.gd $G/scripts/
export HOME=$S/home XDG_DATA_HOME=$S/home/data
for f in ${@:-$(cd $W/godot/scripts/ui && ls works_*.gd)}; do timeout 60 godot --headless --path $G --check-only --script res://scripts/ui/$f 2>&1 | grep -A1 "Parse Error\|SCRIPT ERROR\|Compile" | grep -v "^--" | head -8; done; echo checked
