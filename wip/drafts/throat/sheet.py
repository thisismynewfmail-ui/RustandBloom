import sys
from PIL import Image
T='/tmp/claude-0/s/988394540130/scratchpad/mill/throat/'
out=sys.argv[1]; cols=int(sys.argv[2]); ims=[Image.open(T+f) for f in sys.argv[3:]]
rows=[ims[i:i+cols] for i in range(0,len(ims),cols)]
w=max(sum(i.width for i in r) for r in rows); h=sum(max(i.height for i in r) for r in rows)
o=Image.new('RGB',(w,h)); y=0
for r in rows:
    x=0
    for i in r: o.paste(i,(x,y)); x+=i.width
    y+=max(i.height for i in r)
o.save(T+out); print(o.size)
