# out of h_table.json: great/ways.txt, in the house's own room (x = 92 - a, y, z = b), and a look at what numbers.rs has to say by itself
import json,math,collections
S='/tmp/claude-0/s/988394540130/scratchpad'; T=json.load(open(S+'/metro/design/h_table.json')); O=S+'/copy/house/rust/crates/bloom_core/src/civ/own/great/'
def f(x): 
    s=f'{x:.2f}'.rstrip('0').rstrip('.'); return '0' if s in('-0','') else s
def p(q): return f'{f(92-q[0])},{f(q[2])},{f(q[1])}'
A,B=({w['id']:w for w in T[n]['ways']} for n in('Meridian','Kurogane'))
out=[]; same=0
for i,w in A.items():
    a=[p(q) for q in w['points']]; b=[p(q) for q in B[i]['points']]
    if a==b: same+=1; out.append('both '+i+' '+' '.join(a))
    else: out+= ['meridian '+i+' '+' '.join(a),'kurogane '+i+' '+' '.join(b)]
open(O+'ways.txt','w').write('\n'.join(out)+'\n')
print(len(A),'ways,',same,'the same in both;',sum(map(len,out))+len(out),'bytes')
if __name__=='__main__':
    # stations: how do the two houses differ
    a,b=({m['id']:m for m in T[n]['stations']} for n in('Meridian','Kurogane'))
    IN={-42:0,-49:0,-35:2,-28:4,-21:6,-14:8,-7:8,0:8,7:8,14:8}
    odd=[]
    for i,m in a.items():
        k=b[i]; inset=IN.get(m['f'],8 if m['f']>0 else 0)
        d=(round(k['a']-m['a'],2),round(k['b']-m['b'],2),k['f']-m['f'])
        exp={'L':(inset,0,0),'R':(-inset,0,0)}.get(m['side'],(0,0,0))
        if any(abs(x-y)>.01 for x,y in zip(d,exp)): odd.append((i,m['side'],m['f'],(m['a'],m['b']),(k['a'],k['b']),k['f']))
    print('stations',len(a),'; not simply inset:'); [print('  ',x) for x in odd]
    print(collections.Counter((m['look'],m['side']) for m in a.values()))
    # those that are not in a wall
    print([ (i,m['f'],m['a'],m['b'],m['look'],m['size']) for i,m in a.items() if m['side'] not in 'LR'])
