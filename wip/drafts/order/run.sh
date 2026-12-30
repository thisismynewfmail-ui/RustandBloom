#!/bin/bash
# run.sh <bin> <words>: builds the light lab as it is now and runs that program
S=/tmp/claude-0/s/988394540130/scratchpad; python3 $S/order/gen/light.py || exit 1; cd $S/order/lab || exit 1; b=$1; shift
export CARGO_TARGET_DIR=$S/order/lab/target CARGO_TERM_COLOR=never CARGO_NET_OFFLINE=true
$S/bin/mem run 700 test python3 $S/house/rss.py nice -n 4 cargo build -j2 --profile quick --bin $b > $S/order/build.txt 2>&1 || { grep -A 14 "^error" $S/order/build.txt | cut -c1-240 | head -${ERR:-90}; tail -1 $S/order/build.txt; exit 1; }
tail -1 $S/order/build.txt
RUST_BACKTRACE=1 timeout ${LONG:-90} nice -n 3 $S/order/lab/target/quick/$b "$@" 2>&1
