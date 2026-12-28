//! Those who work there: which of the machines each of them minds, where they stand beside it, and what they do for their own amusement.
//!
//! They have been at it for sixty years. Nobody has to tell them what there is to be done, and a machine does what it does without them; so they stand beside it. Each of them is
//! fond of two or three of the machines, and goes from one to another during the day, and wherever there is somebody in one of them who can still answer, that is where
//! they would rather be. The books and the stage ask the same question for it (`Society::minds_which`), so that whoever comes down the stairs finds them where they are.
//!
//! Now and then one of them puts a hand on the lever and it stops. It is astonishing how quickly somebody begins to hope. Then it goes on.

use super::floor::Floor;
use super::*;
use crate::life::gloat::{self, Fill, Gloat};
use crate::life::person::PLAYER;
use crate::rng::{hash, Rng};
use crate::world::props::p;
use crate::world::rig::Touch;
use glam::Vec3;

/// Which of them is fond of which: by their names in the book, the dearest first.
fn dear_to(id: &str) -> &'static [u16] {
    match id {
        "hob" => &[p::CRUCIBLE, p::LADLE, p::CASTER, p::QUENCH],
        "snips" => &[p::VALET, p::CROWN_LIFT, p::SPREAD, p::HOSE_CAGE],
        "forty" => &[p::HANGER, p::ASSAYER, p::CHOIR, p::STACKER],
        "rake" => &[p::PICKER, p::MAGNET, p::SEPARATOR, p::LIBRARY],
        "pestle" => &[p::HAMMER, p::BOX_PRESS, p::JAW],
        "lamprey" => &[p::TEETH, p::SUMP, p::JAW, p::QUENCH],
        "deacon" => &[p::CONSOLE, p::ASSAYER, p::WEIGH_CRADLE, p::SPREAD],
        "bodkin" => &[p::STITCHER, p::SPREAD, p::LIBRARY, p::WINDER],
        "clinker" => &[p::CRUCIBLE, p::TEETH, p::SUMP, p::JAW],
        "ditto" => &[p::CHOIR, p::WAIT_MARK, p::THROAT, p::VALET],
        _ => &[p::JAW],
    }
}
/// What they have to say to it when somebody has stopped it, and when it goes again.
pub(super) const STOPPED: Gloat = Gloat::Stopped;
pub(super) const RESTARTS: Gloat = Gloat::Restarts;
pub(super) const STUCK: Gloat = Gloat::Jam;
/// To one in whom there is nobody; and when that was the last of somebody.
pub(super) const NOBODY_IN: Gloat = Gloat::Off;
pub(super) const DONE: Gloat = Gloat::Done;
/// What somebody is greeted with who has been there before.
pub(super) fn once_more(g: Gloat) -> Gloat {
    if g == Gloat::Greets { Gloat::Caught } else { g }
}
/// Which of them it is that has come off, or is about to.
pub(super) fn of_what(t: Touch) -> Option<Seat> {
    match t { Touch::Torn(q) | Touch::Cut(q) | Touch::Slipped(q) | Touch::Shown(q) | Touch::Fitted(q) => Some(q), _ => None }
}
/// So long one of them stays at one machine before they go and look at another, seconds of the plant.
const SHIFT: f64 = 150.0;

/// Where one of them ought to be: before which machine, on which spot, looking where; and at whom, if there is anybody in it.
#[derive(Clone, Copy, Debug)]
pub struct Minds {
    pub stand: u8,
    pub at: Vec3,
    pub aim: Vec3,
    pub who: Option<Id>,
}

impl Society {
    /// What somebody of the crew is minding just now. Everybody who asks is told the same.
    pub fn minds_which(&self, l: Place, id: Id) -> Option<Minds> {
        let (m, f) = (self.mill(l)?, self.floor_of(l)?);
        let model = self.p(id).droid.as_ref()?.head.model().id;
        let turn = (m.t / SHIFT + hash(id as u64, &[0x51]) as f64 % 1.0) as i64;
        let mut best: Option<(f32, usize)> = None;
        for (rank, kind) in dear_to(model).iter().enumerate() {
            for k in f.all(*kind) {
                let inside = m.whoever_is_in(k);
                let awake = inside.is_some_and(|i| self.p(i).wakeful());
                // (whoever can still say something is worth crossing the yard for; whoever cannot is only work)
                let like = 1.0 - 0.17 * rank as f32 + if awake { 1.3 } else if inside.is_some() { 0.3 } else { 0.0 } + 0.75 * crate::rng::hash01(id as u64, &[turn, k as i64, 0x4A]);
                if best.is_none_or(|b| like > b.0) { best = Some((like, k)) }
            }
        }
        let (_, k) = best?;
        let s = &f.stands[k];
        let c = self.station_side(f, k, id);
        Some(Minds { stand: k as u8, at: c, aim: s.out(Vec3::new(0.0, 46.0, s.rig.ports.first().map_or(0.0, |p| p.at[2] * 0.6))), who: m.whoever_is_in(k) })
    }
    /// Beside it, a little before it: on one side or on the other, as each of them is used to.
    fn station_side(&self, f: &Floor, k: usize, id: Id) -> Vec3 {
        f.beside.get(k).map_or(f.stands[k].at.translation.into(), |v| v[((id + k as u32) % 2) as usize])
    }
}

impl Mill {
    /// One of them has a hand on the lever: it stops, with somebody in it, for as long as it takes. (Not every time. It would lose its point.)
    pub(super) fn is_teased(&mut self, s: &Society, k: usize, r: &mut Rng) -> bool {
        let q = &self.stations[k];
        if q.idle() || q.halt.is_some() || self.halt.is_some() || q.t < 0.4 || !self.whoever_is_in(k).is_some_and(|i| s.p(i).wakeful()) {
            return false;
        }
        let by = 0;
        self.stations[k].halt = Some(Halt { by, since: self.t + r.range(4.0, 9.5) as f64, why: Why::Tease });
        true
    }
    /// And takes it off again. Says of which machines.
    pub(super) fn goes_on_after_all(&mut self) -> Vec<usize> {
        let (mut v, now) = (vec![], self.t);
        for (k, q) in self.stations.iter_mut().enumerate() {
            if q.halt.is_some_and(|h| h.why == Why::Tease && now >= h.since) {
                q.halt = None;
                v.push(k);
            }
        }
        v
    }
}

/// What there is to say, with whatever they know of whoever it is `about`: what of them it is just now that comes off, if anything does, and what was said last by whoever hung there before.
pub(in crate::life) fn says(s: &Society, crew: Id, g: Gloat, about: Option<Id>, part: Option<Seat>, last: Option<&str>, r: &mut Rng) -> Option<String> {
    let model = s.p(crew).droid.as_ref()?.head.model().id;
    let q = about.map(|i| s.p(i));
    let d = q.and_then(|q| q.droid.as_deref());
    let fill = Fill {
        name: q.map(|q| q.given.clone()),
        part: part.or_else(|| d.and_then(|d| Seat::LIMBS.into_iter().find(|q| d.has(*q)))).map(|q| q.name().to_string()),
        price: d.map(|d| format!("{:.0}", d.worth().max(1.0))),
        years: d.and_then(|d| d.past.first()).map(|p| ((s.clock.t - p.when) / (crate::time::DAY * s.clock.month as f64 * 12.0)).max(0.0) as u32).filter(|y| *y > 0),
        last: last.map(str::to_string),
        n: s.mill_of(crew).map(|m| m.count[tally::SOMEBODY]),
    };
    gloat::gloats(g, model, r, &fill)
}

/// What is worth a word, of what a beat is to whoever is in it.
pub(in crate::life) fn worth_a_word(t: Touch) -> Option<Gloat> {
    Some(match t {
        Touch::Taken | Touch::Looked => Gloat::Greets,
        Touch::Judged => Gloat::Price,
        Touch::Waits => Gloat::Waits,
        Touch::Cut(_) | Touch::Slipped(_) | Touch::Opened | Touch::Stripped => Gloat::Slow,
        Touch::Shown(_) | Touch::Torn(_) => Gloat::Shows,
        Touch::Pressed | Touch::Bitten | Touch::Burnt | Touch::Drawn => Gloat::Pleads,
        _ => return None,
    })
}

impl Society {
    /// The plant that somebody works in, or is in.
    pub fn mill_of(&self, id: Id) -> Option<&Mill> {
        let l = self.p(id).post.map(|w| (w.town, w.lot)).or_else(|| self.on_the_line(id).map(|q| q.0.lot))?;
        self.mill(l)
    }
}

// ---------------------------------------------------------------------------------------- on the stage

use crate::anim::clip::Act;
use crate::civ::track::How;
use crate::droid::{Berth, Go};
use crate::life::live::{yaw_of, Focus, Live, Pace, React};
use crate::life::stage::{Event, Msg, Reach, Stage};

/// Where somebody who stands there could be hung up again, or laid down, whoever has no more to hang by: how far off that is, on which track, and how far along it.
fn places_on_it(f: &Floor, at: Vec3, whole: bool) -> Vec<(f32, usize, f32)> {
    let (how, up) = if whole { (How::Rail, 3.4) } else { (How::Belt, 0.8) };
    f.lines.iter().enumerate().filter(|q| q.1.t.how == how && f.shop != Some(q.0 as u8)).filter_map(|(n, q)| {
        let s = q.t.near(at + Vec3::Y * up).0;
        let p = q.t.at(s).0;
        let off = (p.x - at.x).hypot(p.z - at.z);
        (off < 7.5 && (0.3..6.2).contains(&(p.y - at.y))).then_some((off, n, s))
    }).collect()
}

impl Stage {
    /// Somebody of the crew, at work: beside the machine that is theirs just now, with a hand on it, and an eye on whoever is in it. Nothing, for anybody else.
    pub(in crate::life) fn at_the_station(&mut self, a: &mut Live, dt: f32) -> Option<Vec3> {
        if !gloat::cruel(self.soc.p(a.id)) {
            return None;
        }
        let l = self.soc.errands[a.id as usize].as_ref().and_then(|e| e.lot)?;
        if let Some(id) = self.somebody_is_about(a, l) {
            return Some(self.goes_after(a, id, l, dt));
        }
        let m = self.soc.minds_which(l, a.id)?;
        let flat = Vec3::new(a.pos.x - m.at.x, 0.0, a.pos.z - m.at.z).length();
        if flat > 0.9 || (a.pos.y - m.at.y).abs() > 1.3 {
            (a.act, a.hold) = (Act::None, [0; 2]);
            match self.go(a, m.at, 0.7, Pace::Walk, dt) {
                Reach::Going(v) => return Some(v),
                Reach::There => {}
                // (somebody has put something down there. One can look on from here as well)
                Reach::Cannot if flat > 9.0 => return None,
                Reach::Cannot => {}
            }
        }
        a.halt();
        self.turn(a, yaw_of(m.aim - a.pos), dt);
        a.tgt = Some(m.aim);
        let busy = m.who.is_some_and(|i| self.soc.p(i).wakeful());
        if a.sub <= 0.0 {
            // (with somebody in it who can see that they are being watched one does a good deal less, and takes longer over it)
            (a.act, a.sub) = if busy { (*a.rng.pick(&[Act::None, Act::Operate, Act::None, Act::Push]), a.rng.range(3.0, 7.0)) } else { (*a.rng.pick(&[Act::Operate, Act::Push, Act::Hammer, Act::Operate, Act::None]), a.rng.range(2.5, 6.0)) };
        }
        a.sub -= dt;
        if let Some(s) = m.who.and_then(|w| self.shade(w).copied()) {
            a.focus = Focus { at: s.eye, who: s.id, pull: 1.3, until: self.time + 0.6 };
            if busy && a.rng.chance(dt * 0.35) {
                // they are looked at, and they notice it
                self.mail.push((s.id, Msg::Look { at: a.eye(), who: a.id, pull: 1.3 }));
            }
        }
        Some(Vec3::ZERO)
    }

    /// Somebody has got down from the rail, or has been let down, and is still about. It is not meant badly: they belong up there, and somebody has written them down. Whoever has papers for them is
    /// another matter, and nobody of the crew goes after anybody who keeps close to somebody from outside, or as far as the hall: there are people up there.
    fn somebody_is_about(&self, a: &Live, l: Place) -> Option<Id> {
        let hall = self.soc.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?.stand.y as f32;
        // (and down by the fire there is no rail that anybody could be hung on. Whoever gets as far as that has got away, for what it is worth)
        if a.pos.y > hall - 3.0 || a.pos.y < hall - 27.0 {
            return None;
        }
        self.near(a.pos, 12.0).filter(|s| s.id != a.id && s.id != PLAYER && (s.pos.y - a.pos.y).abs() < 2.4).filter(|s| {
            let q = self.soc.p(s.id);
            let Some(d) = q.droid.as_deref().filter(|d| q.alive() && d.owner == 0 && d.berth == Berth::Free && d.press.is_none() && !gloat::cruel(q)) else { return false };
            let theirs = self.has_got_away(s.id) || d.firm == Some(l) && q.post.is_none();
            let close = if q.follows == PLAYER { 5.5 } else { 3.4 };
            // (and nobody goes after anybody whom they could not hang up from there: there is always tomorrow)
            theirs && self.soc.floor_of(l).is_some_and(|f| !places_on_it(f, s.pos, d.torso.is_some()).is_empty()) && !(self.you.here && (s.pos - self.you.pos).length() < close) && d.price.is_none()
        }).min_by(|x, y| (x.pos - a.pos).length_squared().total_cmp(&(y.pos - a.pos).length_squared())).map(|s| s.id)
    }
    /// They are slower than anybody who has legs, and they know every corner. Up to them; a word; a hand on the shoulder; and up with them.
    fn goes_after(&mut self, a: &mut Live, id: Id, l: Place, dt: f32) -> Vec3 {
        let Some(s) = self.shade(id).copied() else { return Vec3::ZERO };
        let to = s.pos - a.pos;
        let far = Vec3::new(to.x, 0.0, to.z).length();
        a.focus = Focus { at: s.eye, who: id, pull: 1.6, until: self.time + 0.6 };
        // (there may be two of them at it. Each has a hand of their own)
        let (since, hand) = self.plants.after.get(&(a.id, id)).copied().unwrap_or((-99.0, 0.0));
        let new = self.time - since > 25.0;
        if new {
            let mut r = a.rng.fork("after");
            if let Some(text) = says(&self.soc, a.id, Gloat::Caught, Some(id), None, None, &mut r).filter(|_| a.say.is_none()) { self.speak(a, id, text, 0.9) }
            a.feel("joy", 0.35);
        }
        self.plants.after.insert((a.id, id), (if new { self.time } else { since }, if far < 1.3 { hand + dt } else { 0.0 }));
        // ---- and they have seen who that is
        if far < 8.0 && self.soc.p(id).wakeful() {
            let from = a.pos;
            if let Some(v) = self.get_mut(id).filter(|v| !v.react.urgent()) {
                v.feel("fear", 0.6 * dt.max(0.2));
                if v.go != Go::Not && !matches!(v.react, React::Follow { .. }) { v.react = React::Flee { from, t: 3.0 } }
            }
        }
        if far > 1.25 {
            a.act = Act::None;
            return match self.go(a, s.pos, 0.9, Pace::Brisk, dt) { Reach::Going(v) => v, _ => Vec3::ZERO };
        }
        a.halt();
        self.turn(a, yaw_of(to), dt);
        (a.act, a.tgt) = (Act::Tug, Some(s.pos + Vec3::Y * (0.72 * s.tall)));
        if hand > 0.9 && self.is_hung_up_again(a.id, id, l) {
            self.plants.after.retain(|q, _| q.1 != id);
            (a.act, a.tgt) = (Act::None, None);
        }
        Vec3::ZERO
    }
    /// On to the nearest rail there is on that floor, with a chain that comes down for them; or on to a belt, whoever has no more to hang by.
    fn is_hung_up_again(&mut self, by: Id, id: Id, l: Place) -> bool {
        let Ok((k, f)) = self.plant_of(l) else { return false };
        let Some((at, was)) = self.get(id).map(|a| (a.pos, a.lie)) else { return false };
        let whole = self.soc.p(id).droid.as_ref().is_some_and(|d| d.torso.is_some());
        let gap = if whole { super::run::GAP } else { 0.6 };
        let m = &self.soc.works.mills[k];
        let best = places_on_it(&f, at, whole).into_iter().filter(|q| m.room(q.1, q.2, gap, &f)).min_by(|x, y| x.0.total_cmp(&y.0));
        let Some((off, n, s)) = best else { return false };
        let from = was.unwrap_or_else(|| glam::Affine3A::from_translation(at + Vec3::Y * 1.4));
        let mut m = std::mem::take(&mut self.soc.works.mills[k]);
        let now = m.t;
        let x = m.thrown(&mut self.soc, What::Who(id), Spot::On { line: n as u8, s });
        if let Some(q) = m.load_mut(x) {
            (q.hand, q.was, q.fresh, q.ease) = (by, Some(from), 0.0, 1.1 + 0.25 * off);
            (q.seen_to, q.fate) = (done::STRIPPED | done::WASHED | done::JUDGED, Fate::Apart);
            q.hung = now;
        }
        self.soc.works.mills[k] = m;
        // (and they are on the books again)
        let q = self.soc.p_mut(id);
        q.follows = 0;
        if let Some(d) = q.droid.as_deref_mut() { d.firm = Some(l) }
        self.events.push(Event::Sound { name: "chain_haul", at: at + Vec3::Y * 2.0, loud: 0.7 });
        if let Some(a) = self.get_mut(id) {
            a.react = crate::life::live::React::None;
            a.feel("fear", 0.9);
            a.feel("sadness", 0.5);
        }
        true
    }

    /// Whoever of the crew stands beside that machine, near enough to have their hand on it: on the stage, and with nothing else on their mind.
    pub(super) fn at_the_lever(&self, l: Place, k: usize, at: Vec3) -> Option<Id> {
        self.soc.crew(l).into_iter().filter(|i| self.get(*i).is_some_and(|a| a.react.is_none() && (a.pos - at).length() < 6.5)).find(|i| self.soc.minds_which(l, *i).is_some_and(|m| m.stand as usize == k))
    }
    /// One of them says something to whoever that is, and enjoys it.
    pub(super) fn gloats(&mut self, by: Id, g: Gloat, to: Option<Id>, loud: f32) -> bool {
        self.gloats_about(by, g, to, to, None, loud)
    }
    /// The same, when it is not about whoever is spoken to; or about something in particular of theirs.
    pub(super) fn gloats_about(&mut self, by: Id, g: Gloat, to: Option<Id>, about: Option<Id>, part: Option<Seat>, loud: f32) -> bool {
        let mut r = Rng::new(hash(self.soc.seed, &[by as i64, (self.time * 10.0) as i64, g as i64, 0x6107]));
        // (not what they have just said: they are listened to)
        let mut text = None;
        for _ in 0..4 {
            text = says(&self.soc, by, g, about, part, self.plants.last.as_deref(), &mut r);
            if text.is_none() || text.as_ref() != self.plants.said.get(&by) { break }
        }
        let Some(text) = text else { return false };
        let Some(i) = self.at.get(&by).copied() else { return false };
        let Some(mut a) = self.live[i].take() else { return false };
        let free = a.say.is_none();
        if free {
            a.feel("joy", 0.30);
            if let Some(s) = to.and_then(|t| self.shade(t).copied()) {
                a.focus = Focus { at: s.eye, who: s.id, pull: 1.4, until: self.time + 3.0 };
            }
            self.plants.said.insert(by, text.clone());
            self.speak(&mut a, to.unwrap_or(0), text, loud);
        }
        self.live[i] = Some(a);
        free
    }
    /// Now and then one of them puts a hand on the lever, and waits.
    pub(super) fn teases(&mut self, l: Place, k: usize, f: &Floor, dt: f32) {
        for st in self.soc.works.mills[k].goes_on_after_all() {
            let at = f.stands[st].out(Vec3::Y * 46.0);
            self.events.push(Event::Sound { name: "hydraulic", at, loud: 0.5 });
            if let Some(by) = self.at_the_lever(l, st, at) {
                let to = self.soc.works.mills[k].whoever_is_in(st);
                self.gloats(by, Gloat::Restarts, to, 0.55);
            }
        }
        let mut r = Rng::new(hash(self.soc.seed, &[(self.time * 20.0) as i64, k as i64, 0x7EA5]));
        for st in 0..f.stands.len() {
            // (about once to somebody, if they are long enough in it)
            if !r.chance(dt * 0.018) || self.soc.works.mills[k].whoever_is_in(st).is_none() {
                continue;
            }
            let at = f.stands[st].out(Vec3::Y * 46.0);
            let Some(by) = self.at_the_lever(l, st, at) else { continue };
            let mut m = std::mem::take(&mut self.soc.works.mills[k]);
            let yes = m.is_teased(&self.soc, st, &mut r);
            let to = m.whoever_is_in(st);
            self.soc.works.mills[k] = m;
            if yes {
                self.events.push(Event::Sound { name: "clamp", at, loud: 0.5 });
                self.gloats(by, Gloat::Hope, to, 0.5);
                if let Some(v) = to.and_then(|t| self.get_mut(t)) {
                    // it is astonishing how quickly
                    v.feel("surprise", 0.5);
                    v.feel("joy", 0.18);
                }
            }
        }
    }
}
