import sys,re
src,dst=sys.argv[1:3]
V={'head':'Head','victim':'Victim','watcher':'Watcher','staff':'Staff','second':'Second'}
out=[]; n=0
for l in open(src):
    l=l.rstrip('\n')
    if not l.strip() or l.startswith('#'): continue
    w,a,t,x=l.split(' ',3)
    assert len(x)<=125,(len(x),x)
    assert 'machine' not in x.lower(),x
    x=x.replace('"','\\"')
    out.append(f'    Line {{ who: Voice::{V[w]}, about: "{a}", temper: Temper::{t.capitalize()}, text: "{x}" }},'); n+=1
s=open(dst).read()
i=s.index('pub const LINES: &[Line] = &['); j=s.index('];',i)+2
s=s[:i]+'pub const LINES: &[Line] = &[\n'+'\n'.join(out)+'\n];'+s[j:]
open(dst,'w').write(s); print(n,'lines')
