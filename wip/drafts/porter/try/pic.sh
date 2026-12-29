#!/bin/bash
# pic.sh out.png words ..   (one picture of one of mine)
export DOLLS=/tmp/claude-0/s/988394540130/scratchpad/mill/dolls
o=$1; shift
exec nice -n 3 /tmp/claude-0/s/988394540130/scratchpad/copy/porter/target/quick/ptry one $1 $o "${@:2}"
