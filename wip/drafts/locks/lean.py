#!/usr/bin/env python3
# a small copy of the crate for quick building: my own stations as they are in my copy, everybody else's a stick each
import os,re,sys,shutil,filecmp
S='/tmp/claude-0/s/988394540130/scratchpad'
C=S+'/copy/locks/rust/crates/bloom_mill/'; L=S+'/mill/locks/lean/'
KEEP={'mod','rattle','rattle_plate','locks','broker','throat','idle','dock','robin','plain','over','hanger','picker','cup','belt'}|set(sys.argv[1:])
def put(path,text):
    os.makedirs(os.path.dirname(path),exist_ok=True)
    if os.path.exists(path) and open(path).read()==text: return
    open(path,'w').write(text)
want=set()
for base,_,fs in os.walk(C):
    if '/target' in base: continue
    for f in fs:
        if not f.endswith('.rs'): continue
        src=os.path.join(base,f); rel=os.path.relpath(src,C)
        if rel.startswith('examples/') and f!='mill.rs': continue
        if rel.startswith('tests/'): continue
        want.add(rel)
        s=open(src).read(); n=f[:-3]
        if rel.startswith('src/station/') and n not in KEEP:
            out=['//! A stick, in place of somebody else\'s station.\n#![allow(dead_code, unused)]\nuse super::*;\n']
            for m in re.finditer(r'pub const (\w+): Make = Make \{.*?\n\};\n',s,re.S):
                t=m.group(0)
                t=re.sub(r'options: .*?\n(\s*build)',r'options: &[],\n\1',t,flags=re.S)
                t=re.sub(r'\bbuild(: [\w:]+)?,','build: stick,',t); t=re.sub(r'\bhabit(: [\w:]+)?,','habit: rests,',t); t=re.sub(r'\bscore(: [\w:]+)?,','score: nothing,',t)
                out.append(t)
            out.append('pub const LINES: &[Line] = &[];\n')
            out.append('fn stick(k: &mut Bench, _: &Spec) { k.stand([0.0; 3], [0.3, 1.0, 0.3], crate::stuff::IRON); }\nfn rests(_: &Rig, _: &Spec, _: &mut Pose, _: &Now) {}\nfn nothing(rig: &Rig, _: &Spec, j: &Job) -> Score { let mut s = Score::new(rig, j.seed); s.end(3.0); s.done() }\n')
            if re.search(r'pub fn place\(',s): out.append('pub fn place(_: &Spec, _: u16) -> glam::Affine3A { glam::Affine3A::IDENTITY }\n')
            q=re.search(r'pub(?:\(super\))? fn face\((.*?)\)( -> [^{]*)\{',s)
            if q: out.append('pub(super) fn face('+re.sub(r'\b\w+: ','_: ',q.group(1))+')'+q.group(2).replace('-> Mask','-> crate::body::Mask')+'{ unimplemented!() }\n')
            s=''.join(out)
            extra=L+'extra/'+n+'.rs'
            if os.path.exists(extra): s+=open(extra).read()
        if rel=='src/station/mod.rs': pass
        if rel=='examples/mill.rs': s=s.replace('unwrap_or_else(|| Figure::new(1.7));\n            figure.has','unwrap_or_else(|| Figure::new(n("tall", 1.7)));\n            figure.has')
        if rel=='examples/mill.rs':
            q='{ *q = station::Thing::common(w); }'
            assert q in s
            s=s.replace(q,"""{ *q = { let (n0, s0) = w.split_once('@').unwrap_or((w, "")); let mut t = station::Thing::common(n0); let v: Vec<f32> = s0.split('x').filter_map(|v| v.parse().ok()).collect(); if v.len() == 3 { t.size = [v[0], v[1], v[2]]; } t }; }""")
        put(L+rel,s)
for base,_,fs in os.walk(L):
    if '/target' in base or '/extra' in base: continue
    for f in fs:
        if f not in('times.rs','whereis.rs','wide.rs') and f.endswith('.rs') and os.path.relpath(os.path.join(base,f),L) not in want: os.remove(os.path.join(base,f))
