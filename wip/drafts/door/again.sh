#!/bin/bash
# again.sh tb|lb <log> <what..>: asks again as long as it does not compile because of somebody else
S=/tmp/claude-0/s/988394540130/scratchpad; how=$1; log=$2; shift 2
for i in $(seq 1 14); do
  $S/bin/$how "$@" > $log 2>&1; grep -q "IT DOES NOT COMPILE" $log || { echo "(run $i)" >> $log; exit; }
  if grep -E "^ *--> " $log | grep -qE "life/(doing|attended|berth|porter|handle|pastime|hands|finders|recall|works|chores|stage|live|owners|sayso|comedown|scrap|carry)\.rs|goods/heads|berths\.rs|anim/(mask|laid|mod)\.rs|bloom_godot/src/(heads|world|cast|palms|play|gard|droids|sim)\.rs"; then echo "(mine, perhaps)" >> $log; exit; fi
  sleep 45
done
