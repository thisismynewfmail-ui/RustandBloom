# puts the text together: the parts written by hand, the drawings, the lists and the numbers of the trials
import re,sys,io,contextlib
import h_draw,h_table,h_map
T='text/'; R=lambda n:open(T+n).read().rstrip('\n').split('\n')
def numbers():
    s=open('prove_full.txt').read(); B=re.split(r'\n(?======)',s); res={}
    for b in B[1:]:
        k='K' if 'Kurogane' in b.split('\n')[0] else 'M'; t='long' if 'held for long' in b else 'stop' if 'with hands' in b.split('\n')[0] else 'free'
        d={}; m=re.search(r'an hour: (.*)',b); 
        for a,v in re.findall(r"([a-z][^\d]*?) (\d+\.\d)(?:, |$)",m.group(1)): d[a]=float(v)
        o={a.strip():(float(x),int(y)) for a,x,y in re.findall(r'^\s+([^\n]+?)\s+mean\s+([\d.]+) most\s+(\d+)',b,re.M)}
        q={a.strip():(float(x),float(y),float(z)) for a,x,y,z in re.findall(r'^\s+([^\n]+?)\s+n\s+\d+\s+half\s+([\d.]+)\s+nine in ten\s+([\d.]+)\s+longest\s+([\d.]+)',b,re.M)}
        left=re.search(r'left standing at the end: (.*?) (\d+) of (\d+)',b); runs=re.search(r'(\d+) runs of ([\d.]+) h',b); res[(k,t)]=(d,o,q,(left.group(1),int(left.group(2)),int(left.group(3))),(int(runs.group(1)),float(runs.group(2))))
    return res
def fill(L):
    r=numbers(); M,K=r[('M','free')],r[('K','free')]; f=lambda i,k:(M[i][k],K[i][k]); av=lambda i,k:(M[i][k]+K[i][k])/2; g=lambda x:f'{x:.0f}'
    h=lambda k:(M[0].get(k,0)+K[0].get(k,0))/2; occ=lambda k:(M[1][k][0]+K[1][k][0])/2; mx=lambda k:max(M[1][k][1],K[1][k][1])
    tm=lambda k:'; '.join(f'{(M[2][k][i]+K[2][k][i])/2:.0f}' if i<2 else f'{max(M[2][k][i],K[2][k][i]):.0f}' for i in range(3))
    hung=h('hung up'); so=h('hung up, somebody'); D={}
    c=h('letter C'); d=h('letter D'); w=h('letter W'); m=h('letter M'); floor=h('pressed on the floor')
    D['@ABX@']=g(hung-m-d-w-floor); D['@C@']=g(floor); D['@D@']=g(d); D['@W@']=g(w); D['@M@']=g(m)
    D['@CUT@']=tm('hangs until the first cut'); D['@OVER@']=tm('hangs: A, B and trunks'); D['@CT@']=tm('hangs: C'); D['@DT@']=tm('hangs: D'); D['@WT@']=tm('hangs: W')
    D['@TT@']=tm('ordered: from the scales to the table'); D['@TL@']=tm('ordered: from the scales to the lamp'); D['@TT0@']=g((M[2]['ordered: from the scales to the table'][0]+K[2]['ordered: from the scales to the table'][0])/2)
    D['@HUNG@']=g(hung); D['@SOUL@']=g(so); D['@TRUNK@']=g(hung-so); D['@MEAN@']=g(occ('hang there')); D['@MOST@']=g(mx('hang there')); D['@WH@']=g(occ('.. on the wheels')); D['@PI@']=g(occ('.. waiting before the left wall')); D['@RO@']=g(occ('.. in the four rows')); D['@R7@']=g(occ('.. ring of -7')); D['@SQ@']=g(occ('.. under the square')); D['@FL@']=f"{occ('.. on the floor'):.1f}".rstrip('0').rstrip('.')
    D['@MADE@']=g(h('made')); D['@AWAKE@']=g(h('made, awake')); D['@SIDE@']=g(occ('boxes of the roads with a table in them')); D['@HO@']=g(h('heads off')); D['@HR@']=g(occ('river')); D['@EMPTY@']=g(occ('empty frames'))
    for i in range(1,8): k=f'ordered, road {i}: from the table to the lamp'; D[f'@T{i}@']=f'{(M[2][k][0]+K[2][k][0])/2:.0f} ({(M[2][k][1]+K[2][k][1])/2:.0f})'
    a=[r[(k,t)] for t in('free','stop','long') for k in 'MK']; n=lambda t:sum(r[(k,t)][4][0] for k in 'MK'); left={t:sum(r[(k,t)][3][1] for k in 'MK') for t in('free','stop','long')}
    lo=lambda t:max(r[(k,t)][2]['hangs: A, B and trunks'][2] for k in 'MK'); mo=lambda t:max(r[(k,t)][1]['hang there'][1] for k in 'MK')
    hold=[x for x in open('hold.txt' if __import__('os').path.getsize('hold.txt') else 'hold_prev.txt') if x.strip()]; bad=[x for x in hold if 'left standing 0 ' not in x]; hm=max(int(re.search(r'longest (\d+) min',x).group(1)) for x in hold)
    D['@TRIALS@']=(f"{n('free')} runs of eight hours in which nobody touches anything · {n('stop')} runs of eight hours, sixty a house, in which every ten minutes one to three things are stopped by hand for one to fifteen minutes, a station, a row, a road, skip, drop, Pointsman or the brake itself: {left['stop'] or 'nobody'} left standing at the end, nobody ever hung longer than {lo('stop'):.0f} min, never more than {mo('stop')} at once · {n('long')} runs of twelve hours in which every forty minutes something is held for half an hour up to two hours: {left['long'] or 'nobody'} left standing, though in the worst of them somebody hung for {lo('long')/60:.0f} hours · {len(hold)} runs in which one thing is held for two hours: every single station, every row, every road, skip, drop and Pointsman, whole groups (the left wall, all presses, both Aunties, the Edge, all roads, the proving floor) and everything at once: in {'every one' if not bad else str(len(hold)-len(bad))} the house was itself again within four hours, and the longest that anybody hung for it was {hm} min.")
    q=[(M[2]['ordered: from the scales to the lamp'][i]+K[2]['ordered: from the scales to the lamp'][i])/2 for i in (0,1)]; D['@LAMP@']=f'{q[0]:.0f}, nine in ten within {q[1]:.0f}'
    out=[]
    for l in L:
        for a_,b in D.items(): l=l.replace(a_,b)
        out.append(l)
    miss=[x for l in out for x in re.findall(r'@[A-Z0-9]+@',l)]; assert not miss,miss
    return out
def build(width=300):
    L=fill(R('p1.md'))+['']+R('p3.md')
    for s in h_draw.sheets(): L+=s
    L+=R('p3b.md')+h_map.face()+R('p3c.md')+['']+R('p4.md')+h_table.stations(width)+['']+R('p4b.md')+['']+fill(R('p5.md'))+['']+R('p6.md')+h_table.ways(width)+['']+R('p7.md')+['']+R('p8.md')+['']+fill(R('p9.md'))
    h_table.dump(); return L
if __name__=='__main__':
    L=build(int(sys.argv[1]) if len(sys.argv)>1 else 300); out=sys.argv[2] if len(sys.argv)>2 else 'text/all.md'
    open(out,'w').write('\n'.join(L)+'\n'); print(len(L),'lines',sum(map(len,L)),'signs, widest',max(map(len,L)))
