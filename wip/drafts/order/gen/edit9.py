import sys
R='/tmp/claude-0/s/988394540130/scratchpad/order/tree/rust/crates/'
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
edit(W+'look.rs',[
 ("""        Some(Look {
            lot: l, house: m.house,""","""        // ---- the tables for two, of a great house, and what its little doors have to show
        let tables = f.toks.iter().filter_map(|t| if let It::Work(w) = &t.c.it { Some((t.id, bloom_mill::plan_great_roads::Made::by_id(&t.c.docket.how).map_or("", |m| m.id), Arc::new((**w).clone()))) } else { None }).collect();
        let show = if bloom_mill::plan::is_great(m.house) { self.shows_at_pickup(l) } else { [0; 4] };
        Some(Look {
            tables, show,
            lot: l, house: m.house,"""),
])
