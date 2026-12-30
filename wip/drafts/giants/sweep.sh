#!/bin/bash
# whoever is in it, of every height, through every option that takes somebody: only what does not hold them (sweep.sh heights..)
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/giants
export DOLLS=$S/mill/dolls; G=${G:-$S/mill/giants/great_new}
for T in "$@"; do for x in "regulator#on" "regulator#beat" "regulator#off" "regulator#slip" "two#hold much=0.3" "two#let" "tower:1#brick" "tower:1#lean" "tower:2#egg" "tower:2#bar" "hat#lid" "hat#turn"; do
  nice -n 4 timeout 60 $G sw_$T.png $x tall=$T seed=3 t=1 size=16x16 cols=1 through=1 air=0 2>&1 | grep "^   \|panick" | grep -v "cuff\|dock\.\|hearth\|bed through their skirt\|heel through\|shoe\.f\|f[0-9]a* through their arm\|tool through their arm\|: 0\.[12] s" | awk -v n="$T $x" '{print n": "$0}' | cut -c1-130 | head -4
done; echo "-- $T done"; rm -f sw_$T.png; done
