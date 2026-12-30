#!/bin/bash
# filmstrip.sh metro|kuro out every cols size places..: what somebody sees who walks from one to the next (folk=0)
cd /tmp/claude-0/s/988394540130/scratchpad/mill/house2; h=$1; o=$2; e=$3; c=$4; sz=$5; shift 5
./film $h $e "$@" 2> pics/$o.way > pics/$o.txt; i=0; a=()
while read at y p; do i=$((i+1)); a+=("$o$i $h $at $y $p machines=1 grown=1 exp=${EXP:-2.0} fog=${FOG:-0.02}"); done < pics/$o.txt
echo "$i pictures"; ./sheet.sh $o $c $sz "${a[@]}"; rm -f pics/s_$o*.png pics/s_$o*.log
