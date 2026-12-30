#!/bin/bash
# each.sh <name> "<Effort> <Effort> .." <words of the tool>: one strip for each of these, one under the other, for whoever is in who=; pics/<name>.jpg
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; shift; list=$1; shift; o=$S/motion/pics/$n; names=(); files=()
who=$(for a in "$@"; do case $a in who=*) echo ${a#who=} | tr ',' ' ';; esac; done)
for e in $list; do
  nice -n 5 $S/motion/droids $o.$e.ppm "$@" tries=$e > $o.$e.txt 2>&1 || { tail -5 $o.$e.txt; exit 1; }
  for w in $who; do names+=("$e:$w"); done; files+=($o.$e.ppm); rm -f $o.$e.txt
done
python3 - "$o.jpg" "${#names[@]}" "${names[@]}" "${files[@]}" <<'P'
import sys
from PIL import Image, ImageDraw
out=sys.argv[1]; n=int(sys.argv[2]); names=sys.argv[3:3+n]; files=sys.argv[3+n:]
im=[Image.open(f) for f in files]; w=max(i.width for i in im); h=sum(i.height for i in im)
s=Image.new('RGB',(w,h)); y=0
for i in im: s.paste(i,(0,y)); y+=i.height
d=ImageDraw.Draw(s); row=h/n
for k,t in enumerate(names): d.rectangle((0,int(k*row),8+6*len(t),int(k*row)+13),fill=(20,20,20)); d.text((3,int(k*row)+1),t,fill=(255,235,150))
s.save(out,quality=84)
P
rm -f ${files[@]}; echo $o.jpg
