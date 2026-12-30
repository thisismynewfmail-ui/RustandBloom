#!/bin/bash
# geo.sh <cargo words>: the geometry of the great houses without the core
S=/tmp/claude-0/s/988394540130/scratchpad; python3 $S/house/gen/light.py && python3 $S/house/gen/geo.py || exit 1; cd $S/house/lab3 || exit 1
export CARGO_TARGET_DIR=$S/house/lab2/target CARGO_TERM_COLOR=never CARGO_NET_OFFLINE=true
python3 $S/house/rss.py nice -n 1 cargo "$@" -j3 > $S/house/geo.txt 2>&1; r=$?; grep -A 12 "^error" $S/house/geo.txt | cut -c1-230 | head -${ERR:-80}; tail -1 $S/house/geo.txt; exit $r
