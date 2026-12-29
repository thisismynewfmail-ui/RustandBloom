#!/bin/bash
# see.sh <play folder> <out without .png> <WxH> <timeout> words.. : one picture run of the house by itself
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/$1; O=$S/mill/light/$2; size=$3; t=$4; shift 4; mkdir -p "$(dirname $O)"; cd $P
SHOT_TIMEOUT=$t tools/shot.sh $O.png $size -- mode=works "$@" > $O.log 2>&1
grep -c "SHADER ERROR\|Error compiling" $O.log; grep -v "backtrace\|GDScript\|^ *at:\|jumps\|^ *\[[0-9]\|^$" $O.log | tail -16 | cut -c1-220
