#!/bin/bash
# lab2.sh <cargo words>: the light lab, with the real clockwork and the recorded machines
S=/tmp/claude-0/s/988394540130/scratchpad; python3 $S/house/gen/light.py || exit 1; cd $S/house/lab2 || exit 1
export CARGO_TARGET_DIR=$S/house/lab2/target CARGO_TERM_COLOR=never CARGO_NET_OFFLINE=true
exec $S/bin/mem run ${MB:-600} test nice -n 3 cargo "$@"
