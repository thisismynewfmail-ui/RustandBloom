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
while ! grep -q "^ready" $M/lb4.log; do sleep 5; done
echo "2 110 desks1" > $L/culture
opens
$M/ask.sh h3 300 < $M/q37.gd > $M/q37.log 2>&1
part 12 mill_door,mill_shelves
part 13 mill_keys,mill_pads,mill_odd
part 14 mill_levers at=receive,hang,strip,sorter,gills,interview,undoer.a,undoer.b,pull,header
part 15 mill_levers at=drain,lamps,unwind,headline,exam,wipe,quiet,scullery,rebuild,graft
part 16 mill_levers at=hopper,shredder,jaws,book,mangle,ladle
part 17 mill_follow secs=400 at=
anew 1
sed 's/^func go() -> void:$/func go() -> void:\n\tgame.args["culture"] = "3"/' $M/q37.gd | $M/ask.sh h3 300 > $M/q37b.log 2>&1
part 18 mill_door,mill_shelves culture=3
proofs 19 culture=3
part 20 mill_levers culture=3 at=receive,hang,strip,sorter,gills,interview,undoer.a,pull,header,drain,lamps,unwind
part 21 mill_levers culture=3 at=headline,exam,wipe,quiet,vault,scullery,rebuild,graft,copyist,hopper,shredder,jaws
part 22 mill_levers culture=3 at=mangle,cuber,furnace,ladle,cast,forge,stacker,magnet
part 23 mill_wall,mill_follow culture=3 secs=400 at=
part 24 mill_door culture=2
echo over > $M/chain.over
