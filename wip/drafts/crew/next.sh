#!/bin/bash
cd /tmp/claude-0/s/988394540130/scratchpad/mill/crew
while pgrep -f "crew/target" >/dev/null; do sleep 2; done
(time ./draw.sh k1 class=labor model=20 grade=4 seed=1 view=front,three,back,side cols=4 cell=420x560) > k1.log 2>&1
./draw.sh r1 class=basic model=20 grade=4 seed=2 view=front,three,back,side cols=4 cell=420x560 > r1.log 2>&1
./draw.sh g1 class=basic model=21 grade=4 seed=3 view=front,three,back,side cols=4 cell=420x560 > g1.log 2>&1
