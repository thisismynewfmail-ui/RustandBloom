R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('flow.rs',[
('''    /// whoever has to wait for what goes past at its end waits so far before that
    pub line: Um,
''','''    /// whoever has to wait for what goes past at its end waits so far before that
    pub line: Um,
    /// it is so short that nobody waits on it: one sets out on it only when the way behind it is free as well
    pub through: bool,
'''),
])
edit('plan.rs',[('car: Car::Any, line: 0, fall: [0; 2],','car: Car::Any, line: 0, through: false, fall: [0; 2],')])
edit('plan_great.rs',[
('mouths: vec![], car, line: 0, fall: [0; 2],','mouths: vec![], car, line: 0, through: false, fall: [0; 2],'),
('''        let w = &mut d.ways[i];
        w.line = line;
        // (on a ring nobody waits but behind somebody else; only where something comes up through it the places behind that are not to be taken, or it could not come up)
        if !main || clear == CLEAR { w.cap = cap.min(places); }''','''        let w = &mut d.ways[i];
        (w.line, w.through) = (line, through);
        // (behind a gate there is one place more than anybody may wait in: it is that of whoever comes up through there)
        if clear == CLEAR { w.cap = cap.min(places.saturating_add(1)); } else if !main { w.cap = cap.min(places); }'''),
])
edit('gears.rs',[
('''    // by station: the gang to which it belongs
    box_of: Vec<u8>,''','''    // by way: whoever comes off a wall comes on to it, and one place on it is always theirs
    theirs: Vec<bool>,
    // by station: the gang to which it belongs
    box_of: Vec<u8>,'''),
('''        let box_of = by(posts,''','''        let theirs = ways.iter().map(|w| matches!(w.from, End::Node(n) if into[n as usize].iter().any(|t: &Tr| gang_of[*t as usize] != NO))).collect();
        let box_of = by(posts,'''),
('into, out, rim, shuts, box_of, order }','into, out, rim, shuts, theirs, box_of, order }'),
('''        if !wall && self.is_shut(q, n) || !self.room(g, to) { return false; }
        if w.car == Car::Any && on.car == Car::Any { return self.clear(g, to); }
        let need = w.pitch.min(on.pitch);
''','''        if !wall && self.is_shut(q, n) || self.space(g, to) <= (!wall && q.theirs[to as usize] && !on.through) as usize { return false; }
        if w.car == Car::Any && on.car == Car::Any { return self.clear(g, to); }
        let need = w.pitch.min(on.pitch) + if on.through { on.um } else { 0 };
'''),
])
