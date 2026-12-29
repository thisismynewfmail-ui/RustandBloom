#!/bin/bash
# build the viewer (and nothing else) in my own copy
S=/tmp/claude-0/s/988394540130/scratchpad
cd ${W:-$S/copy/giants}/rust || exit 1
export CARGO_TARGET_DIR=$S/copy/giants/target CARGO_BUILD_JOBS=3
$S/bin/mem run 1300 build nice -n 5 cargo build --profile quick -p bloom_mill --example great --example mill --message-format short > $S/mill/giants/b.log 2>&1
echo "exit $?" >> $S/mill/giants/b.log
