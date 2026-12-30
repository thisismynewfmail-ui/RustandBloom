#!/bin/bash
# The core part, out of the workshop and into my copy.
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/music; K=$C/rust/crates/bloom_core
mkdir -p $K/src/sound/great $K/examples/band
cp $S/music/dev/great.rs $K/src/sound/great.rs
cp $S/music/dev/great/*.rs $K/src/sound/great/
cp $S/music/dev/band/main.rs $S/music/dev/band/ear.rs $K/examples/band/
cp $S/music/bridge/music.md $C/docs/systems/music.md
grep -q "^pub mod great;" $K/src/sound.rs || sed -i 's/^pub mod arms;/pub mod arms;\npub mod great;/' $K/src/sound.rs
grep -q "systems/music.md" $C/docs/README.md || python3 - $C/docs/README.md <<'P'
import sys
p=sys.argv[1]; s=open(p).read()
a="[screens, keys, sounds and the bridge to the engine](systems/screens-and-bridge.md)"
assert a in s
s=s.replace(a,"[the music of the great works](systems/music.md) ·\n"+a)
open(p,'w').write(s)
P
cd $C; git status --short
