import re,sys
R='/home/user/RustandBloom/rust/crates/'
P={'C/':R+'bloom_core/src/','M/':R+'bloom_core/src/life/mill/','B/':R+'bloom_mill/src/','G/':R+'bloom_godot/src/'}
t=open('/tmp/claude-0/s/988394540130/scratchpad/notes/metro/r_staff.md').read().split('\n')
seen=set()
for n,l in enumerate(t,1):
    cur=None
    for m in re.finditer(r'((?:[CMBG]/)[\w/]+\.rs)(?::(\d+))?|(?<![\w.])([a-z_]+\.rs):(\d+)|(?<=[\s(,\[])(?::)(\d+)(?:-(\d+))?',l):
        if m.group(1): cur=m.group(1); num=m.group(2)
        elif m.group(3): 
            d=cur.rsplit('/',1)[0] if cur else 'C/droid'
            cur=d+'/'+m.group(3); num=m.group(4)
        else: num=m.group(5)
        if not cur or not num: continue
        k=(cur,int(num))
        if k in seen: continue
        seen.add(k)
        f=P[cur[:2]]+cur[2:]
        try:
            s=open(f).read().split('\n')
            print(f"{n:3} {cur}:{num:>5} | {s[int(num)-1].strip()[:150]}")
        except Exception as e: print(n,cur,num,'!!!',e)
