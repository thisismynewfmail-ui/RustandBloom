#!/bin/bash
# the sounds alone: ears.sh test | ears.sh hear out.ppm name ..
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/locks && python3 ears.py || exit 1
cd ears; export CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=$S/mill/locks/ears/target
if [ "$1" = test ]; then shift; $S/bin/mem run 700 test nice -n 4 cargo test --lib --message-format short -- --nocapture --skip the_script "$@" > $S/mill/locks/ears.log 2>&1; e=$?
else shift; $S/bin/mem run 700 test nice -n 4 cargo build --example hear --message-format short > $S/mill/locks/ears.log 2>&1 && target/debug/examples/hear "$@"; e=$?; fi
grep -E '(^|: )error|^test |panicked|test result|most alike|KB|talks as|in common|^\[?\(' $S/mill/locks/ears.log | cut -c1-900 | head -40; exit $e
