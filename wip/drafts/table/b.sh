#!/bin/bash
# builds the machines out of my copy; it waits for its turn in the ledger like everybody
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/copy/table/rust
export CARGO_TARGET_DIR=$S/copy/table/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=${JOBS:-3}
$S/bin/mem run ${MB:-700} test nice -n 2 cargo build --profile quick --offline -p bloom_mill --example mill --message-format short > $S/mill/table/build.log 2>&1
r=$?; echo "exit $r" >> $S/mill/table/build.log
grep -E "error|^exit" $S/mill/table/build.log | head -${N:-40} | cut -c1-420
