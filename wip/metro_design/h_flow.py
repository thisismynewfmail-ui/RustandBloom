# The plan as a toy with nobody in it. Every way of the table with its own length, speed and places; two wheels that turn as a whole; rows and roads that move as one on the stroke; seven workshops with the goods' own table of jobs;
# and something stopped by hand every ten minutes. What has to come out: nobody stands before anything for ever.
import heapq, random, sys, collections, math
sys.path.insert(0,'/tmp/claude-0/s/988394540130/scratchpad/goods_set')
import h_geo, set3
B=1.165
PITCH=dict(Rail=2.4,Drop=2.4,Belt=.9,Cups=1.9,Chute=.5,Lift=2.4,Wire=.7,Line=1.1,Plate=1.4,Pipe=1.0,Pour=1.0)
SEC=dict(weigh=(24,38),porter=(16,34),magpie=(14,32),rattle=(14,34),locks=(16,36),receive=(20,29),hang=(20,31),strip=(38,64),sorter=(36,60),interview=(28,54),gills=(25,55),undoer=(62,112),pull=(34,60),header=(44,66),drain=(38,58),lamps=(34,54),unwind=(40,64),
 jaws=(15,28),shredder=(14,24),cuber=(38,58),mangle=(28,42),book=(29,40),press=(40,70),furnace=(24,38),two=(4,40),hat=(25,38),headline=(6,16),exam=(14,22),wipe=(22,32),quiet=(9,14),graft=(50,66),copyist=(110,170),usher=(58,82))
OPT=set3.OPT; T3=set3.T
LETTERS=dict(W=4,D=5,C=14,A=20,B=14)          # an hour, of those with somebody in them; M comes besides, as many as the roads call for (24) and five who have been ordered
class W: __slots__='id kind a b T gap cap ring q owed last wait car'.split()
class Wheel:
    def __init__(s,n,step): s.n=n; s.step=step; s.hook=[None]*n; s.gate={}; s.off=0; s.inq={}
class Sim:
    def __init__(s,kuro=False,seed=1,hours=6,frames=160,cradles=48,people=86,trunks=40,ordered=5.0,harm=True,wheel_limit=78,keep=68,age=3700,lo=130,hi=142,roads_fast=96,often=600,big=False):
        s.r=random.Random(seed); s.h=h_geo.build(kuro); s.now=0.; s.ev=[]; s.n=0; s.END=hours*3600; s.F=frames; s.C=cradles; s.people=people; s.trunks=trunks; s.ordered=ordered; s.harm=harm; s.wl=wheel_limit; s.fastbeats=roads_fast; s.often=often; s.big=big; s.keep=keep; s.age=age; s.lo=lo; s.hi=hi
        s.W={}; s.out=collections.defaultdict(list); s.into=collections.defaultdict(list); s.halt=collections.Counter(); s.done=collections.Counter(); s.T=collections.defaultdict(list); s.occ=collections.defaultdict(list); s.tok={}; s.nt=0; s.jobs=collections.Counter(); s.busy=collections.Counter(); s.late=0; s.moves=0; s.why=collections.Counter(); s.step_=0; s.worst=(0,)
        wheelways=('great.','small.')
        for w in s.h.W:
            if w['stroke'] or w['id'].startswith(wheelways): continue
            x=W(); x.id=w['id']; x.kind=w['kind']; x.a=w['a']; x.b=w['b']; p=PITCH[w['kind']]; x.gap=p/w['v']; x.cap=min(255,int(w['m']/p)+1); x.ring=w['ring']; x.q=collections.deque(); x.owed=0; x.last=-1e9; x.wait=[]; x.car=w['car']; x.T=w['m']/w['v']
            if w['cap']: x.cap=min(x.cap,w['cap'])
            s.W[x.id]=x; s.out[x.a].append(x); s.into[x.b].append(x)
        s.ringout={}; s.ringin={}; s.ring=collections.defaultdict(list)
        for x in s.W.values():
            if x.ring: s.ringout[x.a]=x; s.ringin[x.b]=x; s.ring[x.ring].append(x)
        s.places={r:sum(int(w.T/w.gap) for w in l) for r,l in s.ring.items()}
        s.side={'ring7':['strip.a','strip.b','sorter.a','sorter.b','interview.a','interview.b','hang.c'],'floor':['press.w','press.e','cuber.a','cuber.b','mangle','book'],'ring0':['crossing.d','proof.a','proof.b','round','graver.a','graver.b','pickup'],'square':['gills']}
        s.sidew={w for l in s.side.values() for i in l for w in ('in.'+i,'out.'+i)}
        s.S={m['id']:dict(run=False,make=m['make'],keep=collections.deque()) for m in s.h.M}
        s.lift={}; s.routes()
        # the two wheels: a hook every two bars, the small one a bar after the great one; a gate is a place on the ring
        s.wh={}
        for name,g,f,n in (('great',s.h.gt,s.h.G,48),('small',s.h.st,s.h.Sm,36)):
            v=Wheel(n,4*B); L=[w for w in s.h.W if w['ring']==name]; per=sum(w['m'] for w in L); d=0; k=next(w for w in L if w['a']==('G.rise' if name=='great' else 'S.rise'))
            for _ in L: v.gate[k['a']]=int(round(d/per*n))%n; d+=k['m']; k=next(w for w in L if w['a']==k['b'])
            assert len(set(v.gate.values()))==len(v.gate),(name,v.gate); s.wh[name]=v
        s.rows={r:[None]*len(v) for r,v in h_geo.ROWS.items()}; s.rowid={r:[s.h.at('L',c,f)['id'] for c,f in v] for r,v in h_geo.ROWS.items()}; s.rowend={r:0. for r in s.rows}; s.rownext={r:0 for r in s.rows}
        s.pier=[[None]*4 for _ in range(4)]; s.called=[0]*4
        s.road={r:[None]*len(v[1]) for r,v in h_geo.ROADS.items()}; s.roadend={r:0. for r in s.road}; s.rlast={r:-999 for r in s.road}; s.seat={r:None for r in s.road}; s.edge={r:None for r in s.road}
        s.shut={}; s.stock=dict(arms=8,trunks=3,plain=4); s.order=collections.deque(); s.fetch=collections.deque(); s.window=[]; s.back=collections.deque(); s.coming=collections.Counter(); s.made=collections.Counter(); s.want=collections.Counter(); s.bodies=set()
        s.fill()
    # -------------------------------------------------------------- the machinery
    def at(s,t,f,*a): s.n+=1; heapq.heappush(s.ev,(t,s.n,f,a))
    def new(s,**k): s.nt+=1; k.setdefault('to',None); k.setdefault('born',s.now); k['mv']=s.now; s.tok[s.nt]=k; return s.nt
    def routes(s):
        s.go={}
        tg=list(s.S)+['store','lane','lorry','heap','lock','W.low','G.rise','S.rise','U7','F.drop','R7.back','O.h','FO','P1.14','P2.14','P3.14','P4.14']+[f'seat.{r}' for r in range(1,8)]
        for car in ('frame','cradle','cups','other'):
            ok=(lambda w:w.car in (car,'both')) if car in('frame','cradle') else (lambda w:w.car=='cups') if car=='cups' else (lambda w:w.car not in('frame','cradle','both','cups'))
            rev=collections.defaultdict(list)
            for w in s.W.values():
                if ok(w): rev[w.b].append(w)
            for t in tg:
                d={t:0}; q=[(0,t)]
                while q:
                    c,n=heapq.heappop(q)
                    if c>d[n]: continue
                    for w in rev[n]:
                        if w.a in s.S and w.a!=t: continue
                        e=c+w.T
                        if e<d.get(w.a,1e18): d[w.a]=e; s.go[(car,w.a,t)]=w; heapq.heappush(q,(e,w.a))
    def room(s,w): return len(w.q)+w.owed<w.cap
    def enter(s,t,w):
        T=s.now+w.T; w.q.append([t,T]); w.last=s.now; k=s.tok[t]; k['at']=w.id; k['mv']=s.now
        if len(w.q)==1: s.at(T,s.front,w)
    def leave(s,w):
        t,_=w.q.popleft()
        if w.q: f=w.q[0]; f[1]=max(f[1],s.now+w.gap); s.at(f[1],s.front,w)
        if w.wait:
            l,w.wait=w.wait,[]
            for f in l: s.at(s.now,*f)
        return t
    def waits(s,w,*f):
        if f not in w.wait: w.wait.append(f)
    def on(s,r):
        n=sum(len(w.q)+w.owed for w in s.ring[r])
        for i in s.side.get(r,()):
            n+=s.S[i]['run']
            for e in ('in.','out.'):
                w=s.W.get(e+i); n+=len(w.q)+w.owed if w else 0
        return n
    def full(s,r):       # a ring's limit counts for newcomers only
        if r=='ring7': return s.on('ring7')>=40 or s.on('ring7')+s.on('square')>=54
        if r=='floor': return s.on('floor')>=40
        if r=='river': return s.on('river')>=110
        return False     # the ring on 0 has more places than there are cradles; the loop under the square belongs to ring 7
    def front(s,w):
        if not w.q or s.now<w.q[0][1]-1e-6: return
        t=w.q[0][0]; b=w.b
        if b in s.S: s.check(b); return
        if b in ('store','lane','lorry','heap','lock'): t=s.leave(w); s.tok.pop(t); return
        if b in ('G.rise','S.rise','G.up','S.dn') or b.startswith(('seat.','P')) and b!='P':
            if b[0]=='P': s.topier(w)
            return
        n=s.switch(t,b,w)
        if n is None: s.at(s.now+4*B,s.front,w); return
        if n.ring and n.a in s.shut and s.shut[n.a]>s.now or w.ring and w.b in s.shut and s.shut[w.b]>s.now or w.id.startswith('foot') and s.shut.get(w.b,0)>s.now: s.at(max(s.shut.get(n.a,0),s.shut.get(w.b,0)),s.front,w); return
        # nobody ever stands at a switch of a ring: whose way off is full goes round once more
        if w.ring and n.ring!=w.ring and not s.room(n) and b in s.ringout and s.ringout[b].ring==w.ring: n=s.ringout[b]
        if w.id=='home.w' and s.W['over.home'].q and s.W['over.home'].q[0][1]<=s.now+1e-6: s.at(s.now+2*B,s.front,w); return      # at the door of hang.a whoever comes over the deck goes first
        if not s.room(n): s.waits(n,s.front,w); return
        if s.now<n.last+n.gap-1e-6: s.at(n.last+n.gap,s.front,w); return
        if n.ring and w.ring!=n.ring:
            old=w.id in s.sidew or {w.ring,n.ring}=={'ring7','square'}
            if not old and s.full(n.ring): s.at(s.now+4*B,s.front,w); return
            up=s.ringin.get(b)                    # whoever is on the ring goes before whoever comes on to it, but not twice running
            if up is not None and up is not w and up.q and up.q[0][1]<s.now+n.gap and s.switch(up.q[0][0],b,up) is n and s.tok[t].get('gave',0)<1: s.tok[t]['gave']=1; s.at(max(up.q[0][1],s.now)+n.gap+.05,s.front,w); return
            s.tok[t]['gave']=0
        s.leave(w); s.enter(t,n)
    def switch(s,t,node,w):
        k=s.tok[t]; car=k['car']
        to=s.where(t,k,node,w)
        if to:
            n=s.go.get((car,node,to))
            if n is not None: return n
        if node in s.ringout: return s.ringout[node]
        l=[x for x in s.out[node] if car=='other' and x.car not in('frame','cradle','both','cups') or x.car in(car,'both')]
        return l[0] if len(l)==1 else None
    def secs(s,i): return s.r.uniform(*SEC.get(s.S[i]['make'],(20,40)) if s.S[i]['make']!='tower' else SEC['press'])
    def begin(s,i,secs,f,*a): s.S[i]['run']=True; s.jobs[i]+=1; s.busy[i]+=secs; s.at(s.now+secs,s.finish,i,f,a)
    def finish(s,i,f,a):
        if s.halt[i]>0: s.at(s.now+8*B,s.finish,i,f,a); return
        s.S[i]['run']=False; f(*a); s.check(i)
    def put(s,t,w): w.owed-=1; s.enter(t,w)
    def doors(s,i): return [w for w in s.into[i] if w.q and w.q[0][1]<=s.now+1e-6]
    def need(s,i,*ws):
        for w in ws:
            if not s.room(w): s.waits(w,s.check,i); return False
        for w in ws: w.owed+=1
        return True
    def pick(s,l,most):     # the nearest free one of several of a kind, counting whoever is on the way there
        c=[(len(s.W['in.'+i].q)+s.W['in.'+i].owed+s.coming[i]+s.S[i]['run']+9*(s.halt[i]>0),i) for i in l]; c=[x for x in c if x[0]<most]; return min(c)[1] if c else None
    def send(s,k,i):
        if k['to']==i and k.get('cnt'): return
        s.unsend(k); k['to']=i; k['cnt']=True; s.coming[i]+=1
    def unsend(s,k):
        if k.get('cnt'): s.coming[k['to']]-=1
        k['to']=None; k['cnt']=False
    # -------------------------------------------------------------- what is there at the beginning: a house that has been running
    def fill(s):
        r=s.r
        P=lambda let,**k: s.new(k='P',car='frame',let=let,hung=-r.random()*2400,soul=let!='X',done=3,sq=True,**k)
        for name,m,let in (('great',40,'AAABBXXX'),('small',22,'AABXXXC')):
            v=s.wh[name]; idx=r.sample(range(v.n),m)
            for i in idx: t=P(r.choice(let)); v.hook[i]=t; s.tok[t]['at']=name
        for p in s.pier:
            for i in range(4): p[i]=P('A')
        for v in s.rows.values():
            for i in range(len(v)): v[i]=P('A')
        used=40+22+16+sum(map(len,s.rows.values()))
        for i,m in (('hang.a',14),('hang.c',8),('hang.b',2)):
            for _ in range(m): s.S[i]['keep'].append(s.new(k='F',car='frame')); used+=1
        rest=s.F-used; q=[w for w in (s.W['up.w'],s.W['over.home'],s.W['over.w'],s.W['ring7.square'],s.W['floor.press.e'],s.W['ring7.strip.a.on'],s.W['floor.drop'],s.W['square.4']) for _ in range(min(w.cap//2,14))]
        for w in q[:rest]: s.lay(w,s.new(k='F',car='frame'))
        s.F0=used+min(rest,len(q))
        for i in range(s.C):
            if i<26: s.lay(r.choice([w for w in s.ring['ring0'] if w.cap>2]),s.new(k='E',car='cradle'))
            else: s.S['pickup']['keep'].append(s.new(k='E',car='cradle'))
        for i in range(60): s.lay(r.choice([w for w in s.ring['river'] if w.T>30]),s.new(k='H',car='cups',rounds=r.randrange(2),f=set(),x=[r.random() for _ in range(6)]))
        s.at(0,s.people_come); s.at(5,s.trunks_come); s.at(20,s.orders_come); s.at(0,s.beat32,0); s.at(300,s.sample); s.at(0,s.turn,'great'); s.at(2*B,s.turn,'small'); s.at(30,s.pointsman); s.at(900,s.four)
        for i in s.S: s.at(1+r.random(),s.check,i)
        if s.harm: s.at(s.often,s.stop)
    def lay(s,w,t):
        if not s.room(w): w=max(s.ring['ring0' if s.tok[t]['car']=='cradle' else 'river' if s.tok[t]['car']=='cups' else 'ring7'],key=lambda x:x.cap-len(x.q))
        s.tok[t]['at']=w.id; T=(w.q[-1][1] if w.q else 0)+w.gap; w.q.append([t,T]); w.last=s.now
        if len(w.q)==1: s.at(T,s.front,w)
    # -------------------------------------------------------------- who comes
    def hung(s): return sum(1 for k in s.tok.values() if k['k']=='P')
    def people_come(s):
        n=s.hung(); rate=s.people*1.06 if n<s.lo else s.people*.55
        s.at(s.now+s.r.expovariate(rate/3600),s.people_come)
        if n>=s.hi: s.done['turned away at the scales']+=1; return
        if len(s.fetch)<8: s.fetch.append(('weigh.a' if s.r.random()<.16 else 'weigh.b',None))
        for i in('weigh.a','weigh.b'): s.check(i)
    def orders_come(s):
        if s.r.random()>.2 and s.ms()+sum(q[1] is not None for q in s.fetch)>=8: s.done['the green sheet is shut for a while']+=1; s.at(s.now+300,s.orders_come); return
        s.at(s.now+s.r.expovariate(s.ordered/3600),s.orders_come); l=list(T3); q=s.r.choices(l,[T3[x][5] for x in l])[0]; s.fetch.appendleft(('weigh.a',q)); s.check('weigh.a')
    def trunks_come(s):
        n=s.hung(); s.at(s.now+s.r.expovariate(s.trunks*(1.06 if n<s.lo else .5)/3600),s.trunks_come); w=s.W['trunks']
        if n<s.hi and s.room(w): s.enter(s.new(k='X0',car='other',to='hang.c'),w)
        if s.r.random()<.55: s.stock['trunks']=min(12,s.stock['trunks']+1)
        if s.r.random()<.3: s.stock['plain']=min(8,s.stock['plain']+1)
    # -------------------------------------------------------------- the switches
    def where(s,t,k,node,w):
        K=k['k']
        if K=='P': return s.where_p(t,k,node,w)
        if K=='F': return s.where_f(t,k,node)
        if K in 'ET': return s.where_c(t,k,node)
        if K=='H': return s.where_h(t,k,node)
        return k['to']
    def where_p(s,t,k,node,w):
        L=k.get('let')
        if node=='W.low': return k['way']
        if node in('E3','E4','two'): return 'two' if node!='two' else 'furnace.a'
        if node=='@furnace.a': return 'furnace.a'
        if node in('X7','X49'): return 'hang.b'
        if node[0]=='F' or node[1:].startswith(('press','cuber','book','mangle')) or node.split('@')[0] in s.side['floor']:      # the ring of the floor
            if node=='F.drop':
                k['turns']=k.get('turns',0)+1
                if 'form' not in k: k['form']=s.r.choices(['press.w','press.e','cuber.a','cuber.b','mangle','book'],[30,26,12,12,12,8])[0]
            if node=='FO': return 'furnace.a'
            if node=='F.out' and k.get('turns',0)>=3: s.unsend(k); return 'FO'             # its way out that is always open: the door of the fire
            if k['to'] and k.get('cnt'): return k['to']
            if node[0]=='@':
                i=node[1:]
                if (i==k.get('form') or k.get('turns',0)>1) and s.halt[i]<=0 and len(s.W['in.'+i].q)+s.W['in.'+i].owed+s.coming[i]<(1 if i=='book' else 2): return i
            return None
        # the ring of -7
        if node=='R7.square':
            if not k.get('sq'): k['sq']=True; return 'gills'                                        # once round under the square, in their own coat
            return 'gills' if L=='W' and k['done']>=3 else 'R7.back'
        if node=='@gills': return 'gills' if L=='W' and not k.get('gil') and k['done']>=3 else None
        if node=='SQ.express': return 'hang.b' if L=='W' and k.get('gil') else None
        if node=='R7.cross' and L=='M' and k['done']>=3 and s.may_cross(t,k): return 'usher.a'
        if node=='R7.rise' and k['done']>=3 and L in tuple('ABCDX'):
            w_=s.wh; on=sum(x is not None for v in w_.values() for x in v.hook)+len(s.W['rise'].q)+len(s.W['rise.great'].q)+len(s.W['rise.small'].q)
            if on<s.wl and s.room(s.W['rise']): k['way']='S.rise' if L in 'CD' or sum(x is not None for x in w_['great'].hook)+len(s.W['rise.great'].q)>=38 else 'G.rise'; return 'W.low'
            return None
        if node[0]=='@':
            i=node[1:]; m=s.S[i]['make']
            if k['to'] and k.get('cnt'): return k['to']
            d=k['done']; want={'strip':d==0,'sorter':d==1,'interview':d==2}.get(m,False)
            if want and i not in s.halt or want and s.halt[i]<=0:
                j=s.pick([x for x in s.side['ring7'] if s.S[x]['make']==m],2)
                if j==i or (j and j[-1]=='b' and i[-1]=='a'): s.send(k,j); return j
        return None
    def may_cross(s,t,k):
        r=k['road']
        if s.edge[r]==t: return True
        if s.edge[r] is not None or s.halt['road%d'%r]>0 or s.halt['usher.a']>0 or s.halt['usher.b']>0: return False
        if len(s.W['cross'].q)+s.W['cross'].owed>=2 or sum(v is not None for v in s.edge.values())>=(4 if k.get('order') else 3): return False
        if not k.get('order') and any(x.get('order') and (x['k']=='P' and x['road']==r or x['k']=='S' and T3[x['order']][0]==r) for x in s.tok.values()): return False
        s.edge[r]=t; return True
    def where_f(s,t,k,node):
        # an empty frame goes where it has been called; the door on 0 always takes it
        have=lambda i:len(s.S[i]['keep'])+s.coming[i]
        if node in('@furnace.a','FA','W1','W2','FO') or node[0]=='F': return 'U7' if node not in('F.drop',) else None
        if node.startswith('Q'): return 'hang.a'
        if node.split('@')[0] in s.side['floor'] or node[0]=='@' and node[1:] in s.side['floor']: return 'FO'
        if node=='U7':
            if (have('hang.c')<6 or have('hang.c')<14 and not s.room(s.W['up.w0'])) and not s.full('ring7'): s.send(k,'hang.c'); return 'hang.c'
            return 'hang.a'
        if node.startswith(('R7','SQ')) or node.split('@')[0] in s.side['ring7'] or node[1:] in s.side['ring7']:
            if k['to']!='hang.c':
                if have('hang.c')<16: s.send(k,'hang.c')
                else: return None
            return 'hang.c'
        return 'hang.a'
    def begin_road(s,r):      # what the house begins on its own account in this workshop: kind, or nothing
        c=[]
        for q,x in T3.items():
            if x[0]!=r: continue
            n=x[5]; again=x[1] and not x[7]
            if x[1] and not again: continue
            if s.made['begun '+q]>=(s.now/3600+.25)*n*(.5 if again else 1.): continue
            if again and s.on('river')<=40: continue
            if q in('shellback','backbone') and s.stock['trunks']<1: continue
            if r in(5,7,2) and not x[1] and q not in('shellback',) and s.stock['arms']<x[6]: continue
            c.append((s.made['begun '+q]/n,q))
        return min(c)[1] if c else None
    def where_c(s,t,k,node):
        if k.get('dest'): return k['dest']
        if k['k']=='E':
            if node=='Q.over':
                for i in('usher.b','usher.a'):
                    if s.S[i].get('crc',0)+(s.S[i].get('cr') is not None)<2 and s.halt[i]<=0: s.S[i]['crc']=s.S[i].get('crc',0)+1; k['dest']=i; return i
            if node=='Q.down':
                for r in sorted(s.road,key=lambda r:s.rlast.get('d%d'%r,-1)):
                    if s.seat[r] is None and s.edge[r] is None and s.halt['road%d'%r]<=0:
                        q=s.begin_road(r)
                        if q:
                            s.made['begun '+q]+=1; s.rlast['d%d'%r]=s.now; s.seat[r]=t; k.update(k='T',kind=q,road=r,order=False,soul=T3[q][1],times=1+(s.r.random()<.4),dest='seat.%d'%r,begun=s.now,born=s.now,head=not T3[q][1])
                            if q in('shellback','backbone'): s.stock['trunks']-=1
                            elif r in(2,5,7) and not T3[q][1]: s.stock['arms']-=T3[q][6]
                            return k['dest']
            if node=='@pickup' and s.back and len(s.W['in.pickup'].q)+s.W['in.pickup'].owed<1: return 'pickup'
            return None
        e=k.get('end')
        if e:
            nx=e[0].split(':')[0]; op=e[0].split(':')[-1]
            l={'proof':['proof.a'] if op in('picture','far') else ['proof.b','proof.a'],'graver':['graver.a','graver.b'],'round':['round'],'pickup':['pickup'],'crossing':['crossing.d'],'usher':['usher.c']}[nx]
            if k.get('cnt') and k['to'] in l and s.halt[k['to']]<=0: return k['to']
            if nx=='usher':
                if node!='Q.over': return None
                for r in sorted(s.road,key=lambda r:s.rlast.get('d%d'%r,-1)):
                    if s.seat[r] is None and s.edge[r] is None and s.halt['road%d'%r]<=0 and s.halt['usher.c']<=0:
                        l=[x for x in T3 if T3[x][0]==r and T3[x][1] and not T3[x][7]]
                        if not l: continue
                        q=min(l,key=lambda q:s.made['begun '+q]/T3[q][5]); s.made['begun '+q]+=1; s.rlast['d%d'%r]=s.now; s.seat[r]=t; k.update(kind=q,road=r,dest='usher.c'); return 'usher.c'
                return None
            i=s.pick(l,3);
            if i: s.send(k,i); return i
            s.unsend(k)
        return None
    def where_h(s,t,k,node):
        f=k['f']; x=k['x']
        if node=='r:slot':
            if k.get('counted')!=s.now: k['rounds']+=1; k['counted']=s.now
            return 'old' if k['rounds']>=3 or s.on('river')>104 and k['rounds']>=2 else None
        if not node.startswith('r:>'): return None
        i=node[3:]; m=i.split('.')[0]
        want={'headline':'headline' not in f,'exam':'exam' not in f,'wipe':'wipe' not in f and x[0]<.6,'quiet':'quiet' not in f and x[1]<.2,'copyist':'copyist' not in f and x[2]<.03,'graft':i=='graft.b' and x[3]<.10}.get(m,False)
        return i if want and s.halt[i]<=0 and s.room(s.W['in.'+i]) else None
    # -------------------------------------------------------------- the two wheels, and who is called
    def turn(s,name):
        v=s.wh[name]; s.at(s.now+v.step,s.turn,name); v.off+=1; g=v.gate; at=lambda gate:(g[gate]-v.off)%v.n
        def out(gate,w,cond):
            h=at(gate); t=v.hook[h]
            if t is not None and cond(s.tok[t]) and s.room(w): v.hook[h]=None; s.enter(t,w); return t
        def come(gate,w):
            h=at(gate)
            if v.hook[h] is None and w.q and w.q[0][1]<=s.now+1e-6: t=s.leave(w); v.hook[h]=t; s.tok[t]['at']=name; s.tok[t]['dest']=None if s.tok[t].get('dest')=='great' else s.tok[t].get('dest'); s.tok[t]['mv']=s.now; s.tok[t]['onwheel']=s.now if 'onwheel' not in s.tok[t] else s.tok[t]['onwheel']
        W_=s.W
        if name=='great':
            for p in range(1,5): out('G.p%d'%p,W_['fan.%d'%p],lambda k,p=p:k.get('dest')=='P%d.14'%p)
            out('G.dn',W_['swap.down'],lambda k:k['let'] in 'CD'); come('G.rise',W_['rise.great']); come('G.up',W_['swap.up'])
        else:
            out('S.up',W_['swap.up'],lambda k:k.get('dest')=='great');
            if s.halt['skip']<=0: out('S.skip',W_['skip'],lambda k:k.get('dest')=='hat')
            if s.halt['drop']<=0 and not s.full('floor') and W_['drop'].last+W_['drop'].gap*4<s.now: out('S.drop',W_['drop'],lambda k:k.get('dest')=='F.drop')
            come('S.rise',W_['rise.small']); come('S.dn',W_['swap.down'])
    def pointsman(s):
        s.at(s.now+8*B,s.pointsman)
        if s.halt['points']>0: return
        G=[t for t in s.wh['great'].hook if t]; S_=[t for t in s.wh['small'].hook if t]; n=len(G)+len(S_)
        for p in (2,1,0,3):
            w=s.W['fan.%d'%(p+1)]; have=len(w.q)+sum(s.tok[t].get('dest')=='P%d.14'%(p+1) for t in G)
            while have<(3 if p<3 else 2):
                pref=('AX','AX','ABX','BX')[p]; l=[t for t in G if not s.tok[t].get('dest') and s.tok[t]['let'] in pref]
                if n<=s.keep: l=[t for t in l if s.now-s.tok[t]['hung']>s.age]
                if p==3: l=[t for t in l if s.tok[t]['let']=='B'] or [t for t in l if s.now-s.tok[t]['hung']>2400]
                l=[t for t in G if not s.tok[t].get('dest') and s.tok[t]['let'] in 'ABX' and s.now-s.tok[t]['hung']>4500] or l
                if not l: break
                t=min(l,key=lambda t:s.tok[t]['hung']); s.tok[t]['dest']='P%d.14'%(p+1); have+=1; n-=1
        fl=s.on('floor')+len(s.W['drop'].q)+sum(s.tok[t].get('dest')=='F.drop' for t in S_)
        for t in sorted(S_,key=lambda t:s.tok[t]['hung']):
            k=s.tok[t]
            if k.get('dest') in ('P1.14',): continue
            if k['let']=='D': k['dest']='hat'
            elif k['let']=='C' and not k.get('dest'):
                if fl<24: k['dest']='F.drop'; fl+=1
                elif s.now-k['hung']>2000: k['dest']='hat'; s.done['up the skip, because the floor was full']+=1
            elif k['let'] in 'ABX' and not k.get('dest') and len(G)+len(s.W['swap.up'].q)+len(s.W['rise.great'].q)<43: k['dest']='great'; G.append(0)
    def topier(s,w):
        p=int(w.b[1])-1
        if s.pier[p][0] is None and w.q and w.q[0][1]<=s.now+1e-6 and s.shut.get(w.b,0)<=s.now: t=s.leave(w); s.pier[p][0]=t; s.tok[t]['at']='pier'; s.tok[t]['mv']=s.now
    # -------------------------------------------------------------- the stroke
    def beat32(s,n):
        s.at((n+1)*32*B,s.beat32,n+1)
        for r in (4,3,2,1):
            v=s.rows[r]; ids=s.rowid[r]; p=s.pier[r-1]
            due=n>=s.rownext[r]
            if not due: continue
            if s.halt['row%d'%r]>0 or s.halt['brake']>0 or any(s.halt[i]>0 for i in ids) or s.rowend[r]>s.now+1e-6: s.rownext[r]=n+1; s.late+=1; s.why[('row',r,'not done' if s.rowend[r]>s.now+1e-6 else 'stopped')]+=1; continue
            last=v[-1]; end=s.W[{1:'lane.w',2:'up.w',3:'last.fall',4:'row4.on'}[r]]
            if last is not None and not s.room(end): s.rownext[r]=n+1; s.late+=1; s.why[('row',r,'no room behind it')]+=1; continue
            quick=n%4!=0; per=8 if r==4 else 4; s.rownext[r]=n+per-n%per; s.moves+=1; s.step_+=not quick
            if last is not None:
                if r<3: s.empty(last,'through the teeth')
                end.owed+=1; s.at(s.now+(14 if r<3 else 22)*B,s.put,last,end)
            v[1:]=v[:-1]; v[0]=p[3]; p[1:]=p[:-1]; p[0]=None
            for q in p:
                if q is not None: s.tok[q]['mv']=s.now
            s.shut['P%d.14'%r]=s.now+24*B; s.at(s.now+24*B,s.topier,s.W['fan.%d'%r])
            if v[0] is not None and s.tok[v[0]]['hung']>0: s.T['hangs until the first cut'].append((s.now-s.tok[v[0]]['hung'])/60)
            most=0
            for j,t in enumerate(v):
                if t is None: continue
                k=s.tok[t]; k['mv']=s.now; k['at']=ids[j]; m=s.S[ids[j]]['make']; sec=s.secs(ids[j]); sec=min(sec,(s.rownext[r]-n)*32*B-24*B-1) if quick and (s.rownext[r]-n)>1 else sec; s.jobs[ids[j]]+=1; s.busy[ids[j]]+=sec; most=max(most,sec)
                if m=='undoer' and k['let']!='X' or m=='undoer' and s.r.random()<.7: s.at(s.now+(24+50)*B,s.arms)
                if m=='header' and k['soul']: s.at(s.now+64*B,s.off,ids[j],r)
            s.rowend[r]=s.now+24*B+most
        for r,v in s.road.items():
            fast=s.fastbeats==96 and any(t and s.tok[t].get('order') for t in v+[s.seat[r]])
            if not (n%4==0 or fast) or s.now-s.rlast[r]<95.5*B: continue
            sts=[x[2] for x in h_geo.ROADS[r][1]]
            if s.halt['road%d'%r]>0 or s.halt['brake']>0 or any(s.halt[i]>0 for i in sts) or s.roadend[r]>s.now+1e-6: s.late+=1; s.why[('road',r,'not done' if s.roadend[r]>s.now+1e-6 else 'stopped')]+=1; continue
            last=v[-1]; end,node={1:('ring0.42','Q.34'),5:('ring0.50','Q.42'),6:('ring0.58','Q.50'),7:('ring0.68','Q.58'),2:('riser.7',None),3:('riser.14',None),4:('riser.21',None)}[r]; w=s.W[end]
            if last is not None and not s.room(w): s.late+=1; s.why[('road',r,'no room behind it')]+=1; continue
            s.rlast[r]=s.now; s.moves+=1
            if last is not None:
                k=s.tok[last]; k['dest']=None; k['to']=None; x=T3[k['kind']]; k['end']=list(x[4])+(['graver:once'] if k['order'] and not x[1] else [])+(['pickup'] if x[1] or k['order'] or not x[4] else []); w.owed+=1; s.at(s.now+22*B,s.put,last,w)
                if node: s.shut[node]=s.now+24*B
            sw=s.W['to.seat.%d'%r]; first=None
            if sw.q and sw.q[0][1]<=s.now+1e-6:
                first=s.leave(sw); s.seat[r]=None
                if s.edge[r]==first: s.edge[r]=None
                if r in(2,3,4): s.shut[{2:'B74',3:'B66',4:'B58'}[r]]=s.now+24*B
            v[1:]=v[:-1]; v[0]=first; most=0
            if first and s.tok[first].get('order'): s.T['ordered: from the scales to the first box'].append((s.now-s.tok[first]['born'])/60)
            for j,t in enumerate(v):
                if t is None: continue
                k=s.tok[t]; k['mv']=s.now; k['at']=sts[j]; op=T3[k['kind']][3][j]
                if h_geo.ROADS[r][1][j][1]==-21 and not k['head']:
                    k['head']=True; h=[(y,z) for y in s.ring['river'] for z in y.q if 'exam' in s.tok[z[0]]['f'] or True]
                    if h and s.on('river')>36: y,z=s.r.choice(h); s.done['heads taken off the river by the roads']+=1; s.drophead(y,z)
                    else: s.done['a head out of the Store, because the river was low']+=1
                if op=='-': continue
                sec=OPT[s.S[sts[j]]['make']][op]*s.r.uniform(.97,1.05); s.jobs[sts[j]]+=1; s.busy[sts[j]]+=sec; most=max(most,sec)
            s.roadend[r]=s.now+24*B+most
    def drophead(s,y,z):
        first=y.q[0] is z
        if first: t=s.leave(y)
        else: y.q.remove(z); t=z[0]
        s.tok.pop(t,None)
    def arms(s):
        for _ in range(2):
            if s.r.random()<.62: s.done['arms over the hall']+=1; s.at(s.now+s.W['hands'].T,s.arm)
            else: s.done['limbs to the crop']+=1
        s.done['limbs to the crop']+=2
    def arm(s): s.stock['arms']=min(30,s.stock['arms']+1)
    def off(s,i,r):
        w=s.W['up.'+i]
        if not s.room(w): s.waits(w,s.off,i,r); return
        s.enter(s.new(k='H',car='cups',rounds=0,f=set(),x=[s.r.random() for _ in range(6)],row=r),w); s.done['heads off']+=1
    # -------------------------------------------------------------- the stations that stand off the stroke
    def check(s,i):
        S=s.S.get(i)
        if S is None or S['run'] or s.halt[i]>0: return
        f=getattr(s,'do_'+S['make'],None)
        if f: f(i,S)
    def do_weigh(s,i,S):
        for q in list(s.fetch):
            if q[0]==i:
                o=s.W['slot.'+i[-1]]
                if s.need(i,o): s.fetch.remove(q); t=s.new(k='S',car='other',to='porter',order=q[1]); s.begin(i,s.secs(i),s.put,t,o)
                return
    def do_porter(s,i,S):
        for w in s.doors(i):
            o=next(x for x in s.out[i] if x.kind=='Plate')
            if s.need(i,o): t=s.leave(w); s.tok[t]['to']=None; s.begin(i,s.secs(i),s.put,t,o)
            return
    do_magpie=do_rattle=do_locks=do_porter
    def do_receive(s,i,S):
        for w in s.doors(i):
            if s.need(i,s.W['receive.hang']): t=s.leave(w); s.begin(i,s.secs(i),s.put,t,s.W['receive.hang'])
            return
    def do_hang(s,i,S):
        for w in s.doors(i):
            t=w.q[0][0]; k=s.tok[t]
            if k['k']=='F' and len(S['keep'])<(24 if i=='hang.a' else 16): s.leave(w); s.unsend(k); k['mv']=s.now; S['keep'].append(t); k['at']=i
        o=s.W[{'hang.a':'out.hang.a','hang.c':'out.hang.c','hang.b':'hang.b.home'}[i]]
        for w in s.doors(i):
            t=w.q[0][0]; k=s.tok[t]
            if i=='hang.b':
                if k['k']=='P' and len(S['keep'])<8:
                    s.leave(w); s.T['hangs: W'].append((s.now-k['hung'])/60); s.done['let down, whole']+=1; k.clear(); k.update(k='F',car='frame',to=None,mv=s.now,born=s.now,at=i); S['keep'].append(t); s.begin(i,s.secs(i),lambda:None); return
                continue
            if k['k'] in('S','X0') and S['keep']:
                if s.full('ring7'): s.at(s.now+12,s.check,i); return
                if s.need(i,o):
                    s.leave(w); f=S['keep'].popleft(); q=k.get('order'); soul=k['k']=='S'
                    s.tok[f].clear(); s.tok[f].update(k='P',car='frame',to=None,soul=soul,hung=s.now,born=k['born'],mv=s.now,done=0 if soul else 3,let=None if soul else ('X' if s.r.random()<.9 else 'C'),order=q,sq=bool(q) or not soul,at=i); s.done['hung up']+=1; s.done['hung up, somebody']+=soul
                    if q: s.tok[f].update(let='M',kind=q,road=T3[q][0])
                    s.tok.pop(t); s.begin(i,s.secs(i),s.put,f,o)
                return
        if i=='hang.b' and S['keep'] and s.need(i,o): s.put(S['keep'].popleft(),o); s.at(s.now+2,s.check,i)
        elif len(S['keep'])>15 and i=='hang.c' and s.need(i,o): s.put(S['keep'].popleft(),o); s.at(s.now+2,s.check,i)
    def side(s): pass
    def serve(s,i,fn):
        for w in s.doors(i):
            t=w.q[0][0]; k=s.tok[t]; o=s.W['out.'+i]
            if s.need(i,o): s.leave(w); s.unsend(k); fn(k); s.begin(i,s.secs(i),s.put,t,o)
            return
    def do_strip(s,i,S): s.serve(i,lambda k:k.update(done=1))
    def do_sorter(s,i,S):
        def f(k):
            k['done']=3
            if k['let']!='M':
                want=(s.now/3600+.15)*24-s.done['said M']; s.done['said M']+=max(0,int(want-8))        # (what a road did not get in a bad hour it does not ask for later)
                if want>0 and s.ms()<6 and s.r.random()<.8:
                    l=[q for q in T3 if T3[q][1]]; q=min(l,key=lambda q:s.want[q]/(T3[q][5]*(1. if T3[q][7] else .5))); s.want[q]+=1; s.done['said M']+=1; k.update(let='M',kind=q,road=T3[q][0])
                else: k['let']=s.r.choices(list(LETTERS),list(LETTERS.values()))[0]
            if k['let'] in 'AB' and s.r.random()<.55: k['done']=2
            s.done['letter '+k['let']]+=1
        s.serve(i,f)
    def ms(s): return sum(1 for k in s.tok.values() if k['k']=='P' and k.get('let')=='M')
    def do_interview(s,i,S): s.serve(i,lambda k:k.update(done=3))
    def do_gills(s,i,S): s.serve(i,lambda k:k.update(gil=True))
    def do_usher(s,i,S):
        if i=='usher.c':
            o=s.W['edge.3']
            for w in sorted(s.doors(i),key=lambda w:w.id!='edge.2'):
                t=w.q[0][0]; k=s.tok[t]
                if w.id=='edge.2':
                    if s.need(i,o): s.leave(w); s.begin(i,6,s.put,t,o)
                    return
                if k.get('again') and s.need(i,o):       # what she was goes over the edge, and she rides on at that same table
                    s.leave(w); s.unsend(k); k['end']=None; k['again']=False; k['dest']='seat.%d'%k['road']; s.done['back over the Edge, and on']+=1; s.begin(i,36,s.put,t,o)
                    return
            return
        nxt=s.W['edge.1' if i=='usher.a' else 'edge.2']; up=s.W['frame.d' if i=='usher.a' else 'frame.e']
        for w in s.doors(i):
            if w.id.startswith('cradle') and S.get('cr') is None: t=s.leave(w); S['cr']=t; S['crc']=S.get('crc',1)-1; s.tok[t].update(dest=None,mv=s.now,at=i)
        if S.get('ready') is not None:                                              # a table that is done waits until the place before its first box is free
            t=S['ready']; r=s.tok[t]['road']
            if s.seat[r] is None and s.need(i,nxt): s.seat[r]=t; S['ready']=None; s.put(t,nxt)
            else: s.at(s.now+4*B,s.check,i); return
        for w in s.doors(i):
            if w.id.startswith('cradle'): continue
            t=w.q[0][0]; k=s.tok[t]
            if k['k']=='T' or i=='usher.a' and k['k']=='P' and s.S['usher.b'].get('cr') is not None and not s.S['usher.b']['run'] and s.S['usher.b'].get('ready') is None and not s.W['edge.1'].q and not s.W['edge.1'].owed and s.halt['usher.b']<=0:
                if s.need(i,nxt): s.leave(w); s.begin(i,6,s.put,t,nxt)
                return
            if k['k']=='P' and S.get('cr') is not None and s.need(i,up):
                s.leave(w); c=S.pop('cr'); s.done['took a seat on the Edge']+=1
                if k.get('order'): s.T['ordered: from the scales to the table'].append((s.now-k['born'])/60)
                s.tok[c].clear(); s.tok[c].update(k='T',car='cradle',to=None,kind=k['kind'],road=k['road'],order=k.get('order'),soul=T3[k['kind']][1],times=1,head=True,dest='seat.%d'%k['road'],born=k['born'],begun=s.now,mv=s.now,at=i); s.edge[k['road']]=c
                k.clear(); k.update(k='F',car='frame',to=None,mv=s.now,born=s.now,at=i)
                def end(c=c,t=t): S['ready']=c; s.put(t,up)
                s.begin(i,s.secs(i),end); return
            return
    def do_crossing(s,i,S):
        if i!='crossing.d': return
        for w in s.doors(i):
            t=w.q[0][0]; k=s.tok[t]; o=s.W['out.'+i]
            if s.need(i,o):
                s.leave(w); s.unsend(k); k.clear(); k.update(k='E',car='cradle',to=None,mv=s.now,born=s.now,at=i); b=s.W['back.heads']
                if s.room(b): s.enter(s.new(k='H',car='cups',rounds=1,f={'headline','exam','wipe'},x=[1]*6),b)
                s.done['told back out of brass']+=1; s.begin(i,OPT['crossing']['home'],s.put,t,o)
            return
    def do_floor0(s,i,S):
        for w in s.doors(i):
            t=w.q[0][0]; k=s.tok[t]; o=s.W['out.'+i]
            if s.need(i,o):
                s.leave(w); s.unsend(k); op=k['end'].pop(0).split(':')[1]; sec=OPT[s.S[i]['make']][op]*s.r.uniform(.97,1.1)
                if not k['end']: s.finished(k); k.clear(); k.update(k='E',car='cradle',to=None,mv=s.now,born=s.now,at=i)
                s.begin(i,sec,s.put,t,o)
            return
    do_proof=do_round=do_graver=do_floor0
    def finished(s,k):
        x=T3[k['kind']]; s.made[k['kind']]+=x[6]; s.done['made']+=x[6]; s.done['made, awake']+=x[1]
        if k.get('order'): s.T['ordered: from the scales to the lamp'].append((s.now-k['born'])/60); s.T['ordered, road %d: from the table to the lamp'%k['road']].append((s.now-k['begun'])/60)
    def do_pickup(s,i,S):
        o=s.W['out.pickup']
        for w in s.doors(i):
            t=w.q[0][0]; k=s.tok[t]
            if s.need(i,o):
                s.leave(w); s.unsend(k)
                if k['k']=='T':
                    s.finished(k)
                    if not k['order'] and k['soul']: s.window.append((k['kind'],k['times']))
                s.give(k,i); s.begin(i,s.r.uniform(10,18),s.put,t,o)
            return
        if S['keep'] and (s.back or s.on('ring0')<22) and s.need(i,o): t=S['keep'].popleft(); s.give(s.tok[t],i); s.put(t,o)
        elif S['keep']: s.at(s.now+30,s.check,i)
    def give(s,k,i):        # an empty table leaves; or, after four o'clock, one with somebody who has not been sold
        k.clear(); k.update(k='E',car='cradle',to=None,mv=s.now,born=s.now,at=i)
        if s.back:
            q,n=s.back.popleft(); brass=q in('hindsight','sidearm','longeye','lantern','lodestar','valuer')
            if brass: k.update(k='T',kind=q,road=T3[q][0],soul=1,times=n+1,order=None,head=True,end=['crossing:home'],begun=s.now)
            else: k.update(k='T',kind=q,road=T3[q][0],soul=1,times=n+1,order=None,head=True,end=['usher:again'],again=True,begun=s.now)
    def four(s):            # four o'clock, once a day: what has not been sold goes back; whoever has been made three times goes by the slot
        s.at(s.now+2400,s.four); l,s.window=s.window,[]
        for q,n in l:
            if s.r.random()<.45: s.done['sold out of the window']+=1
            elif n>=3 or len(s.back)>=24: s.done['by the slot, after the third time']+=1
            else: s.back.append((q,n))
        s.check('pickup')
    def do_press(s,i,S):
        for w in s.doors(i):
            t=w.q[0][0]; o=s.W['out.'+i]
            if s.need(i,o): s.leave(w); s.unsend(s.tok[t]); s.empty(t,'pressed on the floor'); s.begin(i,s.secs(i),s.put,t,o)
            return
    do_tower=do_cuber=do_mangle=do_book=do_press
    def empty(s,t,how):
        k=s.tok[t]
        if k['k']=='P' and k['hung']>0: s.T['hangs: '+('A, B and trunks' if k['let'] in 'ABX' else k['let'])].append((s.now-k['hung'])/60)
        s.done[how]+=1; k.clear(); k.update(k='F',car='frame',to=None,mv=s.now,born=s.now)
    def do_furnace(s,i,S):
        o=s.W.get('out.'+i)
        if o is None: return
        for w in s.doors(i):
            t=w.q[0][0]
            if s.need(i,o): s.leave(w); s.empty(t,'by the door of the fire'); s.begin(i,s.secs(i),s.put,t,o)
            return
    def do_two(s,i,S):
        o=s.W['last.steps']
        for w in s.doors(i):
            t=w.q[0][0]
            if s.need(i,o): s.leave(w); s.begin(i,s.secs(i) if s.tok[t]['k']=='P' and s.r.random()<.4 else 3,s.put,t,o)
            return
    def do_hat(s,i,S):
        o=s.W['hat.home']
        for w in s.doors(i):
            t=w.q[0][0]
            if s.need(i,o): s.leave(w); s.empty(t,'up the skip and down the throat'); s.begin(i,s.secs(i),s.put,t,o)
            return
    def do_heads(s,i,S):
        for w in s.doors(i):
            t=w.q[0][0]; k=s.tok[t]
            if i=='graft.b': s.leave(w); s.tok.pop(t); s.done['heads that are wanted elsewhere']+=1; s.begin(i,s.secs(i),lambda:None); return
            o=s.W['out.'+i]
            if s.need(i,o): s.leave(w); k['f'].add(s.S[i]['make']); s.begin(i,s.secs(i),s.put,t,o)
            return
    do_headline=do_exam=do_wipe=do_quiet=do_copyist=do_graft=do_heads
    def do_old(s,i,S):
        for w in s.doors(i):
            if w.id=='slot': t=s.leave(w); s.tok.pop(t); s.done['heads by the slot']+=1
    # -------------------------------------------------------------- somebody stops something, every ten minutes
    def stop(s):
        s.at(s.now+s.often,s.stop)
        if s.now>s.END-(12600 if s.big else 3600): return
        for _ in range(s.r.choice((1,1,2,3))):
            x=s.r.random()
            if x<.60: c=s.r.choice([i for i in s.S if s.S[i]['make'] not in('control','stand','tally')])
            elif x<.72: c='row%d'%s.r.randint(1,4)
            elif x<.84: c='road%d'%s.r.randint(1,7)
            elif x<.92: c=s.r.choice(('skip','drop','points'))
            else: c='brake'
            s.halt[c]+=1; s.at(s.now+((s.r.uniform(60,900) if c!='brake' else s.r.uniform(60,300)) if not s.big else s.r.uniform(1800,7200)),s.free,c); s.done['stopped by hand']+=1
    def free(s,c):
        s.halt[c]-=1
        if c in s.S: s.check(c)
    def sample(s):
        s.at(s.now+60,s.sample); K=collections.Counter()
        for t,k in s.tok.items():
            q=k['k']
            if q=='P': K['hang there']+=1; K['of them somebody']+=k['soul']
            else: K[{'F':'empty frames','H':'heads on the river','T':'cradles with something on them','E':'empty cradles','S':'stand in the slot','X0':'trunks on the belt'}[q]]+=1
            d=s.now-k['mv']
            if q in 'PFTH' and not (q=='F' and k.get('at') in('hang.a','hang.b','hang.c')) and d>s.worst[0] and k.get('at') not in('great','small'): s.worst=(round(d),q,k.get('let') or k.get('kind'),k.get('at'),round(s.now/60),dict(+s.halt))
        K['.. on the wheels']=sum(x is not None for v in s.wh.values() for x in v.hook); K['.. waiting before the left wall']=sum(x is not None for p in s.pier for x in p); K['.. in the four rows']=sum(x is not None for v in s.rows.values() for x in v); K['.. ring of -7']=s.on('ring7'); K['.. under the square']=s.on('square'); K['.. on the floor']=s.on('floor'); K['ring on 0']=s.on('ring0'); K['river']=s.on('river'); K['boxes of the roads with a table in them']=sum(x is not None for v in s.road.values() for x in v); K['in the window']=len(s.window)+len(s.back)
        for q in K: s.occ[q].append(K[q])
    def run(s):
        while s.ev and s.ev[0][0]<=s.END: t,_,f,a=heapq.heappop(s.ev); s.now=t; f(*a)
        s.now=s.END; s.hrs=s.END/3600
        # who has not moved for a long time at the end, an hour after the last hand was off everything
        s.stuck=[(round(s.now-k['mv']),k['k'],k.get('let') or k.get('kind'),k.get('at')) for k in s.tok.values() if s.now-k['mv']>1500 and k['k'] in 'PTHSX' and not (k['k']=='P' and k.get('at') in('great','small'))]
        return s
