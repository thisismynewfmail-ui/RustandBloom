import re,random
from PIL import Image, ImageDraw
t=open('/tmp/claude-0/s/988394540130/scratchpad/proving/new/graver_letters.rs').read()
i=t.index('const LETTERS'); L=dict((a.replace("\\'","'"),b) for a,b in re.findall(r"\('(\\?.)', \"([^\"]+)\"\)",t[i:t.index('];',i)]))
def written(word,seed):
    d=random.Random(seed); lean,tall,wide,swell=d.uniform(.08,.42),d.uniform(.92,1.25),d.uniform(.86,1.14),d.uniform(0,.5)
    out=[];x=0;joined=False
    for c in word:
        if c not in L: x+=4.5*wide; joined=False; continue
        how=L[c]; small=c.islower(); k=1 if small else 1+swell*.4; right=0
        for n,s in enumerate(how.split('/')):
            v=[]
            for p in s.split(' '):
                a,b=map(float,p.split(',')); right=max(right,a); y=b*tall*k*((1+swell) if b<0 else 1)
                v.append((x+a*wide*k+y*lean+d.uniform(-.22,.22),y+d.uniform(-.22,.22)))
            if n==0 and small and joined: out[-1]+= v if c in 'acdgoq' else v[1:]
            else: out.append(v)
        joined=small and '/' not in how and c not in 'bp'
        x+=(right+(.2 if small else 1))*wide*k
    if d.random()<.6:
        a,b=d.uniform(0,.3)*x,d.uniform(.8,1.08)*x; y=d.uniform(-5.4,-4.2)
        out.append([(b,y+1.6),((a+b)/2,y),(a,y-.3),(a+2,y-1.3),((a+b)*.62,y-.7)])
    return out,x
W,H=1700,1100
im=Image.new('RGB',(W,H),(232,226,208)); d=ImageDraw.Draw(im)
rows=["Elsie Brandt","Marigold","Quixwyzz Fjordvamp","Halcyon Pugh","Kasimir Wegener","abcdefghijklmnopqrstuvwxyz","ABCDEFGHIJKLM","NOPQRSTUVWXYZ"]
for r,w in enumerate(rows):
    st,x=written(w,r+3); k=min(9.0,(W/2-60)/x) if len(w)<20 else 8.0
    ox,oy=(30+(r%2)*W//2 if r<5 else 30),(130+(r//2)*190 if r<5 else 640+(r-5)*150)
    n=sum(len(s)-1 for s in st)
    for s in st: d.line([(ox+a*k,oy-b*k) for a,b in s],fill=(30,28,60),width=3)
    d.text((ox,oy+50),f"{w} {n} pieces",fill=(150,40,30))
im.save('hand.png')
