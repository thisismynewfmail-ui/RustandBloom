"""hand.py in|out: puts my files and lines into the tree, or takes them out again without touching what others have written meanwhile."""
import sys, os, subprocess, shutil, json
H=os.path.dirname(os.path.abspath(__file__)); R='/home/user/RustandBloom/rust/crates/bloom_core/src'; K=os.path.join(H,'keep')
def files():
    v=[]
    for d,_,f in os.walk(os.path.join(R,'life')):
        for n in f:
            if n.endswith('.rs'): v.append(os.path.relpath(os.path.join(d,n),R))
    return v
if sys.argv[1]=='in':
    shutil.rmtree(K,ignore_errors=True); os.makedirs(K)
    before={f:open(os.path.join(R,f)).read() for f in files()}
    subprocess.run(['python3',os.path.join(H,'patch.py'),os.path.join(R,'life/mill')])
    subprocess.run(['python3',os.path.join(H,'others.py'),R])
    log=[]
    for f in files():
        a=before.get(f); b=open(os.path.join(R,f)).read()
        if a!=b:
            for n,x in (('before',a),('after',b)):
                p=os.path.join(K,n,f); os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w').write(x or '')
            log.append([f, a is None])
    json.dump(log,open(os.path.join(K,'log.json'),'w')); print('in:',', '.join(f for f,_ in log))
elif sys.argv[1]=='more':
    # what I have written since then, on top of what is in already
    import tempfile
    log=json.load(open(os.path.join(K,'log.json'))); have={f for f,_ in log}
    was={f:open(os.path.join(R,f)).read() for f in files()}
    subprocess.run(['python3',os.path.join(H,'patch.py'),os.path.join(R,'life/mill')])
    subprocess.run(['python3',os.path.join(H,'others.py'),R])
    for f in files():
        a=was.get(f); b=open(os.path.join(R,f)).read()
        if a==b: continue
        pa,pb=os.path.join(K,'before',f),os.path.join(K,'after',f)
        for p in (pa,pb): os.makedirs(os.path.dirname(p),exist_ok=True)
        if f not in have:
            open(pa,'w').write(a or ''); open(pb,'w').write(b); log.append([f,a is None]); print('new:',f); continue
        with tempfile.TemporaryDirectory() as t:
            x,y=os.path.join(t,'x'),os.path.join(t,'y'); open(x,'w').write(a or ''); open(y,'w').write(b)
            r=subprocess.run(['git','merge-file','-p',pb,x,y],capture_output=True,text=True)
            if r.returncode==0: open(pb,'w').write(r.stdout); print('more:',f)
            else: print('NOT WRITTEN DOWN:',f)
    json.dump(log,open(os.path.join(K,'log.json'),'w'))
else:
    for f,new in json.load(open(os.path.join(K,'log.json'))):
        t=os.path.join(R,f); a,b=os.path.join(K,'before',f),os.path.join(K,'after',f)
        if new: os.remove(t); print('gone',f); continue
        if open(t).read()==open(b).read(): shutil.copyfile(a,t); continue
        r=subprocess.run(['git','merge-file','-p',t,b,a],capture_output=True,text=True)
        if r.returncode==0: open(t,'w').write(r.stdout); print('merged',f)
        else: print('NOT TAKEN OUT (somebody has written there):',f)
    print('out')
