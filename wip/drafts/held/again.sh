#!/bin/bash
# again.sh <what..>: ask for a build until it goes through, or until the trouble is in files of mine
S=/tmp/claude-0/s/988394540130/scratchpad; O=$1; shift
for i in $(seq 1 14); do
  date +%H:%M:%S > $O.now; nice -n 3 "$@" >> $O.now 2>&1; r=$?
  mv $O.now $O; echo "exit $r" >> $O
  [ $r = 0 ] && exit 0
  grep -qE "anim/(held|grasp|mod|gait|servo|reel|laid)\.rs|droid/form\.rs|bloom_godot/src/(rig|parts|milled|mill_show|cast)\.rs" $O && exit 1
  sleep 75
done
