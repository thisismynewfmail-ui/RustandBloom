# the tables of the text: stations, joints, ways; and the whole table as a file for whoever types it
import h_geo,collections,json,math,sys
M=h_geo.build(False); K=h_geo.build(True)
def nm(n):
    if n=='r:slot': return 'cup@old'
    if n.startswith('r:>'): return 'cup@'+n[3:]
    if n.startswith('r:'): return n[2:-1]+'@cup'
    return n
g=lambda x:f'{x:.2f}'.rstrip('0').rstrip('.').replace('-0.','-.').replace('0.','.',1) if abs(x)<1 and x!=0 else f'{x:.2f}'.rstrip('0').rstrip('.')
def wrap(head,items,width,sep=' · '):
    L=[]; cur=head
    for i,x in enumerate(items):
        add=(sep if cur and not cur.endswith(' ') else '')+x
        if len(cur)+len(add)>width: L.append(cur); cur='  '+x
        else: cur+=add
    L.append(cur); return L
def stations(width=230):
    S=collections.defaultdict(list); names={62:'+62 (Kurogane +44)',7:'+7 (Kurogane 0)'}
    for m in M.M: S[m['f']].append(m)
    L=[]
    for f in sorted(S,reverse=True):
        for side,t in (('L','left'),('R','right'),('-','hall, street')):
            v=sorted((m for m in S[f] if m['side']==side),key=lambda m:(m['b'] if side!='-' else 0))
            if not v: continue
            it=[]
            for m in v:
                n=K.ID[m['id']]; o=side=='-' or m['make']=='tower'
                a=g(m['a'])+('|'+g(n['a']) if n['a']!=m['a'] and o else ''); b=g(m['b'])+('|'+g(n['b']) if n['b']!=m['b'] else '')
                it.append(f"`{m['id']}` {a}, {b}"+(f" {m['look']}" if o else ''))
            L+=wrap(f"**{names.get(f,f'{f:+d}' if f else '0')} {t}:** ",it,width)
    return L
XY=lambda p:f'({g(p[0])},{g(p[1])})'
two=lambda w,v=None:g(w['m'])+(f"|{g(K.WID[w['id']]['m'])}" if K.WID[w['id']]['m']!=w['m'] else '')
def lab(w):
    a,b=h_geo.number(w); f=lambda x:nm(x) if x in M.N or x.startswith('r:') else x; return f(a),f(b)
def ways(width=230):
    L=[]; done=set(); shown=set(); W=M.W; WID=M.WID
    def chain(head,first,ids,coord=True):
        n=WID[ids[0]]['a']; it=[nm(n)+(' '+XY(M.N[n]) if coord and n in M.N else '')]; shown.add(n)
        for i in ids:
            w=WID[i]; b=w['b']; done.add(i); it.append(f"-{two(w)}- "+nm(b)+(' '+XY(M.N[b]) if coord and b in M.N and b not in shown else '')); shown.add(b)
        return wrap(head,it,width,' ')
    def ring(name,start):
        v={w['a']:w for w in W if w['ring']==name}; ids=[]; n=start
        while v: w=v.pop(n); ids.append(w['id']); n=w['b']
        return ids
    tot=lambda ids:round(sum(WID[i]['m'] for i in ids)); ktot=lambda ids:round(sum(K.WID[i]['m'] for i in ids))
    for name,start,t,y in (('ring7','R7.a','`ring7.*`, frames, .5 m/s, y -.95, storey -7','') ,('square','R7.square','`square.1` to `.4`, frames, .5 m/s, y -.95, storey -7',''),('great','G.rise','`great.*`, frames, .485 m/s, y 20.05, 48 hooks, storey 14',''),('small','S.rise','`small.*`, frames, .487 m/s, y 15.5, 36 hooks, storey 7',''),('floor','F.drop','`floor.*`, frames, .5 m/s, y -42.95, storey -49',''),('ring0','Q.over','`ring0.*`, tables (and frames from Q.hang to Q.over), .8 m/s, y 6.05, storey 0',''),('river','r:broker>','`river.*`, cups, .41 m/s, 2 m over each floor, storey by the station','')):
        ids=ring(name,start); a,b=tot(ids),ktot(ids); L+=chain(f"**Rail {t}** ({a}{'|%d'%b if a!=b else ''} m round): ".replace('Rail `river','Cups `river'),start,ids,coord=name!='river')
    it=[]
    for w in W:                                                        # sidings
        if w['id'].startswith('in.') and 'out.'+w['id'][3:] in WID and w['id'] not in done and not w['stroke']:
            i=w['id'][3:]; o=WID['out.'+i]
            if w['kind'] not in('Rail','Cups') or w['a'] not in('@'+i,'r:>'+i) or o['b'] not in(i+'@','r:'+i+'>'): continue        # (the irregular ones are written out below)
            done|={w['id'],o['id']}; it.append((w['kind'],w['car'],w['v'],f"{i} {two(w)}, {two(o)}"+(f" (cap {w['cap']}, {o['cap']})" if w['cap'] and w['kind']!='Cups' else '')))
    for kd,car,v,t in (('Rail','frame',.5,'**Rail, sidings, frames, .5 m/s** (`in.S` from @S into S, `out.S` from S.0 to S@; metres in, out): '),('Rail','cradle',.6,'**the same, cradles, .6 m/s**: '),('Cups','cups',.4,'**Cups, spurs, .4 m/s, cap 3** (`in.S` from cup@S, `out.S` to S@cup): ')):
        L+=wrap(t,[x[3] for x in it if (x[0],x[1])==(kd,car)],width)
    # piers, rows, roads
    done|={f'pier{k}.{u}' for k in (1,2,3,4) for u in (14,7,0)}
    L.append('**Drop, on the stroke, frames, cap 1: piers** `pierK.14 .7 .0`, K 1 to 4: PK.14 -7- PK.7 -7- PK.0 -7- PK.-7, at a 27.2 and b 26.9, 34, 42, 50, y 20.05, 13.05, 6.05, -.95 (3 m/s; storeys 14 to -7)')
    it=[]
    for r in (1,2,3,4):
        ids=[f'row{r}.in']+[w['id'] for w in W if w['id'].startswith(f'row{r}.') and w['id'] not in(f'row{r}.in','row4.on')]; ids=ids[:1]+sorted(ids[1:],key=lambda i:int(i.split('.')[1])); it.append(' '.join(chain(f'`row{r}`: ','',ids)))
    L+=wrap('**Drop, rows** (`rowR.in`, then `rowR.14 .21 ..`, called after the storey it leaves; 1.2 m/s): ',it,width)
    it=[]
    for r in range(1,8):
        s0=h_geo.ROADS[r][1][0][2]; e=f'road{r}.end'; ids=['in.'+s0]+sorted([w['id'] for w in W if w['id'].startswith(f'road{r}.') and w['id']!=e],key=lambda i:-int(i.split('.')[1]))+[e]; it.append(' '.join(chain(f'`road{r}`: ','',ids)))
    L+=wrap('**Drop, roads, cradles, cap 1** (`in.` the first box, then `roadR.42 .35 ..` after the storey it leaves, last `roadR.end`; 1.2 m/s, `.end` of 2, 3, 4 a Rail at 1 m/s): ',it,width)
    # all the others
    order=['Rail','Drop','Lift','Cups','Plate','Belt','Chute','Line','Wire','Pipe']; kind=lambda w:'Lift' if w['kind']=='Pour' else w['kind']; H=collections.OrderedDict((k,[]) for k in order)
    for w in W:
        if w['id'] not in done: H[kind(w)].append(w)
    for k,v in H.items():
        if not v: continue
        v0=collections.Counter(w['v'] for w in v).most_common(1)[0][0]; it=[]
        for w in v:
            a,b=lab(w); x=[]
            if w['v']!=v0: x.append('v '+g(w['v']))
            if k in('Rail','Lift') and w['car'] in('cradle','both'): x.append(w['car'])
            if w['stroke']: x.append('stroke')
            if w['cap']: x.append('cap %d'%w['cap'])
            it.append(f"{w['id']} {a}>{b} {two(w)} f{w['f']}"+(f" ({', '.join(x)})" if x else ''))
        L+=wrap(f"**{k}, the others, {g(v0)} m/s** ({len(v)}, {round(sum(w['m'] for w in v))} m): ",it,width)
    left=[n for w in W for n in (w['a'],w['b']) if n in M.N and not n.startswith('r:') and n not in shown]; left=list(dict.fromkeys(left))
    L+=wrap('**Joints not named with their place above** (a, b, y): ',[f'{nm(n)} {g(M.N[n][0])},{g(M.N[n][1])},{g(M.N[n][2])}' for n in left],width)
    far=[]
    for n,p in M.N.items():
        if n.startswith('r:') or n not in {e for w in W for e in (w['a'],w['b'])}: continue
        q=K.N[n]; s=1 if p[0]<46 else -1; ok=math.dist(p,q)<.06 or any(abs(q[0]-(p[0]+s*K.I(x)))<.06 for x in (0,-7,-14,-21,-28,-35)) and abs(q[1]-p[1])<.06 and abs(q[2]-p[2])<.06
        if not ok: far.append(f'{nm(n)} {g(q[0])},{g(q[1])},{g(q[2])}')
    L+=wrap('**In Kurogane** a joint moves inwards by the inset of its storey; otherwise only these: ',far,width)
    return L
def dump():
    out={}
    for h in (M,K):
        out[h.name]=dict(stations=[{k:m[k] for k in('id','make','f','a','b','look','size','box','gin','gout','side','col','road','bay')} for m in h.M],joints={nm(n):p for n,p in h.N.items()},ways=[dict(id=w['id'],kind='Lift' if w['kind']=='Pour' else w['kind'],a=nm(h_geo.number(w)[0]) if h_geo.number(w)[0] in h.N else h_geo.number(w)[0],b=nm(h_geo.number(w)[1]) if h_geo.number(w)[1] in h.N else h_geo.number(w)[1],m=w['m'],v=w['v'],cap=w['cap'],floor=w['f'],ring=w['ring'],stroke=w['stroke'],car=w['car'],points=w['p']) for w in h.W],solids=[dict(id=s['id'],box=s['box'],soft=s['soft']) for s in h.S],riders=h.R,gates={k:list(v) for k,v in h.GATE.items()},openings=h.OP)
    json.dump(out,open('h_table.json','w'),separators=(',',':'))
if __name__=='__main__':
    W=int(sys.argv[1]) if len(sys.argv)>1 else 230
    s=stations(W); print('\n'.join(s)); print('----',len(s)); w=ways(W); print('\n'.join(w)); print('----',len(w),max(map(len,w))); dump()
