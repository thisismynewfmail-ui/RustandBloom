#!/bin/sh
# a small copy of the crate, without the stations: for my own tests
cd /tmp/claude-0/s/988394540130/scratchpad/mill/pressed/mini
sed 's/^name = .*/name = "bloom_mill"/' ../Cargo.toml > Cargo.toml
for f in arm bale body dice draw fly hall kit paint phrases rig score shapes squash stuff; do cp ../src/$f.rs src/$f.rs; done
python3 - <<'PY'
import re
s=open('src/rig.rs').read()
i=s.find('#[cfg(test)]')
if i>0: open('src/rig.rs','w').write(s[:i])
for f in ['draw','fly','hall','kit','score','body','phrases','arm','paint','shapes','stuff']:
    p='src/%s.rs'%f; s=open(p).read(); i=s.find('#[cfg(test)]\nmod tests')
    if i>0: open(p,'w').write(s[:i])
g=open('../src/station/mod.rs').read()
k=re.search(r'pub const GONE: f32 = [^;]+;',g).group(0)
open('src/lib.rs','w').write('#![allow(dead_code)]\n'+''.join('pub mod %s;\n'%m for m in 'arm bale body dice draw fly hall kit paint phrases rig score shapes squash stuff'.split())+'pub mod station { '+k+' }\n')
PY
cp ../tests/twin.rs tests/twin.rs
