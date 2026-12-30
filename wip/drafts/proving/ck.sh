#!/bin/bash
# what is wrong with these, each kind of fault once or twice
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/proving; export DOLLS=$S/mill/dolls WARES=$S/mill/wares
for m in "$@"; do echo "== $m"; timeout ${T:-110} nice -n 4 ./ptry_a check $m 2>&1 | cut -c1-${W:-220} | python3 -c "
import sys,re
c={}
n=0
for l in sys.stdin:
    k=re.sub(r'[-0-9.\[\],]+','#',l)[:90]
    c[k]=c.get(k,0)+1
    if c[k]<=${K:-2}: print(l.rstrip()); n+=1
    if n>${N:-40}: break
print('  ('+str(sum(c.values()))+' in all)')
"; done
