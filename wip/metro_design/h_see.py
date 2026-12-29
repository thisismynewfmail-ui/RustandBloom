# what stands in a picture: machines, people, tables, heads, out of a snapshot of the flow model; floors, walls, piers and the great masses hide what is behind them
import h_geo,h_flow,math,sys,numpy as np
def along(p,d):
    for x,y in zip(p,p[1:]):
        l=math.dist(x,y)
        if d<=l: return tuple(x[k]+(y[k]-x[k])*d/l for k in range(3)) if l else x
        d-=l
    return p[-1]
def snap(s):
    h=s.h; out=[]
    for w in s.W.values():
        W=h.WID[w.id]; L=W['m']; pit=h_flow.PITCH[w.kind]
        for i,(t,T) in enumerate(w.q): out.append((s.tok[t],along(W['p'],max(0,L-max(max(0,T-s.now)*W['v'],i*pit))),w.id))
    for name,v in s.wh.items():
        WS=[w for w in h.W if w['ring']==name]; k=next(w for w in WS if w['a']==('G.rise' if name=='great' else 'S.rise')); pts=[]
        for _ in WS: pts+=k['p'][:-1]; k=next(w for w in WS if w['a']==k['b'])
        pts.append(pts[0]); L=sum(math.dist(a,b) for a,b in zip(pts,pts[1:]))
        for i,t in enumerate(v.hook):
            if t: out.append((s.tok[t],along(pts,((i+v.off)%v.n)/v.n*L),name))
    for k,p in enumerate(s.pier):
        for t,y in zip(p,(14,7,0,-7)):
            if t: out.append((s.tok[t],h.N[f'P{k+1}.{y}'],'pier'))
    dock=lambda m:tuple((m['gin'][i]+m['gout'][i])/2 for i in range(3))
    for r,v in s.rows.items():
        for t,i in zip(v,s.rowid[r]):
            if t: out.append((s.tok[t],dock(h.ID[i]),i))
    for r,v in s.road.items():
        for t,x in zip(v,h_geo.ROADS[r][1]):
            if t: out.append((s.tok[t],dock(h.ID[x[2]]),x[2]))
    return out
def walls(h):
    keep=('boxes','gallery','corridor','alley','catwalk','back wall',' pier ','the old lady','leg ','cabin','flue','nave wall','slab wall','the bare wall','mast','cab of the points','Knife Edge, deck')
    B=[]
    for s in h.S:
        n=s['id']; b=list(s['box'])
        if 'walk to the mast' in n or 'walk between' in n: continue
        if any(k in n for k in keep): B.append(b)
    for n,y in (('Knife Edge, walk',(-7.2,-6.0)),('bridge -28',(-28,-27)),('bridge -14',(-14,-13)),('balcony',(6.5,7.5)),('walk between the wheels',(16.4,17.3)),('walk to the mast',(6.6,7.5))):
        s=next(s for s in h.S if s['id']==n); b=list(s['box']); b[4],b[5]=y; B.append(b)
    for m in h.M:
        if m['make'] in('old','furnace','tower','copyist'): B.append(list(m['box']))
    return np.array(B,float)
def blocked(e,P,B,own=None):
    e=np.array(e,float); d=P-e; d=np.where(np.abs(d)<1e-9,1e-9,d)
    lo=(B[None,:,[0,2,4]]-e)/d[:,None,:]; hi=(B[None,:,[1,3,5]]-e)/d[:,None,:]
    t0=np.minimum(lo,hi).max(2); t1=np.maximum(lo,hi).min(2); q=(t0<t1)&(t1>1e-4)&(t0<.985)&(t0>-1e9)
    q&=~((t0<=0)&(t1<=1e-4))
    if own is not None: q[np.arange(len(P)),own]=False
    return q.any(1)
class Look:
    def __init__(s,kuro,seed=5,hours=3.3):
        s.sim=h_flow.Sim(kuro,seed,hours,harm=False).run(); s.h=s.sim.h; s.B=walls(s.h); s.X=snap(s.sim)
        s.M=[m for m in s.h.M if m['make'] not in('control',)]; g=(.12,.5,.88); s.MP=np.array([[(m['box'][0]+(m['box'][1]-m['box'][0])*u,m['box'][2]+(m['box'][3]-m['box'][2])*v,m['box'][4]+(m['box'][5]-m['box'][4])*w) for u in g for v in g for w in g] for m in s.M]); s.MC=s.MP.mean(1)
        big={i:j for i,m in enumerate(s.M) for j,b in enumerate(s.B) if m['make'] in('old','furnace','tower','copyist') and list(b)==list(m['box'])}; s.big=big
        s.P=[x for x in s.X if x[0]['k']=='P']; s.T=[x for x in s.X if x[0]['k']=='T']; s.H=[x for x in s.X if x[0]['k']=='H']; s.F=[x for x in s.X if x[0]['k'] in 'FE']
        s.cache={}
    def seen(s,e):
        e=tuple(e)
        if e in s.cache: return s.cache[e]
        n=len(s.M); own=np.repeat([s.big.get(i,-1) for i in range(n)],27); B=s.B; P=s.MP.reshape(-1,3); B2=np.vstack([B,[[-999,-998,-999,-998,-999,-998]]]); own=np.where(own<0,len(B),own)
        inside=(B2[:,0]<e[0])&(e[0]<B2[:,1])&(B2[:,2]<e[1])&(e[1]<B2[:,3])&(B2[:,4]<e[2])&(e[2]<B2[:,5]); B2=np.where(inside[:,None],-999,B2)
        mv=~blocked(e,P,B2,own).reshape(n,27).all(1)
        f=lambda X,dy: ~blocked(e,np.array([(x[1][0],x[1][1],x[1][2]-dy) for x in X]).reshape(-1,3),B2) if X else np.zeros(0,bool)
        s.cache[e]=(mv,f(s.P,1.75),f(s.T,1.9),f(s.H,-.2),f(s.F,.6)); return s.cache[e]
    def count(s,e,d,fov=90):
        d=np.array(d,float); d/=np.linalg.norm(d); c=math.cos(math.radians(fov/2+4)); mv,pv,tv,hv,fv=s.seen(e); e=np.array(e,float)
        def inp(Q):
            if not len(Q): return np.zeros(0,bool),np.zeros(0)
            v=Q-e; l=np.linalg.norm(v,axis=1); return (v@d)/np.maximum(l,.01)>c,l
        o,l=inp(s.MC); m=l[o&mv]; pos=lambda X,dy: np.array([(x[1][0],x[1][1],x[1][2]-dy) for x in X]).reshape(-1,3)
        o,l=inp(pos(s.P,1.75)); p=l[o&pv]; o,l=inp(pos(s.T,1.9)); t=l[o&tv]; o,l=inp(pos(s.H,-.2)); hd=l[o&hv]
        return m,p,t,hd
VIEWS=lambda h:[('3 the balcony',(46,28,9.1),(46,80,-6)),('3 the balcony, down',(46,28,9.1),(46,66,-40)),('4 the stroke, bridge -28, left',(46,62,-25.4),(18,50,-24)),('4 the stroke, bridge -28, right',(46,62,-25.4),(74,50,-24)),('5 left gallery on 0',(24.5+h.I(0),40,2.6),(27.2+h.I(0),44,3)),('5 the same, to the boxes',(24.5+h.I(0),40,2.6),(16+h.I(0),50,2.6)),
 ('6 between the wheels',(46,41,18.9),(46,80,18)),('6 looking to the great wheel',(46,41,18.9),(30,46,19)),('7 the floor from the south',(46,29,-46.4),(46,80,-38)),('8 under the cabin',(36,47,-46.4),(48,56,-30)),('9 the right wall from the bridge',(40,62,-25.4),(74,46,-20)),('10 over the fires, landing G left',(29.5,78,-39.4),(50,80,-46)),('11 the Knife Edge from its walk',(46,71.4,-4.4),(46,78,-4.6)),('11 the Knife Edge from the left',(32,71.4,-4.4),(50,77,-4.6)),
 ('12 the footbridge on -14',(46,46,-11.4),(40,66,-10)),('13 stair, landing D left',(29.5,54,-18.4),(24,66,-24)),('14 cabin, the left wall',(41,54,-25.4),(18,54,-20)),('14 cabin, the right wall',(51,54,-25.4),(74,54,-20)),('15 right gallery on 0',(67.5-h.I(0),62,2.6),(74-h.I(0),52,3)),('16 across, right gallery -14',(66.5-h.I(-14),58,-11.4),(18,46,-22))]
if __name__=='__main__':
    for k in (False,True):
        L=Look(k); print('=====',L.h.name,'hang there',len(L.P),'tables with something',len(L.T),'heads',len(L.H))
        for n,e,to in VIEWS(L.h):
            m,p,t,hd=L.count(e,[to[i]-e[i] for i in range(3)]); print(f'  {n:<36} machines {len(m):3} (20 m {sum(m<20):2}, 34 m {sum(m<34):2})  people {len(p):3} (17 m {sum(p<17):2})  tables {len(t):2} (17 m {sum(t<17):2})  heads {len(hd):2} (10 m {sum(hd<10):2})')
