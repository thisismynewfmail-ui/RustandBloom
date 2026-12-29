#!/bin/bash
# when the library is there the open game begins with it, and everything is played, with a new game now and then
S=/tmp/claude-0/s/988394540130/scratchpad; M=$S/mill/screens; L=$M/live/h3
there() { for i in $(seq 1 2000); do [ -e $L/ready ] && [ ! -e $L/again ] && break; sleep 3; done; sleep 1; }
anew() { cp $L/log $M/run_$1.log; $M/again.sh h3; sleep 2; there; }
echo "2 110 desks1" > $L/culture; rm -f $L/ready $L/again
(nohup $M/still_w.sh h3 > /dev/null 2>&1 &)
while ! grep -q "^ready" $M/lb3.log; do sleep 5; done
# (it has begun with the old one: then once more)
pgrep -f "by_file=$L( |$)" > /dev/null && { $M/again.sh h3; sleep 2; }
there
$M/part.sh h3 mill_door,mill_map,mill_keeper,mill_scales,mill_shelves 9000 > $M/p1.log 2>&1
$M/part.sh h3 mill_levers 9000 at=hang,drain,headline,vault,mangle,cuber,furnace,ladle,cast,forge,stacker,magnet,undoer.a,copyist,strip > $M/p2.log 2>&1
anew 1
$M/part.sh h3 mill_wall,mill_keys,mill_pads,mill_odd 9000 at= > $M/p3.log 2>&1
$M/part.sh h3 mill_follow 9000 secs=500 > $M/p4.log 2>&1
anew 2
$M/part.sh h3 mill_door,mill_map,mill_keeper,mill_scales,mill_shelves,mill_wall 9000 culture=3 > $M/p5.log 2>&1
$M/part.sh h3 mill_levers 9000 culture=3 > $M/p6.log 2>&1
cp $L/log $M/run_3.log
$M/part.sh h3 mill_door,mill_map 9000 culture=2 > $M/p7.log 2>&1; cp $L/log $M/run_4.log
