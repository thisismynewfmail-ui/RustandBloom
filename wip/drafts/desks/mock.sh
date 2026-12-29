#!/usr/bin/env bash
# mock.sh orders.gd [1600x900] [args..]   (output in mock.log)
S=/tmp/claude-0/s/988394540130/scratchpad/mill/desks; W=/home/user/RustandBloom; G=$S/godot
do=$1; res=${2:-1600x900}; shift 2
if [ ! -d $G ]; then mkdir -p $G; cp -r /tmp/claude-0/s/988394540130/scratchpad/play_desks/godot/. $G/; fi
( cd $W/godot && tar cf - --exclude=./bin --exclude=./.godot . ) | ( cd $G && tar xf - )
cp $S/mock/*.gd $G/scripts/; cp $S/mock/mock.tscn $G/scenes/
sed -i 's/^var world: BloomWorld$/var world/' $G/scripts/ui/screen.gd
export HOME=$S/home XDG_DATA_HOME=$S/home/data LP_NUM_THREADS=2; mkdir -p $XDG_DATA_HOME
echo 0 > /proc/self/autogroup 2>/dev/null
exec setsid timeout ${T:-900} xvfb-run -a -s "-screen 0 ${res}x24" stdbuf -oL -eL godot --path $G --rendering-driver ${DRV:-opengl3} --audio-driver Dummy --resolution $res res://scenes/mock.tscn -- do=$do "$@" > $S/mock.log 2>&1
