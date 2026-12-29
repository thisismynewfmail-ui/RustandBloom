#!/bin/bash
# mine.sh <name> <words..>: tests out of my own copy of the build, as soon as there is room (1700 MB), into <name>.log
S=/tmp/claude-0/s/988394540130/scratchpad; cd /home/user/RustandBloom/rust/crates/bloom_core
n=$1; shift; exec $S/bin/mem run ${MB:-1700} test nice -n ${NICE:-1} ${BIN:-$S/mill/intake/tests2.bin} "$@" --test-threads=${T:-3} > $S/mill/intake/$n.log 2>&1
