#!/bin/bash
# builds the kit and my machines alone (lite/gen.py), and the picture tool with them; it waits for its turn in the ledger like everybody. SRC: which sources; OVER: what goes before them
S=/tmp/claude-0/s/988394540130/scratchpad; B=$S/mill/bench
SRC=${SRC:-$(cat $B/src_of)}; OVER=${OVER-$(cat $B/over_of 2>/dev/null)}
cd $B/lite && python3 gen.py $SRC $OVER || exit 1
export CARGO_TARGET_DIR=$B/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=${JOBS:-2}
$S/bin/mem run ${MB:-690} test nice -n 2 python3 $S/mill/porter/peak.py cargo build --profile quick --offline --message-format short > $B/lite.log 2>&1
r=$?; echo "exit $r" >> $B/lite.log
grep -E "error|^exit|^peak|^warning: unused" $B/lite.log | sed "s|$S/||" | head -${N:-40} | cut -c1-420
