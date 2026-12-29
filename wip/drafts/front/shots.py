#!/usr/bin/env python3
# shots.py out.png cols WxH station 'words one' 'words two' ... : several aimed pictures on one sheet
import subprocess, sys, os
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
out, cols, size, st = sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4]
T='/tmp/claude-0/s/988394540130/scratchpad/mill/front/target/quick/examples/mill'
def one(a):
    i, w = a
    f=f'/tmp/claude-0/s/988394540130/scratchpad/mill/front/pics/_{os.getpid()}_{i}.png'
    r=subprocess.run([T,'one',st,f,f'size={size}','cols=1']+w.split(),capture_output=True,text=True)
    if r.returncode: print(w, r.stderr[-300:])
    for l in r.stdout.splitlines():
        if 'short' in l: print(w, '|', l)
    return f
with ThreadPoolExecutor(3) as e: fs=list(e.map(one, enumerate(sys.argv[5:])))
ims=[Image.open(f) for f in fs]
w=max(i.size[0] for i in ims); h=max(i.size[1] for i in ims)
o=Image.new('RGB',(w*cols,h*((len(ims)+cols-1)//cols)))
for i,m in enumerate(ims): o.paste(m,((i%cols)*w,(i//cols)*h))
o.save(out)
for f in fs: os.remove(f)
