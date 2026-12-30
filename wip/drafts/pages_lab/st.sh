#!/bin/bash
# st.sh <seconds>: waits for something of mine to move, and says how everything stands
S=/tmp/claude-0/s/988394540130/scratchpad; f() { stat -c '%s' $S/pages_lab/handin.log $S/pages_lab/tb1.log $S/pages_lab/tb2.log $S/pages_lab/lb.log $S/pages_lab/album1.log $S/pages_lab/album2.log $S/pages_lab/same.log 2>/dev/null | tr '\n' ' '; tail -1 $S/pages_lab/build.log | cut -c1-6; }
a=$(f); e=$(( $(date +%s) + ${1:-100} )); while [ $(date +%s) -lt $e ]; do [ "$(f)" != "$a" ] && break; sleep 3; done
echo "--- $(date -u +%H:%M:%S)"; echo "handin: $(tail -1 $S/pages_lab/handin.log | cut -c1-200)"; echo "lab: $(tail -1 $S/pages_lab/build.log | cut -c1-80)"; for i in tb1 tb2 lb album1 album2 same; do [ -f $S/pages_lab/$i.log ] && echo "$i: $(tail -1 $S/pages_lab/$i.log | cut -c1-200)"; done
echo "news: $(tail -1 $S/tb/news.txt | cut -c1-160)"; $S/bin/mem show | grep -v '^\*\*\*' | grep 'handin\|build\|game\|promised\|wares' | cut -c1-100
