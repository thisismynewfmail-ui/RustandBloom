# the building of the great houses by itself: real blocks, textures, canvas and the builders' kit as far as it needs nothing else
import re,os
S='/tmp/claude-0/s/988394540130/scratchpad'; C=S+'/house/wt/rust/crates/bloom_core/src'; L=S+'/house/lab4/src'
def save(p,x):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    if not os.path.exists(p) or open(p).read()!=x: open(p,'w').write(x)
exec(open(S+'/house/gen/geo.py').read().split("import os\n")[0].split("C=S+")[0]) if False else None
# ---- course and numbers of the town works, as geo.py cuts them
t=open(C+'/civ/own/mill/course.rs').read()
i=t.index('/// A machine where it stands.'); j=t.index('/// From the house')
body=t[i:j].replace('"vault" => Some(m.at * station::vault::place(&m.spec, n)),','').replace('else { Layout::new(n, LAID) }','else { unreachable!() }')
mill='pub struct Skin { pub edge: crate::world::block::Id }\n#[path = "'+C+'/civ/own/mill/numbers.rs"] pub mod numbers;\n#[path = "'+C+'/civ/own/mill/cut.rs"] pub mod cut;\npub use course::layout;\npub fn house(n: u8) -> &\'static numbers::House { numbers::house(n) }\npub mod course { use super::numbers::*; use bloom_mill::flow::*; use bloom_mill::station::{self, dock, Spec}; use bloom_mill::track::Track; use bloom_mill::{lay, plan}; use glam::*; use rustc_hash::FxHashSet; use std::sync::OnceLock;\n'+body+' }\n'
# LAMPS_CUT: what a lamp is, without the list of the towns
q=open(C+'/civ/own/mill/lamps.rs').read(); i=q.index('/// What sort of light it is.'); j=q.index('/// Those of the row behind the Intake')
mill+='pub mod lamps { use crate::world::block::*; use bloom_mill::lights::Fixture; use glam::{Affine3A, IVec3, Vec3};\n'+q[i:j].replace('\nfn over(','\npub fn over(')+' }\n'
# ---- the kit
k=open(C+'/civ/own/kit.rs').read()
bad=re.compile(r'\b(Shell|shell|rooms|face|flora|Tree|Style|ARCHES|special|Bulk|bulk_of|Out|Wing|Front|Roof|roof|style|DEFS|laid|native|meadow|arch)\b')
out=[]; taken=set()
for m in re.finditer(r'\nimpl<\'a> Work<\'a> \{\n(.*?)\n\}\n',k,flags=re.S):
    for q in re.finditer(r'((?:    ///[^\n]*\n|    #\[[^\n]*\n)*)    (pub(?:\(crate\))? )?fn (\w+)(.*?)\n    \}\n',m[1]+'\n',flags=re.S):
        name,txt=q[3],q[0]
        if name in('new','done','guess','name','culture','trade_word'): continue
        if name not in ('place','word') and bad.search(re.sub(r'//[^\n]*','',txt)): continue
        out.append((name,txt)); taken.add(name)
# (whoever calls one that is not there is not there either)
while True:
    names={x[0] for x in out}
    keep=[x for x in out if all(c in names or c in ('put','get','fill','soft','line','strut','walls','prop','mark','turn','swap','is_solid','inside','clone','c','r','iter','map') or hasattr(str,c) or True for c in re.findall(r'self\.(\w+)\(',x[1])) and not [c for c in re.findall(r'self\.(\w+)\(',x[1]) if c not in names]]
    if len(keep)==len(out): break
    out=keep
free=k[k.index('pub fn outline('):]
free=re.sub(r'#\[cfg\(test\)\].*','',free,flags=re.S)
head='''use crate::civ::face; use crate::civ::canvas::*; use crate::civ::mover::{Motion, Mover}; use crate::rng::Rng; use crate::world::block::*; use crate::world::props; use crate::world::tex; use glam::Vec3;
pub type Rect = (i32, i32, i32, i32);
#[derive(Clone, Copy, Default)] pub struct Ord { pub seed: u64, pub tier: u8, pub culture: u8 }
pub struct Work<'a> { pub c: Canvas, pub r: &'a mut Rng, pub o: Ord, pub w: i32, pub d: i32, pub storeys: i32 }
pub fn v(x: f32, y: f32, z: f32) -> Vec3 { Vec3::new(x, y, z) }
impl<'a> Work<'a> {
    pub fn new(w: i32, d: i32, r: &'a mut Rng) -> Work<'a> { Work { c: Canvas::new(w, d, 24, 4), r, o: Ord { seed: 7, tier: 3, culture: 0 }, w, d, storeys: 1 } }
    pub fn far(&mut self, _: [i32; 3], _: [i32; 3], _: f32, _: Id, _: Id, _: bool) {}
    pub fn burns(&mut self, _: [i32; 3], _: [i32; 3], _: f32, _: Id, _: Id, _: bool) {}
'''
kit=head+'\n'.join(x[1] for x in out)+'\n}\n'+free
P=open(C+'/world/props.rs').read()
rows=re.findall(r'^    ([A-Z][A-Z0-9_]*) "([^"]*)" .*?, (true|false) (true|false) \[([\d.]+) ([\d.]+) ([\d.]+)\]',P,flags=re.M)
what=re.findall(r'^    [A-Z][A-Z0-9_]* "[^"]*" (.*?), (?:true|false) (?:true|false) \[[\d.]+ [\d.]+ [\d.]+\]',P,flags=re.M); assert len(what)==len(rows)
use='pub enum Use { Sit(f32), Sleep(f32), Light, Warm(u8), No }'
props='''use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)] pub struct Prop { pub id: u32, pub kind: u16, pub pos: [f32; 3], pub yaw: f32, pub culture: u8, pub tier: u8, pub seed: u32, pub fill: f32, pub owner: u32 }
impl Prop { pub fn def(&self) -> &'static Def { &DEFS[self.kind as usize] } }
#[derive(Clone, Copy, Debug, PartialEq)] USE_IS_HERE pub struct Def { pub name: &'static str, pub what: Use, pub solid: bool, pub size: [f32; 3] }
'''+f'pub static DEFS: [Def; {len(rows)}] = ['+', '.join(f'Def {{ name: "{r[1]}", what: {'Use::'+(what[i] if what[i].startswith(('Sit(','Sleep(')) else 'No')}, solid: {r[3]}, size: [{float(r[4])}, {float(r[5])}, {float(r[6])}] }}' for i,r in enumerate(rows))+'];\npub mod p { '+' '.join(f'pub const {r[0]}: u16 = {i};' for i,r in enumerate(rows))+' }\n'
save(L+'/lib.rs',f'''#![allow(warnings)]
#[path = "{C}/color.rs"] pub mod color;
#[path = "{C}/noise.rs"] pub mod noise;
#[path = "{C}/rng.rs"] pub mod rng;
pub mod world;
pub mod civ;
pub mod see;
pub mod life {{ pub mod space; }}
''')
save(L+'/world/mod.rs','pub mod tex;\npub mod block;\npub mod props;\n')
for q in ('tex','tex.rs','block.rs'):
    if not os.path.lexists(L+'/world/'+q): os.symlink(C+'/world/'+q,L+'/world/'+q)
save(L+'/world/props.rs',props.replace('USE_IS_HERE',use))
# ---- where one can stand, and what is done to every drawing once it is drawn
sp=open(C+'/life/space.rs').read()
sp=sp[:sp.index('const SUNK: u8')]; sp=sp[:sp.rindex('\n/// ')+1]
sp=re.sub(r'use crate::world::chunk::[^\n]*\n','',sp)
i=sp.index('pub struct Spans {'); j=sp.index('/// Box around a piece of furniture as it stands.'); sp=sp[:i]+sp[j:]
i=sp.index('impl Spans {'); j=sp.index('/// Every surface in a shaft one cell wide'); sp=sp[:i]+sp[j:]
full=open(C+'/life/space.rs').read(); i=full.index('pub fn stoop('); sp+='const HEIGHT: i32 = 256;\n'+full[i:full.index('\n}\n',i)+3]
save(L+'/life/space.rs',sp)
save(L+'/civ/mod.rs',f'#[path = "{C}/civ/canvas.rs"] pub mod canvas;\n#[path = "{C}/civ/mover.rs"] pub mod mover;\npub mod own;\n')
save(L+'/civ/own/mod.rs','pub mod kit;\npub mod mill;\npub mod great;\n'); save(L+'/civ/own/kit.rs',kit); save(L+'/civ/own/mill.rs',mill)
for x in ('great.rs','great'):
    if not os.path.lexists(L+'/civ/own/'+x): os.symlink(C+'/civ/own/'+x,L+'/civ/own/'+x)
save(S+'/house/lab4/Cargo.toml','''[package]
name = "hull"
version = "0.1.0"
edition = "2021"
[dependencies]
bloom_mill = { path = "../lab2" }
glam = { version = "0.30", features = ["serde"] }
serde = { version = "1", features = ["derive"] }
rustc-hash = "2"
[profile.quick]
inherits = "dev"
opt-level = 2
debug = false
incremental = true
codegen-units = 16
[workspace]
''')
print(len(out),'of the kit:',' '.join(sorted(x[0] for x in out)))
mv=open(C+'/civ/mover.rs').read(); a=mv.index('/// How a part moves.'); b=mv.index('\n}\n',mv.index('impl Mover {'))+3
jo=mv.index('fn joined('); jo=mv[jo:mv.index('\n}\n',jo)+3]
save(L+'/civ/mover.rs',jo+'use crate::civ::canvas::KEEP; use crate::world::block::*; use crate::world::props::Prop; use glam::{Quat, Vec3}; use rustc_hash::FxHashMap; use std::f32::consts::TAU;\n'+re.sub(r'\n    ///[^\n]*','',re.sub(r'\n    pub fn (?!pose|solids)\w+.*?\n    \}\n','\n',mv[a:b],flags=re.S)))
lt=open(C+'/civ/face/letters.rs').read()
lt=lt[:lt.index('/// The same from top to bottom')]
save(L+'/civ/face.rs','pub mod letters {\n'+re.sub(r'^//!.*\n','',lt,flags=re.M).replace('use super::super::','use crate::civ::')+'\npub fn word(_: u16) -> Option<&\'static str> { None } }\n')
save(L+'/civ/mod.rs','#[path = "'+C+'/civ/canvas.rs"] pub mod canvas;\npub mod mover;\npub mod own;\npub mod face;\npub mod style { pub const METRO: u8 = 2; pub const KURO: u8 = 3; }\n'
 +'pub mod ways;\n'
 +'pub mod plan { use super::canvas::Canvas; pub struct Order { pub arch: u16, pub culture: u8, pub tier: u8, pub seed: u64, pub attached: [bool; 4], pub w: i32, pub d: i32, pub look: u8, pub wear: u8, pub fit: Option<()> } '
 +'pub struct Plan { pub c: Canvas } pub fn build(o: &Order) -> Plan { let mut r = crate::rng::Rng::new(5); let mut k = super::own::kit::Work::new(92, 92, &mut r); super::own::great::draw(&mut k, if o.arch == 323 { 2 } else { 3 }); Plan { c: k.c } } }\n')
import glob
G=L+'/civ/own/great'
for q in (G,G+'.rs'):
    if os.path.islink(q): os.remove(q)
os.makedirs(G,exist_ok=True)
NEW=C+'/civ/own'
def link(a,b):
    if os.path.lexists(b):
        if os.path.islink(b) and os.readlink(b)==a: return
        os.remove(b)
    os.symlink(a,b)
link(NEW+'/great.rs' if os.path.exists(NEW+'/great.rs') else C+'/civ/own/great.rs',G+'.rs')
for f in glob.glob(C+'/civ/own/great/*'): link(f,G+'/'+os.path.basename(f))
for f in glob.glob(NEW+'/great/*'):
    if not f.endswith('kinds.rs'): link(f,G+'/'+os.path.basename(f))
if os.path.islink(G+'/kinds.rs'): os.remove(G+'/kinds.rs')
save(G+'/kinds.rs','pub const GREAT_WORKS: u16 = 323; pub const GREAT_YARD: u16 = 324;\npub fn is_great(a: u16) -> bool { a > 322 }\n')

wy=open(C+'/civ/ways.rs').read()
wy=wy[:wy.index('#[cfg(test)]\nmod tests {')].replace('#[cfg(test)]','').replace('pub(super) struct Walk','pub struct Walk').replace('pub(super) fn','pub fn').replace('\nfn tidy(','\npub fn tidy(')
save(L+'/civ/ways.rs',wy)
