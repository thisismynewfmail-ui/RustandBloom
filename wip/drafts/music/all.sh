#!/bin/bash
# all.sh <house> <from> <phrases> [halls..]: render, draw and measure each; pictures in out/s<house>/, a table and what is wrong on paper beside them
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/music; h=$1; f=$2; n=$3; shift 3; B=target/debug/examples/band; D=out/s$h; mkdir -p $D
[ $# = 0 ] && set -- title street intake row loop nave wheels letters limbs necks veins lights wires teeth fires knife kennels plates parlour mews proof lamps gloves tried pickup desk lift under alley copy
one() { local a=$1; nice -n 5 $B play $D/$a.wav each=1 hangs=6 far=40 house=$h hall=$a from=$f phrases=$n > /dev/null; nice -n 5 $B notes $D/$a.csv house=$h hall=$a from=$f phrases=$n; nice -n 5 python3 ear/great.py sheet $D/$a.png $D/$a.wav notes=$D/$a.csv wide=1000 > /dev/null; rm -f $D/$a.*.wav; }
for a in "$@"; do one $a & while [ $(jobs -r | wc -l) -ge 2 ]; do sleep .3; done; done; wait
python3 ear/great.py table $(for a in "$@"; do echo $D/$a.wav; done) > $D/table.txt; python3 ear/great.py read $(for a in "$@"; do echo $D/$a.csv; done) > $D/read.txt; rm -f $D/*.wav; cat $D/table.txt
