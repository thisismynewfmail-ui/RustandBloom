import re
t=open('/tmp/claude-0/s/988394540130/scratchpad/mill/house2/falls.txt').read().split('\n')
for i,l in enumerate(t):
    if l.startswith('==='): print(l)
    m=re.match(r'feet (-?\d+): (\d+)',l)
    if m:
        y=int(m.group(1)); pts=[]
        for r in t[i+1:i+40]:
            q=re.match(r'(\d\d) (.*)',r)
            if not q: break
            for x,c in enumerate(q.group(2)):
                if c=='!': pts.append((x,int(q.group(1))))
        print('feet',y,pts)
