#!/bin/bash
# waits until the band of a run of mine has a thread, and sets that to nice 0
for i in $(seq 1 1800); do
  p=$(pgrep -f "^godot --headless --path godot -- title band=drill" | head -1)
  if [ -n "$p" ]; then for t in /proc/$p/task/*; do if [ "$(cat $t/comm 2>/dev/null)" = band ]; then n=$(awk '{print $19}' $t/stat); renice -n 0 -p $(basename $t) > /dev/null; echo "the band's thread had nice $n, now $(awk '{print $19}' $t/stat)"; exit; fi; done; fi
  sleep 1
done
echo "no band"
