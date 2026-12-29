#!/bin/bash
# build only what I look through; say what is wrong, and say so to whoever asked
cd /tmp/claude-0/s/988394540130/scratchpad/mill/front
cargo build --profile quick --example mill --example when > build.log 2>&1; r=$?
if [ $r -ne 0 ]; then grep -E "^error" -A9 build.log | head -${1:-60}; else grep -E "Finished" build.log; grep -E "^warning: unused|^warning: .*never" -A3 build.log | grep -E "(weigh|tally|receive|hang)\.rs" ; fi
exit $r
