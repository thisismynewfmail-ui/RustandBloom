#!/bin/bash
# milltest.sh filters..: the tests of the crate of machines, out of my copy, in a folder of my own
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/copy/light/rust; export CARGO_TARGET_DIR=$S/copy/light/target CARGO_PROFILE_QUICK_LTO=off
$S/bin/mem run 1600 test nice -n 5 cargo test --profile quick -p bloom_mill --lib -- "$@" > $S/light/t.log 2>&1; echo "== $?" >> $S/light/t.log
