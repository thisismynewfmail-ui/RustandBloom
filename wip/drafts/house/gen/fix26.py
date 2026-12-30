R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('src/works_great.rs',[
('''        let on = k.at(0, framed);
''','''        // (somebody has been had out of their frame on the way: it has no business there, and goes on, or home over the deck)
        if post.make != "hang" { if let Some(t) = k.door.iter().map(|x| x.2).find(|t| k.d(*t).what == What::Frame) {
            let out = if post.make == "usher" && f1.is_some() { f1 } else { f0.or(k.out(2, Car::Frame)) };
            k.lets_by(t, out);
            if !k.v.is_empty() { return k.v; }
        } }
        let on = k.at(0, framed);
'''),
('''            // (over the deck straight on: at its end is the cloakroom)
''','''            // (as far as that nobody should have come with an empty one; but from there it gets home as well)
            "T7" => "in.rebuild.a",
            // (over the deck straight on: at its end is the cloakroom)
'''),
])
