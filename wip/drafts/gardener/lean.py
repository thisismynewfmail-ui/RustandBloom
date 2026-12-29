#!/usr/bin/env python3
# for quick building: everybody else's stations become one stick each in my copy (the tree is not touched); `full` puts them back
import os,re,sys,shutil
P='/tmp/claude-0/s/988394540130/scratchpad/mill/gardener/'
KEEP={'mod','vault','graft','rebuild','hopper','dock','robin','throat','plain','idle','cup','hanger','over','belt'}
D=P+'src/station/'
for f in sorted(os.listdir(D)):
    n=f[:-3]
    if n in KEEP or not f.endswith('.rs'): continue
    was=P+'.was/src/station/'+f
    if not os.path.exists(was): continue
    if 'full' in sys.argv: shutil.copy(was,D+f); continue
    s=open(was).read()
    out=['//! A stick, in place of somebody else\'s station.\nuse super::*;\n']
    for m in re.finditer(r'pub const (\w+): Make = Make \{.*?\n\};\n',s,re.S):
        t=m.group(0)
        t=re.sub(r'options: .*?\n(\s*build)',r'options: &[],\n\1',t,flags=re.S)
        t=re.sub(r'\bbuild(: [\w:]+)?,','build: stick,',t); t=re.sub(r'\bhabit(: [\w:]+)?,','habit: rests,',t); t=re.sub(r'\bscore(: [\w:]+)?,','score: nothing,',t)
        out.append(t)
    out.append('pub const LINES: &[Line] = &[];\n')
    out.append('fn stick(k: &mut Bench, _: &Spec) { k.stand([0.0; 3], [0.3, 1.0, 0.3], crate::stuff::IRON); }\nfn rests(_: &Rig, _: &Spec, _: &mut Pose, _: &Now) {}\nfn nothing(rig: &Rig, _: &Spec, j: &Job) -> Score { let mut s = Score::new(rig, j.seed); s.end(3.0); s.done() }\n')
    if re.search(r'pub fn place\(',s): out.append('pub fn place(_: &Spec, _: u16) -> glam::Affine3A { glam::Affine3A::IDENTITY }\n')
    q=re.search(r'pub(?:\(super\))? fn face\((.*?)\)( -> [^{]*)\{',s)
    if q: out.append('pub(super) fn face('+re.sub(r'\b\w+: ','_: ',q.group(1))+')'+q.group(2).replace('Mask','crate::body::Mask')+'{ unimplemented!() }\n')
    open(D+f,'w').write('#![allow(dead_code, unused)]\n'+''.join(out) if False else ''.join(out))
