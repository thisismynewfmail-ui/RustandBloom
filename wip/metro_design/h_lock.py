import h_flow,sys,heapq,collections
import h_hold
name=sys.argv[1]; k=int(sys.argv[2]); hrs=float(sys.argv[3]) if len(sys.argv)>3 else 8
l=dict(h_hold.CASES)[name]; s=h_flow.Sim(bool(k),77,hrs,harm=False,cradles=48)
def hold():
    for c in l: s.halt[c]+=1
def let():
    for c in l:
        s.halt[c]-=1
        if c in s.S: s.check(c)
s.at(2*3600,hold); s.at(4*3600,let); s.run()
print('ring7',s.on('ring7'),'square',s.on('square'),'ring0',s.on('ring0'),'floor',s.on('floor'),'wheels',{n:sum(x is not None for x in v.hook) for n,v in s.wh.items()},'keep',{i:len(s.S[i]['keep']) for i in('hang.a','hang.b','hang.c')},'P',s.hung(),'F',sum(x['k']=='F' for x in s.tok.values()))
old=[]
for w in s.W.values():
    if w.q and s.now-w.q[0][1]>300 and not w.id.startswith(('to.seat','fan.')):
        t=w.q[0][0]; K=s.tok[t]; b=w.b
        if b in s.S: S=s.S[b]; why='station run=%s keep=%d ready=%s cr=%s halt=%s'%(S['run'],len(S['keep']),S.get('ready'),S.get('cr'),s.halt[b])
        else: n=s.switch(t,b,w); why='next=%s q/owed/cap=%s full=%s'%(n and n.id,n and (len(n.q),n.owed,n.cap),n and n.ring and s.full(n.ring))
        old.append((round(s.now-w.q[0][1]),w.id,w.a,'>',w.b,'q%d/%d'%(len(w.q),w.cap),K['k'],K.get('let') or K.get('kind'),'done',K.get('done'),'to',K.get('to'),'|',why))
for o in sorted(old,key=lambda x:-x[0])[:26]: print(*o)
print('coming',{a:b for a,b in s.coming.items() if b},'seat',s.seat,'edge',s.edge,'halt',dict(+s.halt))
