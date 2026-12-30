#!/bin/bash
# lab.sh <bin..>: builds the programs of the lab against the copy
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/house/lab || exit 1
export CARGO_TARGET_DIR=$S/copy/house/target CARGO_TERM_COLOR=never
a=(); for b in "$@"; do a+=(--bin $b); done
exec $S/bin/mem run ${MB:-900} test nice -n 4 cargo build --profile quick "${a[@]}"
