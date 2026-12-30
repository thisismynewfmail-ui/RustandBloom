//! A works as it stood on the first morning.
//!
//! It has stood there for a good many years, and nobody in it has only just come. So every works begins with some who hang there ([`Society::is_built`]), and runs from that hour on; and as
//! soon as anybody comes near enough to look, it is as full as it has always been ([`Society::is_full_of_people`]): those who work in it, and those whose heads run its stations; forty
//! and more on the Line (in a small house thirty), a wall of faces, their arms and legs on the pegs next door, a stack of cubes with somebody in most of them. Each of them was somebody's, has a name, and was given up
//! on a certain day for a reason that was written down; and whoever signed goes about in the town.
//!
//! What there was before that, in a world that is older than this, is carried over: whoever stood on the shelves, whoever lay on the belt.
//!
//! All of it is thrown with dice of its own. Those who were born have not changed by a hair, but for somebody whom they knew.

use super::desk::Why;
use super::run::plan_of;
use super::victims::clip;
use super::{built_in, key, Arrival, Bulk, Cargo, Id, It, Mill, Place, Step, Ticket};
use crate::droid::{Berth, Change, Class, Limb, Lump, Past, Seat};
use crate::life::berth::Perch;
use crate::life::made::Draft;
use crate::life::person::{Deed, Memory, Role, PLAYER};
use crate::life::society::Society;
use crate::life::bay::{Ask, Held};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use bloom_mill::flow::{Graph, Kind, Runs, St, Tok, Um, Where};
use bloom_mill::plan;
use bloom_mill::station;
use bloom_mill::works::{Docket, Errand, Letter, Rules, What, Works};
use glam::Vec3;

/// Who runs what: by the name of the station, what they are called there, and what sort of head it is.
const RUNS: &[(&str, &str, Class)] = &[
    ("weigh", "Cashier", Class::Basic), ("tally", "Clerk", Class::Basic), ("receive", "Usher", Class::Fembot), ("sorter", "Auntie", Class::Nandroid), ("interview", "Registrar", Class::Basic),
    ("undoer.a", "Valet", Class::Basic), ("undoer.b", "Dresser", Class::Nandroid), ("header", "Barber", Class::Basic), ("drain", "Count", Class::Basic), ("exam", "Doctor", Class::Nandroid),
    ("wipe", "Reader", Class::Fembot), ("quiet", "Nurse", Class::Nandroid), ("vault", "Librarian", Class::Nandroid), ("hopper", "Cook", Class::Basic), ("shredder", "Twin", Class::Fembot),
    ("cuber", "Packer", Class::Basic), ("furnace", "Stoker", Class::Basic), ("forge", "Smith", Class::Basic), ("magnet", "Crane", Class::Basic), ("broker", "Broker", Class::Basic),
];
/// What somebody is called there whose head runs a station.
pub(super) fn is_run_by(station: &str) -> Option<&'static str> {
    RUNS.iter().find(|r| r.0 == station).map(|r| r.1)
}
/// As what somebody is there who has been there for some time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum As {
    /// in a frame, on the Line
    Hung,
    /// only a head
    Head,
    Cube,
    Plate,
}

impl Society {
    /// Every works there is, that nobody has run yet.
    pub(in crate::life) fn fits_out_the_mills(&mut self) {
        self.works.mills.fitted = true;
        for (l, makes) in self.houses() { if !makes { self.has_a_works(l); } }
    }
    /// One of them, put up on that spot: its frames go round, and somebody is at every lever.
    pub(super) fn is_built(&mut self, l: Place, house: u8) {
        let g = plan_of(house).clone();
        let seed = hash(self.seed, &[l.0 as i64, l.1 as i64, 0x3111]);
        let tier = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier;
        let (dice, oil) = (self.rng.clone(), self.oil.clone());
        (self.rng, self.oil) = (Rng::new(seed ^ 1), Rng::new(seed ^ 2));
        let big = tier >= 2;
        let mut w: Works<Cargo> = Works::new(&g, Rules::of(&g, house, big), seed);
        // ---- the frames: evenly as time goes by, so that nobody ever waits long for one
        let ring = round(&g);
        let all: f64 = ring.iter().map(|r| r.1 as f64 / r.2 as f64).sum();
        let n = plan::frames(house);
        for i in 0..n {
            let t = w.flow.add(Where::Floor, None, Cargo::default());
            let mut x = (i as f64 + 0.35 * w.dice(i as u64, 1) as f64) / n as f64 * all;
            for (k, um, v) in &ring { let long = *um as f64 / *v as f64; if x < long { w.flow.put_at(t, *k, (x * *v as f64) as Um); break; } x -= long; }
        }
        if let Some(s) = g.find("hang") { for _ in 0..5 { let t = w.flow.add(Where::Floor, None, Cargo::default()); w.keep(s, t, None); } }
        // (each has its own quarter of a minute, so that not all of them are looked at in the same breath)
        let now = self.clock.t;
        let seen = now - (self.works.mills.all.len() % 8) as f64 * 0.25;
        let names = [g.posts.iter().map(|p| p.id.to_string()).collect(), g.ways.iter().map(|w| w.id.clone()).collect()];
        self.works.mills.all.push((l, Mill::new(house, w, names, seen)));
        self.works.mills.plans.insert(l, g.clone());
        self.carries_over(l, &g);
        // ---- and some who hang there, and some who are a little further on
        let few = if big { [8, 4, 6] } else { [5, 2, 3] };
        self.have_been_there(l, &g, few, seed);
        (self.rng, self.oil) = (dice, oil);
    }
    /// Somebody has come near enough to look: it is as full as it has always been.
    pub(in crate::life) fn is_full_of_people(&mut self, l: Place) {
        let Some(g) = self.plan_at(l) else { return };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if std::mem::replace(&mut m.full, true) { return; }
        let seed = m.works.seed ^ 0xF011;
        let hung = m.works.waiting(true);
        let count = |s: &str| g.find(s).map_or(0, |s| m.works.flow.kept(s).count());
        let (wall, stack) = (count("vault"), count("stacker"));
        let keeps = |s: &str| g.find(s).map_or(0, |s| g.posts[s as usize].keeps as usize);
        let big = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier >= 2;
        let mut r = Rng::new(seed);
        let want = if big { [r.int(40, 46), (keeps("vault") as i32 * r.int(74, 84)) / 100, r.int(36, 42)] } else { [r.int(28, 34), (keeps("vault") as i32 * r.int(52, 66)) / 100, r.int(18, 26)] };
        let few = [want[0].max(0) as usize - hung.min(want[0] as usize), (want[1] as usize).saturating_sub(wall), (want[2] as usize).saturating_sub(stack)];
        // (and it stays as full as that)
        m.works.rules.keep = Rules::crowded(m.house, big);
        let staff = [m.crew.is_empty(), m.built.is_empty()];
        let (dice, oil) = (self.rng.clone(), self.oil.clone());
        (self.rng, self.oil) = (Rng::new(seed ^ 3), Rng::new(seed ^ 4));
        // (as long as nobody had been near it went without saying that somebody works there)
        if staff[0] { self.hires(l); }
        if staff[1] { self.whoever_runs_it(l, &g); }
        self.have_been_there(l, &g, few, seed);
        self.has_a_number_on_it(l, &mut r);
        (self.rng, self.oil) = (dice, oil);
    }
    /// What hangs on the pegs upstairs, in the Store, has a number on it like everything else in the house: whoever it came off was somebody, with a name, and somebody signed for them and said
    /// why. Of most of them that is all there is left to be asked after.
    fn has_a_number_on_it(&mut self, l: Place, r: &mut Rng) {
        let folk: Vec<Id> = self.mortals(l.0 as usize).filter(|i| *i > PLAYER && { let q = self.p(*i); q.adult(&self.clock) && q.role != Role::Stock }).collect();
        let v: Vec<Lump> = self.lots.get(&l).into_iter().flat_map(|f| f.stock.iter()).filter_map(|s| s.lump.as_deref().copied()).filter(|x| x.limb.soul == 0).collect();
        let now = self.clock.t;
        let Some(g) = self.plan_at(l) else { return };
        for x in v {
            // (one in nine has lost it. It came off the cart, or somebody has cut it off)
            if self.works.mills.at(l).is_none_or(|m| m.off.iter().any(|o| o.0 == x.limb.seed)) || r.chance(0.11) { continue; }
            let days = 1.5 + 30.0 * r.f32() * r.f32();
            let (came, off, end) = (now - days as f64 * DAY, now - 0.8 * days as f64 * DAY, now - 0.7 * days as f64 * DAY);
            let (name, _) = crate::droid::names::of(x.limb.model(), x.limb.class, None, r);
            let by = if !folk.is_empty() && r.chance(0.7) { folk[r.below(folk.len())] } else { 0 };
            let why = Why::ALL[r.weighted(&[2.0, 2.4, 1.6, 0.9, 1.8, 1.0, 0.6])];
            let paid = (x.worth() * r.range(0.5, 1.4)).round().max(3.0);
            let last = g.find(["furnace", "shredder", "jaws"][r.weighted(&[3.0, 2.0, 2.0])]).unwrap_or(0);
            self.works.mills.next_lot += 1;
            let no = self.works.mills.next_lot;
            let head = Limb { soul: 0, ..Limb::new(x.limb.class, x.limb.model, Seat::Head, r.next_u64() as u32) };
            let t = Ticket { no, who: 0, name, head: Some(head), by, why: why.text().into(), when: came, paid, steps: vec![(came, Step::In(paid)), (came + 0.05 * DAY, Step::Hung), (came + 0.1 * DAY, Step::Sorted(Letter::A)), (off, Step::Lost(x.limb.seat)), (off + 0.01 * DAY, Step::HeadOff), (end, Step::Ended(last))], ..Ticket::default() };
            let Some(m) = self.works.mills.at_mut(l) else { return };
            m.turns_a_page(t);
            m.is_off(no, &x);
        }
    }

    // ------------------------------------------------------------- when somebody comes near

    /// The house has been on short time, and here comes somebody: whoever hangs there is where they would be by now if it had not been. At every gate there is somebody, looking in; the crop has
    /// something in it, and so has the heap; and there is a fire.
    pub(in crate::life) fn stands_ready(&mut self, l: Place) {
        let Some(g) = self.plan_at(l) else { return };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let (seed, now) = (m.works.seed ^ 0x57A2D ^ m.works.flow.now, m.works.flow.now);
        m.works.rules.full = true;
        let mut r = Rng::new(seed);
        let (dice, oil) = (self.rng.clone(), self.oil.clone());
        (self.rng, self.oil) = (Rng::new(seed ^ 5), Rng::new(seed ^ 6));
        let posts: Vec<St> = (0..g.posts.len() as St).filter(|s| g.find_way(&format!("in.{}", g.posts[*s as usize].id)).is_some_and(|w| matches!(g.ways[w as usize].kind, Kind::Rail) || g.ways[w as usize].id == "in.furnace") && !matches!(g.posts[*s as usize].id, "hang" | "pegs" | "rebuild")).collect();
        // ---- those who hang on the Line, each before whatever is next for them
        let hung: Vec<Tok> = self.works.mills.at(l).map_or(vec![], |m| m.works.flow.toks.iter().filter(|t| matches!(t.at, Where::On(w) if g.ways[w as usize].main && g.ways[w as usize].kind == Kind::Rail) && t.c.docket.framed && t.c.docket.errand == Errand::None && !matches!(t.c.docket.letter, Letter::K)).map(|t| t.id).collect());
        for t in hung { self.is_before_what_is_next(l, &g, t, &posts); }
        // ---- two who have only just come
        for clips in [&["weigh", "receive", "hang"][..], &["weigh", "receive", "hang", "strip"]] {
            let Some(t) = self.an_empty_frame(l, &g) else { break };
            let (id, lot) = self.somebody_with_a_past(l, l.0, As::Hung, if clips.len() > 3 { 0.05 } else { 0.0 }, &[], &mut r);
            // (whoever hangs has been past the four behind the Intake)
            self.has_nothing_with_them(id);
            let mut d = Docket { framed: true, lot, since: now, looked: now, ..Docket::default() };
            self.reads_the_scales(&It::Soul(id), &mut d);
            clips.iter().for_each(|c| d.clip(c));
            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c = Cargo { docket: d, it: It::Soul(id) }; }
            self.is_there_now(l, t);
            self.is_before_what_is_next(l, &g, t, &posts);
        }
        // ---- and where nobody is, a trunk that is nobody's, as far as it has got
        const FAR: [&[&str]; 5] = [&[], &["undoer", "pull"], &["undoer", "pull", "header"], &["undoer", "pull", "header", "drain"], &["undoer", "pull", "header", "drain", "lamps"]];
        for s in posts.iter().copied() {
            let id = g.posts[s as usize].id;
            if matches!(id, "strip" | "interview" | "furnace" | "book" | "sorter") || !self.is_bare(l, &g, s) { continue; }
            let Some(t) = self.an_empty_frame(l, &g) else { break };
            let mut x = self.a_body_of_nobodys(l, seed ^ (s as u64) << 9);
            self.works.mills.next_lot += 1;
            let mut d = Docket { framed: true, lot: self.works.mills.next_lot, begun: true, since: now, looked: now, ..Docket::default() };
            let Some(m) = self.works.mills.at(l) else { break };
            let there = [Letter::X, Letter::B, Letter::A, Letter::C].into_iter().flat_map(|w| FAR.iter().map(move |c| (w, *c))).find_map(|(w, clips)| {
                let mut y = x;
                if clips.contains(&"pull") { y.on = Default::default(); }
                let mut k = Docket { letter: w, clips: 0, ..d.clone() };
                self.reads_the_scales(&It::Part(y), &mut k);
                clips.iter().for_each(|c| k.clip(c));
                (m.works.next_for(&k).first() == Some(&id)).then_some((k, y))
            });
            let Some((k, y)) = there else { continue };
            (d, x) = (k, y);
            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c = Cargo { docket: d, it: It::Part(x) }; }
            self.is_before_what_is_next(l, &g, t, &posts);
        }
        // ---- scrap in the crop, on the heap and in the bath; and something that is running already
        let Some(m) = self.works.mills.at_mut(l) else { return };
        for (id, n) in [("hopper", 5), ("magnet", 4), ("furnace", 3), ("yard", 3)] {
            let Some(s) = g.find(id) else { continue };
            for _ in m.works.flow.kept(s).count()..n {
                let grams = 26_000 + r.below(30_000) as u32;
                let t = m.works.flow.add(Where::Floor, None, Cargo { docket: Docket { what: What::Load, grams, since: now, looked: now, ..Docket::default() }, it: It::Load(super::Load { of: Bulk::Metal, grams, ..Default::default() }) });
                m.works.keep(s, t, None);
            }
        }
        for id in ["furnace.ladle", "ladle.cast"] {
            let Some(w) = g.find_way(id).filter(|w| m.works.flow.lanes[*w as usize].q.is_empty()) else { continue };
            let grams = 280_000 + r.below(80_000) as u32;
            let t = m.works.flow.add(Where::Floor, None, Cargo { docket: Docket { what: What::Load, grams, since: now, looked: now, ..Docket::default() }, it: It::Load(super::Load { of: Bulk::Metal, grams, hot: true, ..Default::default() }) });
            m.works.flow.put_at(t, w, g.ways[w as usize].um);
        }
        // (they do not all begin at the same breath)
        for p in m.works.flow.posts.iter_mut().filter(|p| p.run.is_none()) { p.not_before = now + (r.f32() * 26_000.0) as u64; }
        (self.rng, self.oil) = (dice, oil);
    }
    /// Is there nobody in a station, and nobody before it?
    fn is_bare(&self, l: Place, g: &Graph, s: St) -> bool {
        let Some(m) = self.works.mills.at(l) else { return false };
        let f = &m.works.flow;
        f.posts[s as usize].run.is_none() && g.find_way(&format!("in.{}", g.posts[s as usize].id)).is_some_and(|w| f.lanes[w as usize].q.is_empty() && f.lanes[w as usize].owed == 0)
    }
    /// An empty frame that goes round, and is not expected anywhere.
    fn an_empty_frame(&self, l: Place, g: &Graph) -> Option<Tok> {
        let m = self.works.mills.at(l)?;
        let v: Vec<Tok> = m.works.flow.toks.iter().filter(|t| t.c.docket.what == What::Frame && matches!(t.at, Where::On(w) if g.ways[w as usize].kind == Kind::Rail && g.ways[w as usize].main)).map(|t| t.id).collect();
        // (there have to be some left for whoever comes)
        (v.len() > 7).then(|| v[v.len() / 2])
    }
    /// Whoever wears that docket stands at the gate of the next station that wants them, if there is nobody there.
    fn is_before_what_is_next(&mut self, l: Place, g: &Graph, t: Tok, posts: &[St]) -> bool {
        self.reads_again(l, t);
        let Some(mut d) = self.works.mills.at(l).and_then(|m| m.works.docket(t)).cloned() else { return false };
        d.begun = true;
        let next: Vec<St> = self.works.mills.at(l).map_or(vec![], |m| m.works.next_for(&d)).into_iter().filter_map(|s| g.find(s)).filter(|s| posts.contains(s)).collect();
        let Some(s) = next.into_iter().find(|s| self.is_bare(l, g, *s)) else { return false };
        let Some(w) = g.find_way(&format!("in.{}", g.posts[s as usize].id)) else { return false };
        let Some(m) = self.works.mills.at_mut(l) else { return false };
        m.works.flow.lift(t);
        m.works.flow.put_at(t, w, g.ways[w as usize].um);
        let k = m.works.flow.tok_mut(t);
        k.to = Some(s);
        k.c.docket.begun = !matches!(g.posts[s as usize].id, "strip" | "sorter");
        self.is_there_now(l, t);
        true
    }

    /// So many on the Line, so many heads, so many in the stack; and what has come off them on the pegs.
    fn have_been_there(&mut self, l: Place, g: &Graph, few: [usize; 3], seed: u64) {
        let mut r = Rng::new(seed ^ 0xBEE);
        let folk: Vec<Id> = self.mortals(l.0 as usize).filter(|i| *i > PLAYER && { let q = self.p(*i); q.adult(&self.clock) && q.role != Role::Stock }).collect();
        // ---- on the Line, in frames that go by empty
        for _ in 0..few[0] {
            let empty: Vec<Tok> = self.works.mills.at(l).map_or(vec![], |m| m.works.flow.toks.iter().filter(|t| t.c.docket.what == What::Frame && matches!(t.at, Where::On(w) if g.ways[w as usize].kind == Kind::Rail && !g.ways[w as usize].id.starts_with("in."))).map(|t| t.id).collect());
            if empty.len() < 6 { break; }
            let t = empty[r.below(empty.len())];
            let days = 0.2 + 4.5 * r.f32() * r.f32();
            let (id, lot) = self.somebody_with_a_past(l, l.0, As::Hung, days, &folk, &mut r);
            let mut d = Docket { framed: true, lot, ..Docket::default() };
            self.reads_the_scales(&It::Soul(id), &mut d);
            for c in ["weigh", "receive", "hang", "strip", "sorter"] { d.clip(c); }
            if r.chance(0.4) { d.clip("gills"); }
            if r.chance(0.3) { d.clip("interview"); }
            d.letter = match self.which_letter(l, &d, id, "full") { Letter::K | Letter::W => Letter::B, x => x };
            let Some(m) = self.works.mills.at_mut(l) else { return };
            let now = m.works.flow.now;
            (d.since, d.looked, d.rounds) = (now, now, (days * 1.7) as u16);
            m.works.flow.tok_mut(t).c = Cargo { docket: d.clone(), it: It::Soul(id) };
            m.writes(lot, self.clock.t - 0.8 * days as f64 * DAY, Step::Hung);
            m.writes(lot, self.clock.t - 0.7 * days as f64 * DAY, Step::Sorted(d.letter));
            self.is_there_now(l, t);
        }
        // ---- on the wall, and in the cups that go round before it
        let (wall, pegs) = (g.st("vault"), g.st("pegs"));
        for k in 0..few[1] {
            let days = 1.0 + 40.0 * r.f32() * r.f32();
            let (id, lot) = self.somebody_with_a_past(l, l.0, As::Head, days, &folk, &mut r);
            let own: Vec<Lump> = self.what_came_off(id, &mut r);
            let mut d = Docket { lot, letter: Letter::H, begun: true, ..Docket::default() };
            self.reads_the_scales(&It::Soul(id), &mut d);
            for c in ["weigh", "receive", "hang", "strip", "sorter", "header", "headline", "exam", "vault"] { d.clip(c); }
            let ago = (days as f64 * DAY * 1000.0 / self.pace.max(1e-3) as f64) as u64;
            let Some(m) = self.works.mills.at_mut(l) else { return };
            let now = m.works.flow.now;
            // (some have been looked at this morning, and some not for a day)
            (d.since, d.looked) = (now.saturating_sub(ago.min(now)), now.saturating_sub((r.f32() * 2_000_000.0) as u64));
            let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Soul(id) });
            let n = (g.posts[wall as usize].keeps as usize).max(1);
            if m.works.flow.kept(wall).count() + 1 < n {
                let place = { let mut p = r.below(n) as u16; for _ in 0..n { if !m.works.flow.kept(wall).any(|k| k.0 == p) { break; } p = (p + 7) % n as u16; } p };
                m.works.keep(wall, t, Some(place));
                m.writes(lot, self.clock.t - 0.6 * days as f64 * DAY, Step::HeadOff);
                m.writes(lot, self.clock.t - 0.55 * days as f64 * DAY, Step::Racked(place));
            } else if let Some(w) = ["ring21.2", "ring21.5", "ring21.7"].iter().find_map(|n| g.find_way(n).filter(|w| m.works.flow.room(g, *w))) { m.works.flow.put(t, w); } else { let s = g.st("yard"); m.works.keep(s, t, None); }
            self.is_there_now(l, t);
            // ---- what came off them hangs next door, as far as there is room
            for x in own {
                let Some(m) = self.works.mills.at_mut(l) else { return };
                m.is_off(lot, &x);
                if m.works.flow.kept(pegs).count() + 4 > g.posts[pegs as usize].keeps as usize * 9 / 10 || k % 3 == 2 && x.limb.seat != Seat::Torso { continue; }
                let mut d = Docket { lot, begun: true, ..Docket::default() };
                self.reads_the_scales(&It::Part(x), &mut d);
                for c in ["undoer", "scullery"] { d.clip(c); }
                let Some(m) = self.works.mills.at_mut(l) else { return };
                (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
                let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Part(x) });
                m.works.keep(pegs, t, None);
            }
        }
        // ---- and at the bottom of it the stack
        let stack = g.st("stacker");
        for k in 0..few[2] {
            let Some(m) = self.works.mills.at(l) else { return };
            if m.works.flow.kept(stack).count() + 2 > g.posts[stack as usize].keeps as usize { break; }
            let days = 0.5 + 25.0 * r.f32() * r.f32();
            // (one in seven has nobody in it: arms and legs, that nobody wanted)
            let (it, lot, how) = if k % 7 == 6 {
                let v = vec![self.a_body_of_nobodys(l, seed ^ k as u64)];
                self.works.mills.next_lot += 1;
                (It::Block(v), self.works.mills.next_lot, "cuber")
            } else {
                let plate = r.chance(0.16);
                let (id, lot) = self.somebody_with_a_past(l, l.0, if plate { As::Plate } else { As::Cube }, days, &folk, &mut r);
                (It::Soul(id), lot, if plate { "mangle" } else { "cuber" })
            };
            let mut d = Docket { what: What::Cube, lot, letter: Letter::C, begun: true, ..Docket::default() };
            self.reads_the_scales(&it, &mut d);
            for c in ["weigh", "receive", "hang", "strip", "sorter", how, "stacker"] { d.clip(c); }
            let Some(m) = self.works.mills.at_mut(l) else { return };
            (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
            let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it });
            m.works.keep(stack, t, None);
            let n = if let Where::Kept(_, n) = m.works.flow.tok(t).at { n } else { 0 };
            m.writes(lot, self.clock.t - 0.7 * days as f64 * DAY, if how == "mangle" { Step::Flat } else { Step::Pressed });
            m.writes(lot, self.clock.t - 0.7 * days as f64 * DAY, Step::Stacked(n));
            self.is_there_now(l, t);
        }
    }
    /// Somebody off the cart: out of a place that has no works, with a slip that somebody has signed there. They wait in the hall.
    pub(super) fn somebody_off_the_cart(&mut self, l: Place, tag: u64) {
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, tag as i64, 0xCA27]));
        let (id, _) = self.somebody_with_a_past(l, l.0, As::Hung, 0.0, &[], &mut r);
        self.has_something_with_them(id);
        let now = self.clock.t;
        let calm = r.chance(0.12);
        self.stands_in_the_hall(l, Arrival { who: id, at: now, calm, ..Arrival::default() });
    }
    /// Somebody off the lorry, that has come from such a town: they were somebody's there until yesterday, or the day before, and whoever has signed goes about there and knows it.
    pub(super) fn is_unloaded(&mut self, l: Place, from: u16, read: bool, r: &mut Rng) {
        let folk: Vec<Id> = if from == l.0 { vec![] } else { self.mortals(from as usize).filter(|i| *i > PLAYER && { let q = self.p(*i); q.adult(&self.clock) && q.role != Role::Stock }).collect() };
        let (id, lot) = self.somebody_with_a_past(l, from, As::Hung, 0.0, &folk, r);
        // (whoever has a letter already has been through their pockets there, or on the way)
        if read { self.has_nothing_with_them(id); } else { self.has_something_with_them(id); }
        let now = self.clock.t;
        let calm = r.chance(0.10);
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)) { t.ticks.off = calm; }
        let mut a = Arrival { who: id, at: now, calm, ..Arrival::default() };
        if read {
            let mut d = Docket::default();
            for c in ["strip", "sorter"] { d.clip(c); }
            (a.letter, a.clips) = ([Letter::A, Letter::H, Letter::B, Letter::C][r.weighted(&[3.0, 2.0, 1.6, 1.6])], d.clips);
            if let Some(m) = self.works.mills.at_mut(l) { m.writes(lot, now, Step::Sorted(a.letter)); }
        }
        self.stands_in_the_hall(l, a);
    }

    /// Who they were, in which town, who gave them up there, when and what for; and how much the house has left of them. Their number in the books, and the one on their docket.
    fn somebody_with_a_past(&mut self, l: Place, from: u16, like: As, days: f32, folk: &[Id], r: &mut Rng) -> (Id, u32) {
        use Role::*;
        let town = &self.land.towns[from as usize];
        let (culture, wealth) = (town.culture, town.wealth);
        let mut class = Class::ALL[r.weighted(&[3.6, 2.6, 3.0, if like == As::Hung { 1.1 } else { 0.7 }, 0.9])];
        if like == As::Plate && class == Class::Labor { class = Class::Basic; }
        let role = *r.pick(match class {
            Class::Nandroid => &[Servant, Servant, Librarian, Nurse, Teacher, Cook][..],
            Class::Fembot => &[Waiter, Keeper, Clerk, Dancer, Barkeep, Nurse, Actor][..],
            Class::Labor => &[Labourer, Miner, Porter][..],
            Class::Misc => &[Caretaker, Gardener, Porter][..],
            Class::Basic => &[Clerk, Porter, Keeper, Caretaker, Courier, Guard, Labourer][..],
        });
        let means = (0.45 * wealth + r.range(-0.2, 1.6)).clamp(0.1, 3.4);
        let at = self.entry(l);
        let id = self.make_android(&Draft { years: r.range(2.0, 24.0), means, ..Draft::new(class, role, l.0, culture) }, at);
        let now = self.clock.t;
        // (whoever has come on a lorry has been on it for a day or two)
        let then = now - (days as f64 + if from != l.0 { r.range(0.4, 2.2) as f64 } else { 0.0 }) * DAY;
        // ---- by whom, and why
        let by = if !folk.is_empty() && r.chance(0.8) { folk[r.below(folk.len())] } else { 0 };
        let why = Why::ALL[r.weighted(&[2.0, 2.4, 1.6, 0.9, 1.8, 1.0, 0.6])];
        let worth: f32 = self.p(id).droid.as_deref().map_or(20.0, |d| d.worth());
        let paid = (worth * r.range(0.14, 0.30)).round().max(2.0);
        let lot = self.opens_a_page(l, id, by, why.text(), paid);
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)) { let came = if days > 0.0 { then } else { now }; (t.when, t.steps) = (came, vec![(came, Step::In(paid))]); }
        // ---- what there is between the two of them
        let fond = r.range(-0.2, 0.7);
        if by != 0 {
            for (a, b, like) in [(id, by, fond - 0.45), (by, id, 0.7 * fond)] {
                let t = self.p_mut(a).tie_mut(b, then);
                (t.like, t.trust, t.known, t.last) = (like.clamp(-1.0, 0.8), (0.6 * like).clamp(-0.8, 0.6), 0.75, then);
            }
        }
        let place = from;
        let q = self.p_mut(id);
        q.role = Role::None;
        q.coins = 0.0;
        q.remember(Memory { when: then, act: Deed::Parted, by, to: id, place, feel: -0.8, sure: 1.0, from: 0, note: String::new() });
        q.mood.fear = r.range(0.25, 0.8) / (1.0 + 0.08 * days);
        q.mood.sadness = r.range(0.2, 0.7);
        q.need.safety = 0.15;
        // (what they had about them has gone up in the baskets, and what was over it)
        if like != As::Hung || days > 0.0 {
            q.bag.slots.iter_mut().for_each(|s| *s = Option::None);
            q.hand = Option::None;
            use crate::body::wardrobe::Slot;
            q.wear.items.retain(|w| !matches!(w.slot(), Slot::Hat | Slot::Back | Slot::Jacket | Slot::Waist | Slot::Neck | Slot::Hands | Slot::FeetOuter));
            q.closet.clear();
            q.dressed = q.outfit_key();
        }
        if let Some(d) = q.droid.as_deref_mut() {
            (d.owner, d.firm, d.price) = (0, Some(l), Option::None);
            d.remember(Past { when: then, what: Change::Sold, seat: Option::None, limb: Option::None, by });
            d.dread = (0.35 + 0.012 * days + r.range(0.0, 0.3)).min(1.0);
            d.charge = if days > 0.0 { r.range(0.05, 0.3) } else { d.charge };
            d.on = !d.head.broken() && r.chance(if like == As::Cube { 0.72 } else { 0.88 });
            if d.head.broken() { d.head.grade = 1; d.on = true; }
        }
        self.drop_errand(id);
        match like {
            As::Hung => {}
            As::Head => {
                let off = then + 0.4 * days as f64 * DAY;
                let q = self.p_mut(id);
                if let Some(d) = q.droid.as_deref_mut() {
                    let g = d.head.grade;
                    if let Some(b) = d.torso { d.remember(Past { when: off, what: Change::Lost, seat: Some(Seat::Torso), limb: Some(b), by: 0 }); }
                    d.head.grade = g.max(1);
                }
                (q.wear, q.closet, q.trunk) = Default::default();
                q.dressed = q.outfit_key();
                let mute = (days / 60.0 + r.range(-0.1, 0.35)).clamp(0.0, 0.9);
                q.perch = Some(Box::new(Perch { since: off, mute, quiet: r.range(0.0, 60.0) * mute, kind: Some(crate::world::props::p::HEAD_SHELF), seen: now, ..Perch::default() }));
            }
            As::Cube | As::Plate => {
                let seed = hash(self.seed, &[id as i64, lot as i64, 0x5EED]) as u32;
                let how = if like == As::Cube { crate::droid::pressed::How::Cube } else { crate::droid::pressed::How::Plate };
                if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
                    d.press(how, Vec3::ZERO, 0.0, seed, then + 0.3 * days as f64 * DAY, 0);
                    d.pressed.iter_mut().for_each(|p| p.lot = Some(lot));
                    d.remember(Past { when: then + 0.3 * days as f64 * DAY, what: Change::Pressed, seat: Some(Seat::Torso), limb: Some(d.head), by: 0 });
                }
            }
        }
        self.p_mut(id).refitted();
        // ---- what goes on in them by now
        let since = then;
        let seen = ["weigh", "porter", "magpie", "rattle", "locks", "receive", "hang", "strip", "sorter", "furnace", "shredder", "jaws", "cuber"].iter().filter(|c| days > 0.0 && (matches!(**c, "weigh" | "porter" | "magpie" | "rattle" | "locks" | "receive" | "hang" | "strip" | "sorter") || r.chance(0.5))).filter_map(|c| clip(c)).fold(0u64, |b, c| b | 1 << c);
        let (hope, gone) = ((0.75 - 0.05 * days + r.range(-0.2, 0.2)).clamp(0.0, 0.9), (0.02 * days + r.range(-0.1, 0.3)).clamp(0.0, 0.95));
        if let Some(m) = self.works.mills.at_mut(l) { let i = m.inside_mut(id, since); (i.since, i.seen, i.hope, i.gone, i.turn) = (since, seen, hope, gone, 5); }
        (id, lot)
    }
    /// The rest of whoever is only a head: it came off them there, and is a grade the worse for it.
    fn what_came_off(&mut self, id: Id, r: &mut Rng) -> Vec<Lump> {
        let Some(d) = self.p_mut(id).droid.as_deref_mut() else { return vec![] };
        let mut v = vec![];
        for s in Seat::LIMBS { if let Some(x) = d.take(s) { if !x.limb.broken() { v.push(x); } } }
        if let Some(x) = d.take(Seat::Torso) { if x.limb.grade >= 2 && r.chance(0.35) { v.push(x); } }
        self.p_mut(id).refitted();
        self.noted(id);
        v
    }

    // ------------------------------------------------------------- those whose heads run it

    /// A house out of a world in which there was no row behind the Intake yet: whoever is to run the last of it is built in there now, and there are two more places to be filled.
    pub(super) fn has_a_row_from_now_on(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        let (built, crew) = (!m.built.is_empty(), !m.crew.is_empty());
        if built { self.by_other_dice(&[l.0 as i64, l.1 as i64, 0xB0118], |s| s.whoever_runs_it(l, g)); }
        if crew { self.hires(l); }
    }
    /// Each station that is run by a head has one, and it is somebody's: they have been at it for years.
    fn whoever_runs_it(&mut self, l: Place, g: &Graph) {
        for (s, post) in g.posts.iter().enumerate() {
            let Runs::Heads(n) = post.runs else { continue };
            // (in a great house there are some who are a part of it, and each of them has a name: `riders.rs`)
            let house = self.works.mills.at(l).map_or(0, |m| m.house);
            let named = |k: u8| super::riders::star(post.id, k).map(|x| (x.given[plan::look(house) as usize], x.class));
            let Some((given, class)) = RUNS.iter().find(|r| r.0 == post.id).map(|r| (r.1, r.2)).or_else(|| named(0)) else { continue };
            if self.works.mills.at(l).is_some_and(|m| m.built.iter().any(|b| b.0 as usize == s)) { continue; }
            let mut twin: Option<Limb> = None;
            for k in 0..n {
                let (given, class) = named(k).unwrap_or((given, class));
                let id = self.one_to_run_it(l, s as St, k, given, class, twin);
                twin = self.p(id).droid.as_deref().map(|d| d.head);
            }
        }
    }
    fn one_to_run_it(&mut self, l: Place, s: St, k: u8, given: &str, class: Class, twin: Option<Limb>) -> Id {
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, s as i64, k as i64, 0xB0117]));
        let culture = self.land.towns[l.0 as usize].culture;
        let at = self.entry(l);
        let id = self.make_android(&Draft { years: r.range(8.0, 34.0), means: 1.6, ..Draft::new(class, Role::None, l.0, culture) }, at);
        let now = self.clock.t;
        let since = now - r.range(200.0, 2600.0) as f64 * DAY;
        let tok = built_in(s, k);
        let q = self.p_mut(id);
        q.given = given.into();
        q.family = format!("H{:02}", s as u32 + 1 + 40 * k as u32);
        q.role = Role::None;
        q.coins = 0.0;
        (q.wear, q.closet, q.trunk) = Default::default();
        q.bag.slots.iter_mut().for_each(|s| *s = None);
        if let Some(d) = q.droid.as_deref_mut() {
            if let Some(b) = d.torso { d.remember(Past { when: since, what: Change::Lost, seat: Some(Seat::Torso), limb: Some(b), by: 0 }); }
            (d.torso, d.limbs) = (None, [None; 4]);
            // (the same face twice, where there are two)
            if let Some(t) = twin { d.head = Limb { soul: id, first: id, ..t }; }
            d.head.grade = d.head.grade.max(2);
            (d.owner, d.firm, d.price, d.berth) = (0, Some(l), None, Berth::Line(key(l), tok));
            (d.on, d.boot, d.charge) = (true, 0.0, 1.0);
            d.govern = d.govern.max(0.75);
            d.dread *= 0.4;
        }
        q.dressed = q.outfit_key();
        q.mood.fear = 0.05;
        q.need.purpose = 0.9;
        q.perch = Some(Box::new(Perch { since, seen: now, ..Perch::default() }));
        q.refitted();
        self.noted(id);
        self.drop_errand(id);
        self.next(id);
        if let Some(m) = self.works.mills.at_mut(l) { m.built.push((s, k, id)); }
        id
    }

    // ------------------------------------------------------------- what there was before

    /// Whoever stood in the racks down there, whoever was waiting for the belt, and what lay on it.
    fn carries_over(&mut self, l: Place, g: &Graph) {
        // ---- on the belt
        let mut heads: Vec<Id> = vec![];
        for (_, x) in self.works.belt.extract_if(.., |b| b.0 == l).collect::<Vec<_>>() {
            match x { crate::life::scrap::Load::Part(x) => { let kg = x.mass(); if let Some(m) = self.works.mills.at_mut(l) { m.tank[Bulk::Metal as usize] += (kg * 1000.0) as u64; } } crate::life::scrap::Load::Head(id) => heads.push(id) }
        }
        // ---- whoever was to be taken to pieces, or was being
        let v: Vec<Id> = self.works.jobs.iter().filter(|j| j.lot == l && j.ask == Ask::Undo).filter_map(|j| if let Held::On(id, _) = j.what { Some(id) } else { None }).collect();
        for id in v.into_iter().chain(heads) {
            if !self.p(id).alive() { continue; }
            self.nothing_more_for(id);
            self.opens_a_page(l, id, 0, "", 0.0);
            let now = self.clock.t;
            self.stands_in_the_hall(l, Arrival { who: id, at: now, ..Arrival::default() });
        }
        // ---- and those who stand in the racks below the street: that is the wall now
        let e = self.entry(l);
        let (Some(room), wall) = (self.room_of(l, g.st("vault")), g.st("vault")) else { return };
        let spec = crate::civ::own::mill::layout(self.works.mills.at(l).map_or(0, |m| m.house)).machines[wall as usize].spec;
        let keeps = g.posts[wall as usize].keeps;
        let below: Vec<(Id, Vec3)> = self.towns[l.0 as usize].folk.iter().filter(|i| { let q = self.p(**i); q.at[1] < e[1] - 12.0 && q.prone() && q.droid.as_deref().is_some_and(|d| matches!(d.berth, Berth::Set(..)) && d.owner == 0) && self.land.lot_at(q.at[0].floor() as i32, q.at[2].floor() as i32) == Some(l) }).map(|i| (*i, self.p(*i).at.into())).collect();
        for (id, at) in below {
            let n = (0..keeps).min_by(|a, b| { let far = |n: u16| Vec3::from((room * station::vault::place(&spec, n)).translation).distance(at); far(*a).total_cmp(&far(*b)) }).unwrap_or(0);
            if self.works.mills.at(l).is_some_and(|m| m.works.flow.kept(wall).any(|k| k.0 == n)) { continue; }
            self.is_on_the_wall(l, g, n, id);
        }
    }
}
/// The closed ring of the Line: its ways one after the other, how long each is and how fast it goes.
fn round(g: &Graph) -> Vec<(bloom_mill::flow::Tr, Um, u32)> {
    g.ways.iter().enumerate().filter(|(_, w)| w.main && w.kind == Kind::Rail && !w.id.starts_with("loop")).map(|(i, w)| (i as bloom_mill::flow::Tr, w.um, w.mm_s)).collect()
}
