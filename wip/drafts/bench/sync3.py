# everything of mine that is new beside the four, into my copy: the heron's mends and its test, the rhythm, two things on the cloth, the page
import re
B='/tmp/claude-0/s/988394540130/scratchpad/mill/bench/'; C='/tmp/claude-0/s/988394540130/scratchpad/copy/bench/'; M=C+'rust/crates/bloom_mill/src/'
s=open(B+'next/station/husk_score.rs').read()
if 'pub fn everybody' not in open(M+'check.rs').read():
    a=s.index("    /// With everybody there might be, in both houses, at every moment: some minutes.\n"); e=s.index("\n    }\n",a)+7
    s=s[:a]+s[e:]
assert 'goes_wrong' not in s
open(M+'station/husk_score.rs','w').write(s)
for x in ('husk','husk_lines'): open(M+'station/'+x+'.rs','w').write(open(B+'next/station/'+x+'.rs').read())
p=open(M+'phrases.rs').read(); n=open(B+'next/phrases.rs').read()
if 'pub fn rhythm' not in p:
    a=n.index("/// How somebody keeps time who does the same thing"); e=n.index("impl Score {",a)
    p=p.replace("impl Score {",n[a:e]+"impl Score {",1); open(M+'phrases.rs','w').write(p)
c=open(M+'station/cradle.rs').read(); n=open(B+'next/station/cradle.rs').read()
for k in ("brolly","backbone"):
    r=re.search(r'(        // \([^\n]*\)\n)        "%s" => l\([^\n]*\n'%k,n); assert r,k
    q=re.findall(r'(?:        // \([^\n]*\)\n)?        "%s" => l\([^\n]*\n'%k,c)
    if len(q)!=1: print("no row of its own yet:",k); continue
    old=re.search(r'        "%s" => l\([^\n]*\n'%k,c)[0]
    if r[0] not in c: c=c.replace(old,r[0],1)
open(M+'station/cradle.rs','w').write(c)
j=open(M+'station/mod.rs').read()
if 'pub tune: [(f32, i8); 8]' not in j:
    n=open(B+'next/station/mod.rs').read(); i=n.index('    /// the eight notes that belong to whoever is in it'); e=n.index('\n}',i)
    a='    pub word: [u8; 20],\n}\nimpl Job {'; assert j.count(a)==1
    j=j.replace(a,'    pub word: [u8; 20],\n'+n[i:e]+'\n}\nimpl Job {'); open(M+'station/mod.rs','w').write(j)
d=open(B+'docs/what-she-was.md').read(); open(C+'docs/systems/what-she-was.md','w').write(d)
print('synced')
