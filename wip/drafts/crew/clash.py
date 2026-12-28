import re,glob,os
R='/home/user/RustandBloom/rust/crates/bloom_core/src/'
N='/tmp/claude-0/s/988394540130/scratchpad/mill/crew/new/'
mine={}
def methods(t):
    out=[]
    for m in re.finditer(r'^impl(?:<[^>]*>)? (Society|Stage|Parley|Mill|Mills|It|Cargo) \{',t,re.M):
        i=m.end(); d=1; j=i
        while d and j<len(t):
            if t[j]=='{': d+=1
            elif t[j]=='}': d-=1
            j+=1
        for f in re.finditer(r'^    (?:pub(?:\([^)]*\))? )?fn (\w+)',t[i:j],re.M): out.append((m.group(1),f.group(1)))
    return out
F=('ask.rs','crew.rs','desk.rs','shop.rs','talk.rs','victims.rs','loose.rs')
for f in F:
    for k in methods(open(N+f).read()): mine.setdefault(k,[]).append(f)
other={}
fl=glob.glob('/tmp/claude-0/s/988394540130/scratchpad/mill/flow/core/*.rs')
for p in glob.glob(R+'**/*.rs',recursive=True)+[x for x in fl if not x.endswith('scrap.base.rs')]:
    if '/life/mill/' in p and os.path.basename(p) in F: continue
    if '/life/mill/' in p and any(x.endswith('/'+os.path.basename(p)) for x in fl): continue
    for k in methods(open(p,encoding='utf-8').read()): other.setdefault(k,[]).append(p.replace(R,''))
bad=0
for k in mine:
    if k in other: print(k,mine[k],other[k]); bad=1
    if len(mine[k])>1: print('twice',k,mine[k]); bad=1
print('clashes' if bad else 'no name is taken')
