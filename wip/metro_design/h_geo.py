# THE HOUSE in numbers. a: metres from the left (west) wall, b: metres from the street, y: height, 0 = the slab of the pavement.
# In the house's own room: x = 92 - a, z = b. One function, two houses: build(False) Meridian (house 2), build(True) Kurogane (house 3).
import math
COL='ABCDEFG'
FLOORS=[0,-7,-14,-21,-28,-35,-42,-49]
def mid(c): return 30+8*COL.index(c)
def pier(k): return 26.9 if k==0 else 26+8*k          # 0..7: 26.9 34 42 50 58 66 74 82
def rail(f): return round(f+6.05,2)
# wide, deep, high: the machines there are (mill list), and the new ones (the goods' judgement: 6.9 x 5.6 x 5.8 at the most; the fitting room 8 wide, the lane 13)
ROOM=dict(weigh=(5.6,3.0,4.9),porter=(4.6,4.4,4.4),magpie=(4.6,4.4,4.4),rattle=(4.6,4.4,4.4),locks=(4.6,4.4,4.4),broker=(4.6,4.4,4.4),receive=(6.4,5.4,5.4),hang=(6.8,5.2,5.8),strip=(6.8,5.0,5.6),
 sorter=(6.9,5.5,5.8),gills=(6.9,3.4,5.8),interview=(6.4,5.0,5.8),tally=(6.4,5.2,5.6),undoer=(6.8,5.0,5.8),pull=(6.9,4.6,5.8),header=(6.2,5.0,5.8),drain=(6.9,5.5,5.8),lamps=(5.6,4.6,5.8),unwind=(6.6,4.8,5.8),
 headline=(6.0,5.0,5.2),exam=(4.7,4.0,4.8),wipe=(4.6,4.0,4.8),quiet=(2.6,2.8,4.4),scullery=(6.8,5.0,5.8),rebuild=(6.8,5.4,5.8),graft=(5.8,4.8,5.0),copyist=(7.4,5.4,5.9),hopper=(5.8,5.8,5.6),shredder=(5.4,5.2,5.8),
 jaws=(6.0,5.2,5.8),book=(6.9,5.4,5.8),mangle=(6.4,5.0,5.0),cuber=(5.4,6.0,6.0),furnace=(9.0,8.5,13.0),cast=(7.6,7.6,3.4),forge=(8.0,6.0,10.5),
 husk=(4.8,3.6,5.4),last=(6.2,4.6,4.8),usher=(6.4,5.2,5.8),clasp=(5.6,4.6,5.0),rasp=(4.4,4.0,4.2),crossing=(6.4,5.4,5.2),fitting=(8.0,5.6,5.8),harp=(5.4,4.4,5.8),saddler=(4.8,4.0,4.4),parlour=(6.9,5.6,5.4),round=(6.9,5.6,5.8),
 proof=(6.9,5.6,5.8),graver=(4.6,4.6,4.8),stand=(6.4,5.6,5.8),tower=(13.0,9.0,19.0),pickup=(9.0,4.6,5.6),control=(11.0,11.0,6.0),old=(9.6,9.6,28.0),hat=(6.0,6.0,5.0),two=(3.6,3.6,5.0))
CODE=dict(weigh='wei',porter='por',magpie='mag',rattle='rat',locks='loc',broker='bro',receive='rec',hang='hng',strip='str',sorter='sor',gills='gil',interview='int',tally='tal',undoer='und',pull='pul',header='hea',drain='dra',lamps='lam',
 unwind='unw',headline='hli',exam='exa',wipe='wip',quiet='qui',scullery='scu',rebuild='reb',graft='gra',copyist='COP',hopper='hop',shredder='shr',jaws='jaw',book='boo',mangle='man',cuber='cub',furnace='FUR',cast='cas',forge='for',
 husk='hus',last='las',usher='USH',clasp='cla',rasp='ras',crossing='cro',fitting='fit',harp='har',saddler='sad',parlour='par',round='rou',proof='pro',graver='grv',stand='rol',tower='PRS',pickup='PUP',control='CTL',old='OLD',hat='HAT',two='two')
# ---- the left wall, box by box
LEFT={0:['porter','magpie','rattle','locks','broker','receive','hang.a'],
 -7:['strip.a','strip.b','sorter.a','sorter.b','interview.a','interview.b','hang.c'],
 -14:['undoer.a','undoer.b','undoer.c','pull','exam.b',None,None],
 -21:['headline','header.a','header.b','header.c','header.d',None,None],
 -28:['exam.a','wipe.a','drain.a','drain.b','drain.c','drain.d','quiet'],
 -35:[None,None,'wipe.b','lamps.a','lamps.b','lamps.c','unwind.d'],
 -42:[None,None,'scullery.a','scullery.b','unwind.a','unwind.b','unwind.c'],
 -49:[None,None,'cuber.a','cuber.b','mangle','jaws','shredder']}
ROWS={1:[('A',-14),('B',-21),('C',-28),('D',-35),('E',-42),('F',-49)],2:[('B',-14),('C',-21),('D',-28),('E',-35),('F',-42),('G',-49)],3:[('C',-14),('D',-21),('E',-28),('F',-35),('G',-42)],4:[('D',-14),('E',-21),('F',-28),('G',-35)]}
# ---- the right wall: seven roads up, each a line of making; (column, storey, station, the name of the bay)
ROADS={1:('The Kennels',[('G',-42,'husk.a','Backs'),('F',-35,'last.a','Flanks'),('E',-28,'last.d','Blanks'),('D',-21,'fitting','The Fitting Room'),('C',-14,'clasp.a','Lids'),('B',-7,'saddler.a','Baskets')]),
 2:('The Plate Room',[('F',-42,'clasp.b','Handles'),('E',-35,'husk.b','Plates'),('D',-28,'last.b','The Lasts'),('C',-21,'crossing.a','Eyes Behind'),('B',-14,'saddler.b','Seams'),('A',-7,'rasp.c','Gloss')]),
 3:('The Parlour',[('E',-42,'husk.c','Shoulders'),('D',-35,'last.c','Little Roofs'),('C',-28,'clasp.c','Bolts'),('B',-21,'graft.a','The Pots'),('A',-14,'parlour','The Show House')]),
 4:('The Mews',[('D',-42,'husk.d','Spines'),('C',-35,'clasp.d','Folded Hands'),('B',-28,'harp','The Harp'),('A',-21,'saddler.c','Saddles')]),
 5:('The Proof House',[('G',-35,'clasp.e','Grips'),('F',-28,'rasp.a','Triggers'),('E',-21,'crossing.b','Sights'),('D',-14,'rasp.d','The Governor'),('C',-7,'saddler.e','Oil and Cell')]),
 6:('The Lamp Room',[('G',-28,'clasp.f','Shelter'),('F',-21,'crossing.c','The Crossing'),('E',-14,'saddler.d','Cases'),('D',-7,'rasp.e','Glass')]),
 7:('The Glovers',[('G',-21,'clasp.g','Handshake'),('F',-14,'rasp.b','The File'),('E',-7,'clasp.h','Thimbles')])}
ASIDE=[('G',-14,'scullery.c','The Wash'),('G',-7,'rebuild.a','Plain Bodies'),('C',-42,'wipe.c','Soot'),('A',-28,'graft.b','Heads Wanted')]
ZERO=[('G',0,'crossing.d','Taken Back'),('D',0,'proof.b','The Dark Room'),('C',0,'round','The Round'),('B',0,'graver.a','Signatures'),('A',0,'graver.b','Signatures')]

# ---------------------------------------------------------------- the river of heads: down the left wall, over the fires, up the right one, through the window in the street
RIVERL={-14:['exam.b'],-21:['headline','header.a','header.b','header.c','header.d','copyist'],-28:['exam.a','wipe.a','quiet'],-35:['wipe.b']}
RIVERR={-42:['wipe.c'],-28:['graft.b'],-21:['off.saddler.c','graft.a','crossing.a','fitting','crossing.b','crossing.c','off.clasp.g'],-7:['rebuild.a']}
def river(h):
    ID=h.ID; I=h.I; way=h.way; node=h.node; v=.41; first=[None]; last=[None]
    seq=[]        # (node, points before it)
    def go(*pts):
        seq.append(('p',pts))
    def stop(n,p): seq.append(('n',n,p))
    def terrace(side,f,up):
        a=round(25.6+I(f),2) if side=='L' else round(66.4-I(f),2); y=f+2.0; s=1 if up else -1; lo,hi=(27.6 if f==0 else 29.0),81.4
        k=-f//7; arches=[(mid(COL[k]),.62)] if k<7 else []
        if f==-7: arches.append((71.6,.95))
        if f==0 and side=='R': arches.append((46.0,1.1))                  # over the door in the parapet, by which the scout goes out under the rails
        ev=[]
        for b,w in arches: ev+=[(b-w-1.0,('h',y)),(b-w,('h',y+2.1)),(b+w,('h',y+2.1)),(b+w+1.0,('h',y))]
        def hi_at(b):
            for c,w in arches:
                d=abs(b-c)
                if d<=w: return y+2.1
                if d<w+1.0: return round(y+2.1*(w+1.0-d),2)
            return y
        for id in (RIVERL if side=='L' else RIVERR).get(f,[]):
            m=ID[id.replace('off.','')]; b={'fitting':54.0}.get(id,m['b']); w=.5
            if id.startswith(('header','off.')): ev.append((b,('s',id+'>')))
            else: ev+=[(b-w*s,('s','>'+id)),(b+w*s,('s',id+'>'))]
        if side=='R' and f==-7: ev.append((76.7,('s','crossing.d>')))
        if side=='L' and f==0: ev.append((64.1,('s','broker>')))
        ev=[e for e in ev if lo<e[0]<hi]; ev.sort(key=lambda e:e[0]*s)
        go((a,lo if up else hi,y))
        for b,(k,x) in ev:
            if k=='h': go((a,round(b,2),x))
            else: stop(x,(a,round(b,2),hi_at(b)))
        go((a,hi if up else lo,y))
        return (a,hi if up else lo,y)
    e=None
    for i,f in enumerate((0,-7,-14,-21,-28,-35,-42)):
        if e:                                                         # down before the edge of the upper storey, and then sideways
            a=round(25.6+I(f),2)
            go((e[0],e[1],f+2.0),(a,e[1],f+2.0))
        e=terrace('L',f,i%2==0)
    go((31.3,81.4,-40.0),(31.3,78.3,-37.0)); stop('slot',(46.0,78.3,-37.0)); go((60.7,78.3,-37.0),(60.7,81.4,-40.0))
    e=None
    for i,f in enumerate((-42,-35,-28,-21,-14,-7,0)):
        if e:
            a=round(66.4-I(f),2); go((a,e[1],e[2]),(a,e[1],f+2.0))      # up at the line of the upper storey
        e=terrace('R',f,i%2==1)
    a1=round(66.4-I(0),2); a0=round(25.6+I(0),2)
    go((a1,19.2,2.0),(a1,18.0,3.8),(a1,16.6,3.8),(a1,15.4,2.6)); wa=ID['weigh.a']['a']; stop('weigh.a>',(wa,15.4,2.6)); go((a0,15.4,2.6),(a0,16.8,3.8),(a0,26.4,3.8))
    # cut it at its stops
    names=[]; pts=[]; pieces=[]; cur=None; buf=[]
    flat=[]
    for x in seq:
        if x[0]=='p': flat+=[(None,p) for p in x[1]]
        else: flat.append((x[1],x[2]))
    i0=next(i for i,x in enumerate(flat) if x[0]); flat=flat[i0:]+flat[:i0]+[flat[i0]]
    h.riverpts=[p for _,p in flat]
    start=None; buf=[]
    for n,p in flat:
        buf.append(p)
        if n:
            if start is not None: pieces.append((start,n,buf))
            start=n; buf=[p]
            if 'r:'+n not in h.N: node('r:'+n,p)
    for x,y,b in pieces: way('river.'+y.strip('>')+('.on' if y.endswith('>') else ''),'Cups','r:'+x,'r:'+y,v,*b,ring='river',car='cups')
    # the spurs: over the heads of whoever walks on the gallery, between the two gates of the box
    for side,T in (('L',RIVERL),('R',RIVERR)):
        for f,l in T.items():
            o=1 if side=='L' else -1; up=(-f//7)%2==0 if side=='L' else ((f+42)//7)%2==1; s=1 if up else -1
            for id in l:
                m=ID[id.replace('off.','')]; b={'fitting':54.0}.get(id,m['b']); ax=(21.0+I(f)) if side=='L' else (71.0-I(f)); y=f+4.1
                q=lambda e:[(round(ax,2),round(b+e,2),f+2.8),(round(ax+o*.5,2),round(b+e,2),y),(round(ax+o*3.6,2),round(b+e,2),y)]
                if id.startswith('off.'): way(id,'Cups',id[4:],'r:'+id+'>',.4,*q(0),h.N['r:'+id+'>'],cap=3)
                elif id.startswith('header'): way('up.'+id,'Cups',id,'r:'+id+'>',.6,(m['a']-1.36,m['b']-1.18,f+3.62),(m['a']-1.36,m['b']-2.9,f+3.4),(m['a']-1.0,m['b']-2.9,f+1.95),(m['a']+2.4,m['b']-2.6,f+1.95),(m['a']+2.9,m['b']-.3,f+1.95),(m['a']+3.0,m['b'],y),(m['a']+6.6,m['b'],y),h.N['r:'+id+'>'],cap=5)
                else: way('in.'+id+('.h' if 'in.'+id in h.WID else ''),'Cups','r:>'+id,id,.4,h.N['r:>'+id],*q(-.5*s)[::-1],cap=3); way('out.'+id+('.h' if 'out.'+id in h.WID else ''),'Cups',id,'r:'+id+'>',.4,*q(.5*s),h.N['r:'+id+'>'],cap=3)
    m=ID['crossing.d']; f=-7; way('back.heads','Cups','crossing.d','r:crossing.d>',.4,(m['gin'][0]-.4,76.7,2.6),(m['gin'][0]-.4,76.7,f+4.1),(66.9-I(f),76.7,f+4.1),h.N['r:crossing.d>'],cap=3)
    way('slot','Cups','r:slot','old',.4,h.N['r:slot'],(46.0,79.7,-37.4),cap=2)
    w=ID['weigh.a']; way('weigh.head','Cups','weigh.a','r:weigh.a>',.4,(w['a'],19.0,2.4),(w['a'],18.2,3.6),(w['a'],16.1,3.6),h.N['r:weigh.a>'],cap=4)

# ---------------------------------------------------------------- what stands and carries: (name, a0,a1,b0,b1,y0,y1); 'soft': whatever goes on a belt, in a chute, on a rope makes its hole in it
def solids(h):
    I=h.I; k=h.kuro; S=h.S
    def s(n,a0,a1,b0,b1,y0,y1,soft=False): S.append(dict(id=n,box=(min(a0,a1),max(a0,a1),b0,b1,y0,y1),soft=soft))
    for f in FLOORS:
        i=I(f)
        for side in 'LR':
            X=(lambda a:a) if side=='L' else (lambda a:92-a); n=f'{side}{f} '
            cut=f in(-35,-42)                                         # A and B are the press
            if f==-49: continue
            if side=='L' and f==-14: s(n+'boxes',X(15+i),X(21+i),26,66,f,f+1,True); s(n+'gallery',X(21+i),X(26+i),26,82,f,f+1,True)
            else: s(n+'boxes',X(15+i),X(21+i),42 if cut else 26,82,f,f+1,True); s(n+'gallery',X(21+i),X(26+i),42 if cut else 26,82,f,f+1,True)
            if cut: s(n+'catwalk',X(24.0),X(25.2),26,42,f,f+1,True)
            s(n+'alley',X(10),X(14+i),26,82,f,f+1,True); s(n+'corridor',X(2 if side=='L' else 2),X(26+i),82,84,f,f+1,True)
    for f in FLOORS:
        i=I(f)
        for side in 'LR':
            X=(lambda a:a) if side=='L' else (lambda a:92-a); n=f'{side}{f} '
            s(n+'back wall',X(14+i),X(15+i),42 if f in(-35,-42,-49) else 26,82,f+1,f+7,True)
            for j in range(8):
                b=26+8*j
                if f in(-35,-42,-49) and j<2: continue
                if side=='R' and f==-21 and j==4: continue             # the fitting room and the sights: 15 m
                if side=='R' and f==0 and j==5: continue               # the lane
                if side=='R' and f==-7 and j==6: continue              # plain bodies
                if side=='L' and f in(-14,-21) and j==6: continue      # the stage of the copyist
                if side=='R' and f==-49 and 2<=j<=6: s(n+f'pier {j}',X(15+i),X(20+i),b-.5,b+.5,f+1,f+7,True); continue   # (the rolls: a slot through each)
                s(n+f'pier {j}',X(15+i),X(20+i),b-.5,b+.5,f+1,f+7)
    # the long stairs, with 2.6 m over every step
    for side in 'LR':
        X=(lambda a:a) if side=='L' else (lambda a:92-a)
        for q in range(7):
            f=-7*q; m=30+8*q; i=I(f); j=I(f-7)
            s(f'stair {side} landing {f}',X(26+i),X(30.5+(I(f+7) if q else i)),m-.6,m+.6,f+.2,f+2.9)
            for z in range(7):
                lo=m+.6+z*.971 if q<6 else m-.6-(z+1)*.971
                s(f'stair {side} step {f}.{z}',X(28.5+i),X(30.5+i),lo,lo+.971,f-z-.8,f-z+2.6)
    # the hall
    top=62 if not k else 44
    s('the old lady, over the fires',41.2,50.8,79.9,89.5,-20,top)
    for i,(x,y) in enumerate([(41.5,49.5),(50.5,49.5),(41.5,58.5),(50.5,58.5)]): s(f'leg {i}',x-.7,x+.7,y-.7,y+.7,-49,-28)
    s('cabin',40,52,48,60,-28.5,-20.8)
    s('bridge -28',30.5+I(-28),61.5-I(-28),61.4,62.6,-28.0,-24.4); s('bridge -14',30.5+I(-14),61.5-I(-14),45.3,46.7,-14.0,-10.4)
    u0=h.E['u1']-3.6; u9=h.E['hd']+3.3
    s('Knife Edge, walk',26+I(-7),66-I(-7),70.6,72.6,-7.2,-6.0); s('Knife Edge, deck',u0,u9,72.6,79.8,-7.2,-6.0)
    s('balcony',41,51,26,29,6.5,10.5); s('walk to the mast',45.2,46.8,29,53,6.6,10.4); s('mast',45.3,46.7,53.3,54.7,-20.8,15); s('cab of the points',44,48,52,56,15,19.6); s('walk between the wheels',45.3,46.7,38.6 if not k else 39.4,52,16.4,19.6)
    py=20.5 if not k else 28.5; s('the tongue',44.4,47.6,27.1,28.7,py-3.3,py+.3)
    la=38.0 if not k else 54.0; s('lantern',la-1.5,la+1.5,76.8,79.4,17.0,20.0)
    s('flue a',35.0,38.2,87.9,90.0,-35,80 if not k else 7); s('flue b',53.8,57.0,87.9,90.0,-35,80 if not k else 7)
    s('runway of ladle a',31,61,70.0,71.2,-33.6,-32.4); s('runway of ladle b',31,61,74.6,75.8,-33.6,-32.4); s('runway of the magnet',33,59,67.0,68.2,-36.6,-35.4)
    s('ladle a goes here',34,58,69.0,72.2,-44.4,-33.6); s('ladle b goes here',34,58,73.6,76.8,-44.4,-33.6); s('the magnet goes here',34,58,66.4,68.8,-44.4,-36.6)
    for x in (36,56):
        for b in (31,45,59,73): s(f'hood {x} {b}',x-.6,x+.6,b-.6,b+.6,-35.6,-34.4)
    # wells and shafts
    s('the Step, left',10,14,21.5,25.5,-56,10); s('the Step, right',78,82,21.5,25.5,-56,10); s('stair SW',15,19,14.5,25.5,-56,12); s('stair SE',73,77,14.5,25.5,-56,12)
    s('stair NW',2,14,84,90,-56,7); s('cage NW',14.5,17.5,85,88,-56,7); s('stair NE',85.5,90,84,90,-56,7); s('cage NE',82,85,84.5,87.5,-56,7)
    s('engine room',44,56,13,21,-28,-12)
    # the walls of the lot and of the hall; the bare wall has openings: (a0,a1,y0,y1)
    s('north wall',0,92,90.4,92,-60,80); s('west wall',0,1,0,92,-60,7); s('east wall',91,92,0,92,-60,7)
    x0=(32.0 if not k else 40.0)+1.4; x1=x0+3; ex=50.2 if not k else 55.0
    op=[(x0-1,x0+1,-4.2,-.2,'the loop comes back'),(x1-1,x1+1,-4.2,-.2,'the loop goes out'),(ex-1,ex+1,-46.2,-42.2,'express'),(64.8-I(0)-1.2,68.2-I(0)+1.2,2.9,6.8,'ring 0'),(65.9-I(0),66.9-I(0),1.6,3.0,'river'),(25.1+I(0),26.1+I(0),3.4,5.0,'river'),(20.4+I(0),23.0+I(0),1.0,3.7,'the slot, the rubber curtain')]
    h.OP=op
    ys=sorted({-60,7}|{y for o in op for y in o[2:4]})
    for y0,y1 in zip(ys,ys[1:]):
        xs=sorted({0,92}|{x for o in op if o[2]<=y0 and o[3]>=y1 for x in o[:2]})
        for x,z in zip(xs,xs[1:]):
            if any(o[0]<=x and o[1]>=z and o[2]<=y0 and o[3]>=y1 for o in op): continue
            s(f'the bare wall {x:.1f}-{z:.1f}',x,z,25.0,26.0,y0,y1,True)
    if not k:
        s('nave wall left',24.6,26,26,90,7.0,22); s('nave wall right',66,67.4,26,90,7.0,22)
    else:
        s('slab wall left',32,34,26,90,7.0,56); s('slab wall right',58,60,26,90,7.0,56); s('slab wall north',32,60,90.4,92,7,56)
# ---------------------------------------------------------------- goods: what comes off, what is left, what is made; behind the walls and under the floor
def goods(h):
    ID=h.ID; I=h.I; k=h.kuro; node=h.node; N=h.N
    PIT={'Belt':.45,'Chute':3.0,'Lift':.8,'Line':.467,'Wire':6.0,'Plate':.55,'Pipe':12.0}
    def g(id,kind,a,b,*pts,car=None,v=None,cap=None):
        pts=[N[p] if isinstance(p,str) else p for p in pts]
        for n,p in ((a,pts[0]),(b,pts[-1])):
            if n not in ID and n not in N and n not in ('store','lane','lorry','river'): node(n,p)
        car=car or {'Belt':'load','Chute':'chute','Lift':'lift','Line':'line','Wire':'wire','Plate':'plate','Pipe':'pipe'}[kind]
        return h.way(id,kind,a,b,v or PIT[kind],*pts,car=car,cap=cap)
    def sk(id,x,y,z):                                              # a socket of a machine, as its station file writes it
        m=ID[id]; a,b=m['a'],m['b']; f=m['f']+1; L=m['look']
        return {'E':(a-z,b-x,f+y),'W':(a+z,b+x,f+y),'S':(a-x,b+z,f+y),'N':(a+x,b-z,f+y)}[L]
    N_store=(70.2,17.0) if not k else (22.6,18.6)
    j0,j7,j14,j21,j28,j35=I(0),I(-7),I(-14),I(-21),I(-28),I(-35)
    # ---- the slot: from both scales past the five who take off them what they have with them, to the tongue
    P=1.14; sl=18.55+j0; w=ID['weigh.a']; wx=w['a']+1.95
    node('R.row',(21.9+j0,26.9,P))
    g('slot.a','Plate','weigh.a','R.row',(wx,22.4,P),(wx,23.9,P),(21.9+j0,23.9,P),'R.row')
    g('slot.b','Plate','weigh.b','R.row',(9.3,31.6,P),(9.7,26.9,P),'R.row')
    g('slot.1','Plate','R.row','porter','R.row',(19.2+j0,27.0,P),(sl,27.7,P))
    for u,v in (('porter','magpie'),('magpie','rattle'),('rattle','locks')): g(f'{u}.{v}','Plate',u,v,(sl,ID[u]['b']+2.3,P),(sl,ID[v]['b']-2.3,P))
    g('locks.receive','Plate','locks','receive',(sl,56.3,P),(sl,57.2,P),(21.7+j0,58.4,P),(21.7+j0,69.0,P),(21.3+j0,70.0,P))
    g('receive.hang','Belt','receive','hang.a',sk('receive',-3.30,.90,1.60),sk('hang.a',3.40,.90,.85),v=.3)
    # whoever is let down, whole, glides along before the counters into the Store
    hb=ID['hang.b']; bw=17.7 if not k else 16.7; pk=(69.4,17.7,.2) if not k else (24.0,17.7,.2); g('hang.b.store','Plate','hang.b','store',(hb['a'],18.4,.2),(hb['a'],bw,.2),(pk[0],bw,.2),(N_store[0],N_store[1],.2),v=.55)
    # what they had: behind the four, to the broker; and on a wire along the front into the Store
    q=16.05+j0; g('row.belt','Belt','porter','broker',(q,32.3,1.8),(q,59.7,1.8),car='tray',v=.42)
    node('S1',(12.4,34.0,-1.0)); node('S2',(12.4,28.6,6.2)); sx,sy=(70.2,17.0) if not k else (22.6,18.6); node('store',(sx,sy,3.6))
    p=sk('strip.b',-1.98,5.62,1.66); g('wire.strip.b','Wire','strip.b','S1',p,(14.5+j7,p[1],-1.0),(12.4,p[1],-1.0),'S1')
    p=sk('strip.a',-1.98,5.62,1.66); g('wire.strip.a','Wire','strip.a','S1',p,(14.5+j7,p[1],-1.0),(12.4,p[1],-1.0),'S1')
    g('wire.1','Wire','S1','S2','S1',(12.4,28.6,-1.0),'S2')
    p=sk('broker',-1.16,3.07,1.26); g('wire.broker','Wire','broker','S2',p,(p[0],p[1],6.2),(13.4,p[1],6.2),(13.4,28.6,6.2),'S2')
    if not k: g('wire.2','Wire','S2','store','S2',(12.4,26.6,6.2),(20.6,26.6,6.2),(20.6,16.4,6.2),(70.2,16.4,6.2),'store')
    else: g('wire.2','Wire','S2','store','S2',(12.4,26.6,6.2),(21.4,26.6,6.2),(21.4,18.6,6.2),'store')
    p=sk('broker',-2.05,2.62,.74); g('broker.head','Cups','broker','r:broker>',p,(19.4+j0,64.1,4.1),(24.9+j0,64.1,4.1),N['r:broker>'],car='cups',v=.4,cap=3)
    # ---- arms and legs. The good arms go forward again and over the hall by a rope, holding on to it by themselves; everything else down the slide
    a0=13.3; ya=-12.2
    for i,u in enumerate(('undoer.a','undoer.b','undoer.c')):
        p=sk(u,2.35,.95,2.6); node(f'A{i+1}',(a0,p[1],ya)); g(f'arms.{u[-1]}','Belt',u,f'A{i+1}',(15.0+j14,p[1],-11.9),(14.2+j14,p[1],ya),f'A{i+1}',v=.3)
        p=sk(u,-2.35,.95,2.6); n=f'L{i+1}'; node(n,(13.0,p[1],-15.2)); g(f'limbs.{u[-1]}','Chute',u,n,(15.2+j14,p[1],-11.9),(13.4+j14*.9,p[1],-13.7),*([(13.0,p[1],-15.2)] if not k else [(19.0,p[1],-15.0),(13.0,p[1],-15.2)]))
    g('arms.1','Belt','A1','A2','A1','A2',v=.3); g('arms.2','Belt','A2','A3','A2','A3',v=.3)
    node('A4',(a0,59.1,-9.85)); g('arms.3','Belt','A3','A4','A3',(a0,57.4,ya),'A4',v=.3)
    rx=66.0-j14
    g('hands','Line','A4','scullery.c','A4',(30.0+j14,59.1,-9.85),(rx-4.4,78.2,-9.6),(rx+1.2,79.8,-9.6),(rx+2.8,82.9,-9.4),(sk('scullery.c',3.3,5.3,-.26)[0],83.0,-7.9),sk('scullery.c',3.3,5.3,-.26),v=.05)
    node('SL',(8.6,47.2,-15.2)); g('limbs.1','Belt','L1','L2','L1','L2',v=.3); g('limbs.2','Belt','L2','L3','L2','L3',v=.3); g('limbs.3','Belt','L3','SL','L3','SL',v=.3) if N['L3'][1]>47 else g('limbs.3','Belt','L3','SL','L3',(13.0,47.2,-15.2),'SL',v=.3)
    p=sk('receive',-1.4,.6,2.5); node('L4',(10.6,49.6,-15.2)); g('receive.limbs','Chute','receive','L4',(15.2+j0,p[1],1.8),(13.0+(j0*.75 if k else 0),p[1],.2),(13.0,p[1],-1.6 if not k else -5.0),(13.0,p[1],-14.2),(10.6,p[1]-1.0,-15.2),'L4',v=.6)
    w=h.WID['limbs.3']; h.W.remove(w); del h.WID['limbs.3']; g('limbs.3','Belt','L3','L4','L3','L4',v=.3); g('limbs.4','Belt','L4','SL','L4',(9.6,47.8,-15.2),'SL',v=.3)
    # the slide: a turn to every storey, 40 degrees
    hx=[]; 
    for i in range(0,31): t=math.radians(90-45*i); hx.append((5.7+1.4*math.cos(t),46.0+1.4*math.sin(t),-15.4-i*.83))
    node('S.foot',(7.4,49.0,-40.0)); g('slide','Chute','SL','S.foot','SL',(6.2,47.5,-15.4),*hx,'S.foot',v=2.0)
    node('WA',(13.2,50.6,-39.9)); g('wash.in','Belt','S.foot','WA','S.foot',(8.6,50.6,-39.9),'WA',v=.3)
    g('wash.a','Belt','WA','scullery.a','WA',(13.2,46.0,-39.9),(15.2,46.0,-39.9),v=.3); g('wash.b','Belt','WA','scullery.b','WA',(13.2,54.0,-39.9),(15.2,54.0,-39.9),v=.3)
    # washed: up on a line by tower A and along the front into the Store
    g('washing','Line','scullery.a','store',sk('scullery.a',-3.3,5.3,-.26),(18.26,58.0,-35.7),(12.0,58.0,-36.4),(12.0,33.0,-36.4),(5.7,31.0,-36.4),(5.7,31.0,-2.0),(11.2,30.2,-2.0),(11.2,30.2,6.0),(11.2,27.3,6.0),*([(21.6,27.3,6.0),(21.6,17.6,6.0),(69.0,17.6,6.0)] if not k else [(22.4,27.3,6.0),(22.4,20.4,6.0)]),(N['store'][0],N['store'][1]+.6,4.6))
    g('wash.crop','Belt','scullery.b','hopper.a',(15.2,56.2,-40.0),(12.6,56.2,-40.0),(9.4,54.8,-38.6),(6.9,54.6,-37.7),v=.3)
    # ---- the crop: two mouths in the lane, forty metres of dark, two hoppers, one belt under the ceiling past every mouth, and what nobody takes falls on the heap
    for u,b in (('a',54.0),('b',62.0)):
        g('tip.'+u,'Chute','lane','hopper.'+u,(5.0,b-1.0,1.0),(4.0,b-.6,-20.0),(3.1,b+.55,-37.7))
    g('pull.crop','Chute','pull','hopper.a',(17.7+j14,54.0,-13.1),(17.4+j14,54.0,-13.45),(13.4+j14,54.0,-13.5),(12.6+j14*.75,54.0,-15.0),*([(8.4,54.0,-19.8)] if not k else [(12.0,54.0,-20.2),(8.4,54.0,-23.8)]),(6.4,53.0,-26.0),(4.0,52.0,-38.0))
    g('copyist.crop','Chute','copyist','hopper.b',(15.0+j21,75.3,-19.4),(12.6,75.3,-21.6-j21*.8),(12.6,75.3,-36.8),(12.2,72.0,-37.2),(8.6,64.6,-37.4),(4.0,60.0,-38.0),v=1.5)
    yc=-42.75; node('KN0',(11.6,62.0,yc)); node('KN1',(11.6,70.0,yc)); node('KN2',(11.6,75.6,yc)); node('KS0',(11.6,54.0,yc)); node('KS1',(11.6,46.0,yc)); node('KS2',(11.6,43.4,yc))
    g('crop.b','Belt','hopper.b','KN0',(6.3,62.0,-46.3),'KN0'); g('crop.a','Belt','hopper.a','KS0',(6.3,54.0,-46.3),'KS0')
    g('crop.n1','Belt','KN0','KN1','KN0','KN1'); g('crop.n2','Belt','KN1','KN2','KN1','KN2'); g('crop.s1','Belt','KS0','KS1','KS0','KS1'); g('crop.s2','Belt','KS1','KS2','KS1','KS2')
    g('crop.mangle','Chute','KN0','mangle','KN0',(14.9,62.0,-43.0),(17.6,62.0,-45.3)); g('crop.jaws','Belt','KN1','jaws','KN1',(15.4,70.0,-42.8)); g('crop.shredder','Belt','KN2','shredder','KN2',(16.9,75.6,-43.0))
    g('crop.cuber.b','Chute','KS0','cuber.b','KS0',(14.4,54.0,-43.2),(16.1,54.0,-44.4)); g('crop.cuber.a','Chute','KS1','cuber.a','KS1',(14.4,46.0,-43.2),(16.1,46.0,-44.4))
    yt=-49.7; node('H0',(22.4,79.0,yt)); node('heap',(46.0,67.6,-48.6))
    g('crop.heap','Belt','KN2','H0','KN2',(11.6,82.9,yc),(12.6,83.0,-44.0),(20.6,83.0,yt),(22.4,81.6,yt),'H0')
    # scrap: under the floor, to the first furnace; and to the heap under the magnet, that feeds the other one
    node('H1',(22.4,71.0,yt)); g('jaws.scrap','Chute','jaws','H1',(20.8,70.6,-48.6),(22.4,71.0,yt)); g('shredder.scrap','Chute','shredder','H0',(20.8,78.4,-48.6),'H0')
    g('scrap.1','Belt','H0','H1','H0','H1',v=.6); g('scrap.heap','Belt','H1','heap','H1',(22.4,67.6,yt),(42.4,67.6,yt),(45.0,67.6,-48.8),v=.6)
    g('scrap.fire','Belt','H1','furnace.a','H1',(24.6,69.4,-50.5),(29.6,69.4,-50.5),(29.6,83.6,-50.5),(30.9,84.2,-50.5),(30.9,84.2,-34.3),(33.2,84.0,-34.3),v=.6)
    g('magnet.fire','Belt','magnet','furnace.b',(58.6,66.6,-48.8),(58.6,65.4,yt),(61.4,65.4,yt),(61.4,83.6,yt),(61.0,84.2,yt),(61.0,84.2,-34.3),(58.8,84.0,-34.3),v=.6)
    # ---- pressed: one belt under the left machines and one under the right press, both into the tunnel, and up the goods hoist
    yp=-49.7; xp=18.75; node('C1',(xp,57.4,yp)); node('C2',(xp,49.6,yp)); node('TW',(xp,48.0,-54.4)); node('TE',(80.6,48.0,-54.4)); node('J49',(84.6,29.2,-54.4)); node('J7',(84.6,29.2,-4.9)); node('J14',(84.6,29.2,-11.9))
    g('mangle.out','Chute','mangle','C1',(xp,65.4,-46.8),(xp,65.4,-48.8),(xp,64.4,yp),'C1',v=.6); g('cuber.b.out','Chute','cuber.b','C1',(xp,56.9,-47.5),'C1'); g('cuber.a.out','Chute','cuber.a','C2',(xp,48.9,-47.5),'C2')
    g('cubes.1','Belt','C1','C2','C1','C2',v=.3); g('cubes.2','Belt','C2','TW','C2',(xp,49.0,-50.6),(xp,48.4,-54.0),'TW',v=.3); g('brick.out','Belt','press.w','TW',(xp,36.0,yp),(xp,43.6,yp),(xp,47.4,-54.0),'TW',v=.3)
    g('crop.tunnel','Chute','KS2','TW','KS2',(10.6,42.6,-43.6),(10.6,42.6,-50.0),(12.4,45.4,-53.4),(15.4,48.0,-54.4),'TW',v=1.5)
    node('TM',(52.0,48.0,-54.4)); g('tunnel.1','Belt','TW','TM','TW','TM'); g('tunnel.2','Belt','TM','TE','TM','TE'); g('tunnel.3','Belt','TE','J49','TE',(84.6,48.0,-54.4),'J49')
    g('ingots.a','Belt','cast.a','TM',(33.2,66.0,-48.6),(33.2,65.0,-50.4),(33.2,58.0,-51.6),(43.0,46.6,-51.8),(51.0,46.6,-54.0),'TM',v=.3); g('ingots.b','Belt','cast.b','TM',(51.2,66.0,-48.6),(51.2,64.0,-50.4),(51.2,52.0,-51.8),'TM',v=.3)
    g('book.out','Belt','book','TM',(35.8,37.0,-48.6),(35.8,36.0,-50.2),(46.0,36.0,-51.0),(52.0,42.0,-53.6),'TM',v=.3); g('forge.out','Belt','forge.b','TM',(58.1,50.0,-48.6),(59.4,48.0,-51.2),(56.0,46.8,-54.0),'TM',v=.3)
    g('bars.a','Belt','cast.a','forge.a',(36.1,66.4,-47.5),(40.0,64.8,-47.5),(40.0,49.6,-47.5),(38.8,48.6,-47.5),v=.25); g('bars.b','Belt','cast.b','forge.b',(54.1,66.4,-47.5),(51.9,64.8,-47.5),(51.9,55.2,-47.5),(53.2,54.2,-47.5),v=.25)
    # oil by weight: in cans from the foot of the tank, to the hoist like cubes and bars
    node('tank',(9.0,38.0,-47.6)); g('oil','Belt','tank','TW','tank',(10.4,37.0,-49.8),(15.6,36.6,-53.0),(16.2,42.0,-54.4),'TW',v=.3)
    # hooks for the two wheels: under the floor, up at the north end of the alley
    node('J.i7',(13.2,80.7,-4.6)); g('hooks','Belt','forge.a','J.i7',(33.6,54.6,-48.6),(29.6,56.0,-51.4),(24.6,56.0,-51.9),(24.6,81.4,-51.9),(13.2,81.4,-51.9),(13.2,80.7,-50.0),'J.i7',v=.6)
    g('hooks.c','Belt','J.i7','hang.c','J.i7',(14.6+j7,80.6,-4.6),(16.0+j7,80.4,-5.4),v=.3); g('hooks.a','Lift','J.i7','hang.a','J.i7',(13.2,80.7,2.4),(16.0+j0,80.4,1.6))
    # trunks that are nobody's: out of the lane to the second wheel
    g('trunks','Belt','lane','hang.c',(7.4,74.6,1.0),(8.4,74.6,-1.2),(14.4+j7,74.6,-1.2),(17.15+j7,74.6,-4.6),v=.3,car='belt')
    # ---- the right side. The rolls: a bar goes from box to box, flatter each time
    g('bar.1','Belt','press.e','stand.1',(74.0,40.6,-46.4),(74.0,42.8,-46.4),v=.3)
    for i in range(1,5): g(f'bar.{i+1}','Belt',f'stand.{i}',f'stand.{i+1}',(74.0,ID[f'stand.{i}']['b']+3.2,-46.4),(74.0,ID[f'stand.{i+1}']['b']-3.2,-46.4),v=.3)
    g('plates','Belt','stand.5','J46',(77.2,79.0,-46.6),(79.2,79.0,-46.6),(79.2,30.6,-46.6),(82.4,29.2,-46.6),(84.6,29.2,-46.6),v=.3)
    # the goods hoist, one well for everything on the right: sixteen ropes
    g('hoist.1','Lift','J49','J46','J49','J46'); node('J28',(84.6,29.2,-25.4)); g('hoist.2','Lift','J46','J28','J46','J28'); node('J21',(84.6,29.2,-18.6)); g('hoist.2b','Lift','J28','J21','J28','J21'); g('hoist.2c','Lift','J21','J14','J21','J14'); g('hoist.3','Lift','J14','J7','J14','J7'); node('D0',(84.6,29.2,2.0)); g('hoist.4','Lift','J7','D0','J7','D0'); g('to.lorry','Belt','D0','lorry','D0',(87.0,31.6,2.0),v=.45)
    # from the hoist into the Store: a passage under the front
    tx=ID['tally']; ex=(70.6,15.0) if not k else (22.6,16.0)
    g('to.store','Belt','J7','store','J7',(84.6,13.2,-4.9),(72.0,13.2,-4.9),*([(70.6,15.0,-4.9)] if not k else [(70.6,16.4,-5.2),(22.6,16.4,-5.2)]),(N['store'][0],N['store'][1]-.9,-4.6),(N['store'][0],N['store'][1]-.9,2.4),v=.45)
    # washed arms: to the Glovers, to the two others that take an arm that is nobody's, and to the Store
    yb=-11.6; node('E14',(79.4,74.7,yb)); p=sk('scullery.c',-3.3,2.40,.90)
    g('arms.e','Belt','scullery.c','E14',(p[0]+1.0,p[1],p[2]),(77.4-j14,p[1],yb),'E14',v=.3); g('store.14','Belt','E14','J14','E14',(79.4,31.0,yb),(82.4,29.2,-11.9),'J14',v=.45)
    node('E21',(80.4,78.0,-18.6)); node('E35',(80.4,78.0,-32.6)); g('arms.21','Chute','E14','E21','E14',(80.2,76.4,-12.8),(80.4,78.0,-15.0),'E21'); node('E28',(80.4,78.0,-23.4)); g('arms.28','Chute','E21','E28','E21','E28'); g('arms.35','Chute','E28','E35','E28','E35')
    g('arm.clasp.f','Chute','E28','clasp.f','E28',(77.2-j28,78.0,-25.4),v=1.5); g('arm.clasp.c','Belt','E28','clasp.c','E28',(79.0,76.4,-23.4),(79.0,47.4,-23.4),(77.2-j28,46.0,-24.0),v=.45)
    for s_,n,e in (('clasp.g','E21',j21),('clasp.e','E35',j35)): m=ID[s_]; g('arm.'+s_,'Belt',n,s_,n,(77.2-e,78.0,m['f']+2.2),v=.3)
    g('arm.clasp.b','Chute','E35','clasp.b','E35',(80.4,76.6,-36.0),(80.4,72.0,-39.4),(77.2,70.0,-39.8),v=1.5)
    # nobody's trunks, by the tunnel: to the two that take plates or a spine
    node('X42',(80.4,57.0,-39.6)); g('trunk.up','Lift','TE','X42','TE',(80.4,57.0,-54.4),'X42'); node('X35',(80.4,57.0,-32.8)); node('X42n',(81.4,61.6,-40.0))
    g('trunk.husk.d','Belt','X42','husk.d','X42',(77.2,55.6,-40.4),v=.3); g('trunk.up2','Lift','X42','X35','X42','X35'); g('trunk.husk.b','Belt','X35','husk.b','X35',(80.4,61.0,-32.8),(77.2-j35,62.6,-33.2),v=.3)
    g('trunk.n','Belt','X42','X42n','X42',(81.4,58.4,-39.9),'X42n',v=.45); g('trunk.husk.c','Belt','X42n','husk.c','X42n',(77.2,63.0,-40.4),v=.3); g('trunk.husk.a','Belt','X42n','husk.a','X42n',(81.4,76.4,-40.0),(80.6,78.2,-40.0),(77.2,79.0,-40.4),v=.45)
    # bodies out of the sand, one storey further, to whoever puts heads on them two boxes on
    g('body.last.d','Lift','X35','last.d','X35',(80.4,57.0,-25.8),(80.4,60.6,-25.8),(77.2-j28,61.4,-26.2))
    # the empty heads of those who are in brass by now: up to the Store
    j=j21
    for s_,n in (('crossing.c','Y3'),('crossing.b','Y2'),('crossing.a','Y1')): m=ID[s_]; node(n,(79.0,m['b'],-18.6)); g('blank.'+s_[-1],'Belt',s_,n,(77.2-j,m['b'],-18.4),n,v=.3)
    g('blank.1','Belt','Y3','Y2','Y3','Y2',v=.45); g('blank.2','Belt','Y2','Y1','Y2','Y1',v=.45); g('blank.3','Belt','Y1','J21','Y1',(79.0,31.0,-18.6),(82.4,29.2,-18.6),'J21',v=.45)
    # what is left over on the chair when a road is at its end goes through the flap behind the last box, down one shaft, to Tuesday
    for n,b in (('Z7',62.0),('Z6',54.0),('Z5',46.0),('Z1',38.0),('Z2',31.0)): node(n,(80.6,b,-8.2))
    for s_,n in (('clasp.h','Z7'),('rasp.e','Z6'),('saddler.e','Z5'),('saddler.a','Z1'),('rasp.c','Z2')): m=ID[s_]; g('rest.'+n[1],'Chute',s_,n,(77.2-j7,m['b']-(1.6 if n!='Z2' else -1.0),-5.4),(79.4,m['b']-(.6 if n!='Z2' else -1.0),-7.2),n,v=1.5)
    for n,m_ in (('Z7','Z6'),('Z6','Z5'),('Z5','Z1'),('Z1','Z2')): g('rest.b'+n[1],'Belt',n,m_,n,m_,v=.45)
    node('ZA',(80.6,27.6,-15.8)); node('ZZ',(80.6,27.6,-22.4)); g('rest.fall','Chute','Z2','ZA','Z2',(80.6,27.6,-9.4),'ZA'); g('rest.fall2','Chute','ZA','ZZ','ZA','ZZ'); g('rest.3','Chute','parlour','ZA',(77.2-j14,28.6,-12.4),(79.6,27.6,-15.0),'ZA',v=1.5); g('rest.4','Chute','saddler.c','ZZ',(77.2-j21,28.6,-19.4),(79.6,27.6,-21.8),'ZZ',v=1.5)
    g('rest.end','Chute','ZZ','press.e','ZZ',(80.6,27.6,-42.6),(79.6,31.0,-44.6),(77.2,33.0,-45.2))
    # a coat for the umbrella, out of the Store
    tail=((83.2,14.05,-3.3),(83.2,31.5,-3.3),(83.2,31.5,-9.9),(83.2,38.0,-9.9),(77.2-j14,38.0,-10.0))
    if not k: g('coats','Wire','store','saddler.b',(69.2,15.4,-3.3),(71.5,14.05,-3.3),*tail)
    else: g('coats','Wire','store','saddler.b',(22.6,17.6,-4.8),(66.0,17.6,-4.8),(68.4,17.6,-3.3),(72.0,14.05,-3.3),*tail)
    # limbs for whoever is put on a plain body
    g('limbs.rebuild','Belt','E14','rebuild.a','E14',(79.4,79.0,-9.0),(79.0,80.6,-4.9),(77.0-j7,80.6,-4.9),v=.45)
    g('graft.store','Belt','graft.b','J28',(76.6-j28,30.0,-25.4),(79.4,29.6,-25.4),(82.4,29.2,-25.4),'J28',v=.45)
    # what has nobody in it goes out behind the proving floor, on to the lorry
    node('G1',(79.4,66.0,1.9)); node('G2',(79.4,54.0,1.9)); node('G3',(79.4,46.0,1.9))
    for s_,n,u in (('proof.a','G1','G2'),('proof.b','G2','G3'),('round','G3',None)):
        m=ID[s_]; g('goods.'+s_,'Belt',s_,n,(77.0-j0,m['b'],1.9),n,v=.45)
        if u: g(f'goods.{n}','Belt',n,u,n,u,v=.45)
    g('goods.G3','Belt','G3','D0','G3',(79.4,31.0,1.9),(82.4,29.2,1.9),'D0',v=.45)
    # coils and cells: blown, with a thump, under the floor and up to the hoist
    node('Q2',(13.7,41.0,-35.3))
    g('pipe.cells','Pipe','unwind.d','Q2',(15.0+j35,79.6,-29.3),(13.7,79.6,-29.3),(13.7,41.0,-29.3),'Q2'); g('pipe.coils','Pipe','unwind.c','Q2',(15.0,79.4,-35.3),(13.7,79.4,-35.3),'Q2')
    g('pipe.out','Pipe','Q2','J49','Q2',(13.7,41.0,-55.35),(13.7,48.0,-55.35),(84.6,48.0,-55.35),(84.6,30.4,-55.35),'J49')
    # what whoever comes back was made of: over the back edge of the deck and down into the second fire
    g('edge.fire','Chute','usher.c','furnace.b',(h.E['hd'],80.3,-5.6),(h.E['hd']+.2,80.7,-7.4),(h.E['hd']+.7,81.2,-34.4))
    # ---- iron and slag
    for u,l in (('a',34.0),('b',58.0)):
        F=ID['furnace.'+u]; g('pour.'+u,'Pour','furnace.'+u,'ladle.'+u,(F['a'],79.2,-45.4),(F['a'],(75.2 if u=='b' else 76.6),-46.2),car='pipe',v=.4)
        g('fill.'+u,'Pour','ladle.'+u,'cast.'+u,(ID['cast.'+u]['a'],72.6 if u=='b' else 71.6,-44.4),(ID['cast.'+u]['a'],70.6,-44.7),car='pipe',v=.4)
        g('tap.'+u,'Pour','old','ladle.'+u,(46.0+(-1.2 if u=='a' else 1.2),79.8,-45.4),(46.0+(-1.6 if u=='a' else 1.6),77.0,-46.2),car='pipe',v=.4)
    g('thread','Lift','ladle.a','book',(37.0,70.6,-43.6),(40.1,69.0,-41.0),(40.1,44.8,-41.0),(36.5,41.2,-46.6),car='pipe',v=.8,cap=1)
    g('slag','Belt','old','lock',(46.0,84.7,-49.4),(46.0,84.7,-53.6),(46.0,72.0,-54.2),(30.0,72.0,-54.2),(26.0,83.0,-54.2),(15.6,83.0,-54.2),(8.6,79.4,-54.2),(4.4,79.4,-54.2),car='drum',v=.4); g('slag.up','Lift','lock','lane','lock',(4.4,79.4,1.6),car='drum',v=1.6)


# the number of the way out of a station, and of the way in (`header.1`, `hopper.2`), as plan.rs writes them; where nothing is said it is 0
def number(w):
    id,a,b=w['id'],w['a'],w['b']; A=a.split('.')[0]; Bm=b.split('.')[0]; o=i=0
    if id=='weigh.head': o=2
    elif id=='hang.b.store': o=2
    elif id=='receive.limbs': o=2
    elif id=='broker.head': o=6
    elif A in('strip','header') and w['kind'] in('Wire','Cups'): o=1
    elif id.startswith('arms.') and A=='undoer': o=1
    elif id.startswith('limbs.') and A=='undoer': o=2
    elif id in('pull.crop','copyist.crop','graft.store','wire.broker','wash.crop','arms.e','book.out','forge.out','bars.a','bars.b','thread','brick.out','bar.1','slag','jaws.scrap','shredder.scrap','cuber.a.out','cuber.b.out','mangle.out','pipe.cells','pipe.coils','frame.d','frame.e','edge.fire'): o=1
    elif id.startswith(('goods.proof','goods.round','rest.','blank.','off.','back.heads')) and A in ('proof','round','clasp','rasp','saddler','parlour','crossing'): o=2 if id.startswith(('blank.','off.','back.heads')) else 1
    elif id.startswith('row.belt'): o=1; i=1
    elif id=='out.furnace.a' : o=2
    elif id=='out.rebuild.a': o=2
    if '@' in b or b.startswith(('r:','R7')): return a+(f'.{o}' if o and '@' not in a else ''),b
    if '@' in a: o=0
    if Bm=='hang' and w['car'] in('frame','both'): i=1
    elif id in('hooks.a','hooks.c'): i=2
    elif Bm=='hopper': i=1 if id.startswith('tip.') else 2
    elif id.startswith('crop.') and Bm in('jaws','shredder','cuber','mangle'): i=1
    elif id in('scrap.fire','magnet.fire','edge.fire','thread','rest.end','rest.4') and Bm in('furnace','book','press'): i=1
    elif id=='in.rebuild.a' : i=1
    elif id=='limbs.rebuild': i=2
    elif id.startswith(('arm.','coats')): i=1
    elif id.startswith(('trunk.husk','body.')): i=2
    elif id.startswith('cradle.'): i=1
    return a+(f'.{o}' if o else ''),b+(f'.{i}' if i else '')
class H: pass
def build(kuro=False):
    h=H(); h.kuro=kuro; h.M=[]; h.ID={}; h.W=[]; h.WID={}; h.S=[]; h.F=[]; h.N={}; h.name='Kurogane' if kuro else 'Meridian'
    IN={-56:0,-49:0,-42:0,-35:2,-28:4,-21:6,-14:8,-7:8,0:8,7:8,14:8}
    I=(lambda f:IN.get(f,8 if f>0 else 0)) if kuro else (lambda f:0)
    h.I=I
    L=lambda a,f:round(a+I(f),2); R=lambda a,f:round(a-I(f),2)
    h.L,h.R=L,R
    FL=lambda f:L(27.2,f); FR=lambda f:R(64.8,f)          # the lines on which it falls and rises
    h.FL,h.FR=FL,FR
    # ------------------------------------------------------------------ machines
    def put(id,f,am,bm,look,y0=None,size=None,col='-',side='-',road=0,bay='',make=None):
        make=make or id.split('.')[0]; w,d,hh=size or ROOM[make]
        if look in 'SN': box=[am-w/2,am+w/2,bm-d/2,bm+d/2]
        else: box=[am-d/2,am+d/2,bm-w/2,bm+w/2]
        y=(f+1) if y0 is None else y0
        o={'S':(0,-1),'N':(0,1),'E':(1,0),'W':(-1,0)}[look]; l={'S':(-1,0),'N':(1,0),'E':(0,-1),'W':(0,1)}[look]
        gin=(round(am+o[0]*2.9+l[0]*2.6,2),round(bm+o[1]*2.9+l[1]*2.6,2),rail(f)); gout=(round(am+o[0]*2.9-l[0]*2.6,2),round(bm+o[1]*2.9-l[1]*2.6,2),rail(f))
        m=dict(id=id,make=make,f=f,a=round(am,2),b=round(bm,2),look=look,size=(w,d,hh),box=(round(box[0],2),round(box[1],2),round(box[2],2),round(box[3],2),round(y,2),round(y+hh,2)),gin=gin,gout=gout,col=col,side=side,road=road,bay=bay,code=CODE.get(make,make[:3]))
        h.M.append(m); h.ID[id]=m; return m
    LEFTDEPTH={}
    for f,row in LEFT.items():
        for c,id in zip(COL,row):
            if id: put(id,f,L(18,f),mid(c),'E',col=c,side='L')
    put('copyist',-21,L(17.8,-21),74.0,'E',col='FG',side='L')
    for r,(nm,v) in ROADS.items():
        for c,f,id,bay in v:
            b=mid(c)
            if id=='fitting': b=54.5                          # (no pier between D and E on -21: 15 m clear, 50.5 to 65.5)
            if id=='crossing.b': b=62.3
            put(id,f,R(74,f),b,'W',col=c,side='R',road=r,bay=bay)
    for c,f,id,bay in ASIDE: put(id,f,R(74,f),mid(c),'W',col=c,side='R',bay=bay)
    for c,f,id,bay in ZERO: put(id,f,R(74,f),mid(c),'W',col=c,side='R',bay=bay)
    put('proof.a',0,R(74,0),66.0,'W',size=(13.4,5.6,5.8),col='EF',side='R',bay='The Lane')
    for i,c in enumerate('CDEFG'): put(f'stand.{i+1}',-49,74,mid(c),'W',col=c,side='R')
    put('press.w',-49,19.5,34,'E',make='tower'); put('press.e',-49,72.5,34,'W',make='tower')
    # ---- the hall
    put('furnace.a',-49,36.6,83.6,'S'); put('furnace.b',-49,55.4,83.6,'S'); put('old',-49,46,84.7,'S')
    put('cast.a',-49,37.0,70.5,'S'); put('cast.b',-49,55.0,70.5,'S')
    put('forge.a',-49,36.4,52.6,'E'); put('forge.b',-49,55.6,50.0,'W'); put('book',-49,36.3,41.0,'W')
    put('two',-49,30.0,88.0,'S')
    put('control',-28,46,54,'S')
    E=dict(u1=38.9,u2=46.2,hd=53.4) if not kuro else dict(u1=40.7,u2=47.6,hd=54.3); h.E=E; EB=77.0; h.EB=EB
    put('usher.a',-7,E['u1'],EB,'S',bay='The Knife Edge'); put('usher.b',-7,E['u2'],EB,'S',bay='The Knife Edge'); put('usher.c',-7,E['hd'],EB,'S',bay='The Knife Edge')
    put('hopper.a',-42,5.0,54.0,'E'); put('hopper.b',-42,5.0,62.0,'E')
    put('hat',62 if not kuro else 44,46.0,82.4,'S')
    # ---- the street
    put('weigh.a',0,30.8 if not kuro else 41.6,20.5,'S'); put('weigh.b',0,7.4,33.6,'W'); put('hang.b',0,45.0 if not kuro else 49.6,21.4,'S')
    put('pickup',0,58.6 if not kuro else 67.4,20.9,'S'); put('tally',7 if not kuro else 0,62.0 if not kuro else 29.0,20.5 if not kuro else 20.0,'S')
    put('gills',-7,56.0,13.2,'S')
    # ------------------------------------------------------------------ ways: id, kind, from, to, metres a second, points; carrier: frame, cradle, both, cups, or what it is
    def node(n,p): h.N[n]=tuple(round(x,2) for x in p); return n
    def way(id,kind,a,b,v,*pts,car=None,ring=None,stroke=False,cap=None,f=None):
        pts=[tuple(round(float(x),2) for x in p) for p in pts]; q=[pts[0]]
        for p in pts[1:]:
            if math.dist(p,q[-1])>.01: q.append(p)
        w=dict(id=id,kind=kind,a=a,b=b,v=v,p=q,car=car or {'Rail':'frame','Cups':'cups'}.get(kind,kind.lower()),ring=ring,stroke=stroke,cap=cap,m=round(sum(math.dist(x,y) for x,y in zip(q,q[1:])),1))
        w['f']=f if f is not None else storey([(x[0],x[1],x[2]-{'frame':3.1,'cradle':3.05,'both':3.1,'cups':.3,'line':1.15}.get(w['car'],.3)+(.35 if w['car'] not in('frame','cradle','both') else 0)) for x in q])
        assert id not in h.WID,id
        h.W.append(w); h.WID[id]=w; return w
    def storey(q):
        y=min(p[2] for p in q); return max([g for g in [-56]+FLOORS[::-1]+[7,14,21,28,35,42,49,56,62] if g<=y+.99] or [-56])
    h.way=way; h.node=node
    ID=h.ID
    A7=(24.0+I(-7)); O7=32.0 if not kuro else 40.0; O7n=32.0 if not kuro else 36.0; Y7=-.95; j=I(-7)
    # ================================================= ring 7: receiving. North side (hang.a comes in, the rise and the Edge go off), down the outside, round the south, along the machines
    na,nw,nr=(25.6,27.4,28.9) if not kuro else (32.8,34.0,35.3)
    ring=[('R7.a',(na,83.2,Y7)),('R7.w',(nw,83.4,Y7)),('R7.rise',(nr,83.2,Y7)),('R7.cross',(O7n,78.6,Y7)),('R7.square',(O7,34.4,Y7)),('R7.back',(30.8+j,28.7,Y7)),('@strip.a',(27.4+j,28.8,Y7))]
    st7=['strip.a','strip.b','sorter.a','sorter.b','interview.a','interview.b','hang.c']
    for i,s in enumerate(st7):
        if i: ring.append(('@'+s,(A7,mid(COL[i])-3.6,Y7)))
        ring.append((s+'@',(A7,min(mid(COL[i])+3.6,81.2),Y7)))
    via={('R7.rise','R7.cross'):[(O7n-(1.2 if not kuro else .3),83.2 if not kuro else 82.8,Y7),(O7n,82.0,Y7)],('R7.cross','R7.square'):([] if not kuro else [(36.0,70.5,Y7),(40.0,66.0,Y7)]),('R7.square','R7.back'):[(O7,30.2,Y7),(O7-.8,28.9,Y7)],('@strip.a','strip.a@'):[(25.6+j,28.9,Y7),(A7,30.6,Y7)],('hang.c@','R7.a'):[(A7+.4,82.6,Y7)]}
    for (n,p) in ring: node(n,p)
    for (n,p),(m,q) in zip(ring,ring[1:]+ring[:1]): way('ring7.'+m.strip('@').replace('R7.','')+('.on' if m.endswith('@') else ''),'Rail',n,m,.5,p,*via.get((n,m),[]),q,ring='ring7')
    for i,s in enumerate(st7):
        g=ID[s]; way('in.'+s,'Rail','@'+s,s,.5,h.N['@'+s],*([(24.0+j,28.8,Y7)] if s=='strip.a' else []),g['gin']); way('out.'+s,'Rail',s,s+'@',.5,g['gout'],h.N[s+'@'])
    # the loop under the square, with gills in it; and the way to the express
    x0,x1=O7+1.4,O7+4.4; g=ID['gills']; exa=50.2 if not kuro else 55.0; EXB=23.6
    node('@gills',(51.4,10.0,Y7)); node('gills@',(60.0,10.0,Y7)); node('SQ.express',(61.0,10.0,Y7)); node('X7',(exa,EXB,Y7)); node('X49',(exa,EXB,-42.95)); node('X0',(exa,EXB,6.05))
    way('square.1','Rail','R7.square','@gills',.5,h.N['R7.square'],(x1,29.8,Y7),(x1,10.0,Y7),h.N['@gills'],ring='square'); way('square.2','Rail','@gills','gills@',.5,h.N['@gills'],h.N['gills@'],ring='square')
    way('in.gills','Rail','@gills','gills',.5,h.N['@gills'],(53.4,10.3,Y7)); way('out.gills','Rail','gills','gills@',.5,(58.6,10.3,Y7),h.N['gills@'])
    way('square.3','Rail','gills@','SQ.express',.5,h.N['gills@'],h.N['SQ.express'],ring='square')
    way('square.4','Rail','SQ.express','R7.back',.5,h.N['SQ.express'],(76.0,10.0,Y7),(76.0,5.0,Y7),(16.0,5.0,Y7),(16.0,10.0,Y7),(x0,10.0,Y7),(x0,27.4,Y7),h.N['R7.back'],ring='square')
    way('to.express','Rail','SQ.express','X7',1.0,h.N['SQ.express'],(61.0,20.4,Y7),(58.0,EXB,Y7),h.N['X7'])
    # ================================================= over the Knife Edge: whoever is to become something goes to the middle of the house, no further
    u1,u2,hd=E['u1'],E['u2'],E['hd']; EB1=74.1
    way('cross','Rail','R7.cross','usher.a',.5,h.N['R7.cross'],(u1-4.6,75.4,Y7),(u1-2.6,EB1,Y7))
    way('edge.1','Rail','usher.a','usher.b',.5,(u1+2.6,EB1,Y7),(u2-2.6,EB1,Y7),car='both'); way('edge.2','Rail','usher.b','usher.c',.5,(u2+2.6,EB1,Y7),(hd-2.6,EB1,Y7),car='both')
    sh=FR(0); node('T7',(sh,83.8,Y7)); node('T0',(sh,83.8,6.05))
    way('edge.3','Rail','usher.c','T7',.5,(hd+2.6,EB1,Y7),(sh-3.2 if not kuro else sh,79.0,Y7),(sh,82.0,Y7),h.N['T7'],car='both')
    # the upper deck, where the empty ones go home; it runs westward
    z0=[('O.e',(sh-4.2 if not kuro else sh-.6,75.4 if not kuro else 74.6,6.05)),('O.hc',(hd,EB1,6.05)),('O.u2f',(u2+2.6,EB1,6.05)),('O.u2c',(u2,EB1,6.05)),('O.u1f',(u1+2.6,EB1,6.05)),('O.u1c',(u1,EB1,6.05)),('O.w',(28.4+I(0),74.6,6.05))]
    for n,p in z0: node(n,p)
    for (n,p),(m,q) in zip(z0,z0[1:]): way('over.'+m[2:],'Rail',n,m,.8,p,*([(hd+2.0,EB1,6.05)] if n=='O.e' else []),q,car='both')
    way('over.home','Rail','O.w','hang.a',.8,h.N['O.w'],(23.4+I(0),75.2,6.05),ID['hang.a']['gin'])
    way('frame.d','Lift','usher.a','O.u1f',.8,(u1+2.6,EB1,Y7),h.N['O.u1f'],car='frame'); way('frame.e','Lift','usher.b','O.u2f',.8,(u2+2.6,EB1,Y7),h.N['O.u2f'],car='frame')
    way('cradle.d','Lift','O.u1c','usher.a',.8,h.N['O.u1c'],(u1,EB1,Y7),car='cradle'); way('cradle.e','Lift','O.u2c','usher.b',.8,h.N['O.u2c'],(u2,EB1,Y7),car='cradle'); way('cradle.h','Lift','O.hc','usher.c',.8,h.N['O.hc'],(hd,EB1,Y7),car='cradle')
    # ================================================= up to the wheels
    if not kuro:
        G=lambda t:(46+17.3*math.cos(math.radians(t)),54+17.3*math.sin(math.radians(t)),20.05); S=lambda t:(46+13*math.cos(math.radians(t)),54+13*math.sin(math.radians(t)),15.5)
    else:
        def oval(hh,rb,y):
            def f(t):
                c,s=math.cos(math.radians(t)),math.sin(math.radians(t)); e=6; k=(abs(c)**e+abs(s)**e)**(-1/e); return (46+hh*c*k,54+rb*s*k,y)
            return f
        G,S=oval(9.2,20.0,20.05),oval(6.2,15.0,15.5)
    h.G,h.Sm=G,S
    def ang(f,b,lo,hi):   # the angle at which a wheel passes this b, between lo and hi
        best=min((abs(f(lo+(hi-lo)*i/2000)[1]-b),lo+(hi-lo)*i/2000) for i in range(2001)); return best[1]
    PB=[26.9,34.0,42.0,50.0]
    gt=dict(rise=135.0 if not kuro else 125.0,p4=193.4,p3=209.8,p2=227.8,p1=249.7,dn=330.0,up=372.0) if not kuro else dict(rise=125.0,p4=ang(G,50,180,200),p3=ang(G,42,200,222),p2=ang(G,36.4,215,250),p1=ang(G,34.0,240,262),dn=458.0,up=436.0)
    st=dict(rise=485.0,up=376.0,dn=340.0,skip=300.5,drop=236.3) if not kuro else dict(rise=475.0,dn=458.0,up=436.0,skip=281.0,drop=256.0)
    h.gt,h.st=gt,st
    gn=sorted(gt.items(),key=lambda x:x[1])
    def arc(f,t0,t1): n=max(2,int(abs(t1-t0)/6)); return [f(t0+(t1-t0)*i/n) for i in range(n+1)]
    for n,t in gt.items(): node('G.'+n,G(t))
    for (n,t),(m,u) in zip(gn,gn[1:]+[(gn[0][0],gn[0][1]+360)]): way('great.'+m,'Rail','G.'+n,'G.'+m,.485,*arc(G,t,u),ring='great')
    sn=sorted(st.items(),key=lambda x:-x[1])
    for n,t in st.items(): node('S.'+n,S(t))
    for (n,t),(m,u) in zip(sn,sn[1:]+[(sn[0][0],sn[0][1]-360)]): way('small.'+m,'Rail','S.'+n,'S.'+m,.487,*arc(S,t,u),ring='small')
    ra=28.4 if not kuro else 35.3; node('W.low',(ra,86.9,15.5))
    way('rise','Rail','R7.rise','W.low',.8,h.N['R7.rise'],(ra,86.9,Y7),h.N['W.low'])
    way('rise.great','Rail','W.low','G.rise',.8,h.N['W.low'],(ra,86.9,20.05),(ra,79.5,20.05),h.N['G.rise'])
    way('rise.small','Rail','W.low','S.rise',.8,h.N['W.low'],(ra,79.0,15.5),*([(34.6,72.4,15.5)] if not kuro else [(38.6,74.6,15.5)]),h.N['S.rise'])
    def swap(id,p,q,a,b):
        r0=(p[0]+q[0])/2; m0=((p[0]+q[0])/2,(p[1]+q[1])/2); way(id,'Rail',a,b,.8,p,(m0[0],m0[1],p[2]),(m0[0],m0[1],q[2]),q)
    swap('swap.up',h.N['S.up'],h.N['G.up'],'S.up','G.up'); swap('swap.down',h.N['G.dn'],h.N['S.dn'],'G.dn','S.dn')
    # once a day somebody else on the Tongue: from the first gate of the great wheel to the pivot, and from there to the first pier
    p1=h.N['G.p1']
    if not kuro: way('tongue.on','Rail','G.p1','regulator',.5,p1,(44.9,31.2,20.05),(44.9,28.8,20.05),(46.0,27.9,20.05),cap=1)
    else: way('tongue.on','Rail','G.p1','regulator',.5,p1,(44.9,30.4,20.05),(44.9,29.8,27.4),(46.0,27.9,28.05),cap=1)
    # ================================================= the fan and the four piers: four waiting places one under the other before the wall
    fp=FL(0)
    for i in range(4):
        k=i+1; b=PB[i]
        for y in (20.05,13.05,6.05,-.95): node(f'P{k}.{int(y-6.05)}',(fp,b,y))
        way(f'fan.{k}','Rail',f'G.p{k}',f'P{k}.14',.8,h.N[f'G.p{k}'],h.N[f'P{k}.14'],cap=1)
        for u,d in ((14,7),(7,0),(0,-7)): way(f'pier{k}.{u}','Drop',f'P{k}.{u}',f'P{k}.{d}',3.0,h.N[f'P{k}.{u}'],h.N[f'P{k}.{d}'],stroke=True,cap=1,car='frame')
    if not kuro: way('tongue.off','Rail','regulator','P1.14',.5,(46.0,27.9,20.05),(43.2,28.4,20.05),(30.4,27.4,20.05),h.N['P1.14'],cap=1)
    else: way('tongue.off','Rail','regulator','P1.14',.5,(46.0,27.9,28.05),(43.2,28.4,28.05),(36.4,27.3,28.05),(35.9,27.1,20.6),h.N['P1.14'],cap=1)
    at=lambda side,c,f: next(m for m in h.M if m['side']==side and m['col']==c and m['f']==f)
    h.at=at
    for r,v in ROWS.items():
        c,f=v[0]; m=at('L',c,f); way(f'row{r}.in','Drop',f'P{r}.-7',m['id'],1.2,h.N[f'P{r}.-7'],(fp,PB[r-1],rail(f)),m['gin'],stroke=True,cap=1,car='frame')
        for (c,f),(d,g) in zip(v,v[1:]):
            m,n=at('L',c,f),at('L',d,g); k=COL.index(d); way(f'row{r}.{-f}','Drop',m['id'],n['id'],1.2,m['gout'],(FL(f),pier(k),rail(f)),(FL(f),pier(k),rail(g)),n['gin'],stroke=True,cap=1,car='frame')
    # ================================================= the corner by the fires, on the floor (rail -42.95)
    Z=-42.95; node('E3',(27.2,84.4,rail(-42))); node('W1',(24.2,78.4,Z)); node('W2',(24.2,81.4,Z)); node('U7',(24.6,88.4,Y7)); node('@furnace.a',(31.2,78.2,Z)); node('FO',(31.9,66.6,Z))
    m=at('L','G',-42); way('row3.42','Drop',m['id'],'E3',1.2,m['gout'],h.N['E3'],stroke=True,cap=1,car='frame')
    m=at('L','G',-35); q=22.4+I(-35); way('row4.35','Drop',m['id'],'E4',1.2,m['gout'],(q,83.2,rail(-35)),(q,86.2,rail(-35)),(q,86.2,rail(-42)),stroke=True,cap=1,car='frame'); node('E4',(q,86.2,rail(-42))); way('row4.on','Rail','E4','E3',.8,h.N['E4'],(25.4,85.6,rail(-42)),h.N['E3'],cap=1)
    way('last.fall','Rail','E3','two',1.0,h.N['E3'],(27.2,84.4,Z),cap=2); way('last.steps','Rail','two','@furnace.a',.5,(27.2,84.4,Z),(29.4,81.4,Z),h.N['@furnace.a'],cap=1)
    node('FA',(29.8,78.2,Z)); way('in.furnace.a','Lift','@furnace.a','furnace.a',.5,h.N['@furnace.a'],(31.2,78.2,-44.2),car='frame',cap=1); way('out.furnace.a','Lift','furnace.a','FA',.5,(31.2,78.2,-44.2),h.N['FA'],car='frame',cap=1)
    way('fire.by','Rail','@furnace.a','FA',.5,h.N['@furnace.a'],h.N['FA']); way('fire.home','Rail','FA','W1',.5,h.N['FA'],h.N['W1'])
    way('jaws.home','Drop','jaws','W1',1.2,ID['jaws']['gout'],(24.2,74.4,Z),h.N['W1'],car='frame',stroke=True,cap=1); way('lane.w','Rail','W1','W2',.8,h.N['W1'],h.N['W2']); way('shredder.home','Drop','shredder','W2',1.2,ID['shredder']['gout'],h.N['W2'],car='frame',stroke=True,cap=1)
    way('up.w','Rail','W2','U7',1.0,h.N['W2'],(24.6,88.4,Z),h.N['U7']); node('U0',(24.8+I(0),77.4,6.05))
    if not kuro: way('up.w7','Rail','U7','R7.w',.5,h.N['U7'],(26.6,85.6,Y7),h.N['R7.w']); way('up.w0','Rail','U7','U0',1.0,h.N['U7'],(24.6,88.4,6.05),(24.8,84.6,6.05),h.N['U0'])
    else: way('up.w7','Rail','U7','R7.w',.5,h.N['U7'],(33.0,87.4,Y7),h.N['R7.w']); way('up.w0','Rail','U7','U0',1.0,h.N['U7'],(24.6,88.4,6.05),(31.8,87.4,6.05),(32.8,84.0,6.05),h.N['U0'])
    way('home.w','Rail','U0','O.h',.8,h.N['U0'],(23.6+I(0),75.8,6.05)); node('O.h',(23.4+I(0),75.2,6.05))
    # (the last three metres into hang.a are common to all who come home)
    w=h.WID['over.home']; h.W.remove(w); del h.WID['over.home']
    way('over.home','Rail','O.w','O.h',.8,h.N['O.w'],h.N['O.h']); way('in.hang.a','Rail','O.h','hang.a',.5,h.N['O.h'],ID['hang.a']['gin'],cap=1)
    d0=ID['hang.a']['gout']; way('out.hang.a','Rail','hang.a','R7.a',.8,d0,(21.4+I(0),84.9,6.05),(21.4+I(0),84.9,Y7),h.N['R7.a'])
    # ================================================= down the drop, and the ring of the floor
    da=38.8 if not kuro else 44.0
    way('drop','Rail','S.drop','F.drop',2.0,h.N['S.drop'],(da,33.4,15.5),(da,33.4,Z),(da-1.2,29.0,Z),cap=8); node('F.drop',(da-1.2,29.0,Z))
    fr=[('F.drop',(da-1.2,29.0,Z)),('@press.w',(31.8,31.4,Z)),('press.w@',(31.8,37.2,Z)),('book@',(31.8,40.4,Z)),('@cuber.a',(31.8,42.6,Z)),('@book',(31.8,48.2,Z)),('cuber.a@',(31.8,49.4,Z)),('@cuber.b',(31.8,50.6,Z)),('cuber.b@',(31.8,57.4,Z)),('@mangle',(31.8,58.6,Z)),('F.out',(31.8,62.0,Z)),('@press.e',(60.2,38.0,Z)),('press.e@',(60.2,31.4,Z)),('F.express',(exa,29.0,Z))]
    fv={('F.drop','@press.w'):[(33.8,29.0,Z),(31.8,31.0,Z)],('F.out','@press.e'):[(33.8,64.2,Z),(58.2,64.2,Z),(60.2,62.2,Z)],('press.e@','F.express'):[(60.2,31.0,Z),(58.2,29.0,Z)]}
    for n,p in fr: node(n,p)
    for (n,p),(m,q) in zip(fr,fr[1:]+fr[:1]): way('floor.'+m.strip('@').replace('F.','')+('.on' if m.endswith('@') else ''),'Rail',n,m,.5,p,*fv.get((n,m),[]),q,ring='floor')
    way('in.press.w','Rail','@press.w','press.w',.5,h.N['@press.w'],(27.0,33.0,Z)); way('out.press.w','Rail','press.w','press.w@',.5,(27.0,35.4,Z),h.N['press.w@'])
    way('in.press.e','Rail','@press.e','press.e',.5,h.N['@press.e'],(65.0,35.4,Z)); way('out.press.e','Rail','press.e','press.e@',.5,(65.0,33.0,Z),h.N['press.e@'])
    way('in.book','Rail','@book','book',.5,h.N['@book'],(33.4,46.4,Z),(33.4,43.6,Z)); way('out.book','Rail','book','book@',.5,(33.4,38.4,Z),h.N['book@'])
    for s in ('cuber.a','cuber.b'): g=ID[s]; way('in.'+s,'Rail','@'+s,s,.5,h.N['@'+s],g['gin']); way('out.'+s,'Rail',s,s+'@',.5,g['gout'],(27.0,g['gout'][1]+.2,Z),h.N[s+'@'])
    g=ID['mangle']; way('in.mangle','Rail','@mangle','mangle',.5,h.N['@mangle'],g['gin']); way('out.mangle','Rail','mangle','FO',.5,g['gout'],(24.6,63.9,Z),(29.4,63.9,Z),h.N['FO'])
    way('floor.home','Rail','F.out','FO',.5,h.N['F.out'],h.N['FO']); way('floor.fire','Rail','FO','@furnace.a',.5,h.N['FO'],(31.9,76.6,Z),h.N['@furnace.a'])
    way('express.in','Rail','F.express','X49',1.0,h.N['F.express'],h.N['X49']); way('express.1','Rail','X49','X7',3.0,h.N['X49'],h.N['X7']); way('express.2','Rail','X7','hang.b',3.0,h.N['X7'],h.N['X0'],(ID['hang.b']['box'][1],22.0,6.05))
    # ================================================= the skip, outside (inside the slab in the black house); the hat; and the frames home from it
    top=62.0 if not kuro else 44.0; sb=33.6 if not kuro else 32.2; sa=h.N['S.skip'][0]
    if not kuro: way('skip','Rail','S.skip','hat',.4,h.N['S.skip'],(sa,sb,15.5),(sa,sb,31.0),(50.0,30.6,33.0),(46.0,33.0,34.0),(46.0,78.6,top+6))
    else: way('skip','Rail','S.skip','hat',.4,h.N['S.skip'],(sa,sb,15.5),(sa,sb,31.0),(46.0,34.0,34.0),(46.0,78.6,top+6))
    way('hat.home','Rail','hat','O.w',1.0,(42.4,82.6,top+6),(39.9,84.6,top+6),(39.9,84.6,6.05),(34.6+(2.4 if kuro else 0),82.6,6.05),(30.0+I(0),77.6,6.05),h.N['O.w'],cap=6)
    # ================================================= the right side: cradles. Ring 0 goes along the proving floor and turns behind the little doors by the street
    ro,ri=R(64.8,0),R(68.2,0); Y0=6.05
    def r0(n,p): return node(n,p)
    pro=[('crossing.d',80.8,74.4),('proof.a',72.8,59.4),('proof.b',57.6,50.4),('round',49.6,42.4),('graver.a',41.6,34.4),('graver.b',33.6,27.0)]
    rr=[('Q.over',(ro,75.4,Y0)),('Q.down',(ro,79.4,Y0))]
    for s,x,y in pro: rr+=[('@'+s,(ri if s!='crossing.d' else ri-1.0,x,Y0)),(s+'@',(ri,y,Y0))]
    side=1 if not kuro else -1
    rr+=[('@pickup',(ri,24.4,Y0)),('pickup@',(ro,24.0,Y0)),('Q.hang',(ro,24.8,Y0)),('Q.south',(ro,28.6,Y0)),('Q.34',(ro,34.0,Y0)),('Q.42',(ro,42.0,Y0)),('Q.50',(ro,50.0,Y0)),('Q.58',(ro,58.0,Y0)),('Q.68',(ro,67.9,Y0))]
    rv={('Q.down','@crossing.d'):[(ro+.8,80.7,Y0)],('@crossing.d','crossing.d@'):[(ri,79.8,Y0)],('@pickup','pickup@'):[(ri-1.0,23.7,Y0),(ro+1.0,23.7,Y0)]}
    for n,p in rr: node(n,p)
    for (n,p),(m,q) in zip(rr,rr[1:]+rr[:1]): way('ring0.'+m.strip('@').replace('Q.','')+('.on' if m.endswith('@') else ''),'Rail',n,m,.8,p,*rv.get((n,m),[]),q,ring='ring0',car='both' if m[:2]=='Q.' else 'cradle')
    for s,x,y in pro:
        g=ID[s]; gi,go=(g['gin'],g['gout']) if s!='proof.a' else ((R(71.1,0),71.6,Y0),(R(71.1,0),60.4,Y0))
        way('in.'+s,'Rail','@'+s,s,.6,h.N['@'+s],gi,car='cradle'); way('out.'+s,'Rail',s,s+'@',.6,go,h.N[s+'@'],car='cradle')
    pl=(ro-.4,20.4,Y0) if not kuro else (ri+.4,20.4,Y0)       # where a cradle stands before the wall of little doors
    way('in.pickup','Rail','@pickup','pickup',.6,h.N['@pickup'],(ri-(.6 if not kuro else 0),21.6,Y0),*([(ri-1.6,20.6,Y0)] if not kuro else []),pl,car='cradle',cap=2)
    way('out.pickup','Rail','pickup','pickup@',.6,pl,*([(ro+1.4,20.4,Y0),(ro+.2,21.6,Y0)] if kuro else []),h.N['pickup@'],car='cradle',cap=1)
    # hang.b sends its empty frames home by ring 0 and the upper deck
    hb=ID['hang.b']['box']; way('hang.b.home','Rail','hang.b','Q.hang',.8,(hb[1],20.0,Y0),*([(exa+2.0,20.0,Y0),(exa+2.0,24.1,Y0),(ro-.5,24.15,Y0)] if not kuro else [(ro-1.8,20.0,Y0),(ro-1.8,23.6,Y0),(ro-.5,24.15,Y0)]),h.N['Q.hang'])
    way('to.over','Rail','Q.over','O.e',.8,h.N['Q.over'],h.N['O.e'],car='both')
    # the shaft in the corner: everything that is begun goes down there, and stops where its road begins
    way('to.shaft','Rail','Q.down','T0',.8,h.N['Q.down'],h.N['T0'],car='cradle'); way('shaft.0','Rail','T0','T7',.8,h.N['T0'],h.N['T7'],car='cradle')
    prev='T7'; pf=-7
    def down(p,q):    # (a shaft stays before the edge of the UPPER storey, and steps out along the lower rail)
        return [p,(p[0],p[1],q[2]),q] if abs(p[0]-q[0])>.01 else [p,q]
    for f in (-14,-21,-28,-35,-42,-49):
        n=f'T{-f}'; node(n,(FR(f),83.8,rail(f))); way(f'shaft.{-pf}','Rail',prev,n,.8,*down(h.N[prev],h.N[n]),car='cradle'); prev=n; pf=f
    g=ID['rebuild.a']; way('in.rebuild.a','Rail','T7','rebuild.a',.6,h.N['T7'],(R(68.4,-7),83.0,rail(-7)),g['gin'],car='frame',cap=1)
    # every road has a waiting place of its own, at the edge before its first box, off the shaft and off the line on the floor: so nobody who waits for a stroke is in anybody's way, and one road may go faster than another
    for r,f,s in ((7,-21,'clasp.g'),(6,-28,'clasp.f'),(5,-35,'clasp.e'),(1,-42,'husk.a')):
        g=ID[s]; n=f'seat.{r}'; bs=81.4 if r==1 else 79.4; node(n,(FR(f+7),bs,rail(f))); way(f'to.seat.{r}','Rail',f'T{-f}',n,.8,h.N[f'T{-f}'],*([(FR(f+7),82.4,rail(f))] if r!=1 else []),h.N[n],car='cradle',cap=1)
        way('in.'+s,'Rail',n,s,.6,h.N[n],(R(68.0,f),79.6 if r!=1 else 82.0,rail(f)),g['gin'],car='cradle',cap=1,stroke=True)
    g=ID['rebuild.a']; way('out.rebuild.a','Rail','rebuild.a','Q.68',.8,g['gout'],(ro+3.2,73.4,Y7),(ro+3.2,68.4,Y7),(ro,67.9,Y7),h.N['Q.68'])
    prev='T49'
    for r,b,s in ((2,74.0,'clasp.b'),(3,66.0,'husk.c'),(4,58.0,'husk.d')):
        n=f'B{int(b)}'; node(n,(64.8,b,Z)); node(f'seat.{r}',(67.2,b,Z)); way(f'foot.{int(b)}','Rail',prev,n,.8,h.N[prev],h.N[n],car='cradle'); prev=n
        way(f'to.seat.{r}','Rail',n,f'seat.{r}',.8,h.N[n],h.N[f'seat.{r}'],car='cradle',cap=1)
        g=ID[s]; way('in.'+s,'Drop',f'seat.{r}',s,1.2,h.N[f'seat.{r}'],(64.8,b,Z),(64.8,b,rail(-42)),g['gin'],car='cradle',cap=1,stroke=True)
    # the seven roads: up a storey and a box towards the street at every stroke
    for r,(nm,v) in ROADS.items():
        for (c,f,s,_),(d,g,t,_) in zip(v,v[1:]):
            m,n=ID[s],ID[t]; b=pier(COL.index(c)); way(f'road{r}.{-f}','Drop',s,t,1.2,m['gout'],(FR(g),b,rail(f)),(FR(g),b,rail(g)),n['gin'],car='cradle',cap=1,stroke=True)
    for r,q in ((1,'Q.34'),(5,'Q.42'),(6,'Q.50'),(7,'Q.58')):
        s=ROADS[r][1][-1][2]; g=ID[s]; b=h.N[q][1]; way(f'road{r}.end','Drop',s,q,1.2,g['gout'],(ro,b,Y7),h.N[q],car='cradle',cap=1,stroke=True)
    # roads 2, 3, 4 end in column A and go up by a riser of their own, two metres before the wall
    ua=R(62.4,0)
    for f in (-21,-14,-7): node(f'V{-f}',(ua,27.2,rail(f)))
    way('riser.21','Rail','V21','V14',.8,h.N['V21'],h.N['V14'],car='cradle'); way('riser.14','Rail','V14','V7',.8,h.N['V14'],h.N['V7'],car='cradle'); way('riser.7','Rail','V7','Q.south',.8,h.N['V7'],(ua,27.2,Y0),h.N['Q.south'],car='cradle')
    for r,f in ((4,-21),(3,-14),(2,-7)):
        s=ROADS[r][1][-1][2]; g=ID[s]; way(f'road{r}.end','Rail',s,f'V{-f}',1.0,g['gout'],h.N[f'V{-f}'],car='cradle',cap=1,stroke=True)
    # where a cradle rises through a track a gate shuts that track, from four beats before the stroke to beat 24: (what rises, the ways that stand meanwhile)
    h.GATE={'in.clasp.b':('foot.74','foot.66'),'in.husk.c':('foot.66','foot.58'),'in.husk.d':('foot.58',),'road1.end':('ring0.34','ring0.42'),'road5.end':('ring0.42','ring0.50'),'road6.end':('ring0.50','ring0.58'),'road7.end':('ring0.58','ring0.68')}
    river(h); goods(h); solids(h)
    # whoever rides on a rail of their own: (id, points, half as wide, up, down as they travel)
    h.R=[]
    def track(id,w,u,d,*p): h.R.append(dict(id=id,p=[tuple(round(float(x),2) for x in q) for q in p],env=(w,u,d)))
    i0=I(0); track('matron.a',.85,.2,1.5,(22.8+i0,27.6,6.75),(22.8+i0,72.0,6.75))
    xm=29.2 if not kuro else 37.6; track('matron.b',.9,.2,3.6,(xm,40.6,-.3),(xm,79.0 if not kuro else 64.0,-.3))
    track('tailor',.72,.25,1.25,(66.5-i0,27.0,6.4),(66.5-i0,73.0,6.4))
    rt=5.0 if not kuro else 3.6; track('tuner',.7,.2,1.5,*[(46+rt*math.cos(math.radians(t)),54+rt*math.sin(math.radians(t)),12.1) for t in range(0,361,15)])
    return h
if __name__=='__main__':
    for k in (False,True):
        h=build(k); print(h.name,len(h.M),'machines;',len({m['make'] for m in h.M}),'makes')
        for m in h.M:
            if k==False: print(f"{m['id']:<12}{m['f']:>4} a {m['a']:6} b {m['b']:6} {m['look']} {m['size']} {m['box']} {m['bay']}")
