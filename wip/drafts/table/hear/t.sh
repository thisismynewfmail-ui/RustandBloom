#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; H=$S/mill/table/hear; cd $H && python3 gen.py || exit 1
export CARGO_TARGET_DIR=$S/copy/table/target/hear CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-600} test nice -n 2 cargo test --offline --lib --message-format short -- --nocapture --test-threads=2 "$@" > $H/log 2>&1
echo "exit $?" >> $H/log
grep -E "error|^exit|^test |panicked|alike|^[a-z]+: " $H/log | sed "s|$S/||" | cut -c1-600 | head -${N:-60}
