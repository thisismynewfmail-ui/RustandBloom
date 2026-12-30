import os
S='/tmp/claude-0/s/988394540130/scratchpad/'
def tab(b,extra=()):
    R=S+'tb/res/'+b+'/'; ok=set(); bad={}
    if os.path.isdir(R):
        for f in os.listdir(R):
            if f.endswith('.out') or f.endswith('.again'): continue
            h=open(R+f,errors='replace').readline().strip()
            if h.startswith('ok'): ok.add(f)
            else: bad[f]=h[:20]
    for e in extra:
        if not os.path.exists(S+'mill/heads/day3/'+e): continue
        for l in open(S+'mill/heads/day3/'+e):
            if l.startswith('test ') and ('... ok' in l or '... FAILED' in l):
                n=l.split()[1].replace('::','.')
                if '... ok' in l: ok.add(n); bad.pop(n,None)
                else: bad[n]='FAILED'
    return ok,bad
A=tab('bin.1798566666.6973306040',['counts2.log']); B=tab('bin.1798572282.7494645010',['five.log','n3.log']); C=tab('bin.1798577785.2055956900',['nine.log','looks5.log'])
for n,(ok,bad) in (('upload 3a447a6',A),('a25ab62',B),('newest',C)): print(n,len(ok),'ok;',bad)
u=A[0]|B[0]|C[0]; print('seen green on one of the three:',len(u))
mine=('life.doing','life.comedown','life.attended','life.berth','civ.land','civ.lately','save','life.double','life.mill.proofs','life.society','life.recall','life.made')
print('green after the last piece:',len(B[0]|C[0]), sorted(x for x in (B[0]|C[0]) if x.startswith(('life.comedown','civ.land','save','life.double','life.mill.proofs','life.society','life.recall'))))
allbad=set(A[1])|set(B[1])|set(C[1]); print('never green:',[x for x in allbad if x not in u])
