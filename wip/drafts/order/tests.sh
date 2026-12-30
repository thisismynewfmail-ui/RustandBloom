#!/bin/bash
# tests.sh <filter..>: the tests of the clockwork in the light lab
S=/tmp/claude-0/s/988394540130/scratchpad; python3 $S/order/gen/light.py || exit 1; cd $S/order/lab || exit 1
export CARGO_TARGET_DIR=$S/order/lab/target CARGO_TERM_COLOR=never CARGO_NET_OFFLINE=true
($S/bin/mem run 700 test python3 $S/house/rss.py nice -n 2 timeout ${LONG:-110} cargo test --profile quick --lib -j2 -- "$@" --nocapture --test-threads=${T:-2}) > $S/order/t.txt 2>&1
grep -E "^error" -A 9 $S/order/t.txt | head -60 | cut -c1-240; grep -E "^test |hung up in an hour|hung there|panicked|test result|minute|assert|left:|right:|largest" $S/order/t.txt | cut -c1-420
