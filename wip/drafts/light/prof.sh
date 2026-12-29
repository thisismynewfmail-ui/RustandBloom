#!/bin/bash
# prof.sh <pid> <n> [name]: where the first thread of a running program is, n times; counted by the names of ours it goes through, below `name`
p=$1; n=${2:-40}; f=$(mktemp)
for i in $(seq 1 $n); do timeout 12 gdb -p $p -batch -ex "set pagination off" -ex "thread 1" -ex "bt 60" 2>/dev/null >> $f; echo "=====" >> $f; done
python3 - $f "${3:-Cast>::show}" <<'P'
import re,sys,collections
t=open(sys.argv[1]).read().split('=====\n'); want=sys.argv[2]
incl=collections.Counter(); leaf=collections.Counter(); k=0; tot=0
for s in t:
    fr=re.findall(r'#\d+\s+(?:0x[0-9a-f]+ in )?([^\n]+?)(?: \(\)| \(.*)?\n',s)
    fr=[re.sub(r'::h[0-9a-f]{16}$','',x) for x in fr]
    if not fr: continue
    tot+=1
    j=[i for i,x in enumerate(fr) if want in x]
    if not j: continue
    k+=1; below=fr[:j[0]]
    for x in set(below): incl[x]+=1
    if below: leaf[below[0]]+=1
print(tot,'samples,',k,'of them within',want)
for x,c in incl.most_common(60): print(f'{c:4d}  {x[:150]}')
print('--- innermost'); 
for x,c in leaf.most_common(14): print(f'{c:4d}  {x[:150]}')
P
rm -f $f
