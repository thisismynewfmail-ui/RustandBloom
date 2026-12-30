#!/bin/bash
# b.sh <cargo words..>: builds or tests bloom_mill in the copy, through the ledger of memory
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/copy/house/rust || exit 1
export CARGO_TARGET_DIR=$S/copy/house/target CARGO_TERM_COLOR=never CARGO_PROFILE_QUICK_LTO=off
exec $S/bin/mem run ${MB:-1300} test nice -n 4 cargo "$@"
