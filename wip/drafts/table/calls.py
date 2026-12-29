import re,glob,os,sys
os.chdir('/tmp/claude-0/s/988394540130/scratchpad/copy/table/rust/crates/bloom_mill/src')
def close(t,i):
    # index after the closing bracket that matches the one before i
    d=1;instr=False
    while d and i<len(t):
        c=t[i]
        if instr:
            if c=='\\': i+=1
            elif c=='"': instr=False
        elif c=='"': instr=True
        elif c=="'" and i+2<len(t) and (t[i+2]=="'" or t[i+1]=='\\'):
            i=t.index("'",i+2 if t[i+1]!='\\' else i+3)
        elif c=='/' and t[i:i+2]=='//':
            i=t.index('\n',i)
        elif c in '([{': d+=1
        elif c in ')]}': d-=1
        i+=1
    return i
def split(a,angle):
    parts=[];cur='';d=0;k=0;instr=False
    while k<len(a):
        c=a[k]
        if instr:
            cur+=c
            if c=='\\': k+=1; cur+=a[k]
            elif c=='"': instr=False
        else:
            if c=='/' and a[k:k+2]=='//':
                e=a.find('\n',k); k=len(a) if e<0 else e; continue
            if c=='"': instr=True
            if c in '([{' or (angle and c=='<'): d+=1
            if c in ')]}' or (angle and c=='>' and a[k-1]!='-'): d-=1
            if not angle and c=='|' and d==0 and (cur.strip() in ('','move','&') ):
                if a[k+1]=='|': cur+='||'; k+=2; continue
                e=a.index('|',k+1); cur+=a[k:e+1]; k=e+1; continue
            if c==',' and d==0: parts.append(cur); cur=''
            else: cur+=c
        k+=1
    if cur.strip(): parts.append(cur)
    return parts
defs={}
def of(t):
    o={}
    for m in re.finditer(r'\bfn ([a-z_0-9]+)\s*(<[^>(]*>)?\s*\(',t):
        e=close(t,m.end()); a=split(t[m.end():e-1],True)
        isself=bool(a and re.match(r"\s*&?('[a-z]+ )?(mut )?self\s*$",a[0]))
        o.setdefault(m[1],[]).append((len(a)-isself,isself))
    return o
for f in glob.glob('*.rs')+['station/mod.rs','station/idle.rs','station/dock.rs','station/cradle.rs','station/cradle_asks.rs','station/throat.rs']:
    for k,v in of(open(f).read()).items(): defs.setdefault(k,[]).extend((f,)+x for x in v)
skip=set('len iter push contains max min rev clone into find map get position extend is_empty then abs clamp rem_euclid sin cos to_radians normalize lerp dot cross length'.split())
for f in sys.argv[1:] or ['fitting','round','crossing','usher','clasp','clasp_score','cradle','cradle_asks']:
    t=open(f'station/{f}.rs').read(); own=of(t); local=set(re.findall(r'let (?:mut )?([a-z_][a-z_0-9]*)(?:: [^=;]+)? = (?:move )?\|',t))
    local|=set(re.findall(r'([a-z_]+): &(?:dyn|mut dyn|impl) Fn',t))
    for m in re.finditer(r'(\.|\b)([a-z_][a-z_0-9]*)\(',t):
        dot=m[1]=='.'; name=m[2]
        if not dot and name in local: continue
        if t[max(0,m.start()-3):m.start()]=='fn ' or name in ('if','match','while','for','in','return','matches','format','vec','panic','move','as','let','else','loop','crate','super','impl','dyn','mut','ref','const'): continue
        line=t[:m.start()].count('\n')+1
        l=t.rfind('\n',0,m.start())+1
        if '//' in t[l:m.start()]: continue
        d=[x for x in defs.get(name,[]) ]+[(f,)+x for x in own.get(name,[])]
        if not d:
            if name in skip or not dot: continue
            continue
        try: n=len(split(t[m.end():close(t,m.end())-1],False))
        except Exception as e: print(f,line,name,'?',e); continue
        if dot:
            ok=any(x[1]==n and x[2] for x in d) or not any(x[2] for x in d)
        else:
            path=t[max(0,m.start()-2):m.start()]=='::'
            ok=any(x[1]==n and not x[2] or (x[2] and path and x[1]+1==n) for x in d) or not any(not x[2] for x in d)
        if not ok and name not in skip: print(f,line,name,n,'wants',sorted(set((x[0],x[1]) for x in d if x[2]==dot))[:4],t[m.end():m.end()+70].replace('\n',' '))
