import re,os,sys,glob
R='trial'; B='/home/user/RustandBloom/rust/crates/bloom_mill/src'
defs={}
def scan(p):
    s=open(p).read()
    for m in re.finditer(r'fn\s+(\w+)\s*(?:<[^(]*?>)?\(',s):
        i=m.end(); d=1; j=i
        while d and j<len(s):
            c=s[j]
            if c in '([{': d+=1
            elif c in ')]}': d-=1
            j+=1
        a=s[i:j-1]
        # split at top level
        parts=[];d=0;cur='';ang=0
        for k,c in enumerate(a):
            if c in '([{': d+=1
            if c in ')]}': d-=1
            if c=='<': ang+=1
            if c=='>' and a[k-1]!='-': ang-=1
            if c==',' and d==0 and ang==0: parts.append(cur);cur=''
            else: cur+=c
        if cur.strip(): parts.append(cur)
        slf = bool(parts) and re.match(r'\s*(&\s*(\'\w+\s+)?(mut\s+)?|mut\s+)?self\b',parts[0]) is not None
        defs.setdefault(m.group(1),set()).add((len(parts)-(1 if slf else 0),slf,os.path.basename(p)))
for p in glob.glob(R+'/life/**/*.rs',recursive=True)+glob.glob(B+'/**/*.rs',recursive=True)+glob.glob('/home/user/RustandBloom/rust/crates/bloom_core/src/droid/*.rs')+glob.glob('/home/user/RustandBloom/rust/crates/bloom_core/src/world/*.rs')+glob.glob('/home/user/RustandBloom/rust/crates/bloom_core/src/civ/*.rs')+glob.glob('/home/user/RustandBloom/rust/crates/bloom_core/src/*.rs')+glob.glob('/home/user/RustandBloom/rust/crates/bloom_core/src/body/*.rs'): scan(p)
def strip(s):
    s=re.sub(r'"(?:\\.|[^"\\])*"','""',s); s=re.sub(r"'(?:\\.|[^'\\])'","' '",s); return re.sub(r'//[^\n]*','',s)
for f in sys.argv[1:]:
    s=strip(open(f).read())
    for m in re.finditer(r'(\bself|\bm|\bs|\bw|\bf|works|flow|soc)\s*\.\s*(\w+)\s*\(',s):
        n=m.group(2); i=m.end(); d=1; j=i
        while d and j<len(s):
            c=s[j]
            if c in '([{': d+=1
            elif c in ')]}': d-=1
            j+=1
        a=s[i:j-1]; d=0; k=0; cnt=0; bars=0; cur=''
        for c in a:
            if c in '([{': d+=1
            if c in ')]}': d-=1
            if c=='|' and d==0: bars^=1
            if c==',' and d==0 and not bars: cnt+=1; cur=''
            else: cur+=c
        cnt+= 1 if cur.strip() else 0
        line=s[:m.start()].count('\n')+1
        if n not in defs:
            if m.group(1) in('self','soc'): print(f'{f}:{line}: no fn {n}')
            continue
        if not any(q[0]==cnt and q[1] for q in defs[n]): print(f'{f}:{line}: {m.group(1)}.{n} has {cnt} args; defined with',sorted(defs[n])[:4])
