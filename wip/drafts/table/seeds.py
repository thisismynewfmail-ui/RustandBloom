#!/usr/bin/env python3
# seeds.py <station> <option> <beats,..> [words..]: four seeds of the same person beside each other, a row each -> look/<station>_<option>_seeds.png
import subprocess,sys
from PIL import Image
T='/tmp/claude-0/s/988394540130/scratchpad/mill/table/'
m,o,b=sys.argv[1:4]; w=sys.argv[4:]; n=len(b.split(',')); size=next((x for x in w if x.startswith('size=')),'size=380x320'); w=[x for x in w if not x.startswith('size=')]
v=[]
for sd in (1,2,3,4):
    subprocess.run([T+'strip.sh',m,o,b,f'tag=s{sd}',f'seed={sd}',f'cols={n}',size,*w],stdout=subprocess.DEVNULL)
    v.append(Image.open(T+f'look/{m}_{o}_s{sd}.png'))
i=Image.new('RGB',(v[0].width,sum(x.height for x in v))); y=0
for x in v: i.paste(x,(0,y)); y+=x.height
i.save(T+f'look/{m}_{o}_seeds.png'); print(i.size)
