#!/bin/bash
# t.sh words: the tests of the private crate whose names contain them
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/mill/porter/try
export CARGO_TARGET_DIR=$S/copy/porter/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-420} test nice -n 2 python3 $S/mill/porter/peak.py cargo test --profile quick --offline --message-format short -- "$@" --test-threads=2 > $S/mill/porter/test.log 2>&1
echo "exit $?" >> $S/mill/porter/test.log
grep -vE "warning|^$" $S/mill/porter/test.log | tail -${N:-40} | cut -c1-260
