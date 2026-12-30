P='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/gears.rs'
t=open(P).read()
def sub(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a[:90])
    t=t.replace(a,b)
sub('let gone = t.gone + later as u64 + !t.goes as u64 * 0;','let gone = t.gone + later as u64;')
sub('''            End::Node(n) => {
                // (somebody is just going over that switch out of another way)
                if q.into[n as usize].iter().any(|o| *o != t && self.lanes[*o as usize].goes) { return false; }''','''            End::Node(n) => {
                // (somebody is just going over that switch out of another way; or it is shut, and one would stand in it)
                if self.is_shut(q, n) || q.into[n as usize].iter().any(|o| *o != t && self.lanes[*o as usize].goes) { return false; }''')
open(P,'w').write(t)
P='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/flow.rs'
t=open(P).read()
sub('use crate::pulse::Pulse;\n','use crate::gears::{Ask, Gears, March, Step, Turn};\nuse crate::pulse::Pulse;\n')
sub('''    gave: bool,
}
fn is_not''','''    pub(crate) gave: bool,
}
impl Lane {
    /// Whoever is first on it is asked for: once, until somebody asks again.
    pub(crate) fn asks_for(&mut self, id: Tok) -> bool {
        std::mem::replace(&mut self.rang, id) != id
    }
    pub(crate) fn is_asked_again(&mut self) {
        self.rang = 0;
    }
    /// They are over the switch: whoever is next begins from the beginning.
    pub(crate) fn is_let_over(&mut self) {
        (self.turn, self.goes, self.gave, self.rang) = (None, false, false, 0);
    }
}
fn is_not''')
sub('''    #[serde(default, skip_serializing_if = "is_nought")]
    pub(crate) beaten: u64,
}''','''    #[serde(default, skip_serializing_if = "is_nought")]
    pub(crate) beaten: u64,
    #[serde(skip)]
    pub(crate) asks: VecDeque<Ask>,
}''')
sub('power: 255, still: vec![], rush: 0, out: VecDeque::new() }','power: 255, still: vec![], rush: 0, pulse: Pulse::default(), wheels: vec![], gangs: vec![], brake: false, out: VecDeque::new(), beaten: 0, asks: VecDeque::new() }')
sub('    fn at(&self, id: Tok) -> Option<usize> {','    pub(crate) fn at(&self, id: Tok) -> Option<usize> {')
sub('if l.rang == id { l.rang = 0; } }','if l.rang == id { l.rang = 0; } if l.goes || l.turn.is_some() || !self.wheels.is_empty() { self.is_off(t, id); } }')
sub('''    /// Whoever is kept at a station, by place.''','''    /// Whoever has been lifted off such a way was first on it, perhaps, and the place that was kept for them behind the switch is free again; or they hung on a wheel.
    fn is_off(&mut self, t: Tr, id: Tok) {
        self.unhooks(id);
        // (whoever has just been let over has had it taken off them before: then there is nothing here any more)
        let l = &mut self.lanes[t as usize];
        if l.q.first().is_some() && !l.goes { return; }
        let (to, went) = (l.turn.take(), std::mem::take(&mut l.goes));
        l.gave = false;
        if let (Some(to), true) = (to, went) { let o = &mut self.lanes[to as usize].owed; *o = o.saturating_sub(1); }
    }
    /// Whoever is kept at a station, by place.''')
# soonest
sub('''        let mut dt = (self.now / BEAT + 1) * BEAT - self.now;
        for (i, l) in self.lanes.iter().enumerate() {
            if l.q.is_empty() || !self.moves(g, i) { continue; }
            let t = &g.ways[i];
            let s = l.q[0].1;
            if s < t.um { dt = dt.min(((t.um - s) as u64).div_ceil(self.mm_s(t) as u64)); }''','''        let mut dt = (self.now / BEAT + 1) * BEAT - self.now;
        let gears = g.gears.as_deref();
        if let Some(q) = gears { dt = dt.min(self.is_due(g, q)); }
        for (i, l) in self.lanes.iter().enumerate() {
            if l.q.is_empty() || !self.moves(g, i) || gears.is_some_and(|q| q.goes_by_itself(i)) { continue; }
            let t = &g.ways[i];
            let s = l.q[0].1;
            let end = if gears.is_some() { self.as_far_as(t, i) } else { t.um };
            if s < end { dt = dt.min(((end - s) as u64).div_ceil(self.mm_s(t) as u64)); }''')
sub('''    fn advance(&mut self, g: &Graph, dt: Ms) {
        for i in 0..self.lanes.len() {
            if self.lanes[i].q.is_empty() || !self.moves(g, i) { continue; }
            let t = &g.ways[i];''','''    fn advance(&mut self, g: &Graph, dt: Ms) {
        let gears = g.gears.as_deref();
        for i in 0..self.lanes.len() {
            if self.lanes[i].q.is_empty() || !self.moves(g, i) || gears.is_some_and(|q| q.goes_by_itself(i)) { continue; }
            let t = &g.ways[i];
            let end = if gears.is_some() { self.as_far_as(t, i) } else { t.um };''')
sub('''            let by = if t.rigid { by.min(t.um - q[0].1) } else { by };
            let mut ahead = t.um + t.pitch;''','''            let by = if t.rigid { by.min(end.saturating_sub(q[0].1)) } else { by };
            let mut ahead = end + t.pitch;''')
sub('''        self.now += dt;
    }
    /// May whoever''','''        self.now += dt;
        if let Some(q) = gears { self.hangs_them(g, q); }
    }
    /// May whoever''')
sub('fn gap(&self, g: &Graph, i: usize, n: u8, to: Tr) -> bool {\n        let ring = g.ring[n as usize];\n        if ring == NO ||','fn gap(&self, g: &Graph, i: usize, n: Nd, to: Tr) -> bool {\n        let ring = g.ring[n as usize];\n        if ring == NOWAY ||')
sub('''    /// The next thing that happens before `until`; none, and it is that time.
    pub fn next(&mut self, g: &Graph, until: Ms) -> Option<Hap> {
        loop {
            if let Some(h) = self.out.pop_front() { return Some(h); }
            // ---- whatever can go on at a switch goes on; the way with the lower number first
            let mut went = false;
            for i in 0..self.lanes.len() {
                let t = &g.ways[i];''','''    /// The next thing that happens before `until`; none, and it is that time. (In a great house nobody goes on at a switch as long as nobody says by which way: there it is [`crate::works::Works::next`].)
    pub fn next(&mut self, g: &Graph, until: Ms) -> Option<Hap> {
        loop { if let Step::Hap(h) = self.step(g, until)? { return Some(h); } }
    }
    /// The same; or something is asked, and is to be answered before anything else is done.
    pub fn step(&mut self, g: &Graph, until: Ms) -> Option<Step> {
        let gears = g.gears.as_deref();
        loop {
            if let Some(a) = self.asks.pop_front() { return Some(Step::Ask(a)); }
            if let Some(h) = self.out.pop_front() { return Some(Step::Hap(h)); }
            if let Some(q) = gears { if self.on_the_beat(g, q) { continue; } }
            // ---- whatever can go on at a switch goes on; the way with the lower number first
            let mut went = false;
            for i in 0..self.lanes.len() {
                if let Some(q) = gears { went |= self.passes(g, q, i); continue; }
                let t = &g.ways[i];''')
sub('let want = self.tok(id).to.map_or(NO, |s| g.way[n as usize][s as usize]);','let want = self.tok(id).to.map_or(NOWAY, |s| g.way[n as usize][s as usize]);')
sub('let to = if want != NO && (self.room(g, want) || on == NO) { want } else { on };\n                if to == NO ||','let to = if want != NOWAY && (self.room(g, want) || on == NOWAY) { want } else { on };\n                if to == NOWAY ||')
sub('''            if went { continue; }
            // ---- whoever is done with is let out as soon as the ways out are clear''','''            if went || !self.asks.is_empty() { continue; }
            // ---- whoever is done with is let out as soon as the ways out are clear''')
sub('''if g.ways_out(s as St).all(|t| self.lanes[t as usize].owed == 0 || g.mouth(t, s as St).1 > 0 || self.clear(g, t)) {''','''if g.ways_out(s as St).all(|t| self.lanes[t as usize].owed == 0 || g.mouth(t, s as St).1 > 0 || self.is_open(g, t)) {''')
sub('''            for s in 0..self.posts.len() {
                let p = &self.posts[s];
                if p.run.is_none() && !p.asked && self.now >= p.not_before && self.runs(g, s) { self.posts[s].asked = true; self.out.push_back(Hap::Idle(s as St)); }
            }''','''            for s in 0..self.posts.len() {
                // (in a great house on the beat, and the boxes of a row from the last to the first: one after the other, for each has to be rid of whoever was in it before the next one comes)
                let s = gears.map_or(s, |q| q.order[s] as usize);
                let p = &self.posts[s];
                if p.run.is_none() && !p.asked && self.now >= p.not_before && self.runs(g, s) && gears.is_none_or(|q| self.may_begin(q, s)) { self.posts[s].asked = true; self.out.push_back(Hap::Idle(s as St)); }
            }''')
sub('''            let owed = self.posts.iter().filter_map(|p| p.run.as_ref()).flat_map(|r| &r.owes).filter(|t| **t == i as Tr).count();''','''            let owed = self.posts.iter().filter_map(|p| p.run.as_ref()).flat_map(|r| &r.owes).filter(|t| **t == i as Tr).count() + self.lanes.iter().filter(|l| l.goes && l.turn == Some(i as Tr)).count();''')
sub('''                    let w = &g.ways[t as usize];
                    for q in &mut l.q { q.1 = q.1.min(w.um); }''','''                    let w = &g.ways[t as usize];
                    (l.turn, l.goes) = (None, false);
                    for q in &mut l.q { q.1 = q.1.min(w.um); }''')
open(P,'w').write(t)
P='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/gears.rs'
t=open(P).read()
sub('''    pub fn stands_in(&self, s: St)''','''    /// It goes with the walls, or turns: how far along it anybody is is not a matter of how fast it goes.
    pub(crate) fn goes_by_itself(&self, i: usize) -> bool {
        self.gang_of[i] != NO || self.wheel_of[i] != NO
    }
    pub fn stands_in(&self, s: St)''')
open(P,'w').write(t)
P='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/lib.rs'
t=open(P).read()
sub('pub mod fly;\n','pub mod fly;\npub mod gears;\n'); sub('pub mod plan;\n','pub mod plan;\npub mod pulse;\n')
open(P,'w').write(t)
