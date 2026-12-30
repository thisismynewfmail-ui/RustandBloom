#!/usr/bin/env python3
# The kit and my machines alone, out of the sources in $SRC (rust/crates/bloom_mill): what there is besides them is left out, so that it builds in a minute.
import re,os,sys
SRC=sys.argv[1]; OUT='/tmp/claude-0/s/988394540130/scratchpad/proving/lite/src/'
MODS='arm bale body check dice doll draw flow fly gears hall heard kit line paint peel phrases pulse rig score shapes squash stuff track'.split()
KEEP='copyist copyist_score porter_hands porter_idle dock hanger idle throat cradle cradle_asks pickup proof proof_score graver graver_score graver_letters parlour parlour_score fixture customer customer_hands proof_tests'.split()
def wr(p,s):
    if not os.path.exists(p) or open(p).read()!=s: open(p,'w').write(s)
have_file=lambda m: os.path.exists(f'{SRC}/src/station/{m}.rs')
wr(OUT+'lib.rs','#![allow(clippy::all)]\n'+''.join(f'#[path = "{SRC}/src/{m}.rs"]\npub mod {m};\n' for m in MODS)+'pub mod station;\n')
s=open(SRC+'/src/station/mod.rs').read()
def mod(m):
    n=m[2]
    return f'#[path = "{SRC}/src/station/{n}.rs"]\npub mod {n};\n' if n in KEEP and have_file(n) else ''
s=re.sub(r'^(pub mod|mod) ([a-z_]+);\n',mod,s,flags=re.M)
s=s.replace(SRC+'/src/station/throat.rs',OUT+'station/throat.rs')
wr(OUT+'station/throat.rs',re.sub(r'^\s*"(lamp|bell)" => head_[a-z]+::face\(now\),\n','',re.sub(r'#\[cfg\(test\)\]\nmod tests \{.*\Z','',open(SRC+'/src/station/throat.rs').read(),flags=re.S),flags=re.M))
have=set(re.findall(r'^pub mod ([a-z_]+);',s,flags=re.M))
s=re.sub(r'\b([a-z_]+)::(MAKE|DOORWARD|NIGHTWATCH|JOURNEYMAN|WIRELESS|LANTERN),',lambda m: m[0] if m[1] in have else '',s)
s=re.sub(r'^\s*\("[a-z_]+", ([a-z_]+)::([A-Z_]+)\),\n',lambda m: m[0] if m[1] in have else '',s,flags=re.M)
s=re.sub(r'^\s*"[a-z_]+" => Some\(([a-z_]+)::place\(s, n\)\),\n',lambda m: m[0] if m[1] in have else '',s,flags=re.M)
s=s.replace('.or_else(|| crate::plinth::ALL.iter().find(|m| m.id == id))','')
# (my tests are asked by the tool itself: one build does for both)
t=open(SRC+'/src/station/proof_tests.rs').read()
names=re.findall(r'#\[test\]\nfn ([a-z_]+)\(\)',t)
t=re.sub(r'#\[test\]\nfn ','pub fn ',t)+'pub const EACH: &[(&str, fn())] = &['+', '.join(f'("{n}", {n})' for n in names)+'];\n'
wr(OUT+'station/proof_tests.rs',t)
s=s.replace('#[cfg(test)]\n#[path = "'+SRC+'/src/station/proof_tests.rs"]\npub mod proof_tests;','pub mod proof_tests;')
assert 'pub mod proof_tests;' in s and '#[cfg(test)]\npub mod proof_tests' not in s
wr(OUT+'station/mod.rs',s)
t=open(SRC+'/examples/mill.rs').read()
t=re.sub(r'^fn main\(\)','pub fn main()',t,flags=re.M); t=re.sub(r'^//!','//',t,flags=re.M)
wr(OUT+'tool.rs',t)
