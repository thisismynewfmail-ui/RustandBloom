import re,sys,math
from PIL import Image, ImageDraw, ImageFont
S='/tmp/claude-0/s/988394540130/scratchpad'
G=S+'/copy/control/rust/crates/bloom_core/src/civ/own/great/'
house=sys.argv[1] if len(sys.argv)>1 else 'meridian'
kuro=house=='kurogane'
ways={}
for l in open(G+'ways.txt'):
    w=l.split()
    if len(w)<3 or w[0] not in (house,'both'): continue
    try: ways[w[1]]=[tuple(map(float,p.split(','))) for p in w[2:]]
    except ValueError: pass
LEFT=[(0,["porter","magpie","rattle","locks","broker","receive","hang.a"]),(-7,["strip.a","strip.b","sorter.a","sorter.b","interview.a","interview.b","hang.c"]),(-14,["undoer.a","undoer.b","undoer.c","pull","exam.b","",""]),(-21,["headline","header.a","header.b","header.c","header.d","copyist",""]),(-28,["exam.a","wipe.a","drain.a","drain.b","drain.c","drain.d","quiet"]),(-35,["","","wipe.b","lamps.a","lamps.b","lamps.c","unwind.d"]),(-42,["","","scullery.a","scullery.b","unwind.a","unwind.b","unwind.c"]),(-49,["","","cuber.a","cuber.b","mangle","jaws","shredder"])]
RIGHT=[(0,["graver.b","graver.a","round","proof.b","proof.a","","crossing.d"]),(-7,["rasp.c","saddler.a","saddler.e","rasp.e","clasp.h","","rebuild.a"]),(-14,["parlour","saddler.b","clasp.a","rasp.d","saddler.d","rasp.b","scullery.c"]),(-21,["saddler.c","graft.a","crossing.a","fitting","crossing.b","crossing.c","clasp.g"]),(-28,["graft.b","harp","clasp.c","last.b","last.d","rasp.a","clasp.f"]),(-35,["","","clasp.d","last.c","husk.b","last.a","clasp.e"]),(-42,["","","wipe.c","husk.d","husk.c","clasp.b","husk.a"]),(-49,["","","stand.1","stand.2","stand.3","stand.4","stand.5"])]
ED=(40.7,47.6,54.3) if kuro else (38.9,46.2,53.4)
HAT=44 if kuro else 62
TON=28.5 if kuro else 20.5
SC,LD,DO=(41.6,49.6,67.4) if kuro else (30.8,45.0,58.6)
def inset(y):
    if not kuro: return 0.0
    t=[(-49,0),(-42,0),(-35,2),(-28,4),(-21,6),(-14,8),(0,8)]
    # by the storey one stands on
    f=math.floor((y)/7)*7
    for a,b in t[::-1]:
        if f>=a: return b
    return 0
hall={"press.w":(19.5,34,-48),"press.e":(72.5,34,-48),"furnace.a":(36.6,83.6,-48),"furnace.b":(55.4,83.6,-48),"old":(46,84.7,-48),"cast.a":(37,70.5,-48),"cast.b":(55,70.5,-48),"forge.a":(36.4,52.6,-48),"forge.b":(55.6,50,-48),"book":(36.3,41,-48),"two":(30,88,-48),"ladle.a":(46,70.6,-48),"ladle.b":(46,75.2,-48),"magnet":(46,67.6,-48),"control":(46,54,-27),"usher.a":(ED[0],77,-6),"usher.b":(ED[1],77,-6),"usher.c":(ED[2],77,-6),"hopper.a":(5,54,-41),"hopper.b":(5,62,-41),"gills":(56,13.2,-6),"hat":(46,82.4,HAT+1),"points":(46,54,15),"regulator":(46,27.9,TON-5.5),"tuner":(46,54,10.6),"weigh.a":(SC,20.5,1),"weigh.b":(7.4,33.6,1),"hang.b":(LD,21.4,1),"pickup":(DO,20.9,1),"tally":(20,12,8),"store":(22.6,18.6,1) if kuro else (70.2,17,1),"lane":(5,72,1),"lorry":(87,33,1),"tank":(9,38,-48),"lock":(4.4,79.4,-55),"matron.a":(22.8,27.6,1),"matron.b":(29.2,40.6,-6),"tailor":(66.5,27,1)}
W,H=700,760
# sheets
L0,LW,ROWH,TOP=40,31.0,49.0,122.0
MID0,MID1=262.0,438.0
CX,CY,RG,RS=350.0,216.0,84.0,62.0
FL0,FL1=540.0,748.0
IN0,IN1=443.0,257.0
def spot(p,wid=''):
    x,y,z=p; a=92-x; b=z
    if y>13 and wid.split('.')[0] in('great','small') and not wid.endswith('rise') and abs(math.hypot(a-46,b-54))>9:
        r=RG if wid.startswith('great') else RS
        n=math.hypot(x-46,b-54)
        return ('W',CX+r*(x-46)/n,CY+r*(b-54)/n)
    if b<26 and y>-20: return ('F',30+x/92*640,14+max(b,0)/26*92 - min(max(y,-7),14)*0.9)
    i=inset(y); al=a-i; ar=x-i
    row=TOP-(y-6.05)/7.0*ROWH
    if y<-42.6 and 26<=a<=66: return ('B',60+(x-20)/52*580,FL0+(b-26)/64*(FL1-FL0)-(y+49)*1.0)
    al_=(b-26)/8*LW
    edge=36<=a<57 and b>70
    if al<34 and not edge: return ('L',IN0+al_,row+(al-18)*1.35)
    if ar<34 and not edge: return ('R',IN1-al_,row+(ar-18)*1.35)
    return ('M',CX+(x-46)*7.2,322+(16-min(y,16))/65*204+(b-54)*0.35)
AP={"hat":(CX,318),"points":(CX,CY),"regulator":(CX-58,318),"tuner":(CX+58,318),"weigh.b":(682,100),"lane":(682,66),"lorry":(18,66),"lock":(438,546),"hopper.a":(682,440),"hopper.b":(682,466),"tank":(630,508),"press.w":(630,536),"press.e":(70,536)}
img=Image.new('RGB',(W,H),(3,9,5) if not kuro else (10,3,3))
d=ImageDraw.Draw(img)
G1=(24,92,46) if not kuro else (104,26,22)
G2=(60,190,96) if not kuro else (206,60,48)
G3=(150,255,180) if not kuro else (255,150,130)
def box(k,r,side):
    x=IN0+k*LW if side=='L' else IN1-(k+1)*LW
    y=TOP+r*ROWH
    return x,y
for side,wall in(('L',LEFT),('R',RIGHT)):
    for r,(f,row) in enumerate(wall):
        for k,i in enumerate(row):
            if not i: continue
            x,y=box(k,r,side)
            d.rectangle((x+2,y+3,x+LW-3,y+24),outline=G2)
n=0
for i,pts in ways.items():
    out=[]
    for (p,q) in zip(pts,pts[1:]):
        m=max(1,int(math.dist(p,q)/0.7))
        for t in range(m): out.append(tuple(p[c]+(q[c]-p[c])*t/m for c in range(3)))
    out.append(pts[-1])
    v=[spot(p,i) for p in out]
    for s,t in zip(v,v[1:]):
        if s[0]==t[0] and math.hypot(s[1]-t[1],s[2]-t[2])<40: d.line((s[1],s[2],t[1],t[2]),fill=G1); n+=1
for i,(a,b,y) in hall.items():
    s=spot((92-a,y+1,b),i)
    if i in AP: s=('x',)+AP[i]
    if i=='ladle.a': s=(s[0],s[1]-34,s[2])
    if i=='ladle.b': s=(s[0],s[1]+34,s[2])
    if i=='magnet': s=(s[0],s[1],s[2]-6)
    if i in('matron.a','matron.b'): s=(s[0],682,s[2]+10)
    if i=='tailor': s=(s[0],18,s[2]+8)
    d.rectangle((s[1]-6,s[2]-4,s[1]+6,s[2]+4),outline=G3)
    d.text((s[1]+8,s[2]-5),i,fill=G3)
d.ellipse((CX-RG,CY-RG,CX+RG,CY+RG),outline=G2); d.ellipse((CX-RS,CY-RS,CX+RS,CY+RS),outline=G2)
print(len(ways),n)
img=img.resize((1400,1520),Image.NEAREST); img.save(S+f'/control/tube/{house}.png')
