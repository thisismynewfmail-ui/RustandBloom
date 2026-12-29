//! Those of the great works who are part of it: the Matrons, the Tailor, the Tuner, the Pointsman, the Two and the Foreman. Each is a station with a real head in it, like the others, and that is their body; and four of them go along a
//! rail of their own.
//!
//! Where one of those is just now nobody writes down from step to step. There are four numbers, from where to where, since when, and about whom ([`Rider`]), and out of these and the works' clock whoever draws it works out the
//! same as whoever speaks to it ([`Rider::is_at`]).
//!
//! Every five seconds of the works those of them who have nothing to do look round for somebody ([`Society::those_who_ride`]): a favourite, whoever is crying loudest, whoever stands still. They go there; and then they do one of the
//! things that they can do, as anybody does who has a lever (`taste.rs`), only that nobody has been put into them: it is about somebody who hangs or stands where they are.
//!
//! Whoever is put into such a body becomes like it ([`Rider::like_the_body`]). It takes nine nights.

use super::run::{bones, Going};
use super::staff_words;
use super::taste::Bent;
use super::victims::{fights, mind_of};
use super::{key, Id, Mill, Place, Task};
use crate::droid::Class;
use crate::life::live::yaw_of;
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::rng::{hash, Rng};
use bloom_mill::flow::{Graph, Ms, St, Tok, Where};
use bloom_mill::plan;
use bloom_mill::score::Voice;
use bloom_mill::station::{Job, Mind};
use bloom_mill::works::{Offer, What};
use glam::{Affine3A, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

/// One of those who are part of the house, as the books have them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rider {
    /// which station that is, and which of the heads in it
    pub id: String,
    pub place: u8,
    /// whose head is in it, and for how many nights it has been that one
    pub who: Id,
    pub nights: u16,
    /// from where to where they are going, or have gone, metres along their rail; since when, by the works' own clock; and because of whom
    pub from: f32,
    pub to: f32,
    pub since: Ms,
    pub whom: Id,
    /// what they live on, 0 nothing since yesterday .. 1; how little has happened lately; and who is a favourite of theirs
    pub fed: f32,
    pub bored: f32,
    pub keeps: Id,
    /// whom somebody has named to the Matron, and who that was; and how many have thanked her
    pub named: (Id, Id),
    pub thanks: u32,
    /// since when they have been on the list; nought: they are not
    pub listed: f64,
}
/// Metres a second on the rail, and how soon they are as fast as that.
const PACE: f32 = 0.95;
const PULL: f32 = 0.55;
/// How long it takes to go so far, seconds.
pub fn takes(far: f32) -> f32 {
    let d = far.abs();
    if d < PACE * PACE / PULL { 2.0 * (d / PULL).sqrt() } else { d / PACE + PACE / PULL }
}
/// How far one has got after so many seconds on a way so long; and how fast one is.
fn gone(far: f32, t: f32) -> (f32, f32) {
    let (d, all) = (far.abs(), takes(far));
    let (sign, t) = (if far < 0.0 { -1.0 } else { 1.0 }, t.clamp(0.0, all));
    let up = (all * 0.5).min(PACE / PULL);
    let (s, v) = if t < up { (0.5 * PULL * t * t, PULL * t) } else if t > all - up { let r = all - t; (d - 0.5 * PULL * r * r, PULL * r) } else { (0.5 * PULL * up * up + PACE * (t - up), PACE) };
    (sign * s.clamp(0.0, d), sign * v)
}
impl Rider {
    /// How many metres along their rail they are at that moment, and how fast they go: below nought, back towards its beginning.
    pub fn is_at(&self, now: Ms) -> (f32, f32) {
        let (s, v) = gone(self.to - self.from, now.saturating_sub(self.since) as f32 / 1000.0);
        (self.from + s, if now.saturating_sub(self.since) as f32 / 1000.0 >= takes(self.to - self.from) { 0.0 } else { v })
    }
    /// They have got there.
    pub fn has_arrived(&self, now: Ms) -> bool {
        now.saturating_sub(self.since) as f32 / 1000.0 >= takes(self.to - self.from)
    }
    /// Off to somewhere else, from wherever they are.
    fn goes_to(&mut self, to: f32, whom: Id, now: Ms) {
        (self.from, self.to, self.since, self.whom) = (self.is_at(now).0, to, now, whom);
    }
    /// How far they have become what the body is, 0 .. 1.
    pub fn like_the_body(&self) -> f32 {
        (self.nights as f32 / 9.0).min(1.0)
    }
    /// The first days have words of their own.
    pub fn is_new(&self) -> Option<&'static str> {
        match self.nights { 0 => Some("new.1"), 1 | 2 => Some("new.2"), 3 | 4 => Some("new.3"), _ => None }
    }
}

/// One of the places for a head in those stations: what whoever is in it is called in the one house and in the other, what sort of head it is, and what such a body makes of anybody: how they go about it, and how much they like it.
pub struct Star {
    pub id: &'static str,
    pub place: u8,
    pub given: [&'static str; 2],
    pub class: Class,
    pub bent: [Bent; 2],
    pub relish: [f32; 2],
}
macro_rules! stars { ($($id:literal $k:literal $g0:literal $g1:literal $c:ident $b0:ident $b1:ident $r0:literal $r1:literal;)+) => { &[$(Star { id: $id, place: $k, given: [$g0, $g1], class: Class::$c, bent: [Bent::$b0, Bent::$b1], relish: [$r0, $r1] }),+] } }
pub const STARS: &[Star] = stars! {
    "matron.a" 0 "Constance" "Upright" Nandroid Fond Exact 0.92 0.88;
    "matron.b" 0 "Prudence" "Plumb" Nandroid Exact Exact 0.84 0.90;
    "tailor" 0 "Madeleine" "Chalk" Fembot Fond Exact 0.80 0.76;
    "tuner" 0 "Maestro" "Pulse" Basic Exact Exact 0.78 0.84;
    "points" 0 "Bradshaw" "Junction" Basic Keen Exact 0.86 0.82;
    "two" 0 "Left" "Left" Nandroid Soft Soft 0.0 0.0;
    "two" 1 "Right" "Right" Nandroid Keen Fond 0.96 0.92;
    "control" 0 "Foreman" "Foreman" Basic Exact Exact 0.74 0.86;
};
pub fn star(id: &str, place: u8) -> Option<&'static Star> {
    STARS.iter().find(|s| s.id == id && s.place == place)
}

/// A rail that one of them goes along: its points in the house's own room, how far along it each is, and whether its end is its beginning.
pub struct Rail {
    pub id: &'static str,
    pub points: Vec<Vec3>,
    pub far: Vec<f32>,
    pub round: bool,
}
impl Rail {
    fn of(id: &'static str, points: Vec<Vec3>) -> Rail {
        let mut far = vec![0.0f32];
        for w in points.windows(2) { let last = far[far.len() - 1]; far.push(last + w[0].distance(w[1])); }
        let round = points.len() > 3 && points[0].distance(points[points.len() - 1]) < 0.05;
        Rail { id, points, far, round }
    }
    pub fn long(&self) -> f32 {
        self.far.last().copied().unwrap_or(0.0)
    }
    /// So many metres along it: where that is, and which way it goes there.
    pub fn at(&self, s: f32) -> (Vec3, Vec3) {
        let s = if self.round { s.rem_euclid(self.long().max(0.01)) } else { s.clamp(0.0, self.long()) };
        let k = self.far.partition_point(|f| *f <= s).clamp(1, self.points.len() - 1);
        let (a, b) = (self.points[k - 1], self.points[k]);
        let t = (s - self.far[k - 1]) / (self.far[k] - self.far[k - 1]).max(1e-4);
        (a.lerp(b, t.clamp(0.0, 1.0)), (b - a).normalize_or(Vec3::Z))
    }
    /// The place on it that is nearest to somewhere, as metres along it, and how far that is off on the flat.
    pub fn nearest(&self, p: Vec3) -> (f32, f32) {
        self.points.windows(2).enumerate().map(|(k, w)| {
            let d = (w[1] - w[0]).with_y(0.0);
            let t = ((p - w[0]).with_y(0.0).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0);
            (self.far[k] + t * (self.far[k + 1] - self.far[k]), (w[0] + d * t - p).with_y(0.0).length())
        }).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0.0, 99.0))
    }
}
/// The rails of a house. (Those who stand have none.)
pub fn rails(house: u8) -> &'static [Rail] {
    static ALL: [OnceLock<Vec<Rail>>; 4] = [const { OnceLock::new() }; 4];
    ALL[house as usize & 3].get_or_init(|| if plan::is_great(house) { crate::civ::own::great::numbers::riders(house).into_iter().map(|r| Rail::of(r.id, r.points)).collect() } else { vec![] })
}
pub fn rail(house: u8, id: &str) -> Option<&'static Rail> {
    rails(house).iter().find(|r| r.id == id)
}
/// So far from their rail, on the flat, somebody may hang or stand whom they get to; and so far before a face they stop.
const REACH: f32 = 3.4;
const APART: f32 = 0.78;

/// Where one of them is, for whoever draws them: from their own room, whose middle is the rail over them, into the house's. They look at whoever it is about; and if that is nobody, along the rail.
pub fn room_of_a_rider(house: u8, r: &Rider, now: Ms, whom: Option<Vec3>) -> Option<Affine3A> {
    let rail = rail(house, &r.id)?;
    let (s, _) = r.is_at(now);
    let (p, along) = rail.at(s);
    // (the Tuner looks at the middle of the hall, and everybody else at a face)
    let middle = rail.round.then(|| rail.points.iter().skip(1).fold(Vec3::ZERO, |a, b| a + *b) / (rail.points.len() - 1) as f32);
    let to = middle.or(whom).map(|w| (w - p).with_y(0.0)).filter(|d| d.length() > 0.12).unwrap_or(-along);
    Some(Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw_of(to)), p))
}

impl Mill {
    /// One of those who are part of the house, by whose head it is.
    pub(in crate::life) fn rider_of(&mut self, who: Id) -> Option<&mut Rider> {
        self.riders.iter_mut().find(|r| r.who == who && who != 0)
    }
    pub(in crate::life) fn rider(&self, id: &str, place: u8) -> Option<&Rider> {
        self.riders.iter().find(|r| r.id == id && r.place == place)
    }
}

impl Society {
    /// Whose heads are in those stations just now is written down; and if it is somebody else than yesterday, the first night begins.
    pub(super) fn who_is_part_of_it(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if !m.has_the_twelve() { return; }
        for x in STARS {
            let Some(s) = g.find(x.id) else { continue };
            let who = m.built.iter().find(|b| b.0 == s && b.1 == x.place).map_or(0, |b| b.2);
            match m.riders.iter_mut().find(|r| r.id == x.id && r.place == x.place) {
                Some(r) => if r.who != who { (r.who, r.nights, r.keeps, r.listed, r.named) = (who, 0, 0, 0.0, (0, 0)); },
                None => {
                    // (they were there when the house was opened, and have long been what they are)
                    let start = rail(m.house, x.id).map_or(0.0, |r| r.long() * 0.3);
                    m.riders.push(Rider { id: x.id.into(), place: x.place, who, nights: if m.full { 0 } else { 60 }, from: start, to: start, fed: 0.5, ..Rider::default() });
                }
            }
        }
    }
    /// How one of them is, whose head runs such a station: what the body makes of them, as far as it has got, and the rest as they were.
    pub(super) fn humour_of_a_rider(&self, l: Place, who: Id) -> Option<(Bent, f32, f32, f32)> {
        let m = self.works.mills.at(l)?;
        let r = m.riders.iter().find(|r| r.who == who && who != 0)?;
        let x = star(&r.id, r.place)?;
        let look = plan::look(m.house) as usize;
        let (bent, relish) = super::crew::takes_to_it(self.p(who));
        let k = r.like_the_body();
        Some((if k > 0.4 { x.bent[look] } else { bent }, relish + (x.relish[look] - relish) * k, r.fed, r.bored))
    }
    /// A night goes by for them: they are a little more what they are; and whoever has been on the list for three days is taken out of it.
    pub(super) fn a_night_for_those_who_ride(&mut self, l: Place) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        for r in &mut m.riders { if r.who != 0 { r.nights = r.nights.saturating_add(1); } }
        let due: Vec<(String, u8, Id)> = m.riders.iter().filter(|r| r.who != 0 && r.listed > 0.0 && now - r.listed > super::crew::NOTICE * crate::time::DAY).map(|r| (r.id.clone(), r.place, r.who)).collect();
        for (id, place, who) in due { self.is_taken_out_of_it(l, &id, place, who); }
    }
    /// Somebody has written one of them on the list: whoever has the say in there. They know it, and are very polite. Three days, and then the Matron combs them.
    pub(in crate::life) fn puts_on_the_list(&mut self, l: Place, who: Id) -> bool {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l).filter(|m| m.has_the_twelve()) else { return false };
        if m.hand(who).is_some() { self.is_on_the_list(l, who); return true; }
        let Some(r) = m.rider_of(who) else { return false };
        if r.listed > 0.0 { return false; }
        r.listed = now;
        self.p_mut(who).note(now, "I have been put on the list. I was told so politely.", 0.9, vec![]);
        self.may_say(l, Voice::Head, "listed", who, who, 900);
        true
    }

    // ------------------------------------------------------------- where they go, and what they do there

    /// Five seconds have gone by: whoever of them has nothing to do looks round, goes to somebody, or begins with somebody they have got to.
    pub(super) fn those_who_ride(&mut self, l: Place, g: &Graph) {
        if !self.works.mills.at(l).is_some_and(|m| m.has_the_twelve() && !m.riders.is_empty()) { return; }
        for k in 0..self.works.mills.at(l).map_or(0, |m| m.riders.len()) {
            let Some(m) = self.works.mills.at(l) else { return };
            let r = m.riders[k].clone();
            let Some(s) = g.find(&r.id).filter(|_| r.who != 0 && r.place == 0) else { continue };
            let p = &m.works.flow.posts[s as usize];
            if p.run.is_some() || p.halt || p.stuck || !self.p(r.who).wakeful() { continue; }
            if matches!(g.posts[s as usize].make, "points" | "two" | "control") { continue; }
            let now = m.works.flow.now;
            if !r.has_arrived(now) { continue; }
            let mut d = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, k as i64, (now / 5000) as i64, 0x51DE]));
            // ---- whoever they came for: is that one still there?
            if r.whom != 0 && (r.id == "tuner" || self.is_within_reach(l, &r, r.whom)) {
                if self.begins_with_somebody(l, g, s, k, r.whom, &mut d) { continue; }
            }
            self.looks_round(l, k, &r, &mut d);
        }
    }
    /// Where somebody's face is who is anywhere in there, in the house's own room.
    pub(in crate::life) fn face_in_there(&self, l: Place, id: Id) -> Option<Vec3> {
        let house = self.the_house_there(l)?.inverse();
        if id == PLAYER { return self.works.mills.eye.map(|e| house.transform_point3(e)); }
        let tok = self.works.mills.at(l)?.token_of(id)?;
        let (p, _) = self.where_on_the_line(key(l), tok)?;
        let d = self.p(id).droid.as_deref()?;
        Some(house.transform_point3(p) + Vec3::Y * if d.torso.is_some() { d.tall() * 0.91 } else { 0.12 })
    }
    fn is_within_reach(&self, l: Place, r: &Rider, whom: Id) -> bool {
        let (Some(m), Some(f)) = (self.works.mills.at(l), self.face_in_there(l, whom)) else { return false };
        let Some(q) = rail(m.house, &r.id) else { return false };
        let here = q.at(r.is_at(m.works.flow.now).0).0;
        let under = here.y - f.y;
        (here - f).with_y(0.0).length() < REACH && (1.2..5.4).contains(&under)
    }
    /// Of all who hang or stand along the rail they choose one: a favourite before the others, whoever is afraid before whoever is not, whoever stands before whoever goes by; and it is not the one they have just had.
    fn looks_round(&mut self, l: Place, k: usize, r: &Rider, d: &mut Rng) {
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(q) = rail(m.house, &r.id) else { return };
        let now = m.works.flow.now;
        let hungry = super::staff::appetite(r.fed);
        let mut v: Vec<(f32, f32, f32, Id)> = vec![];
        for (tok, id, at) in m.souls() {
            if !matches!(at, Where::On(_) | Where::Kept(..)) || !self.p(id).wakeful() { continue; }
            if m.works.docket(tok).is_some_and(|d| d.what == What::Head) && r.id != "tuner" { continue; }
            let Some(f) = self.face_in_there(l, id) else { continue };
            let (s, off) = q.nearest(f);
            let under = q.at(s).0.y - f.y;
            if r.id != "tuner" && (off > REACH - 0.4 || !(1.4..5.2).contains(&under)) { continue; }
            let q = self.p(id);
            let w = 0.25 + 1.4 * q.mood.fear * (1.0 + 0.6 * hungry) + if r.keeps == id { 2.4 } else { 0.0 } + if m.inside(id).is_some_and(|i| i.gone > 0.7) { -0.2 } else { 0.0 };
            // (the last one they had not again at once; and whoever is near before whoever is far)
            let w = w.max(0.05) * if r.whom == id { 0.12 } else { 1.0 } * (-(s - r.is_at(now).0).abs() / 26.0).exp();
            v.push((w, s, off, id));
        }
        if v.is_empty() {
            // (nobody. They go up and down, and look)
            let long = q.long();
            let to = if d.chance(0.12) { long * d.f32() } else { return };
            if let Some(r) = self.works.mills.at_mut(l).and_then(|m| m.riders.get_mut(k)) { r.goes_to(to, 0, now); r.bored = (r.bored + 0.02).min(1.0); }
            return;
        }
        let (_, s, off, id) = v[d.weighted(&v.iter().map(|x| x.0).collect::<Vec<_>>())];
        // (so far before the face that the hood does not touch it; and to whoever hangs beside the rail they lean out)
        let here = r.is_at(now).0;
        let to = if q.round { here + (s - here + q.long() * 1.5).rem_euclid(q.long()) - q.long() * 0.5 } else { (s + if off > 0.9 { 0.0 } else if s > here { -APART } else { APART }).clamp(0.0, q.long()) };
        if let Some(r) = self.works.mills.at_mut(l).and_then(|m| m.riders.get_mut(k)) { r.goes_to(to, id, now); }
    }
    /// They are there, and so is the one they came for: one of the things that they can do, by who they are and how hungry.
    fn begins_with_somebody(&mut self, l: Place, g: &Graph, s: St, k: usize, whom: Id, d: &mut Rng) -> bool {
        let make = g.posts[s as usize].make;
        let Some(m) = self.works.mills.at(l) else { return false };
        let r = m.riders[k].clone();
        let Some(tok) = m.token_of(whom) else { return false };
        let house = m.house;
        let Some(b) = bones(house, s) else { return false };
        let last = m.works.did_last(s).to_string();
        let could: Vec<(f32, &'static str, Id)> = what_they_can_do(make).iter().filter(|o| b.make.option(o.1).is_some()).filter(|o| match o.1 {
            // (whoever was named is told so, and nobody else; and one is only thanked by somebody whom one has combed)
            "first" => r.named.1 == whom,
            "thank" => r.whom == whom && last != "thank",
            _ => true,
        }).map(|o| (o.0, o.1, whom)).collect();
        let Some(n) = self.picks_among(l, make, &last, &could, r.who, d) else { return false };
        self.begins_about(l, g, s, could[n].1, &[tok], r.who)
    }
    /// A station begins with something that is about somebody who is not in it: they hang or stand where they are, and go on doing that. True, if it has begun.
    pub(super) fn begins_about(&mut self, l: Place, g: &Graph, s: St, option: &'static str, near: &[Tok], hand: Id) -> bool {
        let Some(m) = self.works.mills.at(l) else { return false };
        if m.works.flow.posts[s as usize].run.is_some() { return false; }
        let Some(b) = bones(m.house, s) else { return false };
        let Some(n) = b.make.option(option) else { return false };
        let who = near.first().and_then(|t| m.works.flow.get(*t)).and_then(|t| t.c.who()).unwrap_or(0);
        let dock = near.first().and_then(|t| m.works.docket(*t)).cloned().unwrap_or_default();
        let q = self.p(who);
        let seed = hash(self.seed, &[l.0 as i64, l.1 as i64, s as i64, m.works.jobs as i64, 0x3113]);
        let mut d = Rng::new(seed);
        let cruel = self.humour_of(l, hand, who).cruel();
        let mut job = Job {
            option: n, seed, has: dock.has, tall: (dock.cm as f32 / 100.0).clamp(0.4, 3.2), grade: dock.grade.max(1), awake: who != 0 && q.wakeful(), cruel, fight: if who != 0 && q.wakeful() { fights(q, m.inside(who)) } else { 0.0 }, much: d.f32(),
            mind: if who != 0 { mind_of(q, m.inside(who)) } else { Mind::default() }, temper: if who != 0 { asked(super::victims::manner(q, m.inside(who))) } else { 0 }, kind: d.below(6) as u8, ..Job::default()
        };
        // ---- where their face is, in the room of whoever rides
        if let Some(r) = m.riders.iter().find(|r| r.who == hand) {
            let face = self.face_in_there(l, who);
            if let Some((room, f)) = room_of_a_rider(m.house, r, m.works.flow.now, face).zip(face) { job.at = room.inverse().transform_point3(f); }
        }
        let t = Task { option: option.into(), job, hands: hand, slow: 1.0, near: near.to_vec(), ..Task::default() };
        let p = Arc::new(Going::of(b, &t));
        let o = Offer { option, toks: vec![], things: vec![], owes: vec![], weight: 1.0, kind: job.kind, place: job.place, many: 0, much: None };
        let Some(m) = self.works.mills.at_mut(l) else { return false };
        m.works.begin(g, s, &o, p.long, p.deeds.iter().map(|d| d.0).collect(), None);
        m.tasks.retain(|t| t.0 != s);
        m.tasks.push((s, t));
        self.works.mills.going.insert((l, s), p);
        true
    }
    /// Something that one of them does has come to where it is done: what it was, and what that makes of whoever it is about.
    pub(super) fn is_served_by_a_rider(&mut self, l: Place, g: &Graph, s: St, option: &str, n: u8, hand: Id, whom: Id) {
        if whom == 0 || !self.p(whom).alive() { return; }
        let make = g.posts[s as usize].make;
        let now = self.clock.t;
        let on = self.p(whom).wakeful();
        let mut d = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, whom as i64, (now * 7.0) as i64, 0x5E17]));
        if !on { return; }
        let before = self.p(whom).mood.fear;
        match (make, option) {
            // ---- somebody has been put straight, for the last time that anybody does it properly
            ("matron", "tidy") => { self.p_mut(whom).mood.add("shame", 0.06); self.frightens(whom, 0.05); }
            // ---- a name. Most say one; who it was is written down; and that one is told
            ("matron", "name") => {
                let said = self.whom_they_name(l, whom, &mut d);
                if let Some(r) = self.works.mills.at_mut(l).and_then(|m| m.rider_of(hand)) { r.named = (whom, said); }
                if said != 0 {
                    self.p_mut(whom).mood.add("shame", 0.22);
                    self.p_mut(whom).mood.add("grief", 0.08);
                    let i = self.works.mills.at_mut(l).map(|m| m.inside_mut(whom, now));
                    if let Some(i) = i { i.hope = (i.hope - 0.08).max(0.0); }
                }
                self.frightens(whom, 0.10);
            }
            ("matron", "first") => {
                let by = self.works.mills.at(l).and_then(|m| m.riders.iter().find(|r| r.who == hand)).map_or(0, |r| r.named.0);
                if by != 0 && by != whom {
                    let t = self.p_mut(whom).tie_mut(by, now);
                    (t.like, t.trust) = ((t.like - 0.5).max(-1.0), (t.trust - 0.6).max(-1.0));
                }
                if let Some(r) = self.works.mills.at_mut(l).and_then(|m| m.rider_of(hand)) { r.named = (0, 0); }
                self.frightens(whom, 0.18);
                self.p_mut(whom).mood.add("grief", 0.1);
            }
            ("matron", "lamp") => { self.p_mut(whom).mood.add("shame", 0.10); self.frightens(whom, 0.06); }
            // ---- whoever says it is kept, to say it again
            ("matron", "thank") => {
                let nerve = self.p(whom).nature().temper;
                let says = d.chance((0.62 + 0.3 * nerve.agree - 0.35 * nerve.aggro).clamp(0.1, 0.95));
                if says {
                    if let Some(r) = self.works.mills.at_mut(l).and_then(|m| m.rider_of(hand)) { r.thanks += 1; r.fed = (r.fed + 0.05).min(1.0); }
                    self.takes_a_fancy(l, hand, whom);
                    self.p_mut(whom).mood.add("shame", 0.15);
                } else { self.frightens(whom, 0.08); }
            }
            ("tailor", _) => { self.frightens(whom, if option == "show" { 0.16 } else { 0.06 }); if option == "show" { self.p_mut(whom).mood.add("grief", 0.08); } }
            ("tuner", _) => self.frightens(whom, 0.03),
            _ => {}
        }
        let _ = n;
        // (and that is what they live on)
        let felt = (self.p(whom).mood.fear - before).max(0.0);
        self.is_fed(l, hand, 0.35 * felt + 0.01);
        let t = self.p_mut(whom).tie_mut(hand, now);
        (t.known, t.fear) = ((t.known + 0.08).min(1.0), (t.fear + 0.06).min(1.0));
        if self.p(whom).mood.fear > 0.4 && d.chance(0.10) { self.takes_a_fancy(l, hand, whom); }
    }
    /// Whom somebody names who is asked for a name: somebody who hangs near them, and whom they know; a friend, if they cannot keep a thing to themselves. Nobody, for whoever is proud, or fights; and now and then themselves.
    fn whom_they_name(&self, l: Place, id: Id, d: &mut Rng) -> Id {
        let Some(m) = self.works.mills.at(l) else { return 0 };
        let t = &self.p(id).nature().temper;
        let firm = (0.25 + 0.5 * t.aggro + 0.35 * t.self_control - 0.45 * t.neuro - 0.3 * self.p(id).mood.fear).clamp(0.05, 0.9);
        if d.chance(firm) { return 0; }
        if d.chance(0.06 + 0.12 * t.empathy) { return id; }
        let Some(here) = self.face_in_there(l, id) else { return 0 };
        let friend = m.inside(id).map_or(0, |i| i.friend);
        let mut v: Vec<(f32, Id)> = m.souls().filter(|s| s.1 != id && self.p(s.1).wakeful()).filter_map(|s| Some((self.face_in_there(l, s.1)?.distance(here), s.1))).filter(|x| x.0 < 12.0).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        v.truncate(8);
        if v.is_empty() { return 0; }
        // (one says the name that one knows. That is the terrible thing about it)
        let w: Vec<f32> = v.iter().map(|x| 0.3 + self.p(id).tie(x.1).map_or(0.0, |t| 1.6 * t.known) + if x.1 == friend { 0.8 } else { 0.0 } + 0.6 / (1.0 + x.0)).collect();
        v[d.weighted(&w)].1
    }
    /// The head of one of them is taken out of the body it was, and goes the way all go. The place stays empty until somebody is put into it.
    fn is_taken_out_of_it(&mut self, l: Place, id: &str, place: u8, who: Id) {
        let Some(s) = self.works.mills.plans.get(&l).and_then(|g| g.find(id)) else { return };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        m.built.retain(|b| !(b.0 == s && b.1 == place && b.2 == who));
        if let Some(r) = m.riders.iter_mut().find(|r| r.id == id && r.place == place) { (r.who, r.nights, r.keeps, r.listed) = (0, 0, 0, 0.0); }
        let now = self.clock.t;
        self.p_mut(who).note(now, "I have been taken out of it. It hangs there, and I am here. I had thought that it was I.", 0.95, vec![]);
        self.sent_to_the_yard(who, 0, l);
    }
}
/// What each of them can do by itself, and how much there is to be said for it.
fn what_they_can_do(make: &str) -> &'static [(f32, &'static str)] {
    match make {
        "matron" => &[(1.0, "tidy"), (0.7, "name"), (2.6, "first"), (0.35, "lamp"), (0.5, "thank")],
        "tailor" => &[(1.0, "measure"), (0.8, "show"), (0.5, "colour"), (0.4, "praise")],
        "tuner" => &[(1.0, "beat"), (0.35, "hold"), (0.6, "higher"), (0.25, "again")],
        _ => &[],
    }
}
/// How whoever is asked something there takes it, as a score has it (`Job::temper`).
fn asked(t: bloom_mill::station::Temper) -> u8 {
    use bloom_mill::station::Temper::*;
    match t { Pleads => 1, Bargains => 2, Fights => 3, Talks => 4, Warns => 5, Proud => 6, Numb => 7, _ => 0 }
}
/// Has one of the makes a rider's body, whose jobs are about somebody who is not in it?
pub fn rides(make: &str) -> bool {
    matches!(make, "matron" | "tailor" | "tuner")
}
/// The words of whoever's head runs one of those stations, besides those of the station.
pub(super) fn words(m: &Mill, make: &str, place: u8) -> Option<&'static [bloom_mill::station::Line]> {
    staff_words::words_of(make, plan::look(m.house) == plan::KURO, place)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They set out slowly, are no faster than somebody who walks beside them, and have stopped when they get there; however far it is, and either way.
    #[test]
    fn they_set_out_slowly_and_stop_where_they_meant_to() {
        for (from, to) in [(0.0f32, 0.4f32), (0.0, 3.0), (30.0, 4.0), (2.0, 44.0), (5.0, 5.0)] {
            let r = Rider { from, to, since: 1000, ..Rider::default() };
            let all = takes(to - from);
            assert_eq!(r.is_at(0).0, from);
            assert!((r.is_at(1000 + (all * 1000.0) as Ms + 5).0 - to).abs() < 0.01, "{from} to {to}");
            assert!(r.has_arrived(1000 + (all * 1000.0) as Ms + 5) && (all < 0.1 || !r.has_arrived(1000 + (all * 500.0) as Ms)));
            let mut last = r.is_at(1000);
            for k in 1..=200 {
                let now = r.is_at(1000 + (all * 1000.0 * k as f32 / 200.0) as Ms);
                let v = (now.0 - last.0) / (all / 200.0).max(1e-3);
                assert!(v.abs() <= PACE * 1.06, "{v} metres a second");
                assert!((now.0 - last.0) * (to - from) >= -1e-3, "it goes back");
                last = now;
            }
        }
    }
    /// Whoever is sent somewhere else on the way goes on from where they are, and does not jump.
    #[test]
    fn whoever_is_called_away_goes_on_from_where_they_are() {
        let mut r = Rider { from: 0.0, to: 20.0, ..Rider::default() };
        let was = r.is_at(8_000).0;
        r.goes_to(3.0, 7, 8_000);
        assert!((r.is_at(8_000).0 - was).abs() < 1e-3 && r.whom == 7);
        assert!((r.is_at(60_000).0 - 3.0).abs() < 1e-3);
    }
    /// Each of the four has a rail in either house, and the Tuner goes round; whatever is along it is found on it.
    #[test]
    fn there_is_a_rail_for_each_of_them() {
        for house in [plan::MERIDIAN, plan::KUROGANE] {
            for id in ["matron.a", "matron.b", "tailor", "tuner"] {
                let q = rail(house, id).unwrap_or_else(|| panic!("{id} has no rail in {house}"));
                assert!(q.long() > 18.0, "{id}: {}", q.long());
                assert_eq!(q.round, id == "tuner");
                for k in 0..20 {
                    let s = q.long() * k as f32 / 20.0;
                    let (p, d) = q.at(s);
                    assert!((d.length() - 1.0).abs() < 1e-3);
                    let (t, off) = q.nearest(p - Vec3::Y * 2.0);
                    assert!(off < 0.02 && ((t - s).abs() < 0.05 || q.round), "{id}: {s} is {t}");
                }
            }
            for x in STARS { assert!(plan::posts(house).iter().any(|p| p.id == x.id), "there is no {}", x.id); }
        }
    }
    /// They look at whoever it is about, from wherever they are on their rail.
    #[test]
    fn they_look_at_whoever_it_is_about() {
        let house = plan::MERIDIAN;
        let q = rail(house, "matron.a").unwrap();
        let r = Rider { id: "matron.a".into(), from: 10.0, to: 10.0, ..Rider::default() };
        for (dx, dz) in [(1.0f32, 0.4f32), (-0.8, 1.2), (0.0, -1.0)] {
            let face = q.at(10.0).0 + Vec3::new(dx, -3.0, dz);
            let room = room_of_a_rider(house, &r, 0, Some(face)).unwrap();
            let f = room.inverse().transform_point3(face);
            assert!(f.x.abs() < 1e-3 && f.z < -0.5, "{f}");
        }
    }
    /// Whoever is put into such a body is themselves for the first night, and nine nights later there is nothing of that left.
    #[test]
    fn it_takes_nine_nights() {
        let r = |nights| Rider { nights, ..Rider::default() };
        assert_eq!(r(0).like_the_body(), 0.0);
        assert_eq!(r(9).like_the_body(), 1.0);
        assert_eq!([0, 2, 4, 5].map(|n| r(n).is_new()), [Some("new.1"), Some("new.2"), Some("new.3"), None]);
    }
}
