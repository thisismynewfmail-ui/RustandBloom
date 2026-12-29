# one thing at a time held for two hours; then four hours to come right again
import h_flow,sys,statistics as st
from multiprocessing import Pool
CASES=[('the whole left wall',['row1','row2','row3','row4']),('row 3',['row3']),('the drop',['drop']),('the skip',['skip']),('the Pointsman',['points']),('all presses on the floor',['press.w','press.e','cuber.a','cuber.b','mangle','book']),('furnace.a',['furnace.a']),('the hat',['hat']),
 ('both strips',['strip.a','strip.b']),('both Aunties',['sorter.a','sorter.b']),('hang.a',['hang.a']),('hang.c',['hang.c']),('hang.b',['hang.b']),('gills',['gills']),('the Edge',['usher.a','usher.b','usher.c']),('usher.c',['usher.c']),('all seven roads',['road%d'%r for r in range(1,8)]),('road 5',['road5']),('the proving floor',['proof.a','proof.b','round','graver.a','graver.b']),('crossing.d',['crossing.d']),('Pickup',['pickup']),('the old lady\'s slot',['old']),('two',['two']),('everything (the brake)',['brake'])]
import h_geo
_h=h_geo.build(False); GROUPS=list(CASES); CASES=GROUPS+[(m['id'],[m['id']]) for m in _h.M if m['id'] not in {l[0] for n,l in GROUPS if len(l)==1} and m['make'] not in('control','stand','tally','cast','forge','hopper')]+[('row %d alone'%r,['row%d'%r]) for r in (1,2,4)]+[('road %d alone'%r,['road%d'%r]) for r in (1,2,3,4,6,7)]
def one(a):
    k,(n,l),cr=a; s=h_flow.Sim(bool(k),77,8,harm=False,cradles=cr)
    def hold():
        for c in l: s.halt[c]+=1
    def let():
        for c in l:
            s.halt[c]-=1
            if c in s.S: s.check(c)
    s.at(2*3600,hold); s.at(4*3600,let); s.run(); h=s.occ['hang there']; q=lambda a,b:(max(h[a*60:b*60]),st.mean(h[a*60:b*60]))
    return k,n,q(2,4)[0],round(q(6,8)[1]),len(s.stuck),s.stuck[:3],round(s.done['made']/8),round(s.done['hung up']/8),round(max(x for v in (s.T.get('hangs: A, B and trunks',[0]),) for x in v))
if __name__=='__main__':
    cr=int(sys.argv[1]) if len(sys.argv)>1 else 48
    with Pool(2) as p: R=p.map(one,[(k,c,cr) for k in (0,1) for c in CASES])
    for r in R: print('Kuro' if r[0] else 'Meri',f'{r[1]:<34} most hang while it is held {r[2]:3}, last two hours {r[3]:3}; left standing {r[4]} {r[5] if r[4] else ""}; an hour made {r[6]}, hung up {r[7]}; longest {r[8]} min')
