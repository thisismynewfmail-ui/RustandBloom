#!/bin/bash
# builds only what I look with; the others when they are asked for: b.sh 60 short topics cues
cd /tmp/claude-0/s/988394540130/scratchpad/mill/auntie
n=${1:-60}; shift; e="--example mill"; for x in "$@"; do e="$e --example $x"; done
nice -n -5 cargo build --profile quick $e 2>&1 | grep -E "^(error|warning: unused)|^  *-->|Finished|^error\[|expected|found|help" | head -$n
