# The stroke, beat by beat: 0-8 out to the edge, 8-12 they hang there, 12-14 seven metres, all at once, 14-22 in, 22-24 still. Does anybody touch anybody, on either wall, in either house?
import math
import h_geo
from h_check import ENV,over,bx
def legs(w):
    # the points before the fall, the fall, the points after it
    p=w['p']; i=next((i for i,(x,y) in enumerate(zip(p,p[1:])) if abs(x[2]-y[2])>3 and math.dist(x[:2],y[:2])<.1),None)
    if i is None: return p,None,None
    return p[:i+1],(p[i],p[i+1]),p[i+1:]
def along(p,u):
    L=[math.dist(x,y) for x,y in zip(p,p[1:])]; t=sum(L)*max(0,min(1,u))
    for (x,y),l in zip(zip(p,p[1:]),L):
        if t<=l and l>0: return tuple(x[k]+(y[k]-x[k])*t/l for k in range(3))
        t-=l
    return p[-1]
ease=lambda u:u*u*(3-2*u) if 0<u<1 else max(0,min(1,u))
def drop(u):      # two beats: six metres at 3 m/s2, the last one on the brake
    t=u*2.33; return 0 if t<=0 else 1 if t>=2.33 else 1.5*t*t/7 if t<2.0 else (6+6*(t-2)-9*(t-2)**2)/7
def where(w,b):
    a,f,z=legs(w)
    if f is None: return along(w['p'],ease(b/8)) if w['id'].endswith('.home') or w['id'].endswith('.end') else along(w['p'],ease((b-14)/8))
    if b<8 and len(a)>1: return along(a,ease(b/8))
    if b<12: return a[-1]
    if b<14: u=drop((b-12)/2); return tuple(f[0][k]+(f[1][k]-f[0][k])*u for k in range(3))
    return along(z,ease((b-14)/8)) if len(z)>1 else z[-1]
def run(h,skip=()):
    W=[w for w in h.W if w['stroke'] and w['id'] not in skip]; bad={}; least={}
    for q in range(0,24*8+1):
        b=q/8; P=[(w,where(w,b)) for w in W]
        for i,(w,x) in enumerate(P):
            ex=ENV[w['car']]
            for v,y in P[:i]:
                if abs(x[0]-y[0])>2 or abs(x[1]-y[1])>2 or abs(x[2]-y[2])>4: continue
                if over(bx(x,ex),bx(y,ENV[v['car']]),.02) and not (w['b']==v['a'] or v['b']==w['a']) : bad.setdefault((w['id'],v['id']),(b,tuple(round(t,1) for t in x),tuple(round(t,1) for t in y)))
                elif over(bx(x,ex),bx(y,ENV[v['car']]),.02): least.setdefault((w['id'],v['id']),b)
    return W,bad,least
if __name__=='__main__':
    for k in (False,True):
        h=h_geo.build(k); W,b,l=run(h); print(h.name,len(W),'ways on the stroke;',len(b),'touches')
        for x,y in b.items(): print('  ',x,y)
        print('   chain mates that come close:',list(l.items())[:12],len(l))
        # half a stroke: only one road or one row moves, everybody else stands in their boxes, or waits at a pier
# one road or one row alone, everybody else stands: in their boxes, at the four places of every pier, at the seven places before the first boxes, and on the ring on 0 outside its shut gates
def alone(h):
    from h_check import samples
    dock=lambda m:tuple((m['gin'][i]+m['gout'][i])/2 for i in range(3)); T=h_geo; bad=[]
    stand=[]
    for r,v in T.ROWS.items():
        for c,f in v: m=h.at('L',c,f); stand.append((f'row{r}',m['id'],dock(m),'frame'))
        for u in (14,7,0,-7): stand.append((f'row{r}',f'P{r}.{u}',h.N[f'P{r}.{u}'],'frame'))
    for r,(n,v) in T.ROADS.items():
        for c,f,s,b in v: stand.append((f'road{r}',s,dock(h.ID[s]),'cradle'))
        stand.append((f'road{r}',f'seat.{r}',h.N[f'seat.{r}'],'cradle'))
    shut={f'road{r}':q for r,q in ((1,34.),(5,42.),(6,50.),(7,58.))}
    groups={f'row{r}':[w for w in h.W if w['stroke'] and (w['id'].startswith((f'row{r}.',f'pier{r}.')) or r==1 and w['id']=='jaws.home' or r==2 and w['id']=='shredder.home')] for r in (1,2,3,4)}
    groups.update({f'road{r}':[w for w in h.W if w['stroke'] and (w['id'].startswith(f'road{r}.') or w['id']=='in.'+T.ROADS[r][1][0][2])] for r in range(1,8)})
    ring=[(w['id'],q) for w in h.W if w['ring'] in('ring0','ring7','floor') or w['id'].startswith(('foot.','shaft.','edge.','cross','riser')) for q in samples(w['p'],.6)]
    for g,W in groups.items():
        for q in range(0,24*4+1):
            for w in W:
                x=where(w,q/4); e=bx(x,ENV[w['car']])
                for s,n,p,car in stand:
                    if s!=g and abs(p[0]-x[0])<2 and abs(p[1]-x[1])<2 and over(e,bx(p,ENV[car]),.02): bad.append((g,w['id'],'stands',n))
                for i,p in ring:
                    if abs(p[0]-x[0])<2 and abs(p[1]-x[1])<2 and abs(p[2]-x[2])<4 and over(e,bx(p,ENV['cradle' if i.startswith(('ring0','foot','shaft','riser')) else 'frame']),.02):
                        if i in h.GATE.get(w['id'],()) or w['b'] in(h.WID[i]['a'],h.WID[i]['b']) or w['a'] in(h.WID[i]['a'],h.WID[i]['b']): continue
                        bad.append((g,w['id'],'rides',i))
    return sorted(set(bad))
if __name__=='__main__':
    for k in (False,True):
        b=alone(h_geo.build(k)); print('one alone,','Kurogane' if k else 'Meridian',len(b),b[:12])
