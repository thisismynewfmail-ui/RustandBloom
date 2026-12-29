#!/bin/bash
# row.sh [from]: my machines into the shared tree, one after the other, each by itself (stage.py leaves out whatever comes after it). Everything has to be saved in the copy first
# (row/full: that commit). It stops where one is not taken: then settle it in the copy, and go on with `row.sh <the same number>` or the next.
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/table; W=$S/mill/table/row; cd $C || exit 1
names=(clasp usher crossing fitting round); from=${1:-1}
full=$(cat $W/full) || exit 1
say() { echo "$(date -u +%H:%M) $*" | tee -a $W/log; }
[ -n "$(git status --porcelain | head -1)" ] && { say "there is something in the copy that has not been saved"; exit 1; }
for k in 1 2 3 4 5; do c=$(python3 $S/mill/table/stage.py $full ${names[@]:$k}) || { say "stage $k went wrong"; exit 1; }; echo $c > $W/c$k; done
for k in $(seq $from 5); do
  m=${names[$((k-1))]}
  if [ $k = 1 ]; then git read-tree -m -u HEAD $(cat $W/c1) || { say "c1 does not go into the copy"; exit 1; }
  else
    git diff --binary $(cat $W/c$((k-1))) $(cat $W/c$k) > $W/p$k
    git apply --3way $W/p$k || { say "LOOK: $m does not fit by itself"; git status --short | head; exit 1; }
  fi
  say "$m: at the gate"
  $S/bin/handin table "$(cat $W/say_$m)" > $W/handin_$m.log 2>&1
  tail -6 $W/handin_$m.log | cut -c1-300 | tee -a $W/log
  grep -q "NOT TAKEN" $W/handin_$m.log && { say "$m: not taken"; exit 1; }
  $S/bin/takein table 2>&1 | tail -3 | tee -a $W/log
  [ -n "$(git diff --name-only --diff-filter=U)" ] && { say "in dispute after $m"; exit 1; }
  say "$m: is in"
done
say "all five are in"
