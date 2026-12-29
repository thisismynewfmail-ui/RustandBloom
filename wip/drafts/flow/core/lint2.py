import re,os,sys,glob
R='trial'; vis={}
for p in glob.glob(R+'/life/**/*.rs',recursive=True):
    s=open(p).read(); 
    # leave out the tests
    k=s.find('#[cfg(test)]\nmod tests'); s=s if k<0 else s[:k]
    for m in re.finditer(r'^( *)((?:pub(?:\([^)]*\))?\s+)?)(?:const\s+)?fn\s+(\w+)',s,re.M):
        vis.setdefault(m.group(3),[]).append((m.group(2).strip(),os.path.relpath(p,R+'/life'),len(m.group(1))))
def inmill(p): return p.startswith('mill/')
for f in sys.argv[1:]:
    s=re.sub(r'//[^\n]*','',open(f).read())
    me='mill/'+f if f not in('scrap.rs',) else f
    if f=='look_add.rs': me='mill/look.rs'
    for m in re.finditer(r'(?:\bself|\bm|\bs|soc|works|mills)\s*\.\s*(\w+)\s*\(',s):
        n=m.group(1); d=vis.get(n)
        if not d: continue
        ok=False
        for v,p,_ in d:
            if p==me: ok=True
            elif v=='pub' or v=='pub(crate)': ok=True
            elif v=='pub(in crate::life)': ok=True
            elif v=='pub(super)':
                if '/' not in p: ok=True      # life::x -> seen in life and below
                elif os.path.dirname(p)==os.path.dirname(me): ok=True
                elif p.startswith('mill/') and me.startswith('mill/'): ok=True
        if not ok: print(f"{f}:{s[:m.start()].count(chr(10))+1}: {n} is not to be seen from there: {d[:3]}")
