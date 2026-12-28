import sys,json,os,re
old,new=sys.argv[1:3]; what=sys.argv[3:]
def lines(d,n):
    p=f'{d}/{n}.txt'; return open(p).read().split('\n')[:-1] if os.path.exists(p) else None
EMPTY=(None,0,0.0,False,'',[],{})
def walk(a,b,path,out):
    if isinstance(a,dict) and isinstance(b,dict):
        for k in a:
            if k not in b:
                if a[k] not in EMPTY: out.append((path+'.'+k,a[k],'gone'))
            else: walk(a[k],b[k],path+'.'+k,out)
        for k in b:
            if k not in a and b[k] not in EMPTY: out.append((path+'.'+k,'not there',b[k]))
    elif isinstance(a,list) and isinstance(b,list):
        if len(a)!=len(b): out.append((path+'[]',f'{len(a)} of them',f'{len(b)} of them')); return
        for i,(x,y) in enumerate(zip(a,b)):
            walk(x,y,f'{path}[{i}]' if len(a)<12 else path+'[..]',out)
            if len(out)>40: return
    elif a!=b: out.append((path,a,b))
def people(n):
    a,b=lines(old,n),lines(new,n)
    if a is None or b is None: print(f'{n}: nothing to compare'); return
    bad=0; kinds={}; ex=[]
    for i,(x,y) in enumerate(zip(a,b)):
        if x==y: continue
        o=[]; walk(json.loads(x),json.loads(y),'',o)
        if o:
            bad+=1
            for p,q,r in o:
                k=re.sub(r'\[\d+\]','[..]',p); kinds[k]=kinds.get(k,0)+1
            if len(ex)<6: j=json.loads(x); ex.append((i,j.get('given'),j.get('family'),j.get('role'),j.get('town'),[(p,str(q)[:60],str(r)[:60]) for p,q,r in o[:5]]))
    print(f'{n}: {bad} of {len(a)} people differ'+('' if len(a)==len(b) else f'; and there were {len(a)}, and are {len(b)}'))
    if bad:
        print('  in',', '.join(f'{k} {v}' for k,v in sorted(kinds.items(),key=lambda q:-q[1])[:24]))
        for e in ex: print('  ',*e[:5]); [print('       ',*q) for q in e[5]]
def rows(n,women=False):
    a,b=lines(old,n),lines(new,n)
    if a is None or b is None: print(f'{n}: nothing to compare'); return
    B=dict(l.split(' : ',1) if ' : ' in l else l.split(' :',1) for l in b); d=[]; w=0
    for l in a:
        k,v=l.split(' : ',1) if ' : ' in l else l.split(' :',1)
        if B.get(k)!=v:
            if women and ' woman ' in k and k.split()[0] in('shape','look'):
                # (grown women have new bodies, and are to have them. What is painted on them is what it was)
                p=lambda s:re.findall(r'painted=\w+',s)
                if p(v)==p(B.get(k,'')): w+=1; continue
            d.append(k)
    print(f'{n}: {len(d)} of {len(a)} differ'+(f' ({w} lines are the new bodies of women, which are wanted)' if w else '')); [print('   ',k) for k in d[:12]]
def course(n):
    a,b=lines(old,n),lines(new,n)
    if a is None or b is None: print(f'{n}: nothing to compare'); return
    f=next((i for i,(x,y) in enumerate(zip(a,b)) if x.split(' people')[0]!=y.split(' people')[0]),None)
    print(f'{n}: the same to the end, {len(a)} lines' if f is None else f'{n}: goes another way from line {f+1} of {len(a)} on: {a[f]}  |  {b[f]}')
for w in what:
    if w=='folk': people('folk'); a,b=lines(old,'lots'),lines(new,'lots'); print('lots:',len(set(a)-set(b)),'of',len(a),'differ,',len(set(b)-set(a)),'new'); a,b=lines(old,'towns'),lines(new,'towns'); print('towns:',sum(x!=y for x,y in zip(a,b)),'of',len(a),'differ')
    elif w=='days': course('days_hours'); people('days')
    elif w=='street': [ (course(f'street_{c}'),people(f'street_{c}_people')) for c in (0,2)]
    elif w=='looks': rows('looks',True)
    else: rows(w)
