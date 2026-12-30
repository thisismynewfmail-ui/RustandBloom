# the most that ever stands in one picture: from every gallery, landing, bridge, walk, the floor, the balcony; sixteen directions, three slants; and how much of each side wall is machines
import h_see,h_geo,math,sys,collections
for k in (False,True):
    L=h_see.Look(k); I=L.h.I; pl=[]
    for f in h_geo.FLOORS[:-1]:
        lo=28 if f not in(-35,-42) else 44
        for b in range(lo,82,6): pl+=[(f'left gallery {f}',(24.8+I(f),b,f+2.6)),(f'right gallery {f}',(67.2-I(f),b,f+2.6))]
    for q in range(7): pl+=[(f'landing L {-7*q}',(29.5+I(-7*q),30+8*q,-7*q+2.6)),(f'landing R {-7*q}',(62.5-I(-7*q),30+8*q,-7*q+2.6))]
    for a in range(30,64,5): pl+=[('Knife Edge walk',(a,71.4,-4.4)),('bridge -14',(a,46,-11.4)),('bridge -28',(a,62,-25.4)),('floor b 29',(a,29,-46.4)),('floor b 46',(a,46,-46.4)),('floor b 65',(a,65.4,-46.4)),('floor b 78',(a,78,-46.4))]
    pl+=[('balcony',(46,28,9.1)),('balcony, left end',(42,28,9.1)),('walk to the mast',(46,40,9.1)),('walk between the wheels',(46,40.4,18.9)),('walk between the wheels, end',(46,50.5,18.9)),('cab',(46,54,17.2)),('cabin W',(41,54,-25.4)),('cabin E',(51,54,-25.4)),('cabin S',(46,49,-25.4))]
    pl=[(n,e) for n,e in pl if not(k and n.startswith(('bridge','Knife')) and not(27+I(-7)<e[0]<65-I(-7)))]
    R=[]
    for n,e in pl:
        for i in range(16):
            for t in (-.7,0,.5):
                m,p,tb,hd=L.count(e,(math.cos(i*math.pi/8),math.sin(i*math.pi/8),t)); R.append((len(m),int(sum(m<20)),int(sum(m<34)),len(p),int(sum(p<17)),len(tb),int(sum(tb<17)),len(hd),int(sum(hd<10)),n,tuple(round(x) for x in e),i,t))
    q=lambda j,x: sorted(r[j] for r in R)[int(x*(len(R)-1))]
    print('=====',L.h.name,len(pl),'places,',len(R),'pictures')
    for j,name in enumerate(('machines','machines nearer than 20 m','machines nearer than 34 m','people hanging','people nearer than 17 m','tables with something','tables nearer than 17 m','heads','heads nearer than 10 m')):
        b=max(R,key=lambda r:r[j]); print(f'  {name:<28} half {q(j,.5):3}  nine in ten {q(j,.9):3}  most {b[j]:3} from {b[9]} {b[10]}')
    # how much of the two walls (b 26 to 82, y -48 to 7) stands full of machine, over floor and pier
    for side in 'LR':
        c=n=0
        for iy in range(-48,7):
            for ib in range(26,82):
                n+=1; c+=any(m['side']==side and m['box'][2]<=ib+.5<m['box'][3] and m['box'][4]<=iy+.5<m['box'][5] for m in L.h.M) or any(m['make']=='tower' and (m['a']<46)==(side=='L') and m['box'][2]<=ib+.5<m['box'][3] and m['box'][4]<=iy+.5<m['box'][5] for m in L.h.M)
        print('   ','left' if side=='L' else 'right','wall: machines over',round(100*c/n),'% of its face')
