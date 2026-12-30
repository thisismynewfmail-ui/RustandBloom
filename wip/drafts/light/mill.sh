#!/bin/bash
# mill.sh test <words> | mill.sh bin  : the crate of the machines alone, out of my copy, as one small thing among the others
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/copy/light/rust; export CARGO_TARGET_DIR=$S/copy/light/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=3 CARGO_NET_OFFLINE=true
case $1 in
  test) shift; exec $S/bin/mem run 1300 test nice -n 2 cargo test --profile quick -p bloom_mill --lib -- "$@";;
  bin) exec $S/bin/mem run 1300 test nice -n 2 cargo build --profile quick -p bloom_mill --example mill;;
esac
