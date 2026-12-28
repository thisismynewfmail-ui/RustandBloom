import sys
from PIL import Image
import numpy as np, colorsys
def lin(a): a=a/255.0; return np.where(a<=0.04045,a/12.92,((a+0.055)/1.055)**2.4)
for p in sys.argv[1:]:
    im=np.asarray(Image.open(p).convert('RGB')).astype(np.float32)
    l=im@np.array([.21,.72,.07],dtype=np.float32)
    pc=np.percentile(l,[1,5,25,50,75,90,97,99.5]).round().astype(int)
    hsv=np.asarray(Image.open(p).convert('HSV')).astype(np.float32)
    mask=(hsv[...,2]>25)
    hue=np.median(hsv[...,0][mask])*360/255; sat=np.median(hsv[...,1][mask])/255
    dark=(l<16).mean(); bright=(l>140).mean()
    # colour of the middle tones
    mid=im[(l>np.percentile(l,45))&(l<np.percentile(l,65))].mean(0).round().astype(int)
    hi=im[l>np.percentile(l,97)].mean(0).round().astype(int)
    lo=im[l<np.percentile(l,20)].mean(0).round().astype(int)
    print(p.split('/')[-1], im.shape[:2], 'mean',im.reshape(-1,3).mean(0).round().astype(int),'p1,5,25,50,75,90,97,99.5',pc,'hue %.0f sat %.2f dark %.2f bright %.3f'%(hue,sat,dark,bright),'lo',lo,'mid',mid,'hi',hi)
