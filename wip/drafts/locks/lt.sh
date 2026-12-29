#!/bin/bash
# the tests of the small copy whose names contain one of the words
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/locks && python3 lean.py $KEEP || exit 1
cd lean; export CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=$S/mill/locks/lean/target
$S/bin/mem run ${MB:-1000} test nice -n 4 cargo test --profile quick --lib --message-format short -- "$@" > $S/mill/locks/lean_t.log 2>&1; e=$?
grep -E '(^|: )error|^test |panicked|test result|^[0-9]+:$|^[a-z]+:[a-z]+,|is in the way|is out of' $S/mill/locks/lean_t.log | sort -u | head -${N:-60} | cut -c1-260; exit $e
