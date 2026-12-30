# which methods a file calls on the stage and on the society, and whether they are to be had from there
import re,sys,os,collections
root,files=sys.argv[1],sys.argv[2:]
defs=collections.defaultdict(list)
for d,_,fs in os.walk(root):
    for f in fs:
        if not f.endswith('.rs'): continue
        p=os.path.join(d,f); cur=None
        for n,l in enumerate(open(p,errors='ignore'),1):
            m=re.match(r'^(\s*)impl(?:<[^>]*>)?\s+(?:[\w:]+\s+for\s+)?(?:super::\w+::|crate::[\w:]+::|super::)*(\w+)(?:<[^>]*>)?\s*\{',l)
            if m: cur=(m.group(2),len(m.group(1))); continue
            if cur and len(l)-len(l.lstrip())==cur[1] and l.strip()=='}': cur=None; continue
            m=re.match(r'^\s*(pub(?:\([^)]*\))?\s+)?(?:const\s+|unsafe\s+)?fn\s+(\w+)',l)
            if m: defs[m.group(2)].append((cur[0] if cur else '-',(m.group(1) or '').strip(),os.path.relpath(p,root),n))
def reach(vis,where,frm):
    if vis=='pub' or vis=='pub(crate)' or where==frm: return True
    a=where[:-3].split('/'); b=frm[:-3].split('/')
    if a[-1]=='mod': a=a[:-1]
    if b[-1]=='mod': b=b[:-1]
    if vis=='': return b[:len(a)]==a
    if vis=='pub(super)': return b[:len(a)-1]==a[:-1]
    m=re.match(r'pub\(in crate::([\w:]+)\)',vis)
    if m: c=m.group(1).split('::'); return b[:len(c)]==c
    return False
for f in files:
    t=open(os.path.join(root,f)).read()
    for recv,ty in ((r'self(?:\.soc)?|st(?:\.soc)?','?'),):
        for m in sorted(set(re.findall(r'\b(?:self|st)((?:\.soc|\.unsaid)?)\.(\w+)\(',t))):
            ty={'':None,'.soc':'Society','.unsaid':'Unsaid'}[m[0]]
            v=defs.get(m[1],[])
            own=[x for x in v if (ty is None and x[0] in('Stage','Society','Hers','Work','Joints','-') or x[0]==ty)]
            if not own: print(f'{f}: {m[0]}.{m[1]}: nobody has that ({[x[0] for x in v][:4]})'); continue
            if not any(reach(x[1],x[2],f) for x in own): print(f'{f}: {m[0]}.{m[1]}: not to be had from there: {own[:3]}')
