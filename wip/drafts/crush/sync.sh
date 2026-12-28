#!/bin/bash
# the newest of everybody else's files into this copy, as far as I need them; mine stay as they are
S=/tmp/claude-0/s/988394540130/scratchpad; R=/home/user/RustandBloom/rust/crates/bloom_mill; ME=$S/mill/crush
for f in arm bale body check dice doll draw fly hall kit line paint phrases rig score shapes squash stuff track station/belt station/cup station/dock station/hanger station/robin station/plain station/idle; do
  case " $(cat $ME/held_back 2>/dev/null) " in *" $f.rs "*) continue;; esac
  cmp -s "$R/src/$f.rs" "$ME/src/$f.rs" || { cp "$R/src/$f.rs" "$ME/src/$f.rs"; echo "new: $f"; }
done
case " $(cat $ME/held_back) " in *" examples "*) ;; *) for f in $R/examples/mill.rs; do cmp -s $f $ME/examples/$(basename $f) || { cp $f $ME/examples/; echo "new: examples/$(basename $f)"; }; done;; esac
cd $ME && python3 trim.py
