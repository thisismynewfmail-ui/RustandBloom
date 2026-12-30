#!/bin/bash
# b.sh [cargo words]: builds the machines out of my copy (without words: the picture tool); it waits for its turn in the ledger like everybody
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/copy/control/rust || exit 1
export CARGO_TARGET_DIR=$S/copy/control/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=${JOBS:-3}
if [ $# -eq 0 ]; then set -- build --profile quick --offline -p bloom_mill --example mill --message-format short; fi
$S/bin/mem run ${MB:-900} test nice -n 2 cargo "$@" > $S/control/build.log 2>&1
r=$?; echo "exit $r" >> $S/control/build.log
grep -E "error|^exit" $S/control/build.log | head -${N:-40} | cut -c1-420
