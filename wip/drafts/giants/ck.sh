#!/bin/bash
# what is wrong with one of mine, each fault once
S=/tmp/claude-0/s/988394540130/scratchpad
export DOLLS=$S/mill/dolls
for m in "$@"; do timeout 115 nice -n 4 ${M:-$S/copy/giants/target/quick/examples/mill} check $m 2>&1 | python3 -c '
import sys,re
seen={}
for l in sys.stdin:
    l=l.strip()
    if not l: continue
    k=re.sub(r"at [\d.]+","at T",l); k=re.sub(r"-?\d+(\.\d+)?","N",k)
    seen.setdefault(k,[0,l]); seen[k][0]+=1
for n,l in seen.values(): print(n,l[:200])
print("--",len(seen),"sorts")
' | head -${LINES_:-24}; done
