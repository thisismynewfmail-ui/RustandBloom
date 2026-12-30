import struct,glob,os,sys
def surf(d,o):
    n,=struct.unpack_from('<I',d,o); o+=4
    st=12+12+8+16+4+4
    P=[struct.unpack_from('<3f',d,o+i*st) for i in range(n)]
    o+=n*st
    m,=struct.unpack_from('<I',d,o); o+=4+4*m
    w,h=struct.unpack_from('<II',d,o); o+=8+4*w*h
    return P,m,o,(w,h)
for f in sorted(glob.glob('/tmp/claude-0/s/988394540130/scratchpad/mill/wares/*.doll')):
    b=os.path.basename(f)[:-5]
    if '_' in b and not (len(sys.argv)>1): continue
    d=open(f,'rb').read()
    assert d[:5]==b'DOLL1'
    n,=struct.unpack_from('<I',d,5); o=9
    rest=[struct.unpack_from('<3f',d,o+12*i) for i in range(n)]; o+=12*n+4
    A,m1,o,wh=surf(d,o); B,m2,o,wh2=surf(d,o)
    P=A+B
    lo=[min(p[i] for p in P) for i in range(3)]; hi=[max(p[i] for p in P) for i in range(3)]
    print(f"{b:14s} bones {n:3d} tris {(m1+m2)//3:5d} lo {lo[0]:6.2f} {lo[1]:6.2f} {lo[2]:6.2f}  hi {hi[0]:6.2f} {hi[1]:6.2f} {hi[2]:6.2f}  size {hi[0]-lo[0]:.2f} {hi[1]-lo[1]:.2f} {hi[2]-lo[2]:.2f}  tex {wh} {wh2}")
