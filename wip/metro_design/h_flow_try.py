import h_flow,sys,time,collections,statistics as st
k=int(sys.argv[1]) if len(sys.argv)>1 else 0; seed=int(sys.argv[2]) if len(sys.argv)>2 else 1; hrs=float(sys.argv[3]) if len(sys.argv)>3 else 3; harm=(sys.argv[4]=='1') if len(sys.argv)>4 else False
kw=dict(x.split('=') for x in sys.argv[5:]); kw={a:float(b) if '.' in b else int(b) for a,b in kw.items()}
t=time.time(); s=h_flow.Sim(bool(k),seed,hrs,harm=harm,**kw); s.run(); print('ran',round(time.time()-t,1),'s, events',s.n,'frames',s.F0,'places',s.places)
H=hrs
print({a:round(b/H,1) for a,b in sorted(s.done.items())})
print('made',{a:round(b/H,1) for a,b in sorted(s.made.items()) if not a.startswith('begun')})
for a,v in sorted(s.occ.items()): print('  %-46s mean %5.1f max %4d last %4d'%(a,st.mean(v),max(v),v[-1])) if v else None
for a,v in sorted(s.T.items()):
    v=sorted(x for x in v if x>0)
    if v: print('  %-46s n %4d median %5.1f  p90 %5.1f max %5.1f'%(a,len(v),v[len(v)//2],v[int(.9*(len(v)-1))],v[-1]))
print('busy %',{i:round(100*b/s.END) for i,b in sorted(s.busy.items(),key=lambda x:-x[1])})
print('stood longest',s.worst,'moves',s.moves,'late',s.late); print('stuck',s.stuck[:20],len(s.stuck))
print('late, why',dict(s.why))
