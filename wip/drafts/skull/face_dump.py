import struct,sys,zlib
# the face of every doll, as it is painted, eight times as large; and what is said by its alpha
def u(b,p): return struct.unpack_from('<I',b,p)[0],p+4
def surf(b,p):
    n,p=u(b,p); p+=n*(12+12+8+16+4+4); m,p=u(b,p); p+=m*4; w,p=u(b,p); h,p=u(b,p); px=b[p:p+w*h*4]; p+=w*h*4; return w,h,px,p
out=[]
for d in sys.argv[2:]:
    b=open(f'/tmp/claude-0/s/988394540130/scratchpad/mill/dolls/{d}.doll','rb').read(); p=5
    n,p=u(b,p); rest=[struct.unpack_from('<3f',b,p+12*i) for i in range(n)]; p+=12*n; hh=struct.unpack_from('<f',b,p)[0]; p+=4
    w,h,px,p=surf(b,p); q=p
    n2,_=u(b,p); pos=[struct.unpack_from('<3f',b,p+4+48*i) for i in range(n2)]
    fw,fh,fp,p=surf(b,p); out.append((d,fw,fh,fp))
    print(d,'bones',n,'head_h %.3f'%hh,'body tex',w,h,'face tex',fw,fh,'face y %.3f..%.3f x %.3f..%.3f z %.3f'%(min(v[1] for v in pos),max(v[1] for v in pos),min(v[0] for v in pos),max(v[0] for v in pos),min(v[2] for v in pos)))
k=8
W=max(o[1] for o in out)*k*2; H=sum(o[2] for o in out)*k
img=bytearray(W*H*3); y0=0
for d,w,h,px in out:
    for y in range(h*k):
        for x in range(w*k):
            i=((y//k)*w+x//k)*4; o=((y0+y)*W+x)*3; img[o:o+3]=px[i:i+3]
            a=px[i+3]; o=((y0+y)*W+x+W//2)*3; img[o:o+3]=bytes((a,a if a<250 else 0,255-a))
    y0+=h*k
raw=b''.join(b'\0'+bytes(img[y*W*3:(y+1)*W*3]) for y in range(H))
def ch(t,d): c=struct.pack('>I',len(d))+t+d; return c+struct.pack('>I',zlib.crc32(t+d))
open(sys.argv[1],'wb').write(b'\x89PNG\r\n\x1a\n'+ch(b'IHDR',struct.pack('>IIBBBBB',W,H,8,2,0,0,0))+ch(b'IDAT',zlib.compress(raw))+ch(b'IEND',b''))
