#!/bin/bash
# takes the newest kit from the tree; my own four files stay as they are here
S=/tmp/claude-0/s/988394540130/scratchpad; W=$S/mill/auntie; T=/home/user/RustandBloom/rust/crates/bloom_mill
M="sorter strip gills interview"
mkdir -p $W/keep; for m in $M; do cp $W/src/station/$m.rs $W/keep/$m.rs; done
# only what differs is copied, so that nothing is compiled for nothing
(cd $T && find src examples -name '*.rs') | while read f; do cmp -s $T/$f $W/$f || { mkdir -p $(dirname $W/$f); cp $T/$f $W/$f; case $f in *sorter.rs|*strip.rs|*gills.rs|*interview.rs) ;; *) echo "took $f";; esac; }; done
python3 $W/lean.py; for m in $M; do cp $W/keep/$m.rs $W/src/station/$m.rs; done
