# the drawings, out of the table: sections (a sign is 1.75 m wide, a line 3.5 m high), plans (a sign is 2 m wide, a line 4 m deep)
import h_geo,math,sys
FL=h_geo.FLOORS; COL='ABCDEFG'
class C:
    def __init__(s,w,h,u0,v1,du,dv,bg=' '): s.w,s.h,s.u0,s.v1,s.du,s.dv=w,h,u0,v1,du,dv; s.g=[[bg]*w for _ in range(h)]
    def x(s,u): return int((u-s.u0)/s.du+1e-6)
    def y(s,v): return int((s.v1-v)/s.dv-1e-6)
    def put(s,u,v,ch): 
        x,y=s.x(u),s.y(v)
        if 0<=x<s.w and 0<=y<s.h: s.g[y][x]=ch
    def rect(s,u0,u1,v0,v1,ch,only=None):
        for y in range(s.h):
            v=s.v1-(y+.5)*s.dv
            if not v0<v<v1: continue
            for x in range(s.w):
                u=s.u0+(x+.5)*s.du
                if u0<u<u1 and (only is None or s.g[y][x] in only): s.g[y][x]=ch
    def text(s,u,v,t,mid=True):
        x,y=s.x(u)-(len(t)//2 if mid else 0),s.y(v)
        if 0<=y<s.h:
            for i,c in enumerate(t):
                if 0<=x+i<s.w: s.g[y][x+i]=c
    def seg(s,p,q,ch,only=None):
        n=max(2,int(max(abs(p[0]-q[0])/s.du,abs(p[1]-q[1])/s.dv)*2)+1)
        for i in range(n+1):
            u,v=p[0]+(q[0]-p[0])*i/n,p[1]+(q[1]-p[1])*i/n; x,y=s.x(u),s.y(v)
            if 0<=x<s.w and 0<=y<s.h and (only is None or s.g[y][x] in only): s.g[y][x]=ch
    def out(s): return [''.join(r) for r in s.g]
TOP=84; BOT=-59.5; H=41
def across(k):
    h=h_geo.build(k); I=h.I; c=C(46,H,0,TOP,2,3.5)
    c.rect(0,92,-70,0,'#')
    def row(f,up,L,x0,t):                       # t laid at sign x0, counted from the wall of that side
        y=c.y(f+(5 if up else 1)); x=x0 if L else 45-x0-len(t)+1; t=t if L else t
        for q,ch in enumerate(t): c.g[y][x+q]=ch
    for f in FL[::-1]:
        n=I(f)//2
        for L in (True,False):
            m=next((m for m in h.M if m['side']==('L' if L else 'R') and m['f']==f and m['box'][2]<=54<=m['box'][3]),None); code=m['code'] if m else '   '
            for x in range(1,4): row(f,True,L,x,' '); row(f,False,L,x,' ')
            row(f,True,L,4,'#'); row(f,False,L,4,'#'); al='  '+' '*n; row(f,True,L,5,al); row(f,False,L,5,'__'+'_'*n if f>-49 else al)
            row(f,True,L,7+n,'#'); row(f,False,L,7+n,'#'); row(f,True,L,8+n,'     '); row(f,False,L,8+n,(code+'__' if L else '__'+code) if f>-49 else (code+'  ' if L else '  '+code))
            if f>-49: row(f,False,L,12+n,'~'); row(f,True,L,13+I(min(f+7,0))//2 if f<0 else 13+n,'o' if L else 'u')
            for x in range(13+n,24): 
                for up in (True,False):
                    y=c.y(f+(5 if up else 1)); xx=x if L else 45-x
                    if c.g[y][xx]=='#': c.g[y][xx]=' '
    c.rect(13*2,33*2,0,7,' ',only=('#',))
    for L in (True,False): row(0,False,L,1,'ane' if False else ('lan' if L else 'lan')); row(0,False,L,0,'#'); row(0,True,L,0,'#')
    for f,t in ((-14,'VVV'),(-21,'VVV'),(-28,'crp'),(-35,'VVV'),(-42,'hop')): row(f,False,True,1,t); 
    for f in (-7,-14,-21,-28,-35): row(f,True,True,1,'VVV')
    row(-28,False,False,1,'hom'); row(-28,True,False,1,'|||')
    ty=62 if not k else 44
    for u,n in (('a','FUa'),('b','FUb')): b=h.ID['furnace.'+u]['box']; c.rect(b[0],b[1],-49,-35,'@'); c.text((b[0]+b[1])/2,-41,n)
    c.rect(41.2,50.8,-49,ty+4,'@'); c.text(46,-44,'OLD'); c.text(46,ty+1.5,'HAT')
    for a,t in ((36.6,84 if not k else 7),(55.4,80 if not k else 7)): c.rect(a-1.1,a+1.1,-35,t,'|')
    c.seg((27+I(-7),-6.5),(65-I(-7),-6.5),'=')
    c.seg((27+I(-28),-27.5),(65-I(-28),-27.5),'-',only=(' ',)); c.seg((31,-33),(61,-33),'=',only=(' ',)); c.text(35.0,-36.4,'U',False); c.text(57,-36.4,'U',False)
    for y,t in ((-22,'[    ]'),(-26,'[CTL ]')): c.text(46,y,t)
    for a in (41.5,50.5): c.rect(a-1,a+1,-49,-28,'!')
    c.rect(42,50,-63,-49,'%'); c.rect(45.2,46.9,-20,14,'|'); c.text(46.2,16,'PTS'); c.seg((41,7.2),(51,7.2),':')
    for q in ('u1','u2','hd'): c.text(h.E[q],-3,'USH')
    g=[h.G(t)[0] for t in range(360)]; s_=[h.Sm(t)[0] for t in range(360)]
    for a0,a1,y in ((min(g),max(g),19),(min(s_),max(s_),12.5)):
        a=a0
        while a<=a1+.1:
            if not 43<a<49 or y<15: c.put(a,y,'o')
            a+=2
    c.rect(45.2,46.9,7,14,'|')
    if not k:
        for a in (25,67): c.rect(a-1.1,a+1.1,7,22,'#'); c.put(a,16,'w'); c.put(a,12,'w')
        c.seg((25,23),(46,31.5),'/',only=(' ',)); c.seg((67,23),(46,31.5),'\\',only=(' ',)); c.seg((1,7.4),(23,7.4),'_'); c.seg((69,7.4),(91,7.4),'_')
        for a in (5,87): c.rect(a-3.4,a+3.4,8,29,'O'); c.text(a,30,'nn')
        c.text(38,18.6,'%')
    else:
        c.seg((0,7.4),(31,7.4),'_'); c.seg((61,7.4),(91,7.4),'_')
        for a in (33,59): c.rect(a-1.1,a+1.1,7,56,'#')
        c.seg((33,57),(59,57),'#',only=(' ',)); 
        for a in (36,41,46,51,56): c.text(a,60,'"')
        c.text(54,18.6,'%')
    return c.out()
def along(k):
    h=h_geo.build(k); I=h.I; c=C(53,H,-14,TOP,2,3.5)
    c.rect(-14,26,-70,0,'#'); c.rect(-14,92,-70,-49,'#'); c.rect(90,92,-70,7,'#')
    for f in FL:
        for kx,cl in enumerate(COL):
            b0=26+8*kx; m=next((m for m in h.M if m['side']=='L' and m['f']==f and cl in m['col']),None)
            if f in(-35,-42,-49) and kx<2: continue
            y=c.y(f+1); x=c.x(b0+.01); 
            t='|'+(m['code'] if m and len(m['col'])==1 else '___'); 
            for q,ch in enumerate(t): c.g[y][x+q]=ch
            c.g[y-1][x]='|'
        x=c.x(74.01)
        if f==-14: c.text(75,f+1,'_the_')
        if f==-21: c.text(75,f+1,'_COP_')
        c.put(82.5,f+1,'|'); c.put(82.5,f+5,'|')
    c.rect(26,42,-49,-45.5,'_')
    for q in range(6): c.seg((31+8*q,-7*q-.6),(37.6+8*q,-7*q-6.6),'\\',only=(' ',))
    c.seg((77,-42.6),(71,-48.6),'/',only=(' ',))
    c.rect(28,40.1,-48,-29,'P'); c.text(34.5,-40,'PRESS')
    ty=62 if not k else 44; c.rect(79.9,89.5,-49,ty+4,'@'); c.text(85,ty+1.5,'HAT'); c.text(85,-44,'OLD')
    c.text(77,-3,'USH'); c.seg((70.8,-6.5),(79,-6.5),'='); c.put(78.3,-37.4,'~'); c.put(78.3,18.6,'%')
    for y,t in ((-22,'[    ]'),(-26,'[CTL ]')): c.text(54,y,t)
    for b in (49.5,58.5): c.rect(b-1,b+1,-49,-28,'!')
    c.rect(49.5,58.5,-63,-49,'%'); c.rect(53.2,54.9,-20,14,'|',only=(' ','_','|')); c.text(54.2,16,'PTS'); c.seg((27,7.2),(52,7.2),':')
    g=[h.G(t)[1] for t in range(360)]; s_=[h.Sm(t)[1] for t in range(360)]
    for b0,b1,y in ((min(g),max(g),19),(min(s_),max(s_),12.5)):
        b=b0
        while b<=b1+.1:
            if not 51<b<57 or y<15: c.put(b,y,'o')
            b+=2
    c.rect(53.2,54.9,7,14,'|'); c.rect(24.1,26,-49,31 if not k else 56,'#')
    c.seg((-14,-.2),(12,-.2),'_'); c.rect(3.5,24,-7,0,' '); c.seg((3.5,-6.6),(23.5,-6.6),'_'); c.seg((3.5,-2),(23.5,-2),'=')
    for b in (5,9,13,17,21): c.put(b,-5,'o')
    c.rect(13,21,-28,-14,' '); c.text(17,-19,'engn'); c.seg((13,-27.6),(20.6,-27.6),'_'); c.rect(2,90,-56,-52.5,'"',only=('#',))
    if not k:
        c.rect(12,14,0,14,'#'); c.put(13,3,'w'); c.put(13,1,'w'); c.put(15,2,'~'); c.seg((12,14.2),(23.9,14.2),'_'); c.seg((14.5,7.2),(23.9,7.2),'_')
        for y in (24,20.6,17,13.6): c.put(25,y,'w')
        c.put(23,18,'O'); c.put(27,18,'8'); c.text(18,17.8,'beam'); c.text(19,3,'wei')
        c.seg((27,31.6),(79,31.6),'_'); c.seg((26,34.4),(78.6,68),'/',only=(' ',)); c.text(42,55,'the skip'); c.rect(88,90,66,84,'|')
    else:
        c.rect(10,12.1,0,7,'#'); c.seg((10,7.4),(23.9,7.4),'_'); c.put(15,2,'~'); c.put(11,2,'w'); c.text(19,3,'wei'); c.seg((26,57),(91,57),'#'); c.rect(90,92,7,56,'#')
        for y in range(10,52,4): c.put(25,y,'w')
        c.put(27,24.6,'8'); c.seg((32.2,32),(78.6,49),'/',only=(' ',)); c.text(50,46,'the skip')
    return c.out()
def front(k):
    c=C(46,H,0,TOP,2,3.5); c.rect(0,92,-70,0,'#')
    if not k:
        c.rect(41.2,50.8,28,66,'@'); c.text(46,63,'HAT')
        for a,t in ((36.6,84),(55.4,80)): c.rect(a-1.1,a+1.1,22,t,'|')
        for y in range(34,62,4): c.put(46,y,'=')
        c.seg((25,23),(46,31.5),'/'); c.seg((67,23),(46,31.5),'\\'); c.rect(25,67,14,23,'#'); c.rect(33,59,23,27,'#')
        for a in range(-8,9):
            for y in range(-7,8,1):
                if a*a+y*y<49: c.put(46+a,19+y,'w')
        c.seg((12,20.6),(80,20.6),'='); c.text(46.5,20.6,'(8)'); c.rect(0,92,0,7,'#'); c.rect(20,72,7,14,'#')
        c.seg((22,10),(70,10),'w'); c.seg((25.6,2.6),(66.4,2.6),'~'); c.put(23.4,1.5,'+'); c.put(68.9,1.5,'+'); c.text(28,5.4,'GIVE UP'); c.text(65,5.4,'PICK UP')
        for a in (5,87): c.rect(a-3.4,a+3.4,8,29,'O',only=(' ',)); c.text(a,30,'nn')
        for a in (12,80): c.rect(a-1,a+1,-3.5,20,'I')
    else:
        c.rect(0,92,0,7,'#'); c.rect(32,60,7,56,'#'); c.rect(44,48,7,52,' '); c.seg((22,20.6),(70,20.6),'='); c.seg((33.6,2.6),(58.4,2.6),'~'); c.put(31.4,1.5,'+'); c.put(61.5,1.5,'+')
        for a in (36,41,46,51,56): c.text(a,60,'"')
        for y in (47,33,12): c.put(46.4,y,'%')
        c.put(46.4,38,'o')
    c.rect(2,9,0,7,' '); c.rect(83,90,0,7,' '); c.text(5.6,1.5,'in'); c.text(86.5,1.5,'out'); c.rect(0,92,-70,-7,' '); return c.out()
def paste(blocks,titles,gap=3):
    n=max(len(b) for b in blocks); L=[]
    L.append((' '*gap).join(t.ljust(len(b[0])) for t,b in zip(titles,blocks)).rstrip())
    for i in range(n): L.append((' '*gap).join((b[i] if i<len(b) else ' '*len(b[0])) for b in blocks).rstrip())
    return L
# ------------------------------------------------------------------------------------------------ plans
def plan(k,f,street=False):
    h=h_geo.build(k); I=h.I; i=I(f); b0=-12 if street else 0; n=23; c=C(46,n,0,92,2,4,'#')
    bs=[90-4*j for j in range(n)]
    if street: c.rect(0,92,-1,12,':')
    if f==-56:
        for r in ((2,90,46.4,49.6,'"'),(10,14,26,82,' '),(18,20,34,66,'"'),(42,50,47.5,60.5,'%'),(28,64,70,78,' '),(1,8,70,90,' '),(8,46,80.5,84.5,'"'),(44,48,64,84,'"'),(78,82,26,82,' '),(83,87,28,50,'"'),(2,14,84,90,'S'),(85.5,90,84,90,'S')): c.rect(*r)
        c.text(5,86,'lock'); c.text(46,74,'slag cellar'); c.text(46,54,'pit'); return bs,c.out()
    if f==7:
        c=C(46,n,0,92,2,4,'.'); 
        if not k: c.rect(24.6,67.4,26,90,'#'); c.rect(26.6,65.4,27,90,' '); c.rect(20,72,12,26,'#'); c.rect(21,71,13,24,' '); c.rect(1,9,54,74,'O'); c.rect(83,91,54,74,'O'); c.text(46,18,'offices   tally'); c.text(13,42,'terrace'); c.text(80,42,'terrace')
        else: c.rect(32,60,26,92,'#'); c.rect(34,58,27,90,' ')
        c.rect(41,51,25.5,29,':'); c.rect(45,47.5,29,53,':'); c.text(46.4,54,'mst'); c.rect(41.2,50.8,80,90,'@'); c.seg((23,25),(46,25),'-'); c.put(46.5,25.5,'+'); c.rect(15,19,14.5,25.5,'S'); c.rect(73,77,14.5,25.5,'S'); return bs,c.out()
    if f==15:
        c=C(46,n,0,92,2,4,'.'); x0,x1=(24.6,67.4) if not k else (32,60); c.rect(x0,x1,26,92,'#'); c.rect(x0+2,x1-2,27,90,' '); c.rect(41.2,50.8,80,90,'@'); c.rect(35,38.4,88,90,'|'); c.rect(53.8,57,88,90,'|')
        for j in range(48): q=h.G(j*7.5); c.put(q[0],q[1],'o')
        for j in range(36): q=h.Sm(j*10); c.put(q[0],q[1],'c')
        c.rect(44,48,52,56,'P'); c.text(46.2,54,'PTS'); c.rect(45.3,46.9,38.6,52,':'); c.text(38.6 if not k else 54,78,'%')
        for w in h.W:
            if w['id'].startswith(('fan.','rise.','swap')) or w['id']=='skip':
                for p,q in zip(w['p'],w['p'][1:]):
                    if min(p[2],q[2])>12 and max(p[2],q[2])<34: c.seg(p[:2],q[:2],'=',only=(' ','.'))
        for b in (26.9,34,42,50): c.put(h.N['P1.14'][0],b,'o')
        c.put(h.N['S.drop'][0]+(38.8-h.N['S.drop'][0]) if not k else 44,33.4,'v')
        if not k: c.rect(45,47.4,25,27,'w'); c.rect(39,53,25,27,'w')
        return bs,c.out()
    # rooms
    c.rect(26+i,66-i,26,91,' ')
    for L in (True,False):
        X=(lambda a:a) if L else (lambda a:92-a); r=lambda a0,a1,v0,v1,ch: c.rect(min(X(a0),X(a1)),max(X(a0),X(a1)),v0,v1,ch)
        r(1,9,26,82,' '); r(10,14+i,26,82,'.'); r(21+i,26+i,26,82,'.'); r(2,26+i,82,84,'.'); r(2,14,84,90,'S'); r(14,18,84,90,'C'); r(10,14,21.5,25.5,'T'); r(15,19,14.5,25.5,'S')
        if not L: r(2,6.5,84,90,'S'); r(6.5,10,84,90,'C')
        for kx in range(7): 
            if not(f in(-35,-42,-49) and kx<2): r(15+i,21+i,26+8*kx+1.9,26+8*kx+6.1,'.')
        if f in(-35,-42,-49): r(15+i,21+i,26,42,'#'); r(21,27,26,42,'.'); 
        if f in(-35,-42) : r(21,24,26,42,'P')
        if f==-49: r(14.5,26.5,27.5,41,'P')
        lab={'L':['lin','tnk','sld','crp','crp','wnd','mnd'],'R':['hst','oil','blr','dye','hom','wnd','mnd']}['L' if L else 'R']
        for kx,t in enumerate(lab):
            if f: c.text(X(5) if L else 87.1,30+8*kx,t if not(L and f==-42 and kx in(3,4)) else 'hop')
    if f==-49: c.rect(26,66,26,91,'.')
    # ways of this storey
    W=h.W
    for w in W:
        if w['kind'] in('Belt','Chute','Wire','Pipe','Lift','Plate','Pour') and not(w['car'] in('frame','cradle')): continue
        for p,q in zip(w['p'],w['p'][1:]):
            y=(p[2]+q[2])/2
            if abs(p[2]-q[2])>3: 
                if min(p[2],q[2])<f+5.5<max(p[2],q[2]) and w['car']!='line': c.put(p[0],p[1],'v' if w['id'] in('drop',) else 'x' if 'express' in w['id'] else '~' if w['car']=='cups' else 'o')
                continue
            if w['car']=='cups' and f+1<y<f+6 : c.seg(p[:2],q[:2],'~',only=(' ','.','=','-'))
            elif w['car'] in('frame','both') and f+4<y<f+8.1 and w['kind']!='Drop': c.seg(p[:2],q[:2],'=',only=(' ','.',':','#') if street or f in(-7,) else (' ','.',':'))
            elif w['car']=='cradle' and f+4<y<f+8.1 and w['kind']!='Drop': c.seg(p[:2],q[:2],'-',only=(' ','.',':'))
            elif w['car']=='line' and f+1<y<f+6.5: c.seg(p[:2],q[:2],'h',only=(' ','.',':'))
    for q in range(7):                                    # the stairs: down from this storey, and up from it
        for L in (True,False):
            X=(lambda a:a) if L else (lambda a:92-a)
            if f==-7*q and q<7:
                b=30+8*q
                if q<6: c.seg((X(29.5+i),b),(X(29.5+i),b+7),'v')
                else: c.seg((X(29.5),77.4),(X(29.5),70.6),'v')
            if f==-7*(q+1) and q<6: b=30+8*q; c.seg((X(29.5+I(f)),b+1),(X(29.5+I(f)),b+7.4),'^')
            if f==-49 and q==6: c.seg((X(29.5),77.4),(X(29.5),70.6),'^')
    if f==-28: c.rect(30.5+i,61.5-i,61.0,63.0,':'); c.rect(40,52,48,60,'['); c.text(46,54,'CTL')
    if f==-14: c.rect(30+i,62-i,45,47,':')
    if f==-7: c.rect(27+i,65-i,70.6,72.6,':'); c.rect(35 if not k else 37,57.6,72.6,79.8,':')
    if f==0:
        c.rect(20,72,12,26,'.'); c.rect(20,72,12,14,'#'); c.rect(26,66,13,15,'w') if not k else c.rect(34,58,13,15,'w'); c.text(22.8,14,'+'); c.text(70,14,'+')
        if k: c.rect(10,20,12,26,'#'); c.rect(72,82,12,26,'#')
        c.rect(1.5,8.5,0,91,'.'); c.rect(83.5,90.5,0,91,'.'); c.text(5,78,'lan'); c.text(87.1,78,'lan')
        for L in (True,False): 
            r=lambda a0,a1,v0,v1,ch: c.rect(*( (a0,a1) if L else (92-a1,92-a0)),v0,v1,ch); r(10,14,21.5,25.5,'T'); r(15,19,14.5,25.5,'S')
        c.rect(2,8,51,65,'V')
    # machines
    for m in h.M:
        if m['f']!=f and not(m['make']=='tower' and f in(-49,-42,-35)) and not(m['make'] in('old',) and f>-28) : continue
        x=m['box']
        if m['make'] in('furnace','old','cast','forge','book','two') and m['f']==f: c.rect(x[0],x[1],x[2],x[3],'@' if m['make']!='cast' else '_')
        if m['make']=='tower': 
            if f==-49: c.text(m['a'],34,m['code'])
            continue
        if m['make']=='old' and f>-28: c.rect(41.2,50.8,79.9,89.5,'@'); continue
        c.text(m['a']+(.0),m['b'],m['code'])
    if f in(-14,): c.text(18+i,74,'the'); c.text(18+i,70,'stg')
    if f==-49:
        for u in ('a','b'): c.text(h.ID['furnace.'+u]['a'],82,'FU'+u)
        c.text(46,82,'OLD'); c.text(46,54,'%%%%'); c.text(46,58,'%%%%'); c.text(46,50,'%%%%'); c.text(46,68,'heap')
    if f in(-35,-42,-28,-21): c.rect(41.2,50.8,79.9,89.5,'@'); 
    if f in(-42,): 
        for u in ('a','b'): x=h.ID['furnace.'+u]['box']; c.rect(x[0],x[1],x[2],x[3],'@')
    return bs,c.out()
def labels(bs):
    r={78:'78 G',70:'70 F',62:'62 E',54:'54 D',46:'46 C',38:'38 B',30:'30 A',90:'90',14:'14',2:' 2',-10:'-10'}; return [r.get(b,'').rjust(4)+' ' for b in bs]
def sheets():
    out=[]
    y=[(f'{84-3.5*i:+.0f}' if i%2==0 else '').rjust(4) for i in range(H)]
    A,B,F1,F2=across(False),along(False),front(False),front(True); A2,B2=across(True),along(True)
    out.append(paste([y,A,B,F1,F2],['    ','ACROSS, MERIDIAN: cut at b 54, towards the fires','ALONG, MERIDIAN: cut at a 46, towards the left wall','THE FRONT, MERIDIAN','THE FRONT, KUROGANE'],2))
    p7,pw,pk=plan(False,7),plan(False,15),plan(True,15)
    y2=y[7:]; A2,B2=A2[7:],B2[7:]
    out.append(paste([y2,A2,B2,labels(p7[0]),p7[1],pw[1],pk[1]],['    ','ACROSS, KUROGANE (b 54)','ALONG, KUROGANE (a 46), towards the left wall','     ','+7  LOW PASSAGE, BALCONY, TERRACES','+15 to +20  THE TWO WHEELS, MERIDIAN','THE SAME, KUROGANE'],2))
    P=[plan(False,f,True) for f in (0,)]; q=[plan(False,f) for f in (-7,-14,-21,-28)]
    out.append(paste([labels(P[0][0]),P[0][1]]+[x[1] for x in q],['     ','0  THE STREET, ARRIVAL, THE PROVING FLOOR','-7  RECEIVING; THE KNIFE EDGE','-14  LIMBS','-21  NECKS','-28  VEINS; THE CABIN'],2))
    q=[plan(False,f) for f in (-35,-42,-49,-56)]+[plan(True,-14)]
    cut=lambda b:b[:-4]
    out.append(paste([cut(labels(q[0][0]))]+[cut(x[1]) for x in q],['     ','-35  LIGHT','-42  WIRE','-49  THE FLOOR','-56  UNDER','KUROGANE, -14'],2))
    return out
if __name__=='__main__':
    for s in sheets(): print('\n'.join(s)); print()
