R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works.rs',[('            Letter::K => vec![],\n            Letter::D => vec!["furnace"],','            // (nobody is told that in a town works: there is nobody who could make anything of them)\n            Letter::K | Letter::M => vec![],\n            Letter::D => vec!["furnace"],')])
