# a quick look at the housings without a compiler: are they as large as they say, does anything hang in the air, does a head fit, do faces fight?
import re,math,sys
import numpy as np
SRC='/home/user/RustandBloom/rust/crates/bloom_core/src/world/goods/heads.rs'
K=32.0
s=open(SRC).read()
DEFS={'head_shelf':(66,70,19),'waking_frame':(71,74,24),'head_cradle':(42,62,28),'head_lamp':(24,114,24),'head_kiosk':(28,82,24),'head_signal':(60,80,14),'head_bell':(21,56,21),'head_till':(32,50,28),'door_niche':(23,27,18),'fortune_box':(28,69,25),'head_heap':(62,30,54)}
SEATS={'head_shelf':[(-20.6,25.2,-.6),(0,25.2,-.6),(20.6,25.2,-.6),(-20.6,48.6,-.6),(0,48.6,-.6),(20.6,48.6,-.6)],'waking_frame':[(-23,34,1),(0,34,1),(23,34,1)],'head_cradle':[(0,35,1.6)],'head_lamp':[(0,90,0)],'head_kiosk':[(0,42.4,.4)],'head_signal':[(0,80,0)],'head_bell':[(0,33.4,0)],'head_till':[(-5.4,32.6,2.6)],'door_niche':[(0,4,0)],'fortune_box':[(0,33,.6)],'head_heap':[]}
def body(name):
    i=s.index('pub fn '+name+'('); j=s.index('{',s.index(')',s.index('->',i) if '->' in s[i:i+80] else i)) if False else s.index('{\n',i)
    d=0
    for k in range(j,len(s)):
        if s[k]=='{': d+=1
        if s[k]=='}':
            d-=1
            if d==0: return s[j+1:k]
def rot(e):
    x,y,z=[math.radians(v) for v in e]
    cx,sx,cy,sy,cz,sz=math.cos(x),math.sin(x),math.cos(y),math.sin(y),math.cos(z),math.sin(z)
    X=np.array([[1,0,0],[0,cx,-sx],[0,sx,cx]]);Y=np.array([[cy,0,sy],[0,1,0],[-sy,0,cy]]);Z=np.array([[cz,-sz,0],[sz,cz,0],[0,0,1]])
    return Y@X@Z
def arc(d):
    # from +y to d
    a=np.array([0,1.0,0]); d=d/np.linalg.norm(d); v=np.cross(a,d); c=a@d
    if c<-0.9999: return np.diag([1,-1,-1]).astype(float)
    k=np.array([[0,-v[2],v[1]],[v[2],0,-v[0]],[-v[1],v[0],0]])
    return np.eye(3)+k+k@k/(1+c)
class B:
    def __init__(q): q.v=[]
    def raw(q,c,size,R,name): q.v.append((np.array(c,float),np.array(size,float)/2,R,name))
def curve(p,n):
    # Catmull-Rom as shapes::curve is likely to do it; near enough
    p=[np.array(x,float) for x in p]; out=[]
    for i in range(len(p)-1):
        a=p[i-1] if i>0 else p[i]*2-p[i+1]; b=p[i]; c=p[i+1]; d=p[i+2] if i+2<len(p) else p[i+1]*2-p[i]
        for k in range(n):
            t=k/n; out.append(0.5*((2*b)+(c-a)*t+(2*a-5*b+4*c-d)*t*t+(3*b-3*c+d-a)*t*t*t))
    out.append(p[-1]); return out
def run(name,on=True):
    m=B()
    I=np.eye(3)
    def stand(at,sz,of='x'): m.raw([at[0]*K,(at[1]+sz[1]/2)*K,at[2]*K],[v*K for v in sz],I,str(of))
    def round_(at,r,h,of='x'):
        a=2*r; b=1.42*r
        for w,hh,d in [(a,h,a*.62),(a*.62,h*.996,a),(b,h*.992,b)]: m.raw([at[0]*K,(at[1]+h/2)*K,at[2]*K],[w*K,hh*K,d*K],I,str(of))
    def along(v,w,of='x'):
        for a,b in zip(v,v[1:]):
            a,b=np.array(a,float)*K,np.array(b,float)*K; l=np.linalg.norm(b-a); m.raw((a+b)/2,[w*K,max(l,.05),w*K],arc(b-a),str(of))
    def both(v,w,of='x'):
        for q in (-1,1): along([[p[0]*q,p[1],p[2]] for p in v],w,of)
    def mr(x,y,z,w,h,d,e,*a): m.raw([x,y,z],[w,h,d],rot(e),'r')
    def mt(x,y,z,w,h,d,*a): m.raw([x,y+h/2,z],[w,h,d],I,'t')
    code=body(name)
    py=[]
    # ---- line by line into python
    t=re.sub(r'//[^\n]*','',code)
    t=re.sub(r'(\d)f32',r'\1',t)
    t=t.replace('&[[','[[').replace('round(m,','round_(').replace('stand(m,','stand(').replace('along(m,','along(').replace('both(m,','both(').replace('( &[','( [').replace('(&[','([')
    return m,t,dict(stand=stand,round_=round_,along=along,both=both,mr=mr,mt=mt,curve=curve,K=K,LR=(-1,1),SEATS=SEATS)
def build(name,on=True):
    m,t,env=run(name,on)
    w=type('W',(),{k:k for k in ('iron','case','bone','trim')})
    env['w']=w
    class S_: culture=2; tier=2
    lines=[]
    ind=0
    stmts=re.split(r'(?<=[;{}])\s*\n',t)
    # a tiny translator
    for ln in t.split('\n'):
        l=ln.strip()
        if not l: continue
        if l.startswith('let w = dress') or l.startswith('let red') or l.startswith('let top') or l.startswith('let rust') or l.startswith('let wood'): continue
        if l.startswith('let at = |deg: f32, r: f32, y: f32|'): lines.append('    '*ind+'at=lambda deg,r,y: [math.sin(math.radians(deg))*r, y, -math.cos(math.radians(deg))*r]'); continue
        mm=re.match(r'for (deg|\([a-z, ]+\)) in (\[.*\]) \{$',l)
        if mm and 'bent' not in l and '(at, e)' not in l: lines.append('    '*ind+'for %s in %s:'%(mm[1],mm[2])); ind+=1; continue
        mm=re.match(r'for (\([a-z, ]+\)) in (\[.*?\]) \{ (.*) \}$',l)
        if mm:
            b=mm[3].rstrip(';').replace('m.r(','mr(')
            b=re.sub(r', "packed_ice", hx\([^()]*\)\)',')',b); b=re.sub(r', w\.\w+\.0, w\.\w+\.1\)',')',b); b=re.sub(r', (wood)\)',r", 'c')",b)
            lines.append('    '*ind+'for %s in %s: %s'%(mm[1],mm[2],b)); continue
        if l.startswith('let crook = '): lines.append('    '*ind+'crook='+l[len('let crook = '):-1]); continue
        if l.startswith('let bent'): lines.append('    '*ind+'bent=curve(crook,2)'); continue
        if l.startswith('let hub'): lines.append('    '*ind+'hub=0.230'); continue
        if l.startswith('along(&bent') or 'along( &bent' in l: lines.append('    '*ind+'along(bent,0.026)'); continue
        if l.startswith('if f > 0.5'): lines.append('    '*ind+'if %s:'%on); ind+=1; continue
        mm=re.match(r'for q in WAKING \{',l)
        if mm: lines.append('    '*ind+"for q in SEATS['waking_frame']:"); ind+=1; lines.append('    '*ind+'x=q[0]/K'); continue
        if l.startswith('let x = q.at[0]'): continue
        mm=re.match(r'for y in \[(.*?)\] \{$',l)
        if mm: lines.append('    '*ind+'for y in [%s]:'%mm[1]); ind+=1; continue
        mm=re.match(r'for y in \[(.*?)\] \{ (.*?) \}$',l)
        if mm: lines.append('    '*ind+'for y in [%s]: %s'%(mm[1],mm[2].rstrip(';'))); continue
        mm=re.match(r'for q in LR \{ (.*?) \}$',l)
        if mm: lines.append('    '*ind+'for q in LR: %s'%mm[1].rstrip(';')); continue
        mm=re.match(r'm\.ring\((\d), 1\.0, \|m, x, z, _\| \{',l)
        if mm: lines.append('    '*ind+'for (x,z) in [(math.sin(math.radians(360*i/%s)),math.cos(math.radians(360*i/%s))) for i in range(%s)]:'%(mm[1],mm[1],mm[1])); ind+=1; continue
        mm=re.match(r'let at = \|r, y\| (\[.*\]);',l) or re.match(r'let at = \|r: f32, y: f32\| (\[.*\]);',l)
        if mm: lines.append('    '*ind+'at=lambda r,y,x=x,z=z: %s'%mm[1]); continue
        if l in ('});','}'): ind-=1; continue
        mm=re.match(r'for \(at, e\) in (\[.*\]) \{',l)
        if mm: lines.append('    '*ind+'for (at,e) in %s:'%mm[1]); ind+=1; continue
        if l.startswith('let c = limbs::Bit::at'): lines.append('    '*ind+'c=np.array(at)*K+rot(e)@np.array([0,6.0,0])'); continue
        if l.startswith('m.r(c[0]'): lines.append('    '*ind+'mr(c[0],3.4,c[2],4.8,4.8,4.8,e)'); continue
        mm=re.match(r'for \(x, z, bent\) in (\[.*\]) \{',l)
        if mm: lines.append('    '*ind+'for (x,z,bent) in %s:'%mm[1]); ind+=1; continue
        if l.startswith('m.glow('):
            a=re.match(r'm\.glow\((.*?), "',l)[1]; lines.append('    '*ind+'mt(%s)'%a); continue
        l=l.replace('x.signum()','(1 if x>0 else -1)').replace('z.signum()','(1 if z>0 else -1)').rstrip(';')
        l=re.sub(r'\("\w+", [^()]*(?:\([^()]*\))?[^()]*\)',"'c'",l)
        l=re.sub(r', (top|red|rust|wood)\)',r", 'c')",l)
        lines.append('    '*ind+l)
    env.update(math=math,np=np,rot=rot)
    src='\n'.join(lines)
    try: exec(src,env)
    except Exception as e: print(name,'CANNOT',e); print(src); raise
    return m.v
def corners(b):
    c,h,R,_=b
    return np.array([c+R@(h*np.array([x,y,z])) for x in(-1,1) for y in(-1,1) for z in(-1,1)])
def touch(a,b,g):
    # separating axes
    A=[a[2][:,i] for i in range(3)]+[b[2][:,i] for i in range(3)]
    A+=[np.cross(x,y) for x in A[:3] for y in A[3:6]]
    d=b[0]-a[0]
    for n in A:
        l=np.linalg.norm(n)
        if l<1e-4: continue
        n=n/l
        r=sum(abs(a[2][:,i]@n)*a[1][i]+abs(b[2][:,i]@n)*b[1][i] for i in range(3))
        if abs(d@n)>r+g: return False
    return True
def main():
    HEAD=(0.36,0.38,0.37)
    for name,d in DEFS.items():
        v=build(name)
        P=np.vstack([corners(b) for b in v]); lo,hi=P.min(0),P.max(0)
        wide=max(abs(lo[0]),hi[0])*2; deep=max(abs(lo[2]),hi[2])*2
        off=lambda a,b: abs(a-b)>2+b*.06
        bad=[]
        if off(wide,d[0]): bad.append('wide %.1f of %d'%(wide,d[0]))
        if off(hi[1],d[1]): bad.append('high %.1f of %d'%(hi[1],d[1]))
        if off(deep,d[2]): bad.append('deep %.1f of %d'%(deep,d[2]))
        if lo[1]<-0.9: bad.append('foot %.2f'%lo[1])
        # hanging
        n=len(v); seen=[False]*n
        reach=lambda b,ax: sum(abs(b[2][ax,i])*b[1][i] for i in range(3))
        big=max(range(n),key=lambda i: np.prod(v[i][1]))
        back=max(b[0][2]+reach(b,2) for b in v)
        todo=[]
        for i,b in enumerate(v):
            if i==big or b[0][1]-reach(b,1)<0.3 or (d[1]>40 and b[0][2]+reach(b,2)>back-0.8): seen[i]=True; todo.append(i)
        while todo:
            i=todo.pop()
            for j in range(n):
                if not seen[j] and touch(v[i],v[j],0.3): seen[j]=True; todo.append(j)
        loose=[i for i in range(n) if not seen[i]]
        if loose: bad.append('loose: '+' | '.join('%s at %s size %s'%(v[i][3],np.round(v[i][0]/K,3),np.round(v[i][1]*2/K,3)) for i in loose[:4]))
        # a head fits: the box of a head against every box here
        for si,q in enumerate(SEATS[name]):
            q=np.array(q,float)
            a=np.array([-HEAD[0]/2+.012,.055,-HEAD[2]/2+.012])*K; b=np.array([HEAD[0]/2-.012,HEAD[1]-.004,HEAD[2]/2-.012])*K
            box=(q+(a+b)/2,(b-a)/2,np.eye(3),'head')
            for x in v:
                if touch(box,x,-0.01): bad.append('in the head of place %d: %s at %s'%(si,x[3],np.round(x[0]/K,3)))
        print('%-13s %3d boxes  %.1f x %.1f x %.1f  %s'%(name,n,wide,hi[1],deep,'; '.join(bad) or 'fine'))
if __name__=='__main__': main()
