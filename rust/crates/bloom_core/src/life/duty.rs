//! What somebody is for, and how hard that pulls.
//!
//! Whoever was made was made for something, and there is a governor in there that does not forget what. It is not a voice
//! and it is not an order. It is more like having left the stove on. While they are at it there is nothing to be felt;
//! an hour after they have been called away it is there, and by the evening there is room for little else (`Droid::pull`).
//! What holds against it is what holds anybody: whom they are with, and what they think of them (`Society::torn`). So a
//! librarian may be talked out of her library, and be glad of the air, and say so; and say, a little later, that she only
//! wondered who was at the desk; and in the middle of a sentence on a hillside turn round and go back.
//!
//! Nothing sends them. The governor puts a weight on one side of the scales (`mind::weigh`), and with a loose one, or
//! none to speak of, there is hardly any weight.
//!
//! The rest is what a day of it comes to: what a shift is worth, to whom, and what it wears off (`shift`); the street at
//! night, errands, a socket to stand at, and what happens to whoever does not find one in time; and those they live among,
//! who are kind to them, or careless, or not kind at all, or are out of work because of them. The small jobs themselves
//! are in `chores.rs`.

use super::chores::{self, Chore, Frame, Row, IDLE, ROWS};
use super::estate::Place;
use super::folk;
use super::item::{goods, Stack, What, CELL};
use super::live::*;
use super::made::{self, strain, Draft};
use super::med::Part;
use super::mind::{Errand, Goal};
use super::person::*;
use super::person::Id;
use super::society::{serves, News, Society};
use super::stage::*;
use super::tidings::Tone;
use super::trade::civic;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::body::wardrobe::{self, Garment, Outfit};
use crate::civ::arch::{self, Cat, *};
use crate::civ::land::Land;
use crate::civ::style::{DEEP, KURO, METRO};
use crate::civ::town::ROAD;
use crate::color::Rgb;
use crate::droid::{book, Berth, Change, Class, Droid, Go, Past, Seat};
use crate::life::item::How;
use crate::rng::{hash, hash01, Rng};
use crate::time::{Clock, DAY, HOUR};
use crate::world::props::p;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

// ---------------------------------------------------------------------------------------- the pull

impl Droid {
    /// How hard what it is for pulls at it just now, in the units things are wanted in (`mind::weigh`): next to nothing
    /// while it is at it, a good deal after a morning, and more with every hour for two days.
    pub fn pull(&self, consc: f32, agree: f32) -> f32 {
        let h = self.away.clamp(0.0, 48.0);
        // (a body that was drawn for one thing has something of its own in it that wants to, whoever sits on top of it)
        let body = if self.class() != Class::Misc && self.torso.is_some_and(|t| t.class == Class::Misc) { 0.28 } else { 0.0 };
        (self.compelled(consc, agree) + body).min(1.0) * (0.30 + 1.05 * (1.0 - (-h / 8.0).exp()) + 0.010 * h)
    }
    /// How much of such work it gets done in an hour, against somebody with two hands and nothing the matter with them.
    pub fn gets_done(&self, role: Role) -> f32 {
        use Role::*;
        let able = crate::droid::Able { deft: self.handy(), ..self.able() };
        let built = self.torso.is_some_and(|t| t.model().jobs.contains(&role)) && (able.hands > 0 || self.does_without());
        let hands = match able.hands { 0 if built => 0.75, 0 => 0.12, 1 => 0.62, _ => 1.0 };
        let sound = 0.35 + 0.65 * self.health();
        let v = match role {
            // what is heavy
            Porter | Labourer | Miner | Mason | Builder | Woodcutter | Farmer | Shipwright | Smith | Gravedigger | Butcher => (0.22 + 0.78 * able.lift.max(if built { 0.9 } else { 0.0 }).powf(0.5)) * hands,
            // what is small
            Tailor | Weaver | Jeweller | Barber | Apothecary | Medic | Scientist | Printer | Glazier | Potter | Painter | Mechanic | Engineer | Carpenter => (0.2 + 0.8 * able.deft.min(1.6)) * hands,
            // what goes on wheels, or on foot
            Courier | Trader | Explorer | Caretaker | Gardener => (0.35 + 0.65 * able.speed.min(1.5)) * hands.max(0.4),
            // and what is mostly a matter of being there
            _ => 0.45 + 0.55 * hands * able.deft.clamp(0.4, 1.2),
        };
        (v * sound * if built { 1.15 } else { 1.0 }).clamp(0.05, 2.6)
    }
    /// Is it on a body that never had hands to do its work with: brushes, a tank, four feet? (Whoever had them and has them no longer
    /// is another matter.)
    pub fn does_without(&self) -> bool {
        self.torso.is_some_and(|t| { let m = t.model(); !m.arms || m.gear != book::Gear::Legs })
    }
    /// And how hard it is for one that is somebody's to get up and leave its place, for anything that nobody has told it to do.
    /// A thing can be wished for all night long, and there is the desk. With a loose governor it is only a desk.
    pub fn tether(&self, consc: f32, agree: f32) -> f32 {
        if self.owned() { (1.95 * self.compelled(consc, agree)).min(1.5) } else { 0.0 }
    }
}
/// Is that something one gets up and goes somewhere for, on one's own account?
pub(super) fn leaves_for(g: Goal) -> bool {
    matches!(g, Goal::Chat | Goal::Visit | Goal::Fun | Goal::Read | Goal::Worship | Goal::Stroll | Goal::Revel | Goal::Busk | Goal::Mourn | Goal::Solitude)
}
/// Is there a day of such work in the table? Whoever is there to be looked at, or listened to, does what such people do; and
/// so does whoever is out on the land, or puts walls up.
pub(super) fn by_the_table(role: Role) -> bool {
    !matches!(role, Role::Dancer | Role::Actor | Role::Minstrel | Role::Priest | Role::Teacher | Role::Gladiator | Role::Trainer | Role::Farmer | Role::Herder | Role::Fisher | Role::Builder | Role::Explorer)
}

/// Which way somebody is being pulled, and what holds them where they are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tug {
    pub pull: f32,
    pub hold: f32,
    /// since it last did what it is for
    pub hours: f32,
    /// and where that would be
    pub place: Option<Place>,
}
impl Tug {
    /// 0 it is thinking of something else .. 1 it has crossed its mind .. 2 it will not leave its mind .. 3 it cannot stay.
    pub fn level(&self) -> u8 {
        let k = self.pull / self.hold.max(0.05);
        if self.hours < 0.7 || k < 0.52 { 0 } else if k < 0.76 { 1 } else if k < 1.0 { 2 } else { 3 }
    }
}

/// What it has done since midnight, for whoever keeps count; and it does.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tally {
    /// how many of each line of the table
    pub n: Vec<f32>,
    /// hours of nothing at all
    pub nothing: f32,
    /// what somebody else has had for it, if that is the player
    pub earned: f32,
}
impl Tally {
    /// How many there have been of such a job: which line of the table.
    pub fn of(&self, row: u8) -> f32 {
        self.n.get(row as usize).copied().unwrap_or(0.0)
    }
    pub fn all(&self) -> f32 {
        self.n.iter().enumerate().filter(|(i, _)| *i != IDLE as usize).map(|v| v.1).sum()
    }
    /// What there was most of, if there was more than one of it.
    fn most(&self) -> Option<(usize, f32)> {
        self.n.iter().copied().enumerate().filter(|(i, v)| *v >= 1.5 && tale(*i).is_some()).max_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// The same, as it would say it itself: which of six ways of putting things (`way`).
    fn said(&self, way: usize, r: &mut Rng) -> Option<String> {
        let (row, n) = self.most()?;
        let s = Slots { what: tale(row)?.into(), you: number(n.round() as u32), hours: self.nothing, ..Default::default() };
        // (there is not always a word about the hours of nothing to be had: there may have been none)
        let v: Vec<&&str> = Says::Day.lines(way).iter().filter(|l| self.nothing >= 0.75 || !l.contains("{hours}")).collect();
        Some(s.fill(if v.is_empty() { "{You} {what}." } else { **r.pick(&v) }))
    }
    /// All of it in one sentence: "Eleven books, two floors, and six hours of nothing."
    pub fn told(&self) -> String {
        let mut n: Vec<(&str, f32)> = vec![];
        for (i, v) in self.n.iter().enumerate() {
            let Some(w) = tale(i) else { continue };
            match n.iter_mut().find(|x| x.0 == w) { Some(x) => x.1 += v, None => n.push((w, *v)) }
        }
        n.retain(|x| x.1 >= 0.5);
        n.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut v: Vec<String> = n.iter().take(3).map(|x| so_many(x.1.round().max(1.0) as u32, x.0)).collect();
        if self.nothing >= 0.75 {
            v.push(format!("{} of nothing", hours(self.nothing)));
        }
        let Some(last) = v.pop() else { return String::new() };
        super::talk::cap(&if v.is_empty() { format!("{last}.") } else { format!("{}, and {last}.", v.join(", ")) })
    }
}

/// How people are with something that belongs to them and has a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Manner { Kind, Fair, Careless, Cruel }
impl Manner {
    /// How somebody is with one of those who are theirs, or would be with any of them: by what they make of it (`clockwork::regard`), by how
    /// loose their hand is, and by how much they keep in mind. (That they have had it for years makes nobody any kinder to it.)
    pub fn of(s: &Society, who: Id, it: Option<Id>) -> Manner {
        let q = s.p(who);
        if who == PLAYER {
            // (what the player is like is written on nobody's face. It goes by what it has had from them)
            let (like, fear) = it.and_then(|i| s.p(i).tie(PLAYER)).map_or((0.0, 0.0), |t| (t.like, t.fear));
            return if fear > 0.4 && like < -0.2 { Manner::Cruel } else if like > 0.35 { Manner::Kind } else { Manner::Fair };
        }
        let t = q.nature().temper;
        let has = |w: &str| q.has_tag(w) as u8 as f32;
        let known = it.and_then(|i| q.tie(i)).map_or(0.0, |t| t.known);
        let warm = super::clockwork::regard(s, who, it).0 + 0.25 * (1.0 - known);
        let hand = 0.9 * t.aggro + 0.2 * (has("hot-tempered") + has("cruel")) + 0.12 * has("greedy");
        if hand - 0.8 * warm > 0.72 {
            Manner::Cruel
        } else if warm + 0.2 * has("generous") > 0.41 {
            Manner::Kind
        } else if t.consc < 0.36 || has("careless") + has("messy") + has("daydreamer") > 0.0 {
            Manner::Careless
        } else {
            Manner::Fair
        }
    }
}

/// Something has been turned over to somebody out of doors, or in somebody else's house: where, for how long and why.
struct Sent {
    lot: Option<Place>,
    to: [f32; 3],
    hours: f32,
    why: &'static str,
}

/// Places that are the town's, and in the street more than under a roof.
fn out_of_doors(a: u16) -> bool {
    matches!(arch::kin(a), TOWN_HALL | TOILETS | TRAM_STOP | MONUMENT | WELLHOUSE | PLAYGROUND | PARK | STATION | GATEHOUSE | POST_OFFICE | WATCH_HOUSE | FIRE_STATION | GENERATOR | MARKET_HALL | GRAVEYARD | GARAGE | TENEMENT | APARTMENTS | CAPSULE | SKYSCRAPER | LODGING)
}
/// Is it drawn for the road, and not for a room?
fn goes_out(d: &Droid, role: Role) -> bool {
    d.torso.is_some_and(|t| t.model().jobs.contains(&role) && (t.model().gear.rolls() || t.model().gear == book::Gear::Paws))
}

impl Society {
    /// What pulls at it, and what keeps it where it is. Nothing, for whoever was born.
    pub fn torn(&self, id: Id) -> Option<Tug> {
        let q = self.p(id);
        let d = q.droid.as_ref().filter(|_| q.alive())?;
        let t = q.nature().temper;
        let place = q.post.or(q.home).map(|w| (w.town, w.lot)).filter(|l| self.land.towns.get(l.0 as usize).is_some_and(|t| (l.1 as usize) < t.lots.len()) && self.land.stands(*l));
        let with = q.follows;
        let mut pull = d.pull(t.consc, t.agree);
        if place.is_none() || q.role == Role::None {
            // (it has the itch, and nowhere to take it)
            pull *= 0.25;
        }
        if with != 0 && d.owner == with {
            // whoever has the papers says where it belongs, and they are here
            pull *= 0.28;
        }
        let hold = if with == 0 { 0.45 } else {
            let (like, trust, fear) = q.tie(with).map_or((0.0, 0.0, 0.0), |t| (t.like, t.trust, t.fear));
            // it has said that it would come, and it would like to see what there is
            0.30 + 0.55 * like + 0.32 * trust + 0.12 * fear + 0.26 * (t.novelty - 0.4) + 0.12 * q.has_tag("loyal") as u8 as f32 + 0.10 * d.dread
        };
        Some(Tug { pull, hold: hold.max(0.12), hours: d.away, place })
    }
    /// Is it somewhere that it cannot stay any longer, on some errand of its own?
    pub(super) fn homesick(&self, id: Id, g: Option<Goal>) -> bool {
        if g.is_none_or(|g| chores::at_work(g) || matches!(g, Goal::Charge | Goal::Report | Goal::Hide | Goal::Captive | Goal::Build)) {
            return false;
        }
        self.p(id).tireless() && self.torn(id).is_some_and(|t| t.place.is_some_and(|l| l.0 == self.p(id).town) && t.level() == 3)
    }
    /// Is that one of the people who may tell it what to do: whoever has the papers, whoever they are married to, or a child of theirs;
    /// whoever keeps the place that it belongs to; and whoever works there as well? (How far that goes with each of them: `sayso`.)
    pub fn has_the_say(&self, who: Id, id: Id) -> bool {
        self.rank_with(who, id) >= super::sayso::Rank::Work
    }
    /// The name of a place, as one says it: "the library", "Tanaka's bakery".
    pub fn house_of(&self, l: Place) -> String {
        let n = self.lots.get(&l).map_or("", |f| f.name.as_str());
        if n.is_empty() { "the place".into() } else if n.starts_with(char::is_lowercase) && !n.starts_with("the ") { format!("the {n}") } else { n.to_string() }
    }
    /// Is that where somebody lives? Whoever is kept at a library is kept there, and does not live there.
    pub fn is_home(&self, id: Id, lot: Option<Place>) -> bool {
        lot.is_some_and(|l| self.p(id).home.is_some_and(|h| (h.town, h.lot) == l) && (!self.p(id).made() || self.land.towns.get(l.0 as usize).is_some_and(|t| (l.1 as usize) < t.lots.len()) && ARCHES[self.arch(l) as usize].cat == Cat::Home))
    }

    // ------------------------------------------------------------- what a shift comes to

    /// So many of such a job have been done. It is worth something to whoever did them, or it is not.
    pub(super) fn did(&mut self, id: Id, row: u8, n: f32) {
        let t = self.done.entry(id).or_default();
        if t.n.len() < ROWS.len() {
            t.n.resize(ROWS.len(), 0.0);
        }
        t.n[row as usize] += n;
        let r = &ROWS[row as usize];
        let q = self.p_mut(id);
        for (k, v) in r.good {
            q.need.add(k, v * n);
        }
        if r.vacant() {
            // (there is nothing in that to be proud of)
            return;
        }
        let t = q.pheno().temper;
        let Some(d) = &q.droid else { return };
        // what the head was meant for; and whether that is a head's own body it is looking down at
        let right = if d.model().jobs.contains(&q.role) { 1.0 } else { 0.35 } - if rides(q) { 1.3 } else { 0.0 };
        q.need.add("purpose", 0.004 * n);
        if right > 0.0 {
            q.mood.add("pride", 0.006 * n * right * (0.3 + t.consc));
        } else {
            q.mood.add("shame", -0.004 * n * right * (0.3 + t.neuro));
            q.mood.add("sadness", -0.002 * n * right);
        }
    }
    /// Time has gone by, and that is all that can be said of it.
    pub(super) fn nothing(&mut self, id: Id, hours: f32) {
        self.done.entry(id).or_default().nothing += hours;
        let q = self.p_mut(id);
        let t = q.pheno().temper;
        q.mood.add("boredom", hours * 0.05 * (0.2 + 0.6 * t.novelty + 0.5 * t.extra));
    }
    /// What it has done since midnight.
    pub fn tally(&self, id: Id) -> Option<&Tally> {
        self.done.get(&id)
    }
    /// The same, for whoever has it and would like to know.
    pub fn so_far_today(&self, id: Id) -> String {
        self.done.get(&id).map_or(String::new(), |t| t.told())
    }
    /// It has been at work somewhere, and somebody else has had the money. (Only the player is told how much; the others know.)
    pub(super) fn brings_in(&mut self, id: Id, to: Id, n: f32) {
        if to == PLAYER && n > 0.0 && self.p(id).made() {
            self.done.entry(id).or_default().earned += n;
        }
    }

    /// Hours at work, wherever they were put in. What there is to do is reckoned by the table; in sight it has done it with
    /// its own hands, and only what comes of it for everybody else is to be seen to. (What the shop makes of it, and who
    /// has the wage, is `toil`.)
    pub(super) fn shift(&mut self, id: Id, lot: Option<Place>, hours: f32) {
        let q = self.p(id);
        let (role, Some(f)) = (q.role, Frame::of(q)) else { return };
        let hour = self.clock.hour();
        if !self.live.contains(&id) && hours > 0.0 {
            let v: Vec<(usize, f32)> = ROWS.iter().enumerate().filter(|(_, r)| r.suits(&f) && !matches!((r.out, lot.is_none()), (chores::Out::In, true) | (chores::Out::Street, false))).map(|(i, r)| (i, reckoned(r, role, hour))).filter(|x| x.1 > 0.0).collect();
            let all: f32 = v.iter().map(|x| x.1).sum();
            // (a game hour, in the seconds it takes)
            let secs = hours * 60.0 / self.pace.max(0.01) * 0.86;
            let mean: f32 = v.iter().map(|(i, w)| w / all.max(1e-3) * ROWS[*i].takes() / if f.hands > 0 { f.pace() } else { 1.0 }).sum();
            let n = secs / (mean + 3.0);
            for (i, w) in v {
                let k = n * w / all;
                if ROWS[i].vacant() {
                    self.nothing(id, k * ROWS[i].takes() * self.pace / 60.0);
                }
                if i != IDLE as usize {
                    self.did(id, i as u8, k * ROWS[i].times.0.max(1) as f32);
                }
            }
        }
        let k = self.p(id).droid.as_ref().map_or(0.0, |d| d.gets_done(role));
        let mut r = Rng::new(hash(self.seed, &[id as i64, (self.clock.t * 4.0) as i64, 0x5EE]));
        match lot {
            // ---- a house that somebody goes over with a cloth stands a good while longer
            Some(l) => {
                let cares = matches!(role, Role::Caretaker | Role::Servant | Role::Gardener | Role::Mason | Role::Painter | Role::Glazier | Role::Carpenter);
                let worn = self.land.care.read().get(&l).copied().unwrap_or_else(|| self.land.towns[l.0 as usize].lots[l.1 as usize].order.wear);
                if cares && worn > 2 && r.chance(0.0012 * hours * k) && !self.mending.iter().any(|m| m.0 == l) {
                    self.mending.push_back((l, worn.saturating_sub(6), super::build::Idea { why: "somebody has been over it with a bucket".into(), looks: 0.4, work: super::build::Work::Mend, ..Default::default() }));
                }
            }
            // ---- and what lies in the road is worth something by the hundredweight
            None => {
                let town = self.p(id).town as usize;
                self.towns[town].yard.put(super::yard::Stuff::Metal, 0.35 * hours * k);
                self.towns[town].alarm = (self.towns[town].alarm - if role.law() { 0.01 } else { 0.004 } * hours).max(0.0);
                if !self.live.contains(&id) && r.chance(0.035 * hours * k) {
                    let (i, n) = chores::swept_up(&mut r);
                    let _ = self.p_mut(id).bag.add(Stack::new(i, n));
                }
            }
        }
        if let Some(l) = lot {
            self.turns_out_its_bag(id, l);
        }
    }
    /// What it has picked up in the road is the property of the place it goes back to.
    fn turns_out_its_bag(&mut self, id: Id, l: Place) {
        let q = self.p(id);
        if !q.tireless() || q.role.armed() || q.post.is_none_or(|w| (w.town, w.lot) != l) || q.bag.iter().count() < 3 {
            return;
        }
        let found = |s: &Stack| !s.locked() && s.piece.is_none() && s.wear.is_none() && !matches!(s.def().kind, What::Weapon(_) | What::Ammo);
        let had: Vec<Stack> = self.p_mut(id).bag.slots.iter_mut().filter(|s| s.as_ref().is_some_and(found)).filter_map(|s| s.take()).collect();
        for s in had {
            // (coins go into the till, and the rest onto a shelf; and what there is no room for is not worth a quarrel)
            if s.id == super::item::COIN {
                let n = s.n as f32;
                match self.lots.get_mut(&l) { Some(f) if !civic(f.trade) => { f.coins += n; f.took += n } _ => self.towns[l.0 as usize].treasury += n }
            } else if let Some(f) = self.lots.get_mut(&l) {
                let _ = f.stock.add(s);
            }
        }
    }
    /// Use, by the hour: what it does all day comes off whatever it does it with, whether anybody is looking or not. (What
    /// comes off by merely going about is taken off at midnight: `night_of`.)
    pub(super) fn used_up(&mut self, id: Id, e: &Errand, hours: f32) {
        if !self.p(id).made() || !matches!(e.goal, Goal::Work | Goal::Guard | Goal::Build) {
            return;
        }
        let year = self.clock.year_days() as f32;
        let role = self.p(id).role;
        let mut r = Rng::new(hash(self.seed, &[id as i64, (self.clock.t * 4.0) as i64, 0x3EA5]));
        let Some(d) = self.p_mut(id).droid.as_deref_mut() else { return };
        let mut lost = 0;
        for s in Seat::ALL {
            if let Some(l) = d.limb_mut(s) {
                lost += l.worn(55.0 * (strain(role, s) - 0.15).max(0.0) * hours / (22.0 * year), &mut r);
            }
        }
        if lost > 0 {
            self.p_mut(id).refitted();
        }
    }
    /// What a day of it is worth to whoever has it, in coins: what somebody would be paid for getting so much done.
    pub fn worth_by_the_day(&self, id: Id) -> f32 {
        let q = self.p(id);
        q.droid.as_ref().map_or(0.0, |d| q.role.wage() * 21.0 / 8.0 * (0.6 + 0.8 * q.skill(q.role.skill())) * d.gets_done(q.role))
    }
    /// How likely it is that somebody sees by the morning that it has stopped, and does something about it.
    pub(super) fn looks_after(&self, id: Id) -> f32 {
        let Some(d) = &self.p(id).droid else { return 0.0 };
        if self.socket_for(id).is_none() {
            // (then it costs money: `has_a_cell_sent`)
            return 0.0;
        }
        match d.owner {
            0 if d.firm.is_some() => 0.8,
            0 => 0.05,
            PLAYER => 0.35,
            w => match Manner::of(self, w, Some(id)) { Manner::Kind => 0.97, Manner::Fair => 0.86, Manner::Careless => 0.45, Manner::Cruel => 0.25 },
        }
    }
    /// Somebody has paid for something that it has done. Whoever has the papers has the money; and if that is a place, its till
    /// has, or the town.
    pub(super) fn paid_for(&mut self, by: Id, n: f32) {
        if let Some(w) = self.purse_of(by, None) {
            self.p_mut(w).coins += n;
            self.brings_in(by, w, n);
            return;
        }
        let (town, firm) = (self.p(by).town, self.p(by).droid.as_ref().and_then(|d| d.firm));
        match firm.and_then(|l| self.lots.get_mut(&l)) { Some(f) if !civic(f.trade) => { f.coins += n; f.took += n } _ => self.towns[town as usize].treasury += n }
    }
    /// Is that errand simply being where it belongs, and seeing to whatever there is to be seen to?
    pub(super) fn at_its_own_place(&self, id: Id, e: &Errand) -> bool {
        let q = self.p(id);
        let own = q.post.map(|w| (w.town, w.lot));
        q.made() && !e.haste && e.lot.is_some() && e.lot == own && by_the_table(q.role)
    }
    /// Whoever belongs to somebody has nothing of their own. What one has about it that had saved up for a leg, or that somebody has
    /// given something to, is theirs who have the papers.
    pub(super) fn gives_it_up(&mut self, id: Id) {
        // (whoever has been brought to a scrap works has it in their pocket yet: behind the Intake there is one who has it out of that)
        if self.p(id).droid.as_deref().is_some_and(|d| d.berth.line().is_some()) { return; }
        if self.p(id).tireless() && self.p(id).coins > 0.0 {
            let n = std::mem::take(&mut self.p_mut(id).coins);
            self.paid_for(id, n);
        }
    }

    // ------------------------------------------------------------- out on the road

    /// Is there somewhere else it is wanted just now than at its own place? The road, a shop, somebody's door. (With dice of
    /// its own, so that nobody else's day is any different for it.)
    pub(super) fn sent_out(&mut self, id: Id) -> Option<Errand> {
        let q = self.p(id);
        let d = q.droid.as_ref().filter(|d| d.charge > 0.28)?;
        let (now, hour, town, role) = (self.clock.t, self.clock.hour(), q.town, q.role);
        let seed = self.seed ^ 0xD0771;
        let dice = move |k: i64| hash01(seed, &[id as i64, (now / 15.0) as i64, k]);
        let own = q.post.filter(|w| w.town == town).map(|w| (w.town, w.lot));
        let night = !(6.0..21.0).contains(&hour);
        let sent = if goes_out(d, role) && own.is_some_and(|l| out_of_doors(self.arch(l))) && dice(1) < if night { 0.88 } else { 0.42 } {
            self.next_stretch(id, night, &dice)
        } else if role == Role::Servant && own.is_some() && (8.0..19.5).contains(&hour) && d.able().stairs && dice(2) < 0.4 {
            self.short_of_something(id, &dice)
        } else if matches!(role, Role::Courier | Role::Trader) && own.is_some() && dice(3) < 0.6 {
            self.for_somebody(id, &dice)
        } else {
            None
        }?;
        let at = self.whereabouts(id);
        let arrive = now + self.journey(id, at, sent.to, Goal::Work, false);
        Some(Errand { goal: Goal::Work, lot: sent.lot, spot: u16::MAX, with: 0, set_out: now, arrive, until: arrive + sent.hours as f64 * HOUR, from: at, to: sent.to, why: sent.why.into(), task: 0, haste: false })
    }
    /// Some length of gutter; or, for whoever sees people home, where they come out.
    fn next_stretch(&self, id: Id, night: bool, dice: &dyn Fn(i64) -> f32) -> Option<Sent> {
        let q = self.p(id);
        let t = &self.land.towns[q.town as usize];
        let escort = matches!(q.role, Role::Guard | Role::Porter | Role::Courier);
        if escort && night {
            let v = &self.towns[q.town as usize].uses[Goal::Drinkup as usize];
            if let Some(l) = v.get((dice(4) * v.len() as f32) as usize).filter(|l| self.land.stands((q.town, **l))) {
                return Some(Sent { lot: None, to: self.entry((q.town, *l)), hours: 0.7 + dice(5), why: "somebody ought not to walk home by themselves" });
            }
        }
        let n = t.streets.len();
        for k in 0..6i64 {
            let s = t.streets.get((dice(10 + k) * n as f32) as usize % n.max(1))?;
            let (dx, dz) = (s.b[0] - s.a[0], s.b[1] - s.a[1]);
            let long = dx.hypot(dz).max(0.1);
            let (u, side) = (0.1 + 0.8 * dice(20 + k), if dice(30 + k) < 0.5 { -1.0 } else { 1.0 });
            let out = (s.half - 0.6).max(0.0) * side;
            let (x, z) = (s.a[0] + dx * u - dz / long * out, s.a[1] + dz * u + dx / long * out);
            if t.tile_at(x.floor() as i32, z.floor() as i32) != ROAD {
                continue;
            }
            return Some(Sent { lot: None, to: [x, self.land.level(x, z), z], hours: 0.8 + 1.4 * dice(40), why: if night { "there is nobody in the road now but what they have dropped" } else { "there is always more of it" } });
        }
        None
    }
    /// The larder is bare, and whoever has the house has the money.
    fn short_of_something(&self, id: Id, dice: &dyn Fn(i64) -> f32) -> Option<Sent> {
        let q = self.p(id);
        let d = q.droid.as_ref()?;
        let home = q.home.map(|h| (h.town, h.lot))?;
        if d.owner <= PLAYER || self.p(d.owner).coins < 14.0 || !self.lots.get(&home).is_some_and(|f| f.stock.iter().map(|s| chores::feeds(s) * s.n as f32).sum::<f32>() < 2.4) {
            return None;
        }
        let e = self.entry(home);
        let far = |l: &Place| { let o = self.entry(*l); (o[0] - e[0]).hypot(o[2] - e[2]) };
        let v = self.towns[q.town as usize].uses[Goal::Shop as usize].iter().map(|l| (q.town, *l)).filter(|l| matches!(self.arch(*l), GROCER | BAKERY | BUTCHER | GENERAL | MART | MARKET_HALL | DAIRY | FISHERY | NOODLES | STREETFOOD) && self.keeps_open(*l, self.clock.t + 10.0) && self.lots.get(l).is_some_and(|f| f.stock.iter().any(|s| chores::feeds(s) > 0.03)));
        let l = v.min_by(|a, b| (far(a) * (0.8 + 0.4 * dice(50 + a.1 as i64))).total_cmp(&(far(b) * (0.8 + 0.4 * dice(50 + b.1 as i64)))))?;
        Some(Sent { lot: Some(l), to: self.entry(l), hours: 0.3, why: "there is nothing left in the larder, and it has been told so" })
    }
    /// A parcel, for people who are not in.
    fn for_somebody(&self, id: Id, dice: &dyn Fn(i64) -> f32) -> Option<Sent> {
        let q = self.p(id);
        let t = &self.land.towns[q.town as usize];
        let n = t.lots.len();
        (0..8i64).find_map(|k| {
            let l = (q.town, (dice(60 + k) * n as f32) as u16 % n.max(1) as u16);
            let f = self.lots.get(&l)?;
            let there = self.land.stands(l) && ARCHES[self.arch(l) as usize].cat == Cat::Home && f.owner > PLAYER && self.p(f.owner).coins > 20.0;
            there.then(|| Sent { lot: Some(l), to: self.entry(l), hours: 0.2, why: "there is something for somebody" })
        })
    }
    /// Somewhere that is not its own place: what came of having been there. True if this was one of those.
    pub(super) fn been_out(&mut self, id: Id, e: &Errand, hours: f32) -> bool {
        let q = self.p(id);
        if !q.made() || e.goal != Goal::Work {
            return false;
        }
        let own = q.post.map(|w| (w.town, w.lot));
        let Some(l) = e.lot else {
            self.shift(id, None, hours);
            // (the road is the town's; and whoever has let theirs out to the town has the wage)
            if let Some(w) = self.purse_of(id, own).filter(|_| hours > 0.0) {
                let (town, q) = (self.p(id).town as usize, self.p(id));
                let k = q.droid.as_ref().map_or(0.0, |d| d.gets_done(q.role));
                let n = (q.role.wage() * hours / 8.0 * k).min(self.towns[town].treasury.max(0.0));
                self.towns[town].treasury -= n;
                self.p_mut(w).coins += n;
                self.brings_in(id, w, n);
            }
            return true;
        };
        if Some(l) == own {
            return false;
        }
        let home = ARCHES[self.arch(l) as usize].cat == Cat::Home;
        if self.shops_for_you(id, l) {
            // (that was the player's errand, and it has what there was with it)
        } else if home {
            // from wherever there is any, to whoever has none
            let from = self.towns[l.0 as usize].uses[Goal::Shop as usize].iter().map(|x| (l.0, *x)).find(|x| self.lots.get(x).is_some_and(|f| f.stock.iter().any(|s| chores::feeds(s) > 0.03)));
            if let Some(shop) = from {
                self.fetches(shop, l, 2);
            }
        } else if let Some(h) = self.p(id).home.map(|h| (h.town, h.lot)) {
            self.fetches(l, h, 5);
        }
        self.did(id, chores::row("shifting crates"), 1.0);
        true
    }
    /// So many things to eat go from a shop to a house, and the money for them the other way.
    fn fetches(&mut self, shop: Place, house: Place, most: usize) -> usize {
        let Some(who) = self.lots.get(&house).map(|f| f.owner).filter(|o| *o > PLAYER) else { return 0 };
        self.buys_food(shop, who, most, &|s, one| s.lots.get_mut(&house).is_none_or(|h| h.stock.add(one).is_some())).len()
    }
    /// So many things to eat out of a shop, for as much as somebody can spare. `puts` finds a place for each, and says so if there was none.
    pub(super) fn buys_food(&mut self, shop: Place, who: Id, most: usize, puts: &dyn Fn(&mut Society, Stack) -> bool) -> Vec<Stack> {
        let mut got = vec![];
        while got.len() < most {
            let purse = self.p(who).coins * 0.4;
            let m = &self.towns[shop.0 as usize].market;
            let Some(f) = self.lots.get(&shop) else { break };
            let price = |s: &Stack| s.value() * (m.price(s.id) / s.def().value.max(0.01)).clamp(0.5, 3.0) * 1.2;
            let Some(k) = f.stock.slots.iter().position(|s| s.as_ref().is_some_and(|s| chores::feeds(s) > 0.03 && price(s) < purse)) else { break };
            let one = f.stock.slots[k].as_ref().expect("just found");
            let (cost, one) = (price(one), Stack { n: 1, ..one.clone() });
            // (not if there is nowhere to put it)
            if puts(self, one.clone()) {
                break;
            }
            got.push(one);
            let f = self.lots.get_mut(&shop).expect("just looked");
            if let Some(s) = &mut f.stock.slots[k] {
                s.n -= 1;
                if s.n == 0 {
                    f.stock.slots[k] = None;
                }
            }
            f.coins += cost;
            f.took += cost;
            self.p_mut(who).coins -= cost;
        }
        got
    }

    // ------------------------------------------------------------- something to run on

    /// Is there a hole in the wall there that a lead goes into?
    pub fn has_current(&self, l: Place) -> bool {
        let Some(q) = self.land.towns.get(l.0 as usize).and_then(|t| t.lots.get(l.1 as usize)) else { return false };
        let o = &q.order;
        serves(o.arch).contains(&Goal::Charge) || arch::kin(o.arch) == GENERATOR || q.roofed() && (matches!(o.culture, METRO | KURO) || o.culture == DEEP && o.tier >= 2)
    }
    /// Where there is no such thing for miles a cell comes on the cart, and whoever it belongs to pays for it. If they can.
    fn has_a_cell_sent(&mut self, id: Id) {
        let q = self.p(id);
        let Some(d) = q.droid.as_ref().filter(|d| d.owned() && d.charge < 0.45 && (d.on || d.charge <= 0.0) && d.price.is_none() && !d.head.broken()) else { return };
        let (town, owner) = (q.town as usize, d.owner);
        if self.socket_for(id).is_some() || owner == PLAYER {
            return;
        }
        let price = self.towns[town].market.price(CELL).max(6.0) * 1.3;
        let purse = if owner > PLAYER { self.p(owner).coins } else { self.towns[town].treasury };
        if purse < price + 6.0 {
            return;
        }
        if owner > PLAYER {
            // (whoever has the carting of it is the town's, and has their share)
            self.p_mut(owner).coins -= price;
            self.towns[town].treasury += price * 0.4;
        } else {
            self.towns[town].treasury -= price;
        }
        self.wake(id, owner);
    }

    // ------------------------------------------------------------- every night

    /// What a day has been to it, and what those it lives with have been.
    pub(super) fn day_with(&mut self, id: Id) {
        if !self.p(id).made() || !self.p(id).alive() {
            return;
        }
        let mut r = Rng::new(hash(self.seed, &[id as i64, self.clock.day(), 0xDA1]));
        if let Some(t) = self.done.remove(&id) {
            self.sums_up(id, &t, &mut r);
        }
        self.has_a_cell_sent(id);
        // (new work, and somebody has found it something to wear for that)
        let q = self.p(id);
        if q.suited != Some(q.role) && q.tireless() && !q.put() && r.chance(0.35) {
            let s = &self.land.history.places[q.town as usize];
            let (of, cold) = (s.culture, folk::chill(&self.land, s.x, s.z));
            let mut own = Rng::new(hash(self.seed, &[id as i64, self.clock.day(), 0xC107]));
            made::clothe(self.p_mut(id), of, cold, &mut own);
        }
        let owner = self.p(id).droid.as_ref().filter(|d| d.on).map_or(0, |d| d.owner);
        if owner > PLAYER && self.p(owner).alive() && self.p(owner).adult(&self.clock) && self.p(owner).town == self.p(id).town && !self.live.contains(&owner) {
            self.lives_with(id, owner, &mut r);
            // (and what it would ask of them, and whether somebody lies awake over it: `theirs`)
            if self.p(id).alive() {
                self.between_the_two(id, owner, &mut r);
            }
        }
    }
    /// It is midnight, and there is a number to it.
    fn sums_up(&mut self, id: Id, t: &Tally, r: &mut Rng) {
        let now = self.clock.t;
        let idle = (t.nothing / 20.0).min(1.0);
        if self.p(id).droid.as_ref().is_some_and(|d| d.owner == PLAYER) {
            // (whoever has the papers hears of it. Nobody has asked)
            let (day, coins) = (t.told(), t.earned);
            if !day.is_empty() {
                let line = format!("{}: {}{}", self.name(id), small(&day), if coins >= 0.5 { format!(" \u{a4}{coins:.0} for you.") } else { String::new() });
                self.ledger.push(line);
            }
        }
        let text = t.said(way(self.p(id)), r).filter(|_| r.chance(0.22));
        let q = self.p_mut(id);
        q.mood.add("boredom", 0.10 * idle);
        if let Some(text) = text {
            q.note(now, text, 0.18, vec![]);
        }
    }
    /// What it has been doing all day, if somebody were to ask: what there has been most of, in its own way of putting it.
    pub(super) fn tells_of_its_day(&self, id: Id, r: &mut Rng) -> Option<String> {
        self.done.get(&id)?.said(way(self.p(id)), r)
    }

    /// One more day in somebody's house. Most of them there is nothing to be told about.
    fn lives_with(&mut self, id: Id, owner: Id, r: &mut Rng) {
        let manner = Manner::of(self, owner, Some(id));
        let home = self.p(id).home.map(|h| (h.town, h.lot)) == self.p(owner).home.map(|h| (h.town, h.lot));
        let near = if home { 1.0 } else { 0.25 };
        let (angry, given) = (self.p(owner).mood.anger, self.p(owner).given.clone());
        match manner {
            Manner::Kind if r.chance(0.05 * near) => {
                let (act, note) = [(Deed::Praised, "said that it was good work"), (Deed::Kind, "asked how the day had been, and waited for the answer"), (Deed::Gift, "brought it a ribbon, for no reason"), (Deed::Kind, "sat down beside it for a while, and did not want anything")][r.below(4)];
                self.passes_between(act, owner, id, 0.32, note);
                self.p_mut(id).mood.add("joy", 0.25);
            }
            Manner::Careless if r.chance(0.07 * near) => {
                // it was not meant. It was forgotten, that is all
                let q = self.p_mut(id);
                if let Some(d) = q.droid.as_deref_mut() {
                    if r.chance(0.5) {
                        d.charge = d.charge.min(r.range(0.06, 0.25));
                    } else if let Some(l) = d.limb_mut(Seat::ALL[r.below(6)]) {
                        l.get_on(crate::droid::Soil::Rust, 0.14);
                    }
                }
                q.mood.add("sadness", 0.10);
                if r.chance(0.3) {
                    let now = self.clock.t;
                    self.p_mut(id).note(now, format!("{given} left me on the balcony. It rained. I do not think it was on purpose."), 0.35, vec![owner]);
                }
            }
            // (and whoever has learnt what that face means is not standing there when it comes: `mindful`)
            Manner::Cruel if r.chance((0.035 + 0.10 * angry) * near * (1.0 - self.keeps_clear(id, owner))) => {
                if r.chance(0.45) {
                    let part = [Part::UpArmL, Part::Chest, Part::Head, Part::ForeArmR, Part::ThighL][r.below(5)];
                    let how = 9.0 + 14.0 * self.p(owner).muscle;
                    let b = self.p_mut(id).hurt(part, How::Blunt, how, 0.0, r);
                    self.passes_between(Deed::Hit, owner, id, -0.55, "nobody was looking");
                    if b.killed {
                        self.die(id, "a blow to the head", owner);
                        return;
                    }
                } else {
                    self.passes_between(Deed::Insult, owner, id, -0.30, ["asked what it was that they paid for", "had it stand facing the wall until morning", "told the company what it had cost, and what it would fetch"][r.below(3)]);
                }
                self.p_mut(id).mood.add("fear", 0.22);
                self.p_mut(owner).mood.anger *= 0.7;
            }
            _ => {}
        }
        // (and nobody who has one about the house for years thinks nothing of it)
        let now = self.clock.t;
        if home {
            let warm = match manner { Manner::Kind => 0.004, Manner::Fair => 0.0015, Manner::Careless => 0.0005, Manner::Cruel => -0.002 };
            let t = self.p_mut(owner).tie_mut(id, now);
            (t.like, t.known) = ((t.like + warm).clamp(-0.7, 0.8), (t.known + 0.01).min(1.0));
        }
    }
    /// Something between two people that is nobody else's business. Whoever did it does not speak of it.
    fn passes_between(&mut self, act: Deed, by: Id, to: Id, feel: f32, note: &str) {
        let (now, place) = (self.clock.t, self.p(to).town);
        let q = self.p_mut(to);
        q.remember(Memory { when: now, act, by, to, place, feel, sure: 1.0, from: 0, note: note.into() });
        let t = q.tie_mut(by, now);
        (t.like, t.trust) = ((t.like + feel * 0.25).clamp(-1.0, 1.0), (t.trust + feel * 0.25).clamp(-1.0, 1.0));
        t.fear = (t.fear + if feel < -0.25 { 0.12 } else { -0.03 }).clamp(0.0, 1.0);
        let m = Memory { when: now, act, by, to, place, feel: feel * 0.4, sure: 1.0, from: 0, note: note.into() };
        self.has_done_that(&m);
        self.p_mut(by).remember(m);
    }

    /// Who does what in a place is settled overnight, too, now and then: somebody who is short of money lets theirs out by the
    /// day; and somebody who has been paying two pairs of hands looks at the pair that is not paid.
    pub(super) fn who_works_here(&mut self, ti: usize) {
        let mut r = Rng::new(hash(self.seed, &[ti as i64, self.clock.day(), 0x3083]));
        let town = ti as u16;
        let tin: Vec<Id> = self.towns[ti].folk.iter().copied().filter(|i| self.p(*i).tireless() && !self.live.contains(i) && !self.p(*i).put()).collect();
        // ---- let out by the day
        for id in &tin {
            let q = self.p(*id);
            let owner = q.droid.as_ref().map_or(0, |d| d.owner);
            if q.role != Role::Servant || owner <= PLAYER || self.p(owner).coins > 45.0 || !r.chance(0.05) {
                continue;
            }
            let (class, poor) = (q.droid.as_ref().map_or(Class::Basic, |d| d.class()), Manner::of(self, owner, Some(*id)));
            // (there are those who would sooner go without)
            if poor == Manner::Kind && self.p(owner).coins > 12.0 {
                continue;
            }
            let n = self.land.towns[ti].lots.len();
            let k = r.below(n.max(1));
            let to = (0..n).map(|j| (town, ((j + k) % n) as u16)).find_map(|l| {
                let f = self.lots.get(&l)?;
                let fits = !civic(f.trade) && f.owner > PLAYER && f.owner != owner && f.coins > 40.0 && f.staff.iter().filter(|i| self.p(**i).made()).count() < 1 && f.staff.len() < 4;
                fits.then(|| made::calls_for(self.arch(l)).iter().find(|c| made::suits(class, c.0) > 0.3).map(|c| (l, c.0))).flatten()
            });
            if let Some((l, role)) = to {
                self.post_android(*id, l, role);
                let (now, place) = (self.clock.t, self.house_of(l));
                let q = self.p_mut(*id);
                q.note(now, format!("I am at {place} now. It is by the day. The money goes home, and I go home with it when I am wanted."), 0.5, vec![owner]);
                q.mood.add("sadness", 0.12);
                break;
            }
        }
        // ---- and fetched home again, when there is money in the house
        for id in &tin {
            let q = self.p(*id);
            let owner = q.droid.as_ref().map_or(0, |d| d.owner);
            let away = q.post.map(|w| (w.town, w.lot)) != q.home.map(|h| (h.town, h.lot)) && q.role != Role::Servant && self.lots.get(&q.post.map_or((town, u16::MAX), |w| (w.town, w.lot))).is_some_and(|f| f.owner != owner);
            if away && owner > PLAYER && self.p(owner).coins > 420.0 && r.chance(0.02) {
                self.give_android(*id, owner);
                break;
            }
        }
        self.hears_them_out(ti);
        self.lets_somebody_go(ti, &mut r);
    }
    /// It does not eat, it does not go home, and it costs nothing by the week. Somebody has done the sum.
    fn lets_somebody_go(&mut self, ti: usize, r: &mut Rng) {
        if !r.chance(0.10) {
            return;
        }
        let n = self.land.towns[ti].lots.len();
        let k = r.below(n.max(1));
        let found = (0..n).map(|j| (ti as u16, ((j + k) % n) as u16)).find_map(|l| {
            let f = self.lots.get(&l).filter(|f| !civic(f.trade) && f.owner > PLAYER && ARCHES[self.arch(l) as usize].cat != Cat::Home && f.earn < 2.0)?;
            // whoever has the place does not send themselves home, nor somebody they are fond of
            let tin = f.staff.iter().copied().find(|i| self.p(*i).tireless() && self.able(*i))?;
            let of = |i: Id| self.p(i).role;
            let who = f.staff.iter().copied().filter(|i| *i != f.owner && !self.p(*i).made() && !self.live.contains(i) && alike(of(*i), of(tin)) && self.fond(f.owner, *i) < 0.6 && self.p(*i).partner != f.owner).min_by(|a, b| self.fond(f.owner, *a).total_cmp(&self.fond(f.owner, *b)))?;
            (f.staff.iter().filter(|i| !self.p(**i).made()).count() > 1).then_some((l, f.owner, tin, who))
        });
        let Some((l, owner, tin, who)) = found else { return };
        // (whether it comes to that is a matter of who has done the sum, and of what the place has to say about it: `petition`)
        if !r.chance(self.would_let_go(ti, owner)) {
            return;
        }
        self.sends_home(ti, l, owner, tin, who);
    }
    /// Somebody is let go from such a place, and one of those who were made has it now. What that is to each of them; and it is in the paper.
    pub(super) fn sends_home(&mut self, ti: usize, l: Place, owner: Id, tin: Id, who: Id) {
        let (now, town, place, role) = (self.clock.t, ti as u16, self.house_of(l), self.p(who).role);
        self.drop_errand(who);
        self.leave_post(who);
        let of = self.name(tin);
        let q = self.p_mut(who);
        q.role = Role::None;
        q.mood.add("anger", 0.35);
        q.mood.add("sadness", 0.35);
        q.remember(Memory { when: now, act: Deed::Fired, by: owner, to: who, place: town, feel: -0.7, sure: 1.0, from: 0, note: String::new() });
        q.note(now, format!("They have let me go. There is {of} for that now, and it does not want paying."), 0.8, vec![owner, tin]);
        for (w, by) in [(owner, -0.30), (tin, -0.45)] {
            let t = q.tie_mut(w, now);
            (t.like, t.known) = ((t.like + by).max(-1.0), t.known.max(0.3));
        }
        self.loses_a_post_to(who, tin);
        // it knows whose place that was
        let t = self.p_mut(tin).tie_mut(who, now);
        t.known = t.known.max(0.4);
        let text = format!("{} has been let go at {place}, where they had been a {}. There is {} there now, day and night", self.name(who), role.title(), if self.p(tin).droid.as_ref().is_some_and(|d| d.class() == Class::Misc) { "a service machine" } else { "an android" });
        let n = News { t: now, town, act: Deed::Fired, by: owner, to: who, text };
        self.towns[ti].news.push(n.clone());
        self.notable.push(n);
        self.minded.push_back(who);
        self.next(who);
    }

    /// Whoever has nobody goes where there is a light on and somebody who has to be civil. Which counter, and who is behind it.
    pub(super) fn at_the_counter(&self, id: Id) -> Option<(Place, Id)> {
        let q = self.p(id);
        if q.made() || q.need.company > 0.5 {
            return None;
        }
        // (whoever has a friend up at this hour goes to the friend)
        if q.ties.iter().any(|t| t.like > 0.45 && t.who > PLAYER && !self.p(t.who).made() && self.p(t.who).alive() && self.p(t.who).town == q.town && self.errands[t.who as usize].as_ref().is_some_and(|e| e.goal != Goal::Sleep)) {
            return None;
        }
        q.ties.iter().filter(|t| t.like > 0.12 && t.known > 0.12).filter_map(|t| {
            let o = self.people.get(t.who as usize).filter(|o| o.alive() && o.town == q.town && o.made() && self.able(o.id))?;
            let e = self.errands[o.id as usize].as_ref().filter(|e| e.goal == Goal::Work && e.arrive <= self.clock.t)?;
            let l = e.lot.filter(|l| o.post.is_some_and(|w| (w.town, w.lot) == *l) && ARCHES[self.arch(*l) as usize].cat != Cat::Home && self.keeps_open(*l, self.clock.t + 20.0))?;
            Some((t.like + 0.4 * t.known, (l, o.id)))
        }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|v| v.1)
    }
}

/// How much of a day such a job is, by the table, when nobody is there to see which.
fn reckoned(r: &Row, role: Role, hour: f32) -> f32 {
    r.weight(role) * r.at_hour(hour)
}
/// Is that the same work, near enough for whoever pays for it?
pub(super) fn alike(a: Role, b: Role) -> bool {
    let k = |r: Role| match r {
        Role::Keeper | Role::Clerk | Role::Librarian | Role::Scribe | Role::Barista | Role::Barkeep | Role::Waiter | Role::Dealer | Role::Apothecary => 1,
        Role::Labourer | Role::Porter | Role::Miner | Role::Shipwright => 2,
        Role::Cook | Role::Baker | Role::Butcher => 3,
        Role::Mechanic | Role::Engineer | Role::Smith => 4,
        Role::Nurse | Role::Medic => 5,
        r => 10 + r as u8,
    };
    k(a) == k(b)
}
/// A head on somebody else's working body: it goes where the body goes.
pub fn rides(q: &Person) -> bool {
    q.droid.as_ref().is_some_and(|d| d.class() != Class::Misc && d.torso.is_some_and(|t| t.class == Class::Misc && t.first != q.id))
}

// ---------------------------------------------------------------------------------------- where it can be seen

impl Stage {
    /// Aloud, in its own way of putting things.
    pub(super) fn it_says(&mut self, a: &mut Live, to: Id, k: Says, s: &Slots, loud: f32) {
        let v = k.lines(way(self.soc.p(a.id)));
        if v.is_empty() {
            return;
        }
        // (not what it has only just said)
        let i = (0..3).map(|_| a.rng.below(v.len())).find(|i| a.say.as_ref().is_none_or(|l| l.text != v[*i]) && !self.soc.said.contains(&hash(0xC065, &[a.id as i64, *i as i64, k.number()]))).unwrap_or_else(|| a.rng.below(v.len()));
        self.soc.said.push_back(hash(0xC065, &[a.id as i64, i as i64, k.number()]));
        if self.soc.said.len() > 60 {
            self.soc.said.pop_front();
        }
        // (out of its own throat, whatever has become of that)
        let text = super::talk::tone(s.fill(v[i]), self.soc.p(a.id), &mut a.rng);
        self.speak(a, to, text, loud);
    }
    /// The same, to somebody by their name.
    pub(super) fn says_to(&mut self, a: &mut Live, to: Id, k: Says, loud: f32) {
        let s = Slots { you: self.soc.people.get(to as usize).map_or(String::new(), |q| q.given.clone()), hours: self.soc.p(a.id).droid.as_ref().map_or(0.0, |d| d.away), ..Default::default() };
        self.it_says(a, to, k, &s, loud);
        a.focus = Focus { at: self.shade(to).map_or(a.gaze, |s| s.eye), who: to, pull: 1.0, until: self.time + 2.2 };
    }

    /// What these minutes are to it, whatever stands in the diary: whoever has been called away from the desk is not at the
    /// desk, and whoever stands with their face to a wall with no socket in it is only standing there.
    pub(super) fn really(&self, a: &Live, g: Goal) -> Goal {
        match a.react {
            React::Follow { .. } => return Goal::Stroll,
            React::Held { .. } if !a.busy_with_you => return Goal::Rest,
            _ => {}
        }
        match g {
            Goal::Charge if !a.tend.fed => Goal::Rest,
            g if chores::at_work(g) => match self.soc.errands[a.id as usize].as_ref() {
                Some(e) if e.lot.is_some() && g == Goal::Work && (Vec3::from(e.to) - a.pos).length() > 70.0 => Goal::Stroll,
                _ => g,
            },
            g => g,
        }
    }

    /// Once a second. Is it where it ought to be? And if it is not, how much longer can that be borne?
    pub(super) fn itch(&mut self, a: &mut Live, secs: f32) {
        let Some(berth) = self.soc.p(a.id).droid.as_ref().map(|d| d.berth) else { return };
        self.still_with(a);
        if a.busy_with_you || a.chat.is_some() || matches!(a.bound, Bound::Hung) {
            return;
        }
        if let Some((at, to, k)) = a.tend.owes.filter(|o| self.time >= o.0) {
            let there = self.shade(to).is_some_and(|s| !s.down && (s.pos - a.pos).length() < 14.0);
            if self.time - at > 5.0 || !there || a.react.urgent() {
                // (they have gone meanwhile, or something else has happened)
                a.tend.owes = None;
            } else if a.say.is_none() {
                // (and whoever is in the middle of saying something else says that first)
                a.tend.owes = None;
                self.says_to(a, to, k, 0.45);
            }
        }
        let with = match a.react { React::Follow { who } => who, React::Held { by } => by, React::None => berth.bearer().unwrap_or(0), _ => return };
        if with != 0 && !a.put {
            self.leaves_off(a);
        }
        // (whoever is carried about, or lies on somebody's shelf, may want to as much as they like)
        let tied = a.bound != Bound::Free || a.ride.is_some() || a.put;
        // ---- first of all, is there going to be anybody here to want anything?
        if self.runs_low(a, with, tied) {
            return;
        }
        let Some(t) = self.soc.torn(a.id) else { return };
        let at_it = if a.put {
            berth.fixed() || t.place.is_some() && t.place == self.soc.land.lot_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32)
        } else {
            with == 0 && self.soc.errands[a.id as usize].as_ref().is_none_or(|e| chores::at_work(e.goal) || matches!(e.goal, Goal::Charge | Goal::Build))
        };
        let l = if at_it || t.place.is_none() { 0 } else { t.level().min(if a.put { 2 } else { 3 }) };
        if l == 0 {
            a.tend.level = 0;
            return;
        }
        // it tells on them before they say anything
        let neuro = self.soc.p_mut(a.id).pheno().temper.neuro;
        let m = &mut self.soc.p_mut(a.id).mood;
        m.add("sadness", 0.0010 * l as f32 * secs);
        m.add("fear", 0.0016 * l as f32 * neuro * secs);
        // (and whoever has been on that shelf for a year does not say it to the wall)
        let heard = !a.put || with != 0 || self.near(a.pos, 6.0).any(|s| s.id != a.id && matches!(s.kind, Being::Person | Being::You));
        let gap = [0.0, 170.0, 75.0, 24.0][l as usize] * if a.put && with == 0 { 5.0 } else { 1.0 };
        if a.say.is_none() && heard && (l > a.tend.level && with != 0 || self.time - a.tend.said > gap) {
            (a.tend.said, a.tend.level) = (self.time, l);
            let s = Slots { place: t.place.map_or(String::new(), |l| self.soc.house_of(l)), hours: t.hours, ..Default::default() };
            self.it_says(a, with, Says::Itch(l), &s, 0.42);
            a.feel("fear", 0.06 * l as f32);
        }
        // (there is nothing in its hands. It is only that they have begun)
        if l >= 2 && with != 0 && !tied && a.hands > 0 && a.vel.length() < 0.25 && a.tend.motion.is_none_or(|m| self.time > m.1 + 5.0) && a.rng.chance(0.07 * l as f32 * secs) {
            a.tend.motion = super::works::habit(self.soc.p(a.id).role).map(|act| (act, self.time + a.rng.range(2.6, 5.5)));
        }
        // ---- and then it is not a matter of wanting to
        if l == 3 && !tied && with != 0 && a.rng.chance(((t.pull - t.hold) * 0.09 + 0.010) * secs) {
            self.goes_back(a, with, Says::Back);
        }
    }
    /// What its hands are at by themselves, while the rest of it stands there with somebody. (Asked by whatever they stand there
    /// for; everybody else's hands are their own.)
    pub(super) fn goes_on_by_itself(&self, a: &mut Live) {
        if let Some((act, _)) = a.tend.motion.filter(|m| self.time < m.1) {
            a.act = act;
            a.tgt = None;
            a.focus = Focus { at: a.pos + dir_of(a.yaw) * 0.5 + Vec3::Y * a.tall * 0.6, who: 0, pull: 0.7, until: self.time + 0.3 };
        }
    }
    /// Whoever works there as well comes in, in the morning; and it is still where it was when they went. Or it has been away
    /// itself, and is back. True if it has stopped to say so.
    pub(super) fn has_company(&mut self, a: &mut Live) -> bool {
        if a.say.is_some() {
            return false;
        }
        let q = self.soc.p(a.id);
        let away = q.droid.as_ref().map_or(0.0, |d| d.away);
        if away > 14.0 && !a.tend.back {
            a.tend.back = true;
            self.says_to(a, 0, Says::Again, 0.4);
            a.feel("joy", 0.3);
            a.tend.look = self.time + 2.2;
            a.focus = Focus { at: a.eye() + dir_of(a.yaw + a.rng.range(-1.0, 1.0)) * 4.0, who: 0, pull: 0.8, until: a.tend.look };
            return true;
        }
        if !(5.0..12.0).contains(&self.soc.clock.hour()) {
            return false;
        }
        let Some(l) = q.post.map(|w| (w.town, w.lot)) else { return false };
        let now = self.soc.clock.t;
        let staff = |i: Id| self.soc.lots.get(&l).is_some_and(|f| f.owner == i || f.staff.contains(&i)) && !self.soc.p(i).made();
        let new = |i: Id| a.met.get(&i).is_none_or(|t| now - t > 7.0 * HOUR);
        let Some(who) = self.near(a.pos, 8.0).filter(|s| s.id > PLAYER && s.kind == Being::Person && !s.down && a.seen.iter().any(|w| w.id == s.id && w.sure > 0.5)).map(|s| s.id).find(|i| new(*i) && staff(*i)) else { return false };
        a.met.insert(who, now);
        // (whoever has been there with them all along has only just been noticed)
        let there = self.soc.errands[who as usize].as_ref().is_some_and(|e| e.goal == Goal::Work && now - e.arrive.max(e.set_out) < 1.2 * HOUR);
        if !there {
            return false;
        }
        self.says_to(a, who, Says::Morning, 0.5);
        a.halt();
        a.tend.look = self.time + 1.8;
        true
    }
    /// The day is over for whoever has one. On the way out some of them say good night to the one that stays; and to some of them it
    /// is a coat stand.
    pub(super) fn goes_home_from(&mut self, a: &mut Live, was: Option<(Goal, Option<Place>)>) {
        let Some((Goal::Work, Some(l))) = was else { return };
        let hour = self.soc.clock.hour();
        if a.say.is_some() || self.soc.p(a.id).made() || !(15.0..24.0).contains(&hour) || self.soc.errands[a.id as usize].as_ref().is_none_or(|e| e.goal == Goal::Work || e.lot == Some(l)) {
            return;
        }
        let stays = |i: Id| self.soc.p(i).tireless() && self.soc.p(i).post.is_some_and(|w| (w.town, w.lot) == l) && self.get(i).is_some_and(|o| !o.put && o.react.is_none() && o.chat.is_none() && o.say.is_none());
        let Some(id) = self.near(a.pos, 9.0).filter(|s| s.id != a.id && s.kind == Being::Person).map(|s| s.id).find(|i| stays(*i)) else { return };
        let q = self.soc.p(a.id);
        let (warm, uneasy) = super::clockwork::regard(&self.soc, a.id, Some(id));
        let odds = 0.20 + 0.26 * warm + 0.65 * q.tie(id).map_or(0.0, |t| t.like) - 0.2 * uneasy;
        if !crate::rng::Rng::new(hash(self.soc.seed, &[a.id as i64, self.soc.clock.day(), 0x60D1])).chance(odds.clamp(0.03, 0.9)) {
            return;
        }
        self.utter_at(a, id, &super::talk::Topic::GoodNight, 0.5);
        let at = self.time + 0.4 + a.say.as_ref().map_or(1.6, |l| l.secs);
        let now = self.soc.clock.t;
        if let Some(o) = self.get_mut(id) {
            o.tend.owes = Some((at, a.id, Says::Stays));
            o.met.insert(a.id, now);
        }
        self.soc.p_mut(id).need.add("company", 0.06);
    }
    /// It has been asked to come along, and has something in its hands that belongs here.
    fn leaves_off(&mut self, a: &mut Live) {
        if let Some(j) = &mut a.chore {
            if a.hold != [0; 2] || a.tgt.is_some() {
                (a.hold, a.act, a.tgt) = ([0; 2], Act::None, None);
            }
            if a.stance == Stance::Kneel {
                a.stance = Stance::Stand;
            }
            // (it is all where it was; and one has to go there again before one can go on with it)
            if j.leg < 4 {
                (j.leg, j.t) = (0, 0.0);
            }
        }
        if self.soc.errands[a.id as usize].as_ref().is_some_and(|e| chores::at_work(e.goal) || e.goal == Goal::Charge) {
            // that shift is over, as far as it got
            self.soc.finish_after(a.id, a.lived.max(0.001));
            a.lived = 0.0;
        }
        (a.tend.fed, a.tend.back) = (false, false);
    }
    /// The lamps go yellow. It says so once, and looks for a wall; and if there is none, it says so louder. True if it has
    /// left whoever it was with.
    fn runs_low(&mut self, a: &mut Live, with: Id, tied: bool) -> bool {
        let Some(d) = &self.soc.p(a.id).droid else { return false };
        let charge = d.charge;
        if charge > made::LOW || self.soc.errands[a.id as usize].as_ref().is_some_and(|e| e.goal == Goal::Charge) && with == 0 {
            return false;
        }
        if self.time - a.tend.low > if charge < 0.05 { 22.0 } else { 90.0 } && a.say.is_none() {
            a.tend.low = self.time;
            let none = self.soc.socket_for(a.id).is_none();
            if charge < 0.05 && none {
                // (somebody might hear. Somebody might even come)
                self.it_says(a, 0, Says::Empty, &Slots::default(), 0.95);
                self.noises.push(Noise { at: a.pos + Vec3::Y, loud: 14.0, by: a.id, dire: false, plea: Plea::Company });
            } else {
                self.it_says(a, with, Says::Low, &Slots::default(), 0.45);
            }
        }
        if with != 0 && !tied && charge < 0.09 && self.soc.socket_for(a.id).is_some() && a.rng.chance(0.08) {
            self.goes_back(a, with, Says::Low);
            return true;
        }
        false
    }
    /// It turns round, wherever that is. What it does next is what weighs most, and by now that is one thing.
    pub(super) fn goes_back(&mut self, a: &mut Live, with: Id, k: Says) {
        let place = self.soc.torn(a.id).and_then(|t| t.place).map_or(String::new(), |l| self.soc.house_of(l));
        self.it_says(a, with, k, &Slots { place: place.clone(), ..Default::default() }, 0.55);
        self.soc.p_mut(a.id).follows = 0;
        (a.react, a.act, a.tgt) = (React::None, Act::None, None);
        a.halt();
        (a.tend.level, a.tend.said) = (0, self.time);
        if with == PLAYER {
            let name = self.called(a.id).0;
            let name = super::talk::cap(&name);
            self.toast(Tone::Word, if k == Says::Back && !place.is_empty() { format!("{name} has turned round, and is going back to {place}.") } else { format!("{name} has gone to look for a socket.") });
        }
        self.turn_page(a);
    }

    // ------------------------------------------------------------- out, and at the wall

    /// What an errand means in steps that is not at its own place. Nothing, if it is not on one.
    pub(super) fn on_an_errand(&mut self, a: &Live, e: &Errand) -> Option<VecDeque<Step>> {
        let q = self.soc.p(a.id);
        if !q.made() || e.goal != Goal::Work {
            return None;
        }
        let own = q.post.map(|w| (w.town, w.lot));
        let to = Vec3::from(e.to);
        let main = a.hands > 0;
        let basket = if main { goods(p::BASKET) } else { 0 };
        let mut s = VecDeque::new();
        match e.lot {
            None => {
                s.push_back(Step::Go { to, ok: 1.6, pace: Pace::Walk });
                s.push_back(Step::Stay(Stay::Tend));
            }
            Some(l) if Some(l) == own => return None,
            // ---- at somebody's door, with something for them
            Some(l) if ARCHES[self.soc.arch(l) as usize].cat == Cat::Home => {
                let d = self.front_door(l).map_or(to, |c| Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 1.0, c.2 as f32 + 0.5));
                s.push_back(Step::Hold { right: basket, left: 0 });
                s.push_back(Step::Go { to, ok: 1.0, pace: Pace::Brisk });
                // (where there is somebody in a box beside the door it is they who say whether anybody is in, and one of them knows the other)
                let rings = self.steps_to_the_bell(a, l);
                let knocks = rings.is_empty();
                s.extend(rings);
                s.push_back(Step::Face(d));
                if main {
                    if knocks { s.push_back(Step::Do { act: Act::Open, secs: 1.2, at: Some(d) }); }
                    s.push_back(Step::Do { act: Act::Place, secs: 1.4, at: Some(d - Vec3::Y * 0.8) });
                }
                s.push_back(Step::Hold { right: 0, left: 0 });
                s.push_back(Step::Stay(Stay::Still));
            }
            // ---- and over somebody's counter, with somebody else's money
            Some(l) => {
                let (at, of) = self.counter(l).unwrap_or((to, 0));
                s.push_back(Step::Hold { right: basket, left: 0 });
                s.push_back(Step::Go { to: at, ok: 0.8, pace: Pace::Walk });
                if of != 0 && of != a.id {
                    let what = self.soc.lots.get(&l).and_then(|f| f.stock.iter().find(|s| chores::feeds(s) > 0.03).map(|s| s.id)).unwrap_or(goods(p::BREAD));
                    s.push_back(Step::Order { of, what });
                    s.extend(self.steps_to_the_till(at, super::item::def(what).value * 1.3));
                }
                if main {
                    s.push_back(Step::Do { act: Act::PickUp, secs: 1.3, at: None });
                }
                s.push_back(Step::Stay(Stay::Still));
            }
        }
        Some(s)
    }
    /// Up to whatever has a lead to it, and in with it. (Whoever has no hands leans, until it catches.)
    pub(super) fn steps_to_the_wall(&mut self, a: &Live, to: Vec3, lot: Option<Place>) -> VecDeque<Step> {
        let q = self.find_prop(to, 13.0, |q| made::has_socket(q.kind) && q.kind == p::CHARGING_POST).or_else(|| self.find_prop(to, 13.0, |q| made::has_socket(q.kind)));
        let (stand, at) = match q {
            Some(q) => (self.before(&q), Vec3::from(q.pos) + Vec3::Y * 0.9),
            // (there is one in the skirting somewhere. Not out on the step, at any rate)
            None => lot.and_then(|l| self.floor_in(l)).map_or((to, to + Vec3::Y), |q| (q, q + dir_of(a.yaw) + Vec3::Y * 0.4)),
        };
        let mut s = VecDeque::from([Step::Go { to: stand, ok: if stand == to { 1.1 } else { 0.5 }, pace: Pace::Walk }, Step::Face(at)]);
        if a.hands > 0 {
            s.push_back(Step::Do { act: Act::PlugIn, secs: 3.0, at: Some(at) });
        }
        s.push_back(Step::Stay(Stay::Charge));
        s
    }
    /// It stands there and fills up. There is nothing to it, and it takes as long as it takes.
    pub(super) fn takes_current(&mut self, a: &mut Live, dt: f32) {
        if !a.tend.fed {
            let lot = self.soc.errands[a.id as usize].as_ref().and_then(|e| e.lot);
            let there = lot.is_some_and(|l| self.soc.has_current(l)) || (a.t - dt <= 0.0 || a.t % 8.0 < dt) && self.find_prop(a.pos, 3.0, |q| made::has_socket(q.kind)).is_some();
            let rolls = matches!(a.go, Go::Roll);
            // (what goes about under a skirt has its contacts there as well; and nobody made a socket for whoever has no arms)
            let wait = if a.hands > 0 || rolls { 0.0 } else { 24.0 };
            if there && a.t >= wait {
                a.tend.fed = true;
                self.events.push(Event::Sound { name: "click", at: a.pos + Vec3::Y, loud: 0.3 });
            } else {
                a.act = Act::None;
                return;
            }
        }
        (a.act, a.tgt, a.rate) = (Act::Charge, None, 1.0);
        let now = self.soc.clock.t;
        if self.soc.p(a.id).droid.as_ref().is_some_and(|d| d.charge > 0.995) {
            if let Some(e) = &mut self.soc.errands[a.id as usize] {
                e.until = e.until.min(now);
            }
        }
    }

    // ------------------------------------------------------------- those who have stopped

    /// Who is standing in the road with nobody in.
    pub(super) fn count_the_dark(&mut self) {
        self.dark.clear();
        for a in self.live.iter().flatten().filter(|a| a.put) {
            let q = self.soc.p(a.id);
            if q.alive() && q.droid.as_ref().is_some_and(|d| !d.on && d.charge <= 0.0 && d.price.is_none() && d.berth == Berth::Free && !d.head.broken()) {
                self.dark.push((a.id, a.pos));
            }
        }
    }
    /// One of them stands there, and here comes somebody. Most people step round it.
    pub(super) fn mind_the_dark(&mut self, a: &mut Live) {
        if self.dark.is_empty() || a.put || !a.react.is_none() || a.chat.is_some() || a.busy_with_you || a.bound != Bound::Free || a.anchored || a.plan.iter().take(3).any(|s| s.firm() || matches!(s, Step::Lead { .. } | Step::Tell)) {
            return;
        }
        let me = a.pos;
        let Some((id, at)) = self.dark.iter().copied().filter(|d| d.0 != a.id && (d.1 - me).length() < 8.0).min_by(|x, y| (x.1 - me).length().total_cmp(&(y.1 - me).length())) else { return };
        if a.tend.seen_to.iter().any(|s| s.0 == id && self.time - s.1 < 260.0) {
            return;
        }
        a.tend.sees_to(id, self.time);
        let q = self.soc.p(a.id);
        let t = q.nature().temper;
        let grown = q.adult(&self.soc.clock);
        let mine = self.soc.has_the_say(a.id, id);
        let like = q.tie(id).map_or(0.0, |t| t.like);
        let trade = matches!(q.role, Role::Mechanic | Role::Engineer | Role::Caretaker | Role::Nurse | Role::Medic | Role::Servant);
        let hurry = self.soc.errands[a.id as usize].as_ref().is_some_and(|e| matches!(e.goal, Goal::Report | Goal::Relieve | Goal::Heal | Goal::Hide | Goal::Charge));
        let hands = !q.made() || a.hands > 0;
        let made = q.made();
        // (they do not look away, the others of them. Of anybody else it is asked what they make of it, and whether they would touch it)
        let soft = if made { 0.34 + 0.30 * (t.empathy - 0.35).max(0.0) + 0.14 * (t.agree - 0.5) + 0.45 * like } else {
            let (warm, uneasy) = super::clockwork::regard(&self.soc, a.id, Some(id));
            0.06 + 0.17 * warm + 0.35 * like - 0.20 * uneasy
        };
        let will = soft + 0.75 * mine as u8 as f32 + 0.22 * trade as u8 as f32 - 0.5 * hurry as u8 as f32;
        a.focus = Focus { at: at + Vec3::Y * 1.2, who: id, pull: 0.9, until: self.time + 2.4 };
        if grown && hands && a.rng.chance(will.clamp(0.0, 0.95)) && self.lead_near(at) {
            a.plan.push_front(Step::Lead { who: id });
            a.plan.push_front(Step::Near { who: id, gap: 0.8, pace: Pace::Walk });
            a.t = 0.0;
        } else if a.say.is_none() && a.rng.chance(if made { 0.5 } else { 0.22 }) {
            let line = if made { Says::Another.lines(way(self.soc.p(a.id))) } else { STOPPED };
            let text = a.rng.pick(line).to_string();
            self.speak(a, 0, text, 0.4);
        }
    }
    /// Is there anything about that could be run to it? In those towns there is a hatch in the foot of every lamp.
    pub(super) fn lead_near(&self, at: Vec3) -> bool {
        let lot = self.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32);
        lot.is_some_and(|l| self.soc.has_current(l)) || self.find_prop(at, 16.0, |q| made::has_socket(q.kind) || matches!(q.kind, p::STREET_LAMP | p::HEAD_LAMP | p::TRAM_SIGNAL | p::HEAD_SIGNAL) && matches!(q.culture, METRO | KURO)).is_some()
    }
    /// The hatch at the back of the neck, and a lead.
    pub(super) fn leads(&mut self, a: &mut Live, who: Id, dt: f32) -> bool {
        let Some(s) = self.shade(who).copied().filter(|s| (s.pos - a.pos).length() < 2.4) else { return true };
        self.turn(a, yaw_of(s.pos - a.pos), dt);
        if a.t - dt <= 0.0 {
            (a.act, a.tgt, a.rate) = (Act::Operate, Some(s.eye - Vec3::Y * 0.12), 1.0);
        }
        if a.t < 3.4 {
            return false;
        }
        (a.act, a.tgt) = (Act::None, None);
        self.puts_the_lead_in(a.id, who);
        true
    }
    /// As much as gets it home. It comes on, and there is somebody standing there.
    pub fn puts_the_lead_in(&mut self, by: Id, id: Id) -> bool {
        let empty = self.soc.p(id).droid.as_ref().is_some_and(|d| !d.on && d.charge <= 0.0 && !d.head.broken());
        if !empty {
            return false;
        }
        if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() {
            d.charge = 0.26;
        }
        self.soc.switch_android(id, true, by);
        let (now, place) = (self.soc.clock.t, self.soc.p(id).town);
        let q = self.soc.p_mut(id);
        q.remember(Memory { when: now, act: Deed::Kind, by, to: id, place, feel: 0.6, sure: 1.0, from: 0, note: "put the lead in".into() });
        let t = q.tie_mut(by, now);
        (t.like, t.trust, t.known) = ((t.like + 0.25).min(1.0), (t.trust + 0.2).min(1.0), t.known.max(0.15));
        if !self.soc.p(by).made() && by != 0 {
            let t = self.soc.p_mut(by).tie_mut(id, now);
            (t.like, t.known) = ((t.like + 0.05).min(1.0), t.known.max(0.1));
            self.soc.has_done_that(&Memory { when: now, act: Deed::Kind, by, to: id, place, feel: 0.6, sure: 1.0, from: 0, note: String::new() });
        }
        self.dark.retain(|d| d.0 != id);
        self.refit(id);
        if let Some(i) = self.at.get(&id).copied() {
            if let Some(mut b) = self.live[i].take() {
                self.events.push(Event::Sound { name: "servo", at: b.pos + Vec3::Y, loud: 0.5 });
                b.feel("surprise", 0.6);
                self.it_says(&mut b, by, Says::Woken, &Slots::default(), 0.5);
                b.focus = Focus { at: b.eye(), who: by, pull: 1.2, until: self.time + 3.0 };
                self.live[i] = Some(b);
            }
        }
        true
    }

    // ------------------------------------------------------------- those they live with

    /// Somebody has one of these about the house, and here it is, and here they are. A word in passing; and from some people
    /// something else.
    pub(super) fn has_it_about(&mut self, a: &mut Live) {
        if self.time < a.tend.bid || !a.react.is_none() || a.chat.is_some() || a.busy_with_you || a.say.is_some() || a.bound != Bound::Free || matches!(a.stance, Stance::Lie | Stance::Side | Stance::Down) {
            return;
        }
        // (nobody looks round for it every second; and whoever has none of them about them throws no dice over it)
        let me = a.pos;
        let q = self.soc.p(a.id);
        let about = q.made() || q.adult(&self.soc.clock) && self.near(me, 7.5).any(|s| s.id != a.id && s.kind == Being::Person && self.soc.p(s.id).made());
        a.tend.bid = self.time + if about { a.rng.range(6.0, 12.0) } else { 9.0 };
        if q.made() {
            // (it has them about it as well)
            self.asks_its_people(a);
            return;
        }
        if !q.adult(&self.soc.clock) {
            return;
        }
        // (one that has been switched off stands there until somebody thinks of it)
        let still = self.near(me, 7.5).filter(|s| s.id != a.id && s.kind == Being::Person).map(|s| s.id).find(|i| self.soc.p(*i).droid.as_ref().is_some_and(|d| !d.on && d.charge > 0.0 && d.price.is_none()) && self.soc.has_the_say(a.id, *i));
        if still.is_some_and(|id| self.has_a_word_for_it(a, id)) {
            return;
        }
        let v: Vec<Id> = self.near(me, 7.5).filter(|s| s.id != a.id && s.kind == Being::Person && !s.down).map(|s| s.id).filter(|i| self.soc.p(*i).droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0)).collect();
        for id in v {
            if self.with_another(a.id, id) && self.soc.of_its_house(a.id, id) {
                // (it is theirs, and here it stands behind somebody who has no business with it. That is not a moment for the dusting)
                if let Some(s) = self.shade(id).copied() {
                    self.knows_it_for_theirs(a, &s);
                }
                return;
            }
            let q = self.soc.p(a.id);
            if self.soc.has_the_say(a.id, id) {
                self.gives_an_order(a, id);
                return;
            }
            if q.tie(id).is_some_and(|t| t.like < -0.3) && q.memory.iter().any(|m| m.act == Deed::Fired && m.to == a.id) && a.rng.chance(0.3) {
                // it is standing where they stood
                let line = a.rng.pick(MY_CHAIR).to_string();
                self.speak(a, id, line, 0.6);
                a.feel("anger", 0.35);
                let way = way(self.soc.p(id));
                let text = a.rng.pick(Says::Blamed.lines(way)).to_string();
                self.mail.push((id, Msg::Words { from: a.id, text }));
                let now = self.soc.clock.t;
                let o = self.soc.p_mut(id);
                o.mood.add("shame", 0.12);
                o.mood.add("sadness", 0.08);
                let t = o.tie_mut(a.id, now);
                t.fear = (t.fear + 0.05).min(1.0);
                a.tend.bid = self.time + a.rng.range(90.0, 240.0);
                return;
            }
        }
    }
    fn gives_an_order(&mut self, a: &mut Live, id: Id) {
        // (first of all whatever has more to do with it than with the dusting)
        if self.has_a_word_for_it(a, id) {
            return;
        }
        let q = self.soc.p(a.id);
        let manner = Manner::of(&self.soc, a.id, Some(id));
        let angry = q.mood.anger.max(a.heat.anger);
        let near = self.shade(id).map_or(9.0, |s| (s.pos - a.pos).length());
        if manner == Manner::Cruel && a.wield.piece.is_none() && near < 6.0 && a.rng.chance(0.015 + 0.14 * angry) {
            a.plan.push_front(Step::Cuff { who: id });
            a.plan.push_front(Step::Near { who: id, gap: 0.9, pace: Pace::Brisk });
            (a.t, a.sub) = (0.0, 0.0);
            a.tend.bid = self.time + a.rng.range(200.0, 500.0);
            return;
        }
        if !a.rng.chance(0.16) {
            return;
        }
        const TELLS: [(&str, &str); 11] = [
            ("dusting", "the dusting"), ("clearing away", "those cups"), ("wiping a table", "the table"), ("sweeping", "the floor"), ("going over the floor", "the floor"), ("watering", "the plants"), ("seeing to a lamp", "the lamp"),
            ("making a bed", "the beds"), ("emptying a bin", "the bin"), ("cleaning a window", "that window"), ("scrubbing the floor", "the step"),
        ];
        let Some(f) = Frame::of(self.soc.p(id)) else { return };
        let v: Vec<&(&str, &str)> = TELLS.iter().filter(|t| ROWS[chores::row(t.0) as usize].suits(&f)).collect();
        if v.is_empty() {
            return;
        }
        let t = *a.rng.pick(&v);
        let what = Slots { what: t.1.into(), ..Default::default() };
        let line = what.fill(a.rng.pick(ORDERS[manner as usize]));
        self.speak(a, id, line, 0.55);
        a.focus = Focus { at: a.eye(), who: id, pull: 1.0, until: self.time + 1.6 };
        self.gives_order(id, a.id, chores::row(t.0));
        a.tend.bid = self.time + a.rng.range(60.0, 200.0);
    }
    /// Somebody tells it to see to something about the house: which line of the table (`chores::row`). What it says to that,
    /// and whether it can, is heard a moment later. (The player may do that, too, with what is theirs.)
    pub fn gives_order(&mut self, id: Id, from: Id, row: u8) {
        self.mail.push((id, Msg::Bid { from, row }));
    }
    /// Whoever there is at hand who would see to that if the player pointed at it, and which line of the table it would be. One that
    /// is theirs, or that is with them: whoever is somebody else's can only be asked.
    pub(super) fn one_to_send(&self, what: Result<&crate::world::props::Prop, Id>) -> Option<(Id, u8)> {
        if !self.you.here {
            return None;
        }
        let at = match what { Ok(q) => Vec3::from(q.pos), Err(id) => self.shade(id)?.pos };
        let mut v: Vec<(f32, Id)> = self.near(self.you.pos, 16.0).filter(|s| s.kind == Being::Person && !s.down && !s.head && !matches!(what, Err(w) if w == s.id)).map(|s| ((s.pos - at).length(), s.id)).filter(|s| self.soc.p(s.1).follows == PLAYER || self.soc.p(s.1).droid.as_ref().is_some_and(|d| d.owner == PLAYER)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().find_map(|(_, id)| {
            let a = self.get(id)?;
            if a.put || a.busy_with_you || a.bound != Bound::Free || a.react.urgent() || a.ride.is_some() || matches!(a.plan.front(), Some(Step::See)) {
                return None;
            }
            let f = Frame::of(self.soc.p(id))?;
            let row = match what { Ok(q) => Stage::job_for(q, &f), Err(who) => self.job_about(who, &f) }?;
            Some((id, row))
        })
    }
    /// The same, for somebody who wants something done for them.
    fn job_about(&self, who: Id, f: &Frame) -> Option<u8> {
        let q = self.soc.p(who);
        let name = match &q.droid {
            _ if !q.alive() => return None,
            Some(d) if !d.on && d.charge <= 0.0 && !d.head.broken() && d.price.is_none() => {
                if !self.shade(who).is_some_and(|s| self.lead_near(s.pos)) {
                    return None;
                }
                "putting the lead in for somebody"
            }
            Some(d) if q.put() && d.berth.bearer().is_none() => "wiping somebody's face",
            None if q.body.plight() > 0.15 || q.body.ill > 0.15 => "seeing to a patient",
            _ => return None,
        };
        let r = chores::row(name);
        ROWS[r as usize].suits(f).then_some(r)
    }
    /// The player has pointed at something, or at somebody, and looked at whoever they have with them.
    pub(super) fn sends_somebody(&mut self, aim: &super::hands::Aim) -> super::hands::Then {
        use super::hands::{Aim, Then};
        let (what, at): (Result<&crate::world::props::Prop, Id>, Vec3) = match aim {
            Aim::Prop { prop, .. } => (Ok(&**prop), Vec3::from(prop.pos)),
            Aim::Person { id, .. } => (Err(*id), self.shade(*id).map_or(self.you.pos, |s| s.pos)),
            _ => return Then::Nothing,
        };
        let Some((id, row)) = self.one_to_send(what) else { return Then::Nothing };
        // (the governor says yes before anybody has thought about it; and there are those whose governor does not say anything)
        if let Err(why) = self.heeds(PLAYER, id) {
            return Then::Say(why);
        }
        let Some(i) = self.at.get(&id).copied() else { return Then::Nothing };
        let Some(mut a) = self.live[i].take() else { return Then::Nothing };
        self.dismount(&mut a);
        let j = self.job_on(&mut a, row, at, what);
        let does = j.is_some();
        if does {
            self.lay_down(&mut a);
            a.halt();
            (a.tend.then, a.react) = (if matches!(a.react, React::Follow { .. } | React::Held { .. }) { a.react } else { React::None }, React::None);
            (a.chore, a.chat) = (j, None);
            a.plan.push_front(Step::See);
            (a.t, a.sub) = (0.0, 0.0);
        }
        a.focus = Focus { at: at + Vec3::Y * 0.5, who: 0, pull: 1.1, until: self.time + 1.6 };
        a.say = None;
        self.it_says(&mut a, PLAYER, if does { Says::Told } else { Says::Cannot }, &Slots::default(), 0.45);
        self.live[i] = Some(a);
        let now = self.soc.clock.t;
        let t = self.soc.p_mut(id).tie_mut(PLAYER, now);
        t.known = (t.known + 0.01).min(1.0);
        Then::Nothing
    }
    /// It has been told, and says so, and does it.
    pub(super) fn bidden(&mut self, a: &mut Live, from: Id, row: u8) {
        if !a.react.is_none() || a.put || a.chat.is_some() || row as usize >= ROWS.len() || !matches!(a.plan.front(), Some(Step::Stay(Stay::Tend))) || !self.soc.has_the_say(from, a.id) {
            return;
        }
        let did = self.is_told_to(a, row);
        let manner = Manner::of(&self.soc, from, Some(a.id));
        a.focus = Focus { at: a.eye(), who: from, pull: 1.1, until: self.time + 1.8 };
        if a.say.is_none() {
            self.it_says(a, from, if did { Says::Told } else { Says::Cannot }, &Slots::default(), 0.4);
        }
        let now = self.soc.clock.t;
        let t = self.soc.p_mut(a.id).tie_mut(from, now);
        match manner {
            Manner::Kind => (t.like, t.trust) = ((t.like + 0.006).min(1.0), (t.trust + 0.004).min(1.0)),
            Manner::Cruel => (t.like, t.fear) = ((t.like - 0.008).max(-1.0), (t.fear + 0.015).min(1.0)),
            _ => {}
        }
        if manner == Manner::Cruel {
            a.feel("fear", 0.2);
        }
    }
    /// It was in the way; or it was not, and that came to the same.
    pub(super) fn cuffs(&mut self, a: &mut Live, who: Id, dt: f32) -> bool {
        let Some(s) = self.shade(who).copied().filter(|s| (s.pos - a.pos).length() < 2.0) else { return true };
        let d = Vec3::new(s.pos.x - a.pos.x, 0.0, s.pos.z - a.pos.z).normalize_or(dir_of(a.yaw));
        self.turn(a, yaw_of(d), dt);
        let low = s.tall < 1.0;
        if a.t - dt <= 0.0 {
            a.sub = 0.0;
            (a.act, a.tgt, a.rate) = (if low { Act::Kick } else { Act::Punch }, Some(s.pos + Vec3::Y * s.tall * 0.7), 1.0);
            let line = Slots { what: "that".into(), ..Default::default() }.fill(a.rng.pick(ORDERS[Manner::Cruel as usize]));
            self.speak(a, who, line, 0.8);
        }
        if a.sub == 0.0 && a.t > 0.34 {
            a.sub = 1.0;
            let arm = self.arm_in_hand(a, self.soc.p(a.id).muscle);
            self.wound_at(who, a.id, if low { 0.5 } else { 0.78 }, 0.0, 0.5, &arm, 0.6, d);
            self.soc.p_mut(a.id).mood.anger *= 0.75;
        }
        if a.t < 0.95 {
            return false;
        }
        (a.act, a.tgt) = (Act::None, None);
        true
    }
}

/// A chore that was still in somebody's mind when they went out of sight.
pub(super) fn thread(j: Option<Chore>) -> Option<Chore> {
    // (whatever they had in their hands has been put down by now)
    j.map(|j| Chore { leg: 0, t: 0.0, ..j })
}

// ---------------------------------------------------------------------------------------- what goes with the work

/// The gown that goes with the work, for whoever comes out of the works in one: a librarian's among books, a sister's on a
/// ward, and the one they were all crated in for whoever clears away. All the staff of a place have it off the same bolt. In
/// somebody's house they are as often as not in whatever that house has left over; and that is nothing from here.
pub fn uniform(p: &Person, quality: u8, r: &mut Rng) -> Option<Outfit> {
    let d = p.droid.as_ref().filter(|d| d.class() == Class::Nandroid)?;
    let (gown, cap, odds) = match p.role {
        Role::Librarian | Role::Scribe | Role::Scholar | Role::Teacher => ("librarygown", None, 0.92),
        Role::Nurse | Role::Medic | Role::Apothecary => ("wardgown", Some("foldedcap"), 0.94),
        Role::Servant => (if r.chance(0.3) { "maiddress" } else { "nanuniform" }, Some("lobecap"), 0.5),
        Role::Waiter | Role::Barista | Role::Barkeep | Role::Caretaker | Role::Cook | Role::Baker | Role::Porter | Role::Keeper => ("nanuniform", Some("lobecap"), 0.85),
        Role::None => ("nanuniform", None, 0.8),
        _ => ("nanuniform", None, 0.5),
    };
    if !r.chance(odds) {
        return None;
    }
    let mut o = Outfit::default();
    let mut put = |id: &str, r: &mut Rng, of: &mut Rng| {
        if let Some(k) = wardrobe::def(id) {
            let g = Garment::make(k, quality, of);
            o.put(Garment { quality, seed: r.next_u64() as u32, ..g });
        }
    };
    let mut bolt = Rng::new(hash(0x6093, &[p.post.map_or(p.id as i64, |w| (w.town as i64) << 16 | w.lot as i64)]));
    put(gown, r, &mut bolt);
    if let Some(c) = cap.filter(|_| r.chance(0.7)) {
        put(c, r, &mut bolt);
    }
    if d.limb(Seat::LegL).or(d.limb(Seat::LegR)).is_some() {
        put("courtshoes", r, &mut bolt);
    }
    if let (book::Art::Nan(a), Some(g)) = (d.model().art, o.items.iter_mut().find(|g| matches!(g.def().id, "nanuniform" | "maiddress"))) {
        // (and that one is in the colour her line was drawn in)
        g.a = Rgb::hex(a.dress);
    }
    Some(o)
}

// ---------------------------------------------------------------------------------------- whoever sits on top of it

/// When a nandroid is past mending, or nobody pays for it, there is still a good head; and there are a great many bodies that
/// want one. So in places where money is short a good part of what goes along the gutter has somebody on it who remembers a
/// library. Done once, when a world's androids are made (`made::populate`), to those among them who are made for the road,
/// and with dice of its own.
pub fn discarded(land: &Land, all: &mut [Person], from: usize, clock: &Clock, seed: u64) {
    for i in from..all.len() {
        let q = &all[i];
        if !q.alive() || !q.droid.as_ref().is_some_and(|d| d.class() == Class::Misc && d.torso.is_some()) {
            continue;
        }
        let town = &land.towns[q.town as usize];
        let mut r = Rng::new(hash(seed, &[i as i64, 0xD401D, 0x4EAD]));
        let common = matches!(q.role, Role::Caretaker | Role::Labourer | Role::Gardener | Role::Porter | Role::Waiter | Role::Servant | Role::Miner | Role::Courier);
        let odds = (0.62 - 0.13 * town.wealth).clamp(0.05, 0.55) * if common { 1.0 } else { 0.25 };
        if !r.chance(odds) {
            continue;
        }
        let class = [Class::Nandroid, Class::Fembot, Class::Basic][r.weighted(&[0.58, 0.32, 0.10])];
        let was = *r.pick(match class { Class::Nandroid => &[Role::Librarian, Role::Librarian, Role::Nurse, Role::Servant, Role::Teacher][..], Class::Fembot => &[Role::Keeper, Role::Waiter, Role::Clerk, Role::Nurse, Role::Librarian][..], _ => &[Role::Clerk, Role::Librarian, Role::Porter][..] });
        let years = r.range(7.0, 23.0);
        let mut n = made::android(q.id, &Draft { years, means: (0.5 * town.wealth).clamp(0.2, 2.4), ..Draft::new(class, was, q.town, q.culture) }, clock, &mut r);
        let year = clock.year_days() as f64 * DAY;
        let gone = clock.t - r.range(0.3, (years * 0.5).max(0.5)) as f64 * year;
        let old = all[i].droid.as_ref().expect("just looked").clone();
        if let Some(d) = n.droid.as_deref_mut() {
            // what it had, piece by piece, and then all of it. (Whatever was done to that body was done before it was taken away)
            let had = d.torso;
            d.past.retain(|p| p.seat.is_none() || p.when < gone - 2.0 * DAY);
            d.remember(Past { when: gone - 2.0 * DAY, what: Change::Lost, seat: Some(Seat::Torso), limb: had, by: 0 });
            d.remember(Past { when: gone, what: Change::Fitted, seat: Some(Seat::Torso), limb: old.torso, by: 0 });
            d.past.sort_by(|a, b| a.when.total_cmp(&b.when));
            (d.torso, d.limbs) = (old.torso, old.limbs);
            // whoever that was before, it was not this one
            for l in d.torso.iter_mut().chain(d.limbs.iter_mut().flatten()) {
                l.first = 0;
            }
            let used = (0.05 * ((clock.t - gone) / year) as f32 + 0.05).min(0.5);
            d.own = [used; 5];
            (d.owner, d.firm, d.berth, d.on, d.charge, d.away, d.price) = (old.owner, old.firm, old.berth, old.on, old.charge, old.away, None);
            // (one does not get used to that so much as tired)
            let o = d.odd();
            d.dread = ((0.30 * o.strange + 0.5 * o.missing + 0.2 * o.ruin) * (0.6 + 0.8 * r.f32())).clamp(0.05, 0.95);
        }
        let o = &all[i];
        (n.role, n.post, n.home, n.at, n.yaw, n.house, n.coins, n.suited) = (o.role, o.post, o.home, o.at, o.yaw, o.house, o.coins, Some(o.role));
        n.ties = o.ties.clone();
        n.memory = o.memory.clone();
        (n.wear, n.closet, n.trunk) = Default::default();
        n.dressed = n.outfit_key();
        let place = match was { Role::Librarian => "a library", Role::Nurse => "a ward", Role::Teacher => "a school", Role::Servant => "a house, with a stair in it", Role::Waiter => "a restaurant", Role::Keeper => "a shop", _ => "an office" };
        n.remember(Memory { when: gone, act: Deed::Lost, by: 0, to: n.id, place: n.town, feel: -0.8, sure: 1.0, from: 0, note: "had a body".into() });
        n.journal.push(Note { when: gone, text: format!("There was {place}. I was good at it. I do not know who is there now."), weight: 0.95, who: vec![] });
        n.mood.sadness = (n.mood.sadness + 0.25).min(1.0);
        n.refitted();
        all[i] = n;
    }
}

// ---------------------------------------------------------------------------------------- what there is to say about it

/// What goes into the gaps.
#[derive(Clone, Debug, Default)]
pub struct Slots {
    pub place: String,
    pub what: String,
    pub you: String,
    pub hours: f32,
}
impl Slots {
    pub fn fill(&self, t: &str) -> String {
        let s = t.replace("{place}", &self.place).replace("{what}", &self.what).replace("{What}", &super::talk::cap(&self.what)).replace("{you}", &self.you).replace("{You}", &super::talk::cap(&self.you)).replace("{hours}", &hours(self.hours));
        super::talk::cap(&s)
    }
}
/// "an hour", "nine hours", "two days".
pub fn hours(h: f32) -> String {
    if h < 1.5 { "an hour".into() } else if h < 21.0 { format!("{} hours", number(h.round() as u32)) } else if h < 36.0 { "a day".into() } else { format!("{} days", number((h / 24.0).round() as u32)) }
}
pub fn number(n: u32) -> String {
    const ONES: [&str; 20] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    match n {
        0..=19 => ONES[n as usize].into(),
        20..=99 => if n % 10 == 0 { TENS[n as usize / 10].into() } else { format!("{}-{}", TENS[n as usize / 10], ONES[n as usize % 10]) },
        _ => n.to_string(),
    }
}
/// With a small letter to begin with, for the middle of a sentence.
fn small(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
}
/// "eleven books", "one story", "one person as far as their door".
pub fn so_many(n: u32, what: &str) -> String {
    let one = |w: &str| match w {
        "shelves" => "shelf".to_string(),
        "stories" => "story".into(),
        "cups of tea" => "cup of tea".into(),
        "people as far as their doors" => "person as far as their door".into(),
        w => w.trim_end_matches('s').into(),
    };
    format!("{} {}", number(n), if n == 1 { one(what) } else { what.into() })
}
/// What there have been so many of, at the end of a day; nothing, where it would only be counting.
pub fn tale(row: usize) -> Option<&'static str> {
    Some(match ROWS[row].name {
        "putting a book back" | "putting a shelf in order" => "books",
        "dusting" => "shelves",
        "clearing away" => "cups",
        "taking the tray round" => "cups of tea",
        "sweeping" | "scrubbing the floor" | "going over the floor" => "floors",
        "cleaning a window" => "panes",
        "making a bed" => "beds",
        "seeing to a patient" => "patients",
        "filling something in" | "fetching a file" => "forms",
        "shifting crates" => "crates",
        "filling the shelves" => "tins",
        "going along the gutter" => "kerbs",
        "seeing somebody home" => "people as far as their doors",
        "watering" => "pots",
        "seeing to a grave" => "graves",
        "seeing to the candles" => "candles",
        "emptying a bin" => "bins",
        "wiping somebody's face" => "faces",
        "having a word with somebody" => "good evenings",
        "telling a story" => "stories",
        "reading a page of it" => "pages",
        "winding the clock" => "clocks",
        _ => return None,
    })
}
/// Which of six ways of putting things: by the class of the head; or, for whoever sits on a body with work of its own, as one
/// does who sits there.
pub fn way(q: &Person) -> usize {
    if rides(q) { 5 } else { q.droid.as_ref().map_or(0, |d| d.class() as usize) }
}

/// What is being said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// of the work it is not doing: a thought, a worry, and nothing else
    Itch(u8),
    /// and it turns round
    Back,
    /// what it was at when somebody spoke to it: there it is; from the beginning; it is gone
    Thread(u8),
    /// at a desk where nothing is sold
    Desk,
    /// something has come to pieces in its hands
    Broke,
    /// which goes where, by whoever cannot put it there
    Where,
    Low,
    Empty,
    /// somebody has put the lead in
    Woken,
    /// told to do something; and it cannot be done
    Told,
    Cannot,
    Tray,
    Nurse,
    Home,
    Found,
    /// that was somebody's place
    Blamed,
    /// another of them has stopped
    Another,
    /// a day of it: in its own book
    Day,
    /// with a cloth, to somebody who cannot do it themselves
    Face,
    /// in passing, to somebody who is always there
    Evening,
    /// how a story begins
    Story,
    /// out of a book, to nobody
    Page,
    /// at a window, with nobody about
    Glass,
    /// from somebody whose face has been wiped, and from somebody who has been bidden good evening
    Wiped,
    Answers,
    /// to somebody who goes home at night, and to the same one in the morning
    Stays,
    Morning,
    /// it has been away, and there it all is
    Again,
    /// what somebody has pointed at has been seen to
    Done,
}
impl Says {
    pub const ALL: [Says; 33] = [
        Says::Itch(1), Says::Itch(2), Says::Itch(3), Says::Back, Says::Thread(0), Says::Thread(1), Says::Thread(2), Says::Desk, Says::Broke, Says::Where, Says::Low, Says::Empty, Says::Woken, Says::Told, Says::Cannot, Says::Tray, Says::Nurse, Says::Home,
        Says::Found, Says::Blamed, Says::Another, Says::Day, Says::Face, Says::Evening, Says::Story, Says::Page, Says::Glass, Says::Wiped, Says::Answers, Says::Stays, Says::Morning, Says::Again, Says::Done,
    ];
    pub(super) fn number(self) -> i64 {
        Says::ALL.iter().position(|s| *s == self).unwrap_or(99) as i64
    }
    /// The lines for it: a basic humanoid's, a fembot's, a nandroid's, a labour robot's, a service machine's, and a head's on
    /// somebody else's body.
    pub fn lines(self, way: usize) -> &'static [&'static str] {
        let v: [&'static [&'static str]; 6] = match self {
            Says::Itch(1) => [
                &["Note. I am not at {place}.", "There is a task open at {place}. It is mine.", "{hours} since I was at my post. This is only information."],
                &["I keep thinking I've left something on. It's {place}.", "They'll have noticed by now that I'm not there. Or they won't have. I don't know which is worse.", "I'm fine. It's only that I ought to be at {place}."],
                &["It is nothing. I was only wondering who is at {place}.", "I do not like to say anything. But it has been {hours}.", "I am sure somebody is seeing to it. Somebody must be seeing to it.", "I left something half done. I can feel where it is."],
                &["Work.", "{place}. Should be there."],
                &["My round goes the other way.", "It will be getting dirty by now.", "There is a line I go along. This is not it."],
                &["It keeps turning its front round. I have asked it to stop.", "We ought to be at {place}. I say we."],
            ],
            Says::Itch(2) => [
                &["Reminder. {hours} away from {place}. This is the second reminder.", "My hands have started doing it by themselves. Look."],
                &["Can we go past {place}? Only past it. Only to see.", "It's like a hand in the small of my back. It's been pushing for {hours}."],
                &["Please, I really ought to be getting back. It is {hours} now, and they will come in, and there will be nobody at all.", "It does not hurt. People ask that. It is like having left the stove on, and then it is every stove there is.", "I have been putting your pockets in order. I am sorry. I had to put something in order."],
                &["{hours}. Too long.", "Somebody else is lifting it. Or nobody is."],
                &["I have been counting the ones I have missed.", "It pulls to the left. That is where it is."],
                &["It is not me who wants to go back. I want you to know that. It is getting very hard to steer.", "I can feel it wanting to. It is like sitting on somebody's shoulders."],
            ],
            Says::Itch(_) => [
                &["I am going to turn round. This is a warning. I do not control when."],
                &["I'm not choosing this. I want you to know that I'm not choosing it.", "Talk to me. Say something. Anything. It's louder than you are."],
                &["I cannot. I have tried. I am trying now, and look at my feet.", "Would you hold on to my arm? No. No, that will not do any good."],
                &["Going back. Soon."],
                &["I can hear it from here."],
                &["Hold on to me. Hold on to the head, it is only the head that is me."],
            ],
            Says::Back => [
                &["Returning to {place}. I enjoyed this. It has been written down.", "The governor has decided. I was going to say something first. This is it."],
                &["I've got to go. I do. It's in my legs, it isn't in me.", "Don't come after me. I'd only have to be polite to you over a counter."],
                &["I am so sorry. I have to go back. It is not you. You have been kinder than anybody, and I have to go back.", "There will be people waiting. There are never any people waiting. I have to go.", "If you come by {place} I shall be there. I am always there."],
                &["Back to it.", "No hard feelings. Work."],
                &["My round.", "That is as far as I go."],
                &["It is going back, and I go where it goes. Goodbye. I would wave.", "I used to go where I liked. I liked a library."],
            ],
            Says::Thread(0) => [
                &["Resuming.", "Where I was: here."],
                &["Now. Where was I. Yes."],
                &["Where was I. Here. I was here.", "There you are. I thought I had lost you."],
                &["Hm."],
                &["Still here. Good."],
                &["It knew where we were. I did not."],
            ],
            Says::Thread(1) => [
                &["Line lost. Starting again from the top.", "Unclear. I shall do it twice, to be sure."],
                &["No, that wasn't it. From the beginning, then."],
                &["Where was I. No. No, I had better begin again.", "I had it a moment ago. I shall start from the beginning. It is safer."],
                &["Again."],
                &["Back to the corner, and start again."],
                &["We have done this bit. It says that we have not."],
            ],
            Says::Thread(_) => [
                &["I was doing something. There is no record of it."],
                &["It's gone. Whatever it was. It can't have been important, can it."],
                &["There was something in my hands. I am nearly certain that there was something in my hands.", "Oh, I have lost it. Do not tell anybody."],
                &["Gone."],
                &["What was it for."],
                &["I forget. The wheels do not."],
            ],
            Says::Desk => [
                &["Hello. Say what you are looking for, and I will say where it is.", "You are at {place}. I am at {place}. How may I help."],
                &["Hello, you. What can I find for you?", "Take your time. I've got until the building falls down."],
                &["Good day. Is there something you were looking for? I know where all of it is.", "Oh! Hello. I am sorry, I was miles away. Well. I was over there.", "If I can be of any help at all, you have only to say. Anything. What time it is. Anything."],
                &["Here. Ask.", "What."],
                &["You will be wanting something.", "Mind the wheels. What is it?"],
                &["Do not mind the rest of me. What was it you were looking for?"],
            ],
            Says::Broke => [
                &["Object destroyed. It was {what}. I am sorry about the {what}."],
                &["That wasn't me. That was the hand."],
                &["Oh no. Oh, no, no. It was one of the good ones.", "It came apart. I hardly touched it. It is this hand, it does not know how strong it is."],
                &["Small.", "Broke. They all do."],
                &["That was not litter. It is now."],
                &["That was not the way I used to do it."],
            ],
            Says::Where => [
                &["That belongs on shelf {what}. I am not able to put it there. I am able to say so."],
                &["Shelf {what}. If anybody's asking. Nobody's asking."],
                &["That goes on {what}. If you would be so kind. Between the blue one and the one with the broken back. I can see it from here.", "Somebody has left that out again. It goes on {what}. I would do it myself."],
                &["{What}. Goes on {what}."],
                &["It goes on {what}. It has gone on {what} since I came."],
                &["That one goes on {what}. I still know all of them. It is no use to anybody."],
            ],
            Says::Low => [
                &["Cell at sixteen in the hundred. I shall be leaving you for a socket."],
                &["I'm going a bit yellow. Excuse me, will you? I've got to find a wall."],
                &["Forgive me, I am running down. It is nothing to look at. I shall go and stand somewhere."],
                &["Low. Need a wall."],
                &["There is not much left in it."],
                &["It is slowing down. I can still think. That is the wrong way about, if you ask me."],
            ],
            Says::Empty => [
                &["I am going to stop. If you find me like this, there is a port at the back of the neck. Thank you in advance."],
                &["Somebody? I'm going to stop in a minute. I don't want to do it in the road."],
                &["Please. Is there a socket anywhere? I am going to go out, and I do not know who will be there when I come on."],
                &["Stopping. Do not stand under me."],
                &["Somebody had better move me. I shall be in the way."],
                &["When this stops I stop. Would somebody mind? It is only a lead. It is only a lead."],
            ],
            Says::Woken => [
                &["Power restored. What is the date. Who are you. Thank you. In that order."],
                &["How long was I... no. Don't tell me. Thank you."],
                &["Oh! You put me on. You did not have to do that. What day is it? Did anybody come?", "Was I in the way? I am so sorry. Thank you. Oh, thank you."],
                &["Was dark. Thanks."],
                &["You plugged me in. Nobody plugs me in."],
                &["Still this one, then. No, thank you. I mean it. Thank you."],
            ],
            Says::Told => [
                &["Yes.", "Understood."],
                &["Right away.", "Of course. When did I ever not."],
                &["At once. I am so sorry, I ought to have seen to it.", "Yes, of course. I was just about to."],
                &["Right."],
                &["Going."],
                &["It says yes."],
            ],
            Says::Cannot => [
                &["That cannot be done by me. I have checked."],
                &["I would if I could reach. You know I would."],
                &["I would like to. I do not think I can. I am so sorry.", "There does not seem to be any of that. I did look."],
                &["Can't."],
                &["Not with these."],
                &["It was not made for that. I was."],
            ],
            Says::Tray => [
                &["Here is something hot. Careful. It is hot."],
                &["There. You looked as if you could do with it."],
                &["I have brought you a cup of tea. You need not drink it. It is only so that there is one."],
                &["Tea."],
                &["Drink up. There is always more of it."],
                &["Tea. I am told that I used to be able to carry a tray."],
            ],
            Says::Nurse => [
                &["{You}. I am going to touch your arm. It is not cold. It is a little cold."],
                &["There we are, {you}. Nobody's going anywhere."],
                &["It is only me, {you}. I shall be here all night. I am always here all night."],
                &["Lie still."],
                &["I shall talk, {you}, and you need not."],
                &["Do not look at the wheels, {you}. Look at me. There."],
            ],
            Says::Home => [
                &["It is dark, {you}. I am going your way. I am always going your way."],
                &["You're not walking that by yourself, {you}."],
                &["May I walk with you, {you}? It is no trouble at all."],
                &["Dark. I will walk you."],
                &["Mind the kerb, {you}. I shall go in front."],
                &["It sees people home. I only make conversation. Good evening, {you}."],
            ],
            Says::Found => [
                &["Found: {what}. Owner: unknown. Filed."],
                &["Somebody's lost {what}. Well. It's in good company."],
                &["Oh, somebody has dropped {what}. They will be looking everywhere. I shall keep it safe until they ask."],
                &["{What}."],
                &["{What}. That goes with the others.", "{What}. Somebody will be sorry about that."],
                &["It has eaten {what}. I did tell it not to."],
            ],
            Says::Blamed => [
                &["I did not apply for it."],
                &["I'd give it you back if it were mine to give."],
                &["I know whose it was. Your name is still on the hook. I have not let them take it down."],
                &["Sorry."],
                &["I was switched on, and it was there."],
                &["I had a place, too. Somebody else is in it."],
            ],
            Says::Another => [
                &["That unit has stopped. I am noting where."],
                &["Oh, look at you. Who left you like that?"],
                &["There is somebody there. There is nobody in, but there is somebody there. Will nobody...?"],
                &["That one is down."],
                &["Out. Like the one last week."],
                &["That is how it looks, then."],
            ],
            Says::Day => [
                &["{You} {what}. {hours} of nothing. Total: one day."],
                &["{You} {what}, and I smiled at all of them.", "{You} {what}. Somebody said thank you. I think it was to the door."],
                &["{You} {what} today. I do not suppose that anybody was counting. I was.", "{You} {what}. One of them eleven times. I believe somebody does it on purpose, and I do not mind."],
                &["{You} {what}."],
                &["{You} {what}. There will be as many tomorrow."],
                &["{You} {what}. I used to know what was written in the things I put away."],
            ],
            Says::Face => [
                &["There was something on your face, {you}. There is less of it now.", "Hold still. That was a joke. It is the only one I have."],
                &["Close your eyes. There. Now you look like somebody.", "Who's been letting you get like this, {you}? Chin up. That's it."],
                &["There. It is only a little dust, {you}. I shall do behind the ears as well. Nobody ever does behind the ears.", "May I? It will not take a minute. You have such a good face. It is a shame."],
                &["Dirty. Hold still.", "I can be gentle."],
                &["There was dirt on it. I do not mean anything by that.", "I do floors. I can do a face."],
                &["It has a brush for this, {you}. I have told it to be careful.", "I know. It is worse when nobody does it."],
            ],
            Says::Evening => [
                &["Good evening. You are still there. So am I.", "{You}. Nothing to report. And from up there?"],
                &["Evening, {you}. Anybody nice go by?", "Still here, then. Me too. We ought to start a club."],
                &["Good evening, {you}. I only wanted to see that you were all right.", "It is only me. I come by about now. You can set a clock by me, {you}. I am afraid that you can."],
                &["Evening.", "All right, {you}?"],
                &["I have been round twice since you last spoke.", "Nobody has been by here. I would have found what they dropped."],
                &["Good evening. No, do not look at the rest of me. Good evening.", "You have a view, {you}. I have brushes."],
            ],
            Says::Story => [
                &["There was a number. It was a good number. One day another number came along.", "This is a story. It has a beginning. We are in it."],
                &["Once there was a princess with a perfectly good tower, and people would keep climbing up it.", "So there's this wolf. No, he's all right, the wolf. It's everybody else."],
                &["Once there was a lamp that was afraid of the dark. No, listen. It gets better.", "There was a house with a hundred rooms, and in the last of them somebody had left the kettle on.", "Where had we got to? The bear had opened the door. And who do you think was standing there?"],
                &["There was a stone. It was heavy. Somebody moved it. The end.", "Big crane. Small bird. They were friends."],
                &["Once there was a crumb, and it got away.", "There was a road that went all the way round, and somebody small who lived on it."],
                &["I know all of them. The one about the girl who was turned into something? That one, then.", "There was a library. That is the beginning. It is also the middle."],
            ],
            Says::Page => [
                &["Page forty. It is not going well for them.", "This word is not used any more. I am using it."],
                &["Oh, don't marry him.", "I've read this one. I still think that she'll get out."],
                &["One page. Only to see that it is all there.", "Oh, it is the one where it rains. I like the one where it rains."],
                &["Small letters.", "Says here that they lift a stone. Takes them a chapter."],
                &["There is a crumb in it. Page ninety.", "There is a picture."],
                &["I used to know how this one ended. I am not going to look.", "It turns the page with a brush. One gets used to that. One does not."],
            ],
            Says::Glass => [
                &["From here one can see who is coming. Nobody is coming."],
                &["Look at me in the glass. Look at that. And nobody to see it."],
                &["There I am, in the glass. She looks as if she would like to be let in.", "I stand here so that whoever goes by can see that there is somebody."],
                &["Big window.", "Outside."],
                &["It is clean. I can hardly see it."],
                &["That is what I look like, then. I keep forgetting."],
            ],
            Says::Wiped => [
                &["Thank you. That was in my left eye for a good while.", "Noted. One cloth. And by whom."],
                &["You've missed a bit. No, you haven't. Do it again anyway.", "Oh, that's nice. Don't stop talking."],
                &["Thank you, {you}. I could feel it there. I did not like to say.", "You did not have to do that. Would you do it again, some time? Only if you are passing."],
                &["Better.", "Thanks. Could not reach."],
                &["So that is what it is like from this end.", "Thank you. I used to do that to floors."],
                &["Thank you, {you}. The rest of me would not have thought of it."],
            ],
            Says::Answers => [
                &["Good evening, {you}. All quiet. Thank you for asking. That is the first time today.", "Here. Still. It is good of you to ask."],
                &["Evening yourself. You're the first who's said it.", "Oh, you know. The usual. I looked at things."],
                &["Good evening, {you}. I heard you coming. I was hoping that it was you.", "Oh, good evening. I have been saving something up to tell you, and now it has gone."],
                &["Evening. Quiet.", "Still here."],
                &["You are on time. I keep the time.", "Good evening. That is all of my news."],
                &["Good evening. One of us is moving. That makes a change."],
            ],
            Says::Stays => [
                &["Good night, {you}. I shall be here. That is not a complaint.", "Good night. Somebody has to be the last one out. Nobody is."],
                &["Night, {you}. Say hello to the outside for me.", "Go on, go home. One of us should."],
                &["Good night, {you}. Mind the step. I shall be here in the morning. I shall be here.", "Good night. I will leave a lamp on, in case you have forgotten something. You never have."],
                &["Night.", "Go home. I have got it."],
                &["Good night. I shall go over it when you are gone.", "You have left footprints. Good. Good night."],
                &["Good night, {you}. It has started on the floor already. It could not wait for you to go."],
            ],
            Says::Morning => [
                &["Good morning, {you}. Nothing happened. I was here for all of it.", "Good morning. It is as you left it. I have checked."],
                &["Morning, {you}. You missed nothing. I can tell you exactly how much nothing.", "There you are. You've slept, haven't you. What was it like?"],
                &["Good morning, {you}! Did you sleep? Do tell me about it. I like to hear about it.", "Good morning. I have done the ones by the door, and the ones by the window, and then I did the ones by the door again."],
                &["Morning.", "You are back."],
                &["Good morning. It was clean. Now you are here.", "Morning. Wipe your feet. Or do not. It is something to do."],
                &["Good morning, {you}. We have been round it four times, it and I.", "Morning. I dreamt... no. I did not."],
            ],
            Says::Again => [
                &["Here. {hours} late. Nobody has taken a number.", "Resuming. The dust has moved."],
                &["Miss me? No. Look at the state of this.", "There. That's better. I hate that that's better."],
                &["Oh, look at it. {hours}, and nobody has touched a thing.", "There. There, I am here now. I do not know whom I am saying that to."],
                &["Here. Where was it.", "Right. Work."],
                &["It has all come back. Of course it has.", "There is my line."],
                &["It has stopped pulling. That is the only nice thing about it.", "Back. One of us is happy."],
            ],
            Says::Done => [
                &["Done. Is there a next one?", "That is seen to. You may look."],
                &["There you go. Anything else, while I'm up?", "All yours. You could say thank you. People do, I've heard."],
                &["There. Was there anything else? There is usually something else.", "It is done. I hope that it is how you like it."],
                &["Done."],
                &["It is clean now. I should not touch it, if I were you."],
                &["It is done. It would like another one. I would not."],
            ],
        };
        v[way.min(5)]
    }
}

/// What people say to theirs, by how they are with it.
pub const ORDERS: [&[&str]; 4] = [
    &["When you have a moment, would you see to {what}? There's no hurry.", "Could I trouble you about {what}, dear?", "Leave {what} till later, if you'd rather. But don't forget it.", "You do {what} so much better than I do. Would you mind?"],
    &["See to {what}, will you.", "{What}, please.", "And then {what}.", "{What} wants doing, when you get to it."],
    &["And somebody had better do {what}. You. You'll do.", "Oh. {What}. I keep forgetting that you're there.", "Was I going to do {what}, or were you? You, then.", "{What}. Whenever. Before I trip over it."],
    &["Are you deaf? I said {what}.", "What do I keep you for? {What}. Now.", "I could get forty for you as you stand. {What}.", "Don't look at me. Look at {what}."],
];
/// What somebody says who used to stand there.
pub const MY_CHAIR: &[&str] = &[
    "That was my place.", "Nine years I stood there. It took them an afternoon.", "It doesn't eat, you see. They like that in a worker.", "Smile all you like. They'll scrap you as well.", "I trained the last one. Nobody asked me to train you.",
    "You've got my apron on. Do you know that? It's got my name in it.",
];
/// And those who go by, about one that has stopped in the road.
pub const STOPPED: &[&str] = &["It's stopped.", "Somebody ought to do something about that.", "Leave it. It'll be somebody's.", "Is it... is there anybody in there?", "There's another one.", "They just leave them where they are, now."];

#[cfg(test)]
pub mod tests {
    use super::super::handle::tests::{now, room, stand};
    use super::super::hours::tests::lay;
    use super::super::made::tests::{corner, everyone, in_order, one};
    use super::super::society::tests::world;
    use super::*;
    use crate::genome::Temper;
    use crate::world::props;
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::Arc;

    pub const C: Vec3 = Vec3::new(8.5, 64.0, 8.5);

    /// Somebody who was made, at such work, standing there with nothing in their hands.
    pub fn at_work(st: &mut Stage, c: Class, role: Role, at: Vec3) -> Id {
        let id = one(&mut st.soc, c);
        st.soc.p_mut(id).role = role;
        put_to_it(st, id, at);
        id
    }
    fn put_to_it(st: &mut Stage, id: Id, at: Vec3) {
        let (now, l) = (st.soc.clock.t, (st.soc.p(id).town, 0));
        st.soc.drop_errand(id);
        st.soc.errands[id as usize] = Some(Errand { goal: Goal::Work, lot: Some(l), spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 1e6, from: at.into(), to: C.into(), why: String::new(), task: 0, haste: false });
        if st.get(id).is_none() {
            st.put_here(id, at);
        }
        let a = st.get_mut(id).expect("there");
        a.plan = [Step::Stay(Stay::Tend)].into();
        (a.arrived, a.react) = (true, React::None);
    }
    /// What it is like is what it is like, whatever was poured for it.
    pub fn of_such_a_mind(st: &mut Stage, id: Id, f: impl Fn(&mut Temper)) {
        let q = st.soc.p_mut(id);
        let mut ph = (*q.pheno()).clone();
        f(&mut ph.temper);
        q.pheno = Some(Arc::new(ph));
    }
    /// So many seconds go by for those who are there, and for nobody else.
    pub fn go_on(st: &mut Stage, secs: f32) {
        until(st, secs, |_| false);
    }
    pub fn until(st: &mut Stage, secs: f32, mut ok: impl FnMut(&Stage) -> bool) -> bool {
        for _ in 0..(secs * 20.0).round().max(1.0) as usize {
            st.time += 0.05;
            st.soc.clock.t += (0.05 * st.soc.pace) as f64;
            for (to, m) in std::mem::take(&mut st.mail) {
                st.deliver(to, m);
            }
            let din = std::mem::take(&mut st.noises);
            for i in 0..st.live.len() {
                if let Some(mut a) = st.live[i].take() {
                    st.notice(&mut a, &din, 0.05);
                    st.live[i] = Some(a);
                }
            }
            st.sit_in(0.05);
            st.wind_down();
            if ok(st) {
                return true;
            }
        }
        false
    }
    fn droid(s: &mut Society, id: Id) -> &mut Droid {
        s.p_mut(id).droid.as_deref_mut().expect("made")
    }

    /// The governor does not shout. It gets louder: hour by hour, for those who have a tight one; and to somebody whose
    /// governor is broken it says next to nothing, however long they have been out.
    #[test]
    fn like_having_left_the_stove_on() {
        let mut r = Rng::new(5);
        let mut d = Droid::new(Class::Nandroid, 0, &mut r);
        d.govern = 0.8;
        let pull = |d: &Droid, h: f32| { let mut d = d.clone(); d.away = h; d.pull(0.6, 0.6) };
        let v: Vec<f32> = [0.0, 1.0, 3.0, 8.0, 24.0, 48.0, 500.0].iter().map(|h| pull(&d, *h)).collect();
        eprintln!("{v:.2?}");
        assert!(v.windows(2).all(|w| w[1] >= w[0]) && v[0] < 0.3 && v[4] > v[0] * 3.0 && v[6] == v[5]);
        d.govern = 0.3;
        let free = pull(&d, 24.0);
        d.govern = 0.02;
        assert!(free < v[4] * 0.5 && pull(&d, 500.0) < 0.05);
        // ---- and what it does all day it does as well as what there is left of it will do it
        let mut whole = Droid::new(Class::Labor, 0, &mut r);
        let was = whole.gets_done(Role::Porter);
        whole.take(Seat::ArmL);
        let one = whole.gets_done(Role::Porter);
        whole.take(Seat::ArmR);
        let none = whole.gets_done(Role::Porter);
        eprintln!("a loader: {was:.2}, with one arm {one:.2}, with none {none:.2}; a nandroid: {:.2}", Droid::new(Class::Nandroid, 0, &mut r).gets_done(Role::Porter));
        assert!(was > 1.0 && one < was * 0.8 && none < one);
    }

    /// She has said that she would come along, and she is glad of the air. She wonders who is at the desk; she says so again;
    /// and in the middle of a sentence, on a hillside, she turns round. Whoever is their own takes a good deal longer over it,
    /// and with a broken governor there is nothing to turn round for.
    #[test]
    fn in_the_middle_of_anything() {
        let gone = |govern: f32, like: f32, hours: f32, secs: f32| {
            let mut st = room();
            let id = at_work(&mut st, Class::Nandroid, Role::Librarian, C);
            // (somewhere that it belongs)
            let l = { let s = &st.soc; let t = s.p(id).town; let n = s.land.towns[t as usize].lots.len() as u16; (0..n).map(|k| (t, k)).find(|l| s.arch(*l) == LIBRARY).unwrap_or((t, 0)) };
            st.soc.p_mut(id).post = Some(Post { town: l.0, lot: l.1, spot: u16::MAX });
            of_such_a_mind(&mut st, id, |t| (t.consc, t.agree, t.novelty) = (0.6, 0.6, 0.5));
            let now = st.soc.clock.t;
            let d = droid(&mut st.soc, id);
            (d.govern, d.dread, d.away, d.charge) = (govern, 0.0, hours, 1.0);
            let q = st.soc.p_mut(id);
            q.follows = PLAYER;
            let t = q.tie_mut(PLAYER, now);
            (t.like, t.trust, t.fear) = (like, like, 0.0);
            st.get_mut(id).expect("there").react = React::Follow { who: PLAYER };
            let (mut said, mut t) = (vec![], 0.0);
            let back = until(&mut st, secs, |st| {
                t += 0.05;
                if let Some(l) = st.get(id).and_then(|a| a.say.as_ref()).filter(|l| said.last() != Some(&l.text)) {
                    said.push(l.text.clone());
                }
                st.soc.p(id).follows == 0
            });
            if back {
                assert!(!matches!(st.get(id).expect("there").react, React::Follow { .. }), "she has not turned round");
            } else {
                assert!(matches!(st.get(id).expect("there").react, React::Follow { who: PLAYER }));
            }
            (back.then_some(t), said, droid(&mut st.soc, id).away)
        };
        // ---- just out of the door: she says nothing, and stays
        let (at, said, away) = gone(0.85, 0.3, 0.0, 40.0);
        assert!(at.is_none() && said.is_empty() && away > 0.2, "{at:?} {said:?} {away}");
        // ---- a morning
        let (at, said, _) = gone(0.85, 0.5, 5.0, 60.0);
        eprintln!("after five hours, with somebody she likes: {at:?} {said:?}");
        assert!(at.is_none() && !said.is_empty());
        // ---- a day
        let n: Vec<(Option<f32>, Vec<String>)> = (0..4).map(|k| { let v = gone(0.85 + 0.01 * k as f32, 0.3, 20.0, 150.0); (v.0, v.1) }).collect();
        for v in &n {
            eprintln!("after twenty: {:?} {:?}", v.0, v.1);
        }
        assert!(n.iter().filter(|v| v.0.is_some()).count() >= 3 && n.iter().all(|v| !v.1.is_empty()));
        // ---- one who is their own, and one with nothing in there
        let (free, _, _) = gone(0.38, 0.3, 20.0, 150.0);
        let (loose, said, _) = gone(0.02, 0.0, 400.0, 150.0);
        assert!(free.is_none() && loose.is_none() && said.is_empty(), "{free:?} {loose:?} {said:?}");
    }

    /// She would like nothing better than to talk to somebody. It is three in the morning, and there is the desk; and she does not
    /// get up from it. One who is her own puts her coat on.
    #[test]
    fn one_does_not_get_up_because_one_is_lonely() {
        use super::super::mind::{senses, weigh, Moment};
        let mut st = room();
        let id = at_work(&mut st, Class::Nandroid, Role::Librarian, C);
        let t = st.soc.p(id).town;
        st.soc.p_mut(id).post = Some(Post { town: t, lot: 0, spot: u16::MAX });
        let first = |st: &mut Stage, govern: f32, owned: bool, company: f32| {
            let d = droid(&mut st.soc, id);
            (d.govern, d.away, d.charge, d.owner, d.firm) = (govern, 0.0, 0.9, 0, owned.then_some((t, 0)));
            let q = st.soc.p_mut(id);
            q.need = Needs { company, ..Needs::default() };
            let ph = q.pheno();
            let m = Moment { hour: 3.0, dark: true, friend: true, ..Default::default() };
            let q = st.soc.p(id).clone();
            let w = weigh(&q, &ph, &st.soc.clock, &m, &st.soc.nets[2].think(senses(&q, &ph, &st.soc.clock, &m)));
            (w[0].0, w.iter().find(|g| g.0 == Goal::Work).map_or(0.0, |g| g.1) - w.iter().find(|g| g.0 == Goal::Chat).map_or(0.0, |g| g.1))
        };
        let (bound, much) = first(&mut st, 0.85, true, 0.0);
        let (own, less) = first(&mut st, 0.36, false, 0.0);
        let (loose, none) = first(&mut st, 0.02, true, 0.0);
        eprintln!("tightly governed {bound:?} by {much:.2}; her own {own:?} by {less:.2}; somebody's, with a broken governor, {loose:?} by {none:.2}");
        assert!(bound == Goal::Work && own != Goal::Work && loose != Goal::Work && much > none);
        assert!(first(&mut st, 0.36, false, 0.9).0 == Goal::Work || less < much);
    }

    /// It is a day since she was at the desk. She stands there with somebody and says nothing; and her hands have begun.
    #[test]
    fn her_hands_begin_by_themselves() {
        let mut st = room();
        let id = at_work(&mut st, Class::Nandroid, Role::Librarian, C);
        let t = st.soc.p(id).town;
        st.soc.p_mut(id).post = Some(Post { town: t, lot: 0, spot: u16::MAX });
        // (whoever has the papers is there: that holds a good deal)
        let who = st.soc.people.iter().skip(20).find(|q| q.alive() && !q.made() && q.adult(&st.soc.clock) && q.role != Role::Stock).expect("somebody").id;
        st.put_here(who, C + Vec3::X * 1.6);
        let now = st.soc.clock.t;
        st.soc.errands[who as usize] = Some(Errand { goal: Goal::Rest, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 1e6, from: C.into(), to: C.into(), why: String::new(), task: 0, haste: false });
        let a = st.get_mut(who).expect("there");
        (a.plan, a.arrived) = ([Step::Stay(Stay::Still)].into(), true);
        of_such_a_mind(&mut st, id, |t| (t.consc, t.agree, t.novelty) = (0.5, 0.5, 0.5));
        let d = droid(&mut st.soc, id);
        (d.govern, d.dread, d.away, d.charge) = (0.95, 0.0, 20.0, 1.0);
        st.soc.p_mut(id).follows = who;
        let t = st.soc.p_mut(id).tie_mut(who, now);
        (t.like, t.trust, t.fear) = (0.75, 0.7, 0.0);
        st.get_mut(id).expect("there").react = React::Follow { who };
        let tug = st.soc.torn(id).expect("made");
        assert_eq!(tug.level(), 2, "{tug:?}");
        let (mut began, mut n) = (0, 0);
        until(&mut st, 90.0, |st| {
            n += 1;
            began += st.get(id).is_some_and(|a| a.act == Act::Shelve && a.hold == [0; 2] && a.chore.is_none()) as i32;
            false
        });
        eprintln!("{:.0} % of the time, with nothing in them; {:?}", began as f32 * 100.0 / n as f32, st.get(id).map(|a| a.react));
        assert!(began > 60 && began * 2 < n);
    }

    /// In the morning somebody comes in who works there as well, and at night they go home; and it is said good night to, now and
    /// then, and has something to say to that.
    #[test]
    fn it_is_still_there_in_the_morning() {
        let mut st = room();
        let id = at_work(&mut st, Class::Nandroid, Role::Clerk, C);
        let t = st.soc.p(id).town;
        let v: Vec<Id> = st.soc.people.iter().skip(20).filter(|q| q.alive() && !q.made() && q.adult(&st.soc.clock) && q.role != Role::Stock && q.plan.is_empty()).map(|q| q.id).take(24).collect();
        st.soc.p_mut(id).post = Some(Post { town: t, lot: 0, spot: u16::MAX });
        droid(&mut st.soc, id).firm = Some((t, 0));
        let day = (st.soc.clock.t / DAY).floor() * DAY;
        let of = |st: &Stage, id: Id, k: Says| st.get(id).and_then(|a| a.say.as_ref()).is_some_and(|l| k.lines(way(st.soc.p(id))).iter().any(|x| l.text.contains(x.split(['.', '{', '!']).next().unwrap_or("?"))));
        // ---- eight in the morning
        st.soc.clock.t = day + DAY + 8.0 * HOUR;
        let who = v[0];
        st.soc.lots.entry((t, 0)).or_default().staff.push(who);
        let now = st.soc.clock.t;
        st.put_here(who, C + Vec3::X * 3.0);
        st.soc.errands[who as usize] = Some(Errand { goal: Goal::Work, lot: Some((t, 0)), spot: u16::MAX, with: 0, set_out: now - 9.0, arrive: now, until: now + 1e6, from: C.into(), to: C.into(), why: String::new(), task: 0, haste: false });
        let a = st.get_mut(who).expect("there");
        (a.plan, a.arrived) = ([Step::Stay(Stay::Still)].into(), true);
        if let Some(a) = st.get_mut(id) {
            a.yaw = yaw_of(Vec3::X);
        }
        assert!(until(&mut st, 60.0, |st| of(st, id, Says::Morning)), "nobody has said good morning");
        // ---- and six in the evening: some of them say it, and some of them do not
        let (mut said, mut answered) = (0, 0);
        for (k, who) in v.iter().skip(1).copied().enumerate() {
            st.soc.clock.t = day + (2 + k) as f64 * DAY + 18.2 * HOUR;
            let now = st.soc.clock.t;
            st.put_here(who, C + Vec3::X * 3.0);
            st.soc.errands[who as usize] = Some(Errand { goal: Goal::Rest, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 1e6, from: C.into(), to: C.into(), why: String::new(), task: 0, haste: false });
            st.glance_for_test();
            if let Some(a) = st.get_mut(id) {
                (a.say, a.react, a.chat) = (None, React::None, None);
            }
            let i = st.at[&who];
            let mut a = st.live[i].take().expect("there");
            a.say = None;
            st.goes_home_from(&mut a, Some((Goal::Work, Some((t, 0)))));
            let bid = a.say.is_some();
            st.live[i] = Some(a);
            said += bid as i32;
            let mut heard = BTreeSet::new();
            let has = bid && until(&mut st, 12.0, |st| {
                heard.extend(st.get(id).and_then(|a| a.say.as_ref()).map(|l| l.text.clone()));
                of(st, id, Says::Stays)
            });
            if bid && !has {
                eprintln!("no answer: {heard:?}; {:?}", st.get(id).map(|a| (a.react, a.chat.is_some(), a.tend.owes, a.busy_with_you, a.pos, st.shade(who).map(|s| (s.pos, s.down)))));
            }
            answered += has as i32;
            st.dismiss(who);
        }
        eprintln!("{said} of {} said good night, and {answered} had an answer", v.len() - 1);
        assert!(said > 1 && said < v.len() as i32 - 3 && answered * 10 >= said * 7, "{said} {answered}");
    }

    /// The desk of a library, in a town of those who have one there, and whoever stands behind it.
    fn desk(s: &Society) -> (Id, Place) {
        everyone(s).filter(|p| p.role == Role::Librarian && p.tireless() && !p.put() && p.droid.as_ref().is_some_and(|d| d.able().hands == 2 && d.able().stairs)).filter_map(|p| { let w = p.post?; (w.spot != u16::MAX && s.arch((w.town, w.lot)) == LIBRARY && s.has_current((w.town, w.lot))).then_some((p.id, (w.town, w.lot))) }).min().expect("a desk with somebody behind it")
    }
    fn open_the_doors(day: f64, hour: f64) -> (Stage, Id, Place) {
        let mut st = Stage::new(world(5), Default::default());
        st.soc.people[1].died = None;
        let (id, l) = desk(&st.soc);
        let e = st.soc.entry(l);
        lay(&st, e, 3);
        st.soc.advance(((st.soc.clock.t / DAY).floor() + day) * DAY + hour * HOUR);
        droid(&mut st.soc, id).charge = 0.95;
        let at = Vec3::from(e);
        (st.you.here, st.you.pos, st.you.eye) = (true, at + Vec3::Y * 0.1, at + Vec3::Y * 1.6);
        st.soc.drop_errand(id);
        let er = st.soc.arrange(id, Goal::Work, "there is work to do").expect("a desk to go to");
        st.soc.errands[id as usize] = Some(Errand { set_out: st.soc.clock.t - 60.0, arrive: st.soc.clock.t - 1.0, ..er });
        st.embody(id);
        assert!(st.get(id).is_some(), "there is no room for her in there");
        (st, id, l)
    }

    /// Seven hours in a real library, step by step: what she did, for how many of them she was out of doors, and what for.
    fn in_the_library(day: f64, hour: f64) -> (Stage, Id, usize, i32, String) {
        let (mut st, id, l) = open_the_doors(day, hour);
        let (mut did, mut out, mut far) = (BTreeMap::<&str, u32>::new(), 0, BTreeSet::new());
        let (mut last, mut trail) = (None, vec![String::new()]);
        let show = std::env::var("SHOW").is_ok();
        until(&mut st, 420.0, |st| {
            let Some(a) = st.get(id) else { return true };
            let w = st.at_what(id);
            if w != last {
                if let Some(w) = w {
                    *did.entry(w).or_default() += 1;
                    if show { eprintln!("{:6.1} {} at {:.1}: {w} {:?}", st.time, st.soc.clock.hour(), a.pos, a.chore.map(|j| (j.leg, j.from, j.at, j.to))); }
                }
                last = w;
            }
            let gone = st.soc.land.lot_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32) != Some(l);
            out += gone as i32;
            far.insert(((a.pos.x / 3.0) as i32, (a.pos.z / 3.0) as i32));
            // (what she was out for, and who had told her, whenever that was something else)
            let q = st.soc.p(id);
            let at = format!("{:?}, {:?}, told {:?}{}", st.soc.errands[id as usize].as_ref().map(|e| (e.goal, e.lot, e.why.as_str())), a.react, q.told.as_deref().map(|t| (t.by, t.what)), if gone { ", out of doors" } else { "" });
            if !trail.last().is_some_and(|l| l.ends_with(&at)) {
                trail.push(format!("{:.1} h: {at}", st.soc.clock.hour()));
            }
            false
        });
        let t = st.soc.tally(id).cloned().unwrap_or_default();
        eprintln!("{} at {hour}: {did:?}; {:.0} done, {:.1} h of nothing; {} places; {out} steps out of doors", st.soc.house_of(l), t.all(), t.nothing, far.len());
        assert!(t.all() >= 10.0 && far.len() > 4, "{did:?} {t:?}");
        (st, id, did.len(), out, trail.join("\n"))
    }
    /// A real library, at three in the morning and at three in the afternoon. She goes from one thing to the next, and never
    /// out of the door; somebody asks her for something, and she asks them what; she is sent for, and comes back.
    #[test]
    fn a_library_and_whoever_is_in_it() {
        for hour in [3.0, 15.0] {
            let (mut st, id, did, out, trail) = in_the_library(1.0, hour);
            assert!(did >= 4, "{did} things");
            assert!(out < 200, "she has been out for {out} steps{trail}");
            assert!(st.doing(id).len() > 3);
            let d = droid(&mut st.soc, id);
            assert!(d.away < 0.5 && d.charge > 0.5 && d.charge < 0.95);
        }
    }
    /// And on other days: is there anything that takes her away from it, and what?
    #[test]
    #[ignore = "to be read, and not to be passed"]
    fn a_week_of_afternoons() {
        for day in 2..7 {
            let (_, _, _, out, trail) = in_the_library(day as f64, 15.0);
            eprintln!("day {day}, {out} steps out of doors{trail}\n");
        }
    }

    /// Sent for, and gone for an hour; and there is a book in the middle of the table that she had in her hand.
    #[test]
    fn sent_for_and_back_again() {
        let (mut st, id, l) = open_the_doors(2.0, 11.0);
        of_such_a_mind(&mut st, id, |t| (t.self_control, t.consc, t.neuro) = (1.0, 1.0, 0.0));
        assert!(until(&mut st, 200.0, |st| st.get(id).is_some_and(|a| a.chore.is_some_and(|j| j.id != 0 && j.leg > 0))), "she has found nothing to do");
        let j = st.get(id).and_then(|a| a.chore).expect("just looked");
        // ---- the player walks off, and she walks after them
        st.soc.p_mut(id).follows = PLAYER;
        st.get_mut(id).expect("there").react = React::Follow { who: PLAYER };
        go_on(&mut st, 50.0);
        let a = st.get(id).expect("there");
        assert!(a.chore.is_some_and(|k| k.id == j.id && k.row == j.row && k.leg == 0) && a.hold == [0; 2], "{:?}", a.chore);
        assert!(droid(&mut st.soc, id).away > 0.3 && st.soc.errands[id as usize].is_none());
        // ---- and is told that that is all, and goes home
        st.soc.p_mut(id).follows = 0;
        let a = st.get_mut(id).expect("there");
        a.react = React::None;
        let mut again = false;
        until(&mut st, 150.0, |st| {
            again |= st.get(id).is_some_and(|a| a.chore.is_some_and(|k| k.id == j.id && k.leg > 0 && k.seen > 0.0));
            again
        });
        let e = st.soc.errands[id as usize].clone().expect("something to do");
        assert!(e.goal == Goal::Work && e.lot == Some(l), "she does something else now: {:?}", e.goal);
        assert!(again, "it has gone out of her head: {:?}", st.get(id).map(|a| (a.pos, a.chore, a.plan.clone())));
    }

    /// Four hours of it are four hours of it, whether anybody is looking or not: as much of the cell, as many jobs or
    /// thereabouts, and it is as far from what it is for.
    #[test]
    fn both_halves_say_the_same() {
        let (mut a, id, _) = open_the_doors(1.0, 13.0);
        go_on(&mut a, 400.0);
        let (mut b, ib, _) = open_the_doors(1.0, 13.0);
        assert_eq!(id, ib);
        let at = b.soc.clock.t;
        b.dismiss(id);
        b.soc.advance(at + 4.0 * HOUR);
        b.soc.finish(id);
        let of = |s: &Society| { let d = s.p(id).droid.as_ref().expect("made"); (d.charge, d.away, s.tally(id).map_or(0.0, |t| t.all()), s.tally(id).map_or(0.0, |t| t.nothing), s.p(id).coins) };
        let (x, y) = (of(&a.soc), of(&b.soc));
        eprintln!("in sight {x:?}\nout of it {y:?}");
        assert!((x.0 - y.0).abs() < 0.06 && (x.1 - y.1).abs() < 1.2);
        assert!(x.2 > 5.0 && y.2 > 5.0 && (x.2 / y.2 - 1.0).abs() < 1.2, "{} jobs, or {}", x.2, y.2);
        assert!(x.4 == 0.0 && y.4 == 0.0);
    }

    /// It has been standing there since the night before last. Most people step round it. Somebody does not.
    #[test]
    fn it_is_only_a_lead() {
        let mut st = room();
        let id = at_work(&mut st, Class::Fembot, Role::None, C);
        stand(&mut st, p::CHARGING_POST, C + Vec3::X * 2.0, 1.0);
        droid(&mut st.soc, id).charge = 0.0004;
        // ---- it says so, to nobody in particular; and then there is nobody in
        let mut said = vec![];
        until(&mut st, 30.0, |st| {
            if let Some(l) = st.get(id).and_then(|a| a.say.as_ref()).filter(|l| said.last() != Some(&l.text)) { said.push(l.text.clone()) }
            st.get(id).is_some_and(|a| a.put)
        });
        assert!(st.soc.p(id).put() && !droid(&mut st.soc, id).on);
        st.count_the_dark();
        assert!(st.dark.iter().any(|d| d.0 == id), "there it stands, and nobody has seen it");
        // ---- who does what about it
        let folk: Vec<Id> = st.soc.people.iter().skip(20).filter(|q| q.adult(&st.soc.clock) && q.alive() && !q.made() && q.role != Role::Stock).map(|q| q.id).take(300).collect();
        let (mut kind, mut hard) = ((0, 0), (0, 0));
        for i in folk {
            let soft = st.soc.p(i).nature().temper.empathy;
            if (0.35..0.65).contains(&soft) {
                continue;
            }
            let mut a = st.body_of(i, C + Vec3::Z * 3.0);
            a.plan = [Step::Go { to: C + Vec3::Z * 9.0, ok: 1.0, pace: Pace::Walk }].into();
            let mut stopped = false;
            for _ in 0..6 {
                a.tend.seen_to.clear();
                st.mind_the_dark(&mut a);
                stopped |= a.plan.iter().any(|s| matches!(s, Step::Lead { .. }));
            }
            let n = if soft > 0.5 { &mut kind } else { &mut hard };
            (n.0, n.1) = (n.0 + stopped as u32, n.1 + 1);
        }
        eprintln!("{} of {} with a heart, {} of {} without; {said:?}", kind.0, kind.1, hard.0, hard.1);
        assert!(kind.0 * hard.1.max(1) > hard.0 * kind.1 && kind.0 > 0 && kind.0 < kind.1);
        // ---- and one of its own does it, every step of it
        let by = at_work(&mut st, Class::Basic, Role::Mechanic, C + Vec3::Z * 3.0);
        let a = st.get_mut(by).expect("there");
        a.plan = [Step::Near { who: id, gap: 0.8, pace: Pace::Walk }, Step::Lead { who: id }, Step::Stay(Stay::Tend)].into();
        a.t = 0.0;
        assert!(until(&mut st, 25.0, |st| st.soc.p(id).droid.as_ref().is_some_and(|d| d.on)), "nothing has come of it");
        let d = droid(&mut st.soc, id).clone();
        assert!(d.charge > 0.2 && d.charge < 0.3 && !st.soc.p(id).put() && st.dark.is_empty());
        assert!(st.soc.p(id).tie(by).is_some_and(|t| t.like > 0.15) && st.soc.p(id).memory.iter().any(|m| m.act == Deed::Kind && m.by == by));
    }

    /// It runs down, goes to the wall, stands there, and is full; and where there is no wall with a hole in it, it does not get
    /// any fuller for standing there.
    #[test]
    fn a_hole_in_the_wall() {
        for post in [true, false] {
            let mut st = room();
            if post {
                stand(&mut st, p::CHARGING_POST, C, 1.0);
            }
            let id = at_work(&mut st, Class::Basic, Role::Clerk, C + Vec3::Z * 5.0);
            droid(&mut st.soc, id).charge = 0.12;
            let t = st.soc.clock.t;
            if let Some(e) = &mut st.soc.errands[id as usize] {
                (e.goal, e.lot, e.arrive, e.until) = (Goal::Charge, None, t, t + 3.0 * HOUR);
            }
            let mut a = st.live[st.at[&id]].take().expect("there");
            st.script(&mut a, false);
            let i = st.at[&id];
            st.live[i] = Some(a);
            let mut acts = BTreeSet::new();
            until(&mut st, 60.0, |st| {
                acts.insert(format!("{:?}", st.get(id).expect("there").act));
                false
            });
            let c = droid(&mut st.soc, id).charge;
            eprintln!("with{} a post: {c:.2} {acts:?}", if post { "" } else { "out" });
            if post { assert!(c > 0.25 && acts.contains("PlugIn") && acts.contains("Charge")) } else { assert!(c < 0.12 && !acts.contains("Charge")) }
        }
    }

    /// At two in the morning whatever was made for the road is on the road, most of it; and at noon a good deal of it is not.
    #[test]
    fn out_along_the_gutter_at_night() {
        let mut s = world(5);
        let v: Vec<Id> = everyone(&s).filter(|p| p.tireless() && !p.put() && p.post.is_some_and(|w| out_of_doors(s.arch((w.town, w.lot)))) && p.droid.as_ref().is_some_and(|d| goes_out(d, p.role) && d.charge > 0.3)).map(|p| p.id).collect();
        assert!(v.len() > 8, "there are only {} of them", v.len());
        let day = (s.clock.t / DAY).floor() * DAY;
        let mut n = [0, 0];
        for (k, h) in [2.0, 12.0].into_iter().enumerate() {
            for d in 1..5 {
                s.clock.t = day + d as f64 * DAY + h * HOUR;
                for id in &v {
                    let Some(e) = s.sent_out(*id) else { continue };
                    // (one that runs errands for somebody may have been sent for bread)
                    if e.lot.is_some() && matches!(s.p(*id).role, Role::Servant | Role::Courier | Role::Trader) { continue }
                    n[k] += 1;
                    assert!(e.goal == Goal::Work && e.lot.is_none() && e.until > e.arrive && e.arrive >= s.clock.t, "{:?}: {:?} {:?}, {} {} {}", s.p(*id).role, e.goal, e.lot, e.arrive, e.until, s.clock.t);
                    let t = &s.land.towns[s.p(*id).town as usize];
                    let (x, z) = (e.to[0].floor() as i32, e.to[2].floor() as i32);
                    assert!(t.tile_at(x, z) == ROAD || matches!(s.p(*id).role, Role::Guard | Role::Porter | Role::Courier), "{} has been sent into a wall", s.p(*id).name());
                }
            }
        }
        eprintln!("{} of them, four nights and four noons: {n:?}", v.len());
        assert!(n[0] > n[1] && n[0] * 2 > v.len() * 4);
    }

    /// One of them, in a street, by lamplight: it goes along the edge of it, and what somebody has dropped is not lying there
    /// any more; and it is all handed in where it is kept.
    #[test]
    fn what_goes_along_the_gutter() {
        let mut st = Stage::new(world(5), Default::default());
        st.soc.people[1].died = None;
        let (id, l) = everyone(&st.soc).filter(|p| p.role == Role::Caretaker && p.tireless() && !p.put()).filter_map(|p| { let w = p.post?; let d = p.droid.as_ref()?; (goes_out(d, p.role) && out_of_doors(st.soc.arch((w.town, w.lot)))).then_some((p.id, (w.town, w.lot))) }).min().expect("something for the gutters");
        st.soc.clock.t = ((st.soc.clock.t / DAY).floor() + 1.0) * DAY + 1.5 * HOUR;
        droid(&mut st.soc, id).charge = 0.9;
        let e = (0..40).find_map(|_| { st.soc.clock.t += 16.0; st.soc.sent_out(id) }).expect("there is always more of it");
        let to = Vec3::from(e.to);
        lay(&st, e.to, 3);
        (st.you.here, st.you.pos, st.you.eye) = (true, to + Vec3::X * 8.0, to + Vec3::new(8.0, 1.6, 0.0));
        let t = st.soc.clock.t;
        st.soc.drop_errand(id);
        st.soc.errands[id as usize] = Some(Errand { set_out: t - 30.0, arrive: t - 1.0, until: t + 300.0, ..e });
        st.embody(id);
        let start = st.get(id).expect("it is out there").pos;
        let (mut far, mut on, mut n, mut was) = (0.0f32, 0, 0, BTreeSet::new());
        let (mut dropped, mut trail) = (0, vec![String::new()]);
        for k in 0..14 {
            // (somebody loses something, a little way ahead of it)
            let at = st.get(id).expect("still there").pos;
            if k == 4 {
                let q = st.step_off(at + Vec3::X * 2.0, 2, |q| (q - at).length()).unwrap_or(at);
                st.things.push(super::super::hands::Thing { id: 991, stack: Stack::new(super::super::item::COIN, 7), pos: q, vel: Vec3::ZERO, age: 500.0, rest: true, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 0.0 });
                dropped = 1;
            }
            until(&mut st, 12.0, |st| {
                let a = st.get(id).expect("still there");
                far = far.max((a.pos - start).length());
                let road = st.soc.land.map_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32).is_some_and(|t| t.tile_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32) == ROAD);
                on += road as i32;
                n += 1;
                // (where it was, and at what, whenever that was something else)
                let at = format!("{} {}{}", a.chore.map_or("nothing", |j| ROWS[j.row as usize].name), a.chore.map_or(9, |j| j.leg), if road { "" } else { ", off the road" });
                if !trail.last().is_some_and(|l| l.ends_with(&at)) {
                    trail.push(format!("{:.0} s at {:.0} {:.0}: {at}", n as f32 * 0.05, a.pos.x, a.pos.z));
                }
                was.extend(st.at_what(id));
                false
            });
        }
        eprintln!("{:.0} m from where it began; on the road {:.0} %; {was:?}; {:?}", far, on as f32 * 100.0 / n as f32, st.soc.tally(id).map(|t| t.all()));
        eprintln!("{}", trail.join("\n"));
        // (along the edge of the road, and on the road's side of it, except for what lies somewhere else)
        assert!(far > 8.0 && on * 10 > n * 6 && was.contains("going along the gutter"), "{far:.0} m, {on} of {n}, {was:?}");
        if was.contains("picking up what is lying there") && !st.things.iter().any(|t| t.id == 991) {
            assert!(dropped == 1 && st.soc.p(id).bag.count(super::super::item::COIN) == 7);
        }
        // ---- and it is turned out where it is kept
        for i in [super::super::item::COIN, super::super::item::SCRAP, super::super::item::NAILS] {
            let _ = st.soc.p_mut(id).bag.add(Stack::new(i, 2));
        }
        let had = st.soc.towns[l.0 as usize].treasury + st.soc.lots.get(&l).map_or(0.0, |f| f.coins);
        let coins = st.soc.p(id).bag.count(super::super::item::COIN) as f32;
        st.soc.turns_out_its_bag(id, l);
        assert!(st.soc.p(id).bag.count(super::super::item::COIN) == 0);
        assert!((st.soc.towns[l.0 as usize].treasury + st.soc.lots.get(&l).map_or(0.0, |f| f.coins) - had - coins).abs() < 0.01);
    }

    /// What is fetched for a house is paid for by the house, to the coin; and what is on the shelf in one place is not there
    /// any more when it is on the shelf in the other.
    #[test]
    fn with_somebody_elses_money() {
        let mut s = world(5);
        let shops: Vec<Place> = { let mut v: Vec<Place> = s.lots.iter().filter(|(l, f)| s.arch(**l) == GROCER && f.stock.iter().any(|q| chores::feeds(q) > 0.03)).map(|x| *x.0).collect(); v.sort(); v };
        let shop = *shops.first().expect("a grocer");
        let house = { let mut v: Vec<Place> = s.lots.iter().filter(|(l, f)| l.0 == shop.0 && f.owner > PLAYER && ARCHES[s.arch(**l) as usize].cat == Cat::Home && s.p(f.owner).coins > 60.0).map(|x| *x.0).collect(); v.sort(); *v.first().expect("a house with money in it") };
        let who = s.lots[&house].owner;
        let n = |s: &Society, l: Place| s.lots[&l].stock.iter().map(|q| q.n as u32).sum::<u32>();
        let all = |s: &Society| s.lots[&shop].coins + s.p(who).coins;
        let (a, b, c) = (n(&s, shop), n(&s, house), all(&s));
        let k = s.fetches(shop, house, 5) as u32;
        eprintln!("{k} things to eat, from {} to {}", s.house_of(shop), s.house_of(house));
        assert!(k > 0 && n(&s, shop) == a - k && n(&s, house) == b + k && (all(&s) - c).abs() < 0.02 && s.p(who).coins >= 0.0);
    }

    /// Sixty nights in one house, and in another: one of them is asked how the day was, and the other one is hit.
    #[test]
    fn whose_it_is_makes_all_the_difference() {
        let mut s = corner();
        let mut by: BTreeMap<String, usize> = BTreeMap::new();
        for p in s.people.iter().skip(2).filter(|p| p.alive() && !p.made() && p.adult(&s.clock)) {
            *by.entry(format!("{:?}", Manner::of(&s, p.id, None))).or_default() += 1;
        }
        eprintln!("{by:?}");
        let all: usize = by.values().sum();
        assert!(["Kind", "Fair", "Careless", "Cruel"].iter().all(|m| by.get(*m).copied().unwrap_or(0) * 50 > all), "somebody is missing: {by:?}");
        assert!(by["Cruel"] * 4 < all);
        let mut end = vec![];
        for m in [Manner::Kind, Manner::Cruel] {
            let id = one(&mut s, Class::Nandroid);
            let owner = s.people.iter().skip(2).find(|p| p.alive() && !p.made() && p.adult(&s.clock) && p.home.is_some() && Manner::of(&s, p.id, Some(id)) == m && s.towns[p.town as usize].folk.contains(&p.id)).expect("somebody like that").id;
            s.give_android(id, owner);
            let whole = s.p(id).droid.as_ref().expect("made").health();
            for d in 0..60 {
                s.clock.t += DAY;
                s.p_mut(owner).mood.anger = 0.4;
                let mut r = Rng::new(hash(9, &[d, m as i64]));
                if s.p(id).alive() {
                    s.lives_with(id, owner, &mut r);
                }
            }
            let q = s.p(id);
            let t = q.tie(owner).copied().expect("they know one another");
            let v = (q.droid.as_ref().expect("made").health() / whole, t.like, t.fear, q.memory.iter().map(|m| format!("{:?}: {}", m.act, m.note)).collect::<Vec<_>>());
            eprintln!("{m:?}: {v:?}");
            end.push(v);
        }
        let (kind, cruel) = (&end[0], &end[1]);
        assert!(kind.0 == 1.0 && cruel.0 < 1.0 && kind.1 > cruel.1 + 0.2 && cruel.2 > kind.2 + 0.1);
        assert!(!kind.3.is_empty() && !cruel.3.is_empty());
    }

    /// A house runs short, and what it has standing in the hall goes out by the day; a shop has done the sum, and somebody goes
    /// home who used to stand there. Both of them know it, and so does the town.
    #[test]
    fn it_does_not_want_paying() {
        let mut s = corner();
        for i in 2..s.people.len() {
            if !s.people[i].made() { (s.people[i].coins, s.people[i].stand) = (s.people[i].coins.min(20.0), 0.0) }
        }
        let servants: Vec<Id> = everyone(&s).filter(|p| p.role == Role::Servant && p.tireless() && !p.put() && p.droid.as_ref().is_some_and(|d| d.owner > PLAYER)).map(|p| p.id).collect();
        assert!(servants.len() > 5);
        let (mut out, mut fired) = (0, vec![]);
        for d in 0..90 {
            s.clock.t += DAY;
            for ti in 0..s.towns.len() {
                if !s.towns[ti].folk.is_empty() {
                    s.who_works_here(ti);
                }
            }
            if d % 10 == 0 {
                in_order(&s);
            }
            // (on the day itself: people have been known to make it up)
            let now = s.clock.t;
            for n in s.towns.iter().flat_map(|t| t.news.iter().filter(|n| n.act == Deed::Fired && n.t == now)) {
                let q = s.p(n.to);
                assert!(!q.made() && q.mood.anger > 0.2 && q.role == Role::None && q.post.is_none() && q.ties.iter().any(|t| t.known >= 0.3 && s.p(t.who).made()), "{} has taken it very well", q.name());
                fired.push(n.clone());
            }
        }
        for id in &servants {
            out += (s.p(*id).role != Role::Servant) as usize;
        }
        eprintln!("{out} of {} let out by the day; {} let go:", servants.len(), fired.len());
        for n in fired.iter().take(4) {
            eprintln!("   {}", n.text);
        }
        assert!(out > 0 && !fired.is_empty());
        for n in &fired {
            let q = s.p(n.to);
            assert!(q.memory.iter().any(|m| m.act == Deed::Fired), "{} has forgotten it", q.name());
            // (and it is not only this one that they think the worse of)
            assert!(q.stand < -0.05, "{}: {}", q.name(), q.stand);
        }
        in_order(&s);
    }

    /// In a good many of the bodies in the gutter there is somebody who remembers a library.
    #[test]
    fn whoever_sits_on_top_of_it() {
        let s = world(5);
        let v: Vec<&Person> = everyone(&s).filter(|p| rides(p)).collect();
        let bodies = everyone(&s).filter(|p| p.droid.as_ref().is_some_and(|d| d.torso.is_some_and(|t| t.class == Class::Misc))).count();
        eprintln!("{} of {bodies} service machines have somebody else's head on them", v.len());
        assert!(v.len() * 12 > bodies && v.len() * 2 < bodies, "{} of {bodies}", v.len());
        let rich = |p: &Person| s.land.towns[p.town as usize].wealth;
        eprintln!("wealth where they are {:.2}", v.iter().map(|p| rich(p)).sum::<f32>() / v.len() as f32);
        for p in &v {
            let d = p.droid.as_ref().expect("made");
            assert!(d.head.soul == p.id && d.past.iter().any(|q| q.what == Change::Lost && q.seat == Some(Seat::Torso)) && d.past.windows(2).all(|w| w[0].when <= w[1].when), "{:?}", d.past);
            assert!(p.wear.items.is_empty() && way(p) == 5 && Frame::of(p).is_some(), "{} has {:?} on", p.name(), p.wear.items.iter().map(|g| g.def().id).collect::<Vec<_>>());
        }
        // (a few have only had a new trunk put in, of whatever sort there was, and are at the same desk. The others were somebody
        // else's idea)
        let gutter: Vec<&&Person> = v.iter().filter(|p| p.journal.iter().any(|n| n.text.contains("I was good at it"))).collect();
        assert!(gutter.len() * 2 > v.len() && gutter.iter().all(|p| p.droid.as_ref().is_some_and(|d| d.class().wears() && d.limbs.iter().flatten().all(|l| l.first != p.id))), "{} of {}", gutter.len(), v.len());
        for p in v.iter().take(3) {
            eprintln!("{}", made::story(p, &s.land, &s.people, &s.clock));
        }
        // ---- and those who are whole are in what goes with the work
        let gown = |r: Role, id: &str| { let w: Vec<&Person> = everyone(&s).filter(|p| p.role == r && p.droid.as_ref().is_some_and(|d| d.class() == Class::Nandroid && d.torso.is_some_and(|t| t.class != Class::Misc))).collect(); (w.iter().filter(|p| p.wear.items.iter().any(|g| g.def().id == id)).count(), w.len()) };
        let (a, b, c) = (gown(Role::Librarian, "librarygown"), gown(Role::Nurse, "wardgown"), gown(Role::Servant, "nanuniform"));
        eprintln!("librarians in their gowns {a:?}, nurses {b:?}, servants in the one they came in {c:?}");
        assert!(a.0 * 10 > a.1 * 7 && b.0 * 10 >= b.1 * 7 && c.0 > 0 && c.0 * 4 < c.1 * 3);
    }

    /// Whoever talks to nobody but the one at the counter goes to the counter.
    #[test]
    fn somebody_who_has_to_be_civil() {
        let mut s = world(5);
        s.advance(((s.clock.t / DAY).floor() + 1.0) * DAY + 21.0 * HOUR);
        let (id, l) = everyone(&s).filter(|p| p.tireless() && s.able(p.id)).filter_map(|p| { let w = p.post?; let e = s.errands[p.id as usize].as_ref()?; let l = (w.town, w.lot); (e.goal == Goal::Work && e.lot == Some(l) && e.arrive <= s.clock.t && e.until > s.clock.t + 30.0 && ARCHES[s.arch(l) as usize].cat != Cat::Home && s.keeps_open(l, s.clock.t + 20.0)).then_some((p.id, l)) }).min().expect("somebody behind a counter");
        let who = s.people.iter().skip(2).find(|p| p.alive() && !p.made() && p.town == l.0 && p.adult(&s.clock) && p.plight.is_none()).expect("somebody").id;
        let t = s.clock.t;
        let q = s.p_mut(who);
        q.ties.clear();
        q.need.company = 0.1;
        assert!(s.at_the_counter(who).is_none(), "they have never been in there");
        let k = s.p_mut(who).tie_mut(id, t);
        (k.like, k.known) = (0.4, 0.5);
        assert_eq!(s.at_the_counter(who), Some((l, id)));
        let e = s.arrange(who, Goal::Chat, "has not spoken to a soul all day").expect("somewhere to go");
        assert!(e.lot == Some(l) && e.with == id);
        s.p_mut(who).need.company = 0.9;
        assert!(s.at_the_counter(who).is_none(), "they have had enough of people for one day");
    }

    /// Whoever has the papers says "the plants", and it is the plants; from anybody else it is only something that somebody has
    /// said. And there are those who do not leave it at that.
    #[test]
    fn are_you_deaf() {
        let mut st = room();
        let v: Vec<Id> = st.soc.people.iter().skip(20).filter(|q| q.alive() && !q.made() && q.adult(&st.soc.clock) && q.role != Role::Stock && q.partner == 0).map(|q| q.id).take(2).collect();
        let (owner, other) = (v[0], v[1]);
        stand(&mut st, p::POT_PLANT, C + Vec3::X * 3.0, 1.0);
        let id = at_work(&mut st, Class::Nandroid, Role::Servant, C);
        droid(&mut st.soc, id).owner = owner;
        st.get_mut(id).expect("there").tend.next = 1e9;
        let row = chores::row("watering");
        st.gives_order(id, other, row);
        go_on(&mut st, 0.2);
        assert!(st.get(id).expect("there").chore.is_none(), "she takes orders from anybody");
        st.gives_order(id, owner, row);
        go_on(&mut st, 0.2);
        let a = st.get(id).expect("there");
        assert!(a.chore.is_some_and(|j| j.row == row && j.left == 1) && a.say.is_some(), "{:?} {:?}", a.chore, a.say);
        assert!(until(&mut st, 30.0, |st| st.soc.tally(id).is_some_and(|t| t.of(row) == 1.0)) && st.doing(id) != "watering");
        // ---- and then it is somebody's bad day
        st.put_here(owner, C + Vec3::Z * 2.0);
        let was = droid(&mut st.soc, id).clone();
        let a = st.get_mut(owner).expect("there");
        a.plan = [Step::Near { who: id, gap: 0.9, pace: Pace::Walk }, Step::Cuff { who: id }, Step::Wait(30.0)].into();
        (a.arrived, a.t) = (true, 0.0);
        let t = st.soc.clock.t;
        if st.soc.errands[owner as usize].is_none() {
            st.soc.errands[owner as usize] = Some(Errand { goal: Goal::Rest, lot: None, spot: u16::MAX, with: 0, set_out: t, arrive: t, until: t + 1e6, from: C.into(), to: C.into(), why: String::new(), task: 0, haste: false });
        } else if let Some(e) = &mut st.soc.errands[owner as usize] {
            e.until = t + 1e6;
        }
        until(&mut st, 6.0, |st| !st.get(owner).is_some_and(|a| a.plan.iter().any(|s| matches!(s, Step::Cuff { .. }))));
        let (now, q) = (droid(&mut st.soc, id).clone(), st.soc.p(id));
        eprintln!("{:?}; {:?}", q.tie(owner), q.memory.iter().map(|m| (m.act, m.by)).collect::<Vec<_>>());
        assert!(now != was || q.tie(owner).is_some_and(|t| t.like < 0.0) || q.memory.iter().any(|m| m.by == owner), "nothing has come of it at all");
    }

    /// In somebody's arms, and further from it every hour: it says so, and there is nothing it can do.
    #[test]
    fn carried_off() {
        let mut st = room();
        let id = at_work(&mut st, Class::Nandroid, Role::Librarian, C);
        let t = st.soc.p(id).town;
        st.soc.p_mut(id).post = Some(Post { town: t, lot: 0, spot: u16::MAX });
        for s in Seat::LIMBS.into_iter().chain([Seat::Torso]) {
            droid(&mut st.soc, id).take(s);
        }
        let d = droid(&mut st.soc, id);
        (d.govern, d.away, d.charge) = (0.9, 30.0, 1.0);
        st.put_android(id, Berth::Held(PLAYER), C + Vec3::Y);
        let mut said = vec![];
        until(&mut st, 100.0, |st| {
            if let Some(l) = st.get(id).and_then(|a| a.say.as_ref()).filter(|l| said.last() != Some(&l.text)) { said.push(l.text.clone()) }
            false
        });
        eprintln!("{said:?}");
        assert!(!said.is_empty() && st.soc.p(id).put() && droid(&mut st.soc, id).berth == Berth::Held(PLAYER));
    }

    /// There is a line for all of it, for all six ways of putting things; no gap is left in any of them; and nobody says what
    /// belongs to somebody else to say.
    #[test]
    fn everybody_has_something_to_say_about_it() {
        let s = Slots { place: "the library".into(), what: "seven".into(), you: "forty".into(), hours: 9.0 };
        for k in Says::ALL {
            for w in 0..6 {
                let v = k.lines(w);
                assert!(!v.is_empty(), "{k:?} {w}");
                for l in v {
                    let t = s.fill(l);
                    assert!(!t.contains(['{', '}']) && t.len() < 190 && t.ends_with(['.', '?', '!']) && t.chars().next().is_some_and(|c| c.is_uppercase()), "{t}");
                    assert!(!t.to_lowercase().contains("machine"), "that word belongs to the Husbandry: {t}");
                }
            }
        }
        for (m, v) in ORDERS.iter().enumerate() {
            assert!(v.len() > 2 && v.iter().all(|l| !s.fill(l).contains('{')), "{m}");
        }
        assert_eq!([hours(0.8), hours(9.2), hours(25.0), hours(49.0)].map(|h| h.to_string()), ["an hour", "nine hours", "a day", "two days"]);
        assert_eq!([number(0), number(14), number(40), number(73), number(120)], ["no", "fourteen", "forty", "seventy-three", "120"]);
        assert_eq!([so_many(1, "shelves"), so_many(1, "cups"), so_many(3, "stories")], ["one shelf", "one cup", "three stories"]);
        let mut t = Tally { n: vec![0.0; ROWS.len()], nothing: 6.2, ..Default::default() };
        (t.n[chores::row("putting a book back") as usize], t.n[chores::row("putting a shelf in order") as usize], t.n[chores::row("sweeping") as usize]) = (8.0, 3.0, 1.0);
        assert_eq!(t.told(), "Eleven books, one floor, and six hours of nothing.");
        assert_eq!(Tally::default().told(), "");
    }

    /// Put away in the middle of it and taken out again: what it has done today it has done, and it is as far from home as it
    /// was.
    #[test]
    fn put_away_in_the_middle_of_it() {
        let mut st = room();
        let t = stand(&mut st, p::TABLE, C, 1.0);
        let h = props::top(t.kind, t.culture, t.tier).expect("a top").0;
        let b = stand(&mut st, p::BOOK, C + Vec3::Y * h, 1.0);
        stand(&mut st, p::BOOKCASE, C + Vec3::X * 6.0, 1.0);
        let id = at_work(&mut st, Class::Nandroid, Role::Librarian, C + Vec3::Z * 3.0);
        assert!(until(&mut st, 200.0, |st| st.get(id).is_some_and(|a| a.chore.is_some_and(|j| j.leg == 2))), "she has nothing in her hand");
        let j = st.get(id).and_then(|a| a.chore).expect("just looked");
        // ---- out of sight, and in again
        let e = st.soc.errands[id as usize].clone();
        st.dismiss(id);
        st.wind_down();
        assert!(now(&st, b.pos.into()).fill > AWAY, "whatever she had in her hand is where it was");
        st.soc.errands[id as usize] = e;
        st.put_here(id, C + Vec3::Z * 3.0);
        let k = st.get(id).and_then(|a| a.chore).expect("she remembers what she was doing");
        assert!(k.row == j.row && k.id == j.id && k.leg == 0);
        // ---- and the tally is written down like everything else
        st.soc.did(id, chores::row("dusting"), 3.0);
        let t = st.soc.tally(id).cloned().expect("three");
        let back: Tally = serde_json::from_str(&serde_json::to_string(&t).expect("json")).expect("json");
        assert_eq!(t, back);
        assert!(serde_json::from_str::<Tally>("{}").is_ok());
    }
    use crate::world::props::AWAY;
}
