# which pieces hang together in a doll's head, where they are, and what colour
import sys, numpy as np
from read_doll import load
name = sys.argv[1]
rest, hh, body, face, _ = load(f'/tmp/claude-0/s/988394540130/scratchpad/mill/dolls/{name}.doll')
v, idx, px, _ = body
top = v['b'][np.arange(len(v)), v['w'].argmax(1)]
head = np.isin(top, [4,5]+list(range(26,35)))
t = idx[head[idx].all(1)]
p = v['p'] - rest[4]
# join by place
key = {}
def k(i):
    q = tuple((p[i]*2000).round().astype(int)); return key.setdefault(q, len(key))
par = {}
def find(a):
    while par.setdefault(a,a)!=a: par[a]=par[par[a]]; a=par[a]
    return a
for a,b,c in t:
    a,b,c = k(a),k(b),k(c)
    ra=find(a); par[find(b)]=ra; par[find(c)]=find(a)
groups = {}
for n,(a,b,c) in enumerate(t): groups.setdefault(find(k(a)),[]).append(n)
H,W,_ = px.shape
out=[]
for g,tt in groups.items():
    vi = t[tt].reshape(-1)
    q = p[vi]; uv = v['uv'][t[tt]].mean(1)
    col = px[(uv[:,1]*H).astype(int).clip(0,H-1), (uv[:,0]*W).astype(int).clip(0,W-1)][:,:3].mean(0)
    vc = v['c'][vi].mean(0)
    out.append((len(tt), q.min(0).round(3), q.max(0).round(3), col.round().astype(int), vc.round().astype(int), sorted(set(top[vi].tolist())), (uv.min(0).round(2), uv.max(0).round(2))))
out.sort(key=lambda o:-o[0])
print(name, len(t), 'triangles in', len(out), 'groups')
for o in out[:70]: print(o[0], 'lo',o[1],'hi',o[2],'paint',o[3],'tint',o[4],'bones',o[5],'uv',o[6][0],o[6][1])
