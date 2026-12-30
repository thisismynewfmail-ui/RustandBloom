#!/bin/bash
# near.sh <id> <out> <words>: what it does with somebody who has come near, eight moments of it
S=/tmp/claude-0/s/988394540130/scratchpad; id=$1; o=$2; shift 2; cd $S/mill/porter/try
i=0; for n in 0.4 1.6 2.6 3.6 5.0 6.5 8.5 11.0; do i=$((i+1)); ./pic.sh $S/mill/porter/nn_$i.png $id idle=1 near=$n size=480x400 cols=1 "$@" > /dev/null; done
montage $S/mill/porter/nn_[1-8].png -tile 4x2 -geometry +0+0 $o; rm -f $S/mill/porter/nn_[1-8].png
