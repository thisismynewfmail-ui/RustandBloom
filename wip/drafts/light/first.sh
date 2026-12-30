#!/bin/bash
# as soon as the hall is in the tree: the library, and then a hall that stays open, with the first pictures ordered beforehand
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S
until grep -qE "TAKEN|does not compile|disput|there is nothing" $S/light/h1.log; do sleep 2; done
grep -q "^TAKEN" $S/light/h1.log || { echo "not taken"; exit 1; }
$S/bin/lb light > $S/light/lb.log 2>&1; tail -2 $S/light/lb.log
grep -q "^ready" $S/light/lb.log || exit 1
$S/light/open.sh ${1:-meridian}
