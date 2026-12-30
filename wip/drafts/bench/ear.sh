#!/bin/bash
# the sounds alone, with the kit and my machines: ear.sh <filter of tests>
S=/tmp/claude-0/s/988394540130/scratchpad; B=$S/mill/bench
export CARGO_TARGET_DIR=$B/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
cd $B/w/rust/crates/ear && $S/bin/mem run 1700 test nice -n 2 python3 $S/mill/porter/peak.py cargo test --profile quick --offline --lib --message-format short -- "$@" --nocapture --test-threads 1 > $B/ear.log 2>&1
echo "exit $?" >> $B/ear.log; grep -E "error|^test |most alike|^exit|panicked|nobody has made|assert" $B/ear.log | cut -c1-900 | head -${N:-60}
