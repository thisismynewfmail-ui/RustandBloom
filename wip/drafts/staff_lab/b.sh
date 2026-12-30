#!/bin/bash
# builds the walkers' workshop: bodies, androids and how they move, without the rest of the core. EX=droids|holds
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/staff_lab && python3 mkanim.py && python3 mkex.py
export CARGO_TARGET_DIR=$S/staff_lab/target CARGO_TERM_COLOR=never CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=${J:-2}
$S/bin/mem run ${MB:-1300} test nice -n 2 cargo build --offline --profile quick --example ${EX:-droids} --message-format short > build.log 2>&1
echo "exit $? $(date +%H:%M:%S)" >> build.log
grep -E "^error|: error|^exit" build.log | sed "s|$S/||g" | cut -c1-380 | head -${N:-40}
cp -f target/quick/examples/droids $S/staff_lab/droids_now 2>/dev/null
