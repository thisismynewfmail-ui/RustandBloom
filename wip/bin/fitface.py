# fitface.py: lays the grid of 52 x 52 texels exactly over a face in a picture (the grid under which every texel is as even as it can be), and writes the texture down
import sys, numpy as np
from PIL import Image
I='/tmp/claude-0/-home-user-RustandBloom/4bd6f8f5-744e-56f9-a1dd-56cfed2339a6/images/'; S='/tmp/claude-0/s/988394540130/scratchpad/pic/'
def load(p): return np.asarray(Image.open(p).convert('RGB')).astype(float)
N=52
sub=np.array([.12,.32,.5,.68,.88])
def grid(im,A):
    # A: 2x3, texel (x,y) -> picture
    gx,gy=np.meshgrid(np.arange(N),np.arange(N)); out=[]
    for sy in sub:
        for sx in sub:
            X=A[0,0]*(gx+sx)+A[0,1]*(gy+sy)+A[0,2]; Y=A[1,0]*(gx+sx)+A[1,1]*(gy+sy)+A[1,2]
            xi=np.clip(np.floor(X).astype(int),0,im.shape[1]-1); yi=np.clip(np.floor(Y).astype(int),0,im.shape[0]-1)
            out.append(im[yi,xi])
    return np.array(out)
def cost(im,A,mask):
    g=grid(im,A); v=np.abs(g-np.median(g,axis=0)).mean(axis=(0,3)); return v[mask].mean()
def fit(im,A,mask,seed=1,rounds=2600):
    r=np.random.default_rng(seed); best=cost(im,A,mask); step=np.array([[.03,.03,1.2],[.03,.03,1.2]])
    for i in range(rounds):
        k=0.04+0.96*(1-i/rounds)**2
        B=A+r.normal(size=(2,3))*step*k*(r.random((2,3))<0.5)
        c=cost(im,B,mask)
        if c<best: best,A=c,B
    return A,best
def start(bl,br,h):
    u=(np.array(br,float)-np.array(bl,float))/N; v=np.array([-u[1],u[0]])
    o=np.array(bl,float)-v*N
    return np.array([[u[0],v[0],o[0]],[u[1],v[1],o[1]]])
if __name__=='__main__':
    im=load(I+'9.jpg')
    d=lambda x,y: ((x*1.1596)/5+130,(y*1.1596)/5+185)
    A=start(d(29,781),d(1010,822),1)
    mask=np.zeros((N,N),bool); mask[24:51,1:51]=True; mask[15:24,5:47]=True; mask[:, :]&=True
    best=None
    for s in range(3):
        a,c=fit(im,A,mask,s)
        if best is None or c<best[1]: best=(a,c)
    A,c=best; print('cost',cost(im,start(d(29,781),d(1010,822),1),mask),'->',c); print(A)
    g=grid(im,A); t=np.median(g[[6,7,8,11,12,13,16,17,18]],axis=0)
    np.save(S+'tex_ref.npy',t); Image.fromarray(t.astype('uint8')).resize((780,780),0).save(S+'tex_ref.png')
