#!/bin/bash
# The stage anew: the machines as they are in my copy, over them what I have changed in files of others, and my own files (new/).
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/proving || exit 1
rm -rf $S/proving/stage/next && mkdir -p $S/proving/stage/next
cp -r $S/copy/proving/rust/crates/bloom_mill/. $S/proving/stage/next/
rm -rf $S/proving/stage/next/target
bash $S/proving/laid_over.sh $S/proving/stage/next || { echo "a change of mine does not fit any more"; exit 1; }
# (only what is not the same, so that little is built anew)
rm -f $S/proving/over/changed; touch $S/proving/over/changed
(cd $S/proving/stage/bloom_mill && find . -type f | while read f; do [ -f "$S/proving/stage/next/$f" ] || rm -f "$S/proving/stage/bloom_mill/$f"; done)
(cd $S/proving/stage/next && find . -type f | while read f; do cmp -s "$f" "$S/proving/stage/bloom_mill/$f" || { mkdir -p "$S/proving/stage/bloom_mill/$(dirname $f)"; cp "$f" "$S/proving/stage/bloom_mill/$f"; echo "$f" >> $S/proving/over/changed; }; done)
rm -rf $S/proving/stage/next
echo "changed: $(wc -l < $S/proving/over/changed)"
echo "the stage is new: $(git -C $S/copy/proving log -1 --format=%h)"
