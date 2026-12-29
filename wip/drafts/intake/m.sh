#!/bin/bash
# m.sh <words for cargo>: the machines of my copy, in a folder of their own; quietly, and only what is wrong
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/copy/intake/rust; export CARGO_TARGET_DIR=$S/copy/intake/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=${J:-2}
$S/bin/mem run ${MB:-1300} test nice -n 3 cargo "$@" > $S/mill/intake/m.log 2>&1; r=$?
grep -A7 -E "^error|^warning: unused|panicked|^test result|FAILED" $S/mill/intake/m.log | cut -c1-260 | head -${N:-70}; tail -1 $S/mill/intake/m.log | cut -c1-200; echo "[$r, $(date +%H:%M)]"
