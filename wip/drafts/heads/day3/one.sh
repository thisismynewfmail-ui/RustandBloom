#!/bin/bash
# one.sh <bin> <log> <words..>: some tests by themselves
S=/tmp/claude-0/s/988394540130/scratchpad; b=$1; l=$2; shift 2; cd /home/user/RustandBloom/rust/crates/bloom_core
exec $S/bin/mem run ${MB:-1400} test nice -n -2 $b "$@" --nocapture > $l 2>&1
