import struct,sys
S='/tmp/claude-0/s/988394540130/scratchpad/mill/wares/'
def surf(d,o):
    n,=struct.unpack_from('<I',d,o); o+=4
    st=12+12+8+16+4+4
    P=[struct.unpack_from('<3f',d,o+i*st) for i in range(n)]
    o+=n*st
    m,=struct.unpack_from('<I',d,o); o+=4+4*m
    w,h=struct.unpack_from('<II',d,o); o+=8+4*w*h
    return P,o
for k in sys.argv[1:]:
    d=open(S+k+'.doll','rb').read()
    n,=struct.unpack_from('<I',d,5); o=9+12*n+4
    A,o=surf(d,o); B,o=surf(d,o); P=A+B
    print('==',k,len(P))
    ys=sorted(p[1] for p in P); lo,hi=ys[0],ys[-1]
    N=14
    for i in range(N):
        a=lo+(hi-lo)*i/N; b=lo+(hi-lo)*(i+1)/N
        Q=[p for p in P if a-1e-6<=p[1]<=b+1e-6]
        if Q: print(f"  y {a:6.2f}..{b:6.2f}  x {min(q[0] for q in Q):6.2f} {max(q[0] for q in Q):6.2f}  z {min(q[2] for q in Q):6.2f} {max(q[2] for q in Q):6.2f}  n {len(Q)}")
