# the tests of the book (tests/docs.rs), without a compiler: python3 docs.py <top of a tree>
import os,re,sys
T=sys.argv[1]
def walk(d,ext):
    for r,ds,fs in os.walk(os.path.join(T,d)):
        ds[:]=[x for x in ds if x not in('target','.godot','.git')]
        for f in fs:
            if f.rsplit('.',1)[-1] in ext: yield os.path.join(r,f)
pages={os.path.relpath(p,T):open(p).read() for p in walk('docs',['md'])}
def code(t):
    v=[];b=False
    for l in t.split('\n'):
        if l.lstrip().startswith('```'): b=not b; continue
        if not b: v+=l.split('`')[1::2]
    return v
B=['','rust/crates/bloom_core/src','rust/crates','rust/crates/bloom_godot/src','rust/crates/bloom_core','godot','godot/scripts','godot/shaders','tools']
def found(n):
    return any(os.path.exists(os.path.join(T,b,n)) for b in B)
def where(n):
    for b in B:
        p=os.path.join(T,b,n)
        if os.path.exists(p): return os.path.realpath(p)
al={where(c) for t in pages.values() for c in code(t) if c.endswith('.rs')}
for d in ['rust/crates/bloom_core/src','rust/crates/bloom_godot/src']:
    for p in walk(d,['rs']):
        if os.path.realpath(p) not in al: print('no page says what this is for:',os.path.relpath(p,T))
words=set()
for d in ['rust/crates','godot/scripts','godot/shaders','tools']:
    for p in walk(d,['rs','gd','gdshader','gdshaderinc','py','sh']):
        if p.endswith('tests/docs.rs'): continue
        words|={w for w in re.split(r'[^0-9A-Za-z_\u00c0-\uffff]',open(p,errors='replace').read()) if len(w)>1}
made=["world.json","history.json","society.json","economy.json","land.bin","towns.lz4","weather.lz4","life/post.rs","docs/systems/post.md"]
for page,t in pages.items():
    if page.endswith('WRITING_DOCS.md'): continue
    for c in code(t):
        c=c.strip(); ext=c.rsplit('.',1)[-1]
        if '/' in c and ' ' not in c and not any(x in c for x in '<*:(') or ext in("rs","gd","gdshader","py","sh","bin","lz4","json") and ' ' not in c:
            if c not in made and not found(c) and not found(c.rstrip('/')): print(page,'there is no',c)
            continue
        head=re.split(r'[(! {<;=\[,]',c)[0]; last=head.split('::')[-1].split('.')[-1]
        if len(last)>2 and all(x.isalnum() or x=='_' for x in last) and not last[0].isdigit() and last not in words: print(page,'nothing is called',last,'any more (in',c+')')
print('looked at',len(pages),'pages')
