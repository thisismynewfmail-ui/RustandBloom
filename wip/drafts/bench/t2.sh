#!/bin/bash
# the heron as it stands in my copy, with the kit as it is there: its tests. t2.sh <filter>
S=/tmp/claude-0/s/988394540130/scratchpad; B=$S/mill/bench
cd $B/lite2 && python3 gen.py $S/copy/bench/rust/crates/bloom_mill || exit 1
export CARGO_TARGET_DIR=$B/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-690} test nice -n 2 python3 $S/mill/porter/peak.py cargo test --profile quick --offline --lib --message-format short -- "$@" > $B/t2.log 2>&1
echo "exit $?" >> $B/t2.log
grep -E "error|^test |^exit|^peak|panicked|FAILED" $B/t2.log | sed "s|$S/||" | head -${N:-60} | cut -c1-500
