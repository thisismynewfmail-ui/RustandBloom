//! The house where they are made and mended: who works at its benches, what has been left there to be seen to, and who stands in the
//! window with a ticket on.
//!
//! Work takes its time, and somebody has to do it. What is brought in is written on a ticket (`Job`) and waits its turn; a
//! fitter takes it up, and it gets on for as long as they are at it, by the quarter of an hour, whether anybody is looking or not
//! (`the_two_houses`). Whoever it is about lies on the bench meanwhile, or stands in the frame, and is on, unless it is the
//! sort of house where they are switched off first. When it is done it is there to be called for.
//!
//! New ones are made the same way, from the head down: it is woken first, so that it can say whether it feels its hands. The house makes
//! one when there is an empty place in the window and enough in the till, and whoever has paid for one gets the next.
//!
//! In a street where nobody can afford a works there is somebody with a soldering iron (`Bench::rough`). What comes off that bench holds.

use super::estate;
use super::folk::{Firm, Lots};
use super::item::{Bag, Skill, Stack, HAMMER};
use super::live::{yaw_of, Live, Pace, React, Stay, Step};
use super::made::{self, android, Draft};
use super::mind::{Errand, Goal};
use super::person::{Deed, Id, Person, Post, Role, PLAYER};
use super::scrap;
use super::society::Society;
use super::stage::{Event, Reach, Stage};
use super::tidings::Tone;
use super::trade::civic;
use super::works::{self, tide, Bill, Leave, Offered, OnBench, Wanted, Which, ASKS};
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::civ::arch::{self, *};
use crate::civ::land::Land;
use crate::droid::{book, Berth, Change, Class, Droid, Limb, Lump, Past, Seat};
use crate::mood::Mood;
use crate::rng::{hash, hash01, Rng};
use crate::time::{Clock, DAY, HOUR};
use crate::world::berths;
use crate::world::props::{p, Prop};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

type Place = estate::Place;

/// How often the benches are looked at, minutes.
pub(super) const QUARTER: f64 = HOUR / 4.0;
/// The top of an assembly bench, and of a sorting belt, metres.
const BENCH_TOP: f32 = 0.8375;
const BELT_TOP: f32 = 0.66;
/// Whoever is longer than this does not go on a bench.
const LONG: f32 = 2.15;

/// What has been left at a bench.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Held {
    /// a part that nobody has on
    Part(Lump),
    /// something somebody has on, and they are there with it
    On(Id, Seat),
    /// somebody who is not finished yet, and what there is still to go on them
    New(Id, Vec<(Seat, Limb)>),
}
/// And what is to be done to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ask {
    /// made as good as that
    Mend(u8),
    /// another colour: one more than its place in `book::SPRAYS`; nought is what it came in
    Spray(u8),
    /// this one in the place of whatever is there
    Fit(Lump),
    /// put together
    Make,
    /// and taken apart
    Undo,
    /// cut out of the block that a press has made of them
    Cut,
}
/// A ticket: whose it is, what is to be done, and how far that has got.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub id: u32,
    pub lot: Place,
    /// who has paid for it, and is told when it is ready; nobody, for what the house does on its own account
    pub who: Id,
    pub what: Held,
    pub ask: Ask,
    pub coins: f32,
    /// how many hours it is all told, for one pair of hands that knows its business, and how many of them are still to go
    pub hours: f32,
    pub left: f32,
    pub taken: f64,
    /// who has it in hand; nobody yet
    #[serde(default)]
    pub hands: Id,
    /// the bench or the frame whoever it is about lies on, by its number in the world, what sort of thing that is, and where it
    /// stands; nought for none
    #[serde(default)]
    pub stand: u32,
    #[serde(default)]
    pub kind: u16,
    #[serde(default)]
    pub at: [f32; 3],
    #[serde(default)]
    pub yaw: f32,
    /// the place in the bag it came out of
    #[serde(default)]
    pub slot: u16,
    /// they were on when they came, and will be on when they go
    #[serde(default)]
    pub wake: bool,
    /// seconds they have been on the way over to it, where that can be seen
    #[serde(skip)]
    pub way: f32,
}
impl Job {
    pub fn whom(&self) -> Option<Id> {
        match self.what { Held::On(id, _) | Held::New(id, _) => Some(id), Held::Part(_) => None }
    }
    pub fn ready(&self) -> bool {
        self.left <= 0.0
    }
    fn prop(&self) -> Prop {
        Prop { id: self.stand, kind: self.kind, pos: self.at, yaw: self.yaw, culture: 2, tier: 2, seed: 0, fill: 1.0, owner: 0 }
    }
    pub(super) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        [&mut self.who, &mut self.hands].into_iter().for_each(re);
        match &mut self.what {
            Held::Part(l) => l.rename(re),
            Held::On(id, _) => re(id),
            Held::New(id, v) => { re(id); v.iter_mut().for_each(|l| l.1.rename(re)) }
        }
        if let Ask::Fit(l) = &mut self.ask {
            l.rename(re);
        }
    }
}
/// The same, for whoever asks how it is getting on.
#[derive(Clone, Debug, PartialEq)]
pub struct Ticket {
    pub id: u32,
    pub label: String,
    /// hours for whoever is at it, or would be; nought, and it is ready
    pub left: f32,
    /// has anybody begun?
    pub begun: bool,
    pub whom: Id,
}

/// What a bench is good for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bench {
    /// as good as anything can be made there
    pub best: u8,
    /// done by somebody who has seen it done
    pub rough: bool,
}
impl Bench {
    /// Is that a thing for them at all? What is broken wants a frame pressed for it, and nobody has the presses for that but a works.
    pub fn takes(&self, l: &Limb) -> bool {
        !self.rough || !l.broken()
    }
}
/// What somebody in the street says about it.
pub const TOO_FAR_GONE: &str = "It is broken. Nobody can put that right but an android factory.";

/// How somebody is kept on what they are worked on at: where, facing which way, and how high they lie, if they lie.
pub(super) fn laid(q: &Prop, d: &Droid) -> (Vec3, f32, Option<f32>) {
    let turn = Quat::from_rotation_y(q.yaw);
    let at = Vec3::from(q.pos);
    let top = match q.kind { p::ASSEMBLY_BENCH => BENCH_TOP, p::CONVEYOR => BELT_TOP, _ => 0.0 };
    if top > 0.0 {
        if d.torso.is_none() {
            // in the hollow at the end of it
            return (at + turn * Vec3::new(-25.4 / 32.0, top + 0.05, 0.0), q.yaw, None);
        }
        // their heads all lie at the same end
        return (at, q.yaw - std::f32::consts::FRAC_PI_2, Some(top));
    }
    let m = berths::stand_at(q.kind);
    let f = turn * m.transform_vector3(Vec3::NEG_Z);
    (at + turn * Vec3::from(m.translation), yaw_of(f), None)
}

/// What somebody knows about it who has a soldering iron in their hand.
fn knows(q: &Person) -> f32 {
    q.skill(Skill::Metal).max(q.skill(Skill::Craft) * 0.9).max(q.skill(Skill::Science) * 0.8)
}

impl Society {
    // ------------------------------------------------------------- what there is

    /// The furniture of one house, where it stands in the world, with the numbers it has there (`Placed::furnish`).
    pub(super) fn furniture(&self, l: Place, ok: impl Fn(u16) -> bool) -> Vec<Prop> {
        if self.land.towns.get(l.0 as usize).is_none_or(|t| l.1 as usize >= t.lots.len()) || !self.land.stands(l) {
            return vec![];
        }
        stands_in(&self.land, l, ok)
    }
    /// Every house of the two kinds, in order: where, and is it the one where they are made?
    pub(super) fn houses(&self) -> Vec<(Place, bool)> {
        let mut v: Vec<(Place, bool)> = self.lots.iter().filter(|(l, f)| matches!(f.trade, ANDROID_FACTORY | RECYCLER) && self.land.stands(**l)).map(|(l, f)| (*l, f.trade == ANDROID_FACTORY)).collect();
        v.sort_unstable();
        v
    }
    /// The one of that kind in a town, if it has one with anybody in it.
    pub(super) fn house_in(&self, town: u16, makes: bool) -> Option<Place> {
        let want = if makes { ANDROID_FACTORY } else { RECYCLER };
        (0..self.land.towns.get(town as usize)?.lots.len() as u16).map(|l| (town, l)).find(|l| self.lots.get(l).is_some_and(|f| f.trade == want && !f.staff.is_empty()) && self.land.stands(*l))
    }
    /// Those on the staff of a place who could do such a thing.
    pub(super) fn fitters(&self, l: Place) -> Vec<Id> {
        let Some(f) = self.lots.get(&l) else { return vec![] };
        let street = !matches!(f.trade, ANDROID_FACTORY | RECYCLER);
        let can = |r: Role| matches!(r, Role::Mechanic | Role::Engineer | Role::Scientist) || street && matches!(r, Role::Smith | Role::Keeper);
        f.staff.iter().copied().filter(|i| { let q = self.p(*i); q.alive() && can(q.role) && !q.put() && works::hands_of(q, None) > 0 }).collect()
    }
    /// And those of them who are at it now.
    pub(super) fn at_work(&self, l: Place) -> Vec<Id> {
        let all = self.fitters(l);
        let mut v: Vec<Id> = self.present(l).filter(|i| all.contains(i) && self.errands[*i as usize].as_ref().is_some_and(|e| e.goal == Goal::Work)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
    /// What can be done at a place, and how well. A rich house has the best people and the best tools; in a poor one it is made to hold.
    pub fn bench_of(&self, l: Place) -> Option<Bench> {
        let f = self.lots.get(&l)?;
        let tier = self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?.order.tier.min(4);
        let hand = self.fitters(l).into_iter().map(|i| knows(self.p(i))).fold(0.0f32, f32::max);
        if hand <= 0.0 {
            // no fitter, no repair
            return None;
        }
        match f.trade {
            ANDROID_FACTORY => Some(Bench { best: ([3, 3, 4, 5, 5][tier as usize] + (hand > 0.70) as u8).min(5), rough: false }),
            GARAGE | ELECTRONICS | TOOLSHOP | SMITHY | PAWN if tier <= 2 => Some(Bench { best: 2 + (hand > 0.55) as u8, rough: true }),
            _ => None,
        }
    }
    /// How much of an hour's work they get through in an hour, at that bench.
    fn deft(&self, id: Id, l: Place) -> f32 {
        let q = self.p(id);
        let tier = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier.min(4) as f32;
        (0.55 + 0.9 * knows(q)) * (0.9 + 0.08 * tier) * q.droid.as_ref().map_or(1.0, |d| d.able().deft.clamp(0.25, 1.3))
    }
    /// Is somebody in that house? (Whoever has come without a seat of their own in it stands just outside the door, in the books, and is as good
    /// as in.)
    pub(super) fn is_in(&self, id: Id, l: Place) -> bool {
        let (at, e) = (self.whereabouts(id), self.entry(l));
        self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32) == Some(l) || (at[0] - e[0]).hypot(at[2] - e[2]) < 2.5 && (at[1] - e[1]).abs() < 3.0
    }

    // ------------------------------------------------------------- money, over that counter

    /// What the place could pay out today. (What the town keeps, the town pays for.)
    pub(super) fn till(&self, l: Place) -> f32 {
        let Some(f) = self.lots.get(&l) else { return 0.0 };
        if civic(f.trade) { self.towns[l.0 as usize].treasury * 0.5 } else { f.coins }.max(0.0)
    }
    /// Out of it, as far as there is any. Says how much that was.
    pub(super) fn from_the_till(&mut self, l: Place, n: f32) -> f32 {
        let n = n.min(self.till(l)).max(0.0);
        let Some(f) = self.lots.get_mut(&l) else { return 0.0 };
        if civic(f.trade) { self.towns[l.0 as usize].treasury -= n } else { (f.coins, f.paid) = (f.coins - n, f.paid + n) }
        n
    }
    /// What whoever has a business leaves in the till of it, whatever they draw for themselves. One that is to buy in half a dozen people's worth of
    /// steel every month is not run out of a cigar box.
    pub(super) fn left_in_the_till(&self, l: Place) -> f32 {
        match self.lots.get(&l) {
            Some(f) if f.trade == ANDROID_FACTORY => 0.7 * behind_it(self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier),
            _ => 25.0,
        }
    }
    pub(super) fn into_the_till(&mut self, l: Place, n: f32) {
        let Some(f) = self.lots.get_mut(&l) else { return };
        if civic(f.trade) { self.towns[l.0 as usize].treasury += n } else { (f.coins, f.took) = (f.coins + n, f.took + n) }
    }

    // ------------------------------------------------------------- tickets

    pub(super) fn book_in(&mut self, l: Place, who: Id, what: Held, ask: Ask, bill: Bill) -> u32 {
        self.works.next += 1;
        let id = self.works.next;
        let taken = self.clock.t;
        self.works.jobs.push(Job { id, lot: l, who, what, ask, coins: bill.coins, hours: bill.hours.max(0.05), left: bill.hours.max(0.05), taken, hands: 0, stand: 0, kind: 0, at: [0.0; 3], yaw: 0.0, slot: u16::MAX, wake: false, way: 0.0 });
        id
    }
    /// Has that been left somewhere already?
    pub(super) fn being_seen_to(&self, id: Id, at: Option<Seat>) -> bool {
        self.works.jobs.iter().any(|j| !j.ready() && match j.what { Held::On(i, s) => i == id && at.is_none_or(|a| a == s || a == Seat::Torso || s == Seat::Torso), Held::New(i, _) => i == id, Held::Part(_) => false })
    }
    /// Something of its own make for a place where there is none, with nothing made of it yet: a frame, and a number.
    pub(super) fn one_like_it(&self, id: Id, at: Seat) -> Option<Limb> {
        let q = self.p(id);
        let d = q.droid.as_deref()?;
        let m = d.model();
        if at == Seat::Head || at.arm() && !m.arms || at.leg() && !m.gear.legs() {
            return None;
        }
        let seed = hash(self.seed, &[id as i64, at as i64, d.past.len() as i64, 0xCA57]) as u32;
        let mut l = Limb { grade: 0, ..Limb::new(d.class(), d.head.model, at, seed) };
        crate::droid::code::Cast::of(&q.genome).stamp(&mut l);
        Some(l)
    }
    /// Is somebody wanted at a bench just now? (Then they go over there, whomever they came with.)
    pub(super) fn called_over(&self, id: Id) -> bool {
        self.works.jobs.iter().any(|j| j.stand != 0 && !j.ready() && j.has(id))
    }
    /// Is whoever it is about where they can be got at?
    fn on_it(&self, j: &Job) -> bool {
        match j.whom() {
            None => true,
            Some(id) if j.stand == 0 => self.is_in(id, j.lot),
            Some(id) => self.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Set(j.stand, 0)),
        }
    }
    /// Somewhere to lay them: a bench that nobody is on, or a frame, for whoever is too long for one.
    fn free_stand(&self, l: Place, id: Id) -> Option<Prop> {
        let d = self.p(id).droid.as_deref()?;
        let yard = self.arch(l) == RECYCLER;
        let long = d.torso.is_some() && d.tall() > LONG;
        let kinds: &[u16] = if yard { &[p::CONVEYOR] } else if long { &[p::DIAGNOSTIC_FRAME, p::CHARGING_POST] } else { &[p::ASSEMBLY_BENCH, p::DIAGNOSTIC_FRAME] };
        let mut taken: Vec<u32> = self.works.jobs.iter().filter(|j| j.lot == l).map(|j| j.stand).collect();
        taken.extend(self.towns[l.0 as usize].folk.iter().filter_map(|i| match self.p(*i).droid.as_ref()?.berth { Berth::Set(q, _) => Some(q), _ => None }));
        let door = Vec3::from(self.entry(l));
        // (the one next to whoever it is about, for whoever stands there already; in the books that is the one next to the door)
        let from = if self.live.contains(&id) { Vec3::from(self.p(id).at) } else { door };
        let far = |q: &Prop| (Vec3::from(q.pos) - from).length() + 100.0 * kinds.iter().position(|k| *k == q.kind).unwrap_or(9) as f32;
        self.furniture(l, |k| kinds.contains(&k)).into_iter().filter(|q| !taken.contains(&q.id) && (q.pos[1] - door.y).abs() < 2.5).min_by(|a, b| far(a).total_cmp(&far(b)))
    }
    /// Whoever it is about goes onto it. (Those in sight go there on their own feet: `Stage::at_the_works`.)
    fn lay_on(&mut self, k: usize, q: &Prop) {
        let j = &mut self.works.jobs[k];
        (j.stand, j.kind, j.at, j.yaw) = (q.id, q.kind, q.pos, q.yaw);
        self.upon_the_stand(k);
        if self.works.jobs[k].whom().is_some_and(|id| !self.live.contains(&id)) {
            self.put_to_sleep(k);
        }
    }
    /// They lie there. In a good house they are switched off for it now, and anywhere if it is the head that is to be opened; in the others
    /// somebody says that it will not take long.
    pub(super) fn put_to_sleep(&mut self, k: usize) {
        let j = &self.works.jobs[k];
        let (l, by) = (j.lot, j.hands);
        let Held::On(id, at) = j.what else { return };
        let kind = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier >= 3 && self.arch(l) == ANDROID_FACTORY;
        if (kind || at == Seat::Head) && self.p(id).droid.as_ref().is_some_and(|d| d.on) {
            self.works.jobs[k].wake = true;
            self.switch_android(id, false, by);
        }
    }
    /// Out of sight they are simply there.
    fn upon_the_stand(&mut self, k: usize) {
        let j = &self.works.jobs[k];
        let (Some(id), q) = (j.whom(), j.prop()) else { return };
        if self.live.contains(&id) {
            return;
        }
        let Some((at, yaw, _)) = self.p(id).droid.as_deref().map(|d| laid(&q, d)) else { return };
        self.people[id as usize].yaw = yaw;
        self.put_android(id, Berth::Set(q.id, 0), at.into());
    }
    /// And off it again, onto the floor beside it.
    pub(super) fn off_the_stand(&mut self, id: Id, j: &Job) {
        let Some(d) = self.people[id as usize].droid.as_deref_mut() else { return };
        if d.berth != Berth::Set(j.stand, 0) || j.stand == 0 {
            return;
        }
        d.berth = Berth::Free;
        let at: [f32; 3] = (Vec3::from(j.at) + Quat::from_rotation_y(j.yaw) * Vec3::new(0.0, 0.0, -1.1)).into();
        if self.live.contains(&id) {
            self.people[id as usize].at = at;
            self.works.touched.push(id);
        } else {
            self.put_android(id, Berth::Free, at);
        }
    }

    // ------------------------------------------------------------- the hours

    /// The benches of every house, a quarter of an hour at a time. It is the clock that does it, and whoever is standing at the
    /// bench: nobody has to be looking, and nothing goes faster for being looked at.
    pub(super) fn the_two_houses(&mut self) {
        let now = self.clock.t;
        if now - self.works.seen > 2.0 * DAY || self.works.seen > now {
            self.works.seen = now - QUARTER;
        }
        if now - self.works.seen < QUARTER {
            return;
        }
        self.finds_out();
        let mut v = self.houses();
        // (and wherever else somebody has left something)
        for j in &self.works.jobs {
            if !v.iter().any(|h| h.0 == j.lot) {
                v.push((j.lot, true));
            }
        }
        while now - self.works.seen >= QUARTER {
            self.works.seen += QUARTER;
            for (l, makes) in &v {
                self.at_the_benches(*l, (QUARTER / HOUR) as f32);
                if !makes {
                    self.in_the_yard(*l);
                }
            }
        }
    }
    fn at_the_benches(&mut self, l: Place, hours: f32) {
        let busy = self.works.jobs.iter().any(|j| j.lot == l);
        if !busy && self.arch(l) != ANDROID_FACTORY {
            return;
        }
        // whoever was being seen to and is not alive any more, or has been carried off
        let gone: Vec<Id> = self.works.jobs.iter().filter(|j| j.lot == l).filter_map(|j| j.whom()).filter(|i| !self.p(*i).alive() || self.p(*i).droid.is_none()).collect();
        for id in gone {
            self.nothing_more_for(id);
        }
        // (whoever is on their way over to it, where that can be seen, is not lost; and whoever has walked out of a smithy in the middle of it is:
        // the smith does not stand there with the iron in his hand until they are back)
        let lost: Vec<usize> = (0..self.works.jobs.len()).filter(|k| { let j = &self.works.jobs[*k]; j.lot == l && (j.stand != 0 || j.hands != 0) && !j.ready() && j.whom().is_some_and(|i| j.stand == 0 || !self.live.contains(&i)) && !self.on_it(j) }).collect();
        for k in lost {
            (self.works.jobs[k].stand, self.works.jobs[k].hands) = (0, 0);
        }
        for f in self.at_work(l) {
            let mine = self.works.jobs.iter().position(|j| j.lot == l && j.hands == f && !j.ready());
            let Some(k) = mine.or_else(|| self.takes_up(l, f)) else { continue };
            if !self.on_it(&self.works.jobs[k]) {
                // (they are on their way to it)
                continue;
            }
            let n = hours * self.deft(f, l);
            self.works.jobs[k].left -= n;
            self.people[f as usize].practise(Skill::Metal, hours * 0.6);
            if let Some(id) = self.works.jobs[k].whom() {
                // (they get to know one another: one of them has nowhere else to look)
                let now = self.clock.t;
                let t = self.people[id as usize].tie_mut(f, now);
                (t.known, t.last) = ((t.known + 0.04).min(1.0), now);
            }
            self.gets_on(k);
            if self.works.jobs.get(k).is_some_and(|j| j.ready()) {
                self.finished(k);
            }
        }
    }
    /// There is nothing more to be done for somebody. What was to go on them is hung up again.
    pub(super) fn nothing_more_for(&mut self, id: Id) {
        for j in self.works.jobs.extract_if(.., |j| j.has(id)).collect::<Vec<_>>() {
            let rest = match j.what { Held::New(_, v) => v.into_iter().map(|q| Lump::from(q.1)).collect(), _ => vec![] };
            for x in rest.into_iter().chain(match j.ask { Ask::Fit(x) => Some(x), _ => None }) {
                self.shelve(j.lot, Stack::part(x));
            }
        }
    }
    /// What has lain there for days and nobody has begun with, because there is nobody left who could: it is given back, and so is the money.
    /// Whoever is waiting for it need not wait any longer. (One who is only a head so far waits for as long as it takes.)
    pub(super) fn nobody_to_do_it(&mut self, town: u16) {
        let now = self.clock.t;
        let v: Vec<Job> = self.works.jobs.extract_if(.., |j| j.lot.0 == town && j.who != 0 && j.hands == 0 && !j.ready() && j.left >= j.hours && now - j.taken > 4.0 * DAY && !matches!(j.what, Held::New(..))).collect();
        for mut j in v {
            let n = self.from_the_till(j.lot, j.coins);
            let who = if self.p(j.who).alive() { j.who } else { 0 };
            if who != 0 {
                self.people[who as usize].coins += n;
            }
            if let Ask::Fit(x) = j.ask {
                self.shelve(j.lot, Stack::part(x));
            }
            let Held::Part(x) = j.what else { continue };
            if who == PLAYER {
                self.works.word.push((Tone::Word, format!("There is nobody at the works who could see to the {}. They have sent you \u{a4}{n:.2} back, and it lies at the counter.", x.limb.plain())));
                (j.left, j.coins) = (0.0, 0.0);
                self.works.jobs.push(j);
                continue;
            }
            let left = if who != 0 { self.people[who as usize].bag.add(Stack::part(x)) } else { Some(Stack::part(x)) };
            if let Some(s) = left {
                self.shelve(j.lot, s);
            }
        }
    }
    /// The next thing there is to do, for somebody who has just finished something: whoever has paid first, in the order they came.
    fn takes_up(&mut self, l: Place, f: Id) -> Option<usize> {
        let mut order: Vec<usize> = (0..self.works.jobs.len()).filter(|k| { let j = &self.works.jobs[*k]; j.lot == l && j.hands == 0 && !j.ready() }).collect();
        order.sort_by(|a, b| { let (a, b) = (&self.works.jobs[*a], &self.works.jobs[*b]); (a.who == 0).cmp(&(b.who == 0)).then(a.taken.total_cmp(&b.taken)) });
        let rough = self.arch(l) != ANDROID_FACTORY && self.arch(l) != RECYCLER;
        for k in order {
            if let Some(id) = self.works.jobs[k].whom() {
                // (whoever has gone for a walk meanwhile is not worked on)
                let begun = matches!(self.works.jobs[k].what, Held::New(..));
                // (nor whoever sits in one of those machines just now)
                if !begun && !self.is_in(id, l) || self.works.jobs.iter().any(|j| j.has(id) && j.stand != 0) || self.works.engines.iter().any(|e| e.who.contains(&id)) {
                    continue;
                }
                // (the player stays on their feet, and may look about in there meanwhile)
                if !rough && id != PLAYER {
                    let Some(q) = self.free_stand(l, id) else { continue };
                    self.works.jobs[k].hands = f;
                    self.sees_it_coming(k);
                    self.lay_on(k, &q);
                }
            }
            self.works.jobs[k].hands = f;
            return Some(k);
        }
        self.on_its_own_account(l, f)
    }
    /// It is their turn, and they know what for. How they take it goes by what it is, by who it is that is waiting for them there, and by what was
    /// done to them the last time: the lamp over a bench is the same everywhere.
    fn sees_it_coming(&mut self, k: usize) {
        let j = &self.works.jobs[k];
        let (Some(id), f) = (j.whom(), j.hands) else { return };
        let what = match (&j.ask, &j.what) {
            (_, Held::New(..)) => return,
            (Ask::Undo, _) => 1.0,
            // (it is a saw again. But somebody has told them what it is for, and has come along)
            (Ask::Cut, _) => 0.5,
            (Ask::Mend(_), Held::On(_, Seat::Head)) => 0.6,
            (Ask::Fit(_), _) => 0.45,
            (Ask::Mend(_), _) => 0.25,
            _ => 0.06,
        };
        let q = self.p(id);
        if !q.wakeful() {
            return;
        }
        let once = q.memory.iter().filter(|m| m.to == id && m.act == Deed::Unlimbed).map(|m| -m.feel).fold(0.0f32, f32::max);
        let calm = q.tie(f).map_or(0.0, |t| 0.5 * t.trust + 0.2 * t.known).max(0.0);
        let fear = (what * (0.25 + 0.6 * q.nature().temper.neuro + 0.5 * once) * (1.0 - calm)).clamp(0.0, 0.9);
        let h = Mood { fear, surprise: 0.2 * fear, ..Mood::default() };
        let q = &mut self.people[id as usize];
        q.mood.fear = (q.mood.fear + 0.7 * fear).min(1.0);
        q.need.safety = (q.need.safety - 0.25 * fear).max(0.0);
        if self.live.contains(&id) {
            self.works.stirred.push((id, h));
        }
    }
    /// Nobody has asked for anything. There is always the worst of what hangs on the wall; and now and then there is an empty place in
    /// the window, and enough in the till to fill it.
    fn on_its_own_account(&mut self, l: Place, f: Id) -> Option<usize> {
        if self.arch(l) != ANDROID_FACTORY || self.works.jobs.iter().filter(|j| j.lot == l && j.who == 0).count() >= 3 {
            return None;
        }
        let best = self.bench_of(l)?.best;
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, f as i64, (self.works.seen / QUARTER) as i64, 0xBA1]));
        if !r.chance(0.10) {
            return None;
        }
        let till = self.till(l);
        if r.chance(0.7) {
            let stock = &self.lots.get(&l)?.stock;
            let worst = stock.slots.iter().enumerate().filter_map(|(k, s)| s.as_ref()?.lump.as_deref().map(|x| (k, *x))).filter(|(_, x)| x.limb.grade < best && x.limb.soul == 0).min_by_key(|(_, x)| (x.limb.grade, x.limb.seed))?;
            let to = (worst.1.limb.grade + 1).max(2).min(best);
            let (coins, hours) = worst.1.limb.mending(to);
            // (what goes into it has to be bought by somebody)
            let stuff = coins * 0.5;
            if stuff > till * 0.12 {
                return None;
            }
            self.from_the_till(l, stuff);
            self.lots.get_mut(&l)?.stock.slots[worst.0] = None;
            self.book_in(l, 0, Held::Part(worst.1), Ask::Mend(to), Bill { coins: 0.0, hours });
        } else {
            if self.room_in_the_window(l)? == 0 {
                return None;
            }
            if r.chance(0.35) && till > 260.0 && self.duplicates_one(l, &mut r) {
                // (somebody who sells well is sat in the cradle, and there will be two)
                return None;
            }
            let (culture, tier) = { let o = &self.land.towns[l.0 as usize].lots[l.1 as usize].order; (o.culture, o.tier) };
            let (class, model) = one_for_the_window(culture, tier, till, &mut r)?;
            let price = book::model(class, model).price;
            self.from_the_till(l, price * STUFF);
            self.begins(l, 0, (class, model, 0), 0.0);
        }
        let k = self.works.jobs.len() - 1;
        if self.works.jobs[k].whom().is_some() {
            // (it waits for a bench like anybody)
            return None;
        }
        self.works.jobs[k].hands = f;
        Some(k)
    }

    /// A new one is begun. There is somebody there from the first quarter of an hour, though there is not much of them.
    pub(super) fn begins(&mut self, l: Place, who: Id, (class, model, coat): (Class, u8, u8), coins: f32) -> Id {
        let culture = self.land.towns[l.0 as usize].lots[l.1 as usize].order.culture;
        let at = self.entry(l);
        let id = self.make_android(&Draft { model: Some(model), ..Draft::new(class, Role::None, l.0, culture) }, at);
        let q = &mut self.people[id as usize];
        q.home = Some(Post { town: l.0, lot: l.1, spot: u16::MAX });
        q.wear = Default::default();
        let d = q.droid.as_deref_mut().expect("it was made");
        let mut rest = vec![];
        d.head.coat = coat;
        rest.extend(d.torso.take().map(|t| (Seat::Torso, Limb { coat, ..t })));
        for (i, s) in Seat::LIMBS.into_iter().enumerate() {
            rest.extend(d.limbs[i].take().map(|t| (s, Limb { coat, ..t })));
        }
        d.own = [0.0; 5];
        (d.on, d.owner, d.firm) = (false, who, (who == 0).then_some(l));
        let hours = put_together(book::model(class, model).price);
        // on a shelf, for the time being, with the other heads
        let shelf = self.free_place(l, |k| matches!(k, p::WAKING_FRAME | p::HEAD_SHELF));
        match shelf {
            Some(s) => self.sits_in(id, 0, &s),
            None => self.refit(id),
        }
        self.book_in(l, who, Held::New(id, rest), Ask::Make, Bill { coins, hours });
        id
    }
    /// A place for a head in a house that nobody is in.
    pub(super) fn free_place(&mut self, l: Place, ok: impl Fn(u16) -> bool) -> Option<berths::Place> {
        if !self.land.stands(l) {
            return None;
        }
        let all = self.places_in(l);
        // (in the silo there are some who are nobody any more, and they have their places all the same)
        let dark = |q: &berths::Place| q.kind == p::CHOIR && self.mill(l).zip(self.floor_of(l)).is_some_and(|(m, f)| f.stands.iter().position(|s| s.q.id == q.prop).is_some_and(|k| m.kept(k).any(|o| o.0 == q.place)));
        all.iter().find(|q| ok(q.kind) && self.whoever_is_in(q.prop).iter().all(|o| o.0 != q.place) && !dark(q)).copied()
    }
    /// Somebody who is only a head sits in such a place from now on, and does whatever is done there (`Perch::kind`: a lamp nobody knows to be a lamp
    /// gives no light).
    pub(super) fn sits_in(&mut self, id: Id, by: Id, s: &berths::Place) {
        let now = self.clock.t;
        self.people[id as usize].yaw = s.yaw;
        if self.live.contains(&id) {
            // (whoever is looking sees it done: `Stage::stirred`)
            self.people[id as usize].at = s.at;
            if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
                d.berth = Berth::Set(s.prop, s.place);
            }
            self.noted(id);
            self.works.touched.push(id);
        } else {
            self.put_android(id, Berth::Set(s.prop, s.place), s.at);
        }
        let k = self.people[id as usize].perch_mut();
        (k.by, k.since, k.kind, k.turn) = (by, now, Some(s.kind), Quat::from_rotation_y(s.yaw).to_array());
    }
    /// So far has it got, and so much of it is on, or off.
    fn gets_on(&mut self, k: usize) {
        let j = &self.works.jobs[k];
        let done = 1.0 - (j.left / j.hours).clamp(0.0, 1.0);
        let (f, stand) = (j.hands, j.prop());
        if j.ask == Ask::Undo {
            self.comes_apart(k, done);
            return;
        }
        let Held::New(id, _) = j.what else { return };
        let fitted = self.p(id).droid.as_ref().map_or(0, |d| d.all().count() - 1);
        let mut on = fitted;
        loop {
            let Held::New(_, rest) = &mut self.works.jobs[k].what else { return };
            let all = on + rest.len();
            if rest.is_empty() || done < (on + 1) as f32 / (all + 1) as f32 {
                break;
            }
            let (s, x) = rest.remove(0);
            on += 1;
            if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
                if d.fit(Lump::from(x), s).is_ok() {
                    d.own[s.i() - 1] = 1.0;
                }
            }
            if self.live.contains(&id) { self.works.touched.push(id) } else { self.people[id as usize].refitted() }
            // (there is a body now, and it lies as bodies do)
            if s == Seat::Torso && !self.live.contains(&id) {
                if let Some((at, yaw, _)) = self.p(id).droid.as_deref().map(|d| laid(&stand, d)) {
                    (self.people[id as usize].at, self.people[id as usize].yaw) = (at.into(), yaw);
                }
            }
            // it is asked whether it can feel that, and it can
            let q = &mut self.people[id as usize];
            q.mood.surprise = (q.mood.surprise + 0.4).min(1.0);
            q.mood.joy = (q.mood.joy + 0.15).min(1.0);
        }
        // the head is woken before there is much else, for somebody has to say whether it works
        if done > 0.12 && self.p(id).droid.as_ref().is_some_and(|d| !d.on) {
            if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
                (d.on, d.boot, d.charge) = (true, 8.0, 1.0);
            }
            self.people[id as usize].refitted();
            let now = self.clock.t;
            let t = self.people[id as usize].tie_mut(f, now);
            // (it is the first face there is)
            (t.like, t.trust, t.known) = ((t.like + 0.25).min(1.0), (t.trust + 0.3).min(1.0), (t.known + 0.2).min(1.0));
            if self.live.contains(&id) {
                self.works.touched.push(id);
            }
        }
    }
    /// A ticket is worked off.
    fn finished(&mut self, k: usize) {
        let j = self.works.jobs[k].clone();
        let now = self.clock.t;
        let rough = self.bench_of(j.lot).is_some_and(|b| b.rough);
        let mut r = Rng::new(hash(self.seed, &[j.id as i64, 0xD0E]));
        match (&j.what, &j.ask) {
            (_, Ask::Undo) => {
                self.works.jobs.remove(k);
                self.comes_to_the_end(&j);
            }
            (Held::Part(x), ask) => {
                let mut x = *x;
                worked(&mut x.limb, ask, rough, &mut r);
                if j.who == PLAYER {
                    // it lies at the counter with a number on it
                    let line = format!("The {} is done: {}. It lies at the counter for you.", x.limb.plain(), x.limb.grade_name());
                    let j = &mut self.works.jobs[k];
                    (j.what, j.left, j.hands) = (Held::Part(x), 0.0, 0);
                    self.works.word.push((Tone::Word, line));
                    return;
                }
                self.works.jobs.remove(k);
                let who = if j.who != 0 && self.p(j.who).alive() { j.who } else { 0 };
                let left = if who != 0 { self.people[who as usize].bag.add(Stack::part(x)) } else { Some(Stack::part(x)) };
                if let Some(s) = left {
                    self.shelve(j.lot, s);
                }
            }
            (Held::On(id, _), Ask::Cut) => {
                let id = *id;
                self.works.jobs.remove(k);
                self.is_cut_out(id, if j.who != 0 { j.who } else { j.hands });
                self.next_or_off(id, &j);
                if j.who == PLAYER {
                    let line = format!("They have cut {} out of it. What there is lies on the bench, in the order in which it goes. It is all there. Nobody has said that it works.", self.p(id).given);
                    self.works.word.push((Tone::Word, line));
                }
            }
            (Held::On(id, at), ask) => {
                let (id, at) = (*id, *at);
                self.works.jobs.remove(k);
                let was = self.p(id).droid.as_ref().and_then(|d| d.limb(at)).map_or(0, |l| l.grade);
                // (whoever has the papers has it done, and that is who it was. One that has come by itself knows the hands that did it)
                let boss = self.p(id).droid.as_ref().map_or(0, |d| d.owner);
                let by = if j.who != 0 && j.who != id { j.who } else if boss != 0 { boss } else { j.hands };
                let how = if by == j.hands { Leave::Trust } else { Leave::Papers };
                match ask {
                    Ask::Fit(x) => {
                        // what was there goes into the bin for it, and is theirs to sell
                        if let Some(old) = self.comes_off(id, by, how, at) {
                            self.shelve(j.lot, Stack::part(old));
                        }
                        if let Err((x, _)) = self.goes_on(id, by, how, at, *x) {
                            self.shelve(j.lot, Stack::part(x));
                        }
                    }
                    ask => {
                        let l = self.people[id as usize].droid.as_deref_mut().and_then(|d| d.limb_mut(at)).map(|l| { worked(l, ask, rough, &mut r); *l });
                        if let Some(l) = l {
                            let steps = l.grade.saturating_sub(was) as f32;
                            if let Some(d) = self.people[id as usize].droid.as_deref_mut().filter(|_| matches!(ask, Ask::Mend(_))) {
                                d.remember(Past { when: now, what: Change::Mended, seat: Some(at), limb: Some(l), by });
                            }
                            if matches!(ask, Ask::Mend(_)) {
                                self.felt(id, by, Leave::Papers, Change::Mended, at, &l, steps, false);
                            }
                            if self.live.contains(&id) { self.works.touched.push(id) } else { self.people[id as usize].refitted() }
                        }
                    }
                }
                self.next_or_off(id, &j);
                if j.who == PLAYER {
                    let q = self.p(id);
                    let done = q.droid.as_ref().and_then(|d| d.limb(at)).map_or(String::new(), |l| format!(": {}", l.label()));
                    let line = format!("They have finished with {}{done}.", q.given);
                    self.works.word.push((Tone::Word, line));
                }
            }
            (Held::New(id, rest), _) => {
                let (id, rest) = (*id, rest.clone());
                self.works.jobs.remove(k);
                if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
                    for (s, x) in rest {
                        let _ = d.fit(Lump::from(x), s);
                    }
                    d.own = [1.0; 5];
                    (d.on, d.charge) = (true, 1.0);
                }
                let s = &self.land.history.places[j.lot.0 as usize];
                let (of, cold) = (s.culture, super::folk::chill(&self.land, s.x, s.z));
                made::clothe(&mut self.people[id as usize], of, cold, &mut r);
                self.people[id as usize].refitted();
                self.off_the_stand(id, &j);
                if j.who != 0 && self.p(j.who).alive() {
                    self.give_android(id, j.who);
                    if j.who == PLAYER {
                        let q = &mut self.people[id as usize];
                        q.follows = PLAYER;
                        let line = format!("{} is finished, and stands by the bench at the works, and looks at everybody who comes in.", q.name());
                        self.works.word.push((Tone::Gift, line));
                    }
                } else {
                    let tier = self.land.towns[j.lot.0 as usize].lots[j.lot.1 as usize].order.tier;
                    let price = self.p(id).droid.as_ref().map_or(1.0, |d| ticket(d, tier, &mut r));
                    self.into_the_window(j.lot, id, price);
                }
                if self.live.contains(&id) {
                    self.works.touched.push(id);
                }
            }
        }
    }
    /// Somebody can see daylight again on both sides, and has shoulders, and knows who has seen to it.
    pub(super) fn is_cut_out(&mut self, id: Id, by: Id) {
        let now = self.clock.t;
        let Some(d) = self.people[id as usize].droid.as_deref_mut() else { return };
        if !d.cut_out() {
            return;
        }
        d.remember(Past { when: now, what: Change::CutOut, seat: None, limb: None, by });
        d.dread = (d.dread - 0.15).max(0.0);
        let l = d.torso.unwrap_or(d.head);
        if self.p(id).wakeful() {
            self.felt(id, by, Leave::Papers, Change::Mended, Seat::Torso, &l, 2.0, false);
            let q = &mut self.people[id as usize];
            q.mood.joy = (q.mood.joy + 0.4).min(1.0);
            q.need.safety = (q.need.safety + 0.35).min(1.0);
            q.note(now, "They have got me out of it. I had begun to think of it as how large I am.", 0.9, vec![by]);
        }
        if self.live.contains(&id) { self.works.touched.push(id) } else { self.people[id as usize].refitted() }
    }
    /// There may be something else about them that wants doing, while they are lying there. If not, they may get up.
    fn next_or_off(&mut self, id: Id, j: &Job) {
        if let Some(k) = self.works.jobs.iter().position(|o| o.lot == j.lot && o.has(id) && !o.ready()) {
            let o = &mut self.works.jobs[k];
            (o.stand, o.kind, o.at, o.yaw, o.hands, o.wake) = (j.stand, j.kind, j.at, j.yaw, j.hands, o.wake || j.wake);
            return;
        }
        if j.wake {
            self.switch_android(id, true, j.hands);
        }
        self.off_the_stand(id, j);
        self.finds_out();
    }
    /// Back onto the shelf with it, if there is any room; if there is none it is not worth the room it would take.
    pub(super) fn shelve(&mut self, l: Place, s: Stack) {
        let s = Stack { owner: 0, ..s };
        let left = match self.lots.get_mut(&l) { Some(f) => f.stock.add(s), None => Some(s) };
        if let Some(x) = left.and_then(|s| s.lump) {
            self.pressed(l, &x);
        }
    }

    // ------------------------------------------------------------- the window

    /// The round lights in it that nobody stands on.
    fn bare_plinths(&self, l: Place) -> Vec<Prop> {
        self.furniture(l, |k| k == p::PLINTH).into_iter().filter(|q| self.whoever_is_in(q.id).is_empty()).collect()
    }
    /// How many more could stand there than do, or will when they are finished.
    fn room_in_the_window(&self, l: Place) -> Option<usize> {
        let coming = self.works.jobs.iter().filter(|j| j.lot == l && j.who == 0 && matches!(j.what, Held::New(..))).count();
        Some(self.bare_plinths(l).len().saturating_sub(coming))
    }
    /// Everybody with a ticket on who belongs to the house.
    pub(super) fn on_offer(&self, l: Place) -> Vec<Id> {
        self.towns.get(l.0 as usize).map_or(vec![], |t| t.folk.iter().copied().filter(|i| self.p(*i).droid.as_ref().is_some_and(|d| d.price.is_some() && d.firm == Some(l))).collect())
    }
    /// It stands in the window from now on, on a round light, and there is a ticket on it.
    pub(super) fn into_the_window(&mut self, l: Place, id: Id, price: f32) {
        let taken: Vec<u32> = self.towns[l.0 as usize].folk.iter().filter(|i| **i != id).filter_map(|i| match self.p(*i).droid.as_ref()?.berth { Berth::Set(q, _) => Some(q), _ => None }).collect();
        let spot = self.furniture(l, |k| matches!(k, p::PLINTH | p::CHARGING_POST | p::PACKING_CASE)).into_iter().filter(|q| !taken.contains(&q.id)).min_by_key(|q| ([p::PLINTH, p::CHARGING_POST, p::PACKING_CASE].iter().position(|k| *k == q.kind), q.id));
        self.leave_post(id);
        let q = &mut self.people[id as usize];
        (q.role, q.follows) = (Role::None, 0);
        q.home = Some(Post { town: l.0, lot: l.1, spot: u16::MAX });
        let d = q.droid.as_deref_mut().expect("somebody who was made");
        (d.owner, d.firm, d.price) = (0, Some(l), Some(price.max(1.0).round()));
        match spot.and_then(|s| self.p(id).droid.as_deref().map(|d| (laid(&s, d), s))) {
            Some(((at, yaw, _), s)) => {
                self.people[id as usize].yaw = yaw;
                if self.live.contains(&id) {
                    self.people[id as usize].at = at.into();
                    self.people[id as usize].droid.as_deref_mut().expect("just looked").berth = Berth::Set(s.id, 0);
                    self.works.touched.push(id);
                } else {
                    self.put_android(id, Berth::Set(s.id, 0), at.into());
                }
            }
            // (then it stands about in there until there is)
            None => self.refit(id),
        }
    }
    /// Every night the ticket is written again, a little lower. Whoever has stood there for long enough can read, and knows what
    /// comes after that.
    pub(super) fn window_at_night(&mut self, l: Place) {
        for id in self.on_offer(l) {
            let q = &mut self.people[id as usize];
            let nerve = q.nature().temper.neuro;
            let Some(d) = q.droid.as_deref_mut() else { continue };
            let worth = d.worth();
            let price = d.price.unwrap_or(worth);
            let to = (price * 0.985).max(1.0);
            d.price = Some(to.round().max(1.0));
            let low = (1.0 - to / worth.max(1.0)).clamp(0.0, 1.0);
            if d.on {
                d.dread = (d.dread + 0.035 * low * (0.5 + nerve)).min(1.0);
                q.mood.shame = (q.mood.shame + 0.10 * low).min(1.0);
                q.need.purpose = (q.need.purpose - 0.05).max(0.0);
            }
            if to < worth * 0.52 {
                // they do not say where it is going
                if let Some(y) = self.house_in(l.0, false) {
                    self.sent_to_the_yard(id, 0, y);
                }
            }
        }
        // ---- there is a light with nobody on it. Whoever is next is had out of the case, or off the post
        if !self.bare_plinths(l).is_empty() {
            let plinths: Vec<u32> = self.furniture(l, |k| k == p::PLINTH).iter().map(|q| q.id).collect();
            let next = self.on_offer(l).into_iter().find(|i| !self.live.contains(i) && self.p(*i).droid.as_ref().is_some_and(|d| matches!(d.berth, Berth::Set(q, _) if !plinths.contains(&q)) || d.berth == Berth::Free));
            if let Some((id, price)) = next.and_then(|i| Some((i, self.p(i).droid.as_ref()?.price?))) {
                if self.p(id).droid.as_ref().is_some_and(|d| !d.on && !d.head.broken()) {
                    self.wake(id, 0);
                }
                self.into_the_window(l, id, price);
            }
        }
    }

    /// In the first weeks of a place that has only just opened, or in a world where nobody had thought of it: whatever there is to hang
    /// on the walls. The people in the window it makes itself.
    pub(super) fn fill_the_shelves(&mut self, l: Place) {
        let o = self.land.towns[l.0 as usize].lots[l.1 as usize].order;
        let (seed, wealth) = (self.seed, self.land.towns[l.0 as usize].wealth);
        if let Some(f) = self.lots.get_mut(&l) {
            if f.stock.iter().all(|s| s.lump.is_none()) {
                lay_out(seed, l, f, o.culture, o.tier, wealth);
            }
        }
    }
}

/// How much of the price of a new one goes into it: what is bought in. The rest is wages, and what is left.
pub(super) const STUFF: f32 = 0.5;
/// What a house that makes them has behind it, by how good a house it is. What stands in its window costs what some people see in a year, and
/// all of that has to be bought in before anybody buys any of it.
fn behind_it(tier: u8) -> f32 {
    600.0 + 500.0 * tier.min(4) as f32
}

/// What it costs to have somebody cut out of a block, and how long that takes: it goes by how much of it there is to be sawn.
pub fn cutting(d: &Droid) -> Bill {
    Bill { coins: (55.0 + 0.45 * d.mass()).round(), hours: 7.0 + d.mass() / 24.0 }
}
/// How many hours it takes one pair of hands to make a new one of a model that costs so much.
pub fn put_together(price: f32) -> f32 {
    3.0 + 0.004 * price
}

/// What a bench does to a part. Off a rough one it is as good as was asked, and looks like it: there is solder down the side, and
/// it is half way back again to what it was.
fn worked(l: &mut Limb, ask: &Ask, rough: bool, r: &mut Rng) {
    match ask {
        Ask::Mend(to) => {
            l.mend(*to);
            if rough {
                l.wear = 45 + r.below(30) as u8;
                l.soil[3] = 2 + r.below(5) as u8;
                l.soil[2] = r.below(5) as u8;
                if r.chance(0.12) {
                    // (it was like that when it was brought in)
                    l.wear_by(60.0 * l.class.tough());
                }
            }
        }
        Ask::Spray(c) => (l.coat, l.mark) = ((*c).min(book::SPRAYS.len() as u8), 0),
        _ => {}
    }
}

/// What is asked for somebody who stands there whole: what is in the book, or what their parts are worth, and a little for the light.
fn ticket(d: &Droid, tier: u8, r: &mut Rng) -> f32 {
    let new = d.all().all(|(_, l)| l.grade == 5 && l.wear < 10);
    let k = if new { 1.0 + 0.02 * tier as f32 } else { 1.08 };
    (d.worth() * k * r.range(1.0, 1.08)).round().max(4.0)
}

/// Which sort such a house would make for its own window: what is worn by the people round it, and what it can pay for.
fn one_for_the_window(culture: u8, tier: u8, till: f32, r: &mut Rng) -> Option<(Class, u8)> {
    for _ in 0..6 {
        let c = Class::ALL[r.weighted(&Class::ALL.map(|c| c.share()))];
        let m = book::pick(c, culture, r);
        if book::model(c, m).price * STUFF < till * (0.35 + 0.08 * tier as f32) {
            return Some((c, m));
        }
    }
    None
}

/// The furniture of one house, where it stands in the world, with the numbers it has there.
pub(super) fn stands_in(land: &Land, l: Place, ok: impl Fn(u16) -> bool) -> Vec<Prop> {
    let h = land.raise(l.0, l.1);
    let s = &h.stand;
    h.plan.c.props.iter().enumerate().filter(|(_, q)| ok(q.kind)).map(|(i, q)| {
        let (x, z) = s.point(q.pos[0], q.pos[2]);
        let id = (hash(0x9A0B, &[s.x as i64, s.z as i64, i as i64]) & 0x7FFF_FFFF) as u32 | 1;
        Prop { id, pos: [x, q.pos[1] + s.y as f32, z], yaw: s.yaw(q.yaw), ..q.clone() }
    }).collect()
}

// ---------------------------------------------------------------------------------------- the first morning

/// The next part to come into a house, whatever has become of the ones before it: the same one every time in the same world, and
/// nobody's dice are touched. `well`, 0..4, is how well off those are who bring it.
pub(super) fn next_in(seed: u64, l: Place, f: &mut Firm, culture: u8, well: f32, new: bool) -> Lump {
    f.had += 1;
    let mut r = Rng::new(hash(seed, &[l.0 as i64, l.1 as i64, f.had as i64, 0x9A27]));
    let c = Class::ALL[r.weighted(&Class::ALL.map(|c| c.share()))];
    let m = book::pick(c, culture, &mut r);
    let of = book::model(c, m);
    // (more arms than anything; and nobody hangs up the legs of something that has none)
    let mut seats = vec![(Seat::Torso, 0.35)];
    if of.arms { seats.extend([(Seat::ArmL, 1.0), (Seat::ArmR, 1.0)]) }
    if of.gear.legs() { seats.extend([(Seat::LegL, 0.7), (Seat::LegR, 0.7)]) }
    let s = seats[r.weighted(&seats.iter().map(|s| s.1).collect::<Vec<_>>())].0;
    let mut x = Limb::new(c, m, s, r.next_u64() as u32);
    if !new {
        let v = (1.2 + 0.55 * well + r.normal(0.0, 0.9)).clamp(-0.4, 4.4);
        x.wear_by((5.0 - v.max(0.0)) * 100.0 * c.tough());
        x.off = 1 + r.below(3) as u8;
        for n in &mut x.soil {
            *n = (r.f32() * (6.0 - well)).max(0.0) as u8;
        }
        if r.chance(0.10) {
            x.coat = 1 + r.below(book::SPRAYS.len()) as u8;
        }
    }
    Lump::from(x)
}
/// How many of them such a place would like to have.
pub(super) fn due(trade: u16, tier: u8) -> usize {
    match trade { ANDROID_FACTORY => 8 + 2 * tier.min(4) as usize, RECYCLER => 26 - 2 * tier.min(4) as usize, _ => 0 }
}
/// What hangs on the pegs and lies in the bins on the first morning.
pub fn lay_out(seed: u64, l: Place, f: &mut Firm, culture: u8, tier: u8, wealth: f32) {
    let n = due(f.trade, tier);
    if n == 0 {
        return;
    }
    let made = f.trade == ANDROID_FACTORY;
    if f.stock.slots.len() < 49 {
        f.stock.slots.resize(49, None);
    }
    for _ in 0..n {
        let new = made && hash01(seed, &[l.0 as i64, l.1 as i64, f.had as i64, 0x9A28]) < 0.25 + 0.17 * tier as f32;
        let well = if made { 1.0 + 0.7 * tier as f32 } else { 0.5 * (wealth + tier as f32) };
        let x = next_in(seed, l, f, culture, well, new);
        let _ = f.stock.add(Stack::part(x));
    }
}
/// And who stands in the window. They go to the end of the books, like everybody who was made, with dice of their own.
pub fn open_houses(land: &Land, all: &mut Vec<Person>, lots: &mut Lots, clock: &Clock, seed: u64) {
    let mut v: Vec<Place> = lots.iter().filter(|(l, f)| matches!(f.trade, ANDROID_FACTORY | RECYCLER) && land.stands(**l) && !f.staff.is_empty()).map(|q| *q.0).collect();
    v.sort_unstable();
    for l in v {
        let t = &land.towns[l.0 as usize];
        let o = t.lots[l.1 as usize].order;
        let f = lots.get_mut(&l).expect("one of them");
        if f.stock.iter().all(|s| s.lump.is_none()) {
            lay_out(seed, l, f, o.culture, o.tier, t.wealth);
        }
        if f.trade != ANDROID_FACTORY {
            continue;
        }
        f.coins += behind_it(o.tier);
        let mut r = Rng::new(hash(seed, &[l.0 as i64, l.1 as i64, 0x57A9D]));
        let place = &land.history.places[l.0 as usize];
        let cold = super::folk::chill(land, place.x, place.z);
        let mut last: Option<Id> = None;
        for q in stands_in(land, l, |k| matches!(k, p::PLINTH | p::CHARGING_POST | p::PACKING_CASE)) {
            // the window is mostly full, the posts and the cases now and then
            let odds = match q.kind { p::PLINTH => 0.62 + 0.08 * o.tier as f32, p::CHARGING_POST => 0.25, _ => 0.18 };
            if !r.chance(odds) {
                continue;
            }
            let c = Class::ALL[r.weighted(&Class::ALL.map(|c| c.share()))];
            let new = r.chance([0.15, 0.35, 0.75, 0.95, 1.0][o.tier.min(4) as usize]) || q.kind == p::PACKING_CASE;
            let years = if new { 0.0 } else { r.range(1.0, 15.0) };
            let means = if new { made::NEW } else { (0.5 * (t.wealth + o.tier as f32)).clamp(0.6, 3.6) };
            let id = all.len() as Id;
            let mut a = android(id, &Draft { years, means, ..Draft::new(c, Role::None, l.0, o.culture) }, clock, &mut r);
            made::clothe(&mut a, o.culture, cold, &mut r);
            a.home = Some(Post { town: l.0, lot: l.1, spot: u16::MAX });
            a.house = Some(o.tier.min(4));
            let d = a.droid.as_deref_mut().expect("it was made");
            let price = ticket(d, o.tier, &mut r);
            (d.owner, d.firm, d.price, d.berth) = (0, Some(l), Some(price), Berth::Set(q.id, 0));
            // (whoever has been sent for goes in the dark)
            d.on = q.kind != p::PACKING_CASE;
            if !new {
                d.remember(Past { when: clock.t - r.range(1.0, 20.0) as f64 * DAY, what: Change::Sold, seat: None, limb: None, by: 0 });
            }
            let (at, yaw, _) = laid(&q, d);
            d.shadow(&mut a.body);
            (a.at, a.yaw) = (at.into(), yaw);
            all.push(a);
            // whoever stands next to somebody for weeks gets to know them
            if let Some(o) = last.filter(|_| q.kind == p::PLINTH) {
                for (x, y) in [(id, o), (o, id)] {
                    let like = r.range(0.0, 0.5);
                    let t = all[x as usize].tie_mut(y, clock.t);
                    (t.like, t.trust, t.known) = (like, like * 0.5, r.range(0.2, 0.6));
                }
            }
            if q.kind == p::PLINTH {
                last = Some(id);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------- over the counter, and in sight

impl Stage {
    /// Everything a machine at a works finds when somebody steps up to it: in their bag, on whoever is in their bag or in their hands,
    /// and on whoever is with them. What they have on the bench already it does not find twice.
    pub fn bench_parts(&self, by: Id, l: Place) -> Vec<OnBench> {
        let bag = &self.soc.p(by).bag;
        let mut v: Vec<OnBench> = bag.slots.iter().enumerate().filter_map(|(i, s)| Some(OnBench { which: Which::Slot(i), limb: s.as_ref()?.lump.as_ref()?.limb, whose: "in the bag".into(), there: true })).filter(|o| o.limb.soul == 0).collect();
        let near = if by == PLAYER && self.you.here { self.you.pos } else { self.get(by).map_or_else(|| self.soc.whereabouts(by).into(), |a| a.pos) };
        let mut who: Vec<Id> = bag.iter().filter_map(|s| s.lump.as_ref()).map(|l| l.limb.soul).filter(|i| *i != 0).collect();
        for a in self.live.iter().flatten().filter(|a| (a.pos - near).length() < 9.0) {
            let q = self.soc.p(a.id);
            if q.droid.as_ref().is_some_and(|d| d.price.is_none() && (d.owner == by || q.follows == by || a.id == by || d.berth.bearer() == Some(by))) && !who.contains(&a.id) {
                who.push(a.id);
            }
        }
        if self.soc.p(by).made() && !who.contains(&by) {
            who.insert(0, by);
        }
        // (a works makes what is not there. In the street they mend what one brings)
        let makes = self.soc.bench_of(l).is_some_and(|b| !b.rough);
        for id in who {
            let q = self.soc.p(id);
            let Some(d) = q.droid.as_ref().filter(|_| q.alive()) else { continue };
            let free = |s: &Seat| !self.soc.being_seen_to(id, Some(*s));
            if let Some(b) = &d.press {
                // (they would have to be got out of that first, and until then there is only the one thing to be seen to)
                if makes && free(&Seat::Torso) {
                    v.push(OnBench { which: Which::Fitted(id, Seat::Torso), limb: Limb { grade: 0, ..b.with.map_or(d.head, |l| l.limb) }, whose: q.given.clone(), there: true });
                }
                continue;
            }
            v.extend(d.all().filter(|(s, _)| free(s)).map(|(s, l)| OnBench { which: Which::Fitted(id, s), limb: *l, whose: q.given.clone(), there: true }));
            v.extend(d.lacks().filter(|s| makes && free(s)).filter_map(|s| Some(OnBench { which: Which::Fitted(id, s), limb: self.soc.one_like_it(id, s)?, whose: q.given.clone(), there: false })));
        }
        v
    }
    /// What would have to be made for a place where there is nothing, if that is what is meant.
    fn to_be_made(&self, w: Which) -> Option<Limb> {
        let Which::Fitted(id, s) = w else { return None };
        self.soc.p(id).droid.as_ref().filter(|d| d.lacks().any(|q| q == s))?;
        self.soc.one_like_it(id, s)
    }
    /// The part itself, wherever it is, and whether it may be left there.
    fn the_part(&self, by: Id, w: Which) -> Result<Limb, String> {
        let gone = || "It is not there any more.".to_string();
        match w {
            Which::Slot(i) => self.soc.p(by).bag.slots.get(i).and_then(|s| s.as_ref()).and_then(|s| s.lump.as_ref()).map(|l| l.limb).filter(|l| l.soul == 0).ok_or_else(gone),
            Which::Fitted(id, s) => {
                let q = self.soc.p(id);
                let l = q.droid.as_ref().and_then(|d| d.limb(s)).copied().or_else(|| self.to_be_made(w)).ok_or_else(gone)?;
                if self.soc.being_seen_to(id, Some(s)) {
                    return Err(format!("They have that written down already: {}'s {}.", q.given, s.name()));
                }
                if by != id {
                    self.may_touch(by, id)?;
                }
                Ok(l)
            }
        }
    }
    /// Is that somebody who sees to such things for whoever comes by, and is at it now? And has one anything with one that could be seen to? In a
    /// street that has no works it is the smith, or the man at the garage, and one has to ask him.
    pub(super) fn mends_for_one(&self, id: Id) -> Option<Place> {
        let q = self.soc.p(id);
        if !matches!(q.role, Role::Mechanic | Role::Engineer | Role::Scientist | Role::Smith | Role::Keeper) {
            return None;
        }
        let l = q.post.map(|w| (w.town, w.lot))?;
        let me = self.soc.p(PLAYER);
        let with = me.made() || me.bag.iter().any(|s| s.lump.is_some()) || self.live.iter().flatten().any(|a| { let q = self.soc.p(a.id); q.made() && (q.follows == PLAYER || q.droid.as_ref().is_some_and(|d| d.owner == PLAYER)) });
        (with && self.soc.at_work(l).contains(&id) && self.soc.bench_of(l).is_some()).then_some(l)
    }
    fn bench_here(&self, l: Place) -> Result<Bench, String> {
        self.soc.bench_of(l).ok_or_else(|| if self.soc.lots.get(&l).is_some_and(|f| f.trade == ANDROID_FACTORY) { "There is nobody here who could do that.".to_string() } else { "This is no place to have that done.".into() })
    }
    /// It is paid for, and left there: out of the bag, or on whoever has it on.
    fn leave_it(&mut self, by: Id, l: Place, what: Which, ask: Ask, bill: Bill) -> Result<Bill, String> {
        if self.soc.p(by).coins < bill.coins {
            return Err(format!("It would be \u{a4}{:.2}, and you have not got that.", bill.coins));
        }
        let held = match what {
            Which::Slot(i) => match self.soc.p_mut(by).bag.slots[i].take().and_then(|s| s.lump) { Some(x) => Held::Part(*x), None => return Err("It is not there any more.".into()) },
            Which::Fitted(id, s) => Held::On(id, s),
        };
        self.soc.p_mut(by).coins -= bill.coins;
        self.soc.into_the_till(l, bill.coins);
        self.soc.book_in(l, by, held, ask, bill);
        if let (Which::Slot(i), Some(j)) = (what, self.soc.works.jobs.last_mut()) {
            j.slot = i as u16;
        }
        let at = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
        self.events.push(Event::Sound { name: "coin", at: at + Vec3::Y, loud: 0.4 });
        self.rings_up(at);
        // (nobody at the bench now is a reason to say so, and not a reason to say no)
        if by == PLAYER && self.soc.at_work(l).is_empty() {
            self.toast(Tone::Word, "There is nobody at the bench just now. They will see to it when there is.");
        }
        Ok(bill)
    }
    /// It is to be made as good as that. What that costs is paid now, and it is done when somebody has done it. Where there is nothing, something of
    /// its own make is made for that place, from the frame up.
    pub fn mend_part(&mut self, by: Id, l: Place, what: Which, to: u8) -> Result<Bill, String> {
        if let Which::Fitted(id, _) = what {
            if self.soc.p(id).droid.as_ref().is_some_and(|d| d.press.is_some()) {
                return self.have_them_cut_out(by, l, id);
            }
        }
        let part = self.the_part(by, what)?;
        let bench = self.bench_here(l)?;
        let new = self.to_be_made(what).is_some();
        if new && bench.rough {
            return Err(format!("They mend what there is, here. For a new {} one would have to go to a works.", part.seat.kind()));
        }
        if !new && !bench.takes(&part) {
            return Err(TOO_FAR_GONE.into());
        }
        let best = to.min(bench.best);
        if best < to && best <= part.grade {
            return Err(format!("They could not make it any better than it is, here. {} is what they can do.", capital(crate::droid::GRADES[best as usize])));
        }
        let (coins, hours) = part.mending(best);
        if coins <= 0.0 {
            return Err("There is nothing the matter with it.".into());
        }
        let coins = if bench.rough { (coins * ROUGH).max(1.0) } else { coins };
        let ask = if new { Ask::Fit(Lump::from(Limb { grade: best.max(1), ..part })) } else { Ask::Mend(best) };
        let bill = self.leave_it(by, l, what, ask, Bill { coins, hours })?;
        if by == PLAYER && best < to {
            self.toast(Tone::Word, format!("They will make it {}, and that is as good as it gets here.", crate::droid::GRADES[best as usize]));
        }
        Ok(bill)
    }
    /// Whoever has been through a press is put on the bench, and cut out of it, along the seams, as far as anybody can still find them.
    pub fn have_them_cut_out(&mut self, by: Id, l: Place, id: Id) -> Result<Bill, String> {
        let bench = self.bench_here(l)?;
        let q = self.soc.p(id);
        let bill = q.droid.as_deref().filter(|d| q.alive() && d.press.is_some()).map(cutting).ok_or_else(|| format!("{} has nothing round them that could be cut.", q.given))?;
        if bench.rough {
            return Err("It takes a saw as long as this room, and somebody who knows where to stop. One would have to go to a works.".into());
        }
        if self.soc.being_seen_to(id, None) {
            return Err(format!("They have {} written down already.", q.given));
        }
        if by != id {
            self.may_touch(by, id)?;
        }
        self.leave_it(by, l, Which::Fitted(id, Seat::Torso), Ask::Cut, bill)
    }
    /// Another colour: `coat` is a place in `book::SPRAYS`, counted from one; nought takes it off again.
    pub fn respray(&mut self, by: Id, l: Place, what: Which, coat: u8) -> Result<Bill, String> {
        let part = self.the_part(by, what)?;
        if self.bench_here(l)?.rough {
            return Err("There is no booth here to do it in.".into());
        }
        if self.to_be_made(what).is_some() {
            return Err("There is nothing there to be sprayed.".into());
        }
        let coat = coat.min(book::SPRAYS.len() as u8);
        if part.coat == coat {
            return Err("It is that colour already.".into());
        }
        self.leave_it(by, l, what, Ask::Spray(coat), Bill { coins: 6.0, hours: 0.5 })
    }
    /// Somebody is handed over the counter, by whoever has the papers for them, for what they bring. In a works they stand in the window from now
    /// on; in a yard they are taken to pieces when it is their turn, and are a head on a shelf. (`scrap_droid` is the end of them.)
    pub fn part_with(&mut self, by: Id, l: Place, id: Id) -> Result<f32, String> {
        let q = self.soc.p(id);
        let given = q.given.clone();
        if !q.alive() || q.droid.as_ref().is_none_or(|d| d.owner != by) || by == 0 {
            return Err(format!("You have no papers for {given}."));
        }
        if self.soc.being_seen_to(id, None) {
            return Err(format!("They have {given} on the bench."));
        }
        if let Some(at) = self.get(id).map(|a| a.pos) {
            self.soc.p_mut(id).at = at.into();
        }
        if !self.soc.is_in(id, l) && self.soc.p(id).droid.as_ref().is_none_or(|d| d.berth.bearer() != Some(by)) {
            return Err(format!("{given} is not here."));
        }
        let Some(d) = self.soc.is_rid_of_them(by, id, l) else { return Err("They would not put that in the window, or they have not got the money for it today.".into()) };
        // (the ticket for them, if they were in the bag; and whoever was following is not any more)
        self.soc.p_mut(by).bag.slots.iter_mut().filter(|s| s.as_ref().and_then(|s| s.lump.as_ref()).is_some_and(|x| x.limb.soul == id)).for_each(|s| *s = None);
        if let Some(a) = self.get_mut(id) {
            a.react = React::None;
        }
        let at = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
        self.events.push(Event::Sound { name: "coin", at: at + Vec3::Y, loud: 0.4 });
        self.rings_up(at);
        if by == PLAYER {
            self.toast(Tone::Harm, format!("\u{a4}{:.2}. {given} looks at you, and then at the counter.", -d.bill));
        }
        Ok(-d.bill)
    }
    /// What somebody has there, and how far it has got.
    pub fn tickets(&self, by: Id, l: Place) -> Vec<Ticket> {
        self.soc.works.jobs.iter().filter(|j| j.who == by && j.lot == l).map(|j| Ticket { id: j.id, label: match j.whom() { Some(id) => format!("{}: {}", self.soc.p(id).given, j.label()), None => j.label() }, left: j.left.max(0.0), begun: j.hands != 0, whom: j.whom().unwrap_or(0) }).collect()
    }
    /// They would like to have it back after all. What nobody has begun with is handed over the counter again, and the money too; what is
    /// lying there in pieces they finish, and it has been paid for.
    pub fn take_back(&mut self, by: Id, l: Place, ticket: u32) -> Result<f32, String> {
        let Some(k) = self.soc.works.jobs.iter().position(|j| j.id == ticket && j.who == by && j.lot == l) else { return Err("They have nothing written down by that number.".into()) };
        let j = &self.soc.works.jobs[k];
        if j.ready() {
            self.call_for(by, l);
            return Ok(0.0);
        }
        if j.left < j.hours || matches!(j.what, Held::New(..)) {
            return Err("They have begun with it already.".into());
        }
        let back = j.coins;
        if self.soc.till(l) < back {
            return Err("There is not that much in the till today.".into());
        }
        let j = self.soc.works.jobs.remove(k);
        let n = self.soc.from_the_till(l, back);
        self.soc.p_mut(by).coins += n;
        if let Some(id) = j.whom() {
            self.soc.next_or_off(id, &j);
        }
        for x in [match j.what { Held::Part(x) => Some(x), _ => None }, match j.ask { Ask::Fit(x) => Some(x), _ => None }].into_iter().flatten() {
            self.hand_over(by, Stack::part(x), j.slot as usize);
        }
        Ok(n)
    }
    /// Into the bag, where it came out of if that is still empty; and if there is no room anywhere it lies at their feet.
    fn hand_over(&mut self, by: Id, s: Stack, slot: usize) {
        let bag = &mut self.soc.p_mut(by).bag;
        let left = match bag.slots.get_mut(slot) { Some(place @ None) => { *place = Some(s); None } _ => bag.add(s) };
        if let Some(s) = left {
            let at = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
            self.drop_at(s, at + Vec3::Y, Vec3::ZERO);
        }
    }
    /// Whatever is ready is handed over. Says how many things that was.
    pub fn call_for(&mut self, by: Id, l: Place) -> usize {
        let v: Vec<Job> = self.soc.works.jobs.extract_if(.., |j| j.who == by && j.lot == l && j.ready() && matches!(j.what, Held::Part(_))).collect();
        let n = v.len();
        for j in v {
            let Held::Part(x) = j.what else { continue };
            self.hand_over(by, Stack::part(x), j.slot as usize);
            if by == PLAYER {
                self.toast(Tone::Gift, format!("The {}. They have wrapped it in a newspaper.", x.limb.label()));
            }
        }
        n
    }

    /// Whoever stands there with a ticket on, and what can be made to order.
    pub fn for_sale(&self, l: Place) -> Vec<Offered> {
        let mut v = vec![];
        for id in self.soc.on_offer(l) {
            let q = self.soc.p(id);
            let Some((d, price)) = q.droid.as_ref().and_then(|d| Some((d, d.price?))) else { continue };
            v.push(Offered { what: Wanted::Standing(id), name: q.name(), words: d.model().blurb.into(), price, grades: Seat::ALL.map(|s| d.limb(s).map(|l| l.grade)) });
        }
        let makes = self.soc.lots.get(&l).is_some_and(|f| f.trade == ANDROID_FACTORY) && !self.soc.fitters(l).is_empty();
        let culture = self.soc.land.towns.get(l.0 as usize).and_then(|t| t.lots.get(l.1 as usize)).map_or(2, |q| q.order.culture);
        for c in Class::ALL.into_iter().filter(|_| makes) {
            for (i, m) in book::models(c).iter().enumerate().filter(|(_, m)| !crate::droid::crew::is(m) && (m.homes.is_empty() || m.homes.contains(&culture))) {
                let grades = Seat::ALL.map(|s| (matches!(s, Seat::Head | Seat::Torso) || s.arm() && m.arms || s.leg() && m.gear.legs()).then_some(5));
                v.push(Offered { what: Wanted::Order { class: c, model: i as u8, coat: 0 }, name: m.name.into(), words: m.blurb.into(), price: m.price, grades });
            }
        }
        v
    }
    /// Whoever has been standing there goes along with whoever has paid. One that is to be made is begun, and is somebody from then
    /// on; it is finished when it is finished.
    pub fn buy_droid(&mut self, by: Id, l: Place, what: Wanted) -> Result<Id, String> {
        let price = match what {
            Wanted::Standing(id) => self.soc.p(id).droid.as_ref().filter(|_| self.soc.p(id).alive()).and_then(|d| d.price).or_else(|| self.soc.head_price(l, id)),
            Wanted::Order { class, model, .. } => {
                if self.soc.fitters(l).is_empty() || !self.soc.lots.get(&l).is_some_and(|f| f.trade == ANDROID_FACTORY) {
                    return Err("There is nobody here who could make one.".into());
                }
                Some(book::model(class, model).price)
            }
        };
        let Some(price) = price else { return Err("It has been sold.".into()) };
        if self.soc.p(by).coins < price {
            return Err(format!("It is \u{a4}{price:.2}, and you have not got that."));
        }
        let at = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
        self.events.push(Event::Sound { name: "coin", at: at + Vec3::Y, loud: 0.5 });
        self.rings_up(at);
        match what {
            Wanted::Standing(id) => {
                if !self.soc.bought(id, by, l, price) {
                    return Err("They would not let it go.".into());
                }
                let still = self.soc.p(id).droid.as_ref().is_some_and(|d| d.berth.fixed());
                if by == PLAYER {
                    self.soc.p_mut(id).follows = PLAYER;
                }
                let whole = self.soc.p(id).droid.as_ref().is_some_and(|d| d.go() != crate::droid::Go::Not);
                let below = self.soc.is_down_there(id, l) && self.get(id).is_none_or(|a| (a.pos - at).length() > 4.0);
                if (below || matches!(self.soc.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Line(_)))) && self.soc.is_sent_for(id, by, l) {
                    // they have to be fetched: round on the rail, or up on the chain
                    if by == PLAYER {
                        let given = self.soc.p(id).given.clone();
                        self.toast(Tone::Gift, if below { format!("{given} is yours. Somebody turns a crank, and a long way down something begins to move. It will take a minute or two.") } else { format!("{given} is yours. The rail will bring them round.") });
                    }
                } else if whole {
                    if let Some(from) = self.get(id).map(|a| a.pos).filter(|_| still) {
                        // down from there, and along
                        let to = self.step_off(from, 3, |q| (q - at).length()).unwrap_or(from);
                        self.put_android(id, Berth::Free, to);
                        if let Some(a) = self.get_mut(id).filter(|a| !a.put && by == PLAYER) {
                            a.react = React::Follow { who: PLAYER };
                        }
                    } else {
                        let w = self.soc.whereabouts(id);
                        self.put_android(id, Berth::Free, w.into());
                    }
                } else if self.lift(by, id).is_err() {
                    // it is fetched down off the shelf for whoever has paid; and if they have no hand free for it, it is set down
                    // beside them
                    let (here, yaw) = if by == PLAYER { (self.you.pos, self.you.yaw) } else { (self.soc.p(by).at.into(), self.soc.p(by).yaw) };
                    let beside = here + Quat::from_rotation_y(yaw) * Vec3::new(0.35, 0.0, -0.55);
                    self.put_android(id, Berth::Free, beside + Vec3::Y * 0.1);
                    if self.lift(by, id).is_err() {
                        self.refit(id);
                    }
                }
                Ok(id)
            }
            Wanted::Order { class, model, coat } => {
                self.soc.p_mut(by).coins -= price;
                self.soc.into_the_till(l, price);
                Ok(self.soc.begins(l, by, (class, model, coat.min(book::SPRAYS.len() as u8)), price))
            }
        }
    }

    /// What hangs where, in the houses in sight: which rack, which of its pegs, and what. Every part has a peg it would rather hang on, so
    /// that when one is sold its peg is bare and the others are where they were.
    pub fn racked(&self) -> Vec<(u32, u8, &Lump)> {
        let mut out = vec![];
        let mut lots: Vec<Place> = self.about(self.you.pos, 56.0, 26.0, |q| berths::pegs(q.kind) > 0).into_iter().filter_map(|q| self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32)).collect();
        lots.sort_unstable();
        lots.dedup();
        for l in lots {
            let Some(f) = self.soc.lots.get(&l) else { continue };
            let mut free: Vec<(u32, u16, u8)> = self.soc.furniture(l, |k| berths::pegs(k) > 0).iter().flat_map(|q| (0..berths::pegs(q.kind) as u8).map(move |i| (q.id, q.kind, i))).collect();
            let mut v: Vec<&Lump> = f.stock.iter().filter_map(|s| s.lump.as_deref()).filter(|x| x.limb.seat != Seat::Head).collect();
            v.sort_by_key(|x| hash(x.limb.seed as u64, &[x.limb.seat as i64]));
            for x in v {
                let goes = |k: u16| berths::hangs(k).is_some_and(|s| s == x.limb.seat || s.goes(x.limb.seat));
                let likes = |q: &(u32, u16, u8)| hash01(x.limb.seed as u64, &[q.0 as i64, q.2 as i64]);
                let Some(k) = (0..free.len()).filter(|k| goes(free[*k].1)).max_by(|a, b| likes(&free[*a]).total_cmp(&likes(&free[*b]))) else { continue };
                let (prop, _, i) = free.swap_remove(k);
                out.push((prop, i, x));
            }
        }
        out
    }
    /// One of them is taken down, and into somebody's bag. In a house that belongs to somebody that is what it looks like.
    pub fn off_the_peg(&mut self, by: Id, prop: u32, peg: u8) -> Result<(), String> {
        let Some(x) = self.racked().into_iter().find(|q| (q.0, q.1) == (prop, peg)).map(|q| *q.2) else { return Err("There is nothing on that peg.".into()) };
        let near = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
        let Some(q) = self.find_prop(near, 5.0, |q| q.id == prop) else { return Err("It is too far away for that.".into()) };
        let Some(l) = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32) else { return Err("There is nothing on that peg.".into()) };
        let owner = self.landlord(q.pos[0].floor() as i32, q.pos[2].floor() as i32);
        let bag = &mut self.soc.p_mut(by).bag;
        let Some(place) = bag.slots.iter().position(|s| s.is_none()) else { return Err("There is no room left in the bag.".into()) };
        bag.slots[place] = Some(Stack { owner, ..Stack::part(x) });
        self.soc.out_of_stock(l, &x);
        self.events.push(Event::Sound { name: "metal", at: Vec3::from(q.pos) + Vec3::Y * 1.4, loud: 0.4 });
        if owner != 0 && owner != by {
            if by == PLAYER {
                self.caught(owner, x.worth());
            } else {
                let seen = self.onlookers(&[by]);
                self.soc.wrong(super::person::Deed::Stole, by, owner, -0.4, q.pos, &seen);
            }
        }
        Ok(())
    }

    /// The benches as one sees them: whoever's turn it is goes over to one and lies down on it, those who are on one are worked on, and
    /// whatever is ready is given to whoever has come for it.
    pub(super) fn at_the_works(&mut self, dt: f32) {
        self.belts(dt);
        if self.soc.works.jobs.is_empty() {
            return;
        }
        let v: Vec<(Id, Prop, Id, Place, bool, bool)> = self.soc.works.jobs.iter().filter(|j| !j.ready()).filter_map(|j| Some((j.whom()?, j.prop(), j.hands, j.lot, matches!(j.what, Held::New(..)), j.ask == Ask::Undo))).collect();
        for (id, q, hands, l, new, undo) in v {
            let Some(a) = self.get(id) else { continue };
            let (pos, moves) = (a.pos, !a.put && a.bound == super::live::Bound::Free && !matches!(a.react, React::Down { .. }));
            // (the books want to know whether they are still there)
            self.soc.p_mut(id).at = pos.into();
            if q.id == 0 {
                continue;
            }
            let Some(d) = self.soc.p(id).droid.as_deref() else { continue };
            let (at, yaw, high) = laid(&q, d);
            let (on, there) = (d.on, d.berth == Berth::Set(q.id, 0));
            if !there {
                let foot = Vec3::from(q.pos) + Quat::from_rotation_y(q.yaw) * Vec3::new(0.0, 0.0, -1.0);
                let far = (pos - foot).length();
                let Some(j) = self.soc.works.jobs.iter_mut().find(|j| j.stand == q.id && j.has(id) && !j.ready()) else { continue };
                if far > 40.0 {
                    // (gone, with whoever they came with. Then it is somebody else's turn, and theirs when they are back)
                    (j.stand, j.hands, j.way) = (0, 0, 0.0);
                    continue;
                }
                let was = j.way;
                j.way += dt;
                if undo && was <= 0.0 && moves && on && self.soc.walks_out(id) {
                    // (it has seen the belt, and there is nothing in it any more that would make it go there)
                    if let Some(a) = self.get_mut(id) {
                        a.halt();
                        a.react = React::Flee { from: foot, t: 14.0 };
                        a.feel("fear", 0.8);
                    }
                    continue;
                }
                // over there on their own feet; and whoever cannot get through to it is lifted across in the end
                if moves && on && !new && far > 1.3 && was < 50.0 {
                    // (told once, and again if anything has come between)
                    if was <= 0.0 || (was / 3.0) as i32 != ((was + dt) / 3.0) as i32 {
                        self.over_to(id, foot, l);
                    }
                    continue;
                }
                // one gets up on it by oneself, or is lifted
                self.soc.p_mut(id).yaw = yaw;
                self.put_android(id, Berth::Set(q.id, 0), at);
                if let Some(k) = self.soc.works.jobs.iter().position(|j| j.has(id) && j.stand == q.id && !j.ready()) {
                    self.soc.put_to_sleep(k);
                    self.refit(id);
                }
            }
            let on = on && self.soc.p(id).droid.as_ref().is_some_and(|d| d.on);
            let Some(a) = self.get_mut(id) else { continue };
            if a.lay.is_some() {
                // a head stands in the hollow at the end of it; and one with a trunk to it lies on its back
                let turn = Quat::from_rotation_y(yaw);
                let (to, turn) = high.map_or((at, turn), |h| (at + Vec3::Y * h, turn * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)));
                if (a.pos - to).length_squared() > 0.02 || a.lay.as_ref().is_some_and(|l| !l.rest) {
                    a.laid_down(to, turn);
                }
                continue;
            }
            (a.pos, a.yaw, a.bearing) = (at, yaw, yaw);
            match high {
                Some(h) => (a.stance, a.seat) = (Stance::Lie, h),
                None => (a.stance, a.seat) = (Stance::Stand, 0.0),
            }
            a.act = if on && high.is_some() && hands != 0 { Act::Serviced } else { Act::None };
        }
        // ---- it has been ready for a while, and here is whoever it belongs to
        if self.you.here && ((self.time * 20.0) as u32) % 20 == 0 {
            let l = self.soc.land.lot_at(self.you.pos.x.floor() as i32, self.you.pos.z.floor() as i32);
            if let Some(l) = l.filter(|l| self.soc.works.jobs.iter().any(|j| j.who == PLAYER && j.lot == *l && j.ready())) {
                self.call_for(PLAYER, l);
            }
        }
    }
    /// Over there, please: it is your turn. Or, from whoever has the papers and has put their coat on: you are to come along.
    pub(super) fn over_to(&mut self, id: Id, to: Vec3, l: Place) {
        let going = self.get(id).is_some_and(|a| matches!(a.plan.front(), Some(Step::Go { to: t, .. }) if (*t - to).length() < 0.6) && a.react.is_none());
        if going {
            return;
        }
        let now = self.soc.clock.t;
        let Some(at) = self.get(id).map(|a| a.pos) else { return };
        self.soc.drop_errand(id);
        self.soc.set(id, Errand { goal: Goal::Refit, lot: Some(l), spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 120.0, from: at.into(), to: at.into(), why: "it is their turn".into(), task: 0, haste: false });
        if let Some(a) = self.get_mut(id) {
            a.halt();
            a.plan = [Step::Go { to, ok: 0.9, pace: Pace::Walk }, Step::Stay(Stay::Still)].into();
            (a.t, a.sub, a.react, a.chat) = (0.0, 0.0, React::None, None);
        }
    }

    /// What somebody does who has one of them on the bench: goes over, and is at it, with whatever it takes. Whoever has nobody there is
    /// at the bench by the wall like anybody else, and goes back to it if they are not.
    pub(super) fn fitting(&mut self, a: &mut Live, dt: f32) -> Option<Vec3> {
        if !matches!(self.soc.p(a.id).role, Role::Mechanic | Role::Engineer | Role::Scientist) {
            return None;
        }
        let l = self.soc.errands[a.id as usize].as_ref().and_then(|e| e.lot).filter(|l| matches!(self.soc.arch(*l), ANDROID_FACTORY | RECYCLER))?;
        let job = self.soc.works.jobs.iter().find(|j| j.hands == a.id && !j.ready() && j.stand != 0 && j.lot == l).map(|j| (j.prop(), j.whom(), match j.what { Held::On(_, s) => s, _ => Seat::Torso }));
        let Some((q, whom, seat)) = job else {
            let part = self.soc.works.jobs.iter().filter(|j| j.hands == a.id && !j.ready() && j.lot == l).find_map(|j| match j.what { Held::Part(x) => Some(x), _ => None });
            let e = self.soc.errands[a.id as usize].clone()?;
            let s = self.soc.spot(l, e.spot).copied()?;
            let d = crate::world::block::DIR[s.dir as usize % 4];
            let post = Vec3::from(s.at) + Vec3::new(d.0 as f32, 0.0, d.1 as f32);
            if (a.pos - post).length() > 1.4 {
                a.act = Act::None;
                return match self.go(a, post, 0.45, Pace::Walk, dt) { Reach::Going(v) => Some(v), _ => None };
            }
            // something that nobody has on: it lies before them, and is turned over, and held under the lamp
            let Some(x) = part else {
                // (and when it is done it is not carried about)
                if matches!(super::item::def(a.hold[0]).kind, super::item::What::Part) {
                    (a.hold, a.act) = ([0; 2], Act::None);
                }
                return None;
            };
            let top = Vec3::from(s.at) + Vec3::Y * 0.98;
            a.halt();
            self.turn(a, yaw_of(top - a.pos), dt);
            self.bends_over(a, top, Stack::part(x).id, dt);
            return Some(Vec3::ZERO);
        };
        // at the end of it where the trouble is
        let along = match seat { Seat::Head => -0.72, Seat::Torso => -0.15, s if s.arm() => -0.35, _ => 0.45 };
        let lies = matches!(q.kind, p::ASSEMBLY_BENCH | p::CONVEYOR);
        let turn = Quat::from_rotation_y(q.yaw);
        let stand = Vec3::from(q.pos) + turn * Vec3::new(if lies { along } else { 0.0 }, 0.0, if lies { -0.85 } else { -0.95 });
        let high = if lies { 1.0 } else { match seat { Seat::Head => 1.6, s if s.leg() => 0.7, _ => 1.25 } };
        let aim = Vec3::from(q.pos) + turn * Vec3::new(if lies { along } else { 0.12 * seat.side() }, high, if lies { -0.16 * seat.side().abs() } else { -0.12 });
        if (Vec3::new(a.pos.x, stand.y, a.pos.z) - stand).length() > 0.7 {
            a.act = Act::None;
            if let Reach::Going(v) = self.go(a, stand, 0.4, Pace::Walk, dt) {
                return Some(v);
            }
        }
        a.halt();
        self.turn(a, yaw_of(aim - a.pos), dt);
        let there = whom.is_some_and(|i| self.soc.p(i).droid.as_ref().is_some_and(|d| d.berth == Berth::Set(q.id, 0)));
        if !there {
            // (they wait for whoever it is to come over)
            if a.sub <= 0.0 {
                (a.act, a.sub) = (*a.rng.pick(&[Act::None, Act::HandsOnHips, Act::LookAround]), 2.5);
            }
            return Some(Vec3::ZERO);
        }
        self.bends_over(a, aim, 0, dt);
        // whoever is awake up there looks at the hand, and at the face behind it
        if let Some(id) = whom.filter(|_| a.rng.chance(dt * 0.4)) {
            let eye = a.eye();
            self.mail.push((id, super::stage::Msg::Look { at: if a.rng.chance(0.6) { aim } else { eye }, who: a.id, pull: 0.9 }));
        }
        Some(Vec3::ZERO)
    }
}

impl Stage {
    /// At it, just there, with whatever it takes, one thing after another; and it sparks. `with`: what is in the other hand.
    fn bends_over(&mut self, a: &mut Live, aim: Vec3, with: u16, dt: f32) {
        a.tgt = Some(aim);
        if a.sub <= 0.0 {
            a.act = *a.rng.pick(&[Act::Operate, Act::Sew, Act::Sew, Act::Operate, Act::Hammer, Act::Push, Act::Think]);
            a.hold = [with, match a.act { Act::Sew => super::item::goods(p::SOLDER_IRON), Act::Hammer => HAMMER, _ => 0 }];
            (a.sub, a.rate) = (a.rng.range(3.0, 7.5), a.rng.range(0.85, 1.1));
        }
        if a.act == Act::Sew && a.rng.chance(dt * 2.4) {
            self.events.push(Event::Spark { at: aim });
        }
        if a.rng.chance(dt * 0.45) {
            let name = match a.act { Act::Sew => "crackle", Act::Hammer => "hammer", Act::Push => "metal", _ => "servo" };
            self.events.push(Event::Sound { name, at: aim, loud: 0.35 });
        }
    }
}

/// What is taken for it by somebody who does it in the street, against what a works would ask.
pub(super) const ROUGH: f32 = 0.6;

pub(in crate::life) fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

impl Society {
    /// It is not on the shelf any more.
    pub(super) fn out_of_stock(&mut self, l: Place, x: &Lump) -> bool {
        let Some(f) = self.lots.get_mut(&l) else { return false };
        let Some(s) = f.stock.slots.iter_mut().find(|s| s.as_ref().and_then(|s| s.lump.as_deref()).is_some_and(|y| y == x)) else { return false };
        *s = None;
        true
    }
    /// What a house asks for a part that it has.
    pub fn asks_for(&self, l: Place, x: &Lump) -> f32 {
        let k = if self.lots.get(&l).is_some_and(|f| f.trade == ANDROID_FACTORY) { 1.05 } else { ASKS };
        (x.all().map(|q| q.worth() * tide(&self.clock, q)).sum::<f32>() * k).max(1.0)
    }
    /// Somebody who stood in a window, or on a shelf, is somebody's. What they make of that goes by who it is.
    pub(super) fn bought(&mut self, id: Id, by: Id, l: Place, price: f32) -> bool {
        if self.p(id).droid.as_ref().is_some_and(|d| d.firm.is_none() && d.owner == 0) {
            // (nobody's, on a shelf that is somebody's)
            if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
                d.firm = Some(l);
            }
        }
        if !self.sell_android(id, by, price) {
            return false;
        }
        let now = self.clock.t;
        let q = &mut self.people[id as usize];
        let nerve = q.nature().temper.neuro;
        if let Some(d) = q.droid.as_deref_mut() {
            // whoever had begun to think that nobody would
            d.dread = (d.dread - 0.12).max(0.0);
            if !d.on && d.charge > 0.0 && !d.head.broken() {
                (d.on, d.boot) = (true, 6.0);
            }
        }
        q.need.purpose = (q.need.purpose + 0.25).min(1.0);
        q.mood.joy = (q.mood.joy + 0.25).min(1.0);
        q.mood.fear = (q.mood.fear + 0.25 * nerve).min(1.0);
        let t = q.tie_mut(by, now);
        (t.like, t.trust) = ((t.like + 0.12).min(1.0), (t.trust + 0.06).min(1.0));
        q.refitted();
        true
    }
}

/// A box that is large enough for a house that deals in them.
pub(super) fn shelves(f: &mut Firm) {
    if f.stock.slots.len() < 49 {
        let mut b = Bag::sized(49);
        for (to, from) in b.slots.iter_mut().zip(std::mem::take(&mut f.stock.slots)) {
            *to = from;
        }
        f.stock = b;
    }
}

/// (Whatever is kin to them counts as one of them.)
pub fn is_house(a: u16) -> bool {
    matches!(arch::kin(a), ANDROID_FACTORY | RECYCLER)
}

/// How dear somebody is who is only a head, on a shelf.
pub(super) fn for_a_head(d: &Droid, c: &Clock) -> f32 {
    (d.worth() * scrap::HEADS * tide(c, &d.head)).max(3.0).round()
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::hands::BAG;
    use super::super::hours::tests::lay;
    use super::super::made::tests::{corner, in_order};
    use super::super::ropes::tests::floor;
    use super::super::works::MOST;
    use super::*;

    /// Three towns, and the works and the yard of whichever of them has most hands in both.
    pub fn both() -> (Society, Place, Place) {
        let s = corner();
        let v = (0..s.towns.len() as u16).filter_map(|t| Some((s.house_in(t, true)?, s.house_in(t, false)?))).max_by_key(|(w, y)| s.fitters(*w).len().min(2) * 10 + s.fitters(*y).len().min(2) * 5 + s.on_offer(*w).len());
        let (w, y) = v.expect("a town with both houses in it");
        (s, w, y)
    }
    /// Every coin there is: in pockets, in tills, and in what the towns have put by.
    pub fn money(s: &Society) -> f64 {
        s.people.iter().map(|p| p.coins as f64).sum::<f64>() + s.lots.values().map(|f| f.coins as f64).sum::<f64>() + s.towns.iter().map(|t| t.treasury as f64).sum::<f64>()
    }
    /// The world goes on, ten minutes at a time, until something is so. How many hours that took, or nothing.
    pub fn until(s: &mut Society, days: f64, mut ok: impl FnMut(&Society) -> bool) -> Option<f64> {
        let from = s.clock.t;
        while s.clock.t < from + days * DAY {
            if ok(s) {
                return Some((s.clock.t - from) / HOUR);
            }
            let t = s.clock.t + 10.0;
            s.advance(t);
        }
        None
    }
    /// The same, with somebody in it who has just come in from the street with a bag.
    pub fn visit() -> (Stage, Place, Place) {
        let (s, w, y) = both();
        let mut st = Stage::new(s, floor());
        come_in(&mut st);
        (st, w, y)
    }
    fn come_in(st: &mut Stage) {
        let t = st.soc.clock.t;
        let m = st.me();
        (m.died, m.born, m.bag, m.coins) = (None, t - 30.0 * 48.0 * DAY, Bag::sized(BAG), 0.0);
        (st.you.here, st.you.pos, st.you.eye) = (true, Vec3::new(4.5, 64.0, 4.5), Vec3::new(4.5, 65.6, 4.5));
    }
    fn droid(s: &Society, id: Id) -> &Droid {
        s.p(id).droid.as_deref().expect("somebody who was made")
    }

    /// A leg with nothing left of it is left over the counter, and is paid for; somebody works on it for so many hours, and then it is there
    /// to be called for. Whoever has not got the money has the leg still.
    #[test]
    fn it_is_left_there_and_called_for() {
        let (mut st, w, _) = visit();
        let l = Limb { grade: 0, ..Limb::new(Class::Basic, 0, Seat::LegL, 8) };
        st.me().bag.slots[4] = Some(Stack::part(Lump::from(l)));
        let v = st.bench_parts(PLAYER, w);
        assert!(v.len() == 1 && v[0].which == Which::Slot(4) && v[0].limb == l);
        let (coins, hours) = l.mending(3);
        // ---- short of it
        st.me().coins = coins - 0.5;
        let till = st.soc.lots[&w].coins;
        assert!(st.mend_part(PLAYER, w, Which::Slot(4), 3).is_err());
        assert!(st.me().bag.slots[4].is_some() && st.me().coins == coins - 0.5 && st.tickets(PLAYER, w).is_empty() && st.soc.lots[&w].coins == till);
        // ---- and not
        st.me().coins = coins + 5.0;
        let bill = st.mend_part(PLAYER, w, Which::Slot(4), 3).expect("it is paid for");
        assert_eq!((bill.coins, bill.hours), (coins, hours));
        assert!((st.me().coins - 5.0).abs() < 1e-3 && (st.soc.lots[&w].coins - till - coins).abs() < 0.01 && st.me().bag.slots[4].is_none());
        assert!(st.tickets(PLAYER, w).len() == 1 && st.tickets(PLAYER, w)[0].left > 0.0 && st.call_for(PLAYER, w) == 0);
        let took = until(&mut st.soc, 4.0, |s| s.works.jobs.iter().all(|j| j.who != PLAYER || j.ready())).expect("somebody does it");
        eprintln!("{hours:.1} hours of work, and it was ready after {took:.1}");
        assert!(took > hours as f64 * 0.4 && took >= 0.5);
        assert_eq!(st.call_for(PLAYER, w), 1);
        let x = st.me().bag.slots[4].as_ref().and_then(|s| s.lump.as_deref().copied()).expect("where it was before");
        assert!(x.limb.grade == 3 && x.limb.wear == 0 && x.limb.mended == 1 && x.limb.seed == l.seed && st.tickets(PLAYER, w).is_empty());
        // ---- another colour, and one that they are asked to give back before anybody has touched it
        st.me().coins = 20.0;
        st.respray(PLAYER, w, Which::Slot(4), 3).expect("they have a booth");
        let id = st.tickets(PLAYER, w)[0].id;
        assert!((st.take_back(PLAYER, w, id).expect("nobody has begun") - 6.0).abs() < 1e-3 && (st.me().coins - 20.0).abs() < 1e-3 && st.me().bag.slots[4].is_some());
        st.respray(PLAYER, w, Which::Slot(4), 3).expect("they have a booth");
        until(&mut st.soc, 4.0, |s| s.works.jobs.iter().all(|j| j.who != PLAYER || j.ready())).expect("somebody does it");
        st.call_for(PLAYER, w);
        assert!(st.me().bag.slots[4].as_ref().and_then(|s| s.lump.as_ref()).is_some_and(|x| x.limb.coat == 3 && x.limb.grade == 3));
    }

    /// Where there is nobody who could do it, it is not done: not for money either. And a rich house does it better than a poor one.
    #[test]
    fn no_fitter_no_repair() {
        let (mut st, w, y) = visit();
        st.me().bag.slots[0] = Some(Stack::part(Lump::from(Limb { grade: 2, ..Limb::new(Class::Basic, 0, Seat::ArmL, 8) })));
        st.me().coins = 9000.0;
        assert!(st.mend_part(PLAYER, y, Which::Slot(0), 3).is_err(), "a yard mends nothing");
        for i in st.soc.fitters(w) {
            st.soc.leave_post(i);
        }
        assert!(st.soc.bench_of(w).is_none());
        assert!(st.mend_part(PLAYER, w, Which::Slot(0), 3).is_err() && st.respray(PLAYER, w, Which::Slot(0), 3).is_err());
        assert!(st.buy_droid(PLAYER, w, Wanted::Order { class: Class::Basic, model: 0, coat: 0 }).is_err() && st.for_sale(w).iter().all(|o| matches!(o.what, Wanted::Standing(_))));
        assert!(st.me().coins == 9000.0 && st.me().bag.slots[0].is_some());
        // ---- money has the best hands, everywhere there is
        let s = super::super::society::tests::world(5);
        let mut by: std::collections::BTreeMap<u8, Vec<u8>> = Default::default();
        for (l, makes) in s.houses() {
            if let Some(b) = s.bench_of(l).filter(|_| makes) {
                assert!(!b.rough);
                by.entry(s.land.towns[l.0 as usize].lots[l.1 as usize].order.tier).or_default().push(b.best);
            }
        }
        eprintln!("as good as they can make it, by how good a house it is: {by:?}");
        assert!(by.iter().all(|(t, v)| v.iter().all(|b| *b >= if *t >= 3 { 5 } else { 3 })) && by.len() > 1);
        let rough: Vec<Bench> = s.lots.keys().filter_map(|l| s.bench_of(*l)).filter(|b| b.rough).collect();
        assert!(rough.len() > 3 && rough.iter().all(|b| (2..=3).contains(&b.best)), "{rough:?}");
    }

    /// There is no arm there any more. A works makes one, of her own make, from the frame up, for what a broken one would cost to have made good; the
    /// smith does not; and somebody who is only a head is given a body first, and then the rest.
    #[test]
    fn what_is_not_there_is_made() {
        let (mut st, w, _) = visit();
        let (e, culture) = (st.soc.entry(w), st.soc.land.towns[w.0 as usize].lots[w.1 as usize].order.culture);
        let id = st.soc.make_android(&Draft::new(Class::Nandroid, Role::None, w.0, culture), e);
        st.soc.give_android(id, PLAYER);
        (st.you.pos, st.you.eye) = (e.into(), Vec3::from(e) + Vec3::Y * 1.6);
        st.put_here(id, e.into());
        st.soc.comes_off(id, 0, Leave::Papers, Seat::ArmL).expect("an arm");
        st.refit(id);
        let v = st.bench_parts(PLAYER, w);
        let gap: Vec<&OnBench> = v.iter().filter(|o| !o.there).collect();
        assert!(gap.len() == 1 && gap[0].which == Which::Fitted(id, Seat::ArmL) && gap[0].limb.same_make(&droid(&st.soc, id).head) && v.len() == 6);
        let what = gap[0].which;
        let (best, coins) = (st.soc.bench_of(w).expect("a bench").best, gap[0].limb.mending(st.soc.bench_of(w).expect("a bench").best).0);
        assert!(st.respray(PLAYER, w, what, 3).is_err());
        let street = st.soc.lots.keys().copied().filter(|l| st.soc.bench_of(*l).is_some_and(|b| b.rough)).min().expect("somebody with a soldering iron");
        st.me().coins = 9000.0;
        assert!(st.mend_part(PLAYER, street, what, 3).expect_err("not here").contains("works") && st.bench_parts(PLAYER, street).iter().all(|o| o.there));
        let bill = st.mend_part(PLAYER, w, what, 5).expect("it is paid for");
        assert!((bill.coins - coins).abs() < 0.01 && st.mend_part(PLAYER, w, what, 5).is_err(), "it has been written down once");
        until(&mut st.soc, 5.0, |s| s.works.jobs.iter().all(|j| !j.has(id)) && droid(s, id).whole());
        // (in sight one goes over and lies down; here there is nobody to look on)
        if !droid(&st.soc, id).whole() {
            let i = st.at.remove(&id).expect("in sight");
            st.live[i] = None;
            st.soc.p_mut(id).at = e;
            st.soc.resume(id);
            until(&mut st.soc, 5.0, |s| droid(s, id).whole() && s.works.jobs.iter().all(|j| !j.has(id))).expect("somebody does it");
        }
        let l = *droid(&st.soc, id).limb(Seat::ArmL).expect("an arm");
        assert!(l.grade == best && l.same_make(&droid(&st.soc, id).head) && l.first == 0 && l.off == 0 && droid(&st.soc, id).on);
        assert!(st.soc.p(id).memory.iter().any(|m| m.act == Deed::Healed && m.by == PLAYER));
        in_order(&st.soc);
        // ---- and one for whom there is only a body to be had, to begin with
        st.soc.comes_off(id, 0, Leave::Papers, Seat::Torso).expect("a body");
        assert_eq!(droid(&st.soc, id).lacks().collect::<Vec<_>>(), [Seat::Torso]);
        assert!(st.to_be_made(Which::Fitted(id, Seat::Torso)).is_some_and(|l| l.seat == Seat::Torso && l.broken()) && st.to_be_made(Which::Fitted(id, Seat::ArmL)).is_none());
    }

    /// Where there is no works there is somebody with a soldering iron, for the player as for anybody: one goes up to them with an arm in one's bag,
    /// and pays less, and it is not as good. With nothing to be seen to there is nothing to be said about it.
    #[test]
    fn the_smith_does_it_for_one_as_well() {
        let (s, _, _) = both();
        let mut st = Stage::new(s, floor());
        come_in(&mut st);
        let street = |s: &Society| s.lots.keys().copied().filter(|l| s.bench_of(*l).is_some_and(|b| b.rough) && s.land.stands(*l)).min();
        let l = street(&st.soc).expect("somebody with a soldering iron");
        until(&mut st.soc, 6.0, |s| !s.at_work(l).is_empty()).expect("a morning in the street");
        let id = st.soc.at_work(l)[0];
        assert!(st.mends_for_one(id).is_none(), "there is nothing to be seen to");
        let x = Limb { grade: 1, ..Limb::new(Class::Basic, 0, Seat::ArmL, 8) };
        st.me().bag.slots[2] = Some(Stack::part(Lump::from(x)));
        // (what is broken is a thing for a works, and for nobody else: not for any money)
        st.me().bag.slots[3] = Some(Stack::part(Lump::from(Limb { grade: 0, ..x })));
        st.me().coins = 5000.0;
        assert_eq!(st.mend_part(PLAYER, l, Which::Slot(3), 3), Err(TOO_FAR_GONE.to_string()));
        assert!(st.me().bag.slots[3].take().is_some() && st.me().coins == 5000.0 && st.soc.bench_of(l).expect("a bench").comes_to(&Limb { grade: 0, ..x }).is_empty());
        assert_eq!(st.mends_for_one(id), Some(l));
        let other = st.soc.mortals(l.0 as usize).find(|i| *i > PLAYER && st.soc.fitters(l).iter().all(|f| f != i) && st.soc.p(*i).role == Role::Baker).unwrap_or(4000);
        assert!(st.mends_for_one(other).is_none());
        st.me().coins = 500.0;
        assert!(st.respray(PLAYER, l, Which::Slot(2), 3).is_err() && st.me().bag.slots[2].is_some(), "there is no booth in a smithy");
        let bill = st.mend_part(PLAYER, l, Which::Slot(2), 3).expect("it can be done");
        assert!(bill.coins < x.mending(3).0 && st.me().bag.slots[2].is_none());
        until(&mut st.soc, 5.0, |s| s.works.jobs.iter().all(|j| j.who != PLAYER || j.ready())).expect("somebody does it");
        assert_eq!(st.call_for(PLAYER, l), 1);
        let y = st.me().bag.slots[2].as_ref().and_then(|s| s.lump.as_deref()).expect("where it was before").limb;
        assert!((1..=3).contains(&y.grade) && y.wear > 0 && y.soil(crate::droid::Soil::Oil) > 0.0 && y.mended == 1, "{y:?}");
        // ---- somebody who walks out in the middle of it does not keep the smith from anybody else
        let s = &mut st.soc;
        let (at, away, culture) = (s.entry(l), s.middle(l.0), s.land.towns[l.0 as usize].culture);
        let ids: Vec<Id> = (0..2).map(|_| s.make_android(&Draft::new(Class::Basic, Role::None, l.0, culture), at)).collect();
        for id in &ids {
            s.switch_android(*id, false, 0);
            s.put_android(*id, Berth::Free, at);
            s.p_mut(*id).droid.as_mut().and_then(|d| d.limb_mut(Seat::ArmL)).expect("an arm").grade = 2;
            s.book_in(l, *id, Held::On(*id, Seat::ArmL), Ask::Mend(3), Bill { coins: 0.0, hours: 60.0 });
        }
        until(s, 5.0, |s| s.works.jobs.iter().any(|j| j.has(ids[0]) && j.hands != 0 && j.left < j.hours)).expect("somebody has begun");
        s.put_android(ids[0], Berth::Free, away);
        until(s, 5.0, |s| s.works.jobs.iter().any(|j| j.has(ids[1]) && j.hands != 0)).expect("and goes on with the next");
        assert!(s.works.jobs.iter().any(|j| j.has(ids[0]) && j.hands == 0 && j.left < j.hours));
    }

    /// The lamp over a bench is the same everywhere. Whoever has lost an arm under one knows it again; with somebody they trust it is not so bad;
    /// whoever is to be taken to pieces knows what for; and whoever is off knows nothing.
    #[test]
    fn they_see_it_coming() {
        let (mut s, w, _) = both();
        let f = s.fitters(w)[0];
        let (at, culture, now) = (s.entry(w), s.land.towns[w.0 as usize].lots[w.1 as usize].order.culture, s.clock.t);
        let id = s.make_android(&Draft::new(Class::Fembot, Role::None, w.0, culture), at);
        let fear = |s: &mut Society, ask: Ask| {
            s.p_mut(id).mood.fear = 0.0;
            s.book_in(w, 0, Held::On(id, Seat::ArmL), ask, Bill { coins: 0.0, hours: 1.0 });
            let k = s.works.jobs.len() - 1;
            s.works.jobs[k].hands = f;
            s.sees_it_coming(k);
            s.works.jobs.pop();
            s.p(id).mood.fear
        };
        let (coat, mend, undo) = (fear(&mut s, Ask::Spray(3)), fear(&mut s, Ask::Mend(5)), fear(&mut s, Ask::Undo));
        assert!(coat < mend && mend * 2.5 < undo && undo > 0.2, "{coat} {mend} {undo}");
        s.p_mut(id).remember(super::super::person::Memory { when: now, act: Deed::Unlimbed, by: 0, to: id, place: w.0, feel: -0.9, sure: 1.0, from: 0, note: "left arm".into() });
        let again = fear(&mut s, Ask::Mend(5));
        let t = s.p_mut(id).tie_mut(f, now);
        (t.trust, t.known) = (0.9, 0.9);
        let friend = fear(&mut s, Ask::Mend(5));
        assert!(again > mend * 1.3 && friend < again * 0.6, "{mend}, {again} the second time, {friend} with a friend");
        s.switch_android(id, false, 0);
        assert_eq!(fear(&mut s, Ask::Undo), 0.0);
    }

    /// One is made to order. There is somebody there from the first quarter of an hour, who is asked whether they can feel that, and can.
    #[test]
    fn one_is_made_from_the_head_down() {
        let (mut st, w, _) = visit();
        let price = book::model(Class::Fembot, 0).price;
        st.me().coins = price - 1.0;
        let order = Wanted::Order { class: Class::Fembot, model: 0, coat: 2 };
        assert!(st.buy_droid(PLAYER, w, order).is_err() && st.soc.works.jobs.is_empty());
        st.me().coins = price + 10.0;
        let id = st.buy_droid(PLAYER, w, order).expect("it is paid for");
        let d = droid(&st.soc, id);
        assert!(d.all().count() == 1 && d.owner == PLAYER && !d.on && st.soc.p(id).alive() && (st.me().coins - 10.0).abs() < 0.01);
        in_order(&st.soc);
        let mut seen: Vec<(bool, usize)> = vec![];
        let took = until(&mut st.soc, 6.0, |s| {
            let d = droid(s, id);
            let now = (d.on, d.all().count());
            if seen.last() != Some(&now) {
                seen.push(now);
            }
            s.works.jobs.iter().all(|j| !j.has(id))
        }).expect("it is finished one day");
        eprintln!("after {took:.1} hours, by way of {seen:?}");
        assert!(seen.iter().any(|q| q.0 && q.1 < 4), "it was woken when there was hardly anything of it: {seen:?}");
        let (q, d) = (st.soc.p(id), droid(&st.soc, id));
        assert!(d.whole() && d.on && d.owner == PLAYER && d.firm.is_none() && d.price.is_none() && d.berth == Berth::Free && d.own == [1.0; 5]);
        assert!(d.all().all(|(_, l)| l.grade == 5 && l.coat == 2 && l.first == id) && q.follows == PLAYER && !q.wear.items.is_empty() && !q.put());
        assert!(q.ties.iter().any(|t| t.who > PLAYER && t.like > 0.1), "the first face there was");
        in_order(&st.soc);
    }

    /// They stand in the window with a ticket on, and are in. Every night it says a little less, and they can read; and when it says next to
    /// nothing somebody comes for them who does not say where they are going.
    #[test]
    fn they_stand_in_the_window_and_can_read_the_ticket() {
        let (mut s, w, y) = both();
        let v = s.on_offer(w);
        assert!(!v.is_empty(), "an empty window");
        let mut stands: Vec<Berth> = v.iter().map(|i| droid(&s, *i).berth).collect();
        stands.sort_by_key(|b| format!("{b:?}"));
        stands.dedup();
        assert!(stands.len() == v.len() && stands.iter().all(|b| b.fixed()), "two of them on one plinth");
        for i in &v {
            let (q, d) = (s.p(*i), droid(&s, *i));
            assert!(q.put() && d.owner == 0 && d.firm == Some(w) && d.price.is_some_and(|p| p >= d.worth() * 0.98) && q.post.is_none() && s.is_in(*i, w));
        }
        let id = *v.iter().find(|i| droid(&s, **i).on).expect("somebody who is in");
        let at = s.p(id).at;
        s.advance(s.clock.t + 30.0 * HOUR);
        assert!(!s.on_offer(w).contains(&id) || s.p(id).at == at, "it has gone for a walk");
        in_order(&s);
        // ---- the nights
        let id = *s.on_offer(w).iter().find(|i| droid(&s, **i).on).expect("somebody who is in");
        let (price, dread) = (droid(&s, id).price.expect("a ticket"), droid(&s, id).dread);
        (0..25).for_each(|_| s.window_at_night(w));
        let d = droid(&s, id);
        assert!(d.price.is_some_and(|p| p < price * 0.8 && p > price * 0.5) && d.dread > dread + 0.05, "{:?} of {price}, {} and then {}", d.price, dread, d.dread);
        for _ in 0..60 {
            if droid(&s, id).firm == Some(w) {
                s.window_at_night(w);
            }
        }
        let d = droid(&s, id);
        assert!(d.price.is_none() && d.firm != Some(w) && (d.firm == Some(y) || d.firm.is_none()), "{:?}", d.firm);
        assert!(d.firm.is_none() || s.on_the_line(id).is_some_and(|q| q.0.lot == y), "{:?}", d.berth);
        in_order(&s);
    }

    /// Nobody makes a coin by buying a part and selling it, by having it mended in between, wherever and however far, by having one mended that
    /// they have found, or by buying somebody whole and selling them in pieces; not in any season, and not when the yard is short of that
    /// very thing.
    #[test]
    fn prices_leave_no_way_round() {
        let (mut s, w, y) = both();
        let mut r = Rng::new(9);
        let private = s.mortals(w.0 as usize).find(|i| s.p(*i).post.is_none() && s.p(*i).adult(&s.clock)).expect("somebody out of work");
        let (mut n, mut near) = (0, f32::MAX);
        for week in 0..6 {
            s.clock.t += 8.2 * DAY;
            let short = s.short_of(y);
            for c in Class::ALL {
                let all = book::models(c);
                let by = |k: &usize| all[*k].price;
                let ends = [(0..all.len()).min_by(|a, b| by(a).total_cmp(&by(b))), (0..all.len()).max_by(|a, b| by(a).total_cmp(&by(b)))];
                for m in ends.into_iter().flatten() {
                    for seat in &Seat::ALL[1..] {
                        for (grade, wear) in [(0, 0), (1, 0), (1, 99), (2, 40), (3, 0), (3, 99), (4, 50), (4, 99), (5, 0), (5, 99)] {
                            let l = Limb { grade, wear, ..Limb::new(c, m as u8, *seat, 5 + week) };
                            let bid = |l: &Limb| { let x = Lump::from(*l); s.gives_for(y, &x).max(s.gives_for(w, &x)).max(s.part_price(private, &x, true)) };
                            let ask = { let x = Lump::from(l); s.asks_for(y, &x).min(s.asks_for(w, &x)).min(s.part_price(private, &x, false)) };
                            assert!(bid(&l) < ask && bid(&l) <= l.worth() * MOST + 1e-3, "{} {} for {}", l.label(), ask, bid(&l));
                            for (rough, best) in [(false, 5u8), (true, 3)] {
                                for to in grade.max(1)..=best.max(grade) {
                                    let (coins, _) = l.mending(to);
                                    if coins <= 0.0 || to > best {
                                        continue;
                                    }
                                    let coins = if rough { (coins * ROUGH).max(1.0) } else { coins };
                                    let mut x = l;
                                    worked(&mut x, &Ask::Mend(to), rough, &mut r);
                                    let left = coins - (bid(&x) - bid(&l));
                                    near = near.min(left);
                                    n += 1;
                                    assert!(left > 0.0 && ask + coins > bid(&x), "a {} at {ask:.1}, made {to} for {coins:.1}, brings {:.1}; as it was, {:.1} (short of {short:?})", l.label(), bid(&x), bid(&l));
                                    // (and what is made where there was nothing has cost nobody anything before)
                                    assert!(grade > 0 || coins > bid(&x) * 1.2, "a new {} for {coins:.1} brings {:.1}", l.label(), bid(&x));
                                }
                            }
                        }
                    }
                }
            }
        }
        eprintln!("{n} ways of going about it, and the best of them loses {near:.2} coins");
        // ---- by the body
        for l in [w] {
            for id in s.on_offer(l) {
                let mut d = droid(&s, id).clone();
                let price = d.price.expect("a ticket");
                let whole: f32 = d.all().map(|(_, x)| s.gives_for(y, &Lump::from(Limb { soul: 0, ..*x }))).sum();
                let parts: f32 = Seat::LIMBS.into_iter().chain([Seat::Torso]).filter_map(|q| d.take(q)).map(|x| s.gives_for(y, &x)).sum();
                assert!(price > whole * 1.5 && whole >= parts, "{price} {whole} {parts}");
            }
        }
        // ---- and over the ordinary window that everything else is sold through
        let st = Stage::new(s, floor());
        let keeper = st.soc.lots[&y].staff[0];
        for id in [keeper, private] {
            let x = Stack::part(Lump::from(Limb { grade: 4, ..Limb::new(Class::Labor, 0, Seat::ArmL, 3) }));
            assert!(st.price(id, &x, true) < st.price(id, &x, false) * 0.6);
        }
    }

    /// The same in a real house, with somebody standing beside it: it is their turn, they go over and lie down, whoever has them on the bench
    /// is at it with whatever it takes, and when it is done they get up and come along. What hangs on the wall is somebody's.
    #[test]
    fn somebody_is_on_the_bench_and_can_be_watched() {
        let (s, w, _) = both();
        let mut st = Stage::new(s, Default::default());
        come_in(&mut st);
        st.you.here = false;
        until(&mut st.soc, 8.0, |s| (8.5..14.0).contains(&s.clock.hour()) && s.at_work(w).iter().any(|i| s.p(*i).role == Role::Mechanic)).expect("a morning at the works");
        let e = st.soc.entry(w);
        lay(&st, e, 3);
        let bench = st.soc.furniture(w, |k| k == p::ASSEMBLY_BENCH).into_iter().min_by(|a, b| (Vec3::from(a.pos) - Vec3::from(e)).length().total_cmp(&(Vec3::from(b.pos) - Vec3::from(e)).length())).expect("a bench");
        let culture = st.soc.land.towns[w.0 as usize].culture;
        let id = st.soc.make_android(&Draft::new(Class::Fembot, Role::None, w.0, culture), e);
        st.soc.give_android(id, PLAYER);
        st.soc.p_mut(id).follows = PLAYER;
        st.soc.p_mut(id).droid.as_mut().and_then(|d| d.limb_mut(Seat::ArmL)).expect("an arm").grade = 3;
        let room = |st: &mut Stage, near: Vec3| st.step_off(near, 4, |q| (q - near).length()).expect("room to stand");
        let here = Vec3::from(bench.pos) + Quat::from_rotation_y(bench.yaw) * Vec3::new(0.0, 0.0, -2.6);
        let at = room(&mut st, here);
        (st.you.here, st.you.pos, st.you.eye) = (true, at, at + Vec3::Y * 1.6);
        let beside = room(&mut st, at + Vec3::X * 0.9);
        st.put_here(id, beside);
        st.soc.p_mut(id).refitted();
        for _ in 0..40 {
            st.tick(0.05);
        }
        st.me().coins = 5000.0;
        let best = st.soc.bench_of(w).expect("a bench").best;
        assert!(st.bench_parts(PLAYER, w).iter().any(|o| o.which == Which::Fitted(id, Seat::ArmL)));
        let bill = st.mend_part(PLAYER, w, Which::Fitted(id, Seat::ArmL), 5).expect("it is paid for");
        // (and an arm that nobody has on, for whoever else is there)
        st.me().bag.slots[6] = Some(Stack::part(Lump::from(Limb { grade: 0, ..Limb::new(Class::Basic, 0, Seat::ArmR, 8) })));
        st.mend_part(PLAYER, w, Which::Slot(6), 3).expect("and so is that");
        let (mut lies, mut at_it, mut sparks, mut acts) = (0, 0, 0, std::collections::BTreeSet::new());
        let (mut ticks, mut turned) = (0, 0);
        while st.soc.works.jobs.iter().any(|j| j.has(id)) && ticks < 20 * 60 * 12 {
            st.tick(0.05);
            ticks += 1;
            let Some(j) = st.soc.works.jobs.iter().find(|j| j.has(id)).cloned() else { break };
            if st.get(id).is_some_and(|a| a.stance == Stance::Lie && a.seat > 0.5) {
                lies += 1;
                if let Some(f) = st.get(j.hands).filter(|f| (f.pos - Vec3::from(j.at)).length() < 2.0 && f.act != Act::None) {
                    at_it += 1;
                    acts.insert(format!("{:?}", f.act));
                }
            }
            turned += st.live.iter().flatten().any(|f| f.hold[0] == super::super::item::DROID_ARM && st.soc.fitters(w).contains(&f.id)) as i32;
            sparks += st.events.iter().filter(|e| matches!(e, Event::Spark { .. })).count();
            st.events.clear();
        }
        // (whoever has it in hand has it in their hand)
        for _ in 0..20 * 60 * 6 {
            if turned > 0 || st.soc.works.jobs.iter().all(|j| j.who != PLAYER) {
                break;
            }
            st.tick(0.05);
            turned += st.live.iter().flatten().any(|f| f.hold[0] == super::super::item::DROID_ARM && st.soc.fitters(w).contains(&f.id)) as i32;
        }
        eprintln!("{:.1} hours by the bill; {ticks} ticks, {lies} lying down, {at_it} with somebody at it ({acts:?}), {sparks} sparks; {turned} with the arm in somebody's hand", bill.hours);
        assert!(st.soc.works.jobs.iter().all(|j| !j.has(id)), "nobody has finished it");
        assert!(lies > 200 && at_it > 100 && sparks > 0 && acts.len() > 1 && turned > 0);
        for _ in 0..100 {
            st.tick(0.05);
        }
        let d = droid(&st.soc, id);
        assert!(d.on && d.limb(Seat::ArmL).is_some_and(|l| l.grade == best) && d.berth == Berth::Free);
        let a = st.get(id).expect("still there");
        assert!(a.stance != Stance::Lie && !a.put && !a.anchored && matches!(a.react, React::Follow { who: PLAYER }), "{:?} {:?}", a.stance, a.react);
        assert!(st.soc.p(id).memory.iter().any(|m| m.act == super::super::person::Deed::Healed));
        // ---- and if one has no more use for them
        assert!(st.part_with(PLAYER, w, 40).is_err());
        let (had, all) = (st.me().coins, money(&st.soc));
        match st.part_with(PLAYER, w, id) {
            Ok(n) => {
                assert!(n > 0.0 && (st.me().coins - had - n).abs() < 0.01 && (money(&st.soc) - all).abs() < 0.1);
                st.tick(0.05);
                assert!(st.soc.on_offer(w).contains(&id) && st.soc.p(id).follows == 0 && st.soc.p(id).put() && st.get(id).is_some_and(|a| !matches!(a.react, React::Follow { .. })));
            }
            Err(e) => assert!(st.soc.till(w) < droid(&st.soc, id).worth() * 0.5, "{e}"),
        }
        // ---- what hangs there hangs there, and is counted
        let v: Vec<(u32, u8, Lump)> = st.racked().into_iter().map(|q| (q.0, q.1, *q.2)).collect();
        assert!(!v.is_empty(), "bare pegs");
        let mut pegs: Vec<(u32, u8)> = v.iter().map(|q| (q.0, q.1)).collect();
        pegs.sort_unstable();
        pegs.dedup();
        assert_eq!(pegs.len(), v.len(), "two on one peg");
        let (prop, peg, x) = v[0];
        let q = st.about(st.you.pos, 56.0, 26.0, |q| q.id == prop).pop().expect("a rack");
        assert!(st.soc.lots[&w].stock.iter().any(|s| s.lump.as_deref() == Some(&x)));
        st.you.pos = Vec3::from(q.pos) + Vec3::Y * 0.2;
        st.off_the_peg(PLAYER, prop, peg).expect("it comes off its peg");
        assert!(!st.soc.lots[&w].stock.iter().any(|s| s.lump.as_deref() == Some(&x)) && st.me().bag.iter().any(|s| s.lump.as_deref() == Some(&x)));
        // (and the others are where they were)
        let now: Vec<(u32, u8, Lump)> = st.racked().into_iter().map(|q| (q.0, q.1, *q.2)).collect();
        let moved = v[1..].iter().filter(|q| !now.contains(q)).count();
        assert!(moved <= v.len() / 4, "{moved} of {} have changed their pegs", v.len());
    }
}
