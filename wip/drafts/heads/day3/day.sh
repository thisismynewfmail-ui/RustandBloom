#!/bin/bash
# day.sh <name> <culture> <new|works5> [hours] [from]: a day in the capital of that people in the running game, without a window, as the book writes it; what it says goes into day3/<name>.log
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/play_heads; D=$S/mill/heads/day3
words="play"; [ "$3" != new ] && words="play open=$3"
cd $P; export XDG_DATA_HOME=$P/data
exec $S/bin/mem run ${MB:-2600} test nice -n 2 timeout 7000 godot --headless --path godot --fixed-fps ${FPS:-10} -- $words drill=attended_day hours=${4:-17} from=${5:-7} seed=5 culture=$2 view=${VIEW:-3} patience=6500 tell > $D/$1.log 2>&1
