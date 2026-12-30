#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/proving/ear && python3 gen.py || exit 1
export CARGO_TARGET_DIR=$S/proving/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-600} test nice -n 2 python3 $S/mill/porter/peak.py cargo build --profile quick --offline --message-format short > $S/proving/ear.log 2>&1
echo "exit $?" >> $S/proving/ear.log
grep -E "error|^exit|^peak" $S/proving/ear.log | head -20 | cut -c1-300
