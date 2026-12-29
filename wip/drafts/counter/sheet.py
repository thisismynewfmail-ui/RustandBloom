import subprocess,sys
from PIL import Image
from concurrent.futures import ThreadPoolExecutor
T='/tmp/claude-0/s/988394540130/scratchpad/mill/counter/mill_was'; P='/tmp/claude-0/s/988394540130/scratchpad/mill/counter/pics/'
base='size=400x400 cols=1 light=mill user=0'
near={'till':'yaw=18 pitch=13 far=1.75 at=0.02,1.08,-0.12 az=-0.9','terminal':'yaw=18 pitch=12 far=1.95 at=0,1.22,-0.1 az=-1.2','fortune':'yaw=14 pitch=7 far=2.0 at=0,1.38,-0.1 az=-0.95','bell':'yaw=12 pitch=7 far=1.55 at=0,1.26,0 az=-1.1'}
all_={
'till':['idle=1 t=2 heads=fem far=9 at=0,1.0,0 yaw=24 pitch=5','option=7 seed=2 t=1.2 heads=nan much=12','option=9 seed=1 t=1.2 heads=fem much=4','option=9 seed=3 t=3.3 heads=basic much=4 pitch=22','option=10 seed=4 t=1.4 heads=labor','option=11 seed=2 t=1.1 heads=misc','option=12 seed=1 t=0.45 heads=fem','option=12 seed=1 t=2.2 heads=fem','option=13 seed=2 t=3.6 heads=nan pitch=22','idle=1 t=3 heads=fem stare=3','idle=1 t=3 heads=fem_worn house=1','option=2 seed=2 t=0.28 heads=basic far=2.3'],
'terminal':['idle=1 t=2 heads=fem far=9 at=0,1.0,0 yaw=24 pitch=5','option=7 seed=1 t=1.8 heads=nan','option=8 seed=3 t=1.7 heads=labor much=-40','option=9 seed=1 t=1.9 heads=basic much=5','option=10 seed=2 t=3.0 heads=fem','option=11 seed=2 t=1.6 heads=misc','option=12 seed=1 t=2.75 heads=basic','option=13 seed=1 t=4.4 heads=nan','idle=1 t=3.1 heads=basic fear=0.9','idle=1 t=3 heads=fem stare=3','idle=1 t=3 heads=labor house=1','option=2 seed=2 t=0.28 heads=nan far=2.4'],
'fortune':['idle=1 t=2 heads=fem far=9 at=0,1.1,0 yaw=24 pitch=5','option=7 seed=2 t=2.3 heads=fem much=5','option=7 seed=2 t=5.0 heads=fem much=5','option=7 seed=6 t=4.6 heads=basic much=2','option=8 seed=2 t=9.0 heads=fem','option=9 seed=1 t=1.4 heads=nan at=-0.05,1.2,-0.2 pitch=14','option=10 seed=4 t=1.7 heads=labor at=-0.05,1.2,-0.2 pitch=14','option=11 seed=1 t=3.2 heads=nan much=4','option=3 seed=1 t=3.6 heads=fem','idle=1 t=3 heads=fem stare=3','idle=1 t=3 heads=fem_worn house=1','option=2 seed=2 t=0.28 heads=misc far=2.6'],
'bell':['idle=1 t=4.5 heads=fem far=9 at=0,1.0,0 yaw=24 pitch=5','idle=1 t=4.7 heads=basic far=2.5 at=0,0.95,0','option=7 seed=2 t=2.0 heads=fem','option=8 seed=2 t=1.8 heads=labor','option=9 seed=1 t=0.3 heads=fem','option=10 seed=3 t=2.2 heads=fem far=1.8','option=11 seed=1 t=2.9 heads=basic','option=12 seed=2 t=2.0 heads=fem at=0,1.26,0','option=13 seed=1 t=1.4 heads=basic yaw=158 at=0,0.85,0 far=1.9','idle=1 t=4.5 heads=fem fear=0.9','idle=1 t=4.5 heads=fem house=1','option=2 seed=3 t=0.34 heads=fem far=2.4 at=0,1.05,-0.2'],
}
def one(a):
    m,i,w=a
    keys={k.split('=')[0] for k in w.split()}
    b=' '.join(x for x in (near[m]+' '+base).split() if x.split('=')[0] not in keys)
    o=f'{P}sh_{m}_{i}.png'
    subprocess.run([T,'one',m,o]+b.split()+w.split(),stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=200)
    return o
for m in (sys.argv[1:] or all_):
    with ThreadPoolExecutor(2) as ex: f=list(ex.map(one,[(m,i,w) for i,w in enumerate(all_[m])]))
    ims=[Image.open(x) for x in f]; w,h=ims[0].size
    s=Image.new('RGB',(w*4,h*3))
    for k,i in enumerate(ims): s.paste(i,((k%4)*w,(k//4)*h))
    s.save(f'/tmp/claude-0/s/988394540130/scratchpad/mill/counter/{m}.png'); print(m,s.size)
