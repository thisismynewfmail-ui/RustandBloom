#!/usr/bin/env python3
# deep.py <pid>: how deep each thread of a running program has been into its stack so far (what it has touched stays with it)
import sys,re,os
def look(pid):
    maps=[]
    cur=None
    for l in open(f'/proc/{pid}/smaps'):
        m=re.match(r'^([0-9a-f]+)-([0-9a-f]+) (\S+) \S+ \S+ \S+\s*(.*)$',l)
        if m: cur=[int(m[1],16),int(m[2],16),m[3],m[4].strip(),0,0]; maps.append(cur)
        elif l.startswith('Rss:'): cur[4]=int(l.split()[1])
        elif l.startswith('Private_Dirty:'): cur[5]=int(l.split()[1])
    out=[]
    for t in os.listdir(f'/proc/{pid}/task'):
        try:
            name=open(f'/proc/{pid}/task/{t}/comm').read().strip()
            s=open(f'/proc/{pid}/task/{t}/syscall').read().split()
            sp=int(s[-2],16) if s[0]!='running' else None
        except OSError: continue
        if sp is None: out.append((name,t,None)); continue
        for a,b,p,w,r,d in maps:
            if a<=sp<b: out.append((name,t,(b-a)//1024,r,d,w)); break
    return out
for pid in sys.argv[1:]:
    print('pid',pid)
    for q in sorted(look(pid),key=lambda q:-(q[3] if q[2] else 0)): print('  ',q)
