# join.py out.png cols name=path .. : pictures side by side with a word over each
import sys
from PIL import Image, ImageDraw
out,cols=sys.argv[1],int(sys.argv[2])
v=[a.split('=',1) if '=' in a else (a.split('/')[-1][:-4],a) for a in sys.argv[3:]]
im=[(n,Image.open(p).convert('RGB')) for n,p in v]
w=max(i.size[0] for _,i in im); h=max(i.size[1] for _,i in im)
rows=(len(im)+cols-1)//cols
s=Image.new('RGB',(w*cols,h*rows))
for k,(n,i) in enumerate(im):
    s.paste(i,((k%cols)*w,(k//cols)*h))
    d=ImageDraw.Draw(s); x,y=(k%cols)*w+6,(k//cols)*h+4
    d.rectangle((x-3,y-2,x+7*len(n)+4,y+12),fill=(0,0,0)); d.text((x,y),n,fill=(255,220,120))
s.save(out)
