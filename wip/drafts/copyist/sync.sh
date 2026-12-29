#!/bin/bash
# take everybody else's files from the tree, and then put my few lines into them again (patch/mine.py); my own files are left alone
R=/home/user/RustandBloom/rust/crates/bloom_mill; P=/tmp/claude-0/s/988394540130/scratchpad/mill/copyist
cd $R && for f in $(find src examples -type f); do case $f in src/station/copyist*.rs) ;; *) mkdir -p $P/$(dirname $f) $P/.was/$(dirname $f); cmp -s $f $P/.was/$f || { cp $f $P/.was/$f; cp $f $P/$f; echo "took $f"; } ;; esac; done
python3 $P/patch/mine.py $P
python3 $P/patch/lean.py $P
# (two of one name are in score.rs just now, by two people; until they have agreed, the second goes by another one here)
[ "$(grep -c 'pub fn rests(' $P/src/score.rs)" -gt 1 ] && sed -i 's/pub fn rests(&self, who: usize)/pub fn rests_of(\&self, who: usize)/' $P/src/score.rs
true
