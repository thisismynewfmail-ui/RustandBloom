#!/bin/bash
# pic.sh out <station> words..: a picture of a machine of mine, with the dolls (out without folder and ending)
S=/tmp/claude-0/s/988394540130/scratchpad
export DOLLS=$S/mill/dolls WARES=$S/mill/wares
out=$S/mill/staff/pics/$1.png; m=$2; shift 2
nice -n 3 $S/mill/staff/mill_now one $m $out "$@" 2>&1 | tail -${T:-3}; echo $out
