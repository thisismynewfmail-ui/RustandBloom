#!/bin/bash
# the small copy: a few seconds; says only what is wrong
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/locks && python3 lean.py $KEEP || exit 1
cd lean; export CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR=$S/mill/locks/lean/target
$S/bin/mem run ${MB:-900} test nice -n 4 cargo build --profile quick --example mill --example times --example whereis --example wide --message-format short > $S/mill/locks/lean.log 2>&1; e=$?
grep -E '(^|: )error' $S/mill/locks/lean.log | sort -u | head -${1:-40} | cut -c1-330; tail -1 $S/mill/locks/lean.log | cut -c1-160; exit $e
