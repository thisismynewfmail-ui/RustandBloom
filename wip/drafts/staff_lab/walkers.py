#!/usr/bin/env python3
# walkers.py: the sheets of the four who walk: three views in either house, and one at work
import subprocess
from PIL import Image,ImageDraw
L='/tmp/claude-0/s/988394540130/scratchpad/staff_lab/'; P=L+'pics/'; O='/tmp/claude-0/s/988394540130/scratchpad/mill/staff/pics/'
W={'glassman':'act=Own wears=clementine afraid=1 when=2.4 view=three','barrow':'act=Own when=2.0 view=three','fetch':'speed=3.4 when=0.35 view=three','notary':'act=Write when=1.6 view=three wears=clementine'}
def run(out,words):
    r=subprocess.run(['nice','-n','4',L+'droids_now',P+out+'.ppm']+words.split(),capture_output=True,text=True,timeout=300)
    if r.returncode: print(out,r.stderr[-300:])
    return Image.open(P+out+'.ppm').convert('RGB')
for n,w in W.items():
    o=Image.new('RGB',(360*3+560,1280),(112,114,100))
    for h,c in ((0,''),(1,' coat=20')):
        i=run(f'sh_{n}_{h}',f'who={n} view=front,three,side grade=4 cell=360x640 cols=3 seed=3'+c); o.paste(i,(0,640*h))
        i=run(f'sw_{n}_{h}',f'who={n} grade=4 cell=560x640 cols=1 seed=3 {w}'+c); o.paste(i.crop((0,0,560,640)),(1080,640*h))
    ImageDraw.Draw(o).text((8,8),n,fill=(255,255,255)); o.save(O+f'sheet_{n}.png'); print(O+f'sheet_{n}.png',o.size)
