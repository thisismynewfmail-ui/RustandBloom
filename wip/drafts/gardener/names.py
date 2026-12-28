#!/usr/bin/env python3
# which sounds of mine are in neither list
import re
G='/tmp/claude-0/s/988394540130/scratchpad/mill/gardener/src/station/'
m=open('/home/user/RustandBloom/rust/crates/bloom_core/src/sound/arms/mill.rs').read()
def lst(n):
    a=m.index('pub const '+n+': &[&str] = &['); b=m.index('];',a); return set(re.findall(r'"([^"]+)"',m[a:b]))
once,on=lst('ONCE'),lst('ON')
for f in ['vault','graft','rebuild','hopper']:
    s=open(G+f+'.rs').read()
    bad=sorted({x for x in re.findall(r'"arm\.(?:on\.)?mill\.[a-z_.0-9]+"',s) if not ((x[1:-1].startswith('arm.on.mill.') and x[13:-1] in on) or (not x[1:-1].startswith('arm.on.mill.') and x[10:-1] in once))})
    print(f,bad)
