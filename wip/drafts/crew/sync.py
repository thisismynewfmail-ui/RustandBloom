"""my files and the tree, brought together: what others have written there stays, what I have written goes in. sync.py [file..]; `sync.py base` only notes how the tree is now."""
import subprocess,sys,os,shutil
W='/tmp/claude-0/s/988394540130/scratchpad/mill/crew/'; N=W+'new/'; B=W+'base/'
T='/home/user/RustandBloom/rust/crates/bloom_core/src/life/mill/'
F=['ask','crew','desk','shop','talk','taste','victims','words','lives','loose']
os.makedirs(B,exist_ok=True)
a=sys.argv[1:]
if a==['base']:
    for f in F: shutil.copyfile(T+f+'.rs',B+f+'.rs')
    sys.exit()
for f in a or F:
    n,b,t=N+f+'.rs',B+f+'.rs',T+f+'.rs'
    if not os.path.exists(b): print('no base for',f); continue
    if open(n).read()==open(t).read(): shutil.copyfile(t,b); continue
    r=subprocess.run(['git','merge-file','-p',n,b,t],capture_output=True,text=True)
    if r.returncode!=0: print('CONFLICT in',f,r.returncode); open(W+f+'.conflict','w').write(r.stdout); continue
    theirs=open(t).read()!=open(b).read()
    for p in (n,t,b): open(p,'w').write(r.stdout)
    print('brought together:',f,'(with what others had written)' if theirs else '')
