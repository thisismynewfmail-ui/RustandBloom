# Does anything that hangs, rides, stands or carries go through anything else? Both houses, floors and walls as solids.
import math, sys, collections
import h_geo
# half as wide, up, down. A frame with its tray; a cradle; a head in a cup
ENV=dict(frame=(.80,.55,3.10),cradle=(.90,.55,3.05),both=(.90,.55,3.10),cups=(.38,.95,.30),belt=(.50,.95,.35),load=(.45,.65,.35),chute=(.45,.45,.45),lift=(.70,1.30,.35),line=(.33,.30,1.15),wire=(.35,.35,.75),plate=(.48,2.35,.10),tray=(.42,.60,.30),pipe=(.25,.25,.25),drum=(.7,.7,.7))
HARD={'frame','cradle','both','plate'}
EPS=.03
def samples(p,step=.3):
    out=[]
    for x,y in zip(p,p[1:]):
        n=max(1,int(math.dist(x,y)/step)); out+=[tuple(x[k]+(y[k]-x[k])*i/n for k in range(3)) for i in range(n)]
    return out+[p[-1]]
def bx(p,e): w,u,d=e; return (p[0]-w,p[0]+w,p[1]-w,p[1]+w,p[2]-d,p[2]+u)
def over(x,y,e=EPS): return x[0]+e<y[1] and y[0]+e<x[1] and x[2]+e<y[3] and y[2]+e<x[3] and x[4]+e<y[5] and y[4]+e<x[5]
R=3.4
def riders(h):
    # those who ride on rails of their own, and the air in which the scout is tried out before C0
    bad=[]; P={w['id']:samples(w['p']) for w in h.W}
    for r in h.R:
        for q in samples(r['p']):
            b=bx(q,r['env'])
            for m in h.M:
                if over(b,m['box']): bad.append(('rider/machine',r['id'],m['id']))
            for s in h.S:
                if not s['soft'] and over(b,s['box']): bad.append(('rider/solid',r['id'],s['id']))
            for w in h.W:
                if any(over(b,bx(p,ENV[w['car']])) for p in P[w['id']] if abs(p[0]-q[0])<3 and abs(p[1]-q[1])<3): bad.append(('rider/way',r['id'],w['id'],tuple(round(x,1) for x in q)))
    # the scout: out through a door in the parapet, under the rails of the ring on 0, and beyond them up; nothing has to stop for it
    i=h.I(0)
    for air in ((62.9-i,71.0-i,45.1,46.9,1.2,2.9),(57.0-i*.75,63.8-i,42.6,49.4,1.2,11.0)):
        for m in h.M:
            if over(air,m['box']): bad.append(('air of the scout',m['id']))
        for s in h.S:
            if not s['soft'] and over(air,s['box']): bad.append(('air of the scout',s['id']))
        for w in h.W:
            if any(over(air,bx(p,ENV[w['car']])) for p in P[w['id']]): bad.append(('air of the scout',w['id']))
    seen=set(); return [b for b in bad if not (b[:3] in seen or seen.add(b[:3]))]
def rings(w,h):
    if not hasattr(h,'RN'):
        h.RN=collections.defaultdict(set)
        for x in h.W:
            if x['ring']: h.RN[x['a']].add(x['ring']); h.RN[x['b']].add(x['ring'])
    return h.RN[w['a']]|h.RN[w['b']]|({w['ring']} if w['ring'] else set())
def run(h,verbose=True,only=None):
    bad=[]
    bad+=riders(h)
    P={w['id']:samples(w['p']) for w in h.W}; E={w['id']:ENV[w['car']] for w in h.W}
    # machines against machines and against what carries
    for i,m in enumerate(h.M):
        for n in h.M[:i]:
            if over(m['box'],n['box']): bad.append(('machine/machine',m['id'],n['id']))
        for s in h.S:
            if over(m['box'],s['box']):
                if (m['id'],s['id']) in OWN or any(m['id'].startswith(a) and s['id'].startswith(b) for a,b in OWNP): continue
                bad.append(('machine/solid',m['id'],s['id']))
    G=collections.defaultdict(list)
    for w in h.W:
        for q in P[w['id']]: G[(int(q[0]//2.5),int(q[1]//2.5),int(q[2]//4))].append((w['id'],q))
    for w in h.W:
        id=w['id']; e=E[id]; hit={}
        for q in P[id]:
            b=bx(q,e)
            for m in h.M:
                if m['id'] in (w['a'],w['b']) or (id,m['id']) in MOUTH: continue
                if over(b,m['box']): hit.setdefault(('machine',m['id']),q)
            for s in h.S:
                if (s['soft'] or ' pier ' in s['id']) and w['car'] not in HARD: continue
                if w['car']=='plate' and (' pier ' in s['id'] or 'back wall' in s['id']): continue      # (doors a metre wide and two and a half high, one behind the other: whoever stands on a plate goes through all of them)
                if (id,s['id']) in SWEEP: continue
                if over(b,s['box']): hit.setdefault(('solid',s['id']),q)
        for (k,n),q in hit.items(): bad.append(('way/'+k,id,n,tuple(round(x,1) for x in q)))
    # ways against ways; where two part or meet they may touch. What moves on the stroke is looked at in stroke()
    ends={w['id']:(w['p'][0],w['p'][-1]) for w in h.W}; W=h.WID; seen={}
    for (x,y,z),l in G.items():
        near=[t for dx in (0,1) for dy in (-1,0,1) for dz in (-1,0,1) if (dx,dy)>(0,0) or (dx,dy)==(0,0) for t in G.get((x+dx,y+dy,z+dz),())]
        for id,q in l:
            wa=W[id]; e=E[id]; b=bx(q,e)
            for jd,r in near:
                if jd==id or (jd,id) in seen or (id,jd) in seen: continue
                if abs(q[0]-r[0])>2 or abs(q[1]-r[1])>2: continue
                wb=W[jd]
                if wa['stroke'] and wb['stroke']: continue
                if jd in h.GATE.get(id,()) or id in h.GATE.get(jd,()): continue             # (a gate shuts that track for the stroke)
                if not over(b,bx(r,E[jd])): continue
                nodes={wa['a'],wa['b']}&{wb['a'],wb['b']}
                ok=False
                for n in nodes:
                    c=[p for p in ends[id]+ends[jd]]
                    if any(min(math.dist(c0,q),math.dist(c0,r))<R for c0 in c): ok=True
                if not ok:
                    # (they lie one behind the other in the same track)
                    for c0 in ends[id]:
                        for c1 in ends[jd]:
                            if math.dist(c0,c1)<1.6 and min(math.dist(c0,q),math.dist(c1,r))<R: ok=True
                if not ok and (rings(wa,h)&rings(wb,h)):       # both belong to one ring, or part from it or join it there
                    if wa['ring'] and wa['ring']==wb['ring']: ok=True
                    for c0 in ends[id]:
                        for c1 in ends[jd]:
                            if math.dist(c0,c1)<3.0 and math.dist(c0,q)<R and math.dist(c1,r)<R: ok=True
                if ok: continue
                seen[(id,jd)]=(tuple(round(v,1) for v in q),tuple(round(v,1) for v in r))
    for (i,j),(q,r) in seen.items():
        bad.append(('way/way',i,j,q,r))
    if only: bad=[b for b in bad if b[0] in only]
    return bad
OWN={('old','the old lady, over the fires'),('usher.a','Knife Edge, deck'),('control','cabin')}
OWNP=[('control','cabin'),('control','leg'),('furnace.','flue'),('press.','L-'),('press.','R-')]
# what is allowed, and why
MOUTH={('row.belt','magpie'),('row.belt','rattle'),('row.belt','locks'),('washing','scullery.b')}
SWEEP={('fill.a','ladle a goes here'),('fill.b','ladle a goes here'),('fill.b','ladle b goes here'),('pour.a','ladle b goes here'),('pour.b','ladle b goes here'),('tap.a','ladle b goes here'),('tap.b','ladle b goes here'),('thread','ladle a goes here'),('thread','the magnet goes here'),('tongue.on','the tongue'),('tongue.off','the tongue')}
if __name__=='__main__':
    for k in (False,True):
        h=h_geo.build(k); b=run(h); c=collections.Counter(x[0] for x in b)
        print('=====',h.name,dict(c),len(b))
        for x in b: print('  ',*x)
