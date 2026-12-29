import sys
from PIL import Image
d='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/house/pics/'
o,c,n=sys.argv[1],int(sys.argv[2]),sys.argv[3:]
v=[Image.open(d+'%s.png'%i) for i in n]; w,h=v[0].size; r=(len(v)+c-1)//c
s=Image.new('RGB',(w*c+6*(c-1),h*r+6*(r-1)))
for i,q in enumerate(v): s.paste(q,((i%c)*(w+6),(i//c)*(h+6)))
s.save(d+o+'.png')
