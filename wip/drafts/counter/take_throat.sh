#!/bin/bash
# until the throat is in the tree: the tree's files with the throat builder's changes laid over them
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/mill/counter; R=/home/user/RustandBloom; T=$S/mill/throat
cd $P; mkdir -p m3
for f in src/score.rs src/rig.rs src/check.rs src/draw.rs src/body.rs src/doll.rs examples/mill.rs; do
  b=$(basename $f)
  # the base is the newest committed version that is nearest to theirs
  best=; bestn=999999
  for c in $(git -C $R log --format=%h -12 -- rust/crates/bloom_mill/$f) ; do n=$(git -C $R show $c:rust/crates/bloom_mill/$f 2>/dev/null | diff - $T/$f | wc -l); if [ $n -lt $bestn ]; then bestn=$n; best=$c; fi; done
  git -C $R show $best:rust/crates/bloom_mill/$f > m3/base_$b; cp $R/rust/crates/bloom_mill/$f m3/ours_$b
  if git merge-file -p m3/ours_$b m3/base_$b $T/$f > m3/out_$b; then cp m3/out_$b $f; echo "$f merged over $best"; else echo "$f: conflicts, see m3/out_$b"; fi
done
cp $T/src/station/throat.rs src/station/throat.rs
