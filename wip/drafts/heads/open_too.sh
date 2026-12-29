#!/bin/bash
# open_too.sh <still|window> <name> <culture> <minutes> [words ..]: as open_in.sh, but the engine reads my script first, and if it cannot, that is said and nothing is started
S=/tmp/claude-0/s/988394540130/scratchpad; cp $S/copy/heads/godot/scripts/drill_attended.gd $S/play_heads/godot/scripts/drill_attended.gd
r=$(cd $S/play_heads && XDG_DATA_HOME=$S/play_heads/data timeout 100 godot --headless --path godot --check-only --script res://scripts/drill_attended.gd 2>&1)
if echo "$r" | grep -A2 "Parse Error" | grep -q .; then echo "$r"; echo "== it cannot be read"; exit 1; fi
echo "$r" | grep -iE "error" | head -5; echo "== the engine can read it"
exec $S/mill/heads/open_in.sh "$@"
