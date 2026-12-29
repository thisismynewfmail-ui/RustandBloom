#!/bin/bash
# sync.sh: after a hand-in of a part: what I had besides (saved_1) and what I have written in next/ meanwhile goes back into my copy, on top of the newest state of the shared tree
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/table; N=$S/mill/table/next; saved=$(cat $S/mill/table/saved_1); min=$(cat $S/mill/table/min_1)
cd $C || exit 1
[ -n "$(git status --porcelain | head -1)" ] && { echo "there is something in the copy that has not been saved"; exit 1; }
git diff --binary $min $saved > $S/mill/table/later.patch
git apply --3way $S/mill/table/later.patch || { echo "LOOK: it does not fit by itself"; git status --short | head; exit 1; }
git reset -q
# ---- what was written in next/ since
cd $N && find rust/crates/bloom_mill -type f \( -name '*.rs' -o -name '*.toml' \) | while read f; do
  if ! git -C $C show $saved:$f 2>/dev/null | cmp -s - $f; then
    git -C $C show $saved:$f > $S/mill/table/old.tmp 2>/dev/null || : > $S/mill/table/old.tmp
    if cmp -s $S/mill/table/old.tmp $C/$f; then cp $f $C/$f; echo "copied $f"; else
      cp $C/$f $S/mill/table/theirs.tmp; diff -u $S/mill/table/old.tmp $f > $S/mill/table/one.patch; patch -s $C/$f $S/mill/table/one.patch && echo "patched $f" || echo "LOOK: $f"; fi
  fi
done
