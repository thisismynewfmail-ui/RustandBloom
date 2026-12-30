#!/usr/bin/env python3
# options.py <station> [words..]: every option of a machine, a row each, eight moments of it from the first beat to the last (the one that counts among them) -> look/<station>_options.png
import os,re,subprocess,sys
from PIL import Image
T='/tmp/claude-0/s/988394540130/scratchpad/mill/table/'
m=sys.argv[1]; w=sys.argv[2:]; size=next((x for x in w if x.startswith('size=')),'size=290x262'); seed=next((x for x in w if x.startswith('seed=')),'seed=2'); w=[x for x in w if not x.startswith(('size=','seed='))]
t=os.environ.get('TTRY',T+'ttry_n')
O={'clasp':'grip open fold blade pinch bolt shelter cuff','usher':'sit slow asleep brisk back again','crossing':'one both oil but dark home','fitting':'hers ordered try back','round':'walk ride load fly tire'}[m].split()
M={('usher','slow'):43,('usher','brisk'):12,('usher','back'):19,('usher','again'):18,('crossing','home'):27,('crossing','dark'):22,('fitting','try'):79,('round','load'):30}
v=[]
for o in O:
    d=subprocess.run([t,'deeds',m,'option='+o,seed],capture_output=True,text=True).stdout
    end=max(float(x) for x in re.findall(r'^\s+[\d.]+ s\s+([\d.]+)\s+\w',d,re.M)); c=M.get((m,o),32 if m=='crossing' else 27)
    b=[2.0]+[2+(end-4)*k/6 for k in range(1,6)]+[end-2]
    b=sorted(b+[c+0.25]); 
    r=subprocess.run([T+'strip.sh',m,o,','.join(f'{x:.2f}' for x in b),'tag=all',seed,'cols=8',size,*w],capture_output=True,text=True,env=dict(os.environ,TTRY=t))
    f=T+f'look/{m}_{o}_all.png'
    if not os.path.exists(f): print(o,r.stdout[-200:],r.stderr[-200:]); continue
    v.append(Image.open(f)); print(o,f'{end:.0f} beats',v[-1].size,flush=True)
i=Image.new('RGB',(v[0].width,sum(x.height for x in v))); y=0
for x in v: i.paste(x,(0,y)); y+=x.height
i.save(T+f'look/{m}_options.png'); print(i.size)
