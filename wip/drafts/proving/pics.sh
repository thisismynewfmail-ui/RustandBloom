#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/proving; export DOLLS=$S/mill/dolls WARES=$S/mill/wares
# the bench, then the door by night in the black house, then the proof with somebody in front of it
timeout 900 nice -n 1 ./ptry_a one parlour pf_bench.png option=bench t=24,30,38.4,45,50,60 cols=3 size=600x460 light=works far=3.6 at=0.75,1.15,-0.6 yaw=-16 seed=3 2>&1 | tail -1
timeout 900 nice -n 1 ./ptry_a one parlour pf_black.png option=step house=1 t=21,38.6,46.4,60 cols=4 size=470x420 light=works far=4.4 at=0.8,1.4,-0.6 yaw=12 seed=5 2>&1 | tail -1
timeout 900 nice -n 1 ./ptry_a one proof pf_locks.png option=locks t=12,16,24,36 cols=4 size=470x460 light=works far=4.6 at=0.2,1.2,0.6 yaw=8 seed=2 2>&1 | tail -1
timeout 900 nice -n 1 ./ptry_a one proof pf_plate.png option=plate t=14,22,30,44 cols=4 size=470x460 light=works far=4.6 at=0.4,1.2,0.6 yaw=8 seed=2 2>&1 | tail -1
