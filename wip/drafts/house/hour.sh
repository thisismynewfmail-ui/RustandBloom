#!/bin/bash
# hour.sh <words of hour>: builds the light lab as it is now and runs `hour`
S=/tmp/claude-0/s/988394540130/scratchpad; python3 $S/house/gen/light.py || exit 1; cd $S/house/lab2 || exit 1
export CARGO_TARGET_DIR=$S/house/lab2/target CARGO_TERM_COLOR=never CARGO_NET_OFFLINE=true
python3 $S/house/rss.py nice -n 5 cargo build -j2 --profile quick --bin hour > $S/house/build.txt 2>&1 || { grep -A 14 "^error" $S/house/build.txt | cut -c1-240 | head -${ERR:-90}; tail -1 $S/house/build.txt; exit 1; }
tail -1 $S/house/build.txt
RUST_BACKTRACE=1 timeout ${LONG:-90} nice -n 3 $S/house/lab2/target/quick/hour "$@" 2>&1
