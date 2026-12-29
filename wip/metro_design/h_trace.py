# one person from the scales to the lamp, and one with an A from the scales to the fire: minute by minute, out of the model
import h_flow,heapq,sys,set3
def follow(kuro,seed,kind=None,let=None,start=5400):
    s=h_flow.Sim(kuro,seed,6,harm=False); me=None; log=[]; nx=start; last=None
    if kind: s.at(start,lambda:(s.fetch.appendleft(('weigh.a',kind)),s.check('weigh.a')))
    while s.ev and s.ev[0][0]<=s.END:
        t,_,f,a=heapq.heappop(s.ev); s.now=t; f(*a)
        if t<nx: continue
        nx=t+1.0
        if me is None:
            c=[k for k in s.tok.values() if k['k']=='S' and k['born']>=start and (k.get('order')==kind if kind else not k.get('order'))]
            if c: me=min(k['born'] for k in c)
            continue
        c=[k for k in s.tok.values() if abs(k['born']-me)<1e-6 and k['k'] in('S','P','T')]
        if not c:
            if log: log.append((t-me,'gone')); break
            continue
        k=c[0]
        if let and k['k']=='P' and k.get('let') not in(None,let) : return None
        if k.get('at')!=last: last=k.get('at'); log.append((t-me,last))
    return log,s,me
fmt=lambda x:'%d:%02d'%(x//60,x%60)
if __name__=='__main__':
    for kind in ('hound','lantern'):
        r=follow(False,11,kind=kind); L=r[0]; print(kind,' | '.join(f'{fmt(t)} {p}' for t,p in L if not str(p).startswith(('ring7.','shaft','floor'))))
    n=0
    for seed in range(20,60):
        r=follow(False,seed,let='A')
        if r and len(r[0])>30:
            L=r[0]; print('an A, seed',seed,' | '.join(f'{fmt(t)} {p}' for t,p in L if not str(p).startswith(('ring7.','floor')))); n+=1
            if n>2: break
