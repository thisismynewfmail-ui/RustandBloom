#!/bin/bash
# lb.sh <bins>: builds programs of the light lab as the files are now
S=/tmp/claude-0/s/988394540130/scratchpad; python3 $S/house/gen/light.py || exit 1; cd $S/house/lab2 || exit 1
export CARGO_TARGET_DIR=$S/house/lab2/target CARGO_TERM_COLOR=never CARGO_NET_OFFLINE=true; a=(); for b in "$@"; do a+=(--bin $b); done
python3 $S/house/rss.py nice -n 1 cargo ${WHAT:-build --profile quick} -j3 "${a[@]}" > $S/house/build.txt 2>&1; r=$?
grep -A 12 "^error" $S/house/build.txt | cut -c1-230 | head -${ERR:-80}; tail -1 $S/house/build.txt; exit $r
