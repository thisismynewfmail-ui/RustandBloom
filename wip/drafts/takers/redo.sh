#!/bin/bash
# everything of everybody else's anew into my copy; the three stations and idle.rs are mine
S=/tmp/claude-0/s/988394540130/scratchpad; W=$S/mill/takers; R=/home/user/RustandBloom/rust/crates/bloom_mill; cd $W
for f in $(cd $R && find src examples -name '*.rs'); do
  case "$f" in src/station/undoer.rs|src/station/pull.rs|src/station/header.rs) [ -f $W/$f ] && continue;; esac
  cmp -s $R/$f $f || { mkdir -p $(dirname $f); cp $R/$f $f; echo "took $f"; }
done
