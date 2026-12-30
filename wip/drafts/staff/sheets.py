#!/usr/bin/env python3
# sheets.py [names..]: for each of the eight who are machines: three views in either house, and one at work; pics/sheet_<name>.png. Two at a time.
import subprocess,sys,os
from concurrent.futures import ThreadPoolExecutor
from PIL import Image,ImageDraw
S='/tmp/claude-0/s/988394540130/scratchpad'; P=S+'/mill/staff/pics/'
E=dict(os.environ,DOLLS=S+'/mill/dolls',WARES=S+'/mill/wares')
A={ # name: (station, view words, at work: words)
 'matron':('matron','at=0,-2.35,0 far=6.4','option=tidy t=7 at=0,-2.8,-0.5 far=4.6 yaw=70 light=mill'),
 'tailor':('tailor','at=0,-2.4,0 far=6.4','option=measure t=8 at=0,-2.9,-0.4 far=4.8 yaw=70 light=mill'),
 'tuner':('tuner','at=0,-0.5,0 far=17 pitch=-14','option=higher t=6 at=0,-0.8,0 far=14 yaw=20 pitch=-24 light=mill'),
 'foreman':('foreman','at=0,-9,0 far=48 pitch=-6','option=look t=6 at=0,-3,0 far=30 yaw=25 pitch=-16 light=mill'),
 'tapper':('tapper','at=0,0.05,0 far=1.7','option=tap t=3 at=0,0,-0.3 far=1.9 yaw=70 light=mill'),
 'underfoot':('underfoot','at=0,-0.95,0 far=3.0 pitch=-24','state=0.8 t=5 at=0,0.05,0.1 far=1.5 yaw=205 pitch=32 light=mill'),
 'points':('points','at=0,2.2,0 far=7.5','option=ask t=5 at=0,2.4,0 far=5.2 yaw=25 pitch=-8 light=mill'),
 'two':('two','at=0,1.5,0 far=5.6','option=let t=5 at=0,1.5,-0.4 far=4.2 yaw=30 light=mill'),
}
def pic(job):
    out,m,words=job
    subprocess.run(['nice','-n','4',S+'/mill/staff/mill_now','one',m,out]+words.split(),env=E,capture_output=True,timeout=600)
    return out
names=sys.argv[1:] or list(A)
jobs=[]
for n in names:
    m,v,w=A[n]
    for h in (0,1):
        for k,y in enumerate((0,45,90)): jobs.append((f'{P}s_{n}_{h}{k}.png',m,f'size=420x560 light=plain house={h} yaw={y} t=3 {v}' + (' idle=1' if m not in('points','two') else ' idle=1')))
        jobs.append((f'{P}s_{n}_{h}w.png',m,f'size=560x560 house={h} {w}'))
with ThreadPoolExecutor(2) as x: list(x.map(pic,jobs))
for n in names:
    o=Image.new('RGB',(420*3+560,1120),(40,40,36))
    for h in (0,1):
        for k in range(3):
            f=f'{P}s_{n}_{h}{k}.png'
            if os.path.exists(f): o.paste(Image.open(f).convert('RGB').resize((420,560)),(420*k,560*h))
        f=f'{P}s_{n}_{h}w.png'
        if os.path.exists(f): o.paste(Image.open(f).convert('RGB').resize((560,560)),(1260,560*h))
    ImageDraw.Draw(o).text((8,8),n,fill=(255,255,255)); o.save(f'{P}sheet_{n}.png'); print(f'{P}sheet_{n}.png')
