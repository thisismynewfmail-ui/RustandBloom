#!/bin/bash
# build the lab and say what is wrong with it
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/pages_lab
CARGO_TARGET_DIR=$S/pages_lab/target CARGO_TERM_COLOR=never timeout 1500 $S/bin/mem run ${MB:-850} test nice -n 3 cargo build --offline --profile quick -j ${J:-2} --example wares --example holds --example trunks --message-format short > build.log 2>&1
echo "exit $?" >> build.log
