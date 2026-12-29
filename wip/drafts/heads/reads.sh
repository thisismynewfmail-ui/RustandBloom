#!/bin/bash
# reads.sh <script>: can the engine read that script of the laid-out game?
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/play_heads; export XDG_DATA_HOME=$S/play_heads/data
exec $S/bin/mem run 500 test timeout 100 godot --headless --path godot --check-only --script res://scripts/$1
