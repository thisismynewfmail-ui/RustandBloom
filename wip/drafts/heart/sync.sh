#!/bin/bash
# take everybody else's files from the tree, and leave my four alone
R=/home/user/RustandBloom/rust/crates/bloom_mill; P=/tmp/claude-0/s/988394540130/scratchpad/mill/heart
cd $R && for f in $(find src examples -type f); do case $f in src/station/drain.rs|src/station/lamps.rs|src/station/unwind.rs|src/station/scullery.rs) ;; *) mkdir -p $P/$(dirname $f); cmp -s $f $P/$f || { cp $f $P/$f; echo "took $f"; } ;; esac; done
