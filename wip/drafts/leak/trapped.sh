#!/bin/bash
# trapped.sh <name> <culture> [pad]: all that one can do with one's hands in a works, over and over, in the trap (leak/trap_<name>.log what the game says, leak/trap_<name>.txt what the trap says)
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/play_dbg || exit 1; export XDG_DATA_HOME=$S/play_dbg/data; rm -f $S/leak/trap_$1.txt
export TRAP_LO=${LO:-200} TRAP_HI=${HI:-4080} TRAP_AFTER=${AFTER:-90} TRAP_LOG=$S/leak/trap_$1.txt
LD_PRELOAD=$S/leak/libtrap.so nice -n 0 timeout ${LONG:-5400} $S/godot_bin/Godot_v4.8-stable_linux.x86_64 --headless --path godot --fixed-fps 20 -- play open=mine5 drill=mill_round seed=5 view=2 culture=$2 hour=14 patience=450 $3 > $S/leak/trap_$1.log 2>&1; echo "exit $?" >> $S/leak/trap_$1.log
