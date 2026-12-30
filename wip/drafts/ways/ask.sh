#!/bin/bash
# ask.sh <culture> <seconds> : reads the body of `func go()` (and whatever functions follow) from stdin
S=/tmp/claude-0/s/988394540130/scratchpad; f=$S/mill/ways/live/c/now_${WHO:-ways}_$1.gd
cat $S/mill/ways/live/c/head.txt - > $f
$S/mill/ways/do.sh $1 $f ${2:-100}
