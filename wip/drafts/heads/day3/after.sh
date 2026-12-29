#!/bin/bash
# as soon as there is a build with these tests in it: the counts, and a day in each capital, without the game
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/heads/day3
until $S/tb/current --list 2>/dev/null | grep -q "how_many_there_are_in_every_town"; do sleep 3; done
b=$(readlink -f $S/tb/current); ln -f $b $D/tests.bin 2>/dev/null || cp $b $D/tests.bin
cd /home/user/RustandBloom/rust/crates/bloom_core
$S/bin/mem run 2000 test nice -n 1 $D/tests.bin --ignored --exact life::comedown::tests::how_many_there_are_in_every_town --nocapture --test-threads=1 > $D/counts.log 2>&1 &
TRIAL=street CULTURE=3 FROM=7 HOURS=17 $S/bin/mem run 2000 test nice -n 1 $D/tests.bin --exact life::doing::tests::a_day_in_a_town --nocapture > $D/core3.log 2>&1 &
TRIAL=street CULTURE=2 FROM=7 HOURS=17 $S/bin/mem run 2000 test nice -n 1 $D/tests.bin --exact life::doing::tests::a_day_in_a_town --nocapture > $D/core2.log 2>&1 &
wait
echo over > $D/after.done
