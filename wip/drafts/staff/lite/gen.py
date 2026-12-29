#!/usr/bin/env python3
# The kit and my riders alone, out of the sources in $SRC (rust/crates/bloom_mill): what there is besides them is left out, so that it builds in a minute.
import re,os,sys
SRC=sys.argv[1]; OUT='/tmp/claude-0/s/988394540130/scratchpad/mill/staff/lite/src/'
MODS='peel gears plinth lay arm bale body check dice doll draw flow fly hall heard kit line paint phrases pulse rig score shapes squash stuff track'.split()
KEEP='cup plain robin porter_idle copyist copyist_score another dock hanger idle throat foundry tower_kit cradle cradle_asks picker two points'.split()
KEEP+=[f[:-3] for f in os.listdir(SRC+'/src/station') if re.match(r'(matron|tuner|tailor|tapper|underfoot|foreman)[a-z_]*\.rs$',f)]
def wr(p,s):
    if not os.path.exists(p) or open(p).read()!=s: open(p,'w').write(s)
have_mod=lambda m: os.path.exists(f'{SRC}/src/{m}.rs')
wr(OUT+'lib.rs','#![allow(clippy::all, dead_code, unused)]\n'+''.join(f'#[path = "{SRC}/src/{m}.rs"]\npub mod {m};\n' for m in MODS if have_mod(m))+'pub mod station;\n')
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
wr(OUT+'station/mod.rs',s)
t=open(SRC+'/examples/mill.rs').read()
t=re.sub(r'^fn main\(\)','pub fn main()',t,flags=re.M); t=re.sub(r'^//!','//',t,flags=re.M)
for a,b in [('station::customer_hands::size(i as u8 + 1) != station::customer_hands::Size::Small','i > 99'),('station::customer_hands::begins_at(k)','{ let _ = k; 0.0f32 }'),('station::pickup::lies(&st.spec, *k, *n)','{ let _ = (k, n); Affine3A::IDENTITY }')]: t=t.replace(a,b)
wr(OUT+'tool.rs',t)
wr(OUT+'main.rs','''#![allow(dead_code, unused)]
// My riders by themselves, with the picture tool: a small thing to build.
pub use bloom_mill::*;
mod tool;
fn main() {
    tool::main()
}
''')
