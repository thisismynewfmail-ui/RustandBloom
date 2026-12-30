#!/usr/bin/env python3
# The kit and my machines alone: whatever stands in $OVER (the same folders as bloom_mill/src) goes before what stands in $SRC. What there is besides them is left out, so that it builds in a minute.
import re,os,sys
SRC=sys.argv[1]; OVER=sys.argv[2] if len(sys.argv)>2 else ''; OUT='/tmp/claude-0/s/988394540130/scratchpad/mill/bench/lite/src/'
MODS='coarse arm bale body check dice doll draw flow fly hall heard kit line paint phrases peel pulse rig score shapes squash stuff track'.split()
KEEP='copyist copyist_score another dock hanger idle throat porter_idle cradle cradle_asks husk husk_score husk_lines last last_score last_lines last_plate rasp rasp_score rasp_lines harp harp_score harp_lines saddler saddler_score saddler_lines clasp clasp_score fixture fixture_says'.split()
def src(p):
    for r in ([OVER] if OVER else [])+[SRC+'/src']:
        if os.path.exists(r+'/'+p): return r+'/'+p
    return None
def wr(p,s):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    if not os.path.exists(p) or open(p).read()!=s: open(p,'w').write(s)
wr(OUT+'lib.rs','#![allow(clippy::all)]\n'+''.join(f'#[path = "{src(m+".rs")}"]\npub mod {m};\n' for m in MODS if src(m+'.rs'))+'pub mod station;\n')
# (a stub of the clockwork: two types of it are all that is asked for here)
f=open(src('flow.rs')).read()
if 'crate::gears' in f:
    ms=re.search(r'^pub type Ms.*?;$',f,flags=re.M)[0]; k=re.search(r'^(?:#\[[^\n]*\]\n)*pub enum Kind \{.*?^\}',f,flags=re.M|re.S)
    k=k[0] if k else re.search(r'^(?:#\[[^\n]*\]\n)*pub enum Kind \{[^\n]*\}',f,flags=re.M)[0]
    wr(OUT+'flow.rs',ms+'\n'+k+'\n')
    l=open(OUT+'lib.rs').read(); l=l.replace('#[path = "'+src('flow.rs')+'"]\n',''); wr(OUT+'lib.rs',l)
s=open(src('station/mod.rs')).read()
have=[k for k in KEEP if src(f'station/{k}.rs')]
def mod(m):
    n=m[2]
    return f'#[path = "{src("station/"+n+".rs")}"]\npub mod {n};\n' if n in have else ''
s=re.sub(r'^(pub mod|mod) ([a-z_]+);\n',mod,s,flags=re.M)
got=set(re.findall(r'^pub mod ([a-z_]+);',s,flags=re.M))
# (what is not in the table there yet is put into it here)
mine=[m for m in 'husk last rasp harp saddler'.split() if m in have and m not in got]
extra=[m for m in have if m not in got and m not in ('another','clasp','clasp_score')]
s=s.replace('/// So small is a part that is not there just now.',''.join(f'#[path = "{src("station/"+n+".rs")}"]\npub mod {n};\n' for n in extra)+'/// So small is a part that is not there just now.')
throat=src('station/throat.rs')
s=s.replace(f'"{throat}"','"'+OUT+'station/throat.rs"')
def cut_tests(q):
    i=q.rfind('#[cfg(test)]'); return q[:i] if i>0 else q
wr(OUT+'station/throat.rs',cut_tests(re.sub(r'^\s*"(lamp|bell)" => head_[a-z]+::face\(now\),\n','',open(throat).read(),flags=re.M)))
got=set(re.findall(r'^pub mod ([a-z_]+);',s,flags=re.M))
s=re.sub(r'\b([a-z_]+)::[A-Z_]+,',lambda m: m[0] if m[1] in got else '',s)
s=re.sub(r'^\s*\("[a-z_]+", ([a-z_]+)::LINES\),\n',lambda m: m[0] if m[1] in got else '',s,flags=re.M)
s=re.sub(r'^\s*"[a-z_]+" => Some\(([a-z_]+)::place\(s, n\)\),\n',lambda m: m[0] if m[1] in got else '',s,flags=re.M)
if mine:
    s=s.replace('pub const ALL: &[Make] = &[','pub const ALL: &[Make] = &[\n    '+' '.join(f'{m}::MAKE,' for m in mine))
    s=s.replace('pub const SAID: &[(&str, &[Line])] = &[','pub const SAID: &[(&str, &[Line])] = &[\n'+''.join(f'    ("{m}", {m}::LINES),\n' for m in mine))
s=re.sub(r'crate::plinth::[a-z_]+\((?:[^()]|\([^()]*\))*\)','None',s)
s=s.replace('.or_else(|| crate::plinth::ALL.iter().find(|m| m.id == id))','')
wr(OUT+'station/mod.rs',s)
over=os.path.join(OVER,'../examples/mill.rs') if OVER else ''
t=open(over if over and os.path.exists(over) else SRC+'/examples/mill.rs').read()
t=re.sub(r'^fn main\(\)','pub fn main()',t,flags=re.M); t=re.sub(r'^//!','//',t,flags=re.M)
t=re.sub(r'^ *for \(n, k\) in &st\.shelf .*\n','',t,flags=re.M)
t=re.sub(r'let shelf: Vec<\(u16, u8\)> = if .*?;\n','let shelf: Vec<(u16, u8)> = vec![];\n',t)
t=re.sub(r'\.filter\(\|_\| station::customer_hands::size\(.*?Size::Small\)','',t)
t=t.replace('Vec3::Y * station::customer_hands::begins_at(k)','Vec3::ZERO')
wr(OUT+'tool.rs',t)
