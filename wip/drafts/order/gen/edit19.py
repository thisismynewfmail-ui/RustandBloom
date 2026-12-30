import sys
R='/tmp/claude-0/s/988394540130/scratchpad/copy/order/rust/crates/'
def edit(name, pairs):
    p=R+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
W='bloom_core/src/life/mill/'
edit(W+'roads.rs',[
 ("""steel: self.is_the_black_house(l), set: 2, grade: 4, ..Default::default()
        };
        Some(page.drawn(w.step))""","""steel: self.is_the_black_house(l), set: if k.id == "brolly" { 0 } else { 2 }, grade: 4, ..Default::default()
        };
        // (shut, it lies from corner to corner; open it would be wider than the table)
        Some(page.drawn(w.step))"""),
])
edit('bloom_core/src/life/wrought/mod.rs',[
 ("""        let page = Wrought {
            no, kind: w.id.into(), works: m.works,""","""        // (the same eight that were hers before: whoever knew them knows them in another room)
        let notes = match (of, r.next_u64() as u32) { (0, any) => any, (id, _) => id };
        let page = Wrought {
            no, kind: w.id.into(), works: m.works,"""),
 ("""feels, notes: r.next_u64() as u32,""","""feels, notes,"""),
])
edit(W+'look.rs',[
 ("""    /// the works' own clock, in seconds: it stands still while the world does
    pub now: f64,
""","""    /// the works' own clock, in seconds: it stands still while the world does; and how it beats
    pub now: f64,
    pub pulse: bloom_mill::pulse::Pulse,
"""),
 ("""            tables, show,
""","""            tables, show, pulse: f.pulse,
"""),
])
edit('bloom_godot/src/mill_band.rs',[
 ("""    if is_great(h.house) { Pulse::default() } else { Pulse::new(TOWN) }""","""    if is_great(h.house) { h.look.pulse } else { Pulse::new(TOWN) }"""),
])
print('ok')
