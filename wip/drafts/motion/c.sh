#!/bin/bash
# c.sh : is there anything wrong with it? (no program comes of it: a quarter of the time of a build)
S=/tmp/claude-0/s/988394540130/scratchpad
MB=${MB:-900} $S/motion/lab.sh check --profile quick -p bloom_core --lib --tests --example droids --message-format short > $S/motion/check.log 2>&1; e=$?
grep -E "error" $S/motion/check.log | sed 's/core\/src\/anim\///' | sort -u | cut -c1-${W:-300} | head -${N:-40}; grep -E "warning" $S/motion/check.log | grep -v 'mill/src\|arms/src\|generated' | sed 's/core\/src\/anim\///' | sort -u | cut -c1-200 | head -12; echo "exit $e $(date +%H:%M:%S)"
