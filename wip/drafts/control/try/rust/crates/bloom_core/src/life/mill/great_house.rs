//! The two great works with real people in them.
//!
//! Their clockwork is their own (`bloom_mill::works_great`): two scales and a lane, wheels under the roof, a wall on which heads come off and one on which they are set on, a river of cups that goes by the slot. What is done to somebody there is
//! done by the same hands and in the same books as in a town works (`deeds.rs`, `ledger.rs`); here is only what such a house does otherwise: who comes in by which door ([`Society::comes_into_a_great_one`]), where somebody is put for whom there
//! is no wall and no peg ([`Society::is_let_onto_the_river`]), what it makes for itself, and how it stood on the first morning ([`Society::a_great_one_is_built`]).
//!
//! A station of a town works has an heir there ([`named`]). Whoever asks for one by its old name gets that; and whatever there is no longer, nobody asks for.

use super::fitted::As;
use super::run::plan_of;
use super::{Arrival, Bulk, Cargo, Errand, Id, It, Letter, Load, Mill, Order, Place, Step};
use crate::droid::{Lump, Seat};
use crate::life::item::Stack;
use crate::life::person::{Role, PLAYER};
use crate::life::society::Society;
use crate::life::tidings::Tone;
use crate::rng::{hash, Rng};
use crate::time::DAY;
use bloom_mill::flow::{End, Graph, Ms, St, Tok, Tr, Um, Where, BEAT};
use bloom_mill::plan_great::{heir, FRAMES, TABLES};
use bloom_mill::works::{once, Docket, Rules, What, Works};

/// A station by the name that it has in a town works; in a great house it is whichever has taken its place there, if any has.
pub(super) fn named(g: &Graph, old: &str) -> Option<St> {
    g.find(old).or_else(|| if g.gears.is_some() { heir(old).and_then(|h| g.find(h)) } else { None })
}
/// The ways of one of the rings.
fn ring<'a>(g: &'a Graph, id: &str) -> &'a [Tr] {
    g.gears.as_deref().and_then(|q| Some(q.rings[q.ring(id)?].ways.as_slice())).unwrap_or(&[])
}

impl Society {
    /// For whoever tries things out, as long as no town has one of its own: from now on the works on that lot is one of the great ones, with everybody who goes about in it. No wall of it is drawn for that; it is only what goes on in there.
    pub fn is_a_great_one(&mut self, l: Place, house: u8) {
        let q = &mut self.works.mills;
        q.fitted = true;
        q.all.retain(|m| m.0 != l);
        q.plans.remove(&l);
        q.going.retain(|k, _| k.0 != l);
        self.is_built(l, house);
        self.is_full_of_people(l);
    }
    // ------------------------------------------------------------- in

    /// Every five seconds: whoever waits in the hall, and whoever waits in the lane; what the lorries have brought; what lies behind the little doors; and what time it is.
    pub(super) fn comes_into_a_great_one(&mut self, l: Place, g: &Graph) {
        self.sits_down_upstairs(l, g);
        for s in ["weigh.a", "weigh.b"] { if let Some(s) = g.find(s) { self.weighs_somebody(l, g, s); } }
        self.the_lorries_come(l, g);
        self.keeps_the_doors(l, g);
        self.everybody_has_their_own(l);
    }
    /// A head by itself that is to become something, or an arm out of somebody's bag: it does not go over the scales, but to an empty table by the little doors, and down to its road.
    fn sits_down_upstairs(&mut self, l: Place, g: &Graph) {
        let v: Vec<Arrival> = self.works.mills.at(l).map_or(vec![], |m| m.gate.iter().filter(|a| a.order != 0 && (a.who == 0 || self.p(a.who).droid.as_deref().is_some_and(|d| d.torso.is_none()))).cloned().collect());
        for a in v {
            let mut table = super::roads::Table {
                who: a.who, of: a.who, spare: self.wish_of(l, a.order).map_or(vec![], |w| w.arms), seed: hash(self.seed, &[a.order as i64, 0x7AB2]) as u32, times: self.times_made(a.who),
                chair: a.what.first().copied().filter(|x| x.limb.seat == Seat::Torso), ..Default::default()
            };
            table.spare.extend(a.what.iter().filter(|x| x.limb.seat != Seat::Torso).map(|x| x.limb));
            let lot = if a.who != 0 { self.works.mills.at(l).and_then(|m| m.page_of(a.who)).map_or(0, |t| t.no) } else { self.works.mills.next_lot += 1; self.works.mills.next_lot };
            let mut d = Docket { lot, order: a.order, how: a.how.clone(), more: a.more.clone(), ..Docket::default() };
            let it = It::Work(Box::new(table));
            self.reads_the_scales(&it, &mut d);
            let off = self.wish_of(l, a.order).is_some_and(|w| w.off);
            let Some(m) = self.works.mills.at_mut(l) else { return };
            let Some(t) = m.works.is_sat_at_a_table(g, d) else { return };
            m.works.flow.tok_mut(t).c.it = it;
            m.gate.retain(|x| x.order != a.order);
            if off && a.who != 0 { self.switch_android(a.who, false, 0); }
            self.is_there_now(l, t);
        }
    }
    /// People by the lorryload, trunks that are nobody's, and what the crop is fed with: as much of all that as such a house can do with just now (`Works::runs_low`).
    fn the_lorries_come(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        let (now, k) = (m.works.flow.now, m.works.flow.now / BEAT);
        let low = m.works.runs_low(g, m.gate.len());
        if low.body {
            let t = g.tr("trunks");
            if m.works.flow.room(g, t) { let x = self.a_body_of_nobodys(l, now); self.falls_on(l, t, It::Part(x), 0); }
        }
        if low.load {
            let Some(m) = self.works.mills.at(l) else { return };
            if let Some((t, what)) = m.works.is_tipped(g) {
                let grams = 26_000 + (m.works.dice(k, 0x24) * 30_000.0) as u32;
                let it = if what == What::Trunk { It::Part(self.a_body_of_nobodys(l, now ^ 0x71)) } else { It::Load(Load { of: Bulk::Metal, grams, ..Load::default() }) };
                self.falls_on(l, t, it, 0);
            }
        }
        if low.souls > 0 {
            self.a_lorry_comes(l, now, low.souls, false);
            // (they stand on the ramp in the lane; and one in six has come in by the door)
            let door = self.works.mills.at(l).is_some_and(|m| m.works.dice(k, 0x25) < 0.16);
            if let Some(m) = self.works.mills.at_mut(l) { for a in m.gate.iter_mut().rev().take(low.souls as usize).filter(|a| a.by == 0 && a.order == 0) { a.lane = !door; } }
        }
    }
    /// Whoever is next at one of the two scales: by the door those whom somebody has brought, and whoever is to become something goes before all others; in the lane those off the lorries.
    pub(super) fn is_next_at_the_scales(&self, l: Place, g: &Graph, s: St) -> Option<usize> {
        let m = self.works.mills.at(l)?;
        let lane = g.posts[s as usize].id == "weigh.b";
        let on_a_table = |a: &Arrival| a.order != 0 && (a.who == 0 || self.p(a.who).droid.as_deref().is_some_and(|d| d.torso.is_none()));
        let v: Vec<(usize, u32)> = m.gate.iter().enumerate().filter(|(_, a)| a.lane == lane && !on_a_table(a)).map(|(k, a)| (k, a.order)).collect();
        v.iter().find(|x| x.1 != 0).or(v.first()).map(|x| x.0)
    }
    /// Somebody who is only a head, or a part of somebody, has been put on the scales of a great house. A head goes into a cup; and a part up into the Store, or into the lane, if it is a trunk. True: it is settled, and nothing is weighed.
    pub(super) fn goes_past_the_scales(&mut self, l: Place, g: &Graph, it: It, a: &Arrival) -> bool {
        match it {
            It::Soul(id) if self.p(id).droid.as_deref().is_some_and(|d| d.torso.is_none()) => {
                let lot = self.works.mills.at(l).and_then(|m| m.page_of(id)).map_or(0, |t| t.no);
                if a.calm && self.p(id).wakeful() { self.switch_android(id, false, 0); }
                if self.is_let_onto_the_river(l, g, id, lot) { return true; }
                // (there is no cup free just now: they are on a shelf upstairs, and look down)
                self.into_the_store(l, Cargo { docket: Docket { what: What::Head, lot, ..Docket::default() }, it: It::Soul(id) });
                true
            }
            It::Part(x) if x.limb.seat != Seat::Torso => { self.kept_or_not(l, x); true }
            It::Part(x) => {
                let t = g.tr("trunks");
                if self.works.mills.at(l).is_some_and(|m| m.works.flow.room(g, t)) { self.falls_on(l, t, It::Part(x), 0); } else { self.kept_or_not(l, x); }
                true
            }
            _ => false,
        }
    }
    /// Into a cup of the river, with everything behind them that comes before that. False: there is none free.
    pub(super) fn is_let_onto_the_river(&mut self, l: Place, g: &Graph, id: Id, lot: u32) -> bool {
        let Some(m) = self.works.mills.at(l) else { return false };
        let Some(t) = ring(g, "river").iter().copied().find(|w| m.works.flow.room(g, *w) && m.works.flow.clear(g, *w)) else { return false };
        let mut d = Docket { lot, letter: Letter::A, begun: true, ..Docket::default() };
        self.reads_the_scales(&It::Soul(id), &mut d);
        for c in ["strip", "sorter", "header", "headline"] { d.clip(c); }
        let Some(m) = self.works.mills.at_mut(l) else { return false };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        let tok = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Soul(id) });
        m.works.flow.put(tok, t);
        if let Some(d) = self.p_mut(id).droid.as_deref_mut() { if d.owner == 0 { (d.firm, d.price) = (Some(l), None); } }
        self.is_there_now(l, tok);
        true
    }

    // ------------------------------------------------------------- what somebody wants of it

    /// Whom one would take for a graft, for the glass, or for somebody who has asked for a head: of all who ride on the river.
    pub(super) fn whoever_rides_best(&self, l: Place, good: &dyn Fn(Id, &Docket) -> f32) -> Option<Tok> {
        let m = self.works.mills.at(l)?;
        m.works.flow.toks.iter().filter(|t| t.c.docket.what == What::Head && t.c.docket.some && matches!(t.at, Where::On(_))).filter_map(|t| Some((t.id, good(t.c.who()?, &t.c.docket)))).filter(|x| x.1 > 0.0).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|x| x.0)
    }
    /// Somebody has asked for a part of a certain make. It is had off a hook in the Store, and lies there for them; or it is not there yet.
    pub(super) fn finds_a_part_in_the_store(&mut self, l: Place, o: &Order) {
        let Some((seat, class, model)) = o.part else { return };
        let like = |x: &Lump| x.limb.seat == seat && x.limb.class == class && (model == u8::MAX || x.limb.model == model) && x.limb.grade > 0 && x.limb.soul == 0;
        let Some(x) = self.lots.get(&l).and_then(|f| f.stock.iter().filter_map(|s| s.lump.as_deref()).filter(|x| like(x)).max_by_key(|x| x.limb.grade)).copied() else { return };
        self.out_of_stock(l, &x);
        if let Some(m) = self.works.mills.at_mut(l) { m.orders.retain(|q| q.no != o.no); }
        if o.by == 0 || !self.p(o.by).alive() { self.shelve(l, Stack::part(x)); return; }
        if let Some(s) = self.p_mut(o.by).bag.add(Stack::part(x)) { self.shelve(l, s); }
        if o.by == PLAYER { self.works.word.push((Tone::Gift, format!("The scrap works has what you asked for: a {}.", x.limb.label()))); }
    }

    // ------------------------------------------------------------- the first morning

    /// A great house as it stood on the first morning: its wheels go round, somebody or something hangs in every box, the tables stand ready, and nobody has only just come. (There are only a few who are somebody: the others are made as soon as
    /// anybody comes near enough to look.)
    pub(super) fn a_great_one_is_built(&mut self, l: Place, house: u8) {
        let g = plan_of(house).clone();
        let seed = hash(self.seed, &[l.0 as i64, l.1 as i64, 0x3111]);
        let (dice, oil) = (self.rng.clone(), self.oil.clone());
        (self.rng, self.oil) = (Rng::new(seed ^ 1), Rng::new(seed ^ 2));
        let w: Works<Cargo> = Works::new(&g, Rules::of(&g, house, true), seed);
        let now = self.clock.t;
        let seen = now - (self.works.mills.all.len() % 8) as f64 * 0.25;
        let names = [g.posts.iter().map(|p| p.id.to_string()).collect(), g.ways.iter().map(|w| w.id.clone()).collect()];
        self.works.mills.all.push((l, Mill::new(house, w, names, seen)));
        self.works.mills.plans.insert(l, g.clone());
        // (its clock has gone for some time: whoever hangs there has hung there for longer than it)
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.now = 2 * HOUR; m.zero = (seen, m.works.flow.now, 0.0); }
        self.frames_and_tables(l, &g, seed);
        self.have_hung_there(l, &g, 12, 10, seed);
        (self.rng, self.oil) = (dice, oil);
    }
    /// Its hundred and sixty frames and forty-eight tables. What hangs in the frames is nobody's, to begin with.
    fn frames_and_tables(&mut self, l: Place, g: &Graph, seed: u64) {
        let Some(q) = g.gears.as_deref() else { return };
        let mut r = Rng::new(seed ^ 0x6EA);
        let mut frames = 0;
        // ---- on the wheels
        for (k, many) in [(0usize, 40), (1, 22)] {
            let Some(w) = q.wheels.get(k) else { continue };
            let mut have = 0;
            while have < many {
                let h = r.below(w.hooks as usize);
                if self.works.mills.at(l).is_some_and(|m| m.works.flow.wheels.get(k).is_some_and(|w| w.hook[h] != 0)) { continue; }
                let t = self.a_trunk_in_a_frame(l, 0, [Letter::X, Letter::X, Letter::A, Letter::B][r.below(4)], &mut r);
                if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.is_hung_on(g, k, h, t); }
                (have, frames) = (have + 1, frames + 1);
            }
        }
        // ---- on the left wall: whoever is done in each of its boxes hangs at the edge of it
        for a in q.gangs.iter().filter(|a| a.id.starts_with("row")) {
            for w in &a.ways {
                let gone = match g.ways[*w as usize].from { End::Node(_) => 0, End::At(s) => match g.posts[s as usize].make { "undoer" | "pull" => 1, "jaws" | "shredder" => 9, _ => 2 } };
                let t = if gone == 9 { self.works.mills.at_mut(l).map_or(0, |m| m.works.flow.add(Where::Floor, None, Cargo::default())) } else { self.a_trunk_in_a_frame(l, gone, if a.id == "row4" { Letter::B } else { Letter::A }, &mut r) };
                if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.put(t, *w); }
                frames += 1;
            }
        }
        // ---- empty: in both cloakrooms, and on their way home
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let (a, c) = (g.st("hang.a"), g.st("hang.c"));
        let empty = |m: &mut Mill, s: St, n: usize| for _ in 0..n { let t = m.works.flow.add(Where::Floor, None, Cargo::default()); m.works.keep(s, t, None); };
        empty(m, a, 14);
        empty(m, c, 8);
        frames += 22;
        for w in ["up.w", "over.home", "over.w", "ring7.square", "floor.press.e", "ring7.strip.a.on", "floor.F.drop", "square.4", "up.w0"] {
            let Some(t) = g.find_way(w) else { continue };
            let w = &g.ways[t as usize];
            for i in 0..(w.cap / 2).min(12) as Um { if frames < FRAMES { let id = m.works.flow.add(Where::Floor, None, Cargo::default()); m.works.flow.put_at(id, t, w.um - w.line - i * w.pitch); frames += 1; } }
        }
        empty(m, a, FRAMES.saturating_sub(frames));
        // ---- tables: half of them go round at the street, and the others stand behind the little doors
        let table = || Cargo { docket: Docket { what: What::Table, ..Docket::default() }, it: It::Frame };
        for (w, um) in evenly(g, ring(g, "ring0"), 24) { let id = m.works.flow.add(Where::Floor, None, table()); m.works.flow.put_at(id, w, um); }
        let s = g.st("pickup");
        for _ in 0..TABLES - 24 { let id = m.works.flow.add(Where::Floor, None, table()); m.works.parks(s, id); }
        // ---- and something in both crops, on the heap and in the old one
        for (id, n) in [("hopper.a", 6), ("hopper.b", 6), ("magnet", 3), ("old", 6)] {
            let Some(s) = g.find(id) else { continue };
            for _ in 0..n {
                let grams = 26_000 + r.below(30_000) as u32;
                let now = m.works.flow.now;
                let t = m.works.flow.add(Where::Floor, None, Cargo { docket: Docket { what: What::Load, grams, since: now, looked: now, ..Docket::default() }, it: It::Load(Load { of: Bulk::Metal, grams, ..Load::default() }) });
                m.works.keep(s, t, None);
            }
        }
    }
    /// A trunk that is nobody's, in a frame of its own: `gone` 1, it has no limbs any more; 2, no head either, if it ever had one.
    fn a_trunk_in_a_frame(&mut self, l: Place, gone: u8, letter: Letter, r: &mut Rng) -> Tok {
        let mut x = self.a_body_of_nobodys(l, r.next_u64());
        if gone > 0 { x.on = [None; 4]; }
        self.works.mills.next_lot += 1;
        let lot = self.works.mills.next_lot;
        let Some(now) = self.works.mills.at(l).map(|m| m.works.flow.now) else { return 0 };
        let mut d = Docket { framed: true, once: once::SQUARE, letter, lot, since: now.saturating_sub((r.f32() * HOUR as f32) as Ms), looked: now, ..Docket::default() };
        self.reads_the_scales(&It::Part(x), &mut d);
        for c in ["strip", "sorter", "interview"] { d.clip(c); }
        self.works.mills.at_mut(l).map_or(0, |m| m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Part(x) }))
    }
    /// So many of those who hang there are somebody, and so many heads ride on the river: each of them with a name, somebody who has signed, and a reason.
    fn have_hung_there(&mut self, l: Place, g: &Graph, hung: usize, heads: usize, seed: u64) {
        let mut r = Rng::new(seed ^ 0xBEE);
        let folk: Vec<Id> = self.mortals(l.0 as usize).filter(|i| *i > PLAYER && { let q = self.p(*i); q.adult(&self.clock) && q.role != Role::Stock }).collect();
        let nobodys: Vec<Tok> = self.works.mills.at(l).map_or(vec![], |m| m.works.flow.toks.iter().filter(|t| t.c.docket.framed && !t.c.docket.some && t.c.docket.what == What::Trunk && t.c.docket.limbs() >= 2 && matches!(t.at, Where::On(_))).map(|t| t.id).collect());
        let step = (nobodys.len() / hung.max(1)).max(1);
        for t in nobodys.into_iter().step_by(step).take(hung) {
            let days = 0.2 + 3.0 * r.f32() * r.f32();
            let (id, lot) = self.somebody_with_a_past(l, l.0, As::Hung, days, &folk, &mut r);
            let Some(m) = self.works.mills.at(l) else { return };
            let was = m.works.flow.tok(t).c.docket.clone();
            let mut d = Docket { framed: true, once: was.once, clips: was.clips, since: was.since, looked: was.looked, lot, ..Docket::default() };
            self.reads_the_scales(&It::Soul(id), &mut d);
            // (nobody of three metres hangs on that wall)
            d.letter = if d.big() { Letter::B } else { [Letter::A, Letter::A, Letter::A, Letter::B, Letter::B, Letter::C][r.below(6)] };
            let now = self.clock.t;
            let Some(m) = self.works.mills.at_mut(l) else { return };
            m.works.flow.tok_mut(t).c = Cargo { docket: d.clone(), it: It::Soul(id) };
            m.writes(lot, now - 0.8 * days as f64 * DAY, Step::Hung);
            m.writes(lot, now - 0.7 * days as f64 * DAY, Step::Sorted(d.letter));
            self.is_there_now(l, t);
        }
        // ---- and those who have only their heads left
        let ways = ring(g, "river").to_vec();
        for (w, um) in evenly(g, &ways, heads) {
            let days = 1.0 + 12.0 * r.f32() * r.f32();
            let (id, lot) = self.somebody_with_a_past(l, l.0, As::Head, days, &folk, &mut r);
            for x in self.what_came_off(id, &mut r) { if let Some(m) = self.works.mills.at_mut(l) { m.is_off(lot, &x); } if r.chance(0.3) { self.kept_or_not(l, x); } }
            let mut d = Docket { lot, letter: Letter::A, begun: true, rounds: r.below(2) as u16, ..Docket::default() };
            self.reads_the_scales(&It::Soul(id), &mut d);
            for c in ["strip", "sorter", "header", "headline"] { d.clip(c); }
            let now = self.clock.t;
            let Some(m) = self.works.mills.at_mut(l) else { return };
            // (never two in one cup)
            if m.works.flow.lanes[w as usize].q.iter().any(|x| x.1.abs_diff(um) < g.ways[w as usize].pitch) { self.into_the_store(l, Cargo { docket: d, it: It::Soul(id) }); continue; }
            (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
            let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Soul(id) });
            m.works.flow.put_at(t, w, um);
            m.writes(lot, now - 0.6 * days as f64 * DAY, Step::HeadOff);
            self.is_there_now(l, t);
        }
    }
    /// Somebody has come near enough to look: two in three of those who hang there are somebody, and sixty heads ride on the river.
    pub(super) fn a_great_one_is_full(&mut self, l: Place) {
        let Some(g) = self.plan_at(l) else { return };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if std::mem::replace(&mut m.full, true) { return; }
        let seed = m.works.seed ^ 0xF011;
        let some = m.works.flow.toks.iter().filter(|t| t.c.docket.framed && t.c.docket.some).count();
        let heads = m.works.flow.toks.iter().filter(|t| t.c.docket.what == What::Head && t.c.docket.some && matches!(t.at, Where::On(_))).count();
        let staff = [m.crew.is_empty(), m.built.is_empty()];
        let (dice, oil) = (self.rng.clone(), self.oil.clone());
        (self.rng, self.oil) = (Rng::new(seed ^ 3), Rng::new(seed ^ 4));
        if staff[0] { self.hires(l); }
        if staff[1] { self.whoever_runs_it(l, &g); }
        self.have_hung_there(l, &g, 62usize.saturating_sub(some), 50usize.saturating_sub(heads), seed);
        (self.rng, self.oil) = (dice, oil);
    }

    // ------------------------------------------------------------- what is only there

    /// What a house makes on its own account, and what each comes from: Auntie says M of somebody, and what they are to become. (Whoever has ordered something has said it before her.) None: she has another letter for them.
    pub(super) fn is_to_become(&mut self, l: Place, d: &Docket) -> Option<&'static str> {
        let m = self.works.mills.at_mut(l)?;
        let what = m.works.is_to_be_made(d)?;
        m.works.is_going_to_be(what);
        Some(what)
    }
    /// A head has come off somebody on the left wall, and rides on the river. If something is wanted that is made of a head, it is wanted of the next: one in ten is potted, and one in thirty is stood before the glass.
    pub(super) fn is_wanted_for_something(&mut self, l: Place, t: Tok) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let x = m.works.dice(t as u64, 0x74);
        let Some(d) = m.works.flow.get(t).map(|t| t.c.docket.clone()) else { return };
        if d.what != What::Head || !d.some || d.errand != Errand::None || d.order != 0 { return; }
        // (the pots of the house's own kitchen, which nobody has ordered; whoever is to go into a lamp of the town is chosen by the order)
        if x < 0.06 { let d = &mut m.works.flow.tok_mut(t).c.docket; (d.errand, d.how) = (Errand::Graft, String::new()); }
    }
}
const HOUR: Ms = 3_600_000;
/// So many places along a ring, one as far from the next as that goes: not in a switch, and not so near before one that they would be over the line.
fn evenly(g: &Graph, ways: &[Tr], n: usize) -> Vec<(Tr, Um)> {
    let long = |w: &Tr| g.ways[*w as usize].um as u64;
    let all: u64 = ways.iter().map(long).sum();
    let mut v = vec![];
    for i in 0..n as u64 {
        let mut x = all * i / n.max(1) as u64;
        for w in ways { if x < long(w) { v.push((*w, (x as Um).min(g.ways[*w as usize].um - g.ways[*w as usize].line))); break; } x -= long(w); }
    }
    v
}
