# outline.py: how wide the skirt is, row by row, from the waist to the hem, in parts of the height from chin to sole; front and side; the photo and mine
import numpy as np
from PIL import Image
I='/tmp/claude-0/-home-user-RustandBloom/4bd6f8f5-744e-56f9-a1dd-56cfed2339a6/images/'; S='/tmp/claude-0/s/988394540130/scratchpad/pic/'
def mask(im): return np.abs(im.astype(int)-im[3,3].astype(int)).sum(axis=2)>36
def skirt(im,x0,x1):
    # the longest run of cloth (blue or white) in each row
    m=mask(im)[:,x0:x1]; out=[]
    for y in range(m.shape[0]):
        r=np.where(m[y])[0]
        if len(r)==0: out.append((0,0)); continue
        # longest unbroken run
        s=np.split(r,np.where(np.diff(r)>3)[0]+1); a=max(s,key=len); out.append((a[0]+x0,a[-1]+x0+1))
    return out
if __name__=='__main__':
    ref=np.asarray(Image.open(I+'5.png').convert('RGB')); mine=np.asarray(Image.open(S+'six.png').convert('RGB'))
    ref=ref[:780]
    print(ref.shape,mine.shape)
    def soles(im,x0,x1):
        m=mask(im)[:,x0:x1]; ys=np.where(m.any(axis=1))[0]; return ys.max()
    R=[(0,437,'front'),(874,1311,'side')]; M=[(0,437,'front'),(437,874,'side')]
    for (a,b,n),(c,d,_) in zip(R,M):
        sr,sm=soles(ref,a,b),soles(mine,c,d); wr,wm=skirt(ref,a,b),skirt(mine,c,d)
        print(n,'sole at',sr,sm)
        for k in range(0,34):
            yr,ym=sr-10-k*18,sm-10-k*18
            print('  up %3d  photo %4d  mine %4d'%(10+k*18,wr[yr][1]-wr[yr][0],wm[ym][1]-wm[ym][0]))
