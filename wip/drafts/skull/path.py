import re
src=open('/tmp/claude-0/s/988394540130/scratchpad/mill/skull/solve.py').read().split("def d2")[0]
exec(src)
H=[60.9,-9.4,21.5,-80.0,-34.0,-24.9,43.4,-3.7,1.9]
def show(n,q): print(n,[[round(v,2) for v in p] for p in pose(q)])
for f in (1,.75,.5,.25,0): show(f,[v*f for v in H])
# spread on the way: hands turned out, elbows out
for out in ([0,0,14,0,0,0,0,-40,0],[0,0,20,0,0,18,0,-55,0],[0,10,0,0,25,0,0,-50,0]):
    for f in (.7,.4): show((f,out),[v*f+o for v,o in zip(H,out)])
