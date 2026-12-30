# several pictures beside each other: sheet.py out.png cols a.png b.png ..
import sys,struct,zlib
def rd(f):
    b=open(f,'rb').read(); p=8; d=b''
    while p<len(b):
        n,t=struct.unpack('>I4s',b[p:p+8]); c=b[p+8:p+8+n]; p+=12+n
        if t==b'IHDR': w,h=struct.unpack('>II',c[:8])
        if t==b'IDAT': d+=c
    r=zlib.decompress(d); s=w*3; out=[]; last=bytearray(s); q=0
    for y in range(h):
        f=r[q]; l=bytearray(r[q+1:q+1+s]); q+=1+s
        if f==2:
            for i in range(s): l[i]=(l[i]+last[i])&255
        elif f!=0: raise SystemExit('filter %d'%f)
        out.append(bytes(l)); last=l
    return w,h,out
fs=[rd(f) for f in sys.argv[3:]]; cols=int(sys.argv[2]); W=max(f[0] for f in fs); H=max(f[1] for f in fs); rows=(len(fs)+cols-1)//cols
raw=bytearray()
for r in range(rows):
    for y in range(H):
        raw.append(0)
        for c in range(cols):
            i=r*cols+c
            if i<len(fs) and y<fs[i][1]: raw+=fs[i][2][y]+b'\0'*((W-fs[i][0])*3)
            else: raw+=b'\0'*(W*3)
def ch(t,d): c=t+d; return struct.pack('>I',len(d))+c+struct.pack('>I',zlib.crc32(c))
open(sys.argv[1],'wb').write(b'\x89PNG\r\n\x1a\n'+ch(b'IHDR',struct.pack('>IIBBBBB',W*cols,H*rows,8,2,0,0,0))+ch(b'IDAT',zlib.compress(bytes(raw),6))+ch(b'IEND',b''))
