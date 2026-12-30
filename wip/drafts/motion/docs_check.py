# the checks of rust/crates/bloom_core/tests/docs.rs, near enough, without building anything: docs_check.py <top>
import os,re,sys
top=sys.argv[1]
def walk(d,ext):
    for r,ds,fs in os.walk(os.path.join(top,d)):
        ds[:]=[x for x in ds if x not in('target','.godot','.git')]
        for f in fs:
            if f.rsplit('.',1)[-1] in ext: yield os.path.join(r,f)
pages={os.path.relpath(p,top):open(p).read() for p in walk('docs',['md'])}
def code(t):
    v=[];b=False
    for l in t.split('\n'):
        if l.lstrip().startswith('```'): b=not b; continue
        if not b: v+=l.split('`')[1::2]
    return v
bases=['','rust/crates/bloom_core/src','rust/crates','rust/crates/bloom_godot/src','rust/crates/bloom_mill/src','rust/crates/bloom_arms/src','godot/scripts','godot/shaders','godot','tools','rust/crates/bloom_core','docs','docs/systems']
def found(n):
    for b in bases:
        p=os.path.join(top,b,n)
        if os.path.exists(p): return os.path.realpath(p)
named={found(c) for t in pages.values() for c in code(t) if c.endswith('.rs')}
lost=[os.path.relpath(p,top) for d in ('rust/crates/bloom_core/src','rust/crates/bloom_godot/src') for p in walk(d,['rs']) if os.path.realpath(p) not in named]
print('files that no page names:',lost)
words=set()
for d in ('rust/crates','godot/scripts','godot/shaders','tools'):
    for p in walk(d,['rs','gd','gdshader','gdshaderinc','py','sh']):
        words|=set(re.split(r'\W+',open(p,errors='replace').read()))
bad=[]
for page,t in pages.items():
    if page.endswith('WRITING_DOCS.md'): continue
    for c in code(t):
        c=c.strip(); ext=c.rsplit('.',1)[-1]
        if ('/' in c and ' ' not in c and not re.search(r'[<*:(]',c)) or (ext in('rs','gd','gdshader','py','sh','bin','lz4','json') and ' ' not in c):
            if not found(c) and not found(c.rstrip('/')) and c not in("world.json","history.json","society.json","economy.json","land.bin","towns.lz4","weather.lz4","life/post.rs","docs/systems/post.md"): bad.append(f'{page}: there is no {c}')
            continue
        head=re.split(r'[(! {<;=\[,]',c)[0]; last=head.split('::')[-1].rsplit('.',1)[-1]
        if len(last)>2 and re.fullmatch(r'\w+',last) and not last[0].isdigit() and last not in words: bad.append(f'{page}: nothing is called {last} (in {c})')
print('names that are not there:'); [print('  ',b) for b in bad if len(sys.argv)<3 or sys.argv[2] in b]
