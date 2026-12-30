import re,os
S='/tmp/claude-0/s/988394540130/scratchpad'
A=S+'/riders/tree/rust/crates/bloom_core/src/anim/'
def lay(src,base,out,leave=()):
    t=open(src).read()
    i=t.find('#[cfg(test)]\nmod tests')
    if i>=0: t=t[:i]
    def sub(m):
        vis,n=m.group(1) or '',m.group(2)
        if n in leave: return ''
        f=base+n+'.rs'
        inner=open(f).read()
        if re.search(r'^(pub(\([^)]*\))? )?mod \w+;',inner,flags=re.M):
            o=S+f'/riders/lab/src/anim_{n}.rs'; lay(f,base+n+'/',o); f=o
        return f'#[path = "{f}"]\n{vis}mod {n};'
    t=re.sub(r'^(pub(?:\([^)]*\))? )?mod (\w+);',sub,t,flags=re.M)
    if not os.path.exists(out) or open(out).read()!=t: open(out,'w').write(t)
lay(A+'mod.rs',A,S+'/riders/lab/src/anim_lab.rs',leave=('beast',))
