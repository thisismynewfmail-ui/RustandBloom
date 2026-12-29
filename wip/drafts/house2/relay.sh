#!/bin/bash
# relay.sh [words]: lay the ways of both houses again (words: anew, or ids; nothing: only what no longer ends at its machine) and put them into my copy
cd /tmp/claude-0/s/988394540130/scratchpad/mill/house2; F=../../copy/house/rust/crates/bloom_core/src/civ/own/mill/courses.txt
./hc.sh courses || exit 1
(./courses metro ${1:+"$@"} > relay_m.log 2>&1 & ./courses kuro ${1:+"$@"} > relay_k.log 2>&1; wait); cat relay_m.log relay_k.log
[ -s courses_metro.txt ] && [ -s courses_kuro.txt ] && cat courses_metro.txt courses_kuro.txt > $F && wc -l $F
