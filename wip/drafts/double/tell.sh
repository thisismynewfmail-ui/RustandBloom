#!/bin/bash
# tell.sh <seconds>: the open game does what stands on stdin (the body of `func go()`), and it is shown what it says
S=/tmp/claude-0/s/988394540130/scratchpad; f=$S/double/now.gd
cat $S/double/head2.txt - > $f
WHO=copyist $S/mill/ways/do.sh ${2:-2} $f ${1:-100}
