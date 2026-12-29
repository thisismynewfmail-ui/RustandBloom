#!/usr/bin/env python3
# thru.py <file> [least seconds]: what of it is worth looking at: without leads, pins, straps and what is meant to be in them
import re,sys
T='/tmp/claude-0/s/988394540130/scratchpad/mill/table/'
least=float(sys.argv[2]) if len(sys.argv)>2 else 0.35
skip=re.compile(r'^(cradle\.lead|cut|end\.|pin\d|cradle\.strap|cradle\.collar|tie|thread|wire|lace)')
for l in open(T+f'thru_{sys.argv[1]}.txt'):
    if l.startswith('=='): print(l.strip()); continue
    m=re.match(r'\s+(\S+) through (.*?): (.*)',l)
    if not m or skip.match(m[1]): continue
    w=[(int(a),float(b),c,d) for a,b,c,d in re.findall(r'who (\d+): ([\d.]+) s, beats ([-\d.]+) to ([-\d.]+)',m[3])]
    w=[x for x in w if x[1]>=least]
    pl=l.split(' @ ')[1].strip() if ' @ ' in l else ''
    if w: print(f'   {m[1]:22} {m[2]:22}', ' | '.join(f'{a}: {b:.1f}s {c}..{d}' for a,b,c,d in w), ' @', pl)
