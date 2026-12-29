#!/bin/bash
# shoot.sh <game> <name> <cols> <hour|-1> <settle> "x,y,z>x,y,z" ..: pictures out of the open game, one sheet
S=/tmp/claude-0/s/988394540130/scratchpad; g=$1; n=$2; c=$3; h=$4; st=$5; shift 5; v=""
for q in "$@"; do a=${q%%>*}; b=${q##*>}; v="$v[Vector3($a), Vector3($b)], "; done
( echo "var WHAT := [$v]"; echo "var NAME := \"$n\""; echo "var COLS := $c"; echo "var HOUR := $h.0"; echo "var SETTLE := $st"; cat $S/mill/house2/game/pics.gd ) | WHO=house $S/mill/ways/ask.sh $g ${T:-300}
