#!/usr/bin/env python3
# sheet.py out.jpg ppm legend.. : names beside the rows
import sys
from PIL import Image, ImageDraw
out,ppm,rows=sys.argv[1],sys.argv[2],sys.argv[3:]
im=Image.open(ppm).convert('RGB'); d=ImageDraw.Draw(im); h=im.height//max(1,len(rows))
for i,n in enumerate(rows): d.rectangle([0,i*h,6+6.3*len(n),i*h+13],fill=(20,20,20)); d.text((3,i*h+1),n,fill=(255,240,180))
w=int(__import__('os').environ.get('MAXW','2000'))
if im.width>w: im=im.resize((w,im.height*w//im.width),Image.LANCZOS)
im.save(out,quality=80)
