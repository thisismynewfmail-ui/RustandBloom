#!/bin/bash
# my last piece goes in; but whoever is to go before me and comes to the gate while I only wait for memory has the way (the order of 18:46)
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/heads/day3; me=${1:-0}
words="Whoever comes past a shop with somebody in the till, a house with somebody among the files or a box by a door, and has a moment, steps in now and then for a trifle, to ask, or rings; people go sooner where they are seen to at once; and whoever has come about a part, to be mended or to bathe pays before they go like everybody"
others() { pgrep -f "^/bin/bash $S/bin/handin (motion|music|table|giants|house) " > /dev/null; }
waits() { grep -q '"has": false' $S/tb/mem/$1.json 2>/dev/null; }
while :; do
  if [ "$me" = 0 ] || ! kill -0 $me 2>/dev/null; then
    grep -q "TAKEN\|nothing in it" $D/handin8.log && break
    grep -q "NOT TAKEN" $D/handin8.log && ! grep -q "gave way" $D/handin8.log && break
    while others; do sleep 5; done
    setsid timeout 7000 $S/bin/handin heads "$words" > $D/handin8.log 2>&1 < /dev/null &
    sleep 4; me=$(pgrep -f "^/bin/bash $S/bin/handin heads " | head -1); me=${me:-0}
  elif others && waits $me; then
    echo "gave way $(date -u +%T)" >> $D/way.log; kids=$(pgrep -P $me | tr '\n' ' '); kill $me $kids; sleep 2; echo "gave way" >> $D/handin8.log
  fi
  sleep 3
done
echo "over $(date -u +%T): $(grep TAKEN $D/handin8.log | cut -c1-120)" >> $D/way.log
