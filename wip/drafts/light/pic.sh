#!/bin/bash
# pic.sh secs n: waits until there are more than n pictures in live, or it is over
S=/tmp/claude-0/s/988394540130/scratchpad; for i in $(seq 1 $(($1 / 4))); do [ "$(ls $S/light/live/*.png 2>/dev/null | wc -l)" -gt "$2" ] && break; pgrep -f "play_light/godot --rendering-driver" > /dev/null || break; sleep 4; done
date -u +%H:%M:%S; tail -${3:-3} $S/light/live_$(ls -t $S/light/live_*.log | head -1 | sed 's/.*live_//;s/.log//').log | cut -c1-420; ls -la $S/light/live | tail -n +4 | awk '{print $5,$8,$9}'
