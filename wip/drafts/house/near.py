import sys,re
W='/tmp/claude-0/s/988394540130/scratchpad/house/wt/rust/crates/bloom_core/src/civ/own/great/ways.txt'
a0,a1,b0,b1,y0,y1=[float(v) for v in sys.argv[1:7]]; which=sys.argv[7] if len(sys.argv)>7 else 'meridian'
for l in open(W):
    v=l.split()
    if len(v)<4 or v[0] not in ('both',which): continue
    pts=[]
    try: pts=[tuple(float(q) for q in p.split(',')) for p in v[2:]]
    except ValueError: continue
    hit=False
    for p,q in zip(pts,pts[1:]):
        n=40
        for i in range(n+1):
            t=i/n; x,y,z=[p[k]+(q[k]-p[k])*t for k in range(3)]; a=92-x
            if a0<=a<=a1 and b0<=z<=b1 and y0<=y<=y1: hit=True
    if hit: print(v[0],v[1],' '.join(f"a{92-p[0]:.1f},y{p[1]:.1f},b{p[2]:.1f}" for p in pts))
