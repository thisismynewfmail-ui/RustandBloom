#!/bin/bash
# builds the small crate; it waits for its turn in the ledger like everybody
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/mill/table/try && ./tool.sh
export CARGO_TARGET_DIR=$S/copy/table/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=${JOBS:-2}
$S/bin/mem run ${MB:-1200} test nice -n 2 python3 $S/mill/porter/peak.py cargo build --profile quick --offline --message-format short > $S/mill/table/try.log 2>&1
r=$?; echo "exit $r" >> $S/mill/table/try.log
grep -E "error|^exit|^peak" $S/mill/table/try.log | head -${N:-40} | cut -c1-420
