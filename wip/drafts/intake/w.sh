#!/bin/bash
# w.sh <words for cargo>: the machines alone, in the small tree beside the copy
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/intake/next2/w; export CARGO_TARGET_DIR=$S/copy/intake/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=${J:-2}
$S/bin/mem run ${MB:-900} test nice -n 3 cargo "$@" > $S/mill/intake/w.log 2>&1; r=$?
grep -A9 -E "^error|^warning: unused|panicked|^test result|FAILED" $S/mill/intake/w.log | cut -c1-260 | head -${N:-90}; tail -1 $S/mill/intake/w.log | cut -c1-200; echo "[$r, $(date +%H:%M)]"
