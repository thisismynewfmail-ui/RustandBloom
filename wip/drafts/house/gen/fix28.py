R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
M='bloom_mill/src/'
edit(M+'gears.rs',[
('''//! * **Walls** ([`Gang`], [`March`]). A row down, or a road up: boxes one after the other, and between them ways on which everybody goes on in the same beats of a stroke, all of them or nobody ([`along`]). If one box
//!   is not done the whole of it lets the phrase go by and tries again thirty-two beats later.
''','''//! * **Walls** ([`Gang`], [`March`]). A row down, or a road up: boxes one after the other, and between them ways on which everybody goes on in the same beats of a stroke, all of them or nobody ([`along`]). If one box
//!   is not done the whole of it lets the phrase go by and tries again thirty-two beats later. A table for two leaves its box with the last four beats of the job that is done on it, and comes into the next with the first eight
//!   of that one: so a road starts out four beats after the rows and is home after twelve, and both walls hang, and fall or rise, in the same beats.
'''),
('''pub const HOME: u64 = 24;
pub const AGAIN: u64 = 32;
''','''pub const HOME: u64 = 24;
pub const AGAIN: u64 = 32;
/// The same for a road: so many beats after the rows it starts out, and so many later its tables are at the gates of the next boxes.
pub const AFTER: u64 = 4;
pub const ROAD_HOME: u64 = 12;
'''),
('''    /// so many beats from one stroke to the next
    pub every: u64,
''','''    /// so many beats from one stroke to the next
    pub every: u64,
    /// tables for two go up it, and not frames down
    pub road: bool,
'''),
('''impl Gears {
    /// What there is to be known of it beforehand.
''','''impl Gang {
    /// So many beats after the others it starts out, and so many after that everybody is in their box.
    pub fn after(&self) -> u64 {
        if self.road { AFTER } else { 0 }
    }
    pub fn home(&self) -> u64 {
        if self.road { ROAD_HOME } else { HOME }
    }
    /// With which beat it is due next, if so many have gone by.
    fn next(&self, beaten: u64) -> u64 {
        let n = beaten + self.every - self.after();
        n / self.every * self.every + self.after()
    }
}
impl Gears {
    /// What there is to be known of it beforehand.
'''),
('''/// How far along its way somebody is who goes with a wall, so many beats into the stroke: out to the edge in eight beats; four in which they hang there, and nothing is done; seven metres in two beats, six of them falling and
/// the last on the brake; and in again in eight.
pub fn along(w: &Stretch, beats: f64) -> Um {
''','''/// How far along its way somebody is who goes with a wall, so many beats after it has started out: out to the edge in eight beats; four in which they hang there, and nothing is done; seven metres in two beats, six of them falling and
/// the last on the brake; and in again in eight. A table, which has less far to go, is at the edge in four and in again in two.
pub fn along(w: &Stretch, beats: f64, road: bool) -> Um {
    let [out, hangs, in_] = if road { [4.0, 4.0, 2.0] } else { [8.0, 4.0, 8.0] };
'''),
('''    ((a * ease(beats / 8.0) + f * falls((beats - 12.0) / 2.0) + z * ease((beats - 14.0) / 8.0)).round() as Um).min(w.um)''','''    ((a * ease(beats / out) + f * falls((beats - out - hangs) / 2.0) + z * ease((beats - out - hangs - 2.0) / in_)).round() as Um).min(w.um)'''),
('''        self.gangs = q.gangs.iter().map(|a| March { next: (self.beaten / a.every + 1) * a.every, ..March::default() }).collect();''','''        self.gangs = q.gangs.iter().map(|a| March { next: a.next(self.beaten), ..March::default() }).collect();'''),
('''            if k < m.since + HOME { return; }''','''            if k < m.since + q.gangs[a].home() { return; }'''),
('''        let due = |m: &March, k: u64| k >= m.next || m.hurry > 0 && k >= m.since + m.hurry;
        if (k + SHUT) % AGAIN == 0 {''','''        let due = |m: &March, k: u64| k >= m.next || m.hurry > 0 && k >= m.since + m.hurry;
        let after = q.gangs[a].after();
        if (k + SHUT) % AGAIN == after {'''),
('''        } else if (k + BELL) % AGAIN == 0 && self.gangs[a].shut {''','''        } else if (k + BELL) % AGAIN == after && self.gangs[a].shut {'''),
('''        } else if k % AGAIN == 0 && self.gangs[a].bell {''','''        } else if k % AGAIN == after && self.gangs[a].bell {'''),
('''            let every = q.gangs[a].every;
            let m = &mut self.gangs[a];
            (m.since, m.moving, m.shut, m.next, m.gone) = (k, true, false, (k / every + 1) * every, m.gone + 1);''','''            let next = q.gangs[a].next(k);
            let m = &mut self.gangs[a];
            (m.since, m.moving, m.shut, m.next, m.gone) = (k, true, false, next, m.gone + 1);'''),
('''x.1 = x.1.max(along(&g.ways[*t as usize], beats - m.since as f64)); }''','''x.1 = x.1.max(along(&g.ways[*t as usize], beats - m.since as f64, q.gangs[a].road)); }'''),
])
edit(M+'plan_great.rs',[
('every: ROWS[gangs.len()].2, gates: vec![] })','every: ROWS[gangs.len()].2, road: false, gates: vec![] })'),
('every: 128, gates: vec![] })','every: 128, road: true, gates: vec![] })'),
])
edit(M+'plan_great_roads.rs',[
('''    pub fn awake(&self) -> bool {''','''    /// Its number in the list, counted from 1: as the machines of the right wall are told it ([`crate::station::Job::kind`]).
    pub fn kind(&self) -> u8 {
        MADE.iter().position(|m| m.id == self.id).map_or(0, |i| i as u8 + 1)
    }
    pub fn awake(&self) -> bool {'''),
])
edit(M+'works_great.rs',[
('''use crate::gears::{Ask, Gears, Step, HOME};''','''use crate::gears::{Ask, Gears, Step, AFTER, HOME, ROAD_HOME};'''),
('''use crate::station;
''','''use crate::station::{self, cradle::{self, with}};
'''),
('''        let one = beat / crate::score::BEAT;
        if g.posts[s as usize].floor == -21 && self.until_the_stroke(g, s).is_some_and(|n| n > 96.0) {
            // (over there every job is written so that the moment is its twenty-seventh beat: half as long again, and it is the fortieth)
            let k = hinge.map_or(1.5 * one, |h| 40.0 * beat / h.max(4.0));
            if k <= most && (0.7..2.4).contains(&k) { return k; }
        }
        [2.0, 1.5, 4.0 / 3.0, 1.0, 0.75, 2.0 / 3.0].iter().map(|r| r * one).find(|r| *r <= most).unwrap_or(most.max(0.4))
''','''        let one = beat / crate::score::BEAT;
        let post = &g.posts[s as usize];
        if post.floor == -21 && self.until_the_stroke(g, s).is_some_and(|n| n > 96.0) {
            // (over there every job is written so that the moment is its twenty-seventh beat from when the table stands)
            let k = match hinge {
                _ if stands_a_table(post.make) => (64 - AFTER - ROAD_HOME) as f32 * beat / (cradle::COMES + 27.0 * crate::score::BEAT),
                Some(h) => (64 - HOME) as f32 * beat / h.max(4.0),
                None => 1.5 * one,
            };
            if k <= most && (0.7..2.4).contains(&k) { return k; }
        }
        let list = [2.0, 1.5, 4.0 / 3.0, 1.0, 0.75, 2.0 / 3.0].map(|r| r * one);
        // (a hair too long for the stroke: then it is a hair quicker, and no more than that)
        if (0.9 * one..one).contains(&most) { return most; }
        list.into_iter().find(|r| *r <= most).unwrap_or(most.max(0.4))
'''),
('''        if let Some(x) = slot { x.things = things.iter().enumerate().map(|(i, t)| (ASIDE + i as u8, *t)).collect(); x.kind = stop + 1; }''','''        if let Some(x) = slot {
            x.things = things.iter().enumerate().map(|(i, t)| (ASIDE + i as u8, *t)).collect();
            let (right, left) = (Part::ArmR.bit() & d.has != 0, Part::ArmL.bit() & d.has != 0);
            for (is, bit) in [(gets_off, with::HEAD_OFF), (rest, with::REST_OFF), (sits, with::HEAD_ON), (blank, with::BLANK_OFF), (m.things > 1, with::BOTH), (left && !right, with::LEFT)] { if is { x.many |= bit; } }
        }'''),
('''fn table_make(''','''/// Whoever is worked on there sits at a table for two, and that comes and goes in the first beats and the last of the job ([`cradle`]).
pub fn stands_a_table(make: &str) -> bool {
    matches!(make, "usher" | "husk" | "last" | "clasp" | "rasp" | "crossing" | "fitting" | "harp" | "saddler" | "parlour" | "round" | "proof" | "graver")
}
fn table_make('''),
])
