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
echo "2 110 desks1" > $L/culture
part 1 mill_keeper,mill_scales,mill_shelves
proofs 1b
part 2 mill_levers at=hang,drain,headline,vault,mangle,cuber
part 3 mill_levers at=furnace,ladle,cast,forge,stacker,magnet,copyist,strip
part 4 mill_keys,mill_pads,mill_odd at=
part 5 mill_door,mill_map,mill_scales culture=3
part 6 mill_shelves,mill_wall culture=3
proofs 6b culture=3
part 7 mill_levers culture=3 at=receive,hang,strip,sorter,gills,interview,undoer.a,pull,header,drain,lamps,unwind
part 8 mill_levers culture=3 at=headline,exam,wipe,quiet,vault,scullery,rebuild,graft,copyist,hopper,shredder,jaws
part 9 mill_levers culture=3 at=mangle,cuber,furnace,ladle,cast,forge,stacker,magnet
part 10 mill_door,mill_follow culture=2 at= secs=400
part 11 mill_follow culture=3 secs=400
echo over > $M/chain.over
