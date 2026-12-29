# reads the lists of the text back, as whoever types them would, and compares every way with the table
import re,sys,h_geo,h_table as T
M=T.M; L=open(sys.argv[1] if len(sys.argv)>1 else 'table.txt').read().split('\n')
for i,l in enumerate(L):
    if l.startswith('**What `flow.rs` needs for it'): L=L[i+1:]; break
txt=[]                                                   # join continuation lines
for l in L:
    if l.startswith('  ') and txt: txt[-1]+=(' · ' if not re.match(r'  (-[\d.|]+-|→)',l) and '·' in txt[-1] and not txt[-1].startswith(('**Rail `','**Cups `river')) and not re.match(r'  `road|  `row',l) else ' ')+l.strip()
    else: txt.append(l)
got={}
num=lambda s: float(s.split('|')[0])
def put(i,a,b,m): 
    assert i not in got,('twice',i); got[i]=(a,b,round(m,1))
def chain(s,name):
    s=re.sub(r' \([-\d.]+,[-\d.]+\)','',s); p=re.split(r'\s-([\d.|]+)-\s',s.strip()); J=p[0::2]; m=p[1::2]
    for k in range(len(m)): put(name(k,J[k].strip(),J[k+1].strip()),J[k].strip(),J[k+1].strip(),num(m[k]))
for l in txt:
    h=re.match(r'\*\*(Rail|Cups) `(\w+)\.([^`]*)`',l)
    if h:
        ring=h.group(2); body=l.split(' round): ',1)[1]
        if ring=='square': chain(body,lambda k,a,b:f'square.{k+1}'); continue
        def nm(k,a,b,ring=ring):
            if ring=='river':
                return 'river.'+('slot' if b=='cup@old' else b[4:] if b.startswith('cup@') else b[:-4]+'.on')
            x=b.strip('@'); x=re.sub(r'^(R7|G|S|F|Q)\.','',x); return f'{ring}.{x}'+('.on' if b.endswith('@') else '')
        chain(body,nm); continue
    if l.startswith(('**Rail, sidings','**the same, tables','**the same, cradles','**Cups, spurs')):
        cup=l.startswith('**Cups'); body=re.sub(r'^\*\*.*?\): ','',l) if 'metres in, out' in l or cup else l.split('**: ',1)[1]
        for x in re.split(r' · |  ',body):
            m=re.match(r'\s*([\w.]+) ([\d.|]+), ([\d.|]+)',x)
            if m: s=m.group(1); put('in.'+s,('cup@' if cup else '@')+s,s,num(m.group(2))); put('out.'+s,s,s+('@cup' if cup else '@'),num(m.group(3)))
        continue
    if l.startswith('**Drop, on the stroke'):
        for k in (1,2,3,4):
            for u,d in ((14,7),(7,0),(0,-7)): put(f'pier{k}.{u}',f'P{k}.{u}',f'P{k}.{d}',7.0)
        continue
    if l.startswith('**Drop, rows') or l.startswith('**Drop, roads'):
        for r,body in re.findall(r'`(row\d|road\d)`:\s+(.*?)(?=\s·?\s*`ro|$)',l):
            body=body.strip(' ·'); row=r.startswith('row'); R=h_geo.ROWS[int(r[3:])] if row else h_geo.ROADS[int(r[4:])][1]
            fl=[-x[1] for x in R]; first=None if row else 'in.'+R[0][2]
            def nm(k,a,b,r=r,row=row,fl=fl,first=first,n=len(fl)):
                if k==0: return f'{r}.in' if row else first
                return f'{r}.{fl[k-1]}' if (row or k<n) else f'{r}.end'
            chain(body,nm)
        continue
    m=re.match(r'\*\*(\w+), the others.*?\): (.*)',l)
    if m:
        for x in m.group(2).split(' · '):
            y=re.match(r'\s*([\w.]+) ([^\s>]+)>(\S+) ([\d.|]+) f(-?\d+)(?: \((.*)\))?',x)
            assert y,x; put(y.group(1),y.group(2),y.group(3),num(y.group(4)))
bad=0; key=lambda n:T.nm(n)
for w in M.W:
    if w['id'] not in got: print('missing',w['id']); bad+=1; continue
    a,b,m=got[w['id']]; x,y=T.lab(w); x0,y0=T.nm(w['a']),T.nm(w['b'])
    if a not in (x,x0) or b not in (y,y0) or abs(m-w['m'])>.06: print('differs',w['id'],got[w['id']],(x,y,w['m'])); bad+=1
print(len(M.W),'ways in the table,',len(got),'read out of the text,',bad,'wrong;',[i for i in got if i not in M.WID][:9])
