#!/bin/bash
# sheet.sh out cols size "name house x,y,z yaw pitch [more]" ..: several pictures side by side
cd /tmp/claude-0/s/988394540130/scratchpad/mill/house2; o=$1; c=$2; sz=$3; shift 3; n=""
for q in "$@"; do set -- $q; nm=$1; h=$2; at=$3; y=$4; p=$5; shift 5; n="$n $nm"; ./pic.sh $h s_$nm at=$at yaw=$y pitch=$p size=$sz folk=0 near=0.1 "$@" > /dev/null 2>&1 & while [ $(jobs -r | wc -l) -ge 2 ]; do sleep 0.3; done; done; wait
python3 - "$o" $c $n <<'P'
import sys
from PIL import Image, ImageDraw
o,c,n=sys.argv[1],int(sys.argv[2]),sys.argv[3:]
v=[Image.open('pics/s_%s.png'%i) for i in n]; w,h=v[0].size; r=(len(v)+c-1)//c
s=Image.new('RGB',(w*c+6*(c-1),h*r+6*(r-1)))
for i,q in enumerate(v): s.paste(q,((i%c)*(w+6),(i//c)*(h+6))); ImageDraw.Draw(s).text(((i%c)*(w+6)+4,(i//c)*(h+6)+4),n[i],fill=(255,255,255))
s.save('pics/%s.png'%o)
P
