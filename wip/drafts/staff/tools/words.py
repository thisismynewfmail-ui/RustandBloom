#!/usr/bin/env python3
# words.py: the tables of staff_words.rs, by the rules of its own tests: every line once in its table (in the talking house once at all), whole, short enough; and counts
import re,sys
p='/tmp/claude-0/s/988394540130/scratchpad/copy/staff/rust/crates/bloom_core/src/life/mill/staff_words.rs'
s=open(p).read()
seen={}; n=0
for m in re.finditer(r'\n([A-Z_]+): (Head|Staff|Victim)[^{]*\{\n(.*?)\n\}(?=\n)',s,re.S):
    t=m[3]; dark=m[1].endswith('_DARK'); own={}; abouts=set(); k=0
    for a in re.finditer(r'"((?:[^"\\]|\\.)*)"(?:\s*[A-Z][a-z]+)?\s*\{((?:\s*(?:[A-Z][a-z]+\s+)?"(?:[^"\\]|\\.)*")*)\s*\}',t):
        abouts.add(a[1])
        for l in re.findall(r'"((?:[^"\\]|\\.)*)"',a[2]):
            k+=1
            if l in own: print(m[1],'TWICE',repr(l),own[l],a[1])
            own[l]=a[1]
            if not dark:
                if l in seen: print(m[1],'ELSEWHERE',repr(l),seen[l])
                seen[l]=(m[1],a[1])
            if len(l)>140: print(m[1],'LONG',len(l),l)
            if not l.endswith(('.','?','!')) or '..' in l or '  ' in l: print(m[1],'END',repr(l))
            if l[0].islower(): print(m[1],'SMALL',repr(l))
            if 'machine' in l.lower(): print(m[1],'MACHINE',l)
    n+=k; print(m[1],k,'lines',len(abouts),'topics')
print(n)
