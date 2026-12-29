#!/bin/bash
# real_tests.sh words..: the tests of the real crate of machines, out of my copy
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/copy/porter/rust
export CARGO_TARGET_DIR=$S/copy/porter/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-1700} test nice -n 4 python3 $S/mill/porter/peak.py cargo test --profile quick --offline --message-format short -p bloom_mill --lib -- "$@" --test-threads=2 > $S/mill/porter/real.log 2>&1
echo "exit $?" >> $S/mill/porter/real.log
