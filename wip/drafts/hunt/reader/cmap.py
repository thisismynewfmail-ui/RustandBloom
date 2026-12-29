import struct,glob,os,sys
def cmap(p):
    d=open(p,'rb').read(); n=struct.unpack('>H',d[4:6])[0]; T={}
    for i in range(n):
        t,c,o,l=struct.unpack('>4sIII',d[12+16*i:28+16*i]); T[t]=(o,l)
    o=T[b'cmap'][0]; k=struct.unpack('>H',d[o+2:o+4])[0]; s=set()
    for i in range(k):
        pid,eid,off=struct.unpack('>HHI',d[o+4+8*i:o+12+8*i]); q=o+off; f=struct.unpack('>H',d[q:q+2])[0]
        if f==4:
            sc=struct.unpack('>H',d[q+6:q+8])[0]//2
            e=struct.unpack('>%dH'%sc,d[q+14:q+14+2*sc]); st=struct.unpack('>%dH'%sc,d[q+16+2*sc:q+16+4*sc])
            for a,b in zip(st,e):
                if a!=0xffff: s.update(range(a,b+1))
        elif f==12:
            g=struct.unpack('>I',d[q+12:q+16])[0]
            for j in range(g):
                a,b,_=struct.unpack('>III',d[q+16+12*j:q+28+12*j]); s.update(range(a,b+1))
    return s
want='¤éäÉ’ü·à‘ö°è×êßâ“”ôÀ—±…ëîïûÜŒœ–„‚•Î₵♥→½¼№🤖'
for f in sorted(glob.glob(sys.argv[1]+'/*.ttf')):
    s=cmap(f); print(os.path.basename(f),len(s),'lacks:',' '.join(c for c in want if ord(c) not in s))
