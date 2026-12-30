import re
R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
t=open(R+'plinth.rs').read()
for m in 'tower stand old hat two points regulator'.split():
    n=len(re.findall(r'^    "%s" .*?;\n'%m,t,flags=re.M)); assert n==1,(m,n); t=re.sub(r'^    "%s" .*?;\n'%m,'',t,flags=re.M)
t=t.replace('    // ---- the great ones\n','    // ---- the one in the cabin over the middle of the hall\n')
open(R+'plinth.rs','w').write(t); print(t[t.index('plinths! {'):][-900:])
t=open(R+'ways.rs').read(); i=t.index('    fn net() -> Net {'); print(t[i:i+160])
t=t[:i]+t[i:].replace('let n = |i: u8| End::Node(i);','let n = |i: crate::flow::Nd| End::Node(i);',1); open(R+'ways.rs','w').write(t)
t=open(R+'toy.rs').read(); a='place: o.place, kind: o.kind, ..Job::default() };'; assert t.count(a)==1
t=t.replace(a,'place: o.place, kind: o.kind, beat: self.w.flow.pulse.last(self.w.flow.now).0 as u32, ..Job::default() };'); open(R+'toy.rs','w').write(t)
P='/tmp/claude-0/s/988394540130/scratchpad/house/gen/light.py'
t=open(P).read()
if 'plinth_lab' not in t:
    t=t.replace("""for m in low)+'\\npub mod station;""","""for m in low if m!='plinth')+f'\\n#[path = "{S}/house/plinth_lab.rs"]\\npub mod plinth;'+'\\npub mod station;"""); open(P,'w').write(t)
