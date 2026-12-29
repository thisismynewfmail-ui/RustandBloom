#!/bin/bash
# the tests of the kit and of my machines alone: t.sh <words..> (as after -- of cargo test)
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/mill/table/lite && python3 gen.py ${SRC:-$(cat $S/mill/table/src_of)} || exit 1
export CARGO_TARGET_DIR=$S/copy/table/target/lite CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2 CARGO_MANIFEST_DIR_=$S/copy/table/rust/crates/bloom_mill
$S/bin/mem run ${MB:-900} test nice -n 2 cargo test --profile quick --offline --lib --message-format short -- "$@" > $S/mill/table/litetest.log 2>&1
r=$?; echo "exit $r" >> $S/mill/table/litetest.log
grep -E "error|^exit|^test |panicked|^test result" $S/mill/table/litetest.log | sed "s|$S/||" | head -${N:-60} | cut -c1-420
