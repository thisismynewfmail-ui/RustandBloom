# walking times, the head over the fire, what the river does, how the hound gets from the scales to the lamp
import h_geo,math
B=1.165
def ln(p): return sum(math.dist(a,b) for a,b in zip(p,p[1:]))
for k in (False,True):
    h=h_geo.build(k); I=h.I; W=h.WID; print('=====',h.name)
    def say(n,p): m=ln(p); print(f'  {n:<58}{m:6.0f} m {m/3.1:5.0f} s walking {m/5.4:4.0f} s running')
    j=I(7); say('street, past the scales, stair, low passage, balcony',[(46,0,0),(46,15,0),(22,17,0),(17,17,0),(17,24,7),(23,25,7.5),(46,25,7.5),(46,27,7.5)])
    st=[(24+I(0),30,1),(29.5+I(0),30,1)]
    for q in range(6): st+=[(29.5+I(-7*q),30.6+8*q,-7*q),(29.5+I(-7*q),37.4+8*q,-7*q-7),(29.5+I(-7*q-7),38+8*q,-7*q-7)]
    st+=[(29.5,77.4,-42),(29.5,70.6,-49)]; say('the long stair, left, 0 to -49',st)
    c=[(29.5,70.6,-49),(30.5,77,-49),(61.5,77,-49),(62.5,70.6,-49)]; say('along the three fires',c); r=[(92-a,b,y) for a,b,y in reversed(st)]; say('and up the right one',r)
    say('door 1 to box A0 left',[(31,0,0),(31,24,0),(21.7+I(0),24,1),(21.7+I(0),30,1)])
    say('from the scales by the galleries to Pickup',[(31,18,0),(31,24,0),(21.7+I(0),24.6,1)]+st+c+r+[(68-I(0),24,1),(60,18,0)])
    say('balcony, walk, mast down to the cabin roof',[(46,28,7.5),(46,53,7.5),(46,53,-20.8)])
    say('bridge -28 wall to wall',[(24+I(-28),62,-27),(68-I(-28),62,-27)]); say('the Knife Edge wall to wall',[(24+I(-7),71.6,-6),(68-I(-7),71.6,-6)])
    # the river
    R=[w for w in h.W if w['ring']=='river']; L=sum(w['m'] for w in R); nx={w['a']:w for w in R}
    def run(a,b):
        d=0; n=a
        while n!=b: d+=nx[n]['m']; n=nx[n]['b']
        return d
    print('  river %.1f m, %d cups %.2f m apart, %.3f m/s for a day of 2,400 s'%(L,round(L/1.9),L/round(L/1.9),L/2400)); v=L/2400
    for x,r_ in (('a',1),('b',2),('c',3),('d',4)):
        up=W['up.header.'+x]; t=up['m']/up['v']+run(f'r:header.{x}>','r:slot')/v
        if r_<3: body=4*128*B-64*B+22*B; to='in the teeth'
        elif r_==3: body=4*128*B-64*B+22*B+W['last.fall']['m']/W['last.fall']['v']+3+W['last.steps']['m']/W['last.steps']['v']+4; to='at the door of the fire'
        else: body=6*128*B-64*B+22*B+20; to='at the door of the fire'
        print('  header.%s: the head is over the slot %.0f s after the cut, the rest of that person is %s after %.0f s'%(x,t,to,body))
    for n in ('r:off.saddler.c>','r:graft.a>','r:off.clasp.g>','r:weigh.a>'): print('   from the slot to',n,'%.1f min'%(run('r:slot',n)/v/60),end=';')
    print(); xs=[p for w in R for p in w['p'] if p[1]<16]; a0,a1=min(p[0] for p in xs),max(p[0] for p in xs); print('  in the window: a %.1f to %.1f, %.1f m, %.0f s'%(a0,a1,a1-a0,(a1-a0)/v))
    print('  the rope of hands %.0f m, %.0f min, %d hands'%(W['hands']['m'],W['hands']['m']/.05/60,W['hands']['m']/1.1),'| the skip %.0f m, %.0f s'%(W['skip']['m'],W['skip']['m']/.4),'| the drop %.0f m, %.0f s'%(W['drop']['m'],W['drop']['m']/2),'| express from the floor %.0f s'%(W['express.in']['m']+W['express.1']['m']/3+W['express.2']['m']/3))
