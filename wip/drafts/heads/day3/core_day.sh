#!/bin/bash
# core_day.sh <bin> <culture> <log>: a day in the capital of that people, without the game
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/heads/day3; cd /home/user/RustandBloom/rust/crates/bloom_core
export TRIAL=street CULTURE=$2 FROM=${4:-7} HOURS=${5:-17}
exec $S/bin/mem run 1500 test nice -n -2 $1 --exact life::doing::tests::a_day_in_a_town --nocapture > $3 2>&1
