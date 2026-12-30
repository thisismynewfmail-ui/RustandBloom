import re
S='/tmp/claude-0/s/988394540130/scratchpad'; C=S+'/copy/house/rust/crates/bloom_core/src'
t=open(C+'/civ/own/mill/course.rs').read()
i=t.index('/// A machine where it stands.'); j=t.index('/// The house, 0 the municipal one')
body=t[i:j]
n=open(C+'/civ/own/mill/numbers.rs').read(); a=n.index('pub fn stands('); b=n.index('\n}\n',a)+3
b0=open(C+'/world/block.rs').read()
import os
L=S+'/house/lab3/src/'; os.makedirs(L+'civ/own/mill',exist_ok=True); os.makedirs(L+'world',exist_ok=True)
def save(p,x):
    if not os.path.exists(p) or open(p).read()!=x: open(p,'w').write(x)
cons=''.join(re.findall(r'^pub const [NESW]: usize = [^;]+;|^pub const DIR: [^;]+;[^;]*;',b0,flags=re.M))
body=body.replace('"vault" => Some(m.at * station::vault::place(&m.spec, n)),','')
save(L+'lib.rs','#![allow(warnings)]\npub mod world;\npub mod civ;\n'); save(L+'world/mod.rs','pub mod block { '+cons+' }\n'); save(L+'civ/mod.rs','pub mod own;\n'); save(L+'civ/own/mod.rs','pub mod great;\npub mod mill;\n')
save(L+'civ/own/mill/mod.rs','pub mod numbers { use crate::world::block::*; use glam::*; '+n[a:b]+' }\npub mod course { use bloom_mill::flow::*; use bloom_mill::station::{self, dock, Spec}; use bloom_mill::track::Track; use glam::*;\n'+body+' }\n')
for x in ('great.rs','great'):
    if not os.path.lexists(L+'civ/own/'+x): os.symlink(C+'/civ/own/'+x,L+'civ/own/'+x)
