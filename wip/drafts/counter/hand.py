import numpy as np
def rx(d): a=np.radians(d); c,s=np.cos(a),np.sin(a); return np.array([[1,0,0],[0,c,-s],[0,s,c]])
def ry(d): a=np.radians(d); c,s=np.cos(a),np.sin(a); return np.array([[c,0,s],[0,1,0],[-s,0,c]])
def rz(d): a=np.radians(d); c,s=np.cos(a),np.sin(a); return np.array([[c,-s,0],[s,c,0],[0,0,1]])
def turn(d): return ry(d[1])@rx(d[0])@rz(d[2])   # as kit::turn
F={'fore':((-.039,-.112,0),.090,.086),'mid':((0,-.120,0),.098,.094),'ring':((.039,-.110,0),.088,.084)}
REST=(-14.,-22.)
TH=((-.046,-.040,.012),.084,.082); TREST=((-10.,0.,-44.),(-12.,0.,12.))
def tip(f,a,b,rest=REST):
    root,l1,l2=F[f]; m=rx(rest[0])@rx(a); p=np.array(root)+m@np.array([0,-l1,0]); m2=m@rx(rest[1])@rx(b); return p, p+m2@np.array([0,-l2,.0])
# (own turn is applied after the rest pose: bone = rest * own; own = turns in the order given to pose.turn, the last one outermost)
def thumb(rxv,ryv,rzv,b):
    root,l1,l2=TH; m=turn(TREST[0])@rz(rzv)@ry(ryv)@rx(rxv); p=np.array(root)+m@np.array([0,-l1,0]); m2=m@turn(TREST[1])@rx(b); return p, p+m2@np.array([0,-l2,0])
if __name__=='__main__':
    class R: pass
    def minimize(f,x0):
        x=np.array(x0,float); step=np.full(len(x),20.0); best=f(x)
        for it in range(4000):
            i=it%len(x); ok=False
            for d in (step[i],-step[i]):
                y=x.copy(); y[i]+=d; v=f(y)
                if v<best: x,best,ok=y,v,True; break
            step[i]*=1.4 if ok else 0.6
            if step.max()<1e-4: break
        # random polish
        rng=np.random.default_rng(1)
        for k in range(20000):
            y=x+rng.normal(size=len(x))*4*(1-k/20000)
            v=f(y)
            if v<best: x,best=y,v
        r=R(); r.x=x; r.fun=best; return r
    T=np.array([-.037,-.185,.085])
    g=lambda p: np.sum((p-T)**2)*1e5
    r=minimize(lambda v: g(tip('fore',v[0],v[1])[1]-np.array([0,-.003,-.002]))+1e-4*v[0]**2,[-10,-60]); print('fore',r.x.round(1),r.fun,[p.round(3) for p in tip('fore',*r.x)])
    r=minimize(lambda v: g(thumb(v[0],v[1],v[2],v[3])[1]-np.array([0,.004,.004]))+1e-3*np.sum(v**2),[-10,0,30,-10]); print('thumb',r.x.round(1),r.fun,[p.round(3) for p in thumb(*r.x)])
    print('rest', [p.round(3) for p in tip('fore',0,0)], [p.round(3) for p in tip('mid',0,0)], [p.round(3) for p in thumb(0,0,0,0)])
