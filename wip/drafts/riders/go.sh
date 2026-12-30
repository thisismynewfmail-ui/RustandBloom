#!/bin/bash
# build the lab and say what is wrong with it
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/riders/lab
python3 $S/riders/mkanim.py; python3 $S/riders/mkparts.py
E=""; for e in ${@:-beast}; do E="$E --example $e"; done
CARGO_TARGET_DIR=$S/riders/target CARGO_TERM_COLOR=never $S/bin/mem run ${MB:-900} test timeout 1500 nice -n 3 cargo build --offline --profile quick -j ${J:-2} $E --message-format short > build.log 2>&1
echo "exit $?" >> build.log
