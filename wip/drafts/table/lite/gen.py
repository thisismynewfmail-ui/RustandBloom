#!/usr/bin/env python3
# The kit and my machines alone, out of the sources in $SRC (rust/crates/bloom_mill): what there is besides them is left out, so that it builds in a minute.
import re,os,sys
SRC=sys.argv[1]; OUT='/tmp/claude-0/s/988394540130/scratchpad/mill/table/lite/src/'
MODS='arm bale body check dice doll draw flow fly gears hall heard kit line paint peel phrases pulse rig score shapes squash stuff track'.split()
KEEP='porter_idle copyist copyist_score another dock hanger idle throat cradle cradle_asks clasp clasp_score usher crossing fitting round'.split()
def wr(p,s):
    if not os.path.exists(p) or open(p).read()!=s: open(p,'w').write(s)
wr(OUT+'lib.rs','#![allow(clippy::all)]\n'+''.join(f'#[path = "{SRC}/src/{m}.rs"]\npub mod {m};\n' for m in MODS)+'pub mod station;\n')
s=open(SRC+'/src/station/mod.rs').read()
def mod(m):
    n=m[2]
    return f'#[path = "{SRC}/src/station/{n}.rs"]\npub mod {n};\n' if n in KEEP else ''
s=re.sub(r'^(pub mod|mod) ([a-z_]+);\n',mod,s,flags=re.M)
s=s.replace(SRC+'/src/station/throat.rs',OUT+'station/throat.rs')
wr(OUT+'station/throat.rs',re.sub(r'^\s*"(lamp|bell)" => head_[a-z]+::face\(now\),\n','',open(SRC+'/src/station/throat.rs').read(),flags=re.M).replace('head_lamp::LINES.iter().chain(head_signal::LINES)','copyist::LINES'))
have=set(re.findall(r'^pub mod ([a-z_]+);',s,flags=re.M))
s=re.sub(r'\b([a-z_]+)::(MAKE|LANTERN|DOORWARD|NIGHTWATCH|JOURNEYMAN|WIRELESS),',lambda m: m[0] if m[1] in have else '',s)
s=re.sub(r'^\s*\("[a-z_]+", ([a-z_]+)::LINES\),\n',lambda m: m[0] if m[1] in have else '',s,flags=re.M)
s=re.sub(r'^\s*"[a-z_]+" => Some\(([a-z_]+)::place\(s, n\)\),\n',lambda m: m[0] if m[1] in have else '',s,flags=re.M)
s=s.replace('.or_else(|| crate::plinth::ALL.iter().find(|m| m.id == id))','')
assert 'plinth::' not in s.replace('[`crate::plinth`]','')
wr(OUT+'station/mod.rs',s)
t=open(SRC+'/examples/mill.rs').read()
for a,b in [(r'station::by_id\(words\[1\]\)','crate::mine(words[1])'),(r'station::ALL\.iter\(\)','crate::ALL.iter().copied()'),(r'for m in station::ALL','for m in crate::ALL'),(r'\bcradle::GATE','bloom_mill::station::cradle::GATE')]: t=re.sub(a,b,t)
t=re.sub(r'^fn main\(\)','pub fn main()',t,flags=re.M); t=re.sub(r'^//!','//',t,flags=re.M)
for a,b in [('station::customer_hands::size(i as u8 + 1) != station::customer_hands::Size::Small','i > 99'),('station::customer_hands::begins_at(k)','{ let _ = k; 0.0f32 }'),('station::pickup::lies(&st.spec, *k, *n)','{ let _ = (k, n); Affine3A::IDENTITY }')]: t=t.replace(a,b)
wr(OUT+'tool.rs',t)
