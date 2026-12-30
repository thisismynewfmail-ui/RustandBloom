#!/bin/bash
# apply_home.sh <root>: the four who stand at home, on top of the bodies
S=/tmp/claude-0/s/988394540130/scratchpad/riders; R=${1:?a root}
cp -r $S/home/life $S/home/droid $R/rust/crates/bloom_core/src/ && for n in 20 21 22 23 24; do python3 $S/edit$n.py $R; done
