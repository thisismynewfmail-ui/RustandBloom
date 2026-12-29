# unface.py: takes the 52 x 52 texture of a face back out of a picture, given its lower corners (left, right) and its height in widths
import sys, numpy as np
from PIL import Image
def take(path, bl, br, k=1.0, n=52):
    im=np.asarray(Image.open(path).convert('RGB')).astype(float)
    bl=np.array(bl,float); br=np.array(br,float); u=(br-bl)/n; up=np.array([u[1],-u[0]])*k
    out=np.zeros((n,n,3))
    for y in range(n):
        for x in range(n):
            v=[]
            for sx in (.3,.5,.7):
                for sy in (.3,.5,.7):
                    p=bl+u*(x+sx)+up*(n-1-y+sy); a,b=int(round(p[0])),int(round(p[1]))
                    if 0<=b<im.shape[0] and 0<=a<im.shape[1]: v.append(im[b,a])
            out[y,x]=np.median(np.array(v),axis=0) if v else 0
    return out
if __name__=='__main__':
    I='/tmp/claude-0/-home-user-RustandBloom/4bd6f8f5-744e-56f9-a1dd-56cfed2339a6/images/'; S='/tmp/claude-0/s/988394540130/scratchpad/pic/'
    d=lambda x,y,ox,oy: ((x*1.1596)/5+ox,(y*1.1596)/5+oy)
    a=take(I+'9.jpg', d(33,779,130,185), d(1006,820,130,185))
    Image.fromarray(a.astype('uint8')).resize((780,780),0).save(S+'tex_ref.png')
    np.save(S+'tex_ref.npy',a)
