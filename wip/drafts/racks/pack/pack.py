# how heads lie on one another: balls that are let fall round three that are fixed
import numpy as np, math, sys
rng=np.random.default_rng(int(sys.argv[1]) if len(sys.argv)>1 else 3)
def Rx(a): c,s=math.cos(a),math.sin(a); return np.array([[1,0,0],[0,c,-s],[0,s,c]])
def Ry(a): c,s=math.cos(a),math.sin(a); return np.array([[c,0,s],[0,1,0],[-s,0,c]])
def Rz(a): c,s=math.cos(a),math.sin(a); return np.array([[c,-s,0],[s,c,0],[0,0,1]])
def turn(d): return Ry(math.radians(d[1]))@Rx(math.radians(d[0]))@Rz(math.radians(d[2]))
LAIN=[([-0.40625,0.39375,-0.625],[0,8,78]),([0.60625,0.41875,-0.45625],[0,-24,-84]),([0.0625,0.65625,-0.21875],[-14,12,6])]
MID=np.array([0,0.185,0.0])
fixed=[(np.array(p)+turn(d)@np.array([0,0.24,-0.02]),0.215) for p,d in LAIN]
# the one that one sees first
first=([0.120,0.235,-0.560],[20.0,10.0,9.0])
fixed.append((np.array(first[0])+turn(first[1])@MID,0.20))
print("fixed",[ (np.round(c,3).tolist(),r) for c,r in fixed])
N=20
R=0.186
P=np.zeros((N,3))
# under those who must lie on something first
want=[[-0.63,0.16,-0.60],[0.80,0.16,-0.36],[0.05,0.45,-0.15],[-0.30,0.18,-0.80],[0.48,0.16,-0.74]]
for i in range(N):
    if i<len(want): P[i]=want[i]
    else:
        a=rng.uniform(0,2*math.pi); r=rng.uniform(0.25,0.8); P[i]=[r*math.sin(a),rng.uniform(0.3,1.2),r*math.cos(a)*0.95]
for it in range(6000):
    step=0.004 if it<4000 else 0.0015
    P[:,1]-=step
    P[:,0]-=step*0.18*np.sign(P[:,0])*(abs(P[:,0])>0.1); P[:,2]-=step*0.18*np.sign(P[:,2]-0.0)*(abs(P[:,2])>0.1)
    for k in range(3):
        for i in range(N):
            for j in range(i+1,N):
                d=P[i]-P[j]; l=np.linalg.norm(d)
                if l<2*R*0.90 and l>1e-6:
                    q=d/l*(2*R*0.90-l)*0.5; P[i]+=q; P[j]-=q
            for c,r in fixed:
                d=P[i]-c; l=np.linalg.norm(d)
                if l<R+r*0.98 and l>1e-6: P[i]+=d/l*(R+r*0.98-l)
            # a mound under them
            rad=math.hypot(P[i,0]/0.95,P[i,2]/0.85)
            floor=0.13+max(0,0.16*(1-rad))
            if P[i,1]<floor: P[i,1]=floor
            m=math.hypot(P[i,0]/0.80,P[i,2]/0.74)
            if m>1: P[i,0]/=m; P[i,2]/=m
order=sorted(range(N),key=lambda i:P[i,2])
for i in order:
    print(i,np.round(P[i],3).tolist())
np.save("/tmp/claude-0/s/988394540130/scratchpad/mill/racks/pack/p.npy",P)
