R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('toy.rs',[
('use crate::flow::{Graph, Hap, Ms, St, Tok, Where, BEAT};','use crate::flow::{Graph, Hap, Ms, St, Tok, Tr, Where, BEAT};'),
('''    pub goods: fn(u64) -> station::Thing,
    pub of: HashMap<Tok, u64>,
}''','''    pub goods: fn(u64) -> station::Thing,
    pub of: HashMap<Tok, u64>,
    /// in a great house: so many wait before each of the two scales; and what has been ordered there
    pub lines: [u32; 2],
    pub wants: Vec<&'static str>,
}'''),
('const DAY: Ms = 2_400_000;','pub(crate) const DAY: Ms = 2_400_000;'),
('let s = Spec { variant: 0, long: p.long, house };','let s = Spec { variant: 0, long: p.long, house: crate::plan::look(house) };'),
('goods: common, of: HashMap::new()','goods: common, of: HashMap::new(), lines: [0; 2], wants: vec![]'),
('        t.morning(frames);\n','        if t.g.gears.is_some() { t.a_great_morning(); } else { t.morning(frames); }\n'),
('    fn dice(&self, a: u64, b: u64) -> f32 {\n        self.w.dice(a, b ^ 0x7077)','    pub(crate) fn dice(&self, a: u64, b: u64) -> f32 {\n        self.w.dice(a, b ^ 0x7077)'),
('    fn soul(&mut self, at: u64) -> Docket {','    pub(crate) fn soul(&mut self, at: u64) -> Docket {'),
('    fn body(&mut self) -> Docket {','    pub(crate) fn body(&mut self) -> Docket {'),
('    fn load(&mut self) -> Docket {','    pub(crate) fn load(&mut self) -> Docket {'),
('.map(|(i, w)| (i as u8, w.um, w.mm_s))','.map(|(i, w)| (i as Tr, w.um, w.mm_s))'),
('    fn beat(&mut self) {\n','    fn beat(&mut self) {\n        if self.g.gears.is_some() { return self.a_great_beat(); }\n'),
('    fn begins(&mut self, s: St, o: Offer) {\n        let post = self.g.posts[s as usize].clone();\n','''    pub(crate) fn begins(&mut self, s: St, o: Offer) {
        let post = self.g.posts[s as usize].clone();
        if o.option == crate::works_great::BY {
            // (they are let by, and nothing is done to them)
            let long = self.w.flow.pulse.beat() * crate::works_great::BYS;
            self.w.begin(&self.g, s, &o, long, vec![], None);
            self.deeds.insert(s, vec![]);
            return;
        }
'''),
('What::Limb | What::Cube | What::Load | What::Ware => (!o.toks.is_empty()) as u8 * 3, What::Frame => 0 };','What::Limb | What::Cube | What::Load | What::Ware => (!o.toks.is_empty()) as u8 * 3, What::Work => who.has, What::Frame | What::Table => 0 };'),
('        let quick = if self.w.rules.full { self.w.quicker(&self.g, s) } else { 1.0 };','''        let hinge = score.cues.iter().find(|c| matches!(c.what, Cue::Deed(Deed::Off(Part::Head, _)))).map(|c| c.t);
        let quick = if self.g.gears.is_some() { self.w.slow(&self.g, s, score.long, hinge) } else if self.w.rules.full { self.w.quicker(&self.g, s) } else { 1.0 };'''),
('        if self.g.posts[s as usize].id == "weigh" { self.arrives(); if self.w.flow.posts[s as usize].run.is_some() { return; } }','''        if self.g.posts[s as usize].id == "weigh" { self.arrives(); if self.w.flow.posts[s as usize].run.is_some() { return; } } else if self.g.posts[s as usize].make == "weigh" { return self.steps_on(s); }'''),
('''        let Some(d) = self.deeds.get(&s).and_then(|v| v.get(n as usize)).map(|d| d.1) else { return };
        let id = self.g.posts[s as usize].id;''','''        let Some(d) = self.deeds.get(&s).and_then(|v| v.get(n as usize)).map(|d| d.1) else { return };
        let id = self.g.posts[s as usize].make;'''),
('            Did::Off { from, part, is } => self.shares(from, part, is),\n','            Did::Off { from, part, is } => { self.shares(from, part, is); if self.g.gears.is_some() { self.is_wanted(is); } }\n'),
('if k.some && matches!(id, "jaws" | "shredder" | "furnace") {','if k.some && matches!(id, "jaws" | "shredder" | "furnace" | "hat" | "old") {'),
('                ("sorter", Deed::Serve(_)) => if let Some(t) = first {','                ("sorter", Deed::Serve(_)) if self.g.gears.is_some() => if let Some(t) = first { self.is_read(t); },\n                ("sorter", Deed::Serve(_)) => if let Some(t) = first {'),
('        while let Some(h) = self.w.flow.next(&self.g, until) {','        while let Some(h) = self.w.next(&self.g, until) {'),
('                Hap::Over(s) => { self.sum','                Hap::Over(s) => { if self.g.gears.is_some() { self.counts(s); } self.sum'),
])
edit('works.rs',[
('''    pub fn sends_off(&self, g: &Graph, s: St, t: Tok, owes: &[&str], crate_: usize) -> u8 {
''','''    pub fn sends_off(&self, g: &Graph, s: St, t: Tok, owes: &[&str], crate_: usize) -> u8 {
        if g.gears.is_some() { return self.sends_off_in_a_great_one(g, s, t, ["broker.store", "broker.hall"].map(|w| owes.iter().filter(|o| **o == w).count()), crate_); }
'''),
])
edit('works_great.rs',[
('''        let (mut v, mut owes): (Vec<Tok>, Vec<Tr>) = (vec![], vec![]);''','''        let (mut v, mut owes): (Vec<Tok>, [usize; 2]) = (vec![], [0; 2]);'''),
('''            let to = self.sends_off_in_a_great_one(k.g, k.s, t, &owes, full);''','''            let to = self.sends_off_in_a_great_one(k.g, k.s, t, owes, full);'''),
('''            match to { out::STORE => owes.push(wire), out::HALL => owes.push(hall), _ => {} }''','''            match to { out::STORE => owes[0] += 1, out::HALL => owes[1] += 1, _ => {} }'''),
('''        let ways: Vec<(Option<Tr>, usize)> = [wire, hall].into_iter().map(|w| (Some(w), owes.iter().filter(|o| **o == w).count())).collect();
''','''        let ways = [(Some(wire), owes[0]), (Some(hall), owes[1])];
'''),
('''    /// Where he sends something: up the wire, or, if it is somebody, on to the river.
    pub fn sends_off_in_a_great_one(&self, g: &Graph, s: St, t: Tok, owes: &[Tr], crate_: usize) -> u8 {
        use crate::works::out;
        let free = |w: &str| { let w = g.tr(w); self.flow.space(g, w) > owes.iter().filter(|o| **o == w).count() };''','''    /// Where he sends something: up the wire, or, if it is somebody, on to the river; so many are to go by each already.
    pub(crate) fn sends_off_in_a_great_one(&self, g: &Graph, s: St, t: Tok, owes: [usize; 2], crate_: usize) -> u8 {
        use crate::works::out;
        let free = |w: &str| self.flow.space(g, g.tr(w)) > owes[(w == "broker.head") as usize];'''),
])
edit('gears.rs',[
('''        self.gangs = q.gangs.iter().map(|a| March { next: a.every, ..March::default() }).collect();''','''        // (a house may be set going at any hour)
        self.beaten = self.pulse.last(self.now).0;
        self.gangs = q.gangs.iter().map(|a| March { next: (self.beaten / a.every + 1) * a.every, ..March::default() }).collect();'''),
])
edit('lib.rs',[('pub mod toy;\n','pub mod toy;\npub mod toy_great;\n')])
