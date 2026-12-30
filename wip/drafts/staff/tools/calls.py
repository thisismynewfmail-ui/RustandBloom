#!/usr/bin/env python3
# calls.py <root rust/crates> files..: for every call `x.name(..)` and `path::name(..)` in these files: is there a function of that name with so many arguments, and may one see it from there?
import re,os,sys
root=sys.argv[1]; files=sys.argv[2:]
src={}
for r in ['bloom_core/src','bloom_godot/src','bloom_mill/src','bloom_arms/src']:
    for d,_,fs in os.walk(os.path.join(root,r)):
        for f in fs:
            if f.endswith('.rs'): p=os.path.relpath(os.path.join(d,f),root); src[p]=open(os.path.join(d,f)).read()
def blank(t):
    # strings, chars and comments away (same length)
    out=[];i=0;n=len(t)
    while i<n:
        c=t[i]
        if t.startswith('//',i):
            j=t.find('\n',i); j=n if j<0 else j; out.append(' '*(j-i)); i=j; continue
        if c=='"':
            j=i+1
            while j<n and t[j]!='"': j+=2 if t[j]=='\\' else 1
            out.append('"'+'s'*(j-i-1)+'"'); i=j+1; continue
        if c=="'" :
            m=re.match(r"'(\\.[^']*|[^'\\])'",t[i:i+12])
            if m: out.append("'"+'c'*(len(m[0])-2)+"'"); i+=len(m[0]); continue
        out.append(c); i+=1
    return ''.join(out)
B={p:blank(t) for p,t in src.items()}
def close(t,i):
    d=0
    while i<len(t):
        c=t[i]
        if c in '([{': d+=1
        elif c in ')]}':
            d-=1
            if d==0: return i
        i+=1
    return len(t)-1
def args(s):
    v=[];d=0;a=0;cur=''
    i=0
    while i<len(s):
        c=s[i]
        if c in '([{': d+=1
        elif c in ')]}': d-=1
        elif c=='|' and d==0:
            # a closure: its parameters have commas of their own
            j=s.find('|',i+1)
            if j>0 and (cur.strip()=='' or cur.strip()=='move'): cur+=s[i:j+1]; i=j+1; continue
        elif c=='<' and re.search(r'::$',cur): 
            k=i;e=0
            while k<len(s):
                if s[k]=='<': e+=1
                if s[k]=='>': 
                    e-=1
                    if e==0: break
                k+=1
            cur+=s[i:k+1]; i=k+1; continue
        if c==',' and d==0: v.append(cur); cur=''
        else: cur+=c
        i+=1
    if cur.strip(): v.append(cur)
    return v
def params(s):
    v=[];d=0;cur=''
    for i,c in enumerate(s):
        if c in '([{<': d+=1
        elif c in ')]}': d-=1
        elif c=='>' and s[i-1]!='-': d-=1
        if c==',' and d==0: v.append(cur); cur=''
        else: cur+=c
    if cur.strip(): v.append(cur)
    return v
defs={}
for p,t in B.items():
    for m in re.finditer(r'((?:pub(?:\([^)]*\))?\s+)?)(?:const\s+|unsafe\s+|async\s+)*fn\s+([A-Za-z_]\w*)\s*',t):
        i=m.end()
        if i<len(t) and t[i]=='<':
            d=0
            while True:
                if t[i]=='<': d+=1
                if t[i]=='>' and t[i-1]!='-':
                    d-=1
                    if d==0: i+=1; break
                i+=1
        if i>=len(t) or t[i]!='(': 
            while i<len(t) and t[i] in ' \n': i+=1
            if i>=len(t) or t[i]!='(': continue
        j=close(t,i); ps=params(t[i+1:j])
        me=bool(ps) and re.match(r"\s*(&\s*('\w+\s+)?)?(mut\s+)?self\b",ps[0]) is not None
        defs.setdefault(m[2],[]).append((p,m[1].strip(),me,len(ps)-(1 if me else 0),t.count('\n',0,m.start())+1))
def modpath(p):
    q=p.split('/src/')[1][:-3].split('/')
    return tuple(x for x in q if x not in ('mod','lib'))
def crate(p): return p.split('/')[0]
def sees(frm,d):
    p,vis,_,_,_=d
    if crate(p)!=crate(frm): return vis=='pub'
    if vis in('pub','pub(crate)'): return True
    a=modpath(p); f=modpath(frm)
    if vis=='': return f[:len(a)]==a
    if vis=='pub(super)': return f[:len(a)-1]==a[:-1]
    m=re.match(r'pub\(in\s+([\w:]+)\)',vis)
    if m:
        q=tuple(x for x in m[1].split('::') if x!='crate'); return f[:len(q)]==q
    return True
STD=set(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'std.txt')).read().split())
for f in files:
    f=os.path.relpath(f,root) if os.path.isabs(f) else f
    t=B[f]; said=set()
    local=set(re.findall(r'\blet\s+(?:mut\s+)?(\w+)\s*(?::[^=]+)?=\s*(?:move\s*)?\|',t))|set(re.findall(r'(\w+)\s*:\s*(?:&mut\s+|&\s*)?(?:impl|dyn)\s+Fn',t))
    for m in re.finditer(r'(\.|::|(?<![\w.:!#]))([a-z_]\w*)\s*(?:::<[^>()]*>)?\(',t):
        k,n=m[1],m[2]
        if n in ('if','match','while','for','fn','return','in','move','let','as','loop','else','mut','pub','derive','cfg','allow','serde','test','dyn','crate','super','unsafe'): continue
        if re.search(r'\bfn\s+$',t[:m.start(2)][-12:]): continue
        i=m.end()-1; j=close(t,i); a=len(args(t[i+1:j]))
        line=t.count('\n',0,m.start())+1
        ds=defs.get(n,[])
        if not ds:
            if n not in STD and n not in local: said.add((line,n,a,'there is no such function'))
            continue
        if n in local and k=='': continue
        want=[d for d in ds if (d[2] if k=='.' else True)]
        fits=[d for d in want if d[3]==a or (k=='::' and d[2] and d[3]+1==a)]
        if not fits:
            if n in STD: continue
            said.add((line,n,a,'takes '+'/'.join(sorted({str(d[3]) for d in want or ds}))+' ('+', '.join(sorted({d[0] for d in (want or ds)}))[:160]+')')); continue
        if not any(sees(f,d) for d in fits) and n not in STD:
            said.add((line,n,a,'is not to be seen from here: '+', '.join(f'{d[0]}:{d[4]} {d[1] or "private"}' for d in fits)[:220]))
    for x in sorted(said): print(f'{f}:{x[0]}: {x[1]}({x[2]}) {x[3]}')
