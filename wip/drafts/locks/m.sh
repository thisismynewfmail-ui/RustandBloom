#!/bin/bash
# the picture tool of my copy, with the dolls: m.sh one rattle out.png ..
S=/tmp/claude-0/s/988394540130/scratchpad
DOLLS=$S/mill/dolls exec nice -n 5 ${MILL:-$S/mill/locks/lean/target/quick/examples/mill} "$@"
