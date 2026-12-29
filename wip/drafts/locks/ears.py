#!/usr/bin/env python3
import os,re
S='/tmp/claude-0/s/988394540130/scratchpad'; C=S+'/copy/locks/rust/crates/bloom_core/src/'; E=S+'/mill/locks/ears/src/'
def put(p,t):
    os.makedirs(os.path.dirname(E+p),exist_ok=True)
    if os.path.exists(E+p) and open(E+p).read()==t: return
    open(E+p,'w').write(t)
rd=lambda p: open(C+p).read()
cut=lambda t: t[:t.index('#[cfg(test)]')] if '#[cfg(test)]' in t else t
r=cut(rd('rng.rs')); r=re.sub(r'use serde::.*\n','',r); r=re.sub(r'#\[derive\(([^)]*)\)\]',lambda m:'#[derive('+', '.join(x.strip() for x in m.group(1).split(',') if x.strip() not in('Serialize','Deserialize'))+')]',r); r=re.sub(r'#\[serde.*\n','',r)
put('rng.rs',r)
s=cut(rd('sound.rs')); put('sound.rs',s)
put('sound/voices.rs',cut(rd('sound/voices.rs')))
a=cut(rd('sound/arms.rs'))
i=a.index('/// What a block is, to whoever hears something strike it.'); j=a.index('\n}\n',i)+3
a=a[:i]+a[j:]
a=a.replace('use crate::world::block;\n','')
put('sound/arms.rs',a)
put('sound/arms/iron.rs',cut(rd('sound/arms/iron.rs')))
put('sound/arms/mill.rs',cut(rd('sound/arms/mill.rs')))
for f in ['air','bench','going','once']: put('sound/arms/mill/'+f+'.rs',cut(rd('sound/arms/mill/'+f+'.rs')))
put('lib.rs','#![allow(dead_code, unused)]\npub mod rng;\npub mod sound;\n')
# with their tests: those that do not need the machines
s=rd('sound.rs'); i=s.index('pub(super) fn fit('); j=s.index('\n    }\n',i)+7
put('sound.rs',cut(s)+'#[cfg(test)]\nmod tests {\n    use super::*;\n    '+s[i:j]+'}\n')
m=rd('sound/arms/mill.rs')
i=m.index('    /// Whatever a score of any machine asks for has been made'); j=m.index('    /// There are enough of them; each is heard')
m=m[:i]+m[j:]
m=m.replace('    use bloom_mill::heard;\n    use bloom_mill::station::{self, Spec};\n','').replace('bloom_mill::score::BEAT','going::BEAT').replace('CARGO_MANIFEST_DIR")).join("../../../godot','CARGO_MANIFEST_DIR")).join("../../../copy/locks/godot')
put('sound/arms/mill.rs',m)
