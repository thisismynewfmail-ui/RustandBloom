#!/bin/bash
# everything is played, part by part; whenever the machine has ended the game it is opened again and that part is done once more
S=/tmp/claude-0/s/988394540130/scratchpad; M=$S/mill/screens; L=$M/live/h3
runs() { pgrep -f "^godot --.*by_file=$L( |$)" > /dev/null; }
opens() {
  if ! runs; then
    pgrep -f "bin/mem run 3900 test $M/loop.sh h3" > /dev/null || { rm -f $L/ready; (nohup $M/still_w.sh h3 > /dev/null 2>&1 &) ; }
  fi
  for i in $(seq 1 3000); do [ -e $L/ready ] && runs && break; sleep 3; done; sleep 1
}
part() { # <number> <parts> [key=value ..]
  local n=$1 p=$2; shift 2
  for go in 1 2 3; do
    opens
    $M/part.sh h3 $p 6000 "$@" > $M/c$n.log 2>&1 &
    local w=$!
    while kill -0 $w 2>/dev/null; do sleep 5; runs || { kill $w 2>/dev/null; pkill -f "screens/ask.sh h3"; break; }; done
    cp $L/log $M/run_c$n.$go.log
    runs && return
  done
}
proofs() { # <number> [key=value ..]
  local n=$1; shift
  for go in 1 2; do
    opens
    $M/proof.sh h3 3000 "$@" > $M/c$n.log 2>&1 &
    local w=$!
    while kill -0 $w 2>/dev/null; do sleep 5; runs || { kill $w 2>/dev/null; pkill -f "screens/ask.sh h3"; break; }; done
    cp $L/log $M/run_c$n.$go.log
    runs && return
  done
}
anew() { runs && { cp $L/log $M/run_x$1.log; $M/again.sh h3; sleep 3; }; opens; }
# (what the first of these has begun yet is finished, and then this one goes on, with the library of 04:14 and whatever is newer)
while [ ! -e $M/run_c35.1.log ] && pgrep -f "screens/part.sh h3 mill_levers 6000 culture=3 at=receive" > /dev/null; do sleep 2; done
sleep 1; pkill -f "screens/chain.sh"; sleep 1
for i in $(seq 1 900); do grep -q "^ready" $M/lb7.log 2>/dev/null && break; [ -e $M/no_lb7 ] && break; sleep 2; done
anew 5
part 41 mill_door,mill_scales,mill_shelves culture=3
part 42 mill_levers culture=3 at=headline,exam,wipe,quiet,vault,scullery,rebuild,graft,copyist,hopper,shredder,jaws
part 43 mill_levers culture=3 at=mangle,cuber,furnace,ladle,cast,forge,stacker,magnet
part 44 mill_keys,mill_pads,mill_odd culture=3
part 45 mill_door,mill_scales,mill_shelves culture=2
part 46 mill_follow culture=3 secs=300 at=
echo over > $M/chain2.over
part 47 mill_levers culture=2 at=hang,strip,sorter,gills,mangle
echo over > $M/chain2.over2
part 48 mill_scales culture=3
echo over > $M/chain2.over3
