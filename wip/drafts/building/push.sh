#!/bin/bash
# push.sh: what I have changed goes into the tree, and what others have changed there meanwhile comes back to me
cd /tmp/claude-0/s/988394540130/scratchpad/mill/building
T=/home/user/RustandBloom/rust/crates
one() { # mine base theirs
  if [ ! -f "$3" ]; then cp "$1" "$3"; cp "$1" "$2"; echo "new $3"; return; fi
  if [ ! -f "$2" ]; then cp "$3" "$2"; fi
  cp "$3" /tmp/theirs.$$; cp "$1" /tmp/mine.$$
  if git merge-file -q /tmp/mine.$$ "$2" /tmp/theirs.$$; then
    cmp -s /tmp/mine.$$ "$1" || { cp /tmp/mine.$$ "$1"; echo "others had changed $1"; }
    cmp -s /tmp/mine.$$ "$3" || { cp /tmp/mine.$$ "$3"; echo "put $3"; }
    cp /tmp/mine.$$ "$2"
  else echo "CONFLICT in $1"; cp /tmp/mine.$$ "$1.conflict"; fi
  rm -f /tmp/mine.$$ /tmp/theirs.$$
}
one mill.rs base/mill.rs $T/bloom_core/src/civ/own/mill.rs
for f in mill/*.rs mill/courses.txt; do one $f base/$f $T/bloom_core/src/civ/own/$f; done
for f in mine/*.rs; do one $f base/lib/$(basename $f) $T/bloom_mill/src/$(basename $f); done
