# which way each of them looks, so that no corner is in the head of somebody who lives there, and nobody's face is covered
import numpy as np, math, sys
exec(open("/tmp/claude-0/s/988394540130/scratchpad/mill/racks/pack/pack.py").read().split("fixed=[(")[0])
P=np.load("/tmp/claude-0/s/988394540130/scratchpad/mill/racks/pack/p.npy")
rng=np.random.default_rng(int(sys.argv[1]) if len(sys.argv)>1 else 1)
def euler(R):
    # R = Ry*Rx*Rz
    x=math.asin(max(-1,min(1,-R[1,2]))); y=math.atan2(R[0,2],R[2,2]); z=math.atan2(R[1,0],R[1,1])
    return [math.degrees(x),math.degrees(y),math.degrees(z)]
H=np.array([0.172,0.180,0.170])
g=np.linspace(-1,1,6)
S=np.array([[a,b,c] for a in g for b in g for c in g if max(abs(a),abs(b),abs(c))>0.99])*H+MID
live=[(np.array(p),turn(d)) for p,d in LAIN]
first=(np.array([0.120,0.235,-0.560]),turn([20.0,10.0,9.0]))
def inside(pts,o,R):
    q=(pts-o)@R
    return np.sum((abs(q[:,0])<0.168)&(q[:,1]>0.012)&(q[:,1]<0.385)&(abs(q[:,2])<0.190))
def stops(o,R,fo,fR):
    # looks at that face that are stopped by a box
    eye=np.array([0,0.25,-2.0]); n=0
    for a in range(5):
        for b in range(5):
            t=np.array([-0.12+0.06*a,0.09+0.06*b,-0.21])
            e=fo+fR@eye; d=fo+fR@t-e
            q=(e-o)@R-MID; w=d@R
            lo,hi=0.05,0.99
            for k in range(3):
                if abs(w[k])<1e-9:
                    if abs(q[k])>H[k]: lo=2
                    continue
                u,v=(-H[k]-q[k])/w[k],(H[k]-q[k])/w[k]
                lo=max(lo,min(u,v)); hi=min(hi,max(u,v))
            n+= lo<hi
    return n
out={}
def place(i,c,roll,tilt,face=None,spread=25):
    best=None
    for _ in range(600):
        d=c-np.array([0,0.22,-0.05]); yaw=math.degrees(math.atan2(-d[0],-d[2]))
        if face is not None: yaw=face
        a=[tilt+rng.uniform(-14,14),yaw+rng.uniform(-spread,spread),roll+rng.uniform(-14,14)]
        R=turn(a); cc=c+rng.uniform(-0.02,0.02,3); o=cc-R@MID; pts=o+S@R.T
        bad=sum(inside(pts,p,q) for p,q in live)+inside(pts,*first)*0.5
        bad+=sum(max(0,stops(o,R,p,q)-3)*2 for p,q in live)+stops(o,R,*first)*1.0
        low=-min(0,pts[:,1].min()+0.02)*20
        v=bad+low
        if best is None or v<best[0]: best=(v,o,a)
        if v<0.5: break
    return best
want={ # which ball: roll, tilt, (face)
 'shell':[(17,75,8,None),(3,-28,34,8),(14,24,14,30),(5,-160,-6,None),(19,-70,4,None),(9,96,22,-12),(18,-20,18,None),(13,34,10,None)],
 'still':[(0,14,24,20),(4,-62,20,-18),(7,120,40,0),(10,10,20,None),(12,-85,30,None),(8,40,4,None),(16,150,20,None),(15,-14,30,-10)],
}
for kind,v in want.items():
    print(kind)
    for i,roll,tilt,face in v:
        b=place(i,P[i],roll,tilt,face)
        print("    ([%.3f, %.3f, %.3f], [%.1f, %.1f, %.1f]), // %d: %.1f"%(*b[1],*b[2],i,b[0]))
