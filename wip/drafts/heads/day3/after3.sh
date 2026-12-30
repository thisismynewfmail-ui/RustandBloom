#!/bin/bash
# as soon as there is a build of the very last piece: the four days without the game, two at a time, the new worlds first
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/heads/day3
until $S/tb/current --list 2>/dev/null | grep -q "somebody_steps_in_for_a_trifle"; do sleep 3; done
ln -f $(readlink -f $S/tb/current) $D/tests4.bin
setsid $D/core_day.sh $D/tests4.bin 3 $D/n3.log & setsid $D/core_day.sh $D/tests4.bin 2 $D/n2.log & wait
setsid $D/core_day.sh $D/tests4.bin 3 $D/o3.log $S/worlds/works5 & setsid $D/core_day.sh $D/tests4.bin 2 $D/o2.log $S/worlds/works5 & wait
echo over > $D/after3.done
