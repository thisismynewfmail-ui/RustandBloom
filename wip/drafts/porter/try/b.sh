#!/bin/bash
# builds the private crate; it waits for its turn in the ledger like everybody, and says what it needed
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/mill/porter/try
export CARGO_TARGET_DIR=$S/copy/porter/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-380} test nice -n 2 python3 $S/mill/porter/peak.py cargo build --profile quick --offline --message-format short > $S/mill/porter/build.log 2>&1
r=$?; echo "exit $r" >> $S/mill/porter/build.log
grep -E "error|^exit|^peak" $S/mill/porter/build.log | head -40 | cut -c1-400
