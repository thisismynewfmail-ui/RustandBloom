//! What they do with their time who live in a nest.
//!
//! Nobody tells them. What there is to be done is there for every one of them to see: a machine with somebody in it and nobody at its desk, a cage that nobody has looked into for an hour, a table in the hall with a place
//! free at it, somebody who is to be fetched and will not find the way by herself. What one of them takes up is whatever weighs most for one of its caste, as tired, as cold and as much alone as it is just then
//! ([`Society::weighs_it_up`]). And what they are at counts: a machine with nobody at its desk goes at little more than half the pace (`Nest::manned`), and nobody is led anywhere as long as there is nobody to lead.
//!
//! As long as nobody looks it all stands in the diary, like everybody's errands (`society.rs`); whoever is on the stage walks there, by the stairs, and does it.

use super::words::Word;
use super::{At, Caste, Nest, Works};
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::civ::own::nest::numbers::{LOFT, LOW, NAVE, TABLES, TABLE_Z};
use crate::civ::own::nest::{plan, walk, Form};
use crate::life::live::{dir_of, yaw_of, Focus, Pace, Stay, Step};
use crate::life::mind::{Errand, Goal};
use crate::life::person::Id;
use crate::life::society::Society;
use crate::life::stage::{Msg, Reach, Stage};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::f32::consts::TAU;

/// Metres a second, for whoever is in no hurry.
const WALKS: f32 = 1.35;

/// A round one of them goes: past everybody who is in one part of the place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Beat { Yard, Hall, Lofts, Stoke, Combs }

/// What one of them is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Duty {
    #[default]
    Idle,
    /// upright in a niche of its own, with its eyes open
    Rest,
    /// stands where one stands on guard
    Post(u8),
    /// at the desk of a machine
    Hand(Works),
    /// at one of the long tables in the hall
    Table(u8),
    Round(Beat),
    /// with the book of lines, at the table with the country on it, before the wall of faces
    Book(u8),
    Chart(u8),
    Faces(u8),
    /// before the heart, for the warmth
    Warm(u8),
    /// up in the loft, with those who are round
    Play(u8),
    /// before one of those who hang there to be looked at
    Look(u8),
    /// with another, and their heads together
    Speak(Id),
    /// at one of the boxes that what has been taken off people is in
    Stow(u8),
    /// before somebody who is on a lead
    Lead(Id),
    /// after somebody who has no business to be there (`hunt.rs`)
    Hunt(Id),
    /// out of the gate (`sortie.rs`)
    Out,
}

impl Beat {
    pub const ALL: [Beat; 5] = [Beat::Yard, Beat::Hall, Beat::Lofts, Beat::Stoke, Beat::Combs];
    /// From place to place, in the nest's own room.
    pub fn way(self) -> Vec<Vec3> {
        let (y, v): (i32, &[(f32, f32)]) = match self {
            Beat::Yard => (0, &[(30.0, 36.0), (18.0, 35.0), (18.0, 46.0), (18.0, 58.0), (18.0, 71.0), (32.0, 52.0), (64.0, 52.0), (78.0, 71.0), (78.0, 58.0), (78.0, 46.0), (78.0, 35.0), (64.0, 36.0)]),
            Beat::Hall => (NAVE, &[(39.1, 72.0), (39.1, 59.5), (39.1, 44.5), (39.1, 29.5), (40.4, 18.2), (48.0, 17.6), (55.6, 18.2), (56.9, 29.5), (56.9, 44.5), (56.9, 59.5), (56.9, 72.0)]),
            Beat::Lofts => (LOFT, &[(34.4, 74.5), (34.4, 59.5), (34.4, 44.5), (34.4, 29.5), (34.4, 14.5), (34.4, 44.5), (34.8, 66.0), (48.0, 66.0), (61.2, 66.0), (61.6, 44.5), (61.6, 14.5), (61.6, 29.5), (61.6, 59.5), (61.6, 74.5)]),
            Beat::Stoke => (LOW, &[(11.0, 47.0), (31.0, 54.0), (48.0, 53.0), (65.4, 53.0), (85.0, 47.0), (65.4, 74.0), (30.0, 74.0), (12.6, 74.0)]),
            Beat::Combs => (LOW, &[(11.0, 30.0), (48.0, 30.0), (86.0, 30.0), (86.0, 20.0), (48.0, 20.0), (11.0, 20.0), (11.0, 10.4), (48.0, 10.4), (86.0, 10.4)]),
        };
        v.iter().map(|(x, z)| Vec3::new(*x, y as f32 + 1.0, *z)).collect()
    }
    /// How many metres that is.
    fn long(self) -> f32 {
        self.way().windows(2).map(|w| walk::far(w[0], w[1])).sum()
    }
    /// So much of the way round.
    fn along(self, k: f32) -> Vec3 {
        let v = self.way();
        let mut left = self.long() * k.clamp(0.0, 1.0);
        for w in v.windows(2) {
            let l = walk::far(w[0], w[1]);
            if left <= l { return walk::on_the_way(w[0], w[1], left / l.max(0.1)) }
            left -= l;
        }
        v[v.len() - 1]
    }
    /// Whom one sees on it.
    fn sees(self, n: &Nest) -> usize {
        n.held.values().filter(|h| match h.at {
            At::Seat(f, _) => matches!((self, f), (Beat::Yard, Form::Caged) | (Beat::Combs, Form::Celled) | (Beat::Stoke, Form::Cubed | Form::Reeded) | (Beat::Lofts, Form::Shown | Form::Jarred | Form::Leaved | Form::Balled) | (Beat::Hall, Form::Voiced | Form::Posted | Form::Tapped | Form::Spun | Form::Hearted | Form::Lamped)),
            _ => false,
        }).count()
    }
}

impl Duty {
    /// What that is for anybody who asks what somebody is doing, and what it does for whoever does it.
    pub fn goal(self) -> Goal {
        match self {
            Duty::Idle => Goal::Rest,
            Duty::Rest => Goal::Sleep,
            Duty::Post(_) | Duty::Round(_) | Duty::Hunt(_) => Goal::Guard,
            Duty::Hand(_) | Duty::Table(_) | Duty::Stow(_) | Duty::Lead(_) => Goal::Work,
            Duty::Book(_) | Duty::Chart(_) | Duty::Faces(_) => Goal::Read,
            Duty::Warm(_) => Goal::Eat,
            Duty::Play(_) => Goal::Play,
            Duty::Look(_) => Goal::Fun,
            Duty::Speak(_) => Goal::Chat,
            Duty::Out => Goal::Explore,
        }
    }
    /// How long it is kept up, in the world's minutes.
    fn lasts(self) -> (f32, f32) {
        match self {
            Duty::Idle => (4.0, 12.0),
            Duty::Rest => (200.0, 330.0),
            Duty::Post(_) => (60.0, 150.0),
            Duty::Hand(_) => (18.0, 60.0),
            Duty::Table(_) => (40.0, 110.0),
            Duty::Book(_) | Duty::Chart(_) => (15.0, 45.0),
            Duty::Faces(_) | Duty::Stow(_) => (6.0, 16.0),
            Duty::Warm(_) => (24.0, 40.0),
            Duty::Play(_) => (20.0, 50.0),
            Duty::Look(_) => (8.0, 26.0),
            Duty::Speak(_) => (6.0, 15.0),
            Duty::Lead(_) => (30.0, 60.0),
            Duty::Hunt(_) => (12.0, 20.0),
            Duty::Round(_) | Duty::Out => (2.0, 4.0),
        }
    }
    /// Where one stands for it, and what one has before one's eyes, in the nest's own room. `own`: the how manieth of them one is.
    pub fn place(self, own: usize) -> Option<(Vec3, Vec3)> {
        let l = plan();
        let up = |f: i32| f as f32 + 1.0;
        let round = |c: Vec3, r: f32, k: u8, of: f32| { let a = k as f32 / of * TAU; (c + Vec3::new(a.sin() * r, 0.0, a.cos() * r), c + Vec3::Y * 0.9) };
        Some(match self {
            // (there are more of them than niches: the others stand against the warm wall in the stoke, and that is the better place)
            Duty::Rest if own >= l.niches.len() => { let x = 31.5 + ((own - l.niches.len()) % 12) as f32 * 3.1; (Vec3::new(x, up(LOW), 80.6), Vec3::new(x, up(LOW) + 1.4, 74.0)) }
            Duty::Rest => { let q = l.niches[own % l.niches.len()]; let s = if q.z < 58.0 { 1.0 } else { -1.0 }; (q + Vec3::new(0.0, 0.14, s * 0.12), q + Vec3::new(0.0, 1.5, s * 5.0)) }
            Duty::Post(k) => { let (p, yaw) = *l.posts.get(k as usize)?; (p, p + dir_of(yaw) * 6.0 + Vec3::Y * 1.5) }
            Duty::Hand(w) => { let s = l.stand(w)?; (s.hand, s.at + Vec3::Y * 1.2) }
            Duty::Table(k) => {
                // (from the pool outwards, a place at one row and a place at the other, so that there are always two rows of them)
                let (row, out, at) = (k as usize % 2, k as usize / 2 % 2, k as usize / 4);
                let x = TABLES[row] + if (row == 0) == (out == 0) { -1.16 } else { 1.16 };
                let z = TABLE_Z[at % 5] + if at < 5 { 0.75 } else { -0.75 };
                (Vec3::new(x, up(NAVE), z), Vec3::new(TABLES[row], up(NAVE) + 0.95, z))
            }
            Duty::Book(k) => { let x = 67.2 + (k % 6) as f32 * 3.6; (Vec3::new(x, up(LOFT), 9.8), Vec3::new(x, up(LOFT) + 1.3, 8.4)) }
            Duty::Faces(k) => { let x = 67.2 + (k % 6) as f32 * 3.6; (Vec3::new(x, up(LOFT), 24.8), Vec3::new(x, up(LOFT) + 1.3, 23.4)) }
            Duty::Chart(k) => round(Vec3::new(18.5, up(LOFT), 75.0), 1.85, k, 6.0),
            Duty::Warm(k) => (Vec3::new(48.0 + ((k % 5) as f32 - 2.0) * 1.45, up(NAVE), 17.8 + (k / 5) as f32 * 1.5), Vec3::new(48.0, up(NAVE) + 3.4, 12.2)),
            Duty::Play(k) => round(Vec3::new(16.4, up(LOFT), 44.6), 3.1, k, 5.0),
            Duty::Look(k) => { let s = l.seats(Form::Shown).get(k as usize)?; let p = Vec3::from(s.translation); let f = s.transform_vector3(Vec3::NEG_Z); (p + f * 2.2, p + Vec3::Y * 1.5) }
            Duty::Stow(k) => { let q = l.store[k as usize % l.store.len()]; (q - Vec3::Z * 1.05, q + Vec3::Y * 0.5) }
            Duty::Out => { let g = super::hunt::before_the_gate(); (g, g - Vec3::Z * 12.0) }
            Duty::Idle | Duty::Round(_) | Duty::Speak(_) | Duty::Lead(_) | Duty::Hunt(_) => return None,
        })
    }
}

/// How much each caste is for which sort of thing: machines, guard, tables, rounds, the book, the chart, faces, play, looking, boxes, leading.
fn bent(c: Caste) -> [f32; 11] {
    match c {
        Caste::Warder => [0.05, 2.4, 0.0, 1.6, 0.0, 0.0, 0.0, 0.5, 0.3, 0.1, 0.3],
        Caste::Drover => [0.30, 0.5, 0.2, 1.5, 0.0, 0.1, 0.0, 0.8, 0.3, 0.9, 3.0],
        Caste::Wright => [1.8, 0.0, 3.4, 0.1, 0.0, 0.0, 0.0, 0.4, 0.5, 0.3, 0.0],
        Caste::Tender => [2.2, 0.0, 0.3, 1.2, 0.1, 0.0, 0.0, 0.4, 0.4, 0.1, 0.1],
        Caste::Teller => [1.0, 0.0, 0.3, 0.2, 2.2, 0.9, 0.0, 0.2, 0.9, 1.0, 0.0],
        Caste::Proctor => [0.1, 0.3, 0.2, 1.2, 1.0, 1.6, 0.3, 0.1, 1.5, 0.0, 0.0],
        Caste::Skimmer => [0.0, 0.4, 0.3, 0.3, 0.1, 1.8, 0.2, 0.9, 0.4, 0.2, 0.8],
        Caste::Caller => [0.0, 0.1, 0.3, 0.2, 0.4, 1.0, 1.7, 0.7, 0.7, 0.1, 1.2],
        Caste::Ferrier => [0.3, 0.2, 0.8, 0.2, 0.0, 1.0, 0.0, 0.5, 0.3, 0.2, 0.6],
    }
}
/// Whose machine is it?
fn theirs(c: Caste, w: Works) -> f32 {
    let of = match w {
        Works::Vat | Works::Tap | Works::Comb | Works::Helm => Caste::Tender,
        Works::Count | Works::Table => Caste::Teller,
        Works::Undo => return if matches!(c, Caste::Tender | Caste::Wright) { 1.0 } else { 0.2 },
        _ => Caste::Wright,
    };
    if of == c { 1.0 } else { 0.15 }
}

impl Society {
    /// The how manieth of them one is, in its nest.
    pub(in crate::life) fn number_in_the_brood(&self, id: Id, nest: u16) -> usize {
        self.towns[nest as usize].folk.iter().filter(|i| self.p(**i).hatched()).position(|i| *i == id).unwrap_or(0)
    }
    /// What the others of a nest are about who are there, with their own faces.
    fn at_what(&self, nest: u16, not: Id) -> Vec<(Id, Duty)> {
        self.towns[nest as usize].folk.iter().filter(|i| **i != not && self.p(**i).alive()).filter_map(|i| self.p(*i).cuckoo.as_ref().filter(|c| c.mask.is_none()).map(|c| (*i, c.duty))).collect()
    }
    /// Is that one of them, in or before its own house?
    pub(in crate::life) fn is_at_home_there(&self, id: Id) -> Option<u16> {
        let p = self.p(id);
        let nest = p.cuckoo.as_ref().filter(|c| c.mask.is_none())?.nest;
        let l = self.land.towns.get(nest as usize)?.lots.first()?;
        let ((w, d), at) = (l.stand.span(), p.at);
        let (x, z) = (l.stand.x as f32, l.stand.z as f32);
        (at[0] > x - 14.0 && at[2] > z - 14.0 && at[0] < x + w as f32 + 14.0 && at[2] < z + d as f32 + 14.0).then_some(nest)
    }

    /// The next thing one of them does who has its own face on and is at home. False, if that is not who it is.
    pub(in crate::life) fn goes_about_it(&mut self, id: Id) -> bool {
        let Some(nest) = self.is_at_home_there(id).filter(|n| self.nest(*n).is_some()) else { return false };
        // (whoever has something to do out there, and has come as far as the gate)
        if self.p(id).cuckoo.as_ref().is_some_and(|c| c.out.is_some() && c.duty == Duty::Out && c.bid.is_none()) { return self.is_out_there(id) }
        // (what a body like that needs is warmth, rest, and one another; it is never thirsty)
        let n = &mut self.p_mut(id).need;
        (n.water, n.relief, n.wash, n.comfort, n.safety) = (1.0, 1.0, 1.0, 1.0, 1.0);
        let bid = self.p_mut(id).cuckoo.as_mut().and_then(|c| c.bid.take());
        let (mut d, mut why) = bid.map_or_else(|| self.weighs_it_up(id, nest), |d| (d, match d { Duty::Lead(_) => "somebody has to be taken there", Duty::Hunt(_) => "something is in here that has no number", _ => "it is wanted" }));
        if d == Duty::Out {
            if self.p(id).cuckoo.as_ref().is_some_and(|c| c.out.is_none()) && !self.makes_ready(id, nest) { (d, why) = (Duty::Chart((id % 6) as u8), "there is a country out there"); }
        } else if let Some(c) = self.p_mut(id).cuckoo.as_mut() { c.out = None; }
        self.sets_about(id, nest, d, why);
        true
    }
    fn weighs_it_up(&mut self, id: Id, nest: u16) -> (Duty, &'static str) {
        let night = self.clock.is_night();
        let (caste, was, need) = { let p = self.p(id); let c = p.cuckoo.as_ref(); (c.map_or(Caste::Wright, |c| c.caste), c.map_or(Duty::Idle, |c| c.duty), p.need) };
        let others = self.at_what(nest, id);
        let taken = |d: Duty| others.iter().any(|q| q.1 == d);
        let free = |of: fn(u8) -> Duty, n: u8| (0..n).map(of).find(|d| !taken(*d));
        let k = bent(caste);
        let mut r = self.rng.fork("duty");
        let mut v: Vec<(Duty, f32, &'static str)> = vec![(Duty::Idle, 0.05, "nothing is wanted")];
        let Some(n) = self.nest(nest) else { return (Duty::Idle, "there is no nest any more") };
        // ---- machines: those with somebody in them first, and those that make what there is too little of
        let short = |f: Form| { let w = n.wants(f); if w < 0.5 { 0.0 } else { ((w - n.have(f) as f32) / w).clamp(0.0, 1.0) } };
        for w in Works::ALL {
            let b = &n.benches[w as usize];
            if !b.on || taken(Duty::Hand(w)) { continue }
            // (somebody is in it; somebody is on the way to it, on a bearer or on the rail; and whoever is at it already sees it through)
            let (full, soon) = (b.who.is_some(), b.awaits.is_some() || w.makes().is_some_and(|f| n.held.values().any(|h| h.next == Some(f))));
            let much = 0.02 + 0.8 * (full && b.t < 0.75) as u8 as f32 + 0.6 * soon as u8 as f32 + 0.12 * w.makes().map_or(0.0, short);
            v.push((Duty::Hand(w), k[0] * theirs(caste, w) * much * if was == Duty::Hand(w) && (full || soon) { 2.4 } else { 1.0 }, "a machine has nobody at its desk"));
        }
        // ---- who stands guard, and who looks at everybody
        for i in 0..plan().posts.len() as u8 { if !taken(Duty::Post(i)) { v.push((Duty::Post(i), k[1] * (0.22 + 0.9 * n.alarm), "nobody stands there")); } }
        for (i, b) in Beat::ALL.into_iter().enumerate() {
            if taken(Duty::Round(b)) { continue }
            let since = ((n.time - n.rounds[i]) / 1200.0).clamp(0.0, 2.0) as f32;
            v.push((Duty::Round(b), k[3] * since * (0.10 + (b.sees(n) as f32 / 12.0).min(1.0) * 0.55), "nobody has looked at them for a while"));
        }
        // ---- the rest of the work
        if let Some(d) = free(Duty::Table, 20) { v.push((d, k[2] * 0.75, "there is a place free at the tables")); }
        if let Some(d) = free(Duty::Book, 6) { v.push((d, k[4] * 0.7, "there are lines to be written down")); }
        if let Some(d) = free(Duty::Chart, 6) { v.push((d, k[5] * 0.6, "there is a country out there")); }
        if let Some(d) = free(Duty::Faces, 6) { v.push((d, k[6] * 0.5, "one has to know one's faces")); }
        { let i = r.below(plan().store.len()) as u8; if !taken(Duty::Stow(i)) { v.push((Duty::Stow(i), k[9] * 0.35, "it has to be folded")); } }
        // ---- out of the gate, at night
        v.push((Duty::Out, self.drawn_outside(nest, caste), "it is dark, and there are lights over there"));
        // ---- and what they need themselves
        v.push((Duty::Rest, (0.60 - need.sleep).max(0.0) * 11.0 + if night { 0.0 } else { 0.25 }, "tired"));
        if let Some(d) = free(Duty::Warm, 10) { v.push((d, (0.72 - need.food).max(0.0) * 7.0, "cold")); }
        let playing = others.iter().filter(|q| matches!(q.1, Duty::Play(_))).count();
        if let Some(d) = free(Duty::Play, 5) { v.push((d, k[7] * (0.85 - need.fun).max(0.0) * (2.6 + 1.6 * (playing.min(3)) as f32), if playing > 0 { "the others are at it" } else { "bored" })); }
        let shown: Vec<u8> = (0..plan().seats(Form::Shown).len() as u8).filter(|i| n.in_seat(Form::Shown, *i as u16).is_some() && !taken(Duty::Look(*i))).collect();
        if !shown.is_empty() { v.push((Duty::Look(*r.pick(&shown)), k[8] * (0.95 - need.fun).max(0.05) * 1.5, "one wants to look at them")); }
        // (whoever stands about, or does something one can talk over; and nobody is woken for it)
        let me = Vec3::from(self.p(id).at);
        let company: Vec<(Id, f32)> = others.iter().filter(|q| matches!(q.1, Duty::Idle | Duty::Table(_) | Duty::Post(_) | Duty::Chart(_) | Duty::Book(_) | Duty::Look(_) | Duty::Warm(_))).map(|q| (q.0, 1.0 / (12.0 + me.distance(Vec3::from(self.p(q.0).at))))).collect();
        if !company.is_empty() { let w: Vec<f32> = company.iter().map(|c| c.1).collect(); v.push((Duty::Speak(company[r.weighted(&w)].0), (0.72 - need.company).max(0.0) * 4.0, "too long alone with it")); }
        let w: Vec<f32> = v.iter().map(|q| q.1.max(0.0).powf(1.6)).collect();
        let (d, _, why) = v[r.weighted(&w)];
        (d, why)
    }
    /// It sets out for that.
    pub(in crate::life) fn sets_about(&mut self, id: Id, nest: u16, d: Duty, why: &str) {
        let Some(room) = self.nest_room(nest) else { return };
        let back = room.inverse();
        let (now, pace) = (self.clock.t, self.pace.max(0.02) as f64);
        let own = self.number_in_the_brood(id, nest);
        let from = self.p(id).at;
        let here = back.transform_point3(Vec3::from(from));
        let at = match d {
            Duty::Round(b) => { if let Some(n) = self.nest_mut(nest) { n.rounds[b as usize] = n.time; } b.way()[0] }
            Duty::Speak(w) => { let p = back.transform_point3(Vec3::from(self.whereabouts(w))); p + (here - p).with_y(0.0).normalize_or(Vec3::X) * 1.15 }
            Duty::Lead(w) => self.nest(nest).and_then(|n| n.leader_of(w)).map_or(here, |q| q.0),
            _ => d.place(own).map_or(here, |q| q.0),
        };
        let arrive = now + (walk::far(here, at) / WALKS) as f64 * pace;
        let (lo, hi) = d.lasts();
        let for_it = if let Duty::Round(b) = d { b.long() / WALKS + 4.5 * b.way().len() as f32 } else { 0.0 } as f64 * pace + self.rng.range(lo, hi) as f64;
        if let Some(c) = self.p_mut(id).cuckoo.as_mut() { c.duty = d; }
        // (whoever goes there to look at them leaves something set otherwise; if anybody is by it is seen to do that: `turns_something`)
        if let Duty::Look(k) = d { if !self.live.contains(&id) { let mut r = self.rng.fork("taste"); if let Some((q, v)) = self.turned_by(nest, k as u16, id, &mut r) { if let Some(p) = self.nest_mut(nest).and_then(|n| n.plates.get_mut(k as usize)) { p.set.set(q, v); } } } }
        let with = if let Duty::Speak(w) | Duty::Lead(w) | Duty::Hunt(w) = d { w } else { 0 };
        self.set(id, Errand { goal: d.goal(), lot: Some((nest, 0)), spot: u16::MAX, with, set_out: now, arrive, until: arrive + for_it, from, to: room.transform_point3(at).to_array(), why: why.into(), task: 0, haste: matches!(d, Duty::Hunt(_)) });
    }
    /// Something else is wanted of one of them, now: it lets go of whatever it is at.
    pub(in crate::life) fn is_bidden(&mut self, id: Id, d: Duty) {
        let now = self.clock.t;
        if let Some(c) = self.p_mut(id).cuckoo.as_mut() { c.bid = Some(d); }
        if let Some(e) = &mut self.errands[id as usize] {
            // (and whoever is on the way to something does not go there first)
            e.until = now - 100.0;
            e.arrive = e.arrive.min(now);
        }
        self.p_mut(id).at = self.whereabouts(id);
        self.expect(id, now);
    }
    /// Where one of them is in its own house just now, as long as nobody looks.
    pub(in crate::life) fn about_the_nest(&self, id: Id, e: &Errand) -> Option<[f32; 3]> {
        let c = self.p(id).cuckoo.as_deref().filter(|c| c.mask.is_none() && e.lot == Some((c.nest, 0)))?;
        let room = self.nest_room(c.nest)?;
        let back = room.inverse();
        let now = self.clock.t;
        if now < e.arrive {
            let k = ((now - e.set_out) / (e.arrive - e.set_out).max(1e-6)).clamp(0.0, 1.0) as f32;
            return Some(room.transform_point3(walk::on_the_way(back.transform_point3(Vec3::from(e.from)), back.transform_point3(Vec3::from(e.to)), k)).to_array());
        }
        match c.duty {
            Duty::Round(b) => Some(room.transform_point3(b.along(((now - e.arrive) / (e.until - e.arrive).max(1e-6)) as f32)).to_array()),
            Duty::Lead(w) => self.nest(c.nest)?.leader_of(w).map(|q| room.transform_point3(q.0).to_array()),
            _ => None,
        }
    }

    /// Before a nest goes on: who is at which desk, who is led by somebody who is really there; and if somebody waits to be led, one of them is told so.
    pub(super) fn who_is_at_what(&mut self, i: usize, to: f64) {
        let town = self.nests[i].town;
        let folk: Vec<(Id, Caste, Duty, bool)> = self.towns[town as usize].folk.iter().filter(|q| self.p(**q).alive()).filter_map(|q| {
            let c = self.p(*q).cuckoo.as_ref().filter(|c| c.mask.is_none())?;
            let e = self.errands[*q as usize].as_ref()?;
            // (whoever is on the stage is there when they are there)
            let there = if self.live.contains(q) { Vec3::from(self.p(*q).at).distance(Vec3::from(e.to)) < 3.2 } else { e.arrive <= to };
            Some((*q, c.caste, c.duty, there))
        }).collect();
        let n = &mut self.nests[i];
        n.manned = folk.iter().filter(|f| f.3).fold(0, |m, f| if let Duty::Hand(w) = f.2 { m | 1 << w as u32 } else { m });
        n.led = folk.iter().filter_map(|f| if let Duty::Lead(w) = f.2 { (f.3 || n.led.contains(&w)).then_some(w) } else { None }).collect();
        n.ring = folk.iter().filter_map(|f| if let Duty::Play(k) = f.2 { f.3.then_some(k) } else { None }).collect();
        n.coming = folk.iter().filter_map(|f| if let Duty::Lead(w) = f.2 { (!f.3).then_some(w) } else { None }).collect();
        // (somebody goes up as soon as the craft is on its way home: it is a long way from down there)
        let home = n.craft.brings();
        let waits: Vec<Id> = n.held.iter().filter(|h| matches!(h.1.at, At::Led(_, t) | At::Fetched(_, t) if t < 1.0) || home && matches!(h.1.at, At::Aboard(_))).map(|h| *h.0).collect();
        // ---- whoever has brought somebody to where they were to be is done with that
        for f in &folk { if let Duty::Lead(w) = f.2 { if !waits.contains(&w) { let now = self.clock.t; if let Some(e) = &mut self.errands[f.0 as usize] { if e.until > now { e.until = now - 100.0; e.arrive = e.arrive.min(now); } } self.expect(f.0, now); } } }
        // ---- and as soon as somebody is in a machine that nobody stands by, whoever could do it best leaves one in which there is nobody, or gets up from the tables
        let runs: Vec<(Works, Vec3)> = Works::ALL.into_iter().filter(|w| { let b = &self.nests[i].benches[*w as usize]; b.on && b.who.is_some() && if b.back { b.t > 0.5 } else { b.t < 0.5 } && !folk.iter().any(|f| f.2 == Duty::Hand(*w)) }).filter_map(|w| Some((w, plan().stand(w)?.hand))).collect();
        let long = 8.0 * self.pace.max(0.02) as f64;
        let mut sent: Vec<Id> = vec![];
        for (w, at) in runs {
            let best = folk.iter().filter(|f| f.3 && theirs(f.1, w) > 0.5 && !sent.contains(&f.0) && self.p(f.0).cuckoo.as_ref().is_some_and(|c| c.bid.is_none())).filter_map(|f| {
                let been = self.errands[f.0 as usize].as_ref().is_some_and(|e| e.arrive + long < to);
                let (from, more) = match f.2 {
                    Duty::Hand(q) => { let b = &self.nests[i].benches[q as usize]; if b.who.is_some() || b.awaits.is_some() || !been { return None } (plan().stand(q)?.hand, 0.0) }
                    Duty::Idle | Duty::Table(_) | Duty::Look(_) if been => (f.2.place(0).map_or(at, |q| q.0), 22.0),
                    _ => return None,
                };
                Some((f.0, walk::far(from, at) + more))
            }).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|q| q.1 < 75.0);
            if let Some((id, _)) = best { sent.push(id); self.is_bidden(id, Duty::Hand(w)); }
        }
        for w in waits {
            if folk.iter().any(|f| f.2 == Duty::Lead(w)) || self.towns[town as usize].folk.iter().any(|q| self.p(*q).cuckoo.as_ref().is_some_and(|c| c.bid == Some(Duty::Lead(w)))) { continue }
            let Some(at) = self.nests[i].leader_of(w).and_then(|q| Some(self.nest_room(town)?.transform_point3(q.0))) else { continue };
            let best = folk.iter().filter(|f| !matches!(f.2, Duty::Lead(_) | Duty::Hunt(_) | Duty::Out) && self.p(f.0).cuckoo.as_ref().is_some_and(|c| c.bid.is_none())).filter_map(|f| {
                let k = bent(f.1)[10];
                (k > 0.0).then(|| (f.0, Vec3::from(self.whereabouts(f.0)).distance(at) / k + if f.2 == Duty::Rest { 60.0 } else { 0.0 }))
            }).min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((id, _)) = best { self.is_bidden(id, Duty::Lead(w)); }
        }
    }
}

impl Nest {
    /// Where whoever leads somebody walks, a lead's length before them, and which way that goes: in the nest's own room.
    pub fn leader_of(&self, who: Id) -> Option<(Vec3, Vec3)> {
        let (a, b, t) = match self.held.get(&who)?.at {
            At::Fetched(c, t) if t < 1.0 => { let (a, b) = self.fetched_from_to(who, c); (a, b, t) }
            At::Led(w, t) if t < 1.0 => { let (a, b) = self.led_from_to(who, w); (a, b, t) }
            // (before the craft, and he looks at it)
            At::Aboard(i) => { let (a, _) = self.fetched_from_to(who, 0); return Some((a + Vec3::new((i as f32 - 1.0) * 1.3, 0.0, 1.9), Vec3::NEG_Z)) }
            _ => return None,
        };
        let long = walk::far(a, b).max(1.0);
        let t = t.max(0.0);
        let at = walk::on_the_way(a, b, (t + 1.9 / long).min(1.0));
        let on = walk::on_the_way(a, b, (t + 2.4 / long).min(1.0));
        Some((at, (on - at).with_y(0.0).normalize_or(Vec3::Z)))
    }
}

impl Stage {
    /// The steps to whatever one of them is about, in its own house. False, if that is not who it is.
    pub(in crate::life) fn acts_out(&mut self, a: &mut crate::life::live::Live, e: &Errand, there: bool) -> bool {
        let Some((nest, d)) = self.soc.p(a.id).cuckoo.as_deref().filter(|c| c.mask.is_none() && e.lot == Some((c.nest, 0))).map(|c| (c.nest, c.duty)) else { return false };
        let Some(room) = self.soc.nest_room(nest) else { return false };
        let own = self.soc.number_in_the_brood(a.id, nest);
        let w = |p: Vec3| room.transform_point3(p);
        let mut s: VecDeque<Step> = VecDeque::new();
        match d {
            Duty::Round(b) => {
                let v = b.way();
                let k = if there { ((self.soc.clock.t - e.arrive) / (e.until - e.arrive).max(1e-6)).clamp(0.0, 0.95) as f32 } else { 0.0 };
                for p in &v[(k * v.len() as f32) as usize..] {
                    s.push_back(Step::Go { to: w(*p), ok: 0.9, pace: Pace::Stroll });
                    s.push_back(Step::Do { act: if a.rng.chance(0.5) { Act::LookAround } else { Act::Scan }, secs: 3.2, at: None });
                }
                a.arrived = there;
            }
            Duty::Speak(who) => {
                if self.at.contains_key(&who) { s.push_back(Step::Near { who, gap: 1.05, pace: Pace::Walk }); } else { s.push_back(Step::Go { to: Vec3::from(e.to), ok: 0.8, pace: Pace::Walk }); }
                s.push_back(Step::Stay(Stay::Duty));
            }
            Duty::Lead(_) | Duty::Hunt(_) | Duty::Idle => { s.push_back(Step::Stay(Stay::Duty)); a.arrived = there; }
            _ => {
                let Some((at, look)) = d.place(own) else { return false };
                let (at, look) = (w(at), w(look));
                if there {
                    (a.pos, a.yaw, a.arrived) = (at, yaw_of(look - at), true);
                } else {
                    s.push_back(Step::Go { to: at, ok: 0.40, pace: Pace::Walk });
                    s.push_back(Step::Face(look));
                }
                s.push_back(Step::Stay(Stay::Duty));
            }
        }
        a.plan = s;
        true
    }
    /// One of them comes on to the stage in its own house: wherever it is on its way, or at whatever it is at.
    pub(in crate::life) fn as_it_goes_about(&mut self, id: Id) {
        let w = Vec3::from(self.soc.whereabouts(id));
        let there = self.soc.errands[id as usize].as_ref().is_some_and(|e| e.arrive <= self.soc.clock.t);
        let rests = self.soc.p(id).cuckoo.as_ref().is_some_and(|c| c.duty == Duty::Rest) && there;
        let p = if rests { Some(w) } else { self.step_off(w, 2, |q| (q - w).length()).or_else(|| self.room_for(w)) };
        let Some(p) = p else { return };
        // (what is said to be the ground on a stair is the lower half of the step: whoever is set down there comes down from a little above it, or stands in the upper half and never gets out)
        let p = if self.soc.on_a_landing(p) { p + Vec3::Y * 0.55 } else { p };
        let mut a = self.body_of(id, p);
        self.soc.live.insert(id);
        self.script(&mut a, there);
        self.enter(a);
    }

    /// What one of them does while it is at it.
    pub(in crate::life) fn at_their_duty(&mut self, a: &mut crate::life::live::Live, dt: f32) -> Vec3 {
        let Some((nest, d)) = self.soc.p(a.id).cuckoo.as_deref().map(|c| (c.nest, c.duty)) else { return Vec3::ZERO };
        let Some(room) = self.soc.nest_room(nest) else { return Vec3::ZERO };
        match d {
            Duty::Lead(who) => return self.walks_before(a, nest, who, dt),
            Duty::Hunt(who) => return self.hunts(a, nest, who, dt),
            _ => {}
        }
        let look = d.place(self.soc.number_in_the_brood(a.id, nest)).map(|q| room.transform_point3(q.1));
        if let Some(l) = look { self.turn(a, yaw_of(l - a.pos), dt); }
        let now = self.time;
        // ---- all who are in the hall look up at once, when it stirs
        let stirs = matches!(d, Duty::Table(_) | Duty::Warm(_) | Duty::Post(6..=9)) && (now / 53.0).fract() < 0.13;
        if stirs {
            a.act = Act::None;
            a.tgt = None;
            a.focus = Focus { at: room.transform_point3(if matches!(d, Duty::Warm(_)) { Vec3::new(48.0, -33.0, 12.2) } else { Vec3::new(48.0, -23.0, 27.0) }), who: 0, pull: 2.0, until: now + 0.5 };
            a.sub = a.sub.max(0.4 + a.rng.range(0.0, 0.8));
            if matches!(d, Duty::Warm(_)) { a.stance = Stance::Kneel; }
            return Vec3::ZERO;
        }
        if a.sub > 0.0 { return Vec3::ZERO }
        let busy = |s: &Stage, w: Works| s.soc.nest(nest).is_some_and(|n| n.benches[w as usize].who.is_some() && n.benches[w as usize].on);
        match d {
            Duty::Rest => { a.act = Act::None; a.focus = Focus::default(); a.sub = a.rng.range(20.0, 60.0); }
            Duty::Post(_) => {
                a.act = Act::None;
                let way = a.yaw + a.rng.range(-1.1, 1.1);
                a.focus = Focus { at: a.eye() + dir_of(way) * 9.0 - Vec3::Y * a.rng.range(0.2, 1.6), who: 0, pull: 0.7, until: now + a.rng.range(2.0, 5.0) };
                a.sub = a.rng.range(3.0, 9.0);
            }
            Duty::Hand(w) => {
                a.act = if busy(self, w) { *a.rng.pick(&[Act::Operate, Act::Operate, Act::Operate, Act::Sew, Act::Think]) } else { *a.rng.pick(&[Act::None, Act::None, Act::Scrub, Act::LookAround]) };
                a.tgt = matches!(a.act, Act::Operate | Act::Scrub | Act::Sew).then(|| a.pos + dir_of(a.yaw) * 0.52 + Vec3::Y * 1.02);
                a.sub = a.rng.range(4.0, 11.0);
            }
            Duty::Table(_) => {
                a.act = *a.rng.pick(&[Act::Knead, Act::Sew, Act::Operate, Act::Stir, Act::Hammer, Act::Write, Act::Scrub]);
                a.tgt = Some(a.pos + dir_of(a.yaw) * 0.62 + Vec3::Y * 1.0);
                a.rate = a.rng.range(0.7, 1.0);
                a.sub = a.rng.range(6.0, 16.0);
            }
            Duty::Book(_) | Duty::Faces(_) | Duty::Stow(_) => {
                a.act = *a.rng.pick(&if matches!(d, Duty::Book(_)) { [Act::Shelve, Act::Write, Act::Read, Act::Think] } else if matches!(d, Duty::Stow(_)) { [Act::Open, Act::Place, Act::PickUp, Act::Think] } else { [Act::Behold, Act::TryArm, Act::None, Act::Think] });
                a.tgt = look;
                a.sub = a.rng.range(3.0, 7.0);
            }
            Duty::Chart(_) => { a.act = *a.rng.pick(&[Act::Point, Act::None, Act::Think, Act::Explain]); a.tgt = look; a.sub = a.rng.range(3.0, 8.0); }
            Duty::Warm(_) => { a.stance = Stance::Kneel; a.act = *a.rng.pick(&[Act::Pray, Act::WarmHands, Act::None]); a.sub = a.rng.range(10.0, 26.0); }
            Duty::Play(k) => {
                // (with one's eye on her; and whoever has her before its feet gives her a push when it is time)
                let ball = self.soc.nest(nest).and_then(|n| n.game).map(|g| (room.transform_point3(g.now(0.0).0), g.at == k && g.rests > 0.0, g.rests));
                match ball {
                    None => { a.act = *a.rng.pick(&[Act::Clap, Act::None, Act::Think, Act::None]); a.sub = a.rng.range(1.6, 4.0); }
                    Some((p, mine, rests)) => {
                        a.focus = Focus { at: p, who: 0, pull: 1.6, until: now + 0.6 };
                        self.turn(a, yaw_of(p - a.pos), dt * 2.0);
                        let push = mine && rests < 0.45;
                        if push && a.act != Act::Kick && a.act != Act::Push { self.events.push(crate::life::stage::Event::Sound { name: "nest.catch", at: p, loud: 0.5 }); a.act = *a.rng.pick(&[Act::Push, Act::Kick]); a.sub = 0.8; } else { a.act = if mine { Act::Push } else if a.act == Act::Clap || a.rng.chance(0.02) { Act::Clap } else { Act::None }; a.sub = if a.act == Act::Clap { a.rng.range(0.6, 1.4) } else { 0.12 }; if mine { a.act = Act::None; } }
                        a.tgt = Some(p + Vec3::Y * 0.2);
                    }
                }
            }
            Duty::Look(k) => { a.act = *a.rng.pick(&[Act::Behold, Act::None, Act::Think, Act::None]); a.sub = a.rng.range(5.0, 12.0); a.tgt = look; if a.rng.chance(0.4) { self.turns_something(a, nest, k); } }
            Duty::Speak(who) => {
                a.act = *a.rng.pick(&[Act::Nod, Act::None, Act::Explain, Act::ShakeHead]);
                if let Some(s) = self.shade(who).copied() { let to = yaw_of(s.pos - a.pos); self.turn(a, to, 1.0); a.focus = Focus { at: s.eye, who, pull: 1.4, until: now + 4.0 }; }
                a.sub = a.rng.range(3.0, 6.0);
            }
            _ => { a.act = Act::None; a.sub = a.rng.range(4.0, 9.0); }
        }
        self.says_something(a, nest, d);
        Vec3::ZERO
    }
    /// Now and then one of them says something: to the one it is with, or to nobody.
    fn says_something(&mut self, a: &mut crate::life::live::Live, nest: u16, d: Duty) {
        let (to, often) = match d {
            Duty::Speak(w) => (w, 0.8),
            Duty::Rest | Duty::Warm(_) => return,
            Duty::Chart(_) | Duty::Play(_) | Duty::Table(_) => (self.near(a.pos, 4.0).find(|s| s.id != a.id && self.soc.p(s.id).bare_faced()).map_or(0, |s| s.id), 0.16),
            _ => (0, 0.07),
        };
        if a.say.is_some() || !a.rng.chance(often) { return }
        let of = |s: &mut Stage, a: &mut crate::life::live::Live, by: Id| { let w = match d { Duty::Chart(_) | Duty::Faces(_) => Word::Out, Duty::Look(_) | Duty::Round(_) | Duty::Book(_) => Word::Them, Duty::Play(_) if s.soc.nest(nest).is_some_and(|n| n.game.is_some()) => Word::Game, Duty::Speak(_) | Duty::Play(_) => *a.rng.pick(&[Word::Shop, Word::Them, Word::Out]), _ if to == 0 => Word::Alone, _ => Word::Shop }; s.soc.cuckoo_says(nest, by, w, &mut a.rng) };
        let text = of(self, a, a.id);
        self.speak(a, to, text, if to == 0 { 0.25 } else { 0.45 });
        if to != 0 && self.at.contains_key(&to) && a.rng.chance(0.75) {
            // (and is answered, when it has finished)
            let (text, secs) = (of(self, a, to), a.say.as_ref().map_or(2.0, |l| l.secs) + a.rng.range(0.4, 1.4));
            self.mail.push((to, Msg::Later { from: a.id, text, secs }));
        }
    }

    /// Before somebody who is on a lead: as fast as she goes, and with an eye on her.
    fn walks_before(&mut self, a: &mut crate::life::live::Live, nest: u16, who: Id, dt: f32) -> Vec3 {
        let (Some(room), Some((at, way))) = (self.soc.nest_room(nest), self.soc.nest(nest).and_then(|n| n.leader_of(who))) else {
            // (there is nobody on it any more)
            let now = self.soc.clock.t;
            if let Some(e) = &mut self.soc.errands[a.id as usize] { e.until = e.until.min(now - 100.0); }
            a.act = Act::None;
            return Vec3::ZERO;
        };
        let to = room.transform_point3(at);
        let flat = (to - a.pos).with_y(0.0);
        if flat.length() > 2.6 || (to.y - a.pos.y).abs() > 1.6 {
            a.act = Act::None;
            return match self.go(a, to, 0.7, if flat.length() > 14.0 { Pace::Brisk } else { Pace::Walk }, dt) { Reach::Going(v) => v, _ => Vec3::ZERO };
        }
        a.halt();
        a.stance = Stance::Stand;
        // (as long as she is not there yet he only stands there)
        if self.soc.nest(nest).is_some_and(|n| n.held.get(&who).is_some_and(|h| matches!(h.at, At::Aboard(_)))) { a.act = Act::None; self.turn(a, yaw_of(room.transform_vector3(way)), dt); return Vec3::ZERO; }
        a.act = Act::Tug;
        a.tgt = self.shade(who).map(|s| s.pos + Vec3::Y * 1.2);
        if flat.length() < 0.25 { self.turn(a, yaw_of(room.transform_vector3(way)), dt); }
        if a.sub <= 0.0 {
            a.sub = a.rng.range(6.0, 14.0);
            if a.rng.chance(0.4) { let t = self.soc.cuckoo_says(nest, a.id, Word::Come, &mut a.rng); self.speak(a, who, t, 0.5); }
            if let Some(s) = self.shade(who).copied() { a.focus = Focus { at: s.eye, who, pull: 1.2, until: self.time + 2.0 }; }
        }
        flat * 2.2
    }
}
