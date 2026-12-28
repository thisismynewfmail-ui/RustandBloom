#!/bin/bash
# relay1.sh metro|kuro words..: lay the ways of one house again (anew, or ids) and put them into my copy
cd /tmp/claude-0/s/988394540130/scratchpad/mill/house2; F=../../copy/house/rust/crates/bloom_core/src/civ/own/mill/courses.txt
h=$1; shift; ./courses $h "$@" > relay_$h.log 2>&1; tail -3 relay_$h.log
[ -s courses_$h.txt ] || exit 1
(if [ $h = metro ]; then cat courses_metro.txt; grep '^kuro ' $F; else grep '^metro ' $F; cat courses_kuro.txt; fi) > courses.new && [ $(wc -l < courses.new) -gt 150 ] && cp courses.new $F && wc -l $F
