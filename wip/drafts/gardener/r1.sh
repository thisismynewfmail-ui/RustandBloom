#!/bin/bash
cd /tmp/claude-0/s/988394540130/scratchpad/mill/gardener
nice -n 5 target/quick/examples/see check rebuild > r_check.log 2>&1
./see.sh rebuild r1.png idle=1 t=2 empty=100 size=900x760 cols=1 far=9
./see.sh rebuild r2.png option=own n=12 cols=4 size=440x380 seed=1 parts=nan,nan,nan,nan,nan
