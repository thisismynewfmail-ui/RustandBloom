#!/bin/bash
# lab.sh <what cargo is to do ..> : the small workshop of the animator, as one small thing among the others. MB=<memory> LOG=<file>
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/motion/lab
export CARGO_TARGET_DIR=$S/motion/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=${JOBS:-3} CARGO_NET_OFFLINE=true
exec $S/bin/mem run ${MB:-1300} test nice -n 1 cargo "$@"
