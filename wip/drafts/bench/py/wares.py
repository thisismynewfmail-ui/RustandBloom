# how long and how thick every ware is at every step, slice by slice along its own -y, from the joint it begins at (the shoulder of the drawing)
import sys; sys.path.insert(0,'/tmp/claude-0/s/988394540130/scratchpad/mill/bench/py')
import numpy as np, doll
W='/tmp/claude-0/s/988394540130/scratchpad/mill/wares/'
for name in sys.argv[1:]:
    rest,hh,surf=doll.load(W+name+'.doll')
    P=np.concatenate([s['pos'] for s in surf if len(s['pos'])])
    print(name,'x %.2f..%.2f y %.2f..%.2f z %.2f..%.2f'%(P[:,0].min(),P[:,0].max(),P[:,1].min(),P[:,1].max(),P[:,2].min(),P[:,2].max()))
    ys=np.linspace(P[:,1].max(),P[:,1].min(),13)
    for a,b in zip(ys,ys[1:]):
        m=(P[:,1]<=a+1e-6)&(P[:,1]>=b-1e-6)
        if m.any(): q=P[m]; print('   y %6.2f..%5.2f  x %5.2f..%5.2f  z %5.2f..%5.2f'%(a,b,q[:,0].min(),q[:,0].max(),q[:,2].min(),q[:,2].max()))
