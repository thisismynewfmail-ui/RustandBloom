#!/bin/bash
# does the engine take these scripts? gdcheck.sh <play folder> script.gd ..
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/$1; shift
for f in "$@"; do XDG_DATA_HOME=$PWD/data timeout 100 godot --headless --path godot --check-only --script res://scripts/$f 2>&1 | grep -v "^Godot\|^$\|Initialize" | head -8; done
