#!/bin/bash
# brings the tree's newest crate over into this copy, except what is mine
R=/home/user/RustandBloom/rust/crates/bloom_mill; M=/tmp/claude-0/s/988394540130/scratchpad/mill/air
cd $R && find src examples -name '*.rs' | while read f; do case "$f" in src/fly.rs|src/hall.rs|src/draw.rs|examples/air.rs|examples/quick.rs) ;; *) cmp -s "$f" "$M/$f" || { mkdir -p "$M/$(dirname $f)"; cp "$f" "$M/$f"; echo "took $f"; };; esac; done
