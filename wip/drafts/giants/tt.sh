#!/bin/bash
# tests of the crate by words: tt.sh words..
S=/tmp/claude-0/s/988394540130/scratchpad
cd ${W:-$S/copy/giants}/rust || exit 1
export CARGO_TARGET_DIR=$S/copy/giants/target CARGO_BUILD_JOBS=${JOBS:-1}
$S/bin/mem run ${MB:-1600} build nice -n 5 cargo test --profile quick -p bloom_mill --lib --message-format short -- "$@" > $S/mill/giants/t.log 2>&1
echo "exit $?" >> $S/mill/giants/t.log
