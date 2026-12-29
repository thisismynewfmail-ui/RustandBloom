#!/bin/bash
T=/tmp/claude-0/s/988394540130/scratchpad/mill/table; cd $T/lite
nice -n 2 cargo build --profile quick --offline --message-format short > $T/lite.log 2>&1; r=$?; echo "exit $r" >> $T/lite.log
[ $r = 0 ] || { cp $T/lite.log $T/litetest.log; exit 1; }
cp $CARGO_TARGET_DIR/quick/ttry $T/ttry_now; cp $CARGO_TARGET_DIR/quick/tthru $T/tthru_now
nice -n 2 cargo test --profile quick --offline --lib --message-format short -- "$@" > $T/litetest.log 2>&1; echo "exit $?" >> $T/litetest.log
