import sys
from PIL import Image
P="/tmp/claude-0/s/988394540130/scratchpad/mill/racks/"
for m in sys.argv[1:]:
    a=Image.open(P+f"pics/F{m}_a.png").convert("RGB")
    rows=[Image.open(P+f"pics/F{m}_{x}.png").convert("RGB") for x in "bc"]
    w=1400
    rows=[r.resize((w,int(r.height*w/r.width))) for r in rows]
    H=a.height+sum(r.height for r in rows)
    o=Image.new("RGB",(w,H)); o.paste(a,(0,0))
    # beside the large one: whatever else has been seen of it
    extra={"rack":["rack_night","rack_black"],"frame":["frame_stare"],"post":["post_near","post_black"],"niche":["niche_torn"],"heap":["heap_black"]}[m]
    x=a.width; hh=a.height
    for e in extra:
        i=Image.open(P+f"pics/{e}.png").convert("RGB"); k=min((w-x)/i.width/ (1 if len(extra)==1 else 1), hh/i.height/len(extra)); i=i.resize((int(i.width*k),int(i.height*k)))
        o.paste(i,(x,extra.index(e)*hh//len(extra)))
    y=a.height
    for r in rows: o.paste(r,(0,y)); y+=r.height
    o.save(P+f"{m}.png"); print(m,o.size)
