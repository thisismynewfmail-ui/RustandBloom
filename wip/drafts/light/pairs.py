# pairs.py before.png after.png out.png cols rows [which,which..]: the same places before and after, side by side
import sys
from PIL import Image, ImageDraw
b,a=[Image.open(p).convert('RGB') for p in sys.argv[1:3]]; out=sys.argv[3]; c,r=int(sys.argv[4]),int(sys.argv[5])
which=[int(x)-1 for x in sys.argv[6].split(',')] if len(sys.argv)>6 else range(c*r)
W,H=640,360
def cut(im,i):
    w,h=im.size[0]//c,im.size[1]//r
    return im.crop(((i%c)*w,(i//c)*h,(i%c+1)*w,(i//c+1)*h)).resize((W,H),Image.LANCZOS)
s=Image.new('RGB',(W*2+6,(H+6)*len(which)),(0,0,0)); d=ImageDraw.Draw(s)
for k,i in enumerate(which):
    y=k*(H+6); s.paste(cut(b,i),(0,y)); s.paste(cut(a,i),(W+6,y))
    for x,t in ((6,f'{i+1} before'),(W+12,f'{i+1} after')):
        d.rectangle((x-3,y+3,x+7*len(t),y+17),fill=(0,0,0)); d.text((x,y+4),t,fill=(255,220,120))
s.save(out)
