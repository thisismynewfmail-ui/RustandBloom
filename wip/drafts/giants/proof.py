#!/usr/bin/env python3
# the proof set: a strip of every option (twelve moments from its beginning to its end) and one picture of each with somebody beside it. proof.py [words]
import subprocess,sys,re,os
S='/tmp/claude-0/s/988394540130/scratchpad'; G=S+'/mill/giants'; P=G+'/proof'; os.makedirs(P,exist_ok=True)
great=os.environ.get('G',S+'/copy/giants/target/quick/examples/great')
VIEW={ # how each is looked at: for the strips; and once from where somebody stands beside it
 'regulator':('yaw=22 pitch=-2 at=-0.1,4.3,0 far=6.8','yaw=20 pitch=-6 at=0,3.6,0 far=11 beside=2.2,0,-2.8,160'),
 'tower:1':('yaw=-22 pitch=11 at=0.2,2.0,-1.6 far=8.5','yaw=-20 pitch=-14 at=0.5,8.2,0 far=25 fov=50 beside=-3.0,0,-5.6,150'),
 'tower:2':('yaw=24 pitch=11 at=0.8,2.0,-1.2 far=8.5','yaw=20 pitch=-14 at=-0.5,8.2,0 far=25 fov=50 beside=3.0,0,-5.6,210'),
 'two':('yaw=26 pitch=-5 at=1.4,3.3,-1.9 far=7.2 has=3 much=0.35','yaw=30 pitch=-6 at=1.0,2.9,-1.4 far=9.5 has=3 much=0.35 beside=-1.4,0,-3.2,-30'),
 'points':('yaw=-18 pitch=4 at=0,2.5,0 far=5.8','yaw=-20 pitch=2 at=0,2.4,0 far=7.6 beside=1.75,0,-1.55,150'),
 'old':('yaw=14 pitch=-3 at=0,6.0,0 far=19','yaw=16 pitch=-10 at=0,8.0,0 far=24 fov=50 beside=3.6,0,-8.6,195'),
 'old#slot':('yaw=-24 pitch=4 at=0,10.9,-4.6 far=5.4 has=1',''),
 'hat':('yaw=30 pitch=9 at=0,3.0,0 far=10.5','yaw=28 pitch=2 at=0,4.6,0 far=14 beside=2.9,0,-3.3,150'),
 'stand:1':('yaw=22 pitch=10 at=0,2.2,0 far=9.2','yaw=22 pitch=5 at=0,2.6,0 far=10 beside=-2.6,0,-1.9,-60'),
 'stand:3':('yaw=22 pitch=10 at=0,2.2,0 far=9.2',''),
 'stand:5':('yaw=-22 pitch=14 at=1.0,2.0,0 far=8.0',''),
 'lantern':('yaw=30 pitch=-10 at=-0.8,0.6,0 far=7','yaw=30 pitch=-8 at=-0.8,-0.4,0 far=9'),
}
OPT={'regulator':'beat on off slip motor','tower:1':'brick rest lean egg','tower:2':'bar rest lean egg','two':'hold let look','points':'call all ask bell dial','old':'slot tap blast','hat':'lid turn','stand:1':'roll twice iron','stand:3':'roll iron','stand:5':'roll iron'}
words=sys.argv[1:]
def run(name,args):
    if words and not any(w in name for w in words): return
    r=subprocess.run(['nice','-n','4',great,f'{P}/{name}.png']+args,capture_output=True,text=True,env=dict(os.environ,DOLLS=S+'/mill/dolls'))
    print(name,(r.stdout.strip() or r.stderr.strip()[-200:])[:190],flush=True)
for house,h in ((0,'m'),(1,'b')):
    for m,o in OPT.items():
        for k in o.split():
            v=VIEW.get(f'{m}#{k}',VIEW[m])[0].split()
            run(f"strip_{m.replace(':','')}_{k}_{h}",[f'{m}#{k}','n=12','cols=6','size=300x270','light=plain',f'house={house}','seed=%d'%(3+house*4)]+v)
    for m,(a,b) in VIEW.items():
        if b: run(f"size_{m.replace(':','')}_{h}",[f"{m}#{OPT[m].split()[0]}" if m in OPT else f'{m}#-',f't={24.9 if m=="tower:1" else 28.9 if m=="tower:2" else 9}','size=900x900','cols=1',f'house={house}']+b.split())
