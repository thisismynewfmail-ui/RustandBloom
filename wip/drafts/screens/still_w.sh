#!/bin/bash
# the open game, whatever stands in live/<name>/culture ("2 110 desks1")
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/screens/live/$1; mkdir -p $D; rm -f $D/again
$S/bin/mem run 3900 test $S/mill/screens/loop.sh $1
