#!/bin/bash
# a picture of the great ones: g.sh name.png words..
S=/tmp/claude-0/s/988394540130/scratchpad
export DOLLS=$S/mill/dolls
out=$S/mill/giants/$1; shift
timeout 110 nice -n 4 ${G:-$S/copy/giants/target/quick/examples/great} $out "$@"
