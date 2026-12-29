#!/bin/bash
# take everybody else's files from the tree, and leave mine alone
R=/home/user/RustandBloom/rust/crates/bloom_mill; P=/tmp/claude-0/s/988394540130/scratchpad/mill/press
cd $R && for f in $(find src examples -type f); do case $f in src/squash.rs|src/bale.rs|src/gl.rs|examples/cubes.rs|src/lib.rs) ;; *) mkdir -p $P/$(dirname $f); cmp -s $f $P/$f || { cp $f $P/$f; echo "took $f"; } ;; esac; done
