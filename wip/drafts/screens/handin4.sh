#!/bin/bash
# waits for the pass, and then hands in what has been committed in the copy by then
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/mill/screens/handin4.log
W=$(cat $S/mill/screens/words4.txt)
for i in $(seq 1 400); do [ -e $S/tb/pass_screens ] && break; sleep 10; done
[ -e $S/tb/pass_screens ] || { echo "no pass" > $L; exit; }
$S/bin/handin screens "$W" > $L 2>&1
