# the light lab: the real files of the clockwork by their path, and a station module made out of the real one's types and what every machine was seen to do
import re,collections,os
def save(p,x):
    if not os.path.exists(p) or open(p).read()!=x: open(p,'w').write(x)
S='/tmp/claude-0/s/988394540130/scratchpad'; M=os.environ.get('M',S+'/copy/order/rust/crates/bloom_mill/src'); L=S+'/order/lab/src'
t=open(M+'/station/mod.rs').read()
keep={'plain','dock','over','hanger','cup','robin'}
def sub(m): return f'#[path = "{M}/station/{m[1]}.rs"]\npub mod {m[1]};' if m[1] in keep else ''
t=re.sub(r'^pub mod (\w+);$',sub,t,flags=re.M)
a=t.index('pub const ALL: &[Make] = &['); b=t.index('];',a)+2
rec=collections.OrderedDict()
F={'body':0,'trunk':1,'bare':2,'torso':3,'head':4}
for l in open(S+'/house/rec.txt'):
    p=l.split(); 
    if len(p)<5: continue
    d=[x.split(':',1) for x in p[5].split('/')] if len(p)>5 else []
    rec.setdefault(p[0],collections.OrderedDict()).setdefault(p[1],[]).append((int(p[2]),F[p[3]],float(p[4]),d))
def deed(x):
    m=re.match(r'(\w+)(?:\((.*)\))?$',x); n,g=m[1],m[2]
    if g is None: return f'D::{n}'
    v=[]
    for q in g.split(','):
        v.append('Part::'+q if q in('Head','Torso','ArmL','ArmR','LegL','LegR') else q)
    return f'D::{n}({", ".join(v)})'
SOCK={}; ROOM={}
for l in open(S+'/house/socks.txt'):
    m=re.match(r'(\w+) (\d) room \[(.*?)\]: (.*)$',l.strip())
    if m and m[2]=='0': ROOM[m[1]]=m[3]; SOCK[m[1]]=[(q.split(' ')[0],q.split(' ')[1]) for q in m[4].split(' | ') if q]
TAKES={}
for m in rec:
    p=M+'/station/'+m+'.rs'
    if not os.path.exists(p): continue
    x=open(p).read(); loc=dict(re.findall(r'^(?:pub )?const (\w+): u8 = ([^;]*takes::[^;]*);',x,flags=re.M))
    for k,e in re.findall(r'Choice \{ id: "(\w+)".*?takes: ([^}]*?),? \}',x,flags=re.S): TAKES[(m,k)]=re.sub(r'\b('+'|'.join(loc)+r')\b',lambda q:'('+loc[q[1]]+')',e) if loc else e
out=['pub const ALL: &[Make] = &[']; tab=['use super::*; use crate::score::Deed as D; use crate::body::Part;','type R = (u8, u8, f32, &\'static [(f32, D)]);']
for m,o in rec.items():
    ch=', '.join(f'Choice {{ id: "{k}", name: "{k}", about: "", takes: {TAKES.get((m,k),"255")} }}' for k in o)
    N=m.upper(); tab.append(f'pub const {N}: &[&[R]] = &[')
    for k,l in o.items(): tab.append('  &['+', '.join(f'({h}, {f}, {s:.2f}, &[{", ".join(f"({float(a):.2f}, {deed(b)})" for a,b in d)}])' for h,f,s,d in l)+'],')
    tab.append('];')
    out.append(f'    Make {{ id: "{m}", name: "{m}", sort: Sort::Station, room: [{ROOM.get(m,"5.0, 5.0, 5.0")}], options: &[{ch}], build: |k: &mut Bench, s: &Spec| {{ k.cube([0.0, 0.5, 0.0], [0.4, 0.4, 0.4], crate::stuff::IRON); {" ".join(f"""k.socket("{a}", [{b}], [0.0, 0.0, 1.0]);""" for a,b in SOCK.get(m,[]))} }}, habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, plain::Door::Own), score: |r: &Rig, _: &Spec, j: &Job| recorded::plays(recorded::{N}, r, j), view: [0.0; 4] }},')
CR=open(M+'/station/cradle.rs').read()
cut=lambda a,b: CR[CR.index(a):CR.index(b,CR.index(a))+len(b)]
CRADLE='pub mod cradle {\n'+'\n'.join([cut('pub const BEAT: f32','\n}\n'),'pub const COMES: f32 = beats(8.0);\npub const GOES: f32 = beats(4.0);',cut('pub const WARES','];'),cut('pub fn kind_of','\n}\n'),cut('pub mod with','\n}\n')])+'\n}\n'
out.append('];\n'+CRADLE+'pub mod recorded;\npub mod hopper { pub fn sinks(place: u16, n: u16) -> u16 { if n > place { n - 1 } else { n } } }\npub mod vault { pub const BY_THE_RING: u8 = 255; pub fn racks(s: &super::Spec) -> Vec<glam::Vec3> { vec![glam::Vec3::ZERO; 2 * ((s.long.max(2.3) / 2.3).round() as usize).clamp(1, 8)] } }')
tab.append('''pub fn plays(t: &[&[R]], r: &Rig, j: &Job) -> Score {
    let mut s = Score::new(r, j.seed);
    let head = j.has & 1 == 1; let limbs = j.has & 0b111100 != 0; let torso = j.has & 2 != 0;
    let form = if head && !torso { 4 } else if head && limbs { 0 } else if head { 2 } else if limbs { 1 } else { 3 };
    let v = t[j.option as usize];
    let mut q: Vec<&R> = v.iter().filter(|x| x.0 == 0 && x.1 == form).collect();
    if q.is_empty() { q = v.iter().filter(|x| x.0 == 0).collect(); }
    let x = q[(j.seed >> 11) as usize % q.len()];
    let mut off = 0;
    for (t, d) in x.3 {
        // (only those limbs come off that are there)
        if let D::Off(p, _) = d { if j.has & p.bit() == 0 { continue; } off += 1; }
        s.deed(*t, *d);
    }
    let _ = off;
    s.end(x.2);
    s.done()
}''')
t=t[:a]+'\n'.join(out)+t[b:]
t=re.sub(r'pub const SAID: &\[\(&str, &\[Line\]\)\] = &\[.*?\n\];','pub const SAID: &[(&str, &[Line])] = &[];',t,flags=re.S)
t=re.sub(r'    match id \{\n        "headline".*?\n    \}\n','    None\n',t,flags=re.S)
T=t
B=S+'/order/lab/base/src'
os.makedirs(B+'/station',exist_ok=True); save(B+'/station.rs',T); save(B+'/station/recorded.rs','\n'.join(tab)); save(B+'/flow.rs','pub type Ms = u64;\n')
low='dice stuff paint kit rig body score shapes arm phrases track peel pulse plinth'.split(); up='flow gears plan plan_great plan_great_roads plan_great_ways works works_great orders toy toy_great lay line lights'.split()
save(B+'/lib.rs','#![allow(warnings)]\n'+'\n'.join(f'#[path = "{M}/{m}.rs"]\npub mod {m};' for m in low if m!='plinth')+f'\n#[path = "{S}/house/plinth_lab.rs"]\npub mod plinth;'+'\npub mod station;\npub mod flow;\n')
save(L+'/lib.rs','#![allow(warnings)]\npub use base::{'+', '.join(low+['station'])+'};\n'+'\n'.join(f'#[path = "{M}/{m}.rs"]\npub mod {m};' for m in up)+'\n')
