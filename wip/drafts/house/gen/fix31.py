R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
M='bloom_mill/src/'
edit(M+'plan_great_roads.rs',[
('''    pub fn awake(&self) -> bool {''','''    /// It stands or goes on legs or wheels of its own, and is too large for a door: it waits for whoever has ordered it on a stand in the window.
    pub fn is_large(&self) -> bool {
        self.road == 1 || self.road == 3 || self.id == "roadster"
    }
    pub fn awake(&self) -> bool {'''),
])
edit(M+'plan_great.rs',[
('''pub const PARKED: u16 = 40;
''','''pub const PARKED: u16 = 40;
/// The places at Pickup, as `station::place` has them: the little doors, the stands in the window, and hooks and shelves. What there is no room for in any of them stands behind the wall, where nobody sees it; and so do the tables.
pub const DOORS: std::ops::Range<u16> = 0..24;
pub const STANDS: std::ops::Range<u16> = 24..27;
pub const SHELVES: std::ops::Range<u16> = 27..64;
pub const BEHIND: std::ops::Range<u16> = 64..128;
pub const TABLED: std::ops::Range<u16> = 128..200;
'''),
])
edit(M+'works_great.rs',[
('''use crate::plan_great::{FRAMES, ROWS, TABLES};''','''use crate::plan_great::{BEHIND, DOORS, FRAMES, ROWS, SHELVES, STANDS, TABLED, TABLES};'''),
('''                if let Some(t) = k.at(0, |d| d.what == What::Work) { if self.things_at_pickup(g) < 64 { if let Some(o) = k.add("show", 1.0, &[t], &[(t0, 1)]) { o.kind = 1; } } return k.v; }''','''                // (`many`, as the machine has it: 1, it comes in off the table and goes behind its door; 2, it goes round once more, on an empty one)
                let what = |t: Tok| Made::by_id(&self.flow.tok(t).c.slip().how);
                if let Some(t) = k.at(0, |d| d.what == What::Work) {
                    let (m, door) = (what(t), self.a_door_for(s, what(t)));
                    if self.things_at_pickup(g) < 64 { if let Some(o) = k.add("show", 1.0, &[t], &[(t0, 1)]) { (o.kind, o.place, o.many) = (m.map_or(0, |m| m.kind()), door as u8, 1); } }
                    return k.v;
                }
                let round = self.goes_back(g).map(|x| (x, what(x).map_or(0, |m| m.kind()), match self.flow.tok(x).at { Where::Kept(_, n) => n as u8, _ => 0 }));'''),
('''                    if let Some(x) = self.goes_back(g) { if let Some(o) = k.add("show", 1.0, &[t], &[(t0, 1)]) { o.kind = 2; o.things = vec![(ASIDE, x)]; } return k.v; }''','''                    if let Some((x, kind, place)) = round { if let Some(o) = k.add("show", 1.0, &[t], &[(t0, 1)]) { (o.kind, o.place, o.many, o.things) = (kind, place, 2, vec![(ASIDE, x)]); } return k.v; }'''),
('''                if let Some(t) = parked.filter(|_| self.goes_back(g).is_some() || self.on_ring_0(g) < 22) {
                    let x = self.goes_back(g);
                    if let Some(o) = k.add("show", 1.0, &[t], &[(t0, 1)]) { o.kind = 2; if let Some(x) = x { o.things = vec![(ASIDE, x)]; } }
                }''','''                if let Some(t) = parked.filter(|_| round.is_some() || self.on_ring_0(g) < 22) {
                    if let Some(o) = k.add("show", 1.0, &[t], &[(t0, 1)]) { if let Some((x, kind, place)) = round { (o.kind, o.place, o.many, o.things) = (kind, place, 2, vec![(ASIDE, x)]); } }
                }'''),
('''            k.add(o, 1.0, &[t], &[(t0, 1), (a1, if last { m.things as usize } else { 0 }), (c2, (told && d.some) as usize)]);
            return;''','''            // (`many`: nobody is in it, and nobody has ordered it: it goes by the belt behind)
            if let Some(x) = k.add(o, 1.0, &[t], &[(t0, 1), (a1, if last { m.things as usize } else { 0 }), (c2, (told && d.some) as usize)]) { if last { x.many = 64; } }
            return;'''),
('''    fn a_door_opens(&mut self, g: &Graph, s: St, t: Tok, things: &[(u8, Tok)]) {
        let d = self.flow.tok(t).c.slip().clone();
''','''    fn a_door_opens(&mut self, g: &Graph, s: St, t: Tok, things: &[(u8, Tok)]) {
        let d = self.flow.tok(t).c.slip().clone();
        let door = self.flow.posts[s as usize].run.as_ref().map(|r| r.place);
'''),
('''            let id = self.flow.add(Where::Floor, None, was);
            self.keep(s, id, None);
        } else if''','''            let id = self.flow.add(Where::Floor, None, was);
            // (behind the door that has been opened for it; it is another one only if somebody has put something there meanwhile)
            let door = door.filter(|n| !self.flow.kept(s).any(|k| k.0 == *n)).unwrap_or_else(|| self.a_door_for(s, m));
            self.keep(s, id, Some(door));
        } else if'''),
('''        if self.leaves_a_great_one(g, s, t, Some(0), 0).is_none() { self.keep(s, t, None); }
    }
    /// Oil out of the drains''','''        if self.leaves_a_great_one(g, s, t, Some(0), 0).is_none() { self.parks(s, t); }
    }
    /// Behind which door something will lie, or where in the window: what is large on a stand, and everything else behind a door, on a hook or on a shelf.
    fn a_door_for(&self, s: St, m: Option<&Made>) -> u16 {
        let free = |r: std::ops::Range<u16>| r.into_iter().find(|n| !self.flow.kept(s).any(|k| k.0 == *n));
        if m.is_some_and(|m| m.is_large()) { free(STANDS) } else { free(DOORS).or_else(|| free(SHELVES)) }.or_else(|| free(BEHIND)).unwrap_or(BEHIND.end - 1)
    }
    /// An empty table stands behind the little doors until it is wanted.
    pub(crate) fn parks(&mut self, s: St, t: Tok) {
        let n = TABLED.into_iter().find(|n| !self.flow.kept(s).any(|k| k.0 == *n));
        self.keep(s, t, n);
    }
    /// Oil out of the drains'''),
])
t=open(R+M+'toy_great.rs').read()
a='''        keep(self, "pickup", TABLES - 24, &table);
'''
assert t.count(a)==1
t=t.replace(a,'''        for _ in 0..TABLES - 24 { let id = self.w.flow.add(Where::Floor, None, Bare(Docket { what: What::Table, ..Docket::default() })); self.w.parks(g.st("pickup"), id); }
''')
open(R+M+'toy_great.rs','w').write(t)
