//! Those who were made and not born: how they come to be, whose they are, and how a place has the use of them.
//!
//! An android is somebody like anybody else (`person`): it has a name, a memory, and opinions. What it has not got is a
//! mouth to feed. It runs on a cell, it works by day and by night, and whatever it earns goes to whoever has the papers for
//! it. It is nobody's child and nobody's heir, it has no bed and no vote, and when a place counts its people it is not one
//! of them (`Society::souls`).
//!
//! There are none but in the streets of those who build them, and of those who buy what those throw away. What one is like
//! is a matter of who has had it: a rich house has a whole one, with parts that go together; a poor one has what it could
//! get. They are put into a new world after everybody else and with dice of their own, so that the same seed goes on giving
//! the same people, and into an old one once, when it is next opened.

use super::estate::Place;
use super::folk::{self, Lots};
use super::item::{Skill, Stack};
use super::live::{Live, React, Stay, Step};
use super::mind::{Errand, Goal};
use super::person::*;
use super::society::Society;
use super::space::Bulk;
use super::stage::Stage;
use super::trade::civic;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::body::shape::PX;
use crate::body::wardrobe::{self, Garment};
use crate::civ::arch::{self, Cat, *};
use crate::civ::history::Kind as Size;
use crate::civ::land::Land;
use crate::civ::style::HUSK;
use crate::civ::town::SpotKind;
use crate::droid::book::{self, Voice};
use crate::droid::code::{self, Cast};
use crate::droid::{self, names, Berth, Change, Class, Droid, Gear, Limb, Lump, Past, Seat, Soil};
use crate::rng::{hash, Rng};
use crate::time::{Clock, DAY, HOUR};
use crate::world::props::p;
use glam::Vec3;
use rustc_hash::FxHashMap;
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------------------- what it runs on

/// Hours that a full cell lasts one of middling size that keeps going.
const CELL: f32 = 40.0;
/// And a head by itself, which only looks and listens and thinks.
const SPARK: f32 = 24.0 * 21.0;
/// How much of a cell an hour at a socket puts back.
pub const FILLS: f32 = 0.46;
/// Below this its lamps go yellow, and it can think of nothing else.
pub const LOW: f32 = 0.16;

impl Droid {
    /// How much of a full cell an hour of that takes out of it.
    pub fn draw(&self, g: Goal) -> f32 {
        if self.torso.is_none() {
            return 1.0 / SPARK;
        }
        let busy = match g {
            Goal::Work | Goal::Guard | Goal::Build | Goal::Forage | Goal::Explore | Goal::Trade => 1.15,
            Goal::Rest | Goal::Read | Goal::Chat | Goal::Captive | Goal::Worship => 0.6,
            _ => 1.0,
        };
        // (a loader is hungrier than a nurse, though not by as much as it is heavier)
        (self.mass() / 75.0).clamp(0.1, 10.0).powf(0.4) * busy / CELL
    }
    /// Is that what it is for? Whoever is fitted into a machine is always at it.
    pub fn at_it(&self, g: Goal) -> bool {
        self.berth.fixed() || matches!(g, Goal::Work | Goal::Guard | Goal::Build)
    }
    /// So many hours go by for it, doing that. Whoever comes to the end of the cell stops where it is.
    pub fn pass(&mut self, g: Goal, hours: f32) {
        if !self.on || !(hours > 0.0) {
            return;
        }
        if g == Goal::Charge || self.berth.fixed() {
            self.charge = (self.charge + FILLS * hours).min(1.0);
        } else {
            self.charge = (self.charge - self.draw(g) * hours).max(0.0);
        }
        self.away = if self.at_it(g) { (self.away - 6.0 * hours).max(0.0) } else { (self.away + hours).min(24.0 * 60.0) };
        if self.charge <= 0.0 {
            self.on = false;
        }
    }
    /// What it wants for, of the things people want for. It is not hungry; and there is not much that is a comfort when the
    /// lamps are going.
    pub fn needs(&self, n: Needs) -> Needs {
        // (nine tenths clean: anybody cleaner than that has just been in the water)
        Needs { food: 1.0, water: 1.0, sleep: 1.0, relief: 1.0, wash: 0.9, comfort: n.comfort.min(0.25 + 3.0 * self.charge), ..n }
    }
    /// Somebody has changed places with somebody else in the books: every number in it that is a person's.
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        self.head.rename(re);
        self.torso.iter_mut().chain(self.limbs.iter_mut().flatten()).for_each(|l| l.rename(re));
        self.press.iter_mut().filter_map(|q| q.with.as_mut()).for_each(|l| l.rename(re));
        re(&mut self.owner);
        for p in &mut self.past {
            re(&mut p.by);
            p.limb.iter_mut().for_each(|l| l.rename(re));
        }
        if let Berth::Held(w) | Berth::Bagged(w) = &mut self.berth {
            re(w);
        }
    }
}
impl Limb {
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        re(&mut self.first);
        re(&mut self.soul);
    }
    /// From new to as good as `v`, 5 as it left the works .. 1 the frame and not much more .. 0 broken.
    fn age_to(&mut self, v: f32) {
        // (a hair less, so that what is rounded is rounded down)
        self.wear_by(((5.0 - v.clamp(0.0, 5.0)) * 100.0 + 0.3) * self.class.tough());
    }
}
impl Lump {
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        self.limb.rename(re);
        self.on.iter_mut().flatten().for_each(|l| l.rename(re));
    }
    /// The box it fills, metres, hanging as it does on a body, with the middle of it at nought. Near enough, and asked many
    /// times a second: what there is to see of it (`form::loose`) takes a good deal longer.
    pub fn bulk(&self) -> (Vec3, Vec3) {
        let s = self.limb.shape();
        let k = s.s;
        let arm = |s: &crate::body::shape::Shape| Vec3::new(4.2 * s.s, s.shoulder - s.wrist + s.hand_len + 0.6 * s.s, 5.0 * s.s);
        let leg = |s: &crate::body::shape::Shape| Vec3::new(5.4 * s.s, s.hip + 0.6 * s.s, s.foot_len.max(6.0 * s.s));
        let size = match self.limb.seat {
            Seat::Head => Vec3::new(s.head_w + 1.0 * k, s.head_h + 1.2 * k, s.head_d + 1.0 * k),
            Seat::Torso => {
                let wide = self.on[..2].iter().flatten().map(|l| arm(&l.shape()).x * 0.75).sum::<f32>();
                let long = self.on[2..].iter().flatten().map(|l| leg(&l.shape()).y).fold(0.0, f32::max);
                Vec3::new(2.0 * s.shoulder_x + 1.5 * k + wide, (s.shoulder - s.crotch).max(6.0 * k) + long * 0.94, 7.5 * k)
            }
            q if q.arm() => arm(&s),
            _ => leg(&s),
        } / PX;
        (size * -0.5, size * 0.5)
    }
}

/// What somebody who has never met this one would call it. ("Machine" is said of something else.)
pub fn stranger(d: &Droid) -> &'static str {
    if d.class() == Class::Misc { Class::Misc.name() } else { d.class().stranger() }
}

impl Person {
    /// What so many hours do to somebody who runs on a cell. Nothing at all, to anybody else.
    pub(super) fn run_on(&mut self, g: Goal, hours: f32) {
        let still = self.fate.paused;
        let Some(d) = &mut self.droid else { return };
        if self.fate.sated {
            // (what it is never to be hungry, for somebody who never was)
            d.charge = d.charge.max(0.6);
        }
        if !still {
            d.pass(g, hours);
            if !d.at_it(g) {
                // what it is not doing weighs on it, and the tighter the governor has it the more
                self.need.purpose = (self.need.purpose - 0.025 * d.govern * hours).max(0.0);
            }
        }
        self.need = d.needs(self.need);
        d.shadow(&mut self.body);
        if !still {
            self.seep(hours);
        }
    }
    /// Its parts are not the ones they were: whatever else about it goes by them.
    pub fn refitted(&mut self) {
        let Some(d) = &self.droid else { return };
        d.shadow(&mut self.body);
        self.muscle = (0.42 * d.able().hit).clamp(0.02, 1.6);
    }
    /// Does it go on by night, and on holidays? Whoever belongs to somebody does. One that is its own keeps the hours that
    /// people keep.
    pub fn tireless(&self) -> bool {
        self.droid.as_ref().is_some_and(|d| d.owned())
    }
    /// Is it anywhere by itself? Whoever is off, in somebody's hands, in a socket, for sale, or has nothing to go about on,
    /// is where it has been put.
    pub fn put(&self) -> bool {
        self.droid.as_ref().is_some_and(|d| !d.moves() || d.price.is_some())
    }
}

// ---------------------------------------------------------------------------------------- making one

/// Means that nobody has: what one is that has never been anybody's, straight from the works.
pub const NEW: f32 = 9.0;

/// What is settled about an android before there is one.
#[derive(Clone, Debug)]
pub struct Draft {
    pub class: Class,
    /// which model of its class, by the place in the book; none, and it is whichever one would come by there
    pub model: Option<u8>,
    /// what it is to do, or has been doing
    pub role: Role,
    pub town: u16,
    /// whose streets it goes about in
    pub culture: u8,
    /// years since it was switched on for the first time
    pub years: f32,
    /// how well off whoever sees to it is, 0 destitute .. 4 rich: that is what its parts are like. `NEW` for one that is
    pub means: f32,
    /// what is left of one, and not one that somebody means to have work from
    pub wretched: bool,
    /// the name of the house, if it is the sort that lends it
    pub house: Option<String>,
}
impl Draft {
    /// A new one.
    pub fn new(class: Class, role: Role, town: u16, culture: u8) -> Draft {
        Draft { class, model: None, role, town, culture, years: 0.0, means: NEW, wretched: false, house: None }
    }
}

/// How hard a line of work is on each part of whoever does it, 1 being a thing that is always in use.
pub fn strain(role: Role, s: Seat) -> f32 {
    use Role::*;
    let [head, torso, left, right, legs] = match role {
        Porter | Labourer | Miner | Mason | Builder | Woodcutter | Farmer | Shipwright | Smith => [0.25, 0.7, 1.2, 1.25, 0.6],
        // whoever goes along the gutter goes along it on their belly, or what they have there
        Caretaker | Gardener | Gravedigger => [0.2, 1.1, 0.6, 0.7, 0.7],
        // a page is turned with the right hand
        Librarian | Scribe | Clerk | Scholar | Banker => [0.15, 0.15, 0.3, 1.2, 0.2],
        Servant | Waiter | Nurse | Keeper | Cook | Barkeep | Baker | Barista | Apothecary => [0.2, 0.3, 0.6, 0.85, 0.7],
        Guard | Soldier | Captain | Firefighter => [0.4, 0.7, 0.6, 0.6, 0.8],
        Courier | Trader | Explorer => [0.3, 0.4, 0.3, 0.3, 1.4],
        Dancer | Actor | Gladiator => [0.3, 0.6, 0.7, 0.7, 1.1],
        Mechanic | Engineer => [0.2, 0.5, 0.9, 1.0, 0.4],
        _ => [0.25, 0.35, 0.4, 0.45, 0.5],
    };
    match s { Seat::Head => head, Seat::Torso => torso, Seat::ArmL => left, Seat::ArmR => right, _ => legs }
}
/// And what gets on them at it: dirt, rust, soot and oil.
pub fn grime(role: Role) -> [f32; 4] {
    use Role::*;
    match role {
        Miner | Mason | Builder | Labourer => [0.55, 0.25, 0.40, 0.40],
        Smith | Mechanic | Engineer | Firefighter => [0.20, 0.15, 0.55, 0.65],
        Gardener | Farmer | Gravedigger | Woodcutter | Herder => [0.65, 0.25, 0.0, 0.10],
        Porter | Caretaker | Shipwright => [0.45, 0.20, 0.10, 0.25],
        Cook | Baker | Barkeep => [0.15, 0.05, 0.25, 0.25],
        // nobody has been over them with a cloth
        None | Beggar | Wanderer => [0.75, 0.65, 0.25, 0.30],
        Guard | Soldier | Courier => [0.30, 0.15, 0.05, 0.10],
        _ => [0.12, 0.06, 0.03, 0.08],
    }
}

/// What a house like that would call as good as it gets, for a part of something it owns.
pub(super) fn kept_up(means: f32) -> f32 {
    1.3 + 0.85 * means.min(4.0)
}

/// Somebody who has not been anywhere yet: a whole person, with a body, a history to match its years, clothes if it is of the
/// kind that has any, and nobody they know. `id` is the number it is to have.
pub fn android(id: Id, q: &Draft, clock: &Clock, r: &mut Rng) -> Person {
    let model = q.model.unwrap_or_else(|| pick(q.class, q.role, q.culture, r));
    let m = book::model(q.class, model);
    let born = clock.t - q.years as f64 * clock.year_days() as f64 * DAY;
    let mut genome = droid::founder(q.class, r);
    genome.male = m.voice == Voice::He;
    let (given, family) = names::of(m, q.class, q.house.as_deref(), r);
    let mut d = Droid::new(q.class, model, r);
    // what was poured for it looks it, and is its own
    let cast = Cast::of(&genome);
    for s in Seat::ALL {
        if let Some(l) = d.limb_mut(s) {
            cast.stamp(l);
            l.first = id;
        }
    }
    d.head.soul = id;
    d.govern = code::governor(&genome);
    d.remember(Past { when: born, what: Change::Woken, seat: Option::None, limb: Option::None, by: 0 });
    weather(&mut d, q, clock, r);

    let mut p = folk::newborn(genome, q.culture, &family, born, q.town, r);
    (p.id, p.given, p.role, p.drawn) = (id, given, q.role, 0);
    p.droid = Some(Box::new(d));
    p.need = Needs::default();
    let ph = p.pheno();
    let t = &ph.temper;
    // ---- what it is like, and what it can do
    for (k, w) in m.tags.iter().enumerate() {
        if k == 0 || p.tags.len() < 2 || r.chance(0.6) {
            p.tags.push(w.to_string());
        }
    }
    if cast.lion {
        p.tags.retain(|w| !matches!(w.as_str(), "timid" | "nervous" | "anxious" | "apologetic" | "shy"));
        if !p.has_tag("brave") {
            p.tags.push("brave".into());
        }
    }
    if cast.ghost && !p.has_tag("dreamer") {
        p.tags.push("dreamer".into());
    }
    for s in Skill::ALL {
        p.skills[s as usize] = (0.10 + 0.10 * t.learn + r.normal(0.0, 0.03)).clamp(0.02, 0.4);
    }
    for j in m.jobs {
        let k = &mut p.skills[j.skill() as usize];
        *k = k.max(0.34 + r.f32() * 0.08);
    }
    let k = &mut p.skills[q.role.skill() as usize];
    *k = (0.40 + 0.022 * q.years + 0.10 * t.learn + r.normal(0.0, 0.05)).clamp(0.2, 0.96);
    if q.role.armed() {
        p.skills[Skill::Aim as usize] = 0.45;
    }
    let [it, _, its, itself] = names::pronoun(m.voice);
    p.dream = r.pick(&DREAMS).replace("{itself}", itself).replace("{its}", its).replace("{it}", it);
    p.mood.joy = (0.12 + 0.2 * r.f32()) * (1.0 - t.neuro);
    p.doing = Doing::Idle;
    p.refitted();
    // ---- and what it makes of what it has been made into
    if let Some(d) = &mut p.droid {
        let o = d.odd();
        d.dread = ((0.30 * o.strange + 0.65 * o.missing + 0.25 * o.ruin) * (0.45 + t.neuro)).clamp(0.0, 1.0);
        d.charge = if q.means >= NEW { 1.0 } else { r.range(0.35, 1.0) };
        d.away = r.range(0.0, 3.0);
        p.need = d.needs(Needs { company: r.range(0.45, 0.9), fun: r.range(0.4, 0.9), comfort: r.range(0.5, 0.9), purpose: r.range(0.5, 0.95), safety: 1.0 - 0.4 * d.dread, ..Needs::default() });
        d.shadow(&mut p.body);
    }
    p
}

/// What they would like, if anybody were to ask.
pub(super) const DREAMS: [&str; 18] = [
    "to be asked what {it} thinks", "to have papers with {its} own name on them", "to see the sea, and to have somebody explain it", "to find out whose {it} was before", "to be missed", "to finish something",
    "to have an afternoon with nothing in it", "to be told that it was good work", "to find the arm {it} was made with", "to be somewhere quiet when the cell runs out", "to be left on", "to read all of them once",
    "to know whether the dark is the same for everybody", "to be of use to somebody who notices", "to stand in the rain and have nobody come running with a cloth", "to be forgiven for something {it} did not do",
    "to be the only one of {its} line, for a day", "to meet whoever drew the picture {it} was made from",
];

/// Which of a class somebody there would have for such work. What nobody of that class was drawn for, any of them has to do.
fn pick(c: Class, role: Role, culture: u8, r: &mut Rng) -> u8 {
    let v = book::models(c);
    let any = v.iter().any(|m| m.jobs.contains(&role));
    if !any {
        return book::pick(c, culture, r);
    }
    let w: Vec<f32> = v.iter().map(|m| m.common * if m.homes.is_empty() { 0.8 } else if m.homes.contains(&culture) { 1.6 } else { 0.12 } * match m.jobs.iter().position(|j| *j == role) { Some(k) => 1.0 / (1.0 + 0.3 * k as f32), Option::None => 0.03 }).collect();
    r.weighted(&w) as u8
}

/// The years get at it. What it does all day has worn the part it does it with; what came off was not always found again; and
/// what was put on instead was somebody else's.
fn weather(d: &mut Droid, q: &Draft, clock: &Clock, r: &mut Rng) {
    if q.means >= NEW {
        return;
    }
    let w = q.means.clamp(-1.0, 4.0);
    let year = clock.year_days() as f64 * DAY;
    let born = d.past[0].when;
    // (some time since then, and not this morning)
    let once = |r: &mut Rng| born + (clock.t - born) * r.range(0.15, 0.97) as f64;
    let mut then: Vec<Past> = vec![];
    let hips = d.gear().legs();

    // ---- what each has come down to
    let grown_old = (q.years / 7.0).min(1.3);
    let worn = |s: Seat, r: &mut Rng| kept_up(w) - 0.75 * strain(q.role, s) * grown_old + r.normal(0.0, 0.8);
    for s in Seat::ALL {
        let v = worn(s, r);
        // (there is somebody in the head. The rest may be as it likes)
        let least = if s == Seat::Head { 0.35 } else if q.wretched { -0.2 } else { 0.4 };
        if let Some(l) = d.limb_mut(s) {
            l.age_to(v.max(least));
        }
    }

    // ---- what is not its own
    let odd = (0.45 - 0.10 * w).clamp(0.02, 0.6);
    for s in &Seat::ALL[1..] {
        if !d.has(*s) || !r.chance(if *s == Seat::Torso { odd * 0.3 } else { odd }) {
            continue;
        }
        // another model of its own sort, or whatever there was
        let c = if r.chance(0.55) { q.class } else { Class::ALL[r.weighted(&Class::ALL.map(|c| c.share()))] };
        let m = book::pick(c, q.culture, r);
        let of = book::model(c, m);
        let fits = match *s { Seat::Torso => of.gear.legs() == hips && of.gear != Gear::None, s if s.arm() => of.arms, _ => of.gear.legs() };
        let same = d.limb(*s).is_some_and(|l| l.class == c && l.model == m);
        if !fits || same {
            continue;
        }
        let mut l = Limb::new(c, m, *s, r.next_u64() as u32);
        l.age_to((worn(*s, r) - 0.2).max(1.3));
        // it came off somebody
        l.taken_off();
        if l.broken() {
            continue;
        }
        let when = once(r);
        let years = ((clock.t - when) / year) as f32;
        let i = *s as usize - 1;
        let had = match *s { Seat::Torso => d.torso.replace(l), _ => d.limbs[i - 1].replace(l) };
        // one gets used to a hand, in time
        d.own[i] = (0.12 * years + r.range(0.0, 0.2)).min(0.85);
        then.push(Past { when: when - r.range(0.02, 3.0) as f64 * DAY, what: Change::Lost, seat: Some(*s), limb: had, by: 0 });
        then.push(Past { when, what: Change::Fitted, seat: Some(*s), limb: Some(l), by: 0 });
    }

    // ---- what is not there at all
    let short = (0.30 - 0.12 * w).max(0.0);
    let mut gone = 0;
    for s in Seat::LIMBS {
        let k = s.hook().expect("a limb");
        // (one that is to work has to have a hand to do it with, and something to go there on)
        let spared = !q.wretched && (gone > 0 || s.leg() && r.chance(0.6));
        if d.limbs[k].is_none() || spared || !r.chance(if q.wretched { 0.42 } else { short * 0.45 }) {
            continue;
        }
        then.push(Past { when: once(r), what: Change::Lost, seat: Some(s), limb: d.limbs[k].take(), by: 0 });
        d.own[k + 1] = 0.0;
        gone += 1;
    }

    // ---- whose it has been, and what has been done for it
    if q.years > 2.0 && r.chance(0.35 + 0.04 * q.years) {
        then.push(Past { when: once(r), what: Change::Sold, seat: Option::None, limb: Option::None, by: 0 });
    }
    if w > 0.6 && q.years > 1.0 && r.chance(0.2 + 0.12 * w) {
        let s = Seat::ALL[r.below(6)];
        if let Some(l) = d.limb_mut(s) {
            l.mended = l.mended.saturating_add(1);
            let l = *l;
            then.push(Past { when: once(r), what: Change::Mended, seat: Some(s), limb: Some(l), by: 0 });
        }
    }
    then.sort_by(|a, b| a.when.total_cmp(&b.when));
    then.into_iter().for_each(|p| d.remember(p));

    // ---- what is on it, and a coat of paint, if somebody could not leave it alone
    let neglect = (1.2 - 0.26 * w).max(0.08);
    let [dirt, rust, soot, oil] = grime(q.role);
    let coat = (q.class != Class::Nandroid && w > 1.0 && r.chance(0.09)).then(|| 1 + r.below(book::SPRAYS.len()) as u8);
    for s in Seat::ALL {
        let k = neglect * r.range(0.4, 1.3);
        let (low, high) = if s.leg() { (1.5, 0.7) } else if s.arm() { (1.0, 1.3) } else { (0.8, 0.9) };
        if let Some(l) = d.limb_mut(s) {
            l.get_on(Soil::Dirt, dirt * k * low);
            l.get_on(Soil::Rust, rust * k * (1.4 - 0.2 * l.grade as f32));
            l.get_on(Soil::Soot, soot * k);
            l.get_on(Soil::Oil, oil * k * high);
            if let Some(c) = coat.filter(|_| l.class == q.class) {
                l.coat = c;
            }
        }
    }
}

/// What it has on. Labour robots and service machines have what is bolted to them. The others wear what whoever sees to them
/// has put on them: the coat of the watch, whoever stands at a gate; a maid's dress, in the colour her line was drawn in; whatever
/// else goes with the work; or nothing, for that is a shell, and not a skin. `of` is the people whose town it is.
pub fn clothe(p: &mut Person, of: u8, cold: f32, r: &mut Rng) {
    (p.wear, p.closet, p.trunk, p.garb) = Default::default();
    p.suited = Some(p.role);
    let Some(d) = &p.droid else { return };
    // (a gown hangs on a body, and not on whoever is on top of it: there is no gown for a street sweeper)
    if !d.class().wears() || d.torso.is_none_or(|t| !t.class.wears()) {
        return;
    }
    let quality = (4.6 - 0.9 * p.class() as f32 + r.normal(0.0, 0.5)).round().clamp(1.0, 5.0) as u8;
    // (what goes with the work, for whoever comes out of the works in a gown; or whatever there was in the house: `duty`)
    let coat = coated(p.role);
    let gown = if coat { None } else { super::duty::uniform(p, quality, r) };
    let off_duty = d.class() == Class::Nandroid && p.role == Role::Servant;
    let w = [0.1, 0.3, 0.5, 0.72, 0.9][p.class().min(4) as usize];
    let male = p.male || d.model().build.square;
    match d.class() {
        _ if coat => {
            let mut o = wardrobe::dress(male, true, &folk::style_tags(p, w, true, false), w, 0.35, cold * 0.3, r);
            o.items.retain(|g| !under(g) && !g.def().private());
            for g in folk::work_clothes(p, of, cold, r) {
                o.put(g);
            }
            p.wear = o;
        }
        _ if gown.is_some() => p.wear = gown.unwrap_or_default(),
        // (half of them go about as they came out of the crate, and nobody has ever thought anything of it)
        Class::Basic if !r.chance(0.55) => {}
        _ => {
            let mut o = wardrobe::dress(male, true, &folk::style_tags(p, w, true, !off_duty), w, 0.35, cold * 0.3, r);
            o.items.retain(|g| !under(g) && !g.def().private());
            if d.class() == Class::Basic {
                // an apron, a cap, a waistcoat; hardly ever the whole of it
                o.items.retain(|_| r.chance(0.7));
            }
            p.wear = o;
        }
    }
    p.dressed = p.outfit_key();
}
/// Work that has a coat of its own, by which everybody knows who that is.
fn coated(r: Role) -> bool {
    r.law() || matches!(r, Role::Soldier | Role::Firefighter)
}
/// What goes underneath. There is no underneath.
fn under(g: &Garment) -> bool {
    matches!(g.slot(), wardrobe::Slot::InnerTop | wardrobe::Slot::InnerBottom | wardrobe::Slot::FeetInner)
}

// ---------------------------------------------------------------------------------------- where they are

/// What a place would have one for, if it could: the work, how many, and how much it would like to.
pub(super) fn calls_for(a: u16) -> &'static [(Role, u8, f32)] {
    use Role::*;
    match arch::kin(a) {
        LIBRARY => &[(Librarian, 2, 6.0), (Scribe, 1, 1.0), (Caretaker, 1, 1.0)],
        ACADEMY => &[(Librarian, 1, 3.0), (Teacher, 1, 0.9), (Caretaker, 2, 1.2)],
        SCHOOL => &[(Teacher, 1, 1.3), (Caretaker, 1, 1.4)],
        ORPHANAGE => &[(Nurse, 2, 2.2), (Caretaker, 1, 1.0)],
        HOSPITAL => &[(Nurse, 3, 2.4), (Clerk, 1, 1.0), (Porter, 1, 1.2)],
        CLINIC => &[(Nurse, 1, 1.6)],
        PHARMACY => &[(Apothecary, 1, 1.0), (Keeper, 1, 1.0)],
        POST_OFFICE | STATION => &[(Clerk, 1, 2.0), (Porter, 1, 1.3)],
        TOWN_HALL => &[(Clerk, 1, 2.2), (Caretaker, 1, 1.4), (Gardener, 1, 0.9)],
        COURTHOUSE | EMBASSY | GUILDHALL | PRESS_HOUSE => &[(Clerk, 1, 1.2), (Caretaker, 1, 0.8)],
        BANK => &[(Clerk, 1, 1.4), (Guard, 1, 1.6)],
        MUSEUM => &[(Guard, 1, 1.3), (Caretaker, 1, 1.3)],
        WATCH_HOUSE | PRISON | BARRACKS => &[(Guard, 2, 1.7)],
        FIRE_STATION => &[(Firefighter, 1, 1.4)],
        PARK | GREENHOUSE | GRAVEYARD => &[(Gardener, 1, 1.7)],
        TOILETS | TRAM_STOP | MONUMENT | WELLHOUSE | PLAYGROUND => &[(Caretaker, 1, 0.8)],
        WAREHOUSE | WHARF | BOATYARD => &[(Porter, 3, 2.2), (Labourer, 1, 1.0)],
        FACTORY | FOUNDRY | SAWMILL => &[(Labourer, 4, 2.4), (Porter, 1, 1.0)],
        MINE_HEAD | MEGA_PIT | QUARRY => &[(Miner, 3, 2.2), (Labourer, 1, 1.0)],
        GARAGE | GENERATOR => &[(Mechanic, 1, 1.5), (Labourer, 1, 0.8)],
        LABORATORY => &[(Scientist, 1, 1.0), (Caretaker, 1, 1.0)],
        ELECTRONICS => &[(Keeper, 1, 1.8), (Mechanic, 1, 1.0)],
        DEPARTMENT => &[(Keeper, 3, 2.0), (Porter, 1, 1.0)],
        MART => &[(Keeper, 1, 2.4)],
        BOOKSHOP => &[(Keeper, 1, 1.4), (Scribe, 1, 0.7)],
        MARKET_HALL => &[(Porter, 2, 1.5), (Caretaker, 1, 1.0)],
        FLORIST => &[(Gardener, 1, 1.0), (Keeper, 1, 1.0)],
        BAKERY => &[(Keeper, 1, 1.0), (Baker, 1, 0.7)],
        CAFE | TEAHOUSE => &[(Waiter, 2, 1.6), (Barista, 1, 0.8)],
        NOODLES | STREETFOOD | RESTAURANT => &[(Waiter, 2, 1.6), (Cook, 1, 1.0)],
        TAVERN => &[(Waiter, 1, 1.2), (Barkeep, 1, 0.8)],
        HOTEL | INN => &[(Porter, 1, 1.6), (Waiter, 1, 1.4), (Clerk, 1, 1.0)],
        CLUB | CASINO => &[(Guard, 1, 1.6), (Waiter, 1, 1.4), (Dealer, 1, 0.7)],
        THEATRE => &[(Actor, 1, 0.8), (Caretaker, 1, 1.0)],
        MUSIC_HALL => &[(Minstrel, 1, 0.8), (Waiter, 1, 1.0)],
        ARCADE | BATHHOUSE | GYM => &[(Caretaker, 1, 1.3)],
        TENEMENT | APARTMENTS | CAPSULE | SKYSCRAPER | LODGING => &[(Caretaker, 1, 1.3)],
        DAIRY | BARN | STABLE | COOP | FIELD | ORCHARD => &[(Farmer, 1, 0.5)],
        _ => match ARCHES[a as usize].cat {
            Cat::Shop => &[(Keeper, 1, 1.0)],
            Cat::Craft => &[(Labourer, 1, 0.7)],
            _ => &[],
        },
    }
}

/// How well each kind goes with a line of work, whatever model it is.
pub(super) fn suits(c: Class, role: Role) -> f32 {
    use Role::*;
    match c {
        Class::Basic => match role { Librarian | Scribe | Nurse | Teacher | Apothecary | Scientist => 0.5, Minstrel | Actor | Dancer => 0.15, _ => 1.0 },
        Class::Fembot => match role { Keeper | Waiter | Clerk | Nurse | Barkeep | Barista | Dealer => 1.1, Librarian | Teacher | Servant | Scribe | Apothecary | Cook | Scientist | Actor | Minstrel => 0.8, Guard | Caretaker | Gardener | Baker => 0.3, Mechanic | Firefighter => 0.15, _ => 0.03 },
        Class::Nandroid => match role { Servant => 1.7, Librarian | Nurse | Teacher => 1.5, Scribe | Clerk | Waiter | Keeper | Cook | Baker | Gardener | Apothecary | Barista => 0.6, Labourer | Porter | Miner | Guard | Mechanic | Firefighter => 0.02, _ => 0.25 },
        Class::Labor => match role { Labourer | Porter | Miner => 1.7, Firefighter | Farmer => 0.8, Guard | Mechanic => 0.5, _ => 0.0 },
        // (a dog at the gate, and a lantern that goes ahead of people)
        Class::Misc => match role { Caretaker => 1.7, Gardener | Porter => 0.8, Labourer | Farmer | Miner => 0.4, Servant => 0.35, Guard => 0.3, Librarian | Waiter => 0.12, _ => 0.02 },
    }
}

/// Something that wants doing, by whom it is wanted, and how well off they are.
struct Opening {
    lot: u16,
    role: Role,
    pull: f32,
    means: f32,
    /// whose it is to be; nobody's, and it belongs to the place
    owner: Id,
    /// and to these people, in whose house it is
    house: Option<String>,
}

/// Everybody who was made, wherever there are any to be seen: once in the life of a world. New ones go to the end of the
/// books, and nobody who was there before is touched but for having got to know them.
pub fn populate(land: &Land, all: &mut Vec<Person>, lots: &mut Lots, clock: &Clock, seed: u64) {
    let first = all.len();
    let mut folk: BTreeMap<u16, Vec<Id>> = BTreeMap::new();
    for p in all.iter().skip(2).filter(|p| p.alive() && !p.made() && p.role != Role::Stock) {
        folk.entry(p.town).or_default().push(p.id);
    }
    for (ti, s) in land.history.places.iter().enumerate() {
        let Some(here) = folk.get(&(ti as u16)) else { continue };
        if s.ended.is_some() || s.kept() || s.culture >= HUSK || matches!(s.kind, Size::Ruin | Size::Works) || land.towns[ti].lots.is_empty() {
            continue;
        }
        settle(land, ti, here, all, lots, clock, seed);
    }
    super::duty::discarded(land, all, first, clock, seed);
    super::outlook::years_of_it(all, first, clock, seed);
}

/// Those of one town.
fn settle(land: &Land, ti: usize, folk: &[Id], all: &mut Vec<Person>, lots: &mut Lots, clock: &Clock, seed: u64) {
    let (t, s) = (&land.towns[ti], &land.history.places[ti]);
    let town = ti as u16;
    let mut r = Rng::new(hash(seed, &[ti as i64, 0xD401D]));
    let modern = book::MAKERS.contains(&t.culture);
    let due = book::seen_among(t.culture) * folk.len() as f32 / 100.0;
    let n = (due.floor() + r.chance(due.fract()) as u8 as f32) as usize;
    // (there is no village of theirs that has not got one)
    let n = if modern { n.max(match s.kind { Size::Capital | Size::Town | Size::Village => 2, Size::Hamlet => 1, _ => 0 }) } else { n };
    if n == 0 {
        return;
    }
    let cold = folk::chill(land, s.x, s.z);

    // ---- who would have one, and for what
    let mut open: Vec<Opening> = vec![];
    let mut here: Vec<u16> = lots.keys().filter(|k| k.0 == town && land.stands(**k) && (k.1 as usize) < t.lots.len()).map(|k| k.1).collect();
    here.sort_unstable();
    for li in &here {
        let (l, f) = (&t.lots[*li as usize], &lots[&(town, *li)]);
        let a = l.order.arch;
        let boss = all.get(f.owner as usize).filter(|p| f.owner > PLAYER && p.alive() && !p.made() && !civic(a) && ARCHES[a as usize].cat != Cat::Home).map_or(0, |p| p.id);
        let means = if civic(a) { (t.wealth + l.order.tier as f32) * 0.5 } else { l.order.tier as f32 + (f.earn > 20.0) as u8 as f32 };
        for (role, k, pull) in calls_for(a) {
            for j in 0..*k {
                open.push(Opening { lot: *li, role: *role, pull: pull * 0.55f32.powi(j as i32), means, owner: boss, house: None });
            }
        }
    }
    // the head of every household that has one to spare for it
    let mut heads: BTreeMap<(u16, u16), Id> = BTreeMap::new();
    for i in folk {
        let p = &all[*i as usize];
        let Some(h) = p.home.filter(|h| h.town == town && (h.lot as usize) < t.lots.len()) else { continue };
        let l = &t.lots[h.lot as usize];
        if !p.adult(clock) || l.arch().cat != Cat::Home || !land.stands((town, h.lot)) {
            continue;
        }
        let unit = l.spots.get(h.spot as usize).map_or(0, |s| if s.unit >= 64 { s.unit } else { 0 });
        let had = heads.entry((h.lot, unit)).or_insert(*i);
        if all[*had as usize].coins < p.coins {
            *had = *i;
        }
    }
    for ((lot, _), i) in heads {
        let p = &all[i as usize];
        let means = (t.lots[lot as usize].order.tier as f32 + p.class() as f32) * 0.5;
        // (what is a luxury in one place is on every other landing in the next)
        let pull = ((means - if modern { 0.7 } else { 1.8 }) * 0.9).clamp(0.0, 2.6);
        for j in 0..1 + (means > 3.2) as i32 {
            open.push(Opening { lot, role: Role::Servant, pull: pull * 0.4f32.powi(j), means, owner: i, house: Some(p.family.clone()) });
        }
    }

    // ---- a library first of all: it is what they were invented for, the way some of them tell it
    let mut first: Vec<usize> = if modern { (0..open.len()).filter(|k| open[*k].role == Role::Librarian && open[*k].pull > 5.0).collect() } else { vec![] };
    first.truncate(n);
    let mut given: Vec<(Class, Opening)> = vec![];
    for k in first.into_iter().rev() {
        let o = open.swap_remove(k);
        given.push((for_the(o.role, &mut r), o));
    }
    // a few are their own, and a few nobody's
    let poor = (2.2 - t.wealth).max(0.0);
    let (mut own, mut lost) = (0, 0);
    for _ in given.len()..n {
        let x = r.f32();
        if x < 0.045 {
            own += 1;
            continue;
        }
        if x < 0.045 + 0.05 + 0.04 * poor {
            lost += 1;
            continue;
        }
        let c = Class::ALL[r.weighted(&Class::ALL.map(|c| c.share()))];
        let w: Vec<f32> = open.iter().map(|o| o.pull * suits(c, o.role) * if book::models(c).iter().any(|m| m.jobs.contains(&o.role)) { 1.6 } else { 1.0 }).collect();
        if w.iter().sum::<f32>() <= 1e-4 {
            // nobody has work for that kind here
            lost += 1;
            continue;
        }
        given.push((c, open.swap_remove(r.weighted(&w))));
    }
    if modern && lost == 0 && n > 9 {
        lost = 1;
    }

    // ---- and there they are
    for (c, o) in given {
        let key = (town, o.lot);
        let years = (r.f32().powf(1.6) * 17.0 + 0.2) * if modern { 1.0 } else { 1.4 };
        let culture = t.lots[o.lot as usize].order.culture;
        let id = all.len() as Id;
        let mut p = android(id, &Draft { years, means: o.means, house: o.house.clone(), ..Draft::new(c, o.role, town, culture) }, clock, &mut r);
        p.house = Some(if o.owner != 0 { all[o.owner as usize].class() } else { o.means.round().clamp(0.0, 4.0) as u8 });
        clothe(&mut p, t.culture, cold, &mut r);
        // (whoever has something to hold it with)
        if o.role.armed() && p.droid.as_ref().is_some_and(|d| d.able().hands > 0 && d.gear() != Gear::Paws) {
            super::arms::equip(&mut p, clock);
        }
        if let Some(d) = &mut p.droid {
            (d.owner, d.firm) = if o.owner != 0 { (o.owner, None) } else { (0, Some(key)) };
        }
        let spot = put_to_work(&mut p, key, land, lots, all);
        let l = &t.lots[o.lot as usize];
        p.home = Some(Post { town, lot: o.lot, spot: u16::MAX });
        p.at = l.spots.get(spot as usize).map_or([l.entry[0] as f32 + 0.5, l.entry[1] as f32, l.entry[2] as f32 + 0.5], |s| s.at);
        all.push(p);
        acquaint(id, key, folk, all, lots, clock, &mut r);
    }
    for k in 0..own + lost {
        let free = k < own;
        // the ones that are their own have work, and somewhere to be; the others have somewhere to be
        let fit = |li: &&u16| {
            let a = arch::kin(t.lots[**li as usize].order.arch);
            if free { matches!(a, GARAGE | MART | ELECTRONICS | CAFE | NOODLES | BOOKSHOP | WAREHOUSE | FACTORY | POST_OFFICE | STATION | FLORIST | TOOLSHOP | TAVERN) } else { matches!(a, PARK | STATION | GARAGE | WAREHOUSE | WHARF | GRAVEYARD | TOILETS | TRAM_STOP | MONUMENT | PAWN | MARKET_HALL | PLAYGROUND | WELLHOUSE | TENEMENT) }
        };
        let v: Vec<u16> = here.iter().filter(fit).copied().collect();
        let Some(lot) = (if v.is_empty() { here.get(r.below(here.len())).copied() } else { Some(*r.pick(&v)) }) else { continue };
        let l = &t.lots[lot as usize];
        let id = all.len() as Id;
        let c = Class::ALL[r.weighted(&Class::ALL.map(|c| c.share()))];
        let calls = calls_for(l.order.arch);
        let role = if !free { Role::None } else { calls.iter().map(|q| q.0).max_by(|a, b| suits(c, *a).total_cmp(&suits(c, *b))).filter(|q| suits(c, *q) > 0.2).unwrap_or(Role::Labourer) };
        let years = r.range(4.0, 24.0);
        let means = if free { 1.6 + 0.5 * r.f32() } else { 0.25 * t.wealth - 0.4 };
        let mut p = android(id, &Draft { years, means, wretched: !free, ..Draft::new(c, role, town, l.order.culture) }, clock, &mut r);
        let e = [l.entry[0] as f32 + 0.5, l.entry[1] as f32, l.entry[2] as f32 + 0.5];
        p.home = Some(Post { town, lot, spot: u16::MAX });
        if let Some(d) = &mut p.droid {
            if free {
                // (it takes some doing to be let go. What was done to the governor is not talked about)
                d.govern *= 0.45;
                d.remember(Past { when: clock.t - r.range(0.05, 0.6) as f64 * years as f64 * clock.year_days() as f64 * DAY, what: Change::Freed, seat: None, limb: None, by: 0 });
            } else if r.chance(0.3) {
                // nobody has plugged this one in
                (d.on, d.charge) = (false, 0.0);
                d.shadow(&mut p.body);
            }
        }
        if free {
            p.coins = r.range(8.0, 40.0) + role.wage() * r.range(0.5, 4.0);
            clothe(&mut p, t.culture, cold, &mut r);
            put_to_work(&mut p, (town, lot), land, lots, all);
        } else if p.droid.as_ref().is_some_and(|d| d.class().wears()) && r.chance(0.5) {
            // something out of a bin, with its colour gone
            p.house = Some(0);
            clothe(&mut p, t.culture, cold, &mut r);
            p.house = None;
        }
        p.at = land.street_by(e[0] as i32 + r.int(-6, 6), e[2] as i32 + r.int(-6, 6)).unwrap_or(e);
        all.push(p);
        acquaint(id, (town, lot), folk, all, lots, clock, &mut r);
    }
}

/// Which kind one would ask for, for work that somebody has set their heart on.
fn for_the(role: Role, r: &mut Rng) -> Class {
    Class::ALL[r.weighted(&Class::ALL.map(|c| suits(c, role) * c.share().sqrt() * if book::models(c).iter().any(|m| m.jobs.contains(&role)) { 3.0 } else { 0.35 }))]
}

/// Give it its place among the staff, at a bench of its own if there is one that is only the proprietor's by default. Nobody
/// who was born is moved for it. Says which spot that is.
fn put_to_work(p: &mut Person, key: Place, land: &Land, lots: &mut Lots, all: &[Person]) -> u16 {
    let l = &land.towns[key.0 as usize].lots[key.1 as usize];
    let f = lots.entry(key).or_default();
    let a = l.order.arch;
    let boss = f.owner;
    let sits = all.get(boss as usize).and_then(|q| q.post).filter(|w| (w.town, w.lot) == key).map(|w| w.spot);
    let mine = |s: u16| f.benches.iter().find(|b| b.0 == s).is_none_or(|b| b.1 == boss || b.1 == 0) && sits != Some(s);
    let spot = l.spots.iter().enumerate().find(|(i, s)| matches!(s.what, SpotKind::Bench(b) if folk::role_at(b, a) == p.role) && mine(*i as u16)).map_or(u16::MAX, |s| s.0 as u16);
    if spot != u16::MAX {
        match f.benches.iter_mut().find(|b| b.0 == spot) { Some(b) => b.1 = p.id, None => f.benches.push((spot, p.id)) }
    }
    // (a household has no staff list, only a household)
    if ARCHES[a as usize].cat != Cat::Home || p.role != Role::Servant {
        f.staff.push(p.id);
    }
    p.post = Some(Post { town: key.0, lot: key.1, spot });
    spot
}

/// The crew of every plant there is that has none: ten of them, one of each (`droid::crew`). Once in the life of a world, new or saved; and they go to the end of the books.
pub fn crews(land: &Land, all: &mut Vec<Person>, lots: &mut Lots, clock: &Clock, seed: u64) {
    let mut v: Vec<Place> = lots.iter().filter(|(l, f)| f.trade == RECYCLER && land.stands(**l) && !f.staff.is_empty()).map(|q| *q.0).collect();
    v.sort_unstable();
    for l in v {
        let mut r = Rng::new(hash(seed, &[l.0 as i64, l.1 as i64, 0xC4E3]));
        let mut theirs: Vec<Id> = vec![];
        for (name, role) in crate::droid::crew::CREW {
            let p = one_of_the_crew(all.len() as Id, l, name, role, land, clock, &mut r);
            theirs.push(p.id);
            all.push(p);
            let mut p = all.pop().expect("just put there");
            put_to_work(&mut p, l, land, lots, all);
            all.push(p);
        }
        // (they have known one another for a long time, and it shows)
        for a in &theirs {
            for b in theirs.iter().filter(|b| *b != a) {
                let t = all[*a as usize].tie_mut(*b, clock.t);
                (t.known, t.like) = (1.0, r.range(-0.25, 0.4));
            }
        }
    }
}
/// One of them: out of the book, as they come, with sixty years on them and not much the worse for it.
pub(super) fn one_of_the_crew(id: Id, l: Place, name: &str, role: Role, land: &Land, clock: &Clock, r: &mut Rng) -> Person {
    let lot = &land.towns[l.0 as usize].lots[l.1 as usize];
    let (class, model) = book::by_id(name).expect("it is in the book");
    let q = Draft { model: Some(model), ..Draft::new(class, role, l.0, lot.order.culture) };
    let mut p = android(id, &q, clock, r);
    p.given = crate::droid::book::model(class, model).name.to_string();
    let d = p.droid.as_deref_mut().expect("made");
    (d.owner, d.firm, d.dread) = (0, Some(l), 0.0);
    d.govern = d.govern.min(0.25);
    for s in Seat::ALL {
        if let Some(x) = d.limb_mut(s) {
            x.wear_by(r.range(20.0, 130.0) * class.tough());
            for n in &mut x.soil { *n = r.int(2, 9) as u8 }
        }
    }
    p.home = Some(Post { town: l.0, lot: l.1, spot: u16::MAX });
    p.house = Some(lot.order.tier.min(4));
    p.at = [lot.entry[0] as f32 + 0.5, lot.entry[1] as f32, lot.entry[2] as f32 + 0.5];
    p
}

/// It has been here a while. It knows whom it belongs to, whoever is under that roof, those it works beside, and one or two
/// besides; and they know it, and have got into the way of thinking something of it.
fn acquaint(id: Id, key: Place, folk: &[Id], all: &mut [Person], lots: &Lots, clock: &Clock, r: &mut Rng) {
    let (owner, since) = all[id as usize].droid.as_ref().map_or((0, clock.t), |d| (d.owner, d.past.last().map_or(clock.t, |p| p.when)));
    let mut v: Vec<(Id, Kin, f32)> = vec![];
    if owner != 0 {
        v.push((owner, Kin::Boss, 0.85));
    }
    for i in folk.iter().filter(|i| all[**i as usize].home.is_some_and(|h| (h.town, h.lot) == key)).take(24) {
        if v.len() < 7 && *i != owner {
            v.push((*i, Kin::None, 0.7));
        }
    }
    for i in lots.get(&key).into_iter().flat_map(|f| f.staff.iter()).filter(|i| **i != id && **i > PLAYER).take(6) {
        if v.iter().all(|q| q.0 != *i) {
            v.push((*i, Kin::Colleague, 0.6));
        }
    }
    for _ in 0..2 {
        let i = folk[r.below(folk.len())];
        if v.iter().all(|q| q.0 != i) {
            v.push((i, Kin::None, 0.3));
        }
    }
    let me = all[id as usize].pheno();
    let small = |c: Class| match c { Class::Nandroid => 0.14, Class::Fembot => 0.06, Class::Basic => 0.0, _ => -0.06 };
    let warm = small(all[id as usize].droid.as_ref().expect("it was made").class());
    for (o, kin, known) in v {
        let them = all[o as usize].pheno();
        let young = !all[o as usize].adult(clock);
        let last = clock.t - r.range(0.02, 2.0) as f64 * DAY;
        let like = (0.10 + 0.45 * (me.temper.bond - 0.35) + 0.25 * (me.temper.agree - 0.5) + 0.2 * (them.temper.agree - 0.5) + if young { 0.15 } else { 0.0 } + r.normal(0.0, 0.14)).clamp(-0.8, 0.95);
        let back = (0.06 + warm + 0.4 * (them.temper.empathy - 0.5) - 0.2 * (them.temper.aggro - 0.5) + if young { 0.22 } else { 0.0 } + r.normal(0.0, 0.18)).clamp(-0.8, 0.95);
        let fear = if kin == Kin::Boss { (0.25 * me.temper.neuro - 0.3 * back.max(-0.4)).clamp(0.0, 0.5) } else { 0.0 };
        for (a, b, like, kin, fear) in [(id, o, like, kin, fear), (o, id, back, if kin == Kin::Boss { Kin::None } else { kin }, 0.0)] {
            let kin = if kin == Kin::None { if like > 0.45 { Kin::Friend } else if like < -0.4 { Kin::Rival } else { Kin::None } } else { kin };
            let q = all[a as usize].tie_mut(b, last);
            *q = Tie { who: b, like, trust: (like * 0.7 + 0.1).clamp(-0.6, 0.9), love: 0.0, fear, known: known * r.range(0.8, 1.1f32).min(1.0), debt: 0.0, last, kin };
        }
        if kin == Kin::Boss {
            let place = key.0;
            all[id as usize].remember(Memory { when: since.min(clock.t), act: Deed::Met, by: o, to: id, place, feel: (0.15 + 0.4 * like).clamp(-0.6, 0.6), sure: 1.0, from: 0, note: String::new() });
        }
    }
}

/// In one paragraph, from what the world knows of it.
pub fn story(p: &Person, land: &Land, people: &[Person], clock: &Clock) -> String {
    let Some(d) = &p.droid else { return String::new() };
    let m = d.model();
    let [it, ..] = names::pronoun(m.voice);
    let up = { let mut c = it.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) };
    let place = &land.history.places[p.town as usize].name;
    let an = |w: &str| format!("{} {w}", if w.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" });
    let years = ((clock.t - p.born) / (clock.year_days() as f64 * DAY)).max(0.0) as i32;
    let long = match years { 0 => "not been about for a year yet".to_string(), 1 => "been about for a year".into(), n => format!("been about for {n} years") };
    let mut s = format!("{}, {} by {}: {}. {up} has {long}, and is {} in {place}.", p.name(), an(m.name), m.maker, d.describe(), if p.role == Role::None { "nobody's in particular".into() } else { an(p.role.title()) });
    if !p.tags.is_empty() {
        s += &format!(" {up} is {}.", folk::traits(&p.tags));
    }
    let who = people.get(d.owner as usize).filter(|q| q.id > PLAYER).map(|q| q.name());
    s += &match (who, d.firm) {
        (Some(n), _) => format!(" {n} has the papers."),
        (None, Some(_)) => format!(" {up} belongs to the place."),
        _ if d.owner == PLAYER => " You have the papers.".to_string(),
        _ => format!(" {up} belongs to nobody."),
    };
    if !p.dream.is_empty() {
        s += &format!(" {up} would like {}.", p.dream);
    }
    s
}

// ---------------------------------------------------------------------------------------- what they are to a town

impl Society {
    /// Those of a place who were born: whoever eats, sleeps in a bed, and is asked.
    pub fn mortals(&self, ti: usize) -> impl Iterator<Item = Id> + '_ {
        self.towns[ti].folk.iter().copied().filter(|i| !self.p(*i).made())
    }
    /// How many people a place has. (Those who were made live there, and are not counted.)
    pub fn souls(&self, ti: usize) -> usize {
        self.mortals(ti).count()
    }
    /// Everything of that kind that belongs to somebody.
    pub fn androids_of(&self, who: Id) -> Vec<Id> {
        if who == 0 {
            return vec![];
        }
        self.people.iter().skip(2).filter(|p| p.alive() && p.droid.as_ref().is_some_and(|d| d.owner == who)).map(|p| p.id).collect()
    }
    /// How well off the house is that it belongs to.
    fn means(&self, id: Id) -> Option<u8> {
        let d = self.p(id).droid.as_ref()?;
        if d.owner != 0 {
            return Some(self.p(d.owner).class());
        }
        let l = d.firm?;
        let t = self.land.towns.get(l.0 as usize)?;
        let tier = t.lots.get(l.1 as usize)?.order.tier;
        Some(if civic(self.arch(l)) { ((t.wealth + tier as f32) * 0.5).round() as u8 } else { tier }.min(4))
    }
    /// Who has the wages of somebody who is working in such a place. For most people it is themselves. For an android it is
    /// whoever has the papers; and if that is who would have to pay them, or a place, nobody is paid at all.
    pub(super) fn purse_of(&self, id: Id, lot: Option<Place>) -> Option<Id> {
        let Some(d) = &self.p(id).droid else { return Some(id) };
        if d.owner == 0 {
            return if d.firm.is_some() { None } else { Some(id) };
        }
        let own = lot.and_then(|l| self.lots.get(&l)).is_some_and(|f| f.owner == d.owner);
        (!own && self.p(d.owner).alive()).then_some(d.owner)
    }
    /// Something has been earned, and somebody has it now.
    pub(super) fn earn(&mut self, id: Id, n: f32) {
        if let Some(w) = self.purse_of(id, None) {
            self.people[w as usize].coins += n;
        }
    }

    // ------------------------------------------------------------- the diary

    /// Those who were made throw dice of their own for what they do with a day: what becomes of them is not to change how
    /// anybody else's fall. Once before it, and once after.
    pub(super) fn other_dice(&mut self, id: Id) {
        if self.p(id).made() {
            std::mem::swap(&mut self.rng, &mut self.oil);
        }
    }
    /// Whoever does not go anywhere by itself is where it was put. The hours are spent all the same, if there is anybody in
    /// to spend them. True if this was one of those.
    pub(super) fn stays_put(&mut self, id: Id) -> bool {
        if !self.custody.is_empty() && self.behind_bars(id) {
            return true;
        }
        if !self.p(id).put() {
            return false;
        }
        let at = self.whereabouts(id);
        let now = self.clock.t;
        // (whoever lies there has dice of their own to pass the time with: everybody else's are to fall as they would have)
        let long = if self.p(id).prone() { 1.0 + 2.0 * crate::rng::hash01(self.seed, &[id as i64, (now * 4.0) as i64, 0x57A7]) } else { self.rng.range(1.0, 3.0) };
        let until = now + long as f64 * HOUR;
        self.sits_there(id);
        let d = self.p(id).droid.as_ref().expect("only androids are put anywhere");
        let (on, why) = (d.on, match () {
            _ if !d.on && d.charge <= 0.0 => "there is nothing left in the cell",
            _ if !d.on => "somebody has switched it off",
            _ if d.berth.fixed() => "it has been fitted there",
            _ if d.berth.bearer().is_some() => "it is being carried",
            _ if d.price.is_some() => "there is a ticket on it",
            _ => "there is nothing to go on",
        });
        // (one that is off is not company)
        let lot = if on { self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32) } else { None };
        self.people[id as usize].at = at;
        self.set(id, Errand { goal: Goal::Rest, lot, spot: u16::MAX, with: 0, set_out: now, arrive: now, until, from: at, to: at, why: why.into(), task: 0, haste: false });
        self.people[id as usize].doing = if on { Doing::Idle } else { Doing::Unconscious };
        true
    }
    /// Where the nearest socket is that it may use: where it works, where it is kept, or anywhere there is one.
    pub(super) fn socket_for(&self, id: Id) -> Option<Place> {
        let q = self.p(id);
        let far = |l: Place| { let e = self.entry(l); (e[0] - q.at[0]).hypot(e[2] - q.at[2]) };
        let own = [q.post, q.home].into_iter().flatten().filter(|w| w.town == q.town).map(|w| (w.town, w.lot)).filter(|l| (l.1 as usize) < self.land.towns[l.0 as usize].lots.len() && self.land.stands(*l) && self.has_current(*l));
        let theirs = self.towns[q.town as usize].uses.get(Goal::Charge as usize).into_iter().flatten().map(|l| (q.town, *l));
        own.min_by(|a, b| far(*a).total_cmp(&far(*b))).or_else(|| theirs.min_by(|a, b| far(*a).total_cmp(&far(*b))))
    }
    /// What somebody who was made knows of the place it has been put down in. (With dice of its own: everybody else's are to
    /// fall as they always did.)
    pub(super) fn shown_round(&mut self, id: Id) {
        use super::recall::{About, Haunt};
        let q = self.p(id);
        let (town, at) = (q.town, q.home.map_or(q.at, |h| self.entry((h.town, h.lot))));
        let mut r = Rng::new(hash(self.seed, &[id as i64, 0xD401D, 1]));
        let land = self.land.clone();
        let Some(t) = land.towns.get(town as usize).filter(|t| !t.lots.is_empty()) else { return };
        let mut know: Vec<u16> = q.post.filter(|w| w.town == town).map(|w| w.lot).into_iter().collect();
        for g in [Goal::Charge, Goal::Stroll, Goal::Chat, Goal::Fun, Goal::Read, Goal::Guard, Goal::Worship, Goal::Mourn] {
            let mut v: Vec<(f32, u16)> = self.towns[town as usize].uses.get(g as usize).into_iter().flatten().map(|l| { let e = t.lots[*l as usize].entry; ((e[0] as f32 - at[0]).hypot(e[2] as f32 - at[2]) * r.range(0.7, 1.3), *l) }).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            know.extend(v.into_iter().take(2).map(|x| x.1));
        }
        know.extend((0..2 + r.below(4)).map(|_| r.below(t.lots.len()) as u16));
        let now = self.clock.t;
        for l in know {
            let k = (town, l);
            if !land.stands(k) || self.people[id as usize].place(k).is_some() {
                continue;
            }
            let (mut open, mut shut) = (0u32, 0u32);
            if let Some(f) = self.lots.get(&k) {
                for h in 0..24 {
                    if f.is_open(h as f32 + 0.5) { open |= 1 << h } else { shut |= 1 << h }
                }
            }
            let h = Haunt { worth: 0.1 + r.range(-0.2, 0.3), when: now - r.f32() as f64 * DAY, times: 1 + r.below(30) as u16, open, shut, heads: 1.0, ..Haunt::new(About::Place, Some(k), self.entry(k), now) };
            self.people[id as usize].impress(h, 0.8);
        }
    }

    // ------------------------------------------------------------- every night

    /// What midnight is to somebody who does not sleep: a little more wear, or a little less.
    pub(super) fn night_of(&mut self, id: Id) {
        let i = id as usize;
        self.see_whose(id);
        self.gives_it_up(id);
        let house = self.means(id);
        self.people[i].house = house;
        let looked_after = self.looks_after(id);
        let again = self.thought_of_again(id);
        let mut r = self.rng.fork("oil");
        let year = self.clock.year_days() as f32;
        let role = self.p(id).role;
        let temper = self.p(id).nature().temper;
        let Some(d) = self.people[i].droid.as_deref_mut() else { return };
        if !d.on {
            // somebody plugs it in, if it is anybody's; and if it is not, somebody may yet
            // (and one that has only been switched off is thought of by those of the house: `sayso`)
            let odds = if d.price.is_some() || d.berth != Berth::Free { 0.0 } else if d.charge > 0.0 { again } else { looked_after };
            if r.chance(odds) {
                let by = d.owner;
                self.wake(id, by);
            }
            return;
        }
        // ---- a day's use
        let worked = d.away < 20.0;
        let grime = grime(role);
        for s in Seat::ALL {
            // (what its work takes off it is taken off by the hour, whoever is looking: `Society::used_up`)
            let k = if d.berth.fixed() { strain(role, s) } else { 0.15 };
            if let Some(l) = d.limb_mut(s) {
                l.worn(55.0 * k / year, &mut r);
                // (a sixteenth part at a time, and so not every day)
                for (j, v) in [Soil::Dirt, Soil::Rust, Soil::Soot, Soil::Oil].into_iter().zip(grime) {
                    if r.chance(v * if worked { 0.10 } else { 0.03 }) {
                        l.get_on(j, 0.067);
                    }
                }
            }
        }
        // one comes to terms with it, or does not
        super::works::settles(d, year, &temper);
        // ---- and what is done about it
        if let Some(h) = house {
            if r.chance(0.10 + 0.09 * h as f32) {
                for s in Seat::ALL {
                    if let Some(l) = d.limb_mut(s) {
                        // a cloth, and the oil can
                        l.soil = l.soil.map(|v| v.saturating_sub(2 + h));
                    }
                }
            }
            let want = kept_up(h as f32).round().clamp(1.0, 5.0) as u8;
            let worst = Seat::ALL.into_iter().filter_map(|s| d.limb(s).map(|l| (l.grade, s))).filter(|q| q.0 < want).min_by_key(|q| q.0);
            if let Some((g, s)) = worst.filter(|_| r.chance(0.03 + 0.02 * h as f32)) {
                // (where there is somebody with a bench it has to go there, and wait its turn: `owners`)
                if self.bench_for(id, 0.0).is_none() {
                    self.have_seen_to(id, s, g + 1);
                }
            }
        }
        for g in &mut self.people[i].wear.items {
            if r.chance(0.008) {
                g.quality = (g.quality + 1).min(5);
            }
        }
        self.night_inside(id, house);
        self.people[i].refitted();
        self.learns_from_the_hand(id);
        self.thinks_of(id);
    }
    /// Whoever it belongs to pays for having it mended, if they have it to spare and there is anybody who can.
    pub(super) fn have_seen_to(&mut self, id: Id, s: Seat, to: u8) {
        let Some(d) = &self.p(id).droid else { return };
        let (owner, town, now) = (d.owner, self.p(id).town, self.clock.t);
        // (what is broken nobody can put right but a works, whomever one knows)
        let Some(l) = d.limb(s).copied().filter(|l| !l.broken()) else { return };
        // (where nobody makes them, somebody has to know somebody)
        let k = if book::MAKERS.contains(&self.land.towns[town as usize].culture) { 1.0 } else { 1.7 };
        let cost = l.mending(to).0 * k;
        let purse = if owner != 0 { &mut self.people[owner as usize].coins } else { &mut self.towns[town as usize].treasury };
        if *purse < cost * 3.0 + 20.0 {
            return;
        }
        *purse -= cost;
        if owner != 0 {
            self.towns[town as usize].treasury += cost * 0.5;
        }
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            if let Some(l) = d.limb_mut(s) {
                l.mend(to);
                let l = *l;
                d.remember(Past { when: now, what: Change::Mended, seat: Some(s), limb: Some(l), by: owner });
            }
        }
    }
    /// Is whoever has the papers still there to have them? If they have died it goes with what else they left; if they have
    /// gone to live somewhere it goes after them; if nobody can say where they are, it waits.
    fn see_whose(&mut self, id: Id) {
        let q = self.p(id);
        let Some(d) = &q.droid else { return };
        let (owner, firm, town) = (d.owner, d.firm, q.town);
        if owner > PLAYER {
            let o = self.p(owner);
            if !o.alive() {
                if self.left_it_its_papers(owner, id) {
                    return;
                }
                let heir = self.heir_of(owner);
                self.falls_to(id, heir);
            } else if o.town != town && o.role != Role::Stock && o.home.is_some() && !self.is_away(owner) && !self.live.contains(&id) {
                self.follow_to(id, owner);
            }
        } else if let Some(l) = firm.filter(|l| !self.lots.contains_key(l) || !self.land.stands(*l)) {
            // the place itself is gone
            let to = self.keeper(l.0);
            self.belongs_to(id, to);
        }
    }
    /// Whoever would have what somebody leaves behind.
    fn heir_of(&self, id: Id) -> Id {
        let q = self.p(id);
        let v: Vec<Id> = std::iter::once(q.partner).chain(q.children.iter().copied()).filter(|h| *h != 0 && self.p(*h).alive() && !self.p(*h).made()).collect();
        v.iter().copied().find(|h| self.p(*h).adult(&self.clock)).unwrap_or(0)
    }
    /// The place that keeps what is the town's: the town hall, or the next best thing.
    pub(super) fn keeper(&self, town: u16) -> Option<Place> {
        let t = self.land.towns.get(town as usize)?;
        let v = (0..t.lots.len() as u16).map(|l| (town, l)).filter(|l| self.land.stands(*l) && self.lots.contains_key(l));
        v.clone().find(|l| self.arch(*l) == TOWN_HALL).or_else(|| v.clone().find(|l| civic(self.arch(*l))))
    }
    /// The papers go to an heir; and where there is none, to the town, as everything does; and where there is no town to
    /// speak of, to nobody.
    pub(super) fn falls_to(&mut self, id: Id, heir: Id) {
        if heir != 0 {
            if self.p(id).role == Role::Servant || self.p(id).post.is_none() {
                self.give_android(id, heir);
            } else if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
                // (one that has its place in the shop has its place in the shop, whoever's name is over the door)
                (d.owner, d.firm) = (heir, None);
                let now = self.clock.t;
                self.p_mut(id).tie_mut(heir, now).kin = Kin::Boss;
            }
            return;
        }
        let to = self.keeper(self.p(id).town);
        self.belongs_to(id, to);
    }
    /// It belongs to a place from now on; or, for want of one, to nobody.
    fn belongs_to(&mut self, id: Id, to: Option<Place>) {
        let old = self.p(id).post;
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            (d.owner, d.firm, d.price) = (0, to, None);
        }
        if let Some(l) = to {
            self.towns[l.0 as usize].treasury += std::mem::take(&mut self.people[id as usize].coins);
        }
        match to {
            // (whoever has a post that has nothing to do with it keeps it)
            Some(l) if old.is_none() || self.p(id).role == Role::Servant => {
                let role = calls_for(self.arch(l)).iter().map(|q| q.0).max_by(|a, b| { let c = self.p(id).droid.as_ref().map_or(Class::Basic, |d| d.class()); suits(c, *a).total_cmp(&suits(c, *b)) }).unwrap_or(Role::Caretaker);
                self.post_android(id, l, role);
            }
            Some(_) => {}
            None => {
                self.leave_post(id);
                self.p_mut(id).role = Role::None;
            }
        }
        let h = self.means(id);
        self.people[id as usize].house = h;
        self.suit(id);
    }
    /// Other work, and other clothes, if there is a coat that goes with either: the one is handed in, and the other put on.
    fn suit(&mut self, id: Id) {
        let q = self.p(id);
        let (role, was) = (q.role, q.suited);
        if was == Some(role) {
            return;
        }
        if coated(role) || was.is_some_and(coated) {
            let of = self.land.towns[q.town as usize].culture;
            let mut r = Rng::new(q.genome.dev ^ (role as u64) << 7).fork("work");
            let cold = self.cold;
            clothe(self.p_mut(id), of, cold, &mut r);
        }
        self.p_mut(id).suited = Some(role);
    }
    /// Whoever has gone to live somewhere else has what is theirs go along with them: on its own feet, or on the cart.
    pub(super) fn goes_along(&mut self, who: &[Id]) {
        for o in who {
            let (Some(e), Some(home), to) = (self.errands[*o as usize].clone(), self.p(*o).home, self.p(*o).town) else { continue };
            for id in self.androids_of(*o) {
                let from = self.p(id).town;
                if from == to || self.p(id).role != Role::Servant || self.live.contains(&id) {
                    continue;
                }
                self.drop_errand(id);
                self.leave_post(id);
                self.towns[from as usize].folk.retain(|x| *x != id);
                self.towns[to as usize].folk.push(id);
                // (whoever lives over a shop now has no household there that anybody could be posted to)
                let household = ARCHES[self.arch((home.town, home.lot)) as usize].cat == Cat::Home;
                let p = self.p_mut(id);
                (p.town, p.home) = (to, Some(Post { spot: u16::MAX, ..home }));
                p.post = p.home.filter(|_| household);
                let at = p.at;
                self.set(id, Errand { with: *o, from: at, ..e.clone() });
            }
        }
    }
    /// A building has been put up in the place of another, for the same people to go on in. What belongs to the place, or is
    /// kept there, is there.
    pub(super) fn moves_house(&mut self, old: Place, new: Place) {
        for i in self.towns[old.0 as usize].folk.clone() {
            let p = self.p_mut(i);
            let Some(d) = &mut p.droid else { continue };
            if d.firm == Some(old) {
                d.firm = Some(new);
            }
            if p.home.is_some_and(|h| (h.town, h.lot) == old) {
                p.home = Some(Post { town: new.0, lot: new.1, spot: u16::MAX });
            }
        }
    }
    /// Whoever has it lives somewhere else now.
    pub(super) fn follow_to(&mut self, id: Id, owner: Id) {
        let (from, to, home) = (self.p(id).town, self.p(owner).town, self.p(owner).home);
        let Some(home) = home else { return };
        self.drop_errand(id);
        self.leave_post(id);
        if from != to {
            self.towns[from as usize].folk.retain(|x| *x != id);
            self.towns[to as usize].folk.push(id);
        }
        let at = self.entry((home.town, home.lot));
        let household = ARCHES[self.arch((home.town, home.lot)) as usize].cat == Cat::Home;
        let p = self.p_mut(id);
        (p.town, p.home, p.role) = (to, Some(Post { spot: u16::MAX, ..home }), Role::Servant);
        p.post = p.home.filter(|_| household);
        if !p.put() {
            p.at = at;
        }
        if !self.live.contains(&id) {
            self.next(id);
        }
    }

    // ------------------------------------------------------------- coming to be, and changing hands

    /// One more of them, standing there: whole, on, and nobody's. Whoever has it made sees to the rest (`give_android`,
    /// `post_android`).
    pub fn make_android(&mut self, q: &Draft, at: [f32; 3]) -> Id {
        let id = self.people.len() as Id;
        let mut r = self.oil.fork("android");
        let clock = self.clock;
        let mut p = android(id, q, &clock, &mut r);
        p.at = at;
        p.fate = self.decree;
        let lot = self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32).filter(|l| l.0 == q.town).or_else(|| self.keeper(q.town));
        p.home = lot.map(|l| Post { town: l.0, lot: l.1, spot: u16::MAX });
        let s = &self.land.history.places[q.town as usize];
        let cold = folk::chill(&self.land, s.x, s.z);
        clothe(&mut p, s.culture, cold, &mut r);
        self.people.push(p);
        self.grow();
        self.towns[q.town as usize].folk.push(id);
        self.shown_round(id);
        self.other_dice(id);
        self.next(id);
        self.other_dice(id);
        id
    }
    /// One more of those who work under a yard, in the place of one who is gone.
    pub(super) fn another_of_the_crew(&mut self, l: Place, name: &str, role: Role, r: &mut Rng) {
        let id = self.people.len() as Id;
        let (land, clock) = (self.land.clone(), self.clock);
        let mut p = one_of_the_crew(id, l, name, role, &land, &clock, r);
        p.fate = self.decree;
        self.people.push(p);
        self.grow();
        self.towns[l.0 as usize].folk.push(id);
        self.other_dice(id);
        self.next(id);
        self.assign_android(id, l, role);
    }
    /// The papers are somebody's now: it goes to live with them, and does what there is to do about the house. Whoever had it
    /// before has it no longer, and neither has any place.
    pub fn give_android(&mut self, id: Id, to: Id) {
        if !self.p(id).made() || !self.p(to).alive() || self.p(to).made() {
            return;
        }
        let now = self.clock.t;
        self.drop_errand(id);
        self.leave_post(id);
        let (home, town) = (self.p(to).home, if to == PLAYER { self.p(id).town } else { self.p(to).town });
        let from = self.p(id).town;
        if from != town {
            self.towns[from as usize].folk.retain(|x| *x != id);
            self.towns[town as usize].folk.push(id);
        }
        let p = self.p_mut(id);
        p.town = town;
        if let Some(d) = &mut p.droid {
            (d.owner, d.firm, d.price) = (to, None, None);
        }
        // (and whatever it had is theirs with it)
        let had = std::mem::take(&mut p.coins);
        self.p_mut(to).coins += had;
        // (whoever lives over the shop, or in the watch house, has no household there that anybody could be posted to)
        let household = home.is_some_and(|h| h.town == town && ARCHES[self.arch((h.town, h.lot)) as usize].cat == Cat::Home);
        let p = self.p_mut(id);
        if let Some(h) = home {
            p.home = Some(Post { spot: u16::MAX, ..h });
            if household {
                p.post = p.home;
            }
        }
        p.role = Role::Servant;
        let t = p.tie_mut(to, now);
        t.kin = Kin::Boss;
        t.known = t.known.max(0.1);
        let h = self.means(id);
        self.people[id as usize].house = h;
        self.suit(id);
        if !self.live.contains(&id) {
            self.next(id);
        }
    }
    /// It has work in such a place: at a bench of its own, if there is one to spare. A place that belongs to the town has the
    /// papers as well, unless somebody else has them.
    pub fn post_android(&mut self, id: Id, l: Place, role: Role) {
        if !self.p(id).made() || self.land.towns.get(l.0 as usize).is_none_or(|t| l.1 as usize >= t.lots.len()) {
            return;
        }
        self.drop_errand(id);
        self.leave_post(id);
        let from = self.p(id).town;
        if from != l.0 {
            self.towns[from as usize].folk.retain(|x| *x != id);
            self.towns[l.0 as usize].folk.push(id);
        }
        let land = self.land.clone();
        let mut p = self.people[id as usize].clone();
        (p.town, p.role) = (l.0, role);
        put_to_work(&mut p, l, &land, &mut self.lots, &self.people);
        if p.droid.as_ref().is_some_and(|d| d.owner == 0 && d.firm.is_some()) || p.home.is_none_or(|h| h.town != l.0) {
            // (whoever belongs to it is kept there)
            p.home = Some(Post { town: l.0, lot: l.1, spot: u16::MAX });
        }
        if let Some(d) = p.droid.as_deref_mut().filter(|d| d.owner == 0 && d.firm.is_some()) {
            d.firm = Some(l);
        }
        self.people[id as usize] = p;
        let h = self.means(id);
        self.people[id as usize].house = h;
        self.suit(id);
        self.keep_hours(l.0);
        if !self.live.contains(&id) {
            self.next(id);
        }
    }
    /// It belongs to such a place, and works there.
    pub fn assign_android(&mut self, id: Id, l: Place, role: Role) {
        if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
            (d.owner, d.firm, d.price) = (0, Some(l), None);
            self.towns[l.0 as usize].treasury += std::mem::take(&mut self.p_mut(id).coins);
        }
        self.post_android(id, l, role);
    }
    /// Papers are torn up. It is its own, and may do as it likes, as far as the governor lets it. It keeps its work, if it
    /// had any that was not somebody's housework.
    pub fn free_android(&mut self, id: Id, by: Id) {
        let now = self.clock.t;
        let served = self.p(id).role == Role::Servant;
        let Some(d) = self.p_mut(id).droid.as_deref_mut() else { return };
        (d.owner, d.firm, d.price) = (0, None, None);
        d.govern *= 0.5;
        d.remember(Past { when: now, what: Change::Freed, seat: None, limb: None, by });
        let town = self.p(id).town;
        let p = self.p_mut(id);
        p.house = None;
        p.need.purpose = (p.need.purpose - 0.2).max(0.0);
        if by != 0 {
            let t = p.tie_mut(by, now);
            (t.like, t.trust, t.fear) = ((t.like + 0.5).min(1.0), (t.trust + 0.5).min(1.0), t.fear * 0.2);
            if t.kin == Kin::Boss {
                t.kin = Kin::Friend;
            }
            p.remember(Memory { when: now, act: Deed::Kind, by, to: id, place: town, feel: 0.8, sure: 1.0, from: 0, note: String::new() });
        }
        if served {
            self.leave_post(id);
            self.p_mut(id).role = Role::None;
        }
        self.keep_hours(town);
    }
    /// It changes hands for money. Whoever had it has the price of it; if that was a place, its till has, and if it was
    /// nobody, the town. False if the buyer has not got it.
    pub fn sell_android(&mut self, id: Id, to: Id, price: f32) -> bool {
        let Some(d) = self.p(id).droid.as_deref() else { return false };
        let (owner, firm, town) = (d.owner, d.firm, self.p(id).town);
        if !price.is_finite() || price < 0.0 || self.p(to).coins < price || self.p(to).made() || !self.p(to).alive() {
            return false;
        }
        self.p_mut(to).coins -= price;
        match (owner, firm.and_then(|l| self.lots.get_mut(&l))) {
            (0, Some(f)) if !civic(f.trade) => { f.coins += price; f.took += price; }
            (0, _) => self.towns[town as usize].treasury += price,
            _ => self.p_mut(owner).coins += price,
        }
        let now = self.clock.t;
        if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
            d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by: to });
        }
        self.give_android(id, to);
        true
    }
    /// It is taken to pieces, for what they are worth. That is the end of whoever it was. The pieces, the empty head last.
    pub fn scrap_android(&mut self, id: Id, by: Id) -> Vec<Lump> {
        let now = self.clock.t;
        let Some(d) = self.p_mut(id).droid.as_deref_mut() else { return vec![] };
        d.remember(Past { when: now, what: Change::Scrapped, seat: None, limb: None, by });
        let mut v: Vec<Lump> = Seat::LIMBS.into_iter().chain([Seat::Torso]).filter_map(|s| d.take(s)).collect();
        d.on = false;
        // (wiped, and only a thing)
        v.push(Lump::from(Limb { soul: 0, ..d.head }));
        self.p_mut(id).refitted();
        self.unmade_by(id, by);
        v
    }
    /// The switch at the back of the neck. What it was doing it is not doing any more, or it goes on with something.
    pub fn switch_android(&mut self, id: Id, on: bool, by: Id) {
        let now = self.clock.t;
        let Some(d) = self.p_mut(id).droid.as_deref_mut().filter(|d| d.on != on && !d.head.broken()) else { return };
        if on && d.charge <= 0.0 {
            // there has to be something for it to come on with
            d.charge = 0.02;
        }
        (d.on, d.boot) = (on, 0.0);
        d.remember(Past { when: now, what: if on { Change::Woken } else { Change::Switched }, seat: None, limb: None, by });
        self.refit(id);
    }
    /// Somebody finds the lead and the hole that goes with it. By the morning it is full.
    pub fn wake(&mut self, id: Id, by: Id) {
        if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
            d.charge = 1.0;
        }
        self.switch_android(id, true, by);
    }
    /// Somebody has put it somewhere: in a socket, in their own hands, in their bag, or on the ground there. (In sight,
    /// `Stage::put_android` does this and the rest.)
    pub fn put_android(&mut self, id: Id, berth: Berth, at: [f32; 3]) {
        if !self.p(id).made() || !self.p(id).alive() {
            return;
        }
        self.drop_errand(id);
        let p = self.p_mut(id);
        p.at = at;
        if let Some(d) = &mut p.droid {
            d.berth = berth;
        }
        p.refitted();
        self.noted(id);
        self.gives_it_up(id);
        if !self.live.contains(&id) {
            self.next(id);
        }
    }
    /// Something has come off it, or gone on, or been mended, or there is a ticket on it now. Call it after any of that: what it
    /// can do has changed, and perhaps whether it goes anywhere. (In sight, `Stage::refit` does this and the rest.)
    pub fn refit(&mut self, id: Id) {
        self.p_mut(id).refitted();
        self.noted(id);
        self.gives_it_up(id);
        // (and nobody sends the player anywhere)
        if !self.p(id).made() || !self.p(id).alive() || self.live.contains(&id) || id <= PLAYER {
            return;
        }
        let at = self.whereabouts(id);
        self.drop_errand(id);
        self.p_mut(id).at = at;
        self.next(id);
    }
    /// Every loose part there is with a number of somebody's on it, wherever it is kept.
    pub(super) fn rename_lumps(&mut self, re: impl Fn(&mut Id) + Copy) {
        let of = |s: &mut Stack| if let Some(l) = &mut s.lump { l.rename(re) };
        for p in &mut self.people {
            p.bag.slots.iter_mut().flatten().chain(&mut p.hand).for_each(of);
            p.body.wires.iter_mut().for_each(|w| w.rename(re));
        }
        self.lots.values_mut().flat_map(|f| f.stock.slots.iter_mut().flatten()).for_each(of);
        self.pack.iter_mut().for_each(of);
        self.fleet.all.values_mut().flat_map(|v| v.cargo.slots.iter_mut().flatten()).for_each(of);
        self.premises.iter_mut().flat_map(|q| q.firm.stock.slots.iter_mut().flatten()).for_each(of);
    }
}

// ---------------------------------------------------------------------------------------- where it can be seen

/// What people do because they are warm and wet inside.
pub fn flesh(a: Act) -> bool {
    matches!(a, Act::Yawn | Act::Stretch | Act::WipeBrow | Act::Shiver | Act::Cough | Act::Retch | Act::Vomit)
}
/// Is there a lead to it, or a hole to put one in?
pub fn has_socket(kind: u16) -> bool {
    matches!(kind, p::CHARGER | p::VENDING | p::ATM | p::COMPUTER | p::TV | p::ROBOT_VACUUM | p::SCREEN_WALL | p::CHARGING_POST | p::CELL_RACK)
}

impl Stage {
    /// Its body, as it stands: how tall, how wide, on what it goes, and how many hands there are. For everybody else this is
    /// as it was.
    pub(super) fn as_it_stands(&self, a: &mut Live) {
        let q = self.soc.p(a.id);
        a.put = q.put();
        let Some(d) = &q.droid else { return };
        let able = d.able();
        (a.go, a.hands, a.quick, a.tall) = (d.go(), able.hands, able.speed, d.tall());
        // (one of plate takes up more of the pavement than one of porcelain, and a head takes up next to none)
        a.bulk = Bulk { r: (0.20 * (d.mass() / 70.0).cbrt()).clamp(0.10, 0.36), h: a.tall };
    }
    /// Whatever anybody thinks of that belongs to having a body, an android does not do. The rest it does like everybody.
    pub(super) fn but_for_the_flesh(&self, a: &mut Live) {
        if flesh(a.act) && self.soc.p(a.id).made() {
            a.act = Act::None;
        }
    }
    /// Whoever goes nowhere by itself is exactly where it was put: on the shelf, and not on the floor beside it. What is in
    /// somebody's bag is in the dark, and not to be seen at all.
    pub(super) fn as_it_was_put(&mut self, id: Id) {
        let q = self.soc.p(id);
        let Some(d) = q.droid.as_ref().filter(|d| !matches!(d.berth, Berth::Bagged(_)) && !self.soc.out_with_the_cart(id)) else { return };
        if matches!(d.berth, Berth::Held(w) if w != super::person::PLAYER && !self.at.contains_key(&w)) {
            // (it is seen when whoever has it in their hands is seen)
            return;
        }
        let fixed = d.berth != Berth::Free;
        let at = Vec3::from(self.soc.whereabouts(id));
        let mut a = self.body_of(id, at);
        self.sit_tight(&mut a, fixed);
        self.lay_out(&mut a);
        self.enter(a);
    }
    /// As good as new: whatever there is of it is mended, it is on, and the cell is full. What is not there is still not there.
    pub fn make_good(&mut self, id: Id) {
        if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() {
            for s in Seat::ALL {
                if let Some(l) = d.limb_mut(s) {
                    l.mend(5);
                }
            }
            (d.on, d.boot, d.charge) = (true, 0.0, 1.0);
        }
        self.soc.p_mut(id).body.wires = None;
        self.refit(id);
    }
    fn sit_tight(&mut self, a: &mut Live, fixed: bool) {
        a.halt();
        a.plan = [Step::Stay(Stay::Still)].into();
        (a.arrived, a.anchored, a.vel) = (true, fixed, Vec3::ZERO);
        (a.act, a.tgt, a.hold, a.react, a.leap, a.ride) = (Act::None, None, [0; 2], React::None, None, None);
        a.scene.free = true;
    }
    /// One tick of whoever goes nowhere by itself. It sees, and hears, and answers whoever talks to it, and the hours go by;
    /// and that is all there is to do. With nobody in, it is not even that. False for whoever is on their own feet.
    pub(super) fn stays_there(&mut self, a: &mut Live, dt: f32) -> bool {
        let put = self.soc.p(a.id).put();
        if put != a.put {
            self.comes_to(a, put);
        }
        if !put {
            return false;
        }
        let q = self.soc.p(a.id);
        let d = q.droid.as_ref().expect("only androids are put anywhere");
        let (berth, dark) = (d.berth, !d.on || d.boot > 0.0);
        if d.go() == droid::Go::Not {
            // whoever has nothing to stand on lies there, or is held, or rolls (`berth`)
            self.lies(a, dt);
        } else if berth == Berth::Free && !a.anchored {
            self.drift(a, Vec3::ZERO, dt);
        } else {
            a.vel = Vec3::ZERO;
        }
        if dark {
            (a.act, a.tgt, a.chat, a.say, a.react, a.heat) = (Act::None, None, None, None, React::None, Default::default());
            a.gaze = a.eye() + a.look() * 4.0 - Vec3::Y * 1.2 * a.lay.is_none() as u8 as f32;
            a.busy_with_you = false;
            return true;
        }
        if a.plan.len() > 1 {
            // (whatever it was going to get up and do)
            a.plan = [Step::Stay(Stay::Still)].into();
        }
        // there is no running from anything, nor after it, and no use in putting up hands that are not there
        if !matches!(a.react, React::None | React::Held { .. } | React::Startle { .. } | React::Gawk { .. }) {
            a.react = React::None;
        }
        a.knee = 0.0;
        if self.reeling(a, dt).is_none() {
            if !a.react.is_none() {
                let turned = (a.yaw, a.stance);
                let _ = self.respond(a, dt);
                (a.yaw, a.stance) = turned;
            } else if a.chat.is_some() {
                let yaw = a.yaw;
                self.converse(a, dt);
                a.yaw = yaw;
            }
        }
        a.act = Act::None;
        self.live_through(a, dt);
        let now = self.soc.clock.t;
        if self.soc.errands[a.id as usize].as_ref().is_none_or(|e| now >= e.until) {
            self.soc.finish_after(a.id, a.lived);
            self.where_i_am(a);
        }
        true
    }
    /// The diary has it down for being here, from now on and for as long as nothing is done about it.
    fn where_i_am(&mut self, a: &mut Live) {
        if !self.soc.p(a.id).alive() {
            return;
        }
        let q = self.soc.p_mut(a.id);
        (q.at, q.yaw) = (a.pos.into(), a.yaw);
        self.soc.drop_errand(a.id);
        self.soc.next(a.id);
        a.lived = 0.0;
    }
    /// It has come to a stop, or has got going again.
    fn comes_to(&mut self, a: &mut Live, put: bool) {
        a.put = put;
        self.as_it_stands(a);
        self.lay_out(a);
        if put {
            let fixed = a.anchored || self.soc.p(a.id).droid.as_ref().is_some_and(|d| d.berth != Berth::Free);
            self.sit_tight(a, fixed);
            self.where_i_am(a);
        } else {
            a.anchored = false;
            a.stance = Stance::Stand;
            self.where_i_am(a);
            self.script(a, false);
        }
        a.look_key = self.soc.p(a.id).look_key();
    }
    /// Somebody has put it somewhere, to the finger's breadth. What goes into a bag is not there any more, to look at.
    pub fn put_android(&mut self, id: Id, berth: Berth, at: Vec3) {
        if let Some(i) = self.at.get(&id).copied() {
            if matches!(berth, Berth::Bagged(_)) {
                self.at.remove(&id);
                self.live[i] = None;
                self.soc.live.remove(&id);
            } else if let Some(a) = &mut self.live[i] {
                (a.pos, a.vel, a.anchored) = (at, Vec3::ZERO, berth != Berth::Free);
            }
        }
        self.soc.put_android(id, berth, at.into());
        self.refit(id);
    }
    /// Something has come off somebody, or gone on, or been mended: in sight, and to be seen. Out of sight it is
    /// `Society::refit`. To be called after every change of parts and of papers.
    pub fn refit(&mut self, id: Id) {
        self.soc.p_mut(id).refitted();
        let Some(i) = self.at.get(&id).copied() else {
            self.soc.refit(id);
            return;
        };
        self.soc.gives_it_up(id);
        let Some(mut a) = self.live[i].take() else { return };
        let was = a.put;
        self.as_it_stands(&mut a);
        let has = |s: Seat| self.soc.p(id).droid.as_ref().is_none_or(|d| d.limb(s).is_some_and(|l| !l.broken()));
        // whatever was in a hand that is not there any more is on the ground
        let (left, right) = (has(Seat::ArmL), has(Seat::ArmR));
        if !left { a.hold[0] = 0 }
        if !right { a.hold[1] = 0 }
        if a.wield.piece.is_some_and(|p| !(if a.wield.left { left } else { right }) || p.class.two() && !(left && right)) {
            self.drop_arm(&mut a, Vec3::Y * 0.6);
        }
        a.look_key = self.soc.p(id).look_key();
        if a.put != was {
            let put = a.put;
            self.comes_to(&mut a, put);
        } else if a.put {
            // (there may be more of it than there was, or less)
            if a.lay.is_some() != self.soc.p(id).prone() || a.lay.as_ref().is_some_and(|l| (l.stone.mass - self.soc.p(id).droid.as_ref().map_or(0.0, |d| d.mass())).abs() > 0.05) {
                self.lay_out(&mut a);
            }
            self.where_i_am(&mut a);
        }
        self.live[i] = Some(a);
    }

    /// `Society::inhabit`, and the same change of names on whatever is lying about, or is in a box that is nobody's shop.
    pub fn inhabit(&mut self, id: Id) {
        let ghost = self.soc.people.len() as Id;
        self.soc.inhabit(id);
        if self.soc.people.len() as Id == ghost {
            return;
        }
        let re = |x: &mut Id| if *x == PLAYER { *x = ghost } else if *x == id { *x = PLAYER };
        let of = |s: &mut Stack| if let Some(l) = &mut s.lump { l.rename(re) };
        self.things.iter_mut().map(|t| &mut t.stack).for_each(of);
        self.chests.values_mut().flat_map(|b| b.slots.iter_mut().flatten()).for_each(of);
    }
}

/// How many of each class there are in a town, for whoever wants to know at a glance.
pub fn census(s: &Society, ti: usize) -> FxHashMap<Class, usize> {
    let mut v: FxHashMap<Class, usize> = FxHashMap::default();
    for i in &s.towns[ti].folk {
        if let Some(d) = &s.p(*i).droid {
            *v.entry(d.class()).or_insert(0) += 1;
        }
    }
    v
}

#[cfg(test)]
pub mod tests {
    use super::super::hours::tests::lay;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::history::NOW;
    use crate::civ::style::{KURO, METRO};

    /// All of them that are about.
    pub fn everyone(s: &Society) -> impl Iterator<Item = &Person> + '_ {
        s.people.iter().skip(2).filter(|p| p.alive() && p.made())
    }
    /// The same, without whoever has been put into a lamp (`attended`) or stands in a window with a ticket on (`bay`): those are
    /// another matter, and are counted there.
    fn on_foot(s: &Society) -> impl Iterator<Item = &Person> + '_ {
        everyone(s).filter(|p| goes_about(p))
    }
    fn goes_about(p: &Person) -> bool {
        p.made() && p.perch.is_none() && p.droid.as_ref().is_some_and(|d| d.price.is_none())
    }
    /// One of a kind, whole and new, in a town of those who make them.
    pub fn one(s: &mut Society, c: Class) -> Id {
        let t = s.land.history.living().find(|p| p.culture == METRO && p.kind != Size::Works && s.souls(p.id as usize) > 40).expect("a town of theirs").id;
        let at = s.middle(t);
        s.make_android(&Draft::new(c, Role::None, t, METRO), at)
    }
    /// Three towns and nobody else: what is to go on for weeks goes on a good deal faster there.
    pub fn corner() -> Society {
        let s = world(5);
        let size = |c: u8, k: Size| s.land.history.living().filter(|p| p.culture == c && p.kind == k).max_by_key(|p| s.souls(p.id as usize)).expect("a place like that").id;
        only(&s, &[size(KURO, Size::Town), size(METRO, Size::Town), size(METRO, Size::Village)])
    }
    fn only(s: &Society, here: &[u16]) -> Society {
        let mut people = s.people.clone();
        for p in people.iter_mut().skip(2).filter(|p| !here.contains(&p.town)) {
            p.died = Some(0.0);
        }
        let mut lots = s.lots.clone();
        for f in lots.iter_mut().filter(|(l, _)| !here.contains(&l.0)).map(|q| q.1) {
            f.owner = 0;
            f.staff.clear();
            f.benches.iter_mut().for_each(|b| b.1 = 0);
        }
        Society::new(std::sync::Arc::new(s.land.twin()), Clock::new(NOW, 4), people, lots, 5)
    }
    /// Nobody is in two places in the books, or in none, and nothing in them is there without its other half.
    pub fn in_order(s: &Society) {
        let mut at: FxHashMap<Id, usize> = FxHashMap::default();
        for (ti, t) in s.towns.iter().enumerate() {
            for i in &t.folk {
                assert!(at.insert(*i, ti).is_none(), "{} lives in two places", s.p(*i).name());
                assert!(s.p(*i).town as usize == ti && s.p(*i).alive(), "{} is written down in the wrong place", s.p(*i).name());
            }
        }
        for p in everyone(s) {
            assert!(at.contains_key(&p.id) && s.people[p.id as usize].id == p.id, "{} is written down nowhere", p.name());
            let d = p.droid.as_ref().expect("made");
            assert_eq!(d.head.soul, p.id);
            let there = |w: &Post| { let l = &s.land.towns[w.town as usize].lots[w.lot as usize]; w.town == p.town && (w.spot == u16::MAX || (w.spot as usize) < l.spots.len()) };
            assert!(p.home.is_some_and(|h| there(&h)), "{} is kept nowhere: {:?}", p.name(), p.home);
            assert!(d.owner == 0 || d.firm.is_none(), "one has the papers, or the other");
            assert!(d.owner == 0 || s.p(d.owner).alive() && !s.p(d.owner).made());
            if let Some(w) = p.post {
                assert!(there(&w), "{} works in another town", p.name());
                let f = &s.lots[&(w.town, w.lot)];
                let home = ARCHES[s.arch((w.town, w.lot)) as usize].cat == Cat::Home && p.role == Role::Servant;
                assert_eq!(f.staff.iter().filter(|i| **i == p.id).count(), !home as usize, "{} and the staff of {}, which is a {}: a {} with a post {w:?} and a home {:?}, whose papers {} has or {:?}", p.name(), f.name, ARCHES[f.trade as usize].name, p.role.title(), p.home, d.owner, d.firm);
                assert!(w.spot == u16::MAX || f.benches.contains(&(w.spot, p.id)));
            }
        }
        for (l, f) in &s.lots {
            assert!(f.owner == 0 || !s.p(f.owner).made(), "an android has a business of its own at {l:?}");
            for i in f.staff.iter().chain(f.benches.iter().map(|b| &b.1)).filter(|i| s.p(**i).made()) {
                let p = s.p(*i);
                assert!(p.alive() && p.post.is_some_and(|w| (w.town, w.lot) == *l), "{} is on the books of {l:?} ({}, staff {:?}, benches {:?}), and is a {} at {:?}, alive: {}", p.name(), f.name, f.staff, f.benches, p.role.title(), p.post, p.alive());
            }
        }
    }

    /// Nobody who was born is anybody else for there being androids: not their name, their clothes, their work, their bed or
    /// what is in their pockets. They have only got to know some of them. And twice the same seed is twice the same androids.
    #[test]
    fn the_same_people_and_then_the_others() {
        let s = world(5);
        let clock = Clock::new(NOW, 4);
        let (was, lots) = folk::born(&s.land, &clock, 5, &|_, _| {});
        let (all, with) = folk::populate(&s.land, &clock, 5, &|_, _| {});
        let n = was.len();
        assert!(all.len() > n + 150, "{} of them", all.len() - n);
        for (a, b) in was.iter().zip(&all) {
            let mut b = b.clone();
            assert!(!b.made());
            b.ties.retain(|t| (t.who as usize) < n);
            // (and think something of them, whoever has had one about for years)
            assert!(b.stand == 0.0 && b.outlook.is_none() || b.ties.len() < all[b.id as usize].ties.len(), "{} has never had to do with one", b.name());
            (b.stand, b.outlook) = (0.0, None);
            assert_eq!(serde_json::to_string(a).expect("json"), serde_json::to_string(&b).expect("json"), "{}", a.name());
        }
        assert!(all[n..].iter().enumerate().all(|(k, p)| p.made() && p.id as usize == n + k));
        assert_eq!(lots.len(), with.len());
        for (l, f) in &lots {
            let g = &with[l];
            let staff: Vec<Id> = g.staff.iter().copied().filter(|i| (*i as usize) < n).collect();
            // (where they are made, and where they are broken up, there are parts on the pegs from the first morning: `bay::lay_out`. All that
            // was there before is there as well, and nobody else has a thing more)
            let goods = |b: &super::super::item::Bag| b.iter().filter(|s| s.lump.is_none()).cloned().collect::<Vec<Stack>>();
            assert_eq!((&f.name, f.owner, &f.staff, goods(&f.stock)), (&g.name, g.owner, &staff, goods(&g.stock)));
            assert!(f.stock == g.stock || matches!(f.trade, ANDROID_FACTORY | RECYCLER), "{} has something that it had not", f.name);
            // (a house that makes them has something behind it, since all that stands in its window is bought in first; and nobody else has a coin more)
            assert!(f.coins == g.coins || f.trade == crate::civ::arch::ANDROID_FACTORY && g.coins > f.coins, "{}: {} and {}", f.name, f.coins, g.coins);
            for (a, b) in f.benches.iter().zip(&g.benches) {
                // (it is a bench that nobody sat at)
                let idle = a.1 == f.owner && was[a.1 as usize].post.is_none_or(|w| (w.town, w.lot, w.spot) != (l.0, l.1, a.0));
                assert!(a == b || a.0 == b.0 && b.1 as usize >= n && idle);
            }
        }
        let (again, _) = folk::populate(&s.land, &clock, 5, &|_, _| {});
        assert!(all[n..].iter().zip(&again[n..]).all(|(a, b)| a.droid == b.droid && a.name() == b.name() && a.wear == b.wear && a.at == b.at && a.ties == b.ties));
        assert_eq!(all.len(), again.len());
    }

    /// There are some in every place of those who build them, next to none where nobody would have one in the house, and what
    /// they are like is a matter of money.
    #[test]
    fn whoever_builds_them_has_them() {
        let s = world(5);
        in_order(&s);
        let mut by: BTreeMap<u8, (usize, usize)> = BTreeMap::new();
        for p in s.land.history.living().filter(|p| p.culture < HUSK && p.kind != Size::Works && !p.kept()) {
            let ti = p.id as usize;
            let (n, souls) = (s.towns[ti].folk.iter().filter(|i| goes_about(s.p(**i))).count(), s.souls(ti));
            let e = by.entry(p.culture).or_default();
            (e.0, e.1) = (e.0 + n, e.1 + souls);
            if book::MAKERS.contains(&p.culture) && souls > 0 && p.kind != Size::Outpost {
                assert!(n >= 1 + (p.kind != Size::Hamlet) as usize, "there are {n} in {}, among {souls}", p.name);
                eprintln!("{:20} {} {souls:4} souls, wealth {:.1}: {:?}", p.name, ["METRO", "KURO"][(p.culture == KURO) as usize], s.land.towns[ti].wealth, census(&s, ti));
            }
        }
        let share = |c: u8| by.get(&c).map_or(0.0, |v| v.0 as f32 * 100.0 / v.1.max(1) as f32);
        eprintln!("to a hundred people: {:?}", (0..9).map(|c| (share(c) * 10.0).round() / 10.0).collect::<Vec<_>>());
        for c in 0..9 {
            assert!((share(c) - book::seen_among(c)).abs() < 2.5, "{c}: {}", share(c));
        }
        // ---- by the means of whoever has them
        let v: Vec<(f32, &Droid)> = on_foot(&s).filter_map(|p| Some((p.house? as f32, p.droid.as_deref()?))).filter(|q| q.1.owned()).collect();
        let mean = |f: &dyn Fn(&&(f32, &Droid)) -> bool, g: &dyn Fn(&Droid) -> f32| { let w: Vec<f32> = v.iter().filter(f).map(|q| g(q.1)).collect(); w.iter().sum::<f32>() / w.len().max(1) as f32 };
        let (rich, poor) = (mean(&|q| q.0 >= 3.0, &|d| d.health()), mean(&|q| q.0 <= 1.0, &|d| d.health()));
        let strange = [mean(&|q| q.0 >= 3.0, &|d| d.odd().strange), mean(&|q| q.0 <= 1.0, &|d| d.odd().strange)];
        eprintln!("health {rich:.2} with the rich, {poor:.2} with the poor; strange parts {strange:?}");
        assert!(rich > poor + 0.2 && strange[1] > strange[0]);
        // ---- and by the place, whoever has them
        let mut towns: Vec<(f32, f32)> = (0..s.towns.len()).filter(|t| book::MAKERS.contains(&s.land.towns[*t].culture)).filter_map(|t| { let v: Vec<f32> = s.towns[t].folk.iter().filter(|i| goes_about(s.p(**i))).filter_map(|i| s.p(*i).droid.as_ref()).map(|d| d.health()).collect(); (v.len() > 2).then(|| (s.land.towns[t].wealth, v.iter().sum::<f32>() / v.len() as f32)) }).collect();
        towns.sort_by(|a, b| a.0.total_cmp(&b.0));
        let k = (towns.len() / 3).max(1);
        let of = |v: &[(f32, f32)]| v.iter().map(|q| q.1).sum::<f32>() / v.len() as f32;
        eprintln!("the poorest places {:.2}, the richest {:.2}", of(&towns[..k]), of(&towns[towns.len() - k..]));
        assert!(of(&towns[towns.len() - k..]) > of(&towns[..k]));
        if std::env::var("SAY").is_ok() {
            let mut n: BTreeMap<String, usize> = BTreeMap::new();
            for p in on_foot(&s) {
                let d = p.droid.as_ref().expect("made");
                for (q, l) in d.all() { *n.entry(format!("{} {}", if q == Seat::Head { "head" } else { "part" }, l.grade)).or_default() += 1; }
                *n.entry(format!("work {}", p.role.title())).or_default() += 1;
                *n.entry(format!("kind {:?}", d.class())).or_default() += 1;
                *n.entry(format!("lacking {}", d.lacks().count())).or_default() += 1;
                *n.entry(format!("not its own {}", d.all().filter(|(_, l)| l.first != p.id).count())).or_default() += 1;
                *n.entry(if d.owner > 0 { "somebody's" } else if d.firm.is_some() { "a place's" } else if p.role != Role::None { "its own" } else { "nobody's" }.into()).or_default() += 1;
                *n.entry(if d.on { "on" } else { "dark" }.into()).or_default() += 1;
            }
            eprintln!("{n:#?}");
            for p in on_foot(&s).step_by(97).take(14) {
                eprintln!("{} | {}", story(p, &s.land, &s.people, &s.clock), p.wear.items.iter().map(|g| g.label()).collect::<Vec<_>>().join(", "));
            }
        }
        // ---- there are those with nothing on their minds but where to stand, and those who are their own
        let (own, lost) = (on_foot(&s).filter(|p| !p.tireless() && p.post.is_some()).count(), on_foot(&s).filter(|p| !p.tireless() && p.post.is_none()).count());
        assert!(own > 3 && lost > 3, "{own} {lost}");
        assert!(on_foot(&s).filter(|p| p.put()).all(|p| p.droid.as_ref().is_some_and(|d| !d.on || d.go() == droid::Go::Not)));
    }

    /// Those who go about, those who look out of a lamp, and those who stand in a window with a ticket on, all of them together: and
    /// it is still a town of people. Four of five whom one meets on the pavement were born, and there is no place that has more of
    /// the others than it has of those.
    #[test]
    fn a_town_of_people_with_androids_in_it() {
        let s = world(5);
        let mut all: BTreeMap<u8, [usize; 4]> = BTreeMap::new();
        let mut out = [0usize; 2];
        // (whoever is on the racks of a yard is met by nobody who does not go in there)
        let rack = crate::world::berths::rack;
        for h in s.land.history.living().filter(|h| book::MAKERS.contains(&h.culture) && h.kind != Size::Works && !h.kept()) {
            let ti = h.id as usize;
            let of = |f: &dyn Fn(&Person) -> bool| s.towns[ti].folk.iter().filter(|i| f(s.p(**i))).count();
            let n = [s.souls(ti), of(&|p| goes_about(p)), of(&|p| p.perch.as_ref().is_some_and(|k| !k.kind.is_some_and(rack))), of(&|p| p.perch.is_none() && p.droid.as_ref().is_some_and(|d| d.price.is_some()))];
            let e = all.entry(h.culture).or_default();
            (0..4).for_each(|k| e[k] += n[k]);
            if n[0] < 40 {
                assert!(n[1] + n[2] + n[3] <= n[0] + 2, "{}: {n:?}", h.name);
                continue;
            }
            eprintln!("{:22} {:?} {} people, {} about, {} in something, {} in a window: {:.0} to a hundred", h.name, h.kind, n[0], n[1], n[2], n[3], (n[1] + n[2] + n[3]) as f32 * 100.0 / n[0] as f32);
            assert!(n[1] * 100 <= n[0] * 37 && (n[1] + n[2] + n[3]) * 100 <= n[0] * 64, "{}: {n:?}", h.name);
            // ---- on the pavement, and not at home, nor behind a counter
            for i in &s.towns[ti].folk {
                let p = s.p(*i);
                if p.perch.is_none() && p.role != Role::Servant && p.droid.as_ref().is_none_or(|d| d.price.is_none()) { out[p.made() as usize] += 1 }
            }
        }
        eprintln!("people, about, in something, in a window: {all:?}; who goes in and out: {out:?}");
        assert!(out[0] > out[1] * 4, "{out:?}");
        for (c, n) in all {
            assert!((n[1] + n[2] + n[3]) as f32 <= n[0] as f32 * if c == KURO { 0.52 } else { 0.42 }, "{c}: {n:?}");
        }
    }

    /// Whoever stands at the gate has the coat on that goes with it, and hands it in when that is over. Nobody else has anything of
    /// the kind, nobody is taken for something they are not, and what has no use for clothes has none.
    #[test]
    fn the_coat_goes_with_the_work() {
        use super::super::attire::{worn, Garb};
        let mut s = world(5);
        let coat = |p: &Person| p.wear.items.iter().any(|g| g.def().private());
        let mut n = 0;
        for p in everyone(&s) {
            let d = p.droid.as_ref().expect("made");
            let theirs = d.class().wears() && d.torso.is_some_and(|t| t.class.wears()) && coated(p.role);
            assert!(!worn(p).posing && coat(p) == theirs, "{} the {}: {:?}", p.name(), p.role.title(), p.wear.items.iter().map(|g| g.def().id).collect::<Vec<_>>());
            assert!(!theirs || !p.role.law() || worn(p).garb == Garb::Uniform);
            assert!(!p.wear.items.iter().any(under) && (d.class().wears() || p.wear.items.is_empty()));
            n += theirs as usize;
        }
        assert!(n > 5, "{n} of them have a coat");
        let id = one(&mut s, Class::Fembot);
        let town = s.p(id).town;
        let l = (0..s.land.towns[town as usize].lots.len() as u16).map(|l| (town, l)).find(|l| s.lots.get(l).is_some_and(|f| civic(f.trade))).expect("somewhere to stand");
        s.post_android(id, l, Role::Guard);
        assert!(worn(s.p(id)).garb == Garb::Uniform && s.p(id).suited == Some(Role::Guard));
        s.post_android(id, l, Role::Clerk);
        assert!(!coat(s.p(id)) && !worn(s.p(id)).posing && s.p(id).suited == Some(Role::Clerk) && !s.p(id).wear.items.is_empty());
    }

    /// It is grown on the day it is made, and on every other day, whatever the gardener says.
    #[test]
    fn grown_the_day_it_is_made() {
        let mut s = world(5);
        for c in Class::ALL {
            let id = one(&mut s, c);
            let clock = s.clock;
            let p = s.p(id);
            assert!(p.born == clock.t && p.adult(&clock) && p.age(&clock) == droid::GROWN && p.role != Role::Child);
            assert!(!["child", "boy", "girl", "man", "woman"].contains(&p.stranger(&clock)) && p.bare() == 0.0);
            assert!(p.droid.as_ref().is_some_and(|d| d.whole() && d.head.grade == 5 && d.on && d.charge > 0.9));
            s.set_age(id, 9.0);
            assert!(s.p(id).adult(&s.clock) && s.p(id).born == clock.t);
        }
        in_order(&s);
    }

    /// Sixty days. None of them has eaten, slept, bled, caught anything, grown any older, married, or been left anything; and
    /// they are still at work, most of them, and in one piece.
    #[test]
    fn sixty_days_without_a_heartbeat() {
        let mut s = corner();
        let ids: Vec<Id> = everyone(&s).map(|p| p.id).collect();
        let (n, start, about) = (ids.len(), s.clock.t, on_foot(&s).count());
        let days: i32 = std::env::var("DAYS").ok().and_then(|d| d.parse().ok()).unwrap_or(60);
        let flesh = [Goal::Sleep, Goal::Eat, Goal::Drink, Goal::Relieve, Goal::Wash, Goal::Drinkup, Goal::Court, Goal::Heal, Goal::Shop, Goal::Beg, Goal::Steal];
        let mut did: BTreeMap<String, usize> = BTreeMap::new();
        for h in 0..days * 4 {
            s.advance(start + (h as f64 * 6.0 + 1.0 + (h % 5) as f64) * HOUR);
            if h % 4 == 0 {
                in_order(&s);
            }
            for i in &ids {
                let p = s.p(*i);
                if !p.alive() {
                    continue;
                }
                let b = &p.body;
                assert!(b.blood == 1.0 && b.wounds.is_empty() && b.ill == 0.0 && b.illness.is_empty() && b.drunk == 0.0 && b.toxin == 0.0 && b.air == 1.0, "{}: {b:?}", p.name());
                assert!([p.need.food, p.need.water, p.need.sleep, p.need.relief] == [1.0; 4] && p.need.wash == 0.9, "{}: {:?}", p.name(), p.need);
                assert!(p.partner == 0 && p.expecting.is_none() && p.children.is_empty() && p.ties.iter().all(|t| t.love == 0.0) && p.adult(&s.clock));
                assert!(p.need.list().iter().all(|v| v.is_finite()) && p.droid.as_ref().is_some_and(|d| d.charge.is_finite() && d.away.is_finite() && d.dread.is_finite()));
                if let Some(e) = &s.errands[*i as usize] {
                    assert!(!flesh.contains(&e.goal), "{} means to {}", p.name(), e.goal.text());
                    // (what a head on a rack is at all day says nothing about the others)
                    if goes_about(p) {
                        *did.entry(format!("{:?}", e.goal)).or_insert(0) += 1;
                    }
                }
                assert!(!p.tireless() || p.coins == 0.0, "{} has {} coins of its own: a {} with {:?}, by way of {:?}", p.name(), p.coins, p.role.title(), s.errands[*i as usize].as_ref().map(|e| e.goal), p.droid.as_ref().map(|d| (d.owner, d.firm, d.price, d.past.iter().rev().take(3).map(|x| x.what).collect::<Vec<_>>())));
            }
        }
        // ---- and there are about as many of them as there were: what is made and what is broken up come to the same
        let now = on_foot(&s).count();
        eprintln!("{about} went about, and {now} do now");
        assert!((now as f32 / about as f32 - 1.0).abs() < 0.25, "{about} and then {now}");
        let (gone, off) = (ids.iter().filter(|i| !s.p(**i).alive()).count(), everyone(&s).filter(|p| p.droid.as_ref().is_some_and(|d| !d.on)).count());
        let causes: Vec<&str> = ids.iter().filter(|i| !s.p(**i).alive()).map(|i| s.p(*i).cause.as_str()).collect();
        let all: usize = did.values().sum();
        eprintln!("{n} of them: {gone} gone ({causes:?}), {off} dark; {did:?}");
        assert!(gone * 20 < n && causes.iter().all(|c| !["old age", "a weak heart", "winter fever"].contains(c)));
        assert!(did["Work"] + did.get("Guard").copied().unwrap_or(0) > all / 2, "they are hardly ever at it");
        assert!(did["Charge"] > 0 && off * 5 < n);
        // and whoever has them has them yet, or somebody else has
        assert!(everyone(&s).filter(|p| p.tireless()).count() * 10 > n * 7);
    }

    /// The lamp is lit in the library, and there is somebody at the desk.
    #[test]
    fn at_the_desk_at_three_in_the_morning() {
        let s = world(5);
        let at_desks = |s: &Society| everyone(s).filter(|p| p.role == Role::Librarian && p.tireless() && !p.put() && p.post.is_some_and(|w| s.arch((w.town, w.lot)) == LIBRARY)).map(|p| (p.id, p.town)).collect::<Vec<_>>();
        let mut s = only(&s, &at_desks(&s).iter().map(|q| q.1).collect::<Vec<_>>());
        let desks: Vec<Id> = at_desks(&s).into_iter().map(|q| q.0).collect();
        assert!(!desks.is_empty(), "there is nobody at any desk");
        let day = (s.clock.t / DAY).floor();
        let (mut there, mut all, mut works) = (0, 0, 0);
        // (whatever day of the week it is, and whatever they are keeping)
        for d0 in 1..8 {
            s.advance((day + d0 as f64) * DAY + 3.0 * HOUR);
            for i in &desks {
                let (p, w) = (s.p(*i), s.p(*i).post.expect("a desk"));
                all += 1;
                let here = p.alive() && s.errands[*i as usize].as_ref().is_some_and(|e| e.goal == Goal::Work && e.lot == Some((w.town, w.lot)) && e.arrive <= s.clock.t);
                there += here as usize;
                // (with an arm off, on a stand at the works, she can hardly be here. That is a matter of arms, and not of what draws her away)
                works += (!here && (s.being_seen_to(*i, None) || s.errands[*i as usize].as_ref().is_some_and(|e| e.goal == Goal::Refit))) as usize;
                if !here {
                    // (and where is she, then? How sound she is, and how often she has been mended)
                    let d = p.droid.as_deref().expect("made");
                    let why = s.errands[*i as usize].as_ref().map(|e| (e.goal, e.lot, e.why.as_str()));
                    if !d.on {
                        let by = d.past.last().map_or(0, |x| x.by);
                        eprintln!("   put out {:.0} h ago by {} ({:?}), told {:?}; she is at {:?}, {:?}, and the desk is {:?}", d.past.last().map_or(0.0, |x| (s.clock.t - x.when) / HOUR), s.p(by).name(), s.p(by).role, p.told.as_deref().map(|t| (t.by, t.what)), s.land.lot_at(p.at[0].floor() as i32, p.at[2].floor() as i32), d.berth, (w.town, w.lot));
                    }
                    eprintln!("night {d0}, {}: {} | {why:?} | company {:.2}, cell {:.2}, sound {:.2} {:?}, mended {} times, compelled {:.2}, away {:.0} h", p.name(), s.status(*i), p.need.company, d.charge, d.health(), d.all().map(|(_, l)| l.grade).collect::<Vec<_>>(), d.past.iter().filter(|x| x.what == Change::Mended).count(), d.compelled(p.nature().temper.consc, p.nature().temper.agree), d.away);
                }
                let f = &s.lots[&(w.town, w.lot)];
                assert!(!s.able(*i) || f.open == (0.0, 24.0) && f.is_open(3.0), "{} is shut, and {} is sitting in it", f.name, p.name());
            }
        }
        eprintln!("{there} of {all}, and {works} times at the works");
        assert!(there * 10 > (all - works) * 8 && works * 3 < all, "{there} of {all}, and {works} times at the works");
        // and nobody else has to stay up for it
        for i in &desks {
            let w = s.p(*i).post.expect("a desk");
            for o in s.lots[&(w.town, w.lot)].staff.iter().filter(|o| !s.p(**o).made()) {
                assert!(s.p(*o).rota.is_none_or(|r| r.to - r.from < 14.0), "{} never gets home", s.p(*o).name());
            }
        }
    }

    /// Cells run down and are seen to; and whoever has nobody to see to it stops where it is, and is found by somebody.
    #[test]
    fn current_and_not_bread() {
        let mut s = world(5);
        let id = one(&mut s, Class::Basic);
        let d = |s: &Society| s.p(id).droid.clone().expect("made");
        let ph = s.p_mut(id).pheno();
        let was = d(&s).charge;
        super::super::mind::spend(s.p_mut(id), &ph, Goal::Work, 10.0);
        let one_day = was - d(&s).charge;
        assert!((0.2..0.45).contains(&one_day) && d(&s).away == 0.0, "{one_day}");
        super::super::mind::spend(s.p_mut(id), &ph, Goal::Stroll, 5.0);
        assert!(d(&s).away == 5.0);
        super::super::mind::spend(s.p_mut(id), &ph, Goal::Charge, 2.0);
        assert!(d(&s).charge > 0.95);
        // what it has not been doing for a day pulls at it harder than anything
        let pull = |s: &Society, away: f32| { let mut p = s.p(id).clone(); p.role = Role::Clerk; p.droid.as_mut().expect("made").away = away; p.droid.as_mut().expect("made").owner = 40; let m = super::super::mind::Moment { hour: 3.0, ..Default::default() }; let t = s.nets[2].think(super::super::mind::senses(&p, &ph, &s.clock, &m)); super::super::mind::weigh(&p, &ph, &s.clock, &m, &t).iter().find(|g| g.0 == Goal::Work).expect("work").1 };
        assert!(pull(&s, 24.0) > pull(&s, 0.0) + 0.5);
        // a head by itself lasts for weeks
        let mut head = d(&s);
        head.take(Seat::Torso);
        (head.charge, head.on) = (1.0, true);
        head.pass(Goal::Rest, 24.0 * 14.0);
        assert!(head.on && head.charge > 0.2);
        // ---- and to the end of it
        super::super::mind::spend(s.p_mut(id), &ph, Goal::Stroll, 90.0);
        assert!(!d(&s).on && d(&s).charge == 0.0 && !s.p(id).body.conscious() && s.p(id).alive() && s.p(id).put());
        let (mood, need) = (s.p(id).mood, s.p(id).need);
        super::super::mind::spend(s.p_mut(id), &ph, Goal::Rest, 50.0);
        assert!(s.p(id).mood == mood && s.p(id).need == need, "nobody was in");
        s.drop_errand(id);
        s.next(id);
        let at = s.p(id).at;
        s.advance(s.clock.t + 20.0 * HOUR);
        // (one night in twenty somebody comes by who has a lead with them. Then it is up and about by now)
        eprintln!("twenty hours later: on {}, {:?}, {} | {:?}", d(&s).on, d(&s).berth, s.status(id), d(&s).past.last());
        if !d(&s).on {
            assert!(s.p(id).at == at && s.errands[id as usize].as_ref().is_some_and(|e| e.lot.is_none()), "somebody has moved it");
            s.wake(id, 40);
            assert_eq!(d(&s).past.last().map(|p| (p.what, p.by)), Some((Change::Woken, 40)));
        }
        assert!(d(&s).on && s.p(id).body.conscious() && !s.p(id).put() && d(&s).past.last().is_some_and(|p| p.what == Change::Woken));
    }

    /// They are made, given, set to work, sold, set free and taken to pieces, and through all of it every list there is says the
    /// same thing.
    #[test]
    fn from_hand_to_hand() {
        let mut s = world(5);
        let id = one(&mut s, Class::Fembot);
        let town = s.p(id).town;
        in_order(&s);
        assert!(s.purse_of(id, None) == Some(id) && !s.p(id).tireless());
        let who: Vec<Id> = s.mortals(town as usize).filter(|i| { let p = s.p(*i); p.adult(&s.clock) && p.home.is_some() && p.partner > PLAYER && p.role != Role::Stock }).take(2).collect();
        let (a, b) = (who[0], who[1]);
        s.give_android(id, a);
        in_order(&s);
        let p = s.p(id);
        assert!(p.role == Role::Servant && p.tireless() && p.home.map(|h| (h.town, h.lot)) == s.p(a).home.map(|h| (h.town, h.lot)) && p.house == Some(s.p(a).class()));
        assert_eq!((s.androids_of(a).contains(&id), s.purse_of(id, None)), (true, Some(a)));
        // hired out, and what it earns is theirs
        let shop = (0..s.land.towns[town as usize].lots.len() as u16).map(|l| (town, l)).find(|l| s.lots.get(l).is_some_and(|f| f.owner > PLAYER && f.owner != a && folk::sells(f.trade) && f.coins > 5.0)).expect("a shop");
        s.post_android(id, shop, Role::Keeper);
        in_order(&s);
        assert!(s.lots[&shop].staff.contains(&id) && s.p(id).post.is_some_and(|w| (w.town, w.lot) == shop) && s.lots[&shop].open == (0.0, 24.0));
        s.lots.get_mut(&shop).expect("there").coins = 500.0;
        let (had, e) = (s.p(a).coins, s.errands[id as usize].clone().expect("something to do"));
        s.toil(id, &Errand { goal: Goal::Work, lot: Some(shop), ..e.clone() }, 8.0);
        assert!(s.p(a).coins > had && s.p(id).coins == 0.0);
        // but nobody pays for what is their own
        let mine = Errand { goal: Goal::Work, lot: Some(shop), ..e };
        s.lots.get_mut(&shop).expect("there").owner = a;
        let had = s.p(a).coins;
        s.toil(id, &mine, 8.0);
        assert!(s.p(a).coins == had && s.p(id).mood.anger < 0.5);
        // sold
        s.p_mut(b).coins = 100.0;
        assert!(!s.sell_android(id, b, 150.0) && s.sell_android(id, b, 80.0));
        in_order(&s);
        assert!((s.p(b).coins - 20.0).abs() < 1e-3 && (s.p(a).coins - had - 80.0).abs() < 1e-3 && s.p(id).droid.as_ref().is_some_and(|d| d.owner == b && d.past.iter().any(|p| p.what == Change::Sold && p.by == b)));
        // to a library, and it belongs to that
        if let Some(l) = (0..s.land.towns[town as usize].lots.len() as u16).map(|l| (town, l)).find(|l| s.lots.contains_key(l) && civic(s.arch(*l))) {
            s.assign_android(id, l, Role::Clerk);
            in_order(&s);
            assert!(s.p(id).droid.as_ref().is_some_and(|d| d.owner == 0 && d.firm == Some(l)) && s.purse_of(id, Some(l)).is_none());
        }
        // its own, in the end, for a while
        s.free_android(id, b);
        in_order(&s);
        assert!(!s.p(id).tireless() && s.purse_of(id, None) == Some(id) && s.p(id).tie(b).is_some_and(|t| t.like > 0.3));
        let v = s.scrap_android(id, 0);
        in_order(&s);
        assert!(v.len() == 6 && v.iter().all(|l| l.limb.soul == 0) && !s.p(id).alive() && !s.towns[town as usize].folk.contains(&id));
        assert!(everyone(&s).all(|p| p.id != id));
    }

    /// When somebody dies who had one, it goes to whoever has the rest; and where there is nobody, to the town.
    #[test]
    fn what_becomes_of_it() {
        let mut s = world(5);
        let town = { let id = one(&mut s, Class::Nandroid); s.p(id).town as usize };
        let grown = |s: &Society, i: Id| s.p(i).adult(&s.clock) && s.p(i).role != Role::Stock && s.p(i).home.is_some();
        let wed = s.mortals(town).find(|i| grown(&s, *i) && s.p(*i).partner > PLAYER && s.p(s.p(*i).partner).alive()).expect("a married person");
        let alone = s.mortals(town).find(|i| grown(&s, *i) && s.p(*i).partner == 0 && s.p(*i).children.is_empty()).expect("a single person");
        for (who, heir) in [(wed, s.p(wed).partner), (alone, 0)] {
            let at = s.middle(town as u16);
            let id = s.make_android(&Draft::new(Class::Nandroid, Role::Servant, town as u16, METRO), at);
            s.give_android(id, who);
            s.die(who, "a cough", 0);
            in_order(&s);
            let d = s.p(id).droid.as_ref().expect("made");
            assert!(s.p(id).alive() && d.owner == heir && (heir != 0 || d.firm.is_some() || s.keeper(town as u16).is_none()), "{:?} {:?}", d.owner, d.firm);
        }
        // and whoever moves takes theirs along
        let id = everyone(&s).find(|p| p.role == Role::Servant && p.droid.as_ref().is_some_and(|d| d.owner > PLAYER) && !s.live.contains(&p.id)).expect("a servant").id;
        let owner = s.p(id).droid.as_ref().expect("made").owner;
        let to = s.land.history.living().find(|p| p.id != s.p(id).town && p.culture < 9 && s.souls(p.id as usize) > 30).expect("another town").id;
        let all = s.household(owner);
        s.remove_to(&all, to, "they wanted to see somewhere else");
        in_order(&s);
        assert!(s.p(id).town == to && s.p(id).home.map(|h| h.lot) == s.p(owner).home.map(|h| h.lot).or(s.p(id).home.map(|h| h.lot)));
    }

    /// A head stands on a shelf. Nobody takes it off by looking away: not for an hour, not for a day; and if somebody has
    /// carried it off meanwhile it is where they put it.
    #[test]
    fn a_head_on_a_shelf_is_there_tomorrow() {
        let mut st = Stage::new(world(5), floor());
        let id = one(&mut st.soc, Class::Nandroid);
        let body = st.soc.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso).expect("a body");
        assert!(body.on.iter().all(|l| l.is_some()));
        // (a shelf, a metre and a half up, with nothing under it that anybody could stand on)
        let shelf = Vec3::new(5.31, 65.52, 5.27);
        st.put_android(id, Berth::Set(77, 0), shelf);
        let there = |st: &Stage, id: Id, at: Vec3| (Vec3::from(st.soc.whereabouts(id)) - at).length() < 1e-3;
        assert!(there(&st, id, shelf) && st.soc.p(id).gait() == 0.0);
        st.embody(id);
        let a = st.get(id).expect("in sight");
        assert!((a.pos - shelf).length() < 1e-3 && a.anchored && a.put && a.go == droid::Go::Not && a.hands == 0 && a.tall < 0.7, "{:?} {}", a.pos, a.tall);
        st.glance_for_test();
        for _ in 0..200 {
            st.sit_in(0.05);
        }
        assert!((st.get(id).expect("still").pos - shelf).length() < 1e-3);
        st.dismiss(id);
        let now = st.soc.clock.t;
        st.soc.advance(now + 26.0 * HOUR);
        assert!(there(&st, id, shelf) && st.soc.p(id).droid.as_ref().is_some_and(|d| d.on), "{:?}", st.soc.whereabouts(id));
        st.embody(id);
        assert!((st.get(id).expect("in sight").pos - shelf).length() < 1e-3);
        st.dismiss(id);
        // ---- in somebody's bag, it is wherever they are, and nobody can see it
        let who = (20..9000).find(|i| st.soc.p(*i).alive() && !st.soc.p(*i).made() && st.soc.p(*i).adult(&st.soc.clock)).expect("somebody");
        st.put_android(id, Berth::Bagged(who), shelf);
        assert_eq!(st.soc.whereabouts(id), st.soc.whereabouts(who));
        st.embody(id);
        assert!(st.get(id).is_none());
        // ---- and on the ground, somewhere else
        let grass = Vec3::new(20.5, 64.0, -3.5);
        st.put_android(id, Berth::Free, grass);
        st.soc.advance(now + 30.0 * HOUR);
        assert!(there(&st, id, grass) && st.soc.p(id).put());
        // with a body under it again it goes about its business
        st.soc.p_mut(id).droid.as_mut().expect("made").fit(body, Seat::Torso).expect("it fits");
        st.refit(id);
        assert!(!st.soc.p(id).put() && st.soc.p(id).gait() > 0.5);
        st.soc.advance(now + 60.0 * HOUR);
        assert!(!there(&st, id, grass), "it has not moved an inch");
    }

    /// Something comes off somebody who is walking down the street, in front of everybody: what they can do is what is left.
    #[test]
    fn with_what_is_left() {
        let mut st = Stage::new(world(5), floor());
        let id = one(&mut st.soc, Class::Fembot);
        st.put_here(id, Vec3::new(8.5, 64.0, 8.5));
        let whole = st.get(id).expect("there").tall;
        let key = st.get(id).expect("there").look_key;
        let d = |st: &mut Stage, s: Seat| st.soc.p_mut(id).droid.as_mut().expect("made").take(s).expect("it was there");
        let leg = d(&mut st, Seat::LegL);
        st.refit(id);
        let a = st.get(id).expect("there");
        assert!(a.go == droid::Go::Hop && a.quick < 0.6 && !a.put && a.look_key != key);
        d(&mut st, Seat::LegR);
        st.refit(id);
        assert!(st.get(id).is_some_and(|a| a.go == droid::Go::Drag && a.hands == 2 && !a.put));
        d(&mut st, Seat::ArmL);
        d(&mut st, Seat::ArmR);
        st.refit(id);
        let at = st.get(id).expect("there").pos;
        assert!(st.get(id).is_some_and(|a| a.put && a.hands == 0 && a.go == droid::Go::Not));
        for _ in 0..100 {
            st.glance_for_test();
            st.sit_in(0.05);
        }
        assert!(st.get(id).is_some_and(|a| (a.pos - at).length() < 0.05 && a.plan.len() == 1), "it goes about on nothing");
        assert_eq!(st.soc.p(id).body.legs(), [0.0, 0.0]);
        st.soc.p_mut(id).droid.as_mut().expect("made").fit(leg, Seat::LegR).expect("it goes in on the other side");
        st.refit(id);
        assert!(st.get(id).is_some_and(|a| !a.put && a.go == droid::Go::Hop && a.tall > whole * 0.8 && !a.anchored));
        // ---- the switch at the back of the neck
        st.soc.switch_android(id, false, PLAYER);
        st.refit(id);
        for _ in 0..60 {
            st.glance_for_test();
            st.sit_in(0.05);
        }
        let a = st.get(id).expect("there");
        assert!(a.put && a.vel.length() < 0.01 && a.say.is_none() && a.react.is_none() && !st.soc.p(id).body.conscious());
    }

    /// In a real street, seen by somebody, they are there: at their counters and doors, upright, and not in the walls.
    #[test]
    fn they_live_there() {
        let mut st = Stage::new(world(5), Default::default());
        let s = &st.soc;
        let (town, _) = s.land.history.living().filter(|p| p.culture == KURO && p.kind == Size::Town).map(|p| (p.id, s.towns[p.id as usize].folk.len())).max_by_key(|q| q.1).expect("a town of theirs");
        let at = s.middle(town);
        lay(&st, at, 4);
        (st.you.pos, st.you.eye) = (Vec3::from(at), Vec3::from(at) + Vec3::Y * 1.6);
        for _ in 0..12 {
            st.muster();
        }
        let v: Vec<Id> = st.live.iter().flatten().map(|a| a.id).filter(|i| st.soc.p(*i).made()).collect();
        assert!(v.len() > 3, "{} of them in the middle of {}", v.len(), st.soc.land.history.places[town as usize].name);
        for _ in 0..240 {
            st.tick(0.05);
            assert!(v.iter().filter_map(|i| st.get(*i)).all(|a| !flesh(a.act)), "somebody yawns who has never been tired");
        }
        let mut up = 0;
        for i in &v {
            let Some(a) = st.get(*i) else { continue };
            let p = st.soc.p(*i);
            let d = p.droid.as_ref().expect("made");
            assert!(a.pos.is_finite() && a.go == d.go() && (a.tall - d.tall()).abs() < 1e-3, "{}", p.name());
            assert!(!matches!(a.react, React::Down { .. }) && a.stance != Stance::Lie, "{} is lying down: {:?}", p.name(), a.react);
            up += 1;
        }
        assert!(up > 2);
        eprintln!("{up} of them; {:?}", v.iter().filter_map(|i| st.get(*i).map(|_| st.soc.status(*i))).take(8).collect::<Vec<_>>());
    }

    /// Whoever takes up another's life takes over what was theirs, and the arm that was once theirs is still that arm.
    #[test]
    fn every_number_changes_places() {
        let mut st = Stage::new(world(5), floor());
        let s = &mut st.soc;
        s.people[1].died = None;
        let id = one(s, Class::Nandroid);
        let town = s.p(id).town;
        let who = s.mortals(town as usize).find(|i| s.p(*i).adult(&s.clock) && s.p(*i).home.is_some() && s.p(*i).role != Role::Stock).expect("somebody");
        s.give_android(id, who);
        let yours = one(s, Class::Basic);
        s.give_android(yours, PLAYER);
        let arm = |first: Id| { let mut l = Limb::new(Class::Labor, 0, Seat::ArmL, 9); l.first = first; Stack::part(Lump::from(l)) };
        let _ = s.p_mut(40).bag.add(arm(who));
        let lot = *s.lots.keys().min().expect("a lot");
        let _ = s.lots.get_mut(&lot).expect("there").stock.add(arm(PLAYER));
        if let Some(d) = s.p_mut(id).droid.as_deref_mut() {
            d.remember(Past { when: 1.0, what: Change::Fitted, seat: Some(Seat::ArmL), limb: arm(who).lump.map(|l| l.limb), by: who });
            d.berth = Berth::Held(who);
            d.limbs[0].as_mut().expect("an arm").first = who;
        }
        st.drop_at(arm(who), Vec3::new(1.5, 64.2, 1.5), Vec3::ZERO);
        st.chests.insert((1, 2, 3), { let mut b = super::super::item::Bag::sized(3); let _ = b.add(arm(who)); b });
        let ghost = st.soc.people.len() as Id;
        st.inhabit(who);
        let s = &st.soc;
        let first = |b: &super::super::item::Bag| b.iter().find_map(|s| s.lump.as_ref().filter(|l| l.limb.seed == 9)).map(|l| l.limb.first);
        let d = s.p(id).droid.as_ref().expect("made");
        assert_eq!((d.owner, d.berth, d.limbs[0].map(|l| l.first), d.past.last().map(|p| (p.by, p.limb.map(|l| l.first)))), (PLAYER, Berth::Held(PLAYER), Some(PLAYER), Some((PLAYER, Some(PLAYER)))));
        assert!(d.head.soul == id && s.p(yours).droid.as_ref().is_some_and(|d| d.owner == ghost));
        assert_eq!((first(&s.p(40).bag), first(&s.lots[&lot].stock)), (Some(PLAYER), Some(ghost)));
        assert_eq!((st.things.last().and_then(|t| t.stack.lump.as_ref()).map(|l| l.limb.first), first(&st.chests[&(1, 2, 3)])), (Some(PLAYER), Some(PLAYER)));
        // (and nobody wakes as one of them)
        let n = st.soc.people.len();
        st.inhabit(id);
        assert!(st.soc.people.len() == n && st.soc.p(id).made());
    }
}
