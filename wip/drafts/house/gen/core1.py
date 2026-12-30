R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('bloom_core/src/civ/own/mill/cut.rs',[('Kind::Line => 5.0, Kind::Plate => 6.0 }','Kind::Line => 5.0, Kind::Plate => 6.0, Kind::Drop => 3.4, Kind::Pipe => 4.0 }')])
edit('bloom_core/src/life/mill/routes.rs',[('fn falls_on(&mut self, l: Place, t: u8, it: It, lot: u32) -> Tok {','fn falls_on(&mut self, l: Place, t: bloom_mill::flow::Tr, it: It, lot: u32) -> Tok {')])
edit('bloom_core/src/life/mill/lives.rs',[('fn hangs_at(s: &mut Society, l: Place, way: u8, um: u32, id: Id, by: Id) {','fn hangs_at(s: &mut Society, l: Place, way: bloom_mill::flow::Tr, um: u32, id: Id, by: Id) {')])
edit('bloom_core/src/life/mill/victims.rs',[('g: &bloom_mill::flow::Graph, tok: Tok, node: u8) {','g: &bloom_mill::flow::Graph, tok: Tok, node: bloom_mill::flow::Nd) {')])
edit('bloom_core/src/life/mill/fitted.rs',[
('fn round(g: &Graph) -> Vec<(u8, Um, u32)> {','fn round(g: &Graph) -> Vec<(bloom_mill::flow::Tr, Um, u32)> {'),
('!w.id.starts_with("loop")).map(|(i, w)| (i as u8, w.um, w.mm_s)).collect()','!w.id.starts_with("loop")).map(|(i, w)| (i as bloom_mill::flow::Tr, w.um, w.mm_s)).collect()'),
])
edit('bloom_godot/src/works_trial.rs',[
('            What::Frame => Seen::Empty,\n            What::Body | What::Head | What::Cube if d.some','            What::Frame | What::Table => Seen::Empty,\n            What::Body | What::Head | What::Cube | What::Work if d.some'),
('            What::Body | What::Trunk => trunk(d).map_or(Seen::Empty, Seen::Part),','            What::Body | What::Trunk | What::Work => trunk(d).map_or(Seen::Empty, Seen::Part),'),
])
edit('bloom_godot/src/works_ways.rs',[
('        Goes::Rail => Mount::Frame,','        Goes::Rail | Goes::Drop => Mount::Frame,'),
('        Goes::Chute if ways::long_throat(w) => Mount::Cage,','        // (what is blown through a pipe goes unseen, like what falls down a long throat)\n        Goes::Pipe => Mount::Cage,\n        Goes::Chute if ways::long_throat(w) => Mount::Cage,'),
])
