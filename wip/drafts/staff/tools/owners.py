#!/usr/bin/env python3
# owners.py base commit: which files of a commit the gate would not take from me
import fnmatch,subprocess,sys
S='/tmp/claude-0/s/988394540130/scratchpad'; C=S+'/copy/staff'
OWN=[l.split() for l in open(S+'/tb/owners.txt') if l.strip() and not l.startswith('#')]
for l in subprocess.run(['git','diff','--numstat',sys.argv[1],sys.argv[2]],cwd=C,capture_output=True,text=True).stdout.split('\n'):
    v=l.split('\t')
    if len(v)!=3: continue
    w=next((q[1:] for q in OWN if fnmatch.fnmatch(v[2],q[0])),['*'])
    few=v[0].isdigit() and int(v[0])<=20 and int(v[1])<=6
    ok=w==['*'] or 'staff' in w or (w!=['-'] and few)
    print('ok ' if ok else 'NO ',v[0],v[1],v[2],' '.join(w) if 'staff' not in w else '')
