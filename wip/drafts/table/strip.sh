#!/bin/bash
# strip.sh <station> <option> <beats,beats,..> [words..]: a strip of one option, into S/mill/table/look/<station>_<option>[_<tag>].png  (tag=.. for another name)
S=/tmp/claude-0/s/988394540130/scratchpad
m=$1; o=$2; b=$3; shift 3
tag=; w=(); for a in "$@"; do case $a in tag=*) tag=_${a#tag=};; *) w+=("$a");; esac; done
mkdir -p $S/mill/table/look
$S/mill/table/pic.sh $S/mill/table/look/${m}_$o$tag.png $m option=$o b=$b cols=4 size=520x440 light=works "${w[@]}" 2>&1 | tail -8
