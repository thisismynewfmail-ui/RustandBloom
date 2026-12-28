#!/bin/bash
# build my two tools, and say only what is wrong
cd /tmp/claude-0/s/988394540130/scratchpad/mill/gardener
CARGO_BUILD_JOBS=2 nice -n 3 cargo build --profile quick --example see --example ask 2>&1 | grep -E "^error|Finished" -A10 | head -60
