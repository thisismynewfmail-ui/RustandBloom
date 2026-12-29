# strip.py <out.jpg> <columns> <width of one> <pictures ..>  [crop=x0,y0,x1,y1 as shares] [q=90] : pictures side by side with a dark gap between them
import sys
from PIL import Image
a=[x for x in sys.argv[1:] if '=' not in x.split('/')[-1][:5]]; o=dict(x.split('=',1) for x in sys.argv[1:] if x not in a)
out,cols,wide=a[0],int(a[1]),int(a[2]); v=[Image.open(p).convert('RGB') for p in a[3:]]
c=[float(q) for q in o.get('crop','0,0,1,1').split(',')]
v=[i.crop((int(i.width*c[0]),int(i.height*c[1]),int(i.width*c[2]),int(i.height*c[3]))) for i in v]
high=round(wide*v[0].height/v[0].width); gap=int(o.get('gap','4')); rows=-(-len(v)//cols)
s=Image.new('RGB',(cols*wide+(cols-1)*gap,rows*high+(rows-1)*gap),(12,10,9))
for n,i in enumerate(v): s.paste(i.resize((wide,high),Image.LANCZOS),(n%cols*(wide+gap),n//cols*(high+gap)))
s.save(out,quality=int(o.get('q','90')),optimize=True,progressive=True); print(out,s.size)
