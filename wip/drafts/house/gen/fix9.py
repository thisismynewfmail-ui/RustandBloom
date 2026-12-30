R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('            Car::Cup => self.a_head_goes(g, q, id, &d, at, n),\n','            Car::Cup if at.starts_with("cup@") => self.a_head_goes(g, q, id, &d, at, n),\n'),
('''            "@hang.c" if there < 16 => { self.flow.tok_mut(id).to = Some(hang); "in.hang.c" }
            _ => return g.goes_on(n),''','''            "@hang.c" if there < 16 => { self.flow.tok_mut(id).to = Some(hang); "in.hang.c" }
            // (over the deck straight on: at its end is the cloakroom)
            _ => return g.goes_on(n).or_else(|| g.leads(n, g.st("hang.a"))),'''),
('''            "@furnace.a" => way("in.furnace.a"),
''','''            "@furnace.a" => way("in.furnace.a"),
            // (whoever has been left hanging in the teeth goes round once more)
            "U7" => way("up.w7"),
'''),
('''            // (one fire is fed from below and the other out of the Moon's hand: whichever has less waiting for it)
            "H1" => if self.on(g, "scrap.fire") <= self.on(g, "scrap.heap") + self.flow.kept(g.st("magnet")).count() && self.room(g, "scrap.fire") { "scrap.fire" } else { "scrap.heap" },''','''            // (one fire is fed from below, but only as long as nobody is on their way to its door; and the other out of the Moon's hand)
            "H1" => {
                let door = ["last.fall", "last.steps", "floor.fire", "in.furnace.a"].iter().map(|w| self.on(g, w)).sum::<usize>();
                let heap = self.on(g, "scrap.heap") + self.flow.kept(g.st("magnet")).count();
                if self.room(g, "scrap.fire") && (door == 0 && self.on(g, "scrap.fire") < 4 && heap > 3 || heap > 24) { "scrap.fire" } else { "scrap.heap" }
            }'''),
('''    /// Which of the two mouths in the lane something is tipped into: whichever has less in it. None, if both have enough.
    pub fn is_tipped_into(&self, g: &Graph) -> Option<Tr> {
        ["a", "b"].iter().map(|u| (self.flow.kept(g.st(&format!("hopper.{u}"))).count() + self.on(g, &format!("tip.{u}")), g.tr(&format!("tip.{u}")))).filter(|x| x.0 < 18 && self.flow.room(g, x.1) && self.flow.clear(g, x.1)).min().map(|x| x.1)
    }''','''    /// What is tipped into the mouths in the lane just now, and into which of the two: a load, into whichever has less in it; or, if those on the right wall who take the backs off them have too few, a trunk that is nobody's, into the
    /// one from which there is a way to them. None, if both have enough.
    pub fn is_tipped(&self, g: &Graph) -> Option<(Tr, What)> {
        let free = |u: &str| { let (n, w) = (self.flow.kept(g.st(&format!("hopper.{u}"))).count() + self.on(g, &format!("tip.{u}")), g.tr(&format!("tip.{u}"))); (n < 18 && self.flow.room(g, w) && self.flow.clear(g, w)).then_some((n, w)) };
        let trunks = self.flow.toks.iter().filter(|t| { let d = t.c.slip(); d.what == What::Trunk && !d.framed && !matches!(t.at, Where::On(w) if g.ways[w as usize].id == "trunks") }).count();
        if let Some((_, w)) = free("a").filter(|_| trunks < TRUNKS) { return Some((w, What::Trunk)); }
        ["a", "b"].into_iter().filter_map(free).min().map(|x| (x.1, What::Load))
    }'''),
('''/// So long that takes, in beats.
pub const BYS: Ms = 8;''','''/// So long that takes, in beats.
pub const BYS: Ms = 8;
/// So many trunks that are nobody's are on their way to those who take the backs off them.
const TRUNKS: usize = 8;'''),
('''        let Some(t) = k.at(0, |d| matches!(d.what, What::Table | What::Work)) else { return };
''','''        let Some(t) = k.at(0, |d| matches!(d.what, What::Table | What::Work)) else {
            // (whoever has come over the gallery for a table that has gone by meanwhile rides on after ten minutes)
            if let Some(h) = k.at(0, |d| d.what == What::Head && d.looked + 600_000 < self.flow.now) { k.lets_by(h, c0); }
            return;
        };
'''),
])
edit('toy_great.rs',[
('''        if low.load { if let Some(t) = self.w.is_tipped_into(&self.g) { let d = self.load(); let id = self.w.flow.add(Where::Floor, None, Bare(d)); self.w.flow.put(id, t); } }''','''        if low.load { if let Some((t, what)) = self.w.is_tipped(&self.g) { let d = if what == What::Trunk { self.body() } else { self.load() }; let id = self.w.flow.add(Where::Floor, None, Bare(d)); self.w.flow.put(id, t); } }'''),
])
