# the old clockwork (as the shared tree has it) on the same light machines
import os,re
S='/tmp/claude-0/s/988394540130/scratchpad'; M=S+'/copy/house/rust/crates/bloom_mill/src'; O=S+'/house/old'; L=S+'/house/lab2old'
def save(p,x):
    if not os.path.exists(p) or open(p).read()!=x: open(p,'w').write(x)
B=S+'/house/lab2/base/src'; os.makedirs(L+'/base/src/station',exist_ok=True)
for f in ('station.rs','station/recorded.rs','flow.rs','lib.rs'): save(L+'/base/src/'+f,open(B+'/'+f).read())
save(L+'/base/Cargo.toml',open(S+'/house/lab2/base/Cargo.toml').read().replace('name = "base"','name = "baseold"'))
save(L+'/Cargo.toml',open(S+'/house/lab2/Cargo.toml').read().replace('base = { path = "base" }','base = { package = "baseold", path = "base" }'))
low='dice stuff paint kit rig body score shapes arm phrases track pulse plinth'.split()
save(L+'/src/lib.rs','#![allow(warnings)]\npub use base::{'+', '.join(low+['station'])+'};\n'+'\n'.join(f'#[path = "{O}/{m}.rs"]\npub mod {m};' for m in ('flow','plan','works','toy'))+'\n')
