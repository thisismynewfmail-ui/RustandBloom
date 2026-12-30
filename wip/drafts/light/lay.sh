#!/bin/bash
# lay.sh make: what the files S/light/try_* have more than those in the copy, as patches; lay.sh on: those patches onto the copy as it is now
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/light; D=$S/light/diffs; mkdir -p $D
G=rust/crates/bloom_godot/src; M=rust/crates/bloom_mill/src
L="cw:$M/ways.rs mi:godot/shaders/mill.gdshaderinc far:rust/crates/bloom_core/src/world/far.rs fs:godot/shaders/far.gdshader coarse:$M/coarse.rs sm:godot/scripts/smooth.gd game:godot/scripts/game.gd ask:$G/ask.rs sp:docs/systems/speed.md cast:$G/cast.rs gw:docs/systems/great-works.md shade:$G/great_shade.rs lib:$G/lib.rs works:$G/works.rs great:$G/great.rs gs:$G/great_stroke.rs mill:$G/mill.rs mh:$G/mill_hall.rs air:$G/mill_air.rs hall:$M/hall.rs sh:godot/scripts/studio_hall.gd sw:godot/scripts/studio_works.gd ways:$G/works_ways.rs many:$G/works_many.rs lamps:$G/mill_lamps.rs"
for q in $L; do n=${q%%:*}; f=${q#*:}; t=$(ls $S/light/try_$n.rs $S/light/try_$n.gd $S/light/try_$n.md $S/light/try_$n.gdshader $S/light/try_$n.gdshaderinc 2>/dev/null | head -1); [ -n "$t" ] || continue
  if [ "$1" = make ]; then diff -u --label a/$f --label b/$f $C/$f $t > $D/$n.diff; echo "$n: $(grep -c '^+' $D/$n.diff) and $(grep -c '^-' $D/$n.diff)"
  else [ -s $D/$n.diff ] && { patch -p1 -d $C --no-backup-if-mismatch -F3 < $D/$n.diff | tail -3; }; fi
done
