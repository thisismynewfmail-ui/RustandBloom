#!/bin/bash
# the tests of the whole crate of machines, as it is in my copy
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/copy/locks/rust
export CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=$S/copy/locks/target
$S/bin/mem run ${MB:-1600} test nice -n 5 cargo test --profile quick -p bloom_mill --lib --message-format short -- --test-threads=2 "$@" > $S/mill/locks/whole.log 2>&1; e=$?
grep -E '(^|: )error|^test .*FAILED|panicked|test result' $S/mill/locks/whole.log | cut -c1-240 | head -40; exit $e
