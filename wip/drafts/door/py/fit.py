# where does the foot of a thing show through its machine? fit.py <id> [house] [variant] -> pictures, and how many points of each view are the foot's
import sys, math, numpy as np
from PIL import Image
import hous
ID={'rack':'head_shelf','frame':'waking_frame','terminal':'head_cradle','lamp':'head_lamp','post':'head_kiosk','signal':'head_signal','bell':'head_bell','till':'head_till','niche':'door_niche','fortune':'fortune_box','heap':'head_heap'}
def load(f):
    a=np.fromfile(f,'<f4').reshape(-1,13); return a[:,:9].reshape(-1,3,3), a[:,9:12], a[:,12]
def boxes(name):
    T=[];C=[]
    q=[(0,1),(1,0),(0,-1),(-1,0)]
    for k,(c,h,R,of) in enumerate(hous.build(name)):
        for ax in range(3):
            for s in (-1,1):
                u,v=(ax+1)%3,(ax+2)%3
                P=[]
                for a,b in [(-1,-1),(1,-1),(1,1),(-1,1)]:
                    e=np.zeros(3); e[ax]=s; e[u]=a; e[v]=b
                    P.append((c+R@(e*h))/32.0)
                T+= [[P[0],P[1],P[2]],[P[0],P[2],P[3]]]; C+=[k,k]
    return np.array(T),np.array(C)
def raster(T,view,n,mid,wide):
    # orthographic: right, up, towards the eye
    r,u,d=view
    x=((T-mid)@r)/wide*n+n/2; y=n/2-((T-mid)@u)/wide*n; z=(T-mid)@d
    Z=np.full((n,n),-1e9); W=np.full((n,n),-1,int)
    for i in range(len(T)):
        X,Y=x[i],y[i]
        x0,x1=max(int(X.min()),0),min(int(X.max())+1,n-1); y0,y1=max(int(Y.min()),0),min(int(Y.max())+1,n-1)
        if x0>x1 or y0>y1: continue
        a=(X[1]-X[0])*(Y[2]-Y[0])-(X[2]-X[0])*(Y[1]-Y[0])
        if abs(a)<1e-9: continue
        gx,gy=np.meshgrid(np.arange(x0,x1+1)+.5,np.arange(y0,y1+1)+.5)
        w1=((gx-X[0])*(Y[2]-Y[0])-(X[2]-X[0])*(gy-Y[0]))/a; w2=((X[1]-X[0])*(gy-Y[0])-(gx-X[0])*(Y[1]-Y[0]))/a
        ok=(w1>=0)&(w2>=0)&(w1+w2<=1)
        if not ok.any(): continue
        zz=z[i][0]+w1*(z[i][1]-z[i][0])+w2*(z[i][2]-z[i][0])
        s=Z[y0:y1+1,x0:x1+1]; m=ok&(zz>s); s[m]=zz[m]; W[y0:y1+1,x0:x1+1][m]=i
    return Z,W
def view(yaw,pitch):
    y,p=math.radians(yaw),math.radians(pitch)
    d=np.array([math.sin(y)*math.cos(p),math.sin(p),-math.cos(y)*math.cos(p)]); r=np.cross([0,1,0],d); r/=np.linalg.norm(r); u=np.cross(d,r)
    return r,u,d
def main():
    import glob
    ids=sys.argv[1].split(','); house=sys.argv[2] if len(sys.argv)>2 else '0'; var=sys.argv[3] if len(sys.argv)>3 else '0'
    n=int(sys.argv[4]) if len(sys.argv)>4 else 260
    rows=[]
    for id in ids:
        name=ID[id]
        T,col,bone=load(f'../shape/{id}_{house}{var}.bin'); B,k=boxes(name)
        allp=np.vstack([T.reshape(-1,3),B.reshape(-1,3)]); lo,hi=allp.min(0),allp.max(0); mid=(lo+hi)/2; wide=np.linalg.norm(hi-lo)*1.0
        nrm=np.cross(T[:,1]-T[:,0],T[:,2]-T[:,0]); nrm/=np.maximum(np.linalg.norm(nrm,axis=1,keepdims=True),1e-9)
        bn=np.cross(B[:,1]-B[:,0],B[:,2]-B[:,0]); bn/=np.maximum(np.linalg.norm(bn,axis=1,keepdims=True),1e-9)
        row=[]; said=[]
        for yaw,pitch in [(20,8),(-50,25),(90,6),(180,10),(150,35),(0,60)]:
            v=view(yaw,pitch)
            Z,W=raster(T,v,n,mid,wide); Y,V=raster(B,v,n,mid,wide)
            im=np.zeros((n,n,3)); im[:]=(24,26,30)
            m=W>=0; L=np.abs(nrm[W[m]]@np.array(v[2]))*.6+.4; im[m]=np.minimum(col[W[m]]*L[:,None]*1.6,255)
            f=(V>=0)&(Y>Z+0.003)
            L=np.abs(bn[V[f]]@np.array(v[2]))*.6+.4; im[f]=np.array([255,40,220])*L[:,None]
            said.append('%.1f%%'%(100*f.sum()/max((m|f).sum(),1)))
            who,cnt=np.unique(k[V[f]],return_counts=True)
            o=np.argsort(-cnt)[:3]; said[-1]+=' ('+' '.join('%d:%d'%(who[i],cnt[i]) for i in o)+')'
            row.append(im)
        print(id,house,var,'foot shows:',' '.join(said))
        rows.append(np.hstack(row))
    Image.fromarray(np.vstack(rows).astype('uint8')).save('../fit.png')
main()
