#!/bin/bash
# w.sh : waits a little under two minutes for the look at the husk or for the gate, and says in one line where they are
S=/tmp/claude-0/s/988394540130/scratchpad
for i in 1 2 3 4 5 6 7 8 9 10 11; do sleep 10; [ -s $S/shots/motion/husk.png ] && break; grep -q 'TAKEN' $S/motion/give.log && [ ! -e $S/motion/taken_seen ] && { touch $S/motion/taken_seen; grep TAKEN $S/motion/give.log | cut -c1-200; break; }; done
echo "$(date +%H:%M:%S) | husk: $(tail -1 $S/motion/shot3.log | cut -c1-60) | headless: $(tail -1 $S/motion/husk_h.log | cut -c1-60) | games: $(python3 $S/bin/mem show | grep -c 'waits.*game') wait"
