import os,glob,time,hashlib
S='/tmp/claude-0/s/988394540130/scratchpad/mill'; T='/home/user/RustandBloom/rust/crates/bloom_mill/src/station'
def info(p):
    b=open(p,'rb').read(); return len(b)//1024, b.count(b'\n'), time.strftime('%H:%M',time.gmtime(os.path.getmtime(p))), hashlib.sha1(b).hexdigest(), os.path.getmtime(p)
rows=[]
for t in sorted(glob.glob(T+'/*.rs')):
    n=os.path.basename(t); kb,l,at,h,mt=info(t); v={}
    for p in glob.glob(f'{S}/*/src/station/{n}')+glob.glob(f'{S}/*/*/src/station/{n}'):
        if '/target/' in p: continue
        k=info(p)
        if k[1]<=60 or k[3]==h: continue
        d=os.path.relpath(p,S).split('/src/')[0]
        v.setdefault(k[3],[k[4],k[0],k[1],k[2],[]])[4].append(d)
    s=' ; '.join(f'{x[2]} l {x[3]} in {",".join(x[4])}'+(' NEWER' if x[0]>mt else '') for x in sorted(v.values(),reverse=True)[:4])
    print(f'{n[:-3]:15} tree {l:5} l {at} | {s}')
