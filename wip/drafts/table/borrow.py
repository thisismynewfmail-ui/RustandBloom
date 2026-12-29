#!/usr/bin/env python3
"""A call that has a hand of its own by reference and asks the same struct for something else besides: the hand is taken out for that long."""
import re,sys
def balanced(s,i):
    d=0; k=i; q=False
    while k<len(s):
        c=s[k]
        if q:
            if c=='\\': k+=1
            elif c=='"': q=False
        elif c=='"': q=True
        elif c in '([{': d+=1
        elif c in ')]}':
            d-=1
            if d==0: return k
        k+=1
    raise SystemExit('unbalanced')
def run(p):
    s=open(p).read(); out=[]; i=0; n=0
    pat=re.compile(r'\bs\.(?:by|to|carries|fetches|puts_back|wait|home|over|take|give)\(')
    while True:
        m=pat.search(s,i)
        if not m: out.append(s[i:]); break
        e=balanced(s,m.end()-1)
        call=s[m.start():e+1]
        h=re.search(r'&mut self\.(l|r|bow|h|key)\b',call)
        if h and re.search(r'(?<!mut )self\.[a-z_]+\(',call) and s[e+1:e+2]==';':
            out.append(s[i:m.start()]); w=h.group(1)
            out.append('{ let mut h = self.%s; %s; self.%s = h; }'%(w,call.replace('&mut self.%s'%w,'&mut h',1),w))
            i=e+2; n+=1
        else:
            out.append(s[i:m.end()]); i=m.end()
    open(p,'w').write(''.join(out)); print(p.split('/')[-1],n)
for p in sys.argv[1:]: run(p)
