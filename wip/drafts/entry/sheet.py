# sheet.py out cols w h  file[:label] ..
import sys
from PIL import Image, ImageDraw
out,cols,w,h=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),int(sys.argv[4]); f=sys.argv[5:]
rows=(len(f)+cols-1)//cols; o=Image.new('RGB',(cols*w,rows*h)); d=ImageDraw.Draw(o)
for i,x in enumerate(f):
    n,_,l=x.partition(':'); im=Image.open(n).convert('RGB').resize((w,h)); o.paste(im,(i%cols*w,i//cols*h)); d.text((i%cols*w+6,i//cols*h+h-16),l,fill=(255,230,160))
o.save(out)
