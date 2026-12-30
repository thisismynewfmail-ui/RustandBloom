#!/bin/bash
# hull.sh [cargo words]: builds the workshop of the building
S=/tmp/claude-0/s/988394540130/scratchpad; python3 $S/house/gen/light.py && python3 $S/house/gen/hull.py > /dev/null || exit 1; cd $S/house/lab4 || exit 1
export CARGO_TARGET_DIR=$S/house/lab2/target CARGO_TERM_COLOR=never CARGO_NET_OFFLINE=true
python3 $S/house/rss.py nice -n 1 env CARGO_BUILD_JOBS=3 cargo ${@:-build --profile quick --bin look --bin walk} > $S/house/hull.txt 2>&1; r=$?; grep -E -A 9 "^error" $S/house/hull.txt | cut -c1-210 | head -${ERR:-90}; tail -1 $S/house/hull.txt; exit $r
