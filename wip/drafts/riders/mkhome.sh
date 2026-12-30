#!/bin/bash
# the trial copy with everything, the four at home as well
S=/tmp/claude-0/s/988394540130/scratchpad; T=$S/riders/home_trial; rm -rf /tmp/claude-0/s/988394540130/scratchpad/riders/home_trial; cp -a $S/riders/trial $T
cp -r $S/riders/home/life $T/rust/crates/bloom_core/src/
python3 $S/riders/edit20.py $T
