# drafts.py: every text file in the builders' private folders that is NOT already in the shared tree with the same content -> pause/drafts/<folder>/...
import os,subprocess,shutil,hashlib,collections
S='/tmp/claude-0/s/988394540130/scratchpad'; R='/home/user/RustandBloom'; O=S+'/pause/drafts'
KIND=('.rs','.gd','.gdshader','.gdshaderinc','.md','.sh','.py','.toml','.json','.js','.txt')
SKIP={'target','.godot','data','pic','pics','bin','out','log','logs','frozen','.git','node_modules','cache'}
def h(b): return hashlib.sha1(b).hexdigest()
have=set()
for base,ds,fs in os.walk(R):
    ds[:]=[d for d in ds if d not in ('.git','target','.godot','bin')]
    for f in fs:
        if f.endswith(KIND):
            try: have.add(h(open(os.path.join(base,f),'rb').read()))
            except OSError: pass
# (and everything that has ever been committed since the last push: an older state of a file in the tree is no draft)
old=set()
for l in subprocess.run(['git','-C',R,'log','--format=','--raw','--no-abbrev','--no-renames','9b61704..HEAD'],capture_output=True,text=True).stdout.split('\n'):
    if '\t' in l and not l.split('\t')[-1].startswith('wip/'): old.add(l.split()[3])   # (what an earlier save has put beside the work does not count)
def blob(b): return hashlib.sha1(b'blob %d\0'%len(b)+b).hexdigest()
shutil.rmtree(O,ignore_errors=True); n=collections.Counter(); size=collections.Counter(); names=collections.defaultdict(list); seen=set()
for d in sorted(os.listdir(S+'/mill'))+['../double']:
    top=os.path.normpath(f'{S}/mill/{d}'); d=os.path.basename(top)
    if not os.path.isdir(top): continue
    for base,ds,fs in os.walk(top):
        ds[:]=[x for x in ds if x not in SKIP and not x.startswith('target')]
        for f in fs:
            p=os.path.join(base,f)
            if not f.endswith(KIND) or os.path.islink(p): continue
            s=os.path.getsize(p)
            if s==0 or s>400_000 or (f.endswith(('.txt','.json')) and s>60_000): continue
            b=open(p,'rb').read(); k=h(b)
            if k in have or blob(b) in old or k in seen: continue
            seen.add(k); q=O+'/'+d+'/'+os.path.relpath(p,top); os.makedirs(os.path.dirname(q),exist_ok=True); shutil.copy2(p,q)
            n[d]+=1; size[d]+=s; names[d].append((os.path.getmtime(p),os.path.relpath(p,top),s))
import time
for d in sorted(n):
    print(f'== {d}: {n[d]} files, {size[d]//1024} KB'); 
    for t,f,s in sorted(names[d],reverse=True)[:9]: print(f'     {time.strftime("%d %H:%M",time.gmtime(t))} {s//1024:4} KB {f}')
print('all:',sum(n.values()),'files',sum(size.values())//1024,'KB')
