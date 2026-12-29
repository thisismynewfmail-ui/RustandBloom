#!/bin/bash
# film strips of every option in either house: strips.sh [only]
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/locks; export MILL=$PWD/mill_now; mkdir -p strips
D=(nan basic fem labor nan_grey basic_worn fem_worn nan_worn)
T=("letter,coins,key" "watch,photo,needle,book,scarf" "coins,key,letter,photo,watch,needle,knife,book" "head,key,bag" "sack,letter,rifle" "")
n=0
for m in rattle:softly,quiet,blow,note,listen locks:keys,ear,bar,looked,shut broker:piece,heap,aloud,whose,back; do
  id=${m%%:*}
  for o in $(echo ${m#*:} | tr , ' '); do for h in 0 1; do
    n=$((n+1)); f=strips/${id}_${o}_$h.png
    [ -n "$1" ] && ! echo $f | grep -qE "$1" && continue
    th=${T[$((n % 5))]}; far=4.1; hi=1.4; [ $id = broker ] && far=3.3 && hi=1.5
    ./m.sh one $id $f option=$o seed=$n n=12 cols=6 size=320x330 things=$th to=1,3,2,4,5,7,6,1 place=1 high=$hi far=$far yaw=$((n % 2 * 30 - 15)) pitch=7 variant=$((n % 3)) house=$h doll=${D[$((n % 8))]} cruel=0.$((n * 3 % 10)) fight=0.$((n * 7 % 10)) | tail -1 | sed "s#^#$f $th ${D[$((n % 8))]} #"
  done; done
done
