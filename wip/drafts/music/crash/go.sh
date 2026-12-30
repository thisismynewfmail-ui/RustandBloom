#!/bin/bash
# go.sh <how> <secs> <times> <players>: so many of them at once on one processor, beside somebody who never lets go of it; and whoever mixes is served last
cd /tmp/claude-0/s/988394540130/scratchpad/music/crash
export XDG_DATA_HOME=/tmp/claude-0/s/988394540130/scratchpad/music/crash/data
timeout $(( $2 + 25 )) taskset -c 3 python3 -c "while True: pass" &
for i in $(seq 1 $3); do
  ( timeout $(( $2 + 60 )) taskset -c 3 godot --headless --path . -s one.gd -- how=$1 secs=$2 many=$4 > how$1.$i.log 2>&1; echo "ended $?" >> how$1.$i.log ) &
done
sleep 12
for p in $(pgrep -f "one.gd -- how=$1 secs=$2 many=$4"); do
  [ "$(cat /proc/$p/comm)" = godot ] || continue
  for t in /proc/$p/task/*; do echo "$(basename $t) $(cat $t/comm) $(awk '{print $14+$15}' $t/stat)"; done | sort -k3 -n -r | head -4 > threads.$p.txt
  # (the first is the main one; of the others the one that has worked most is whoever mixes)
  m=$(awk -v p=$p '$1 != p {print $1; exit}' threads.$p.txt)
  renice -n ${5:-10} -p $m > /dev/null
  echo "process $p: whoever mixes is $m"; cat threads.$p.txt
done
wait
