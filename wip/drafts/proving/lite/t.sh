#!/bin/bash
# the tests of my machines, in the small crate: t.sh <words..>
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/proving/lite && python3 gen.py ${SRC:-$(cat $S/proving/src_of)} || exit 1
export CARGO_TARGET_DIR=$S/proving/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
$S/bin/mem run ${MB:-800} test nice -n 2 python3 $S/mill/porter/peak.py cargo test --lib --profile quick --offline --message-format short -- --test-threads=2 "$@" > $S/proving/tests.log 2>&1
echo "exit $?" >> $S/proving/tests.log
