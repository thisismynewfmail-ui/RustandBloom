#!/bin/bash
# handin.sh <file> <base>: my copy of a file merged into the tree's, over what both began with
R=/home/user/RustandBloom/rust/crates/bloom_mill; M=/tmp/claude-0/s/988394540130/scratchpad/mill/air
f=$1; b=$2
if cmp -s "$b" "$R/$f"; then cp "$M/$f" "$R/$f"; echo "$f: nobody had touched it"; exit 0; fi
cp "$R/$f" /tmp/theirs.$$; cp "$M/$f" /tmp/mine.$$
if git merge-file -p /tmp/mine.$$ "$b" /tmp/theirs.$$ > /tmp/merged.$$; then cp /tmp/merged.$$ "$R/$f"; echo "$f: merged"; else echo "$f: CLASH"; cp /tmp/merged.$$ "$M/clash.$(basename $f)"; fi
rm -f /tmp/theirs.$$ /tmp/mine.$$ /tmp/merged.$$
