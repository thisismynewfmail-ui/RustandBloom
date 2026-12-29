#!/bin/bash
# build, and one picture if it compiles: see.sh <station> <name> words..
cd /tmp/claude-0/s/988394540130/scratchpad/mill/skull
CARGO_BUILD_JOBS=2 nice -n 5 cargo build --offline --profile quick --example mill 2>&1 | grep -E "^(error|warning)|-->|^[0-9 ]+\|" | head -${LINES_OF_IT:-40}
[ ${PIPESTATUS[0]} -eq 0 ] || exit 1
st=$1; n=$2; shift 2
nice -n 5 target/quick/examples/mill one $st pics/$n.png "$@" 2>&1 | tail -4
