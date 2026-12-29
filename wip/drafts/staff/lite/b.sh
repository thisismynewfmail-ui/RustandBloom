#!/bin/bash
# builds the kit and the riders alone (gen.py), and the picture tool with them; it waits for its turn in the ledger like everybody. SRC: which sources (my copy, or work/)
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/mill/staff/lite
cd $L && python3 gen.py ${SRC:-$(cat $S/mill/staff/src_of)} || exit 1
export CARGO_TARGET_DIR=$S/mill/staff/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=${J:-2} CARGO_NET_OFFLINE=true
$S/bin/mem run ${MB:-650} test nice -n 2 cargo build --profile quick --offline --message-format short > $S/mill/staff/lite.log 2>&1
r=$?; echo "exit $r $(date +%H:%M:%S)" >> $S/mill/staff/lite.log
grep -E "error|^exit" $S/mill/staff/lite.log | sed "s|$S/||g" | head -${N:-40} | cut -c1-420
[ $r = 0 ] && cp -f $S/mill/staff/target/quick/ttry $S/mill/staff/mill_now
