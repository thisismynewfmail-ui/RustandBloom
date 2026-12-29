#!/bin/bash
# is it the row? the build of 14:44 with the switch, the same tests without it and with it
S=/tmp/claude-0/s/988394540130/scratchpad; cd /home/user/RustandBloom/rust/crates/bloom_core; B=$S/mill/intake/tests_sw.bin
$S/bin/mem run 2200 test nice -n 1 $B life::mill::lives::they_are_at_their_levers --exact --nocapture > $S/mill/intake/sw_lev_without.log 2>&1
$S/bin/mem run 2200 test env WITH=row nice -n 1 $B life::mill::lives::they_are_at_their_levers --exact --nocapture > $S/mill/intake/sw_lev_with.log 2>&1
$S/bin/mem run 2200 test env HALVES=2 nice -n 1 $B life::mill::proofs::it_is_at_work_while_somebody_looks --exact --nocapture > $S/mill/intake/sw_work_without.log 2>&1
echo done > $S/mill/intake/which.done
