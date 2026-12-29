# two lamps and what they reach: the lantern behind the wheels (window, balcony, bare gable), and the lamp in her mouth at the tap (the bare wall over the floor)
import h_geo,math
def hit(L,p,B):
    dd=[p[k]-L[k] for k in range(3)]
    for n,b in B:
        t0,t1=0.,1.; ok=True
        for k,(lo,hi) in enumerate(((b[0],b[1]),(b[2],b[3]),(b[4],b[5]))):
            if abs(dd[k])<1e-9:
                if not lo<=L[k]<=hi: ok=False; break
                continue
            u,v=(lo-L[k])/dd[k],(hi-L[k])/dd[k]
            if u>v: u,v=v,u
            t0,t1=max(t0,u),min(t1,v)
            if t0>=t1: ok=False; break
        if ok and 1e-6<t1 and t0<.995 and t0>1e-6: return n
    return None
def stuff(h,skip=()):
    B=[(m['id'],m['box']) for m in h.M if m['id'] not in skip]+[(s['id'],s['box']) for s in h.S if not any(s['id'].startswith(x) for x in ('ladle','the magnet goes','the bare wall','the Step','stair S','stair N','cage','engine','runway','lantern','the tongue','north','west','east','nave','slab wall'))]
    thin={'balcony':(6.5,7.5),'walk to the mast':(6.6,7.5),'walk between the wheels':(16.4,17.3)}
    B=[(n,b if n not in thin else (*b[:4],*thin[n])) for n,b in B]
    return B+[('tent of the pit',(42.,50.,47.5,60.5,-48.,-46.2))]
for kuro in (False,True):
    h=h_geo.build(kuro); I=h.I; print('=====',h.name)
    la=38.0 if not kuro else 54.0; L=(la,78.1,18.5); B=stuff(h)
    if not kuro:
        w=[(46+dx,26.0,19+dy) for dx in [x*.5 for x in range(-14,15)] for dy in [y*.5 for y in range(-14,15)] if dx*dx+dy*dy<=49]
        wl=[(a+.5,26.0,y+.5) for a in range(26,66) for y in range(7,28) if (a+.5-46)**2+(y+.5-19)**2>49]
    else:
        w=[(44.6+dx*.2,26.0,7+y) for dx in range(15) for y in range(1,46)]; wl=[(a+.5,26.0,y+.5) for a in range(34,58) for y in range(7,52) if abs(a+.5-46)>1.5]
    for a in ((38,42,46) if not kuro else (54,50,46)):
        for y in (18.5,22,26):
            L=(a,78.1,y); f=lambda P:sum(hit(L,p,B) is None for p in P)/len(P); bal=[(x,28.0,z) for x in (42,44,46,48,50) for z in (8.6,9.2,9.8)]
            print(f'  lantern at a {a} +{y}: window {100*f(w):.0f} %, balcony {100*f([p for p in bal]) if True else 0:.0f} %, the bare wall round it {100*f(wl):.0f} %')
    # whoever hangs on the wheels: how large they stand on the wall (b 26): enlarged by (78.1-26)/(78.1-b)
    G=[h.G(t) for t in range(0,360,5)]; S=[h.Sm(t) for t in range(0,360,5)]; e=lambda b:52.1/(78.1-b)
    print('  enlarged, great wheel %.2f to %.2f, small %.2f to %.2f; somebody 2.9 m in the frame is %.1f to %.1f m high there'%(min(e(p[1]) for p in G),max(e(p[1]) for p in G),min(e(p[1]) for p in S),max(e(p[1]) for p in S),2.9*min(e(p[1]) for p in G),2.9*max(e(p[1]) for p in G)))
    # her mouth
    L=(46.0,79.7,-47.0); B=stuff(h,('old',)); zr=64.2; m=(L[1]-26.05)/(L[1]-zr); f=lambda y:L[2]+(y-L[2])*m
    feet,hip,sh,hands=f(-45.85),f(-44.95),f(-44.35),f(-43.35); lit=tot=0; W=h.WID
    print(f'  the tap: enlarged {m:.2f}; soles at {feet:.1f}, hands at {hands:.1f}, {hands-feet:.1f} m high')
    for y in range(-3,-49,-3):
        r=''
        for a in range(26,66):
            q=hit(L,(a+.5,26.05,y),B); tot+=1; lit+=q is None
            c='.' if q is None else {'f':'F','b':'=','c':'C','l':'!','p':'P','s':'/','t':'t','g':'g','d':'d','L':'L','R':'R','K':'K','r':'r'}.get(q[0],'#')
            for w_ in (40.,46.,52.):
                X=L[0]+(w_-L[0])*m
                if c=='.' and feet<y<hands and abs(a+.5-X)<(.62*m/2 if y<sh else .5*m/2 if y<sh+.35*m else .95*m/2): c='@'
            r+=c
        print(f'   {y:4d} '+r)
    print('   lit',round(100*lit/tot),'%')
    d=W['drop']['m']/W['drop']['v']; T=d; 
    for i in ('floor.press.w','floor.press.w.on','floor.book.on','floor.cuber.a','floor.book','floor.cuber.a.on','floor.cuber.b','floor.cuber.b.on','floor.mangle','floor.out'): T+=W[i]['m']/W[i]['v']
    p=W['floor.press.e']['p']; a0=39.0 if True else 0; l=math.dist(p[0],p[1])+(a0-p[1][0]); print('   from the gate of the drop to a 39 on the crossing: %.0f s; over the field of 14 m in %.0f s'%(T+l/.5,14/.5))
