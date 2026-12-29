import numpy as np, hous
def faces(b):
    c,h,R,of=b; out=[]
    for ax in range(3):
        for s in (-1,1):
            u,v=(ax+1)%3,(ax+2)%3
            P=[]
            for a,bb in [(-1,-1),(1,-1),(1,1),(-1,1)]:
                e=np.zeros(3); e[ax]=s; e[u]=a; e[v]=bb; P.append(c+R@(e*h))
            out.append((R[:,ax]*s,np.array(P)))
    return out
for name in hous.DEFS:
    v=hous.build(name); F=[(i,b[3],n,P) for i,b in enumerate(v) for n,P in faces(b)]
    bad=[]
    for i in range(len(F)):
        for j in range(i+1,len(F)):
            a,b=F[i],F[j]
            if a[0]==b[0] or a[1]==b[1] or a[2]@b[2]<0.9998 or abs((a[3][0]-b[3][0])@a[2])>0.012: continue
            u=(a[3][3]-a[3][0]); u/=np.linalg.norm(u); w=(a[3][1]-a[3][0]); w/=np.linalg.norm(w)
            t=b[3][3]-b[3][0]; t/=np.linalg.norm(t); turned=abs(t@u)
            ov=lambda e: max(0,min((a[3]@e).max(),(b[3]@e).max())-max((a[3]@e).min(),(b[3]@e).min()))
            area=ov(u)*ov(w)*(0.4 if 0.02<turned<0.98 else 1)
            if area>1.2: bad.append('%s#%d on %s#%d at %s n %s area %.1f'%(a[1],a[0],b[1],b[0],np.round(a[3].mean(0),1),np.round(a[2],0),area))
    print(name,len(bad),bad[:5])
