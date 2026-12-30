#!/bin/bash
# the files try_* anew: whatever is in the copy now, with what the patches in diffs/ have more
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/light; D=$S/light/diffs
G=rust/crates/bloom_godot/src; M=rust/crates/bloom_mill/src
eval "$(grep '^L=' $S/light/lay.sh)"
for q in $L; do n=${q%%:*}; f=${q#*:}; [ -s $D/$n.diff ] || continue; e=${f##*.}; cp $C/$f $S/light/try_$n.$e; patch -s --no-backup-if-mismatch -F3 $S/light/try_$n.$e < $D/$n.diff && echo "$n ok" || echo "$n: LOOK"; done
