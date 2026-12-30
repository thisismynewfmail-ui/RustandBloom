R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('bloom_core/src/life/mill/lives.rs',[('.expect("a switch") as u8;','.expect("a switch") as bloom_mill::flow::Nd;'),('under = Some((far, w as u8, um, p));','under = Some((far, w as bloom_mill::flow::Tr, um, p));')])
edit('bloom_core/src/life/mill/proofs.rs',[('let w = r.below(g.ways.len()) as u8; s.has_the_lever_down','let w = r.below(g.ways.len()) as bloom_mill::flow::Tr; s.has_the_lever_down')])
edit('bloom_godot/src/works_trial.rs',[('            tr: i as u8, id:','            tr: i as bloom_mill::flow::Tr, id:')])
