#!/bin/bash
# take everybody else's files from the tree, and leave mine alone
R=/home/user/RustandBloom/rust/crates/bloom_mill; P=/tmp/claude-0/s/988394540130/scratchpad/mill/skull
cd $R && for f in $(find src examples -type f); do
  case $f in src/station/headline.rs|src/station/exam.rs|src/station/wipe.rs|src/station/quiet.rs) continue ;; esac
  mkdir -p $P/$(dirname $f)
  cmp -s $f $P/$f || { cp $f $P/$f; echo "took $f"; }
done
exit 0
