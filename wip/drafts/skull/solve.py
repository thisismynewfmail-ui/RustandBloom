# which angles bring her hands to the bud: a blind search, right arm only
import math,random
def R(ax,d):
    a=math.radians(d); c,s=math.cos(a),math.sin(a)
    return {'x':[[1,0,0],[0,c,-s],[0,s,c]],'y':[[c,0,s],[0,1,0],[-s,0,c]],'z':[[c,-s,0],[s,c,0],[0,0,1]]}[ax]
def mm(a,b): return [[sum(a[i][k]*b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
def mv(a,v): return [sum(a[i][k]*v[k] for k in range(3)) for i in range(3)]
def add(a,b): return [a[i]+b[i] for i in range(3)]
S=[.30,2.95,1.0]; E=[.74,-.70,-.50]; W=[-.06,-.86,-.92]; T=[-.70,-.29,-.42]; M=[-.30,-.16,-.38]
def rot(a): return mm(R('z',a[2]),mm(R('y',a[1]),R('x',a[0])))
def pose(q):
    A=rot(q[0:3]); e=add(S,mv(A,E)); B=mm(A,rot(q[3:6])); w=add(e,mv(B,W)); C=mm(B,rot(q[6:9])); return e,w,add(w,mv(C,M)),add(w,mv(C,T))
def d2(a,b): return sum((a[i]-b[i])**2 for i in range(3))
def search(cost,n=60000,seed=1,start=None):
    r=random.Random(seed); best=start or [0]*9; b=cost(best); step=50
    for i in range(n):
        q=[v+r.gauss(0,step) for v in best]; c=cost(q)
        if c<b: best,b=q,c
        if i%4000==3999: step*=.72
    return best,b
def hold(q):
    e,w,m,t=pose(q); c=d2(t,[.10,2.36,-.84])*4+d2(m,[.42,2.36,-.70])*4+d2(w,[.62,2.30,-.36])*1.5
    c+=max(0,2.12-e[1])**2*8+max(0,e[0]-1.08)**2*8+max(0,.72-e[0])**2*3
    c+=sum(v*v for v in q)*2e-6
    for v in q[3:6]: c+=max(0,abs(v)-95)**2*1e-4
    return c
def wide(q):
    e,w,m,t=pose(q); c=d2(w,[1.16,2.30,-.62])*3+d2(t,[.98,2.55,-1.28])*2
    c+=max(0,2.15-e[1])**2*8+max(0,e[0]-1.12)**2*8+sum(v*v for v in q)*4e-6
    return c
for name,f in (('hold',hold),('wide',wide)):
    q,c=min((search(f,seed=s) for s in range(3)),key=lambda v:v[1]); print(name,[round(v,1) for v in q],'cost %.4f'%c,[[round(v,2) for v in p] for p in pose(q)])
print('round',[[round(v,2) for v in p] for p in pose([0]*9)])
