#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/mill/porter/stry
export CARGO_TARGET_DIR=$S/copy/porter/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-1300} test nice -n 2 python3 $S/mill/porter/peak.py cargo test --profile quick --offline --message-format short -- "$@" --test-threads=2 --nocapture > $S/mill/porter/stest.log 2>&1
echo "exit $?" >> $S/mill/porter/stest.log
grep -vE "warning|^$" $S/mill/porter/stest.log | tail -${N:-40} | cut -c1-700
