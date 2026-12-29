#!/bin/bash
# my sounds by themselves (as the table does it)
S=/tmp/claude-0/s/988394540130/scratchpad; H=$S/mill/bench/hear; cd $H && python3 gen.py || exit 1
export CARGO_TARGET_DIR=$S/mill/bench/target/hear CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-600} test nice -n 2 python3 $S/mill/porter/peak.py cargo test --offline --lib --message-format short -- --nocapture --test-threads=2 "$@" > $H/log 2>&1
echo "exit $?" >> $H/log
grep -E "error|^exit|^peak|^test |panicked|alike|^[a-z0-9]+: " $H/log | sed "s|$S/||" | cut -c1-600 | head -${N:-60}
