#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad
cd $S/mill/porter/try
export CARGO_TARGET_DIR=$S/copy/porter/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=${JOBS:-2}
$S/bin/mem run ${MB:-900} ${KIND:-test} nice -n ${NICE:-2} cargo ${WHAT:-build} --profile quick --offline --message-format short $@ > $S/mill/porter/build.log 2>&1
r=$?; echo "exit $r" >> $S/mill/porter/build.log
grep -E "error|^exit" $S/mill/porter/build.log | head -40 | cut -c1-400
