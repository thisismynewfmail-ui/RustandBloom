#!/bin/bash
# builds the kit and my machines alone (gen.py), and the picture tool with them; it waits for its turn in the ledger like everybody. SRC: which sources (my copy, or next/)
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/mill/table/lite && python3 gen.py ${SRC:-$(cat $S/mill/table/src_of)} || exit 1
export CARGO_TARGET_DIR=$S/copy/table/target/lite CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-900} test nice -n 2 python3 $S/mill/porter/peak.py cargo build --profile quick --offline --message-format short > $S/mill/table/lite.log 2>&1
r=$?; echo "exit $r" >> $S/mill/table/lite.log
grep -E "error|^exit|^peak" $S/mill/table/lite.log | sed "s|$S/||" | head -${N:-40} | cut -c1-420
