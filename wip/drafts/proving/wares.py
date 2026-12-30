# Three sides of a ware out of its file, with the measures drawn over it: -z view (x to the left as seen from -z... ), so that one knows what is where.
import struct,sys,numpy as np
from PIL import Image, ImageDraw
D='/tmp/claude-0/s/988394540130/scratchpad/mill/wares/'
def surf(d,o):
    n,=struct.unpack_from('<I',d,o); o+=4
    dt=np.dtype([('p','<3f4'),('n','<3f4'),('uv','<2f4'),('w','<4f4'),('c','u1',4),('b','u1',4)])
    V=np.frombuffer(d,dt,n,o); o+=n*dt.itemsize
    m,=struct.unpack_from('<I',d,o); o+=4
    I=np.frombuffer(d,'<u4',m,o).reshape(-1,3); o+=4*m
    w,h=struct.unpack_from('<II',d,o); o+=8
    T=np.frombuffer(d,'u1',4*w*h,o).reshape(h,w,4); o+=4*w*h
    return V,I,T,o
def load(k):
    d=open(D+k+'.doll','rb').read(); n,=struct.unpack_from('<I',d,5); o=9+12*n+4
    A=surf(d,o); B=surf(d,A[3]); return [A[:3],B[:3]]
def view(S,ax,W=460):
    # ax: (right, up, toward the eye) as signed axes, 1..3
    f=lambda P,a: np.sign(a)*P[:,abs(a)-1]
    P=np.concatenate([s[0]['p'] for s in S]); 
    lo=P.min(0); hi=P.max(0); c=(lo+hi)/2; k=W*.86/max(hi-lo)
    img=np.zeros((W,W,3)); img[:]=(62,66,72); Z=np.full((W,W),-1e9)
    for V,I,T in S:
        if len(I)==0: continue
        p=V['p']-c; X=W/2+k*f(p,ax[0]); Y=W/2-k*f(p,ax[1]); z=f(p,ax[2]); n=f(V['n'],ax[2]); u=f(V['n'],ax[1])
        for t in I:
            x,y,zz=X[t],Y[t],z[t]
            a=(x[1]-x[0])*(y[2]-y[0])-(x[2]-x[0])*(y[1]-y[0])
            if abs(a)<1e-6: continue
            x0,x1,y0,y1=int(max(0,np.floor(x.min()))),int(min(W-1,np.ceil(x.max()))),int(max(0,np.floor(y.min()))),int(min(W-1,np.ceil(y.max())))
            gx,gy=np.meshgrid(np.arange(x0,x1+1)+.5,np.arange(y0,y1+1)+.5)
            l1=((gx-x[0])*(y[2]-y[0])-(x[2]-x[0])*(gy-y[0]))/a; l2=((x[1]-x[0])*(gy-y[0])-(gx-x[0])*(y[1]-y[0]))/a; l0=1-l1-l2
            m=(l0>=0)&(l1>=0)&(l2>=0)
            if not m.any(): continue
            q=l0*zz[0]+l1*zz[1]+l2*zz[2]; sub=Z[y0:y1+1,x0:x1+1]; m&=q>sub
            if not m.any(): continue
            uv=V['uv'][t]; uu=(l0*uv[0,0]+l1*uv[1,0]+l2*uv[2,0])%1; vv=(l0*uv[0,1]+l1*uv[1,1]+l2*uv[2,1])%1
            h,w=T.shape[:2]; col=T[np.minimum((vv*h).astype(int),h-1),np.minimum((uu*w).astype(int),w-1),:3].astype(float)
            sh=.62+.30*np.clip(n[t].mean(),-1,1)+.22*np.clip(u[t].mean(),-1,1)
            sub[m]=q[m]; img[y0:y1+1,x0:x1+1][m]=np.clip(col[m]*sh*1.35,0,255)
    im=Image.fromarray(img.astype('u1')); d=ImageDraw.Draw(im)
    for a,axis in ((0,ax[0]),(1,ax[1])):
        for i in range(-10,11):
            v=i/10; q=(v*np.sign(axis)-c[abs(axis)-1]*np.sign(axis))*k
            if a==0:
                x=W/2+q
                if 0<x<W: d.line([(x,W-6 if i else 0),(x,W)],fill=(255,220,80) if i==0 else (200,200,200)); d.text((x-6,W-18),f"{v:.1f}",fill=(230,230,140)) if i%2==0 else None
            else:
                y=W/2-q
                if 0<y<W: d.line([(0,y),(6 if i else W,y)],fill=(255,220,80) if i==0 else (200,200,200)); d.text((8,y-5),f"{v:.1f}",fill=(230,230,140)) if i%2==0 else None
    return im
N='xyz'
V3=[((-1,2,-3),'from -z: right -x, up y'),((3,2,-1),'from -x: right z, up y'),((-1,3,2),'from +y: right -x, up z')]
ks=sys.argv[2:]; W=460
out=Image.new('RGB',(W*3,W*len(ks)))
for r,k in enumerate(ks):
    S=load(k)
    for c,(ax,t) in enumerate(V3):
        im=view(S,ax,W); d=ImageDraw.Draw(im); d.text((40,4),f"{k}  {t}",fill=(255,255,255)); out.paste(im,(c*W,r*W))
out.save(sys.argv[1])
