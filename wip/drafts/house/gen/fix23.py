R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('src/plan_great_roads.rs',[
('''    pub fn awake(&self) -> bool {
        self.within != Nobody
    }''','''    pub fn awake(&self) -> bool {
        self.within != Nobody
    }
    /// At which box of its road limbs come on to the table that are nobody's any more: at the first machine with a flap behind it that shakes hands, if there is anything for it to do. (And with the Glovers always: whatever is made there is
    /// made of a hand, and that has to lie on the table from the beginning.)
    pub fn hands(&self) -> Option<&'static str> {
        const FLAPS: [&str; 5] = ["clasp.b", "clasp.c", "clasp.e", "clasp.f", "clasp.g"];
        road(self.road)?.boxes.iter().zip(self.stops).find(|(b, o)| FLAPS.contains(&b.station) && (!o.is_empty() || self.road == 7)).map(|(b, _)| b.station)
    }'''),
])
edit('src/works_great.rs',[
('first("husk").is_none_or(|s| lies(s) > 0) && (m.awake() && r != 6 || first("clasp").is_none_or(|s| lies(s) >= m.things as usize))','first("husk").is_none_or(|s| lies(s) > 0) && (m.awake() && r != 6 || m.hands().is_none_or(|s| lies(s) >= m.things as usize))'),
('''        if !o.is_empty() {
            if !ordered || d.has & 0b1100 == 0 { things.extend(k.queue(1, any).into_iter().take(m.things as usize)); }
''','''        if m.hands() == Some(post.id) && (!ordered || d.has & 0b1100 == 0) { things.extend(k.queue(1, any).into_iter().take(m.things as usize)); }
        if !o.is_empty() {
'''),
('        if o.is_empty() && !gets_off && !rest { k.lets_by(t, t0); return; }','        if o.is_empty() && !gets_off && !rest && things.is_empty() { k.lets_by(t, t0); return; }'),
])
edit('src/toy_great.rs',[
('''    /// are on the ring on 0 and on the river; how many wait.
    pub fn glance(&self) -> [usize; 12] {''','''    /// are on the ring on 0 and on the river; how many wait; and in how many boxes of the roads there is a table.
    pub fn glance(&self) -> [usize; 13] {'''),
('return [0; 12] };','return [0; 13] };'),
('self.lines.iter().sum::<u32>() as usize + self.wants.len(),\n        ]','''self.lines.iter().sum::<u32>() as usize + self.wants.len(),
            f.toks.iter().filter(|t| t.c.0.what == What::Work && match t.at { Where::On(w) => q.goes_with(w).is_some() && matches!(g.ways[w as usize].from, End::At(_)), Where::In(s) => q.stands_in(s).is_some(), _ => false }).count(),
        ]'''),
("pub const GLANCE: [&'static str; 12]","pub const GLANCE: [&'static str; 13]"),
('"behind the little doors", "wait at the scales"];','"behind the little doors", "wait at the scales", "tables on the roads"];'),
])
edit('examples/balance.rs',[('    much: [[f32; 2]; 12],','    much: [[f32; 2]; 13],')])
t=open(R+'src/works_great.rs').read()
for a,b in [('let mut sum = [0usize; 12];','let mut sum = [0usize; 13];'),('let [there, wheels, .., river, _, _] = sum.map(|s| s as f32 / 90.0);','let [there, wheels, .., river, _, _, _] = sum.map(|s| s as f32 / 90.0);')]:
    assert t.count(a)==1,a; t=t.replace(a,b)
open(R+'src/works_great.rs','w').write(t)
P='/tmp/claude-0/s/988394540130/scratchpad/house/lab2/src/bin/hour.rs'
t=open(P).read(); t=t.replace('[[0f32; 2]; 12]','[[0f32; 2]; 13]'); open(P,'w').write(t)
P='/tmp/claude-0/s/988394540130/scratchpad/house/lab3/src/bin/laid.rs'
t=open(P).read(); t=t.replace('[0f32; 12]','[0f32; 13]'); open(P,'w').write(t)
