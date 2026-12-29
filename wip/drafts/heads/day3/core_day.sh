#!/bin/bash
# core_day.sh <bin> <culture> <log> [world's folder]: a day of 17 hours in the capital of that people, without the game
S=/tmp/claude-0/s/988394540130/scratchpad; cd /home/user/RustandBloom/rust/crates/bloom_core
export TRIAL=street CULTURE=$2 FROM=7 HOURS=17; [ -n "$4" ] && export WORLD=$4
exec $S/bin/mem run ${MB:-1500} test nice -n -2 $1 --exact life::doing::tests::a_day_in_a_town --nocapture > $3 2>&1
