import fnmatch,subprocess
S='/tmp/claude-0/s/988394540130/scratchpad/'; C=S+'copy/order'
o=[l.split() for l in open(S+'tb/owners.txt') if l.strip() and not l.startswith('#')]
subprocess.run(['git','-C',C,'add','-A','-N'])
for l in subprocess.run(['git','-C',C,'diff','HEAD','--numstat'],capture_output=True,text=True).stdout.splitlines():
    a,d,f=l.split('\t')
    w=next((x for x in o if fnmatch.fnmatch(f,x[0])),None)
    ok='order' in (w[1:] if w else []) or (w and w[0]=='*')
    small=int(a)<=20 and int(d)<=6
    print(('ok   ' if ok else 'small' if small else 'NOT  '),a,d,f,'' if ok else w)
subprocess.run(['git','-C',C,'reset','-q'])
