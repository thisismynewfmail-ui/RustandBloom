#!/bin/bash
# take everybody else's newest files from the tree; mine stay as they are; `keep.txt` names files I have patched here (they are only told of)
R=/home/user/RustandBloom/rust/crates/bloom_mill; P=/tmp/claude-0/s/988394540130/scratchpad/mill/gardener
mkdir -p $P/.was; touch $P/keep.txt
cd $R && for f in $(find src examples -type f -name '*.rs'); do
  case $f in src/station/vault.rs|src/station/graft.rs|src/station/rebuild.rs|src/station/hopper.rs|examples/see.rs) continue;; esac
  mkdir -p $P/$(dirname $f) $P/.was/$(dirname $f)
  cmp -s $f $P/.was/$f && continue
  if grep -qx "$f" $P/keep.txt; then echo "CHANGED in the tree, patched here: $f"; cp $f $P/.was/$f.new; continue; fi
  cp $f $P/.was/$f; cp $f $P/$f; echo "took $f"
done
