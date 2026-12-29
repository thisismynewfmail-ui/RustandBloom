#!/bin/bash
# look.sh: tools again after a change of numbers or machines: machines as a library (if asked: lib), then the programs named
cd /tmp/claude-0/s/988394540130/scratchpad/mill/intake/house
[ "$1" = lib ] && { shift; /tmp/claude-0/s/988394540130/scratchpad/bin/mem run 1300 test ./millib.sh || exit 1; }
for p in "$@"; do ./hc.sh $p || exit 1; done
