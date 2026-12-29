#!/bin/bash
# when the core's tests have been built out of a tree that has the last mending in it, the old world is tried with them
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/house2/game
$S/bin/tb --check > /dev/null 2>&1
until strings -n 20 $(readlink -f $S/tb/current) 2>/dev/null | grep -q "stands in a wall, at" && [ $(stat -c %Y $(readlink -f $S/tb/current)) -gt $1 ]; do sleep 15; done
cp $(readlink -f $S/tb/current) t_core.new && mv -f t_core.new t_core; rm -rf w1; cp -r $S/oldworld/bench w1
exec $S/bin/mem run 2600 test $S/mill/house2/game/oldtest.sh $PWD/w1 > $S/mill/house2/old2.log 2>&1
