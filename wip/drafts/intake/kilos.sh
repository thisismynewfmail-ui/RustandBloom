#!/bin/bash
# kilos of a shift with the row and without it, one after the other
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/intake
TRIAL=kilos WITH=row $S/bin/mem run 2200 test nice -n 3 $S/mill/intake/tests.bin life::mill::trial::kilos --exact --nocapture > kilos_with.log 2>&1
TRIAL=kilos $S/bin/mem run 2200 test nice -n 3 $S/mill/intake/tests.bin life::mill::trial::kilos --exact --nocapture > kilos_without.log 2>&1
