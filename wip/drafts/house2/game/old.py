# old.py <world a> <world b> [x0 z0 x1 z1 ..]: what has become of everybody and everything between two states of a world
import json,glob,os,sys
def load(d):
    P={}
    for f in glob.glob(d+'/npcs/*/*.json')+glob.glob(d+'/npcs/*.json'):
        q=json.load(open(f)); P[q['id']]=q
    return P, json.load(open(d+'/society.json'))
(A,sa),(B,sb)=load(sys.argv[1]),load(sys.argv[2])
alive=lambda q: q.get('died') is None
berth=lambda q: (q.get('droid') or {}).get('berth')
print('people',len(A),len(B),'alive',sum(map(alive,A.values())),sum(map(alive,B.values())))
gone=[i for i in A if i not in B]; new=[i for i in B if i not in A]
print('gone',gone[:10],len(gone),'new',len(new), 'dead since',sum(1 for i in A if i in B and alive(A[i]) and not alive(B[i])))
from collections import Counter
print('berths before',Counter(str(list(berth(q))[0] if isinstance(berth(q),dict) else berth(q)) for q in A.values() if alive(q) and q.get('droid')))
print('berths after ',Counter(str(list(berth(q))[0] if isinstance(berth(q),dict) else berth(q)) for q in B.values() if alive(q) and q.get('droid')))
moved=[i for i in A if i in B and berth(A[i])!=berth(B[i])]
print('another berth',len(moved),[(B[i].get('given'),berth(A[i]),berth(B[i])) for i in moved[:8]])
for k in ('things','chests','cells','herd','offers','works','mills_drawn','mills','fleet'):
    a,b=sa.get(k),sb.get(k)
    if isinstance(a,(list,dict)) or isinstance(b,(list,dict)): print(k,len(a or []),len(b or []))
    else: print(k,a,b)
w=(sb.get('works') or {}).get('mills') or {}
print('works',len(w.get('all',[])),'of which full',sum(1 for m in w.get('all',[]) if m[1].get('full')))
