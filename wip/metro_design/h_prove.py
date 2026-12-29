# sixty runs a house, eight hours of play each, something stopped by hand every ten minutes; the last hour nobody touches anything. Nobody may stand anywhere for ever.
import h_flow,sys,time,collections,statistics as st
from multiprocessing import Pool
def one(a):
    k,seed,harm,hrs=a; s=h_flow.Sim(bool(k),seed,hrs,harm=harm>0,big=harm==2,often=2400 if harm==2 else 600).run()
    return k,seed,harm,dict(s.done),dict(s.made),{q:(st.mean(v),max(v)) for q,v in s.occ.items()},{q:v for q,v in s.T.items()},s.worst,s.stuck,s.moves,s.late,dict(s.why),{i:b/s.END for i,b in s.busy.items()},s.step_
if __name__=='__main__':
    n=int(sys.argv[1]); hrs=float(sys.argv[2]); t=time.time(); J=[(k,1000+i,h,hrs if h<2 else hrs+4) for h in (0,1,2) for k in (0,1) for i in range((max(4,n//6),n,max(4,n//3))[h])]
    with Pool(2) as p: R=p.map(one,J,chunksize=2)
    print('runs',len(R),'seconds',round(time.time()-t))
    pq=lambda v,q: sorted(v)[int(q*(len(v)-1))]
    H0=hrs
    for h in (0,1,2):
        for k in (0,1):
            hrs=H0+4*(h==2); r=[x for x in R if x[0]==k and x[2]==h]; m=len(r); print('=====','Kurogane' if k else 'Meridian',('nobody stops anything','with hands that stop things','held for long')[h],m,'runs of',hrs,'h')
            d=collections.Counter(); [d.update(x[3]) for x in r]; print('  an hour:',', '.join('%s %.1f'%(a,b/m/hrs) for a,b in sorted(d.items())))
            d=collections.Counter(); [d.update(x[4]) for x in r]; print('  made:',', '.join('%s %.1f'%(a,b/m/hrs) for a,b in sorted(d.items()) if not a.startswith('begun')))
            for q in sorted({q for x in r for q in x[5]}): print('   %-44s mean %5.1f most %4d'%(q,st.mean(x[5][q][0] for x in r if q in x[5]),max(x[5][q][1] for x in r if q in x[5])))
            for q in sorted({q for x in r for q in x[6]}):
                v=[z for x in r for z in x[6].get(q,()) if z>0]
                if v: print('   %-46s n %5d  half %5.1f  nine in ten %5.1f  longest %5.1f'%(q,len(v),pq(v,.5),pq(v,.9),max(v)))
            print('   strokes',sum(x[9] for x in r)/m/hrs,'an hour; late',sum(x[10] for x in r)/m/hrs,'; why',{a:round(b/m/hrs,2) for a,b in sum((collections.Counter(x[11]) for x in r),collections.Counter()).items()})
            print('   stood longest:',sorted((x[7] for x in r),key=lambda w:-w[0])[:3]); print('   left standing at the end:',[(x[1],x[8][:3]) for x in r if x[8]][:8],sum(bool(x[8]) for x in r),'of',m)
            b=collections.Counter(); [b.update(x[12]) for x in r]; print('   at work %:',' '.join('%s %d'%(a,round(100*c/m)) for a,c in b.most_common()))
