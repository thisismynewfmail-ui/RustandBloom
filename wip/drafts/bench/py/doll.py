import struct,sys,numpy as np
def load(f):
    d=open(f,'rb').read(); assert d[:5]==b'DOLL1'; p=5
    n=struct.unpack_from('<I',d,p)[0]; p+=4
    rest=np.frombuffer(d,'<f4',n*3,p).reshape(-1,3); p+=n*12
    hh=struct.unpack_from('<f',d,p)[0]; p+=4
    out=[]
    for _ in range(2):
        m=struct.unpack_from('<I',d,p)[0]; p+=4
        # pos3 nrm3 uv2 wgt4 (12 f) col4 bone4
        a=np.frombuffer(d,np.dtype([('f','<f4',12),('col','u1',4),('bone','u1',4)]),m,p); p+=m*56
        k=struct.unpack_from('<I',d,p)[0]; p+=4
        idx=np.frombuffer(d,'<u4',k,p); p+=k*4
        w,h=struct.unpack_from('<II',d,p); p+=8
        px=np.frombuffer(d,'u1',w*h*4,p).reshape(h,w,4); p+=w*h*4
        out.append(dict(pos=a['f'][:,0:3],nrm=a['f'][:,3:6],uv=a['f'][:,6:8],wgt=a['f'][:,8:12],col=a['col'],bone=a['bone'],idx=idx.reshape(-1,3),px=px))
    return rest,hh,out
def part(b):
    if b in(0,1,2,3,6,12): return 'T'
    if b in(4,5) or 26<=b<=34: return 'H'
    if 7<=b<=11: return 'AL'
    if 13<=b<=17: return 'AR'
    if 18<=b<=21: return 'LL'
    if 22<=b<=25: return 'LR'
    return 'S'
if __name__=='__main__':
    for f in sys.argv[1:]:
        rest,hh,(b,fa)=load(f)
        own=b['bone'][np.arange(len(b['pos'])),b['wgt'].argmax(1)]
        P=np.array([part(x) for x in own])
        print(f.split('/')[-1],'tall %.2f'%b['pos'][:,1].max(),'seat',rest[1].round(3),'chest',rest[3].round(3),'neck',rest[4].round(3),'shL',rest[7].round(3),'elL',rest[8].round(3),'wrL',rest[9].round(3),'hipL',rest[18].round(3),'knL',rest[19].round(3),'anL',rest[20].round(3))
        for q in 'T AL AR LL LR S H'.split():
            m=P==q
            if m.any(): print('   ',q,b['pos'][m].min(0).round(3),b['pos'][m].max(0).round(3),m.sum())
        print('    bones',sorted(set(own.tolist())))
