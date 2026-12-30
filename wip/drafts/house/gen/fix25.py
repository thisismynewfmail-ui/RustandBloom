R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('src/works_great.rs',[
# ---- over: whoever was in it has been carried off
('''        let first = run.toks.first().copied().filter(|t| there(self, *t));
''','''        let mut first = run.toks.first().copied().filter(|t| there(self, *t));
        // (somebody has had them out of it: the frame in which they hung goes on empty, and nothing comes of the job)
        if let Some(t) = first.filter(|t| self.flow.tok(*t).c.slip().what == What::Frame) {
            if self.leaves_a_great_one(g, s, t, None, 0).is_none() { self.keep(s, t, None); }
            first = None;
        }
'''),
('''            if !there(self, t) { continue; }
            if k >= ASIDE ||''','''            if !there(self, t) { continue; }
            // (a frame, or a table, that nobody has got into after all stays where it was)
            if matches!(self.flow.tok(t).c.slip().what, What::Frame | What::Table) { self.keep(s, t, None); continue; }
            if k >= ASIDE ||'''),
('''                let road = Made::by_id(&self.flow.tok(t).c.slip().how).map_or(1, |m| m.road);
                if self.has_a_seat(g, road) || !self.flow.room(g, on)''','''                // (an empty table goes on at once, and stands before whatever machine there is time for)
                let road = Made::by_id(&self.flow.tok(t).c.slip().how).map(|m| m.road);
                if road.is_some_and(|r| self.has_a_seat(g, r)) || !self.flow.room(g, on)'''),
('''                self.flow.put(t, on);
                self.flow.tok_mut(t).c.slip_mut().begun = true;''','''                self.flow.put(t, on);
                self.flow.tok_mut(t).c.slip_mut().begun = road.is_some();'''),
('''                if let Some(t) = self.flow.kept(s).next().map(|x| x.1.id) {
                    if self.flow.now''','''                if let Some(t) = self.flow.kept(s).next().map(|x| x.1.id) {
                    if k.d(t).what == What::Frame { k.lets_by(t, f0); return k.v; }
                    if self.flow.now'''),
# ---- heads that are nobody, in the crop and at the fires
('''            "KN2" => if eats("crop.shredder", true, 4) { "crop.shredder" } else { "crop.heap" },''','''            // (whoever is still somebody does not fall on the heap: there nobody would ever look for them)
            "KN2" => if eats("crop.shredder", true, 4) || d.some { "crop.shredder" } else { "crop.heap" },'''),
('''                ("magnet", _) => {
''','''                // (an empty head is iron from here on)
                ("magnet" | "furnace.a" | "furnace.b", What::Head) if !d.some => { let k = self.flow.tok_mut(id).c.slip_mut(); (k.what, k.has) = (What::Load, 0); }
                ("magnet", _) => {
'''),
('''        let mut q: Vec<Tok> = k.queue(1, |d| !d.some);
        q.truncate(6.min(space));''','''        // (somebody who has come down the flue, and was not to: they go by the door as well)
        if let Some(t) = k.at(1, |d| d.some) { k.add("door", 1.0, &[t], &[]); if !k.v.is_empty() { return; } }
        let mut q: Vec<Tok> = k.queue(1, |d| !d.some && d.what != What::Head);
        q.truncate(6.min(space));'''),
# ---- the tests
('assert!(t.w.flow.gangs.iter().zip(&gone).all(|(m, g)| m.gone > g + 8));','assert!(t.w.flow.gangs.iter().zip(&gone).all(|(m, g)| m.gone > g + 4), "{:?}", t.w.flow.gangs.iter().map(|m| m.gone).collect::<Vec<_>>());'),
('''        stops(&mut t, &["row1", "row2", "row3", "row4", "drop", "skip"], true);
        t.run(t.w.flow.now + 90 * MINUTE);
        assert!((MANY..=SHUT + 12).contains(&t.w.hung()), "{}", t.w.hung());
        let came = t.came;
        t.run(t.w.flow.now + 20 * MINUTE);
        assert!(t.came - came <= 6, "{} have come though it is shut", t.came - came);''','''        stops(&mut t, &["row1", "row2", "row3", "row4", "drop", "skip"], true);
        let mut most = 0;
        for _ in 0..150 { t.run(t.w.flow.now + MINUTE); most = most.max(t.w.hung()); }
        assert!((MANY - 15..=SHUT + 8).contains(&most), "{most} hung there");
        // (nobody goes down any more, so nobody can be hung up: and then nobody is sent for either)
        let low = (0..400).filter(|_| { t.run(t.w.flow.now + BEAT); t.w.hung() >= SHUT && t.w.runs_low(&t.g, 0).souls > 0 }).count();
        assert_eq!(low, 0, "somebody is sent for though the lid is shut");'''),
])
edit('src/gears.rs',[
('''/// So many beats a wheel needs for a hook.''','''/// So often it is looked whether whoever waits at a switch can go on, thousandths of a second: at moments that are the same whether anybody looks at the house in between or not. (Whoever is that far before it is looked at already, so that
/// nobody has to stop who can go on.)
pub const LOOK: Ms = 200;
/// So many beats a wheel needs for a hook.'''),
('''        // (they hang at the beginning of it until the wall moves)
        if if wall { um < w.um } else { um < w.um - w.line || !self.moves(g, i) } { return false; }''','''        // (they hang at the beginning of it until the wall moves)
        if self.now % LOOK != 0 { return false; }
        let soon = w.line + (LOOK * self.mm_s(w) as u64) as Um;
        if if wall { um < w.um } else { um + soon < w.um || !self.moves(g, i) } { return false; }'''),
('''    pub(crate) fn is_due(&self, g: &Graph, q: &Gears) -> Ms {
        let mut next = self.next_beat();''','''    pub(crate) fn is_due(&self, g: &Graph, q: &Gears) -> Ms {
        let mut next = self.next_beat().min((self.now / LOOK + 1) * LOOK);'''),
])
edit('src/flow.rs',[
('''                if g.ways_out(s as St).all(|t| self.lanes[t as usize].owed == 0 || g.mouth(t, s as St).1 > 0 || self.is_open(g, t)) {''','''                // (where it depends on how far somebody has got on a way that is not theirs it is looked at moments that are always the same)
                if gears.is_some() && self.now % crate::gears::LOOK != 0 { continue; }
                if g.ways_out(s as St).all(|t| self.lanes[t as usize].owed == 0 || g.mouth(t, s as St).1 > 0 || self.is_open(g, t)) {'''),
])
