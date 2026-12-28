//! A works as it stood on the first morning.
//!
//! It has stood there for a good many years, and nobody in it has only just come. So every works begins with some who hang there ([`Society::is_built`]), and runs from that hour on; and as
//! soon as anybody comes near enough to look, it is as full as it has always been ([`Society::is_full_of_people`]): those who work in it, and those whose heads run its stations; fifteen to
//! twenty on the Line, a wall of faces, their arms and legs on the pegs next door, a stack of cubes with somebody in most of them. Each of them was somebody's, has a name, and was given up
//! on a certain day for a reason that was written down; and whoever signed goes about in the town.
//!
//! What there was before that, in a world that is older than this, is carried over: whoever stood on the shelves, whoever lay on the belt.
//!
//! All of it is thrown with dice of its own. Those who were born have not changed by a hair, but for somebody whom they knew.

use super::desk::Why;
use super::run::plan_of;
use super::victims::clip;
use super::{built_in, key, Arrival, Bulk, Cargo, Id, It, Mill, Place, Step};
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
use bloom_mill::works::{Docket, Letter, Rules, What, Works};
use glam::Vec3;

/// Who runs what: by the name of the station, what they are called there, and what sort of head it is.
const RUNS: &[(&str, &str, Class)] = &[
    ("weigh", "Cashier", Class::Basic), ("tally", "Clerk", Class::Basic), ("receive", "Usher", Class::Fembot), ("sorter", "Auntie", Class::Nandroid), ("interview", "Registrar", Class::Basic),
    ("undoer.a", "Valet", Class::Basic), ("undoer.b", "Dresser", Class::Nandroid), ("header", "Barber", Class::Basic), ("drain", "Count", Class::Basic), ("exam", "Doctor", Class::Nandroid),
    ("wipe", "Reader", Class::Fembot), ("quiet", "Nurse", Class::Nandroid), ("vault", "Librarian", Class::Nandroid), ("hopper", "Cook", Class::Basic), ("shredder", "Twin", Class::Fembot),
    ("cuber", "Packer", Class::Basic), ("furnace", "Stoker", Class::Basic), ("forge", "Smith", Class::Basic), ("magnet", "Crane", Class::Basic),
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
        let keeps = |id: &str| g.find(id).map_or(0, |s| g.posts[s as usize].keeps);
        let big = tier >= 2;
        let rules = Rules { keep: match (house, big) { (0, true) => [14, 10], (0, false) => [10, 10], (_, true) => [12, 8], _ => [9, 8] }, wall: keeps("vault") * 5 / 6, pegs: keeps("pegs") * 7 / 8, stack: keeps("stacker") * 3 / 4, ..Rules::default() };
        let mut w: Works<Cargo> = Works::new(&g, rules, seed);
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
        let want = if big { [r.int(16, 20), (keeps("vault") as i32 * r.int(74, 84)) / 100, r.int(36, 42)] } else { [r.int(12, 16), (keeps("vault") as i32 * r.int(52, 66)) / 100, r.int(18, 26)] };
        let few = [want[0].max(0) as usize - hung.min(want[0] as usize), (want[1] as usize).saturating_sub(wall), (want[2] as usize).saturating_sub(stack)];
        let staff = [m.crew.is_empty(), m.built.is_empty()];
        let (dice, oil) = (self.rng.clone(), self.oil.clone());
        (self.rng, self.oil) = (Rng::new(seed ^ 3), Rng::new(seed ^ 4));
        // (as long as nobody had been near it went without saying that somebody works there)
        if staff[0] { self.hires(l); }
        if staff[1] { self.whoever_runs_it(l, &g); }
        self.have_been_there(l, &g, few, seed);
        (self.rng, self.oil) = (dice, oil);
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
            let (id, lot) = self.somebody_with_a_past(l, As::Hung, days, &folk, &mut r);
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
            let (id, lot) = self.somebody_with_a_past(l, As::Head, days, &folk, &mut r);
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
                let (id, lot) = self.somebody_with_a_past(l, if plate { As::Plate } else { As::Cube }, days, &folk, &mut r);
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
        let (id, _) = self.somebody_with_a_past(l, As::Hung, 0.0, &[], &mut r);
        let now = self.clock.t;
        let calm = r.chance(0.12);
        self.stands_in_the_hall(l, Arrival { who: id, at: now, calm, ..Arrival::default() });
    }

    /// Who they were, who gave them up, when and what for; and how much the house has left of them. Their number in the books, and the one on their docket.
    fn somebody_with_a_past(&mut self, l: Place, like: As, days: f32, folk: &[Id], r: &mut Rng) -> (Id, u32) {
        use Role::*;
        let town = &self.land.towns[l.0 as usize];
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
        let then = now - days as f64 * DAY;
        // ---- by whom, and why
        let by = if !folk.is_empty() && r.chance(0.8) { folk[r.below(folk.len())] } else { 0 };
        let why = Why::ALL[r.weighted(&[2.0, 2.4, 1.6, 0.9, 1.8, 1.0, 0.6])];
        let worth: f32 = self.p(id).droid.as_deref().map_or(20.0, |d| d.worth());
        let paid = (worth * r.range(0.14, 0.30)).round().max(2.0);
        let lot = self.opens_a_page(l, id, by, why.text(), paid);
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)) { (t.when, t.steps) = (then, vec![(then, Step::In(paid))]); }
        // ---- what there is between the two of them
        let fond = r.range(-0.2, 0.7);
        if by != 0 {
            for (a, b, like) in [(id, by, fond - 0.45), (by, id, 0.7 * fond)] {
                let t = self.p_mut(a).tie_mut(b, then);
                (t.like, t.trust, t.known, t.last) = (like.clamp(-1.0, 0.8), (0.6 * like).clamp(-0.8, 0.6), 0.75, then);
            }
        }
        let place = l.0;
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
        let seen = ["weigh", "receive", "hang", "strip", "sorter", "furnace", "shredder", "jaws", "cuber"].iter().filter(|c| days > 0.0 && (matches!(**c, "weigh" | "receive" | "hang" | "strip" | "sorter") || r.chance(0.5))).filter_map(|c| clip(c)).fold(0u64, |b, c| b | 1 << c);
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

    /// Each station that is run by a head has one, and it is somebody's: they have been at it for years.
    fn whoever_runs_it(&mut self, l: Place, g: &Graph) {
        for (s, post) in g.posts.iter().enumerate() {
            let Runs::Heads(n) = post.runs else { continue };
            let Some(&(_, given, class)) = RUNS.iter().find(|r| r.0 == post.id) else { continue };
            let mut twin: Option<Limb> = None;
            for k in 0..n {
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
fn round(g: &Graph) -> Vec<(u8, Um, u32)> {
    g.ways.iter().enumerate().filter(|(_, w)| w.main && w.kind == Kind::Rail && !w.id.starts_with("loop")).map(|(i, w)| (i as u8, w.um, w.mm_s)).collect()
}
