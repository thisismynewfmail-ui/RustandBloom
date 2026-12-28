#!/bin/bash
# the newest of everybody else's files into this copy; my three stay as they are here, and so does whatever is named in held_back
S=/tmp/claude-0/s/988394540130/scratchpad; R=/home/user/RustandBloom/rust/crates/bloom_mill; ME=$S/mill/moulds
MINE=" src/station/cast.rs src/station/book.rs src/station/stacker.rs $(cat $ME/held_back 2>/dev/null) "
cd $R && find src examples -name '*.rs' | while read f; do
  case "$MINE" in *" $f "*) ;; *) cmp -s "$f" "$ME/$f" || { mkdir -p "$ME/$(dirname $f)"; cp "$f" "$ME/$f"; echo "new: $f"; };; esac
done
