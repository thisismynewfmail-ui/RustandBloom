#!/bin/bash
# asks again until the tree compiles: again.sh <file for the answer> <command..>
out=$1; shift
for i in $(seq 1 60); do
  "$@" > $out.part 2>&1
  if grep -q "IT DOES NOT COMPILE" $out.part; then cp $out.part $out.last; sleep 40; else mv $out.part $out; echo "done $(date +%H:%M:%S)" >> $out; exit; fi
done
echo "given up" >> $out
