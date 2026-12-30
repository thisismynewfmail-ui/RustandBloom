#!/bin/bash
# only looks whether it compiles (no code is made): a fraction of the time and of the memory.
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/proving/lite && python3 gen.py ${SRC:-$(cat $S/proving/src_of)} || exit 1
export CARGO_TARGET_DIR=$S/proving/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-450} test nice -n 2 python3 $S/mill/porter/peak.py cargo check --profile quick --offline --message-format short > $S/proving/check.log 2>&1
r=$?; echo "exit $r" >> $S/proving/check.log
grep -E "error|^exit|^peak" $S/proving/check.log | sed "s|$S/proving/stage/bloom_mill/src/station/||;s|$S/||" | head -${N:-60} | cut -c1-300
