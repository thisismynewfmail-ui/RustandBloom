R='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next2/b/rust/crates/'
def sub(f,a,b):
    s=open(R+f).read()
    if s.count(a)!=1: print('COUNT',s.count(a),f,a[:80]); return
    open(R+f,'w').write(s.replace(a,b))
L='bloom_core/src/life/mill/look.rs'
sub(L,'''    pub with: Vec<With>,
''','''    pub with: Vec<With>,
    /// and those of them whom the one who is looking on has brought there: they know who that is
    pub yours: Vec<Tok>,
''')
sub(L,'''        // ---- whoever stands on a plate has it all with them yet, and is seen to
''','''        let stands = |t: &&Token<Cargo>| matches!(t.at, Where::On(w) if g.ways[w as usize].kind == Kind::Plate);
        let yours = f.toks.iter().filter(stands).filter(|t| t.c.who().and_then(|w| m.page_of(w)).is_some_and(|p| p.by == crate::life::person::PLAYER)).map(|t| t.id).collect();
        // ---- whoever stands on a plate has it all with them yet, and is seen to
''')
W='bloom_godot/src/works_trial.rs'
sub(W,'stations, ways, kept, with, power: f.power,','stations, ways, kept, with, yours: vec![], power: f.power,')
G='bloom_godot/src/works_ways.rs'
sub(G,'''            let you = m.you.here && m.eye.distance(face) < 7.5;
''','''            // (whoever has been brought there by whoever is looking on looks for them, and right across the shaft)
            let yours = h.look.yours.contains(&p.tok);
            let you = m.you.here && m.eye.distance(face) < if yours { 26.0 } else { 7.5 };
''')
sub(G,'''if talks { Eyes::Own } else if let Some(st) = called''','''if talks { Eyes::Own } else if you && yours && q < 0.66 { Eyes::You } else if let Some(st) = called''')
