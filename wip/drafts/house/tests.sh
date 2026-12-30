#!/bin/bash
# tests.sh <filter..>: the tests of the clockwork in the light lab
S=/tmp/claude-0/s/988394540130/scratchpad; python3 $S/house/gen/light.py || exit 1; cd $S/house/lab2 || exit 1
export CARGO_TARGET_DIR=$S/house/lab2/target CARGO_TERM_COLOR=never CARGO_NET_OFFLINE=true
(python3 $S/house/rss.py nice -n 1 cargo test --profile quick --lib -j3 -- "$@" --nocapture --test-threads=3) > $S/house/t.txt 2>&1
grep -E "^error" -A 9 $S/house/t.txt | head -40 | cut -c1-220; grep -E "^test |hung up in an hour|hung there|panicked|test result|minute|assert|left:|right:|largest" $S/house/t.txt | cut -c1-420
