# methods of one name twice on the same type, over the whole core (a small parser: impl blocks at the left margin)
import re,sys,os,collections
root=sys.argv[1]; only=sys.argv[2:] 
seen=collections.defaultdict(list)
for d,_,fs in os.walk(root):
    for f in fs:
        if not f.endswith('.rs'): continue
        p=os.path.join(d,f); cur=None; test=False; depth=0
        for n,l in enumerate(open(p,errors='ignore'),1):
            m=re.match(r'^(\s*)impl(?:<[^>]*>)?\s+(?:super::\w+::|crate::[\w:]+::|super::)*(\w+)(?:<[^>]*>)?\s*\{',l)
            if m: cur=(m.group(2),len(m.group(1))); continue
            if cur and re.match(r'^\s{%d}\}'%cur[1],l) and len(l)-len(l.lstrip())==cur[1]: cur=None; continue
            if cur:
                m=re.match(r'^\s{%d}(?:pub(?:\([^)]*\))?\s+)?(?:const\s+|unsafe\s+)?fn\s+(\w+)'%(cur[1]+4),l)
                if m: seen[(cur[0],m.group(1))].append((os.path.relpath(p,root),n))
for (t,f),v in sorted(seen.items()):
    if t in('Stage','Society','Unsaid','Wrought','Droid','Animator') and len(v)>1 and len({x[0] for x in v})>1 and (not only or any(any(o in x[0] for o in only) for x in v)): print(t,f,v)
