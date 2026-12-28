# sheet.py <out> <height> name name .. / name name .. : pictures beside each other, rows under each other
import sys
from PIL import Image
P="/tmp/claude-0/s/988394540130/scratchpad/mill/racks/pics/"
out,h=sys.argv[1],int(sys.argv[2]); rows=[[]]
for n in sys.argv[3:]:
    if n=='/': rows.append([])
    else: rows[-1].append(n)
R=[]
for r in rows:
    im=[Image.open(P+n+".png").convert("RGB") for n in r]
    im=[i.resize((max(1,int(i.width*h/i.height)),h)) for i in im]
    o=Image.new("RGB",(sum(i.width for i in im),h)); x=0
    for i in im: o.paste(i,(x,0)); x+=i.width
    R.append(o)
o=Image.new("RGB",(max(r.width for r in R),h*len(R))); y=0
for r in R: o.paste(r,(0,y)); y+=h
o.save(P+out+".png"); print(o.size)
