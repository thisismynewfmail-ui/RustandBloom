# how much room is left between whoever hangs and whoever walks: least clear height over every floor, bridge and stair a frame or a cradle passes
import h_geo, collections
from h_check import samples,ENV
for k in (False,True):
    h=h_geo.build(k); low=collections.defaultdict(lambda:(99,None))
    for w in h.W:
        if w['car'] not in('frame','cradle','both'): continue
        for q in samples(w['p'],.4):
            for s in h.S:
                n=s['id']
                if not any(x in n for x in ('gallery','corridor','Edge, walk','bridge -','walk','catwalk')): continue
                b=s['box']; top=b[5] if 'walk between' not in n and 'mast' not in n and 'bridge -' not in n else b[4]+1
                if b[0]-.3<q[0]<b[1]+.3 and b[2]<q[1]<b[3]:
                    c=q[2]-ENV[w['car']][2]-top
                    if 0<c<6 and c<low[n][0]: low[n]=(round(c,2),w['id'])
    print(h.name,sorted(set(v[0] for v in low.values()))[:8]); print('  ',[(n,v) for n,v in sorted(low.items(),key=lambda x:x[1][0])[:8]])
