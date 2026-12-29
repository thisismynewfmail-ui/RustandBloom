#!/bin/bash
# pic.sh out.png words ..   (one picture or strip of one of mine)
export DOLLS=/tmp/claude-0/s/988394540130/scratchpad/mill/dolls
o=$1; shift
exec nice -n 3 ${BIN:-/tmp/claude-0/s/988394540130/scratchpad/copy/table/target/quick/examples/mill} one $1 $o "${@:2}"
