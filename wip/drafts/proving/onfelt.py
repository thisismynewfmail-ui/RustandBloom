import struct,numpy as np,math,sys
sys.path.insert(0,'/tmp/claude-0/s/988394540130/scratchpad/proving')
D='/tmp/claude-0/s/988394540130/scratchpad/mill/wares/'
def load(k):
    d=open(D+k+'.doll','rb').read(); n,=struct.unpack_from('<I',d,5); o=9+12*n+4
    out=[]
    for _ in range(2):
        n,=struct.unpack_from('<I',d,o); o+=4
        dt=np.dtype([('p','<3f4'),('r','V44')]); V=np.frombuffer(d,dt,n,o); o+=n*dt.itemsize
        m,=struct.unpack_from('<I',d,o); o+=4+4*m; w,h=struct.unpack_from('<II',d,o); o+=8+4*w*h
        out.append(V['p'])
    return np.concatenate(out).astype(float)
def R(ax,deg):
    a=math.radians(deg); c,s=math.cos(a),math.sin(a)
    return np.array({'x':[[1,0,0],[0,c,-s],[0,s,c]],'y':[[c,0,s],[0,1,0],[-s,0,c]],'z':[[c,-s,0],[s,c,0],[0,0,1]]}[ax])
along=R('z',-90); side=R('x',90)@along; y=.787+.035; I=np.eye(3)
rows={'sidearm':([-.02,y+.02,0],side,.25),'longeye':([.10,y+.01,0],along,0),'helve':([.12,y,0],side,0),'latchkey':([-.10,y,0],along,.46),'stitch':([-.17,y+.10,0],R('z',math.degrees(-.35)),.46),'stick':([.12,y,0],along,0),'brolly':([-.10,y,0],along,.46),'lantern':([-.17,y+.005,0],R('z',180),.46)}
for k in ['shellback','backbone','hindsight','lodestar','valuer']: rows[k]=([-.17,y,0],I,0)
mine={'helve':([.12,.787+.115,0],along,0),'lantern':([-.17,.787+.085,0],R('z',160),.46),'shellback':([-.17,.787+.10,0],R('y',90)@R('x',90),0),'backbone':([.26,.787+.05,0],along,0),'hindsight':([-.17,.787+.115,0],R('y',-90),0),'lodestar':([-.17,.787+.022,0],I,0),'valuer':([-.17,.787+.115,0],I,0),'sidearm':([-.02,y+.02,0],side,.25),'longeye':([.10,.787+.10,0],along,0),'stick':([.12,.787+.06,0],along,0),'latchkey':([-.10,.787+.055,0],along,.46),'brolly':([-.10,.787+.055,0],along,.46),'stitch':([-.17,y+.10,0],R('z',math.degrees(-.35)),.46)}
for name,t in (('as it is',rows),('proposed',mine)):
    print(name)
    for k,(at,Q,b) in t.items():
        P=load(k)+np.array([0,b,0]); X=P@Q.T+np.array(at)
        lo,hi=X.min(0),X.max(0)
        print(f"  {k:10s} under the felt {0.787-lo[1]:6.3f}   x {lo[0]:6.2f}..{hi[0]:5.2f}  y {lo[1]:5.2f}..{hi[1]:5.2f}  z {lo[2]:6.2f}..{hi[2]:5.2f}")
