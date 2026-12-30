#!/usr/bin/env python3
# fields.py <root> files..: every `.name` that is no call, and every `Kind::Variant` and path in `use`: is there such a thing, and may one see it from there?
import re,os,sys
sys.argv=[sys.argv[0]]+sys.argv[1:]
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'calls.py')).read().split("STD=set(")[0])
fields={}; variants={}; types={}; consts={}; mods=set()
for p,t in B.items():
    for m in re.finditer(r'(pub(?:\([^)]*\))?\s+)?(struct|enum)\s+([A-Z]\w*)(?:<[^>{(;]*>)?\s*(?:where[^{]*)?([{(;])',t):
        types.setdefault(m[3],[]).append((p,(m[1] or '').strip()))
        if m[4]!='{': continue
        i=m.end()-1; body=t[i+1:close(t,i)]
        if m[2]=='struct':
            for x in params(body):
                q=re.match(r'\s*(?:#\[[^\]]*\]\s*)*(pub(?:\([^)]*\))?\s+)?([a-z_]\w*)\s*:',x)
                if q: fields.setdefault(q[2],[]).append((p,(q[1] or '').strip(),False,0,0))
        else:
            for x in params(body):
                q=re.match(r'\s*(?:#\[[^\]]*\]\s*)*([A-Z]\w*)',x)
                if q: variants.setdefault(m[3],set()).add(q[1])
                for y in re.finditer(r'([a-z_]\w*)\s*:',x): fields.setdefault(y[1],[]).append((p,'pub',False,0,0))
    for m in re.finditer(r'(pub(?:\([^)]*\))?\s+)?(?:const|static)\s+(?:mut\s+)?([A-Z]\w*)\s*:',t): consts.setdefault(m[2],[]).append((p,(m[1] or '').strip()))
G='x y z w translation matrix3 x_axis y_axis z_axis 0 1 2 3 await'.split()
for f in files:
    t=B[f]
    for m in re.finditer(r'(?<!\.)\.([a-z_]\w*)\b(?!\s*(?:\(|::<|!))',t):
        n=m[1]; line=t.count('\n',0,m.start())+1
        if n in G: continue
        ds=fields.get(n)
        if not ds: print(f'{f}:{line}: .{n} there is no such field'); continue
        if not any(sees(f,d) for d in ds): print(f'{f}:{line}: .{n} is not to be seen from here: '+', '.join(sorted({f"{d[0]} {d[1] or chr(112)+"rivate"}" for d in ds}))[:200])
    for m in re.finditer(r'\b([A-Z]\w*)::([A-Z]\w*)\b(?!\s*(?:::))',t):
        a,b=m[1],m[2]; line=t.count('\n',0,m.start())+1
        if a in variants and b not in variants[a] and not any(b==c for c in consts): print(f'{f}:{line}: {a}::{b} there is no such variant')
    # names of types that nobody brings in
    for m in re.finditer(r'\bNew\b',t): pass
