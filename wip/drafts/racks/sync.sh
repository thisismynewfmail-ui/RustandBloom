#!/bin/bash
# take everybody else's files from the tree, leave mine alone, and lay my few lines over theirs again
R=/home/user/RustandBloom/rust/crates/bloom_mill; P=/tmp/claude-0/s/988394540130/scratchpad/mill/racks
mkdir -p $P/.was
cd $R && for f in $(find src examples -type f); do case $f in src/station/head_rack.rs|src/station/head_frame.rs|src/station/head_post.rs|src/station/head_niche.rs|src/station/head_heap.rs) ;; *) mkdir -p $P/$(dirname $f) $P/.was/$(dirname $f); cmp -s $f $P/.was/$f || { cp $f $P/.was/$f; cp $f $P/$f; echo "took $f"; } ;; esac; done
cd $P && python3 patch.py && python3 mine.py
