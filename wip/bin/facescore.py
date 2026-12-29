import numpy as np
from PIL import Image
S='/tmp/claude-0/s/988394540130/scratchpad/pic/'
b=np.asarray(Image.open(S+'mine.ppm')).astype(float); a=np.load(S+'tex_ref.npy')
# (the reference grid has the right half one texel further out)
def best(ax,ay,w,h):
    r=[]
    for dy in (-1,0,1):
        for dx in (-1,0,1,2):
            ys,xs=slice(ay+dy,ay+dy+h),slice(ax+dx,ax+dx+w)
            if ax+dx+w<=52 and ay+dy+h<=52: r.append((np.abs(a[ys,xs]-b[ay:ay+h,ax:ax+w]).mean(),dx,dy))
    return min(r)
for n,q in {'left eye':(4,16,19,20),'right eye':(29,16,18,20),'left lid and brow':(8,10,14,6),'left cheek':(1,36,14,10),'right cheek':(37,38,14,8),'nose':(23,33,6,7),'mouth':(20,41,12,6),'chin':(5,46,42,4)}.items(): print('%-18s off by %5.1f  (shift %d,%d)'%((n,)+best(*q)))
g=np.zeros((52,2,3)); im=np.concatenate([a,g,b],axis=1)
Image.fromarray(im.astype('uint8')).resize((106*15,780),0).save(S+'tex_both.png')
