import sys; sys.path.insert(0,'/tmp/claude-0/s/988394540130/scratchpad/metro/design')
import h_geo, collections
for k in (False,True):
    h=h_geo.build(k); c=collections.Counter(); m=collections.Counter()
    for w in h.W: c[w['kind']]+=1; m[w['kind']]+=w['m']
    print(h.name,len(h.M),'machines',len(h.W),'ways',dict(c),{a:round(b) for a,b in m.items()},len(h.S),'solids')
    for r in ('river','ring7','square','floor','ring0','great','small'): print('  ',r,round(sum(w['m'] for w in h.W if w['ring']==r),1),end='')
    print()
