#!/bin/bash
# t.sh words: the tests of the machines' crate, out of my copy, whose names contain them
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/copy/table/rust
export CARGO_TARGET_DIR=$S/copy/table/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-1250} test nice -n 3 cargo test --profile quick --offline -p bloom_mill --lib --message-format short -- "$@" --test-threads=2 > $S/mill/table/test.log 2>&1
echo "exit $?" >> $S/mill/table/test.log
grep -vE "^warning|^ *(\||=|-->)|^$" $S/mill/table/test.log | tail -${N:-40} | cut -c1-300
