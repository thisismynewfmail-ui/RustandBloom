#!/bin/bash
# waits a little under two minutes for the window or the tests, and says it in one line
S=/tmp/claude-0/s/988394540130/scratchpad; a=$(stat -c %s $S/pages_lab/album2.log $S/pages_lab/tb2.log | tr '\n' ' '); for i in $(seq 1 11); do [ "$(stat -c %s $S/pages_lab/album2.log $S/pages_lab/tb2.log | tr '\n' ' ')" != "$a" ] && break; sleep 10; done
echo "$(date -u +%H:%M) album: $(tail -1 $S/pages_lab/album2.log | cut -c1-90) | tests: $(tail -1 $S/pages_lab/tb2.log | cut -c1-90) | $($S/bin/mem show | grep ' has ' | grep 'library\|handin\|game\|tests' | awk '{print $7,$8,$9}' | tr '\n' ';')"
grep "(pages" $S/tb/news.txt | tail -1 | cut -c1-6
