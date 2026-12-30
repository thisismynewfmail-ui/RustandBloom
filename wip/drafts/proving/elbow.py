import numpy as np, math
def arc(a,b):
    a=a/np.linalg.norm(a); b=b/np.linalg.norm(b); v=np.cross(a,b); c=a@b
    if c<-0.99999: return np.diag([1,-1,-1.])
    K=np.array([[0,-v[2],v[1]],[v[2],0,-v[0]],[-v[1],v[0],0]]); return np.eye(3)+K+K@K/(1+c)
def Ry(t): c,s=math.cos(t),math.sin(t); return np.array([[c,0,s],[0,1,0],[-s,0,c]])
def Rx(t): c,s=math.cos(t),math.sin(t); return np.array([[1,0,0],[0,c,-s],[0,s,c]])
SH=np.array([0.196,0.400,0.0]); L1,L2,LIFT,LEAD=0.300,0.285,0.06,0.01
def elbow(wrist,x,way,bend):
    sh=SH*np.array([x,1,1]); way=np.array([x*way[0],way[1],way[2]]); way=way/np.linalg.norm(way)
    R=arc(np.array([0,1.,0]),way); at=sh+(np.array([0,-1.,0])-way)*LIFT
    l=R.T@(wrist-at); yaw=math.atan2(-l[0],-l[2]); r=math.hypot(l[0],l[2])-LEAD; y=l[1]-LIFT
    q=min(max(math.hypot(r,y),abs(L1-L2)+.01),L1+L2-.004); up=math.atan2(y,r)
    c=math.acos(max(-1,min(1,(L1*L1+q*q-L2*L2)/(2*L1*q)))); t1=up+bend*c
    base=R@Ry(yaw); p=np.array([0,LIFT,-LEAD])+Rx(t1-math.pi/2)@np.array([0,L1,0]); 
    return at+base@p, math.hypot(r,y)
def inside(p):
    ys=[-.02,.10,.26,.38,.445,.485]; w=[.350,.345,.390,.415,.360,.210]; d=[.262,.262,.272,.250,.200,.150]
    a=np.interp(p[1],ys,w)/2; b=np.interp(p[1],ys,d)/2
    if p[1]<-.02: a,b=.20,.15
    return (abs(p[0])/a)**2.5+(abs(p[2])/b)**2.5
P={'folded r':([.118,.045,-.178],1),'folded l':([-.112,.010,-.156],-1),'hanging r':([.262,-.140,-.035],1),'swing fwd':([.262,-.135,-.11],1),'swing back':([.262,-.135,.02],1),'hat r':([.108+.05,.66,-.20],1),'reach low front l':([-.1,.05,-.45],-1),'reach far r':([.05,.25,-.52],1),'across r':([-.15,.15,-.40],1),'behind l':([-.20,-.15,.12],-1),'dish l':([-.14,.12,-.30],-1),'high r':([.25,.75,-.35],1)}
for name,(w,x) in P.items():
    row=[]
    for way,b in [((0,-1,0),-1),((.62,-.55,.55),1)]:
        e,q=elbow(np.array(w),x,way,b); row.append(f"{np.round(e,2)} in {inside(e):.1f}")
    print(f"{name:18} old {row[0]:34} new {row[1]:34} far {q:.2f}")
