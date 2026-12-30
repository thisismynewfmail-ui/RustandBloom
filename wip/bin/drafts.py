# drafts.py: every text file in the builders' private folders that is NOT already in the shared tree with the same content -> pause/drafts/<folder>/...
import os,subprocess,shutil,hashlib,collections
S='/tmp/claude-0/s/988394540130/scratchpad'; R='/home/user/RustandBloom'; O=S+'/pause/drafts'
KIND=('.rs','.gd','.gdshader','.gdshaderinc','.md','.sh','.py','.toml','.json','.js','.txt')
SKIP={'worlds','npcs','app_userdata','target','.godot','data','pic','pics','bin','out','log','logs','frozen','.git','node_modules','cache'}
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
for d in sorted(os.listdir(S+'/mill'))+['../double']+['../'+x for x in ('order','control','light','proving','pages_lab','motion','music','house','riders','riders_lab','staff_lab','mill_lab') if os.path.isdir(S+'/'+x)]:
    top=os.path.normpath(f'{S}/mill/{d}'); d=os.path.basename(top)
    if not os.path.isdir(top): continue
    for base,ds,fs in os.walk(top):
        ds[:]=[x for x in ds if x not in SKIP and not x.startswith('target')]
        if 'pyvenv.cfg' in fs or any(x.endswith('.dist-info') for x in os.listdir(base)): ds[:]=[]; continue   # (what others have written and pip has fetched is no draft)
        ds[:]=[x for x in ds if x not in ('site-packages','lib64')]
        for f in fs:
            p=os.path.join(base,f)
            if not f.endswith(KIND) or os.path.islink(p): continue
            s=os.path.getsize(p)
            if s==0 or s>400_000 or (f.endswith(('.txt','.json')) and s>60_000): continue
            b=open(p,'rb').read(); k=h(b)
            if k in have or blob(b) in old: continue
            seen.add(k); q=O+'/'+d+'/'+os.path.relpath(p,top); os.makedirs(os.path.dirname(q),exist_ok=True); shutil.copy2(p,q)
            n[d]+=1; size[d]+=s; names[d].append((os.path.getmtime(p),os.path.relpath(p,top),s))
import time
for d in sorted(n):
    print(f'== {d}: {n[d]} files, {size[d]//1024} KB'); 
    for t,f,s in sorted(names[d],reverse=True)[:9]: print(f'     {time.strftime("%d %H:%M",time.gmtime(t))} {s//1024:4} KB {f}')
print('all:',sum(n.values()),'files',sum(size.values())//1024,'KB')

# ---- more places (29 December): what is unfinished in the copies, the hunt for the crash, the talk between the helpers
import glob
def put(src,dst):
    if os.path.isfile(src) and os.path.getsize(src)<400_000: os.makedirs(os.path.dirname(O+'/'+dst),exist_ok=True); shutil.copy2(src,O+'/'+dst)
for c in sorted(os.listdir(S+'/copy')):
    d=S+'/copy/'+c
    if not os.path.isdir(d): continue
    # (against the place in the shared tree that the copy stands on, and not against its own last commit: `takein` and `handin` commit what is in it)
    base=subprocess.run(['git','-C',d,'merge-base','HEAD','claude/keen-planck-53i3h2'],capture_output=True,text=True).stdout.strip() or 'HEAD'
    p=subprocess.run(['git','-C',d,'diff','--binary',base,'--','.',':!godot/bin'],capture_output=True,text=True,errors='surrogateescape').stdout
    if p.strip(): p=f'(on top of {base})\n'+p
    if p.strip(): os.makedirs(f'{O}/copy_{c}',exist_ok=True); open(f'{O}/copy_{c}/changes.patch','w',errors='surrogateescape').write(p)
    for f in subprocess.run(['git','-C',d,'ls-files','--others','--exclude-standard'],capture_output=True,text=True).stdout.split('\n'):
        if f.endswith(KIND) and not f.startswith('target'): put(d+'/'+f,f'copy_{c}/new/{f}')
for pat,to in ((S+'/real/*.sh','hunt/real'),(S+'/real/nan/*.*','hunt/real/nan'),(S+'/real/logs/*.log','hunt/real/logs'),(S+'/play_hunt_real/godot/scripts/drill_real.gd','hunt/real'),(S+'/play_hunt_reader/*.sh','hunt/reader'),(S+'/play_hunt_reader/*.py','hunt/reader'),
               (S+'/play_hunt_reader/logs/*.log','hunt/reader/logs'),(S+'/win/*.sh','hunt/win'),(S+'/win/*.log','hunt/win/logs'),(S+'/leak/bb/*','hunt/black_box'),(S+'/leak/*.sh','leak'),(S+'/leak/*.c','leak'),(S+'/leak/ex','leak'),(S+'/leak/lbx','leak'),
               (S+'/tb/asks.txt','talk'),(S+'/tb/news.txt','talk'),(S+'/tb/owners.txt','talk'),(S+'/tb/banner.txt','talk'),(S+'/tb/after.txt','talk'),(S+'/tb/small.txt','talk'),(S+'/pause/handins.json','talk'),(S+'/notes/metro/*.patch','talk'),(S+'/notes/*.patch','talk'),(S+'/notes/*.tar.gz','talk')):
    for f in glob.glob(pat): put(f,to+'/'+os.path.basename(f))
for f in glob.glob(S+'/play_hunt_reader/g/scripts/*.gd')+glob.glob(S+'/play_hunt_real/godot/scripts/*.gd'):
    b=open(f,'rb').read()
    if h(b) not in have and blob(b) not in old: put(f,'hunt/scripts/'+('reader_' if 'reader' in f else 'real_')+os.path.basename(f))
print('more:',sum(len(fs) for _,_,fs in os.walk(O)),'files altogether')
