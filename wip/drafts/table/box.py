import struct,sys,glob,os
def load(f):
    d=open(f,'rb').read(); p=5
    n=struct.unpack_from('<I',d,p)[0]; p+=4+12*n+4
    out=[]
    for _ in range(2):
        m=struct.unpack_from('<I',d,p)[0]; p+=4
        st=12+12+8+16+4+4
        v=[(struct.unpack_from('<3f',d,p+i*st),d[p+i*st+48:p+i*st+52]) for i in range(m)]; p+=m*st
        k=struct.unpack_from('<I',d,p)[0]; p+=4+4*k
        w,h=struct.unpack_from('<2I',d,p); p+=8+4*w*h
        out.append(v)
    return out
for n in sys.argv[1:]:
    b,f=load(f'/tmp/claude-0/s/988394540130/scratchpad/mill/wares/{n}.doll')
    v=[q[0] for q in b+f]
    print(n,len(b),len(f),'x %.2f..%.2f y %.2f..%.2f z %.2f..%.2f'%tuple(x for a in range(3) for x in (min(q[a] for q in v),max(q[a] for q in v))) if v else 'empty')
