#!/bin/bash
# the newest of everybody else's into my copy; mine stay as they are
S=/tmp/claude-0/s/988394540130/scratchpad; W=$S/mill/takers; R=/home/user/RustandBloom/rust/crates/bloom_mill
for f in $(cd $R && find src examples -name '*.rs'); do
  case "$f" in src/station/undoer.rs|src/station/pull.rs|src/station/header.rs) continue;; esac
  if [ -f $W/.kit_mine ] && grep -qx "$f" $W/.kit_mine; then cmp -s $R/$f $W/.base/$f || echo "changed under me: $f"; continue; fi
  if ! cmp -s $R/$f $W/$f; then mkdir -p $W/$(dirname $f); cp $R/$f $W/$f; echo "took $f"; fi
done
