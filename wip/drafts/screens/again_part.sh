#!/bin/bash
# the open game anew, and then these parts
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; shift
$S/mill/screens/again.sh $n
for i in $(seq 1 200); do [ -e $S/mill/screens/live/$n/ready ] && [ ! -e $S/mill/screens/live/$n/again ] && break; sleep 3; done; sleep 1
$S/mill/screens/part.sh $n "$@"
