#!/bin/bash
# builds the strip tool in the small workshop, and says what is wrong
S=/tmp/claude-0/s/988394540130/scratchpad
MB=${MB:-500} $S/motion/lab.sh build --profile quick -p bloom_core --example droids --message-format short > $S/motion/build.log 2>&1; e=$?
grep -E "error|^warning: unused|panicked" $S/motion/build.log | sed 's/core\/src\/anim\///' | cut -c1-${W:-330} | head -${N:-40}; grep -E "warning" $S/motion/build.log | grep -v 'mill/src\|arms/src\|generated' | sed 's/core\/src\/anim\///' | cut -c1-200 | head -12; echo "exit $e $(date +%H:%M:%S)"
cp -f $S/motion/target/quick/examples/droids $S/motion/droids 2>/dev/null
