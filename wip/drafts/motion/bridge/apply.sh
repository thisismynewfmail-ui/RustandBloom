#!/bin/bash
# apply.sh : lays the files of motion/bridge over those in motion/work, three ways (base: the commit in `base`), and the sentences of docs.py into the book. Once.
S=/tmp/claude-0/s/988394540130/scratchpad; W=$S/motion/work; B=$S/motion/bridge; base=$(cat $B/base)
for f in bloom_godot/src/works_ways.rs bloom_godot/src/works_many.rs bloom_godot/src/works_trial.rs bloom_godot/src/cast.rs bloom_core/src/life/mill/look.rs bloom_core/src/life/mill/crew.rs; do
  n=$(basename $f); git -C $W show $base:rust/crates/$f > $B/$n.base || exit 1
  [ -f $W/rust/crates/$f ] || { mkdir -p $(dirname $W/rust/crates/$f); git -C $W show HEAD:rust/crates/$f > $W/rust/crates/$f; }
  cp $W/rust/crates/$f $B/$n.now
  git merge-file $B/$n.now $B/$n.base $B/$n && cp $B/$n.now $W/rust/crates/$f && echo "$n laid in" || echo "$n: IN DISPUTE, see $B/$n.now"
done
rm -f $B/*.base $B/*.now
cd $W && python3 $B/docs.py && echo "the book"
