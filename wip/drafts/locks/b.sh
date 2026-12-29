#!/bin/bash
# builds the picture tool of the machines in my own copy; says only what is wrong
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/copy/locks/rust || exit 1
export CARGO_TARGET_DIR=$S/copy/locks/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-1500} test nice -n 5 cargo build --profile quick -p bloom_mill --example ${1:-mill} --message-format short > $S/mill/locks/build.log 2>&1
e=$?
grep -E '(^|: )(error|warning: unused)' $S/mill/locks/build.log | sort -u | head -${2:-40} | cut -c1-300
tail -1 $S/mill/locks/build.log | cut -c1-200
exit $e
