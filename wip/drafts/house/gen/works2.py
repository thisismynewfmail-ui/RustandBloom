R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('gears.rs',[
('if due(m, k + BELL) { if self.is_ready(g, q, a) { self.gangs[a].bell = true; } else { self.gangs[a].late += 1; } }','if due(m, k + BELL) { if self.is_ready(g, q, a, self.pulse.when(k + BELL)) { self.gangs[a].bell = true; } else { self.gangs[a].late += 1; } }'),
('if !self.is_ready(g, q, a) || !self.is_clear(g, q, a) { self.gangs[a].late += 1; return; }','if !self.is_ready(g, q, a, self.now) || !self.is_clear(g, q, a) { self.gangs[a].late += 1; return; }'),
('''    /// Is everybody done in all its boxes, does everybody hang where they wait, and does its end give?
    pub fn is_ready(&self, g: &Graph, q: &Gears, a: usize) -> bool {''','''    /// Will everybody be done in all its boxes by then, does everybody hang where they wait, and does its end give?
    pub fn is_ready(&self, g: &Graph, q: &Gears, a: usize, by: Ms) -> bool {'''),
('r.posts.iter().all(|s| self.runs(g, *s as usize) && self.posts[*s as usize].run.is_none())','r.posts.iter().all(|s| self.runs(g, *s as usize) && self.posts[*s as usize].run.as_ref().is_none_or(|r| by > self.now && r.long.saturating_sub(r.t) < by - self.now))'),
])
edit('works_great.rs',[
('''        // (the bell goes four beats before the stroke, and everybody has to be done by then)
        let mut left = (left - 5.0) as f32 * beat;''','''        let mut left = (left - 0.7) as f32 * beat;'''),
('''        if let Some(h) = hinge.filter(|_| g.posts[s as usize].floor == -21 && self.until_the_stroke(g, s).is_some_and(|n| n > 96.0)) {
            let k = 40.0 * beat / h.max(4.0);
            if k <= most && (0.7..2.2).contains(&k) { return k; }
        }
        let one = beat * 1000.0 / (crate::score::BEAT * 1000.0);
''','''        let one = beat / crate::score::BEAT;
        if g.posts[s as usize].floor == -21 && self.until_the_stroke(g, s).is_some_and(|n| n > 96.0) {
            // (over there every job is written so that the moment is its twenty-seventh beat: half as long again, and it is the fortieth)
            let k = hinge.map_or(1.5 * one, |h| 40.0 * beat / h.max(4.0));
            if k <= most && (0.7..2.4).contains(&k) { return k; }
        }
'''),
('''            "R7.cross" if through && d.letter == Letter::M && self.may_cross(g, q, d) => way("cross"),''','''            "R7.cross" if through && d.letter == Letter::M && self.may_cross(g, q, d) => way("cross"),
            // (a trunk for somebody who is to be put together again goes the same way, and past the tables)
            "R7.cross" if d.errand == Errand::Rebuild && self.on(g, "cross") < 2 => way("cross"),'''),
('''        let through = !back && self.is_still_to(d).is_none();''','''        let through = !back && d.errand != Errand::Rebuild && self.is_still_to(d).is_none();'''),
])
edit('plinth.rs',[
('''/// The second at which it comes to that in every machine of the right wall: beat twenty-seven of its job.
pub const MOMENT: f32 = 31.5;
''','''/// The second at which it comes to that in every machine of the right wall: beat twenty-seven of its job. These are seconds of the house; a score is written in seconds of its own ([`crate::score::BEAT`]), in which a beat is a little
/// shorter, and drawn out to the beat of the house when it is played.
pub const MOMENT: f32 = 31.5;
const OWN: f32 = crate::score::BEAT / (crate::pulse::LONG as f32 / 1000.0);
'''),
('let k = 1.0 + 0.04 * ((j.seed >> 9 & 0xFF) as f32 / 255.0 - 0.5);','let k = OWN * (1.0 + 0.04 * ((j.seed >> 9 & 0xFF) as f32 / 255.0 - 0.5));'),
('let at = if moment > 0.0 && moment < end { moment } else { end * 0.6 };','let at = if moment > 0.0 && moment * OWN < end { moment * OWN } else { end * 0.6 };'),
])
edit('works.rs',[
('''    pub fn leaves_at(&mut self, g: &Graph, s: St, id: Tok, n: Option<u8>, back: Um) -> Option<Tr> {
''','''    pub fn leaves_at(&mut self, g: &Graph, s: St, id: Tok, n: Option<u8>, back: Um) -> Option<Tr> {
        if g.gears.is_some() { return self.leaves_a_great_one(g, s, id, n, back); }
'''),
('''    pub(crate) fn frame_goes(&mut self, g: &Graph, s: St) {
''','''    pub(crate) fn frame_goes(&mut self, g: &Graph, s: St) {
        if g.gears.is_some() { return self.frame_goes_in_a_great_one(g, s); }
'''),
('''    pub fn through(&mut self, g: &Graph, s: St, id: Tok) {
''','''    pub fn through(&mut self, g: &Graph, s: St, id: Tok) {
        if g.gears.is_some() { return self.through_a_great_one(g, s, id); }
'''),
('''        let (at, framed) = (self.flow.tok(id).at, self.flow.tok(id).c.slip().framed);''','''        let (at, framed, table) = (self.flow.tok(id).at, self.flow.tok(id).c.slip().framed, self.flow.tok(id).c.slip().what == What::Work);'''),
('''Where::In(s) => !matches!(g.posts[s as usize].id, "headline" | "hopper")''','''Where::In(s) => !matches!(g.posts[s as usize].make, "headline" | "hopper")'''),
('''        let c = if framed {
            let mut f = C::default();
            *f.slip_mut() = Docket { what: What::Frame, ..Docket::default() };''','''        let c = if framed || table {
            let mut f = C::default();
            // (and a table for two goes on empty, like a frame)
            *f.slip_mut() = Docket { what: if table { What::Table } else { What::Frame }, ..Docket::default() };'''),
('''    pub fn more_frames(&mut self, g: &Graph, n: usize) -> usize {
''','''    pub fn more_frames(&mut self, g: &Graph, n: usize) -> usize {
        // (in a great house they hang behind the cloakroom like coats)
        if g.gears.is_some() { for _ in 0..n { let f = self.frame(); self.keep(g.st("hang.a"), f, None); } return n; }
'''),
])
edit('flow.rs',[
('''    /// Can one get to a station from the beginning of a way at all?''','''    /// The way on from a switch, for whoever is not called anywhere.
    pub fn goes_on(&self, node: Nd) -> Option<Tr> {
        Some(self.on[node as usize]).filter(|t| *t != NOWAY)
    }
    /// Can one get to a station from the beginning of a way at all?'''),
])
