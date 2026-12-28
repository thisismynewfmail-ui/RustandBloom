# what is in a .doll: sizes, bones, painting; the paintings go to a folder as pictures
import struct, sys, numpy as np
from PIL import Image
def surf(d, o):
    n, = struct.unpack_from('<I', d, o); o += 4
    rec = np.dtype([('p','<f4',3),('n','<f4',3),('uv','<f4',2),('w','<f4',4),('c','u1',4),('b','u1',4)])
    v = np.frombuffer(d, rec, n, o); o += n*rec.itemsize
    m, = struct.unpack_from('<I', d, o); o += 4
    idx = np.frombuffer(d, '<u4', m, o); o += 4*m
    w,h = struct.unpack_from('<II', d, o); o += 8
    px = np.frombuffer(d, 'u1', w*h*4, o).reshape(h,w,4); o += w*h*4
    return v, idx.reshape(-1,3), px, o
def load(f):
    d = open(f,'rb').read(); o = 5
    n, = struct.unpack_from('<I', d, o); o += 4
    rest = np.frombuffer(d,'<f4',3*n,o).reshape(n,3); o += 12*n
    hh, = struct.unpack_from('<f', d, o); o += 4
    body = surf(d,o); face = surf(d, body[3])
    return rest, hh, body, face, len(d)-face[3]
if __name__ == '__main__':
    import glob, os
    out = sys.argv[1]
    for f in sorted(glob.glob('/tmp/claude-0/s/988394540130/scratchpad/mill/dolls/*.doll')):
        rest, hh, body, face, left = load(f)
        name = os.path.basename(f)[:-5]
        v, idx, px, _ = body
        # triangles of the head: by the strongest bone
        top = v['b'][np.arange(len(v)), v['w'].argmax(1)]
        head = np.isin(top, [4,5]+list(range(26,35)))
        t = head[idx].all(1)
        hp = v['p'][idx[t]].reshape(-1,3) - rest[4]
        fv, fi, fpx, _ = face
        fp = fv['p'] - rest[4]
        print(f"{name:10} bones {len(rest)} neck {rest[4].round(3)} head {rest[5].round(3)} head_h {hh:.3f}; body tris {len(idx)}, head tris {t.sum()}, face tris {len(fi)}; painting {px.shape[1]}x{px.shape[0]}, face {fpx.shape[1]}x{fpx.shape[0]}; head box {hp.min(0).round(3)} {hp.max(0).round(3)}; face box {fp.min(0).round(3)} {fp.max(0).round(3)}; left {left}; bones used {sorted(set(top[head].tolist()))}")
        Image.fromarray(fpx).save(f"{out}/{name}_face.png")
        Image.fromarray(px).save(f"{out}/{name}_body.png")
