# sub.py <file> : reads pairs out of a python list on stdin: [(old, new), ..]; every old has to be there exactly once
import sys,ast
f=sys.argv[1]; s=open(f).read(); bad=0
ns={}
exec(sys.stdin.read(),ns)
for a,b in ns['P']:
    n=s.count(a)
    if n!=1: print(f'!! {f}: {n} times: {a[:110]!r}'); bad=1; continue
    s=s.replace(a,b,1)
if not bad: open(f,'w').write(s); print('ok',f,len(ns['P']))
sys.exit(bad)
