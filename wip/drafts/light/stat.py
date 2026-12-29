# how dark, how warm, how much of it burns: numbers of pictures, to hold ours against the mood pictures. stat.py pic [cols rows]
import sys, colorsys
from PIL import Image
import numpy as np
def one(im, name):
    a=np.asarray(im.convert('RGB')).astype(float)/255
    l=a@np.array([.30,.59,.11])
    p=np.percentile(l,[5,25,50,75,95,99])
    r,g,b=a[...,0],a[...,1],a[...,2]
    m=a.max(-1); d=m-a.min(-1)
    warm=(r-b)[l>.03].mean() if (l>.03).any() else 0
    pink=((b>g*1.12)&(d>.08)&(m>.12)).mean()
    print(f"{name:26s} mean {l.mean():.3f}  p5 {p[0]:.3f} p25 {p[1]:.3f} p50 {p[2]:.3f} p75 {p[3]:.3f} p95 {p[4]:.3f} p99 {p[5]:.3f}  warm {warm:+.3f}  violet {pink*100:4.1f}%  black(<.05) {(l<.05).mean()*100:4.1f}%")
for f in sys.argv[1:2]:
    im=Image.open(f)
    if len(sys.argv)>3:
        c,r=int(sys.argv[2]),int(sys.argv[3]); w,h=im.size[0]//c,im.size[1]//r
        for j in range(r):
            for i in range(c): one(im.crop((i*w,j*h,(i+1)*w,(j+1)*h)), f"{j*c+i+1}")
    else: one(im, f.split('/')[-1])
