# out of the table of the design: the ways as text for plan_great_ways.rs
import json,re,math,collections,sys
D='/tmp/claude-0/s/988394540130/scratchpad/metro/design/'
T=json.load(open(D+'h_table.json')); M=T['Meridian']['ways']; K={w['id']:w for w in T['Kurogane']['ways']}; W={w['id']:w for w in M}
g=lambda x:(f'{x:.2f}'.rstrip('0').rstrip('.'))
two=lambda a,b:g(a) if abs(a-b)<.005 else f'{g(a)}|{g(b)}'
L=lambda q:sum(math.dist(a,b) for a,b in zip(q,q[1:]))
mm=lambda i:two(L(W[i]['points']),L(K[i]['points']))
done=set(); out=[]
def legs(w):
    p=w['points']; i=next((i for i,(x,y) in enumerate(zip(p,p[1:])) if abs(x[2]-y[2])>3 and math.dist(x[:2],y[:2])<.1),None)
    if i is None: return None
    return L(p[:i+1]),p[i+1][2]-p[i][2],L(p[i+1:])
def steep(w): return max([0]+[abs(a[2]-b[2]) for a,b in zip(w['points'],w['points'][1:]) if math.dist(a,b)>0 and abs(a[2]-b[2])/math.dist(a,b)>.5])
def chain(name,ids):
    s=W[ids[0]]['a']
    for i in ids: done.add(i); s+=f" -{mm(i)}- {W[i]['b']}"
    out.append((name,s))
def ring(name,start):
    v={w['a']:w for w in M if w['ring']==name}; ids=[]; n=start
    while v: w=v.pop(n); ids.append(w['id']); n=w['b']
    chain(name,ids)
for n,s in (('ring7','R7.a'),('square','R7.square'),('great','G.rise'),('small','S.rise'),('floor','F.drop'),('ring0','Q.over'),('river','broker@cup')): ring(n,s)
def sid(kind,car,v,pre='@'):
    l=[]
    for w in M:
        i=w['id']
        if i.startswith('in.') and i not in done and w['kind']==kind and w['car']==car and w['v']==v and not w['stroke'] and 'out.'+i[3:] in W:
            s=i[3:]; o=W['out.'+s]
            if w['a'] in('@'+s,'cup@'+s) and o['b'] in(s+'@',s+'@cup') and abs(steep(w))<1: l.append(f"{s} {mm(i)} {mm('out.'+s)}"); done.update((i,'out.'+s))
    return l
out.append(('SIDINGS frames .5',sid('Rail','frame',.5))); out.append(('SIDINGS tables .6',sid('Rail','cradle',.6))); out.append(('SPURS',sid('Cups','cups',.4)))
def dl(i):
    a,b=legs(W[i]),legs(K[i]); done.add(i)
    if a is None: return mm(i)
    return f"{two(a[0],b[0])}/{g(abs(a[1]))}/{two(a[2],b[2])}"
def drops(name,ids):
    s=W[ids[0]]['a']
    for i in ids: s+=f" -{dl(i)}- {W[i]['b']}"
    out.append((name,s+'   # '+' '.join(ids)))
for k in range(1,5): drops(f'pier{k}',[f'pier{k}.{u}' for u in(14,7,0)])
for r in range(1,5):
    ids=[f'row{r}.in']+sorted([i for i in W if re.match(rf'row{r}\.\d+$',i)],key=lambda i:int(i.split('.')[1])); drops(f'row{r}',ids)
FIRST={1:'husk.a',2:'clasp.b',3:'husk.c',4:'husk.d',5:'clasp.e',6:'clasp.f',7:'clasp.g'}
for r in range(1,8):
    ids=['in.'+FIRST[r]]+sorted([i for i in W if re.match(rf'road{r}\.\d+$',i)],key=lambda i:-int(i.split('.')[1]))+[f'road{r}.end']; drops(f'road{r}',ids)
H=collections.OrderedDict()
for w in M:
    if w['id'] in done: continue
    k=K[w['id']]; x=f"{w['id']} {w['a']}>{w['b']} {mm(w['id'])} f{w['floor']}"
    if w['cap']: x+=f" cap{w['cap']}"
    if w['car']=='cradle': x+=' table'
    if w['car']=='both': x+=' both'
    if w['kind']=='Lift' and w['car']=='frame': x+=' frame'
    if w['stroke']: x+=' stroke'
    if w['kind'] in('Rail',) or w['car'] in('frame','cradle','both'):
        if max(steep(w),steep(k))>2: x+=' ^'
    H.setdefault((w['kind'],w['v']),[]).append(x)
for (k,v),l in H.items(): out.append((f'{k} {v}',l))
for n,s in out:
    print('==',n)
    if isinstance(s,str): print(s)
    else:
        for x in s: print('  ',x)
