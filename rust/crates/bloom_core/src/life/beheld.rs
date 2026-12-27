//! What the sight of one of them does to somebody who was born: in the eyes, in the feet and in the face.
//!
//! It is there before anybody has thought anything. Somebody comes round the corner, and it is not somebody; and one looks again.
//! How much there is in that ([`Stir`]) is what they make of them all and of this one (`clockwork::regard`), what is to be seen of it
//! ([`Aspect`]: whose arm that is, and what has become of the other half of its face), what hour it is, and whether there is anybody
//! beside them. Out of it come a start, a stare, a second look, three yards more of pavement, a child's hand held tighter, and
//! now and then a word: to whoever they are with, or to nobody. In a town where one of them opens every door there is nothing
//! in it for most people, and then nothing comes of it.
//!
//! It wears off. Whoever has gone past the same one every day for a week knows it by sight, and it takes something
//! new about it for them to look up.
//!
//! And they are there, or they are not: for somebody who thinks of one as somebody the evening is not spent alone; for somebody it
//! frightens it stands too near; and to somebody to whom it is a coat stand it is a coat stand ([`Society::counts_as`]).
//!
//! Dice are thrown only by whoever has one of them before their eyes, and they are dice of their own.

use super::clockwork::regard;
use super::live::*;
use super::person::{Id, *};
use super::society::Society;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::droid::{book, Class, Droid, Seat};
use crate::rng::{hash, Rng};
use glam::Vec3;

type Lines = &'static [&'static str];

// ---------------------------------------------------------------------------------------- what there is to be seen

/// What anybody can see of one of them from across the street.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aspect {
    pub class: Class,
    /// there is somebody in, and they are awake
    pub on: bool,
    /// how far what it has on belongs together: 0 as it was drawn .. 1 no two of it off one shelf
    pub patched: f32,
    /// what is not there at all, 0 .. 1
    pub gone: f32,
    /// how much of its face has come off: 0 none .. 1 one can see in
    pub face: f32,
    /// and how bad the worst of the rest is
    pub ruin: f32,
}
impl Aspect {
    pub fn of(d: &Droid) -> Aspect {
        let odd = d.odd();
        // (whoever has had somebody's arm for a year is used to it. The street is not: it goes by what goes with what)
        let mut other = 0.0f32;
        for s in &Seat::ALL[1..] {
            let Some(l) = d.limb(*s) else { continue };
            let with = if *s == Seat::Torso { Some(&d.head) } else { d.torso.as_ref() };
            let apart = with.map_or(0.0, |w| if l.class != w.class { 1.0 } else if !l.same_make(w) { 0.45 } else { 0.0 });
            other += (apart + if l.seat != *s { 0.5 } else { 0.0 }) * if *s == Seat::Torso { 1.6 } else { 1.0 };
        }
        let short = d.lacks().count() as f32;
        Aspect {
            class: d.class(),
            on: d.on && d.boot <= 0.0,
            patched: 1.0 - (-1.1 * other).exp(),
            gone: if d.torso.is_none() { 1.0 } else { 1.0 - (-0.9 * short).exp() },
            face: (1.0 - d.head.sound() / 0.70).clamp(0.0, 1.0),
            ruin: odd.ruin.clamp(0.0, 1.0),
        }
    }
    /// All of that together: how far from what one expects to see, 0 .. 1.
    pub fn queer(&self) -> f32 {
        (0.45 * self.patched + 0.50 * self.gone + 0.60 * self.face + 0.15 * self.ruin).min(1.0)
    }
}

/// What it comes to, to catch sight of it: each 0 .. 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stir {
    /// the hair on the back of the neck
    pub eerie: f32,
    /// there is such a thing, and one has seen it
    pub wonder: f32,
    pub pity: f32,
    pub disgust: f32,
    /// and how far one cannot help looking
    pub pull: f32,
}

/// One of them that somebody has had a proper look at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beheld {
    pub id: Id,
    /// when that was, stage seconds
    pub at: f32,
    pub stir: Stir,
    /// what it looked like then (`Aspect::queer`)
    pub queer: f32,
    /// when there may next be something to say about it
    pub word: f32,
}

/// What somebody in sight has on their mind of those who were made, for as long as they are in sight.
#[derive(Clone, Debug, Default)]
pub struct Eyes {
    pub seen: Vec<Beheld>,
    /// whichever of them they would sooner have further off, and how far
    pub shun: Option<(Id, f32)>,
    /// something they are about to say: when, to whom, and what
    pub owes: Option<(f32, Id, &'static str)>,
    /// they have had their say, until then
    pub quiet: f32,
}

/// For so long what one has seen has been seen, seconds: it has only been round the corner.
const LATELY: f32 = 900.0;
/// How well one can come to know anybody by only looking at them.
const BY_SIGHT: f32 = 0.115;

/// How much there still is in one of them that brings the eye back to it. One has been taught to look away; and then one looks again.
pub(super) fn draws(v: &[Beheld], id: Id, now: f32) -> f32 {
    v.iter().find(|b| b.id == id).map_or(0.0, |b| 0.75 * b.stir.pull * (-(now - b.at) / 16.0).exp())
}
/// How far off somebody would sooner have it, metres; nought, if it is all the same to them.
fn berth(uneasy: f32, queer: f32) -> f32 {
    let k = uneasy + 0.25 * queer * (0.3 + uneasy);
    if k < 0.28 { 0.0 } else { 1.7 + 2.6 * (k - 0.20) }
}

impl Society {
    /// How much there is in the sight of it for somebody: by what they make of it, by what there is to be seen, by the hour, and by whether they
    /// have anybody with them.
    pub fn stirred_by(&self, who: Id, it: Id, look: &Aspect, tall: f32, night: bool, alone: bool) -> Stir {
        let q = self.p(who);
        let ph = q.nature();
        let t = &ph.temper;
        let (warm, uneasy) = regard(self, who, Some(it));
        let (like, known) = q.tie(it).map_or((0.0, 0.0), |t| (t.like, t.known));
        // whom one knows is not a sight. (One still sees that they have only the one arm left)
        let new = (1.0 - known / 0.30).clamp(0.0, 1.0);
        let queer = look.queer();
        let hour = if night { 1.4 } else { 1.0 } * if alone { 1.2 } else { 0.85 } * if tall > 2.2 { 1.15 } else { 1.0 };
        let eerie = (uneasy * hour * (0.25 + 0.75 * new) + 0.45 * uneasy * queer).clamp(0.0, 1.0);
        // where there is one at every door nobody turns round for the sake of there being such a thing
        let rare = 1.0 - (book::seen_among(q.culture) / 12.0).min(1.0);
        let small = if q.age(&self.clock) < 13.0 { 0.35 } else { 0.0 };
        let wonder = (new * (rare * (0.10 + 0.35 * t.open + 0.35 * t.novelty) + small) - 0.5 * eerie).clamp(0.0, 1.0);
        let heart = (0.45 + warm + 0.5 * like.max(0.0)).clamp(0.0, 1.2);
        let pity = ((0.70 * look.gone + 0.70 * look.face + 0.20 * look.ruin) * heart).clamp(0.0, 1.0);
        let cold = (0.55 - warm + 0.4 * uneasy).clamp(0.0, 1.2);
        let disgust = ((0.65 * look.patched + 0.70 * look.face + 0.35 * look.gone + 0.15 * look.ruin) * cold * (0.35 + 0.65 * new)).clamp(0.0, 1.0);
        Stir { eerie, wonder, pity, disgust, pull: (0.9 * eerie + 0.7 * wonder + 0.8 * pity.max(disgust)).min(1.0) }
    }

    /// It has been looked at, and that was all. Six times of it, and it is only the one from the corner.
    pub(super) fn knows_by_sight(&mut self, who: Id, it: Id) {
        let now = self.clock.t;
        let q = self.p_mut(who);
        // (there is room for so many faces, and nobody's is to be forgotten for the sake of this one)
        if q.tie(it).is_none() && q.ties.len() >= 80 {
            return;
        }
        let t = q.tie_mut(it, now);
        if t.known < BY_SIGHT {
            (t.known, t.last) = ((t.known + 0.02).min(BY_SIGHT), now);
        }
    }
}

// ---------------------------------------------------------------------------------------- having them about

/// What it comes to, to have them about the place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Beside {
    /// how far one is not alone for it: 0 as with a clock on the wall .. 1 as with anybody
    pub company: f32,
    /// how much it weighs on one, as strangers do
    pub weight: f32,
    /// and where the one is that is standing too near
    pub elbow: Option<Vec3>,
}

impl Society {
    /// What one of them is to somebody who was born, simply by being there: how far it is company, and how much it weighs on them. Neither:
    /// then it is a piece of furniture.
    pub fn counts_as(&self, who: Id, it: Id) -> (f32, f32) {
        let q = self.p(who);
        if q.made() || !self.p(it).wakeful() {
            return (0.0, 0.0);
        }
        let (warm, uneasy) = regard(self, who, Some(it));
        let (like, known) = q.tie(it).map_or((0.0, 0.0), |t| (t.like, t.known));
        // (one may be fond of what one has never quite got used to; one does not sit down beside it)
        let company = (0.9 * (warm + 0.10) + 0.45 * known + 0.5 * like) * (1.0 - 0.8 * uneasy);
        let weight = (1.5 * (uneasy - 0.22) + 0.6 * (-like).max(0.0)).clamp(0.0, 1.2);
        (if company < 0.15 { 0.0 } else { company.min(1.0) }, weight)
    }
    /// How much those who were made and are there weigh on somebody, out of sight (`mixed`). Nothing at all, where there are none.
    pub(super) fn tin_weighs(&self, who: Id, l: Option<super::estate::Place>) -> f32 {
        l.map_or(0.0, |l| self.present(l).filter(|x| *x != who && self.p(*x).made()).take(6).map(|x| self.counts_as(who, x).1).sum())
    }
    /// They have been out among people, and everybody there was one of those. How much of an evening alone that was: 0 not in the least ..
    /// 1 as if nobody had been there. (With anybody there who was born the question does not arise.)
    pub(super) fn alone_among(&self, who: Id, with: &[Id]) -> f32 {
        if self.p(who).made() || with.iter().any(|w| !self.p(*w).made()) {
            return 0.0;
        }
        1.0 - with.iter().map(|w| self.counts_as(who, *w).0).fold(0.0, f32::max)
    }
    /// Somebody with time on their hands: is that anybody to talk to?
    pub(super) fn worth_a_word(&self, who: Id, it: Id) -> bool {
        !self.p(it).made() || self.p(who).made() || self.counts_as(who, it).0 > 0.2
    }
}

impl Stage {
    /// Those who were made who are near somebody who was born, and what that comes to for them. `room`: how much of it they like to have round
    /// them. Nothing, where there are none; and then nothing is different.
    pub(super) fn beside(&mut self, a: &mut Live, room: f32) -> Beside {
        let me = a.pos;
        let mut out = Beside::default();
        let mut far = f32::MAX;
        a.eyes.shun = None;
        // (whoever they are after, or talking to, is not in their way)
        let with = a.chat.as_ref().map_or(0, |c| c.with);
        let after = match a.plan.front() { Some(Step::Near { who, .. } | Step::Talk { who, .. } | Step::Lead { who } | Step::Cuff { who } | Step::Bear { who, .. }) => *who, _ => 0 };
        for s in self.near(me, 16.0).filter(|s| s.id != a.id && !s.down) {
            let Some(look) = s.made.filter(|l| l.on) else { continue };
            let d = (s.pos - me).length();
            if d > 3.2 && !a.seen.iter().any(|w| w.id == s.id && w.t < 2.5 && w.sure > 0.3) {
                continue;
            }
            let (company, weight) = self.soc.counts_as(a.id, s.id);
            out.company = out.company.max(company * (1.0 - (d - 6.0).max(0.0) / 10.0).clamp(0.0, 1.0));
            // (a head in somebody's hands is not standing anywhere)
            if s.kept || s.id == with || s.id == after {
                continue;
            }
            out.weight += weight / (1.0 + (d / 4.5) * (d / 4.5));
            let uneasy = regard(&self.soc, a.id, Some(s.id)).1;
            let off = berth(uneasy, look.queer());
            if off > 0.0 && d < far && d < off + 6.0 {
                far = d;
                a.eyes.shun = Some((s.id, off));
                out.elbow = (d < room.max(off * 0.8)).then_some(s.pos);
            }
        }
        out
    }
    /// Round it, and not past it: what whoever would sooner have it further off adds to every step, for as long as it is before them.
    pub(super) fn gives_a_berth(&self, a: &Live, dir: Vec3, after: Id) -> Vec3 {
        let Some((id, off)) = a.eyes.shun.filter(|s| s.0 != after) else { return Vec3::ZERO };
        let me = a.pos;
        let Some(at) = self.near(me, off).find(|s| s.id == id && !s.kept && (s.pos.y - me.y).abs() < 1.6).map(|s| s.pos) else { return Vec3::ZERO };
        let r = Vec3::new(me.x - at.x, 0.0, me.z - at.z);
        let q = r.length().max(0.05);
        if r.dot(dir) > 0.6 * q {
            // (it is behind them. One does not look round)
            return Vec3::ZERO;
        }
        let side = r - dir * r.dot(dir);
        let side = if side.length() < 0.25 { Vec3::new(-dir.z, 0.0, dir.x) } else { side.normalize() };
        side * (1.0 - q / off) * 1.6
    }
}

// ---------------------------------------------------------------------------------------- there it is

impl Stage {
    /// Dice for what one of them brings about, and nobody else's: whoever has none before them never picks them up.
    fn dice_over(&self, who: Id, it: Id, what: i64) -> Rng {
        Rng::new(hash(self.soc.seed ^ 0xBE4E1D, &[who as i64, it as i64, (self.time * 20.0) as i64, what]))
    }
    /// Somebody who was born has made out one of them that is only a head (`meets_a_head` has the rest of it): there may be a word to be said about it.
    pub(super) fn notes_a_head(&mut self, a: &mut Live, s: &Shade) {
        if s.made.is_none_or(|l| !l.on) || self.soc.p(a.id).made() {
            return;
        }
        let now = self.time;
        a.eyes.seen.retain(|b| now - b.at < LATELY);
        if !a.eyes.seen.iter().any(|b| b.id == s.id) {
            let word = now + self.dice_over(a.id, s.id, 1).range(1.5, 6.0);
            a.eyes.seen.push(Beheld { id: s.id, at: now, stir: Stir::default(), queer: 1.0, word });
        }
    }

    /// Somebody who was born has just made out that this is one of them. True, if there is room for nothing else for the moment.
    pub(super) fn beholds(&mut self, a: &mut Live, s: &Shade, busy: bool) -> bool {
        let Some(look) = s.made.filter(|l| l.on) else { return false };
        if a.id == s.id || self.soc.p(a.id).made() {
            return false;
        }
        let (now, queer) = (self.time, look.queer());
        a.eyes.seen.retain(|b| now - b.at < LATELY);
        if let Some(i) = a.eyes.seen.iter().position(|b| b.id == s.id) {
            if queer < a.eyes.seen[i].queer + 0.12 {
                // (it has only been round the corner)
                return false;
            }
            // something has happened to it since
            a.eyes.seen.remove(i);
        }
        let me = a.pos;
        let near = (s.pos - me).length();
        let alone = !self.near(me, 10.0).any(|o| o.id != a.id && !o.down && matches!(o.kind, Being::Person | Being::You) && !self.soc.p(o.id).made());
        let st = self.soc.stirred_by(a.id, s.id, &look, s.tall, self.soc.clock.is_night(), alone);
        let mut r = self.dice_over(a.id, s.id, 1);
        a.eyes.seen.push(Beheld { id: s.id, at: now, stir: st, queer, word: now + r.range(0.7, 2.8) });
        if st.pull < 0.12 {
            // there is a coat stand, and it has said good morning
            return false;
        }
        self.soc.knows_by_sight(a.id, s.id);
        // ---- the heart, before the mind has caught up
        let far = (1.0 - (near - 7.0).max(0.0) / 26.0).clamp(0.25, 1.0);
        a.feel("surprise", 0.55 * st.pull * far);
        for (n, x) in [("fear", 0.80 * (st.eerie - 0.14)), ("joy", if st.wonder > st.eerie { 0.45 * (st.wonder - 0.12) } else { 0.0 }), ("sadness", 0.60 * (st.pity - 0.08)), ("disgust", if st.disgust > st.pity { 0.75 * (st.disgust - 0.08) } else { 0.0 })] {
            if x > 0.0 {
                a.feel(n, x * far);
            }
        }
        // ---- the eyes
        let hold = 0.6 + 0.9 * st.pull;
        if a.focus.pull < hold || now > a.focus.until {
            a.focus = Focus { at: s.eye, who: s.id, pull: hold, until: now + 0.9 + 2.2 * st.pull };
        }
        let ph = self.soc.p(a.id).nature();
        let t = &ph.temper;
        let off = berth(regard(&self.soc, a.id, Some(s.id)).1, queer);
        if off > 0.0 && a.eyes.shun.is_none() {
            a.eyes.shun = Some((s.id, off));
        }
        if busy {
            return false;
        }
        // ---- whoever has a child with them, and whoever is one
        if self.keeps_close(a, s, &st, &mut r) {
            return true;
        }
        // ---- the feet
        let free = a.react.is_none() && !a.anchored && a.stance == Stance::Stand && a.bound == Bound::Free && a.ride.is_none() && !a.plan.iter().take(2).any(|p| p.firm());
        if !free {
            return false;
        }
        if near < 7.0 && st.eerie > 0.36 && r.chance(1.25 * st.eerie - 0.20) {
            if near < 3.6 && a.act == Act::None {
                a.plan.push_front(Step::Do { act: Act::BackOff, secs: 1.2, at: None });
                a.t = 0.0;
            }
            a.react = React::Startle { t: 0.5 };
            return true;
        }
        let small = self.soc.p(a.id).age(&self.soc.clock) < 13.0;
        let at_work = matches!(a.plan.front(), Some(Step::Stay(Stay::Serve | Stay::Bench | Stay::Teach | Stay::Tend | Stay::Field)));
        let stare = 0.10 + 0.60 * st.pull * (0.4 + 0.6 * t.novelty + 0.4 * t.open) + if small { 0.25 } else { 0.0 } - 0.25 * t.self_control;
        if near < 16.0 && st.pull > 0.28 && !at_work && r.chance(stare) {
            // it is rude, and one stands there
            a.react = React::Gawk { at: s.pos, who: s.id, t: 0.9 + 2.4 * st.pull };
            return true;
        }
        false
    }

    /// Somebody has a child with them, and here comes that. The hand is held a little tighter, and nobody says why. And whoever is
    /// small goes to whoever they came with.
    fn keeps_close(&mut self, a: &mut Live, s: &Shade, st: &Stir, r: &mut Rng) -> bool {
        if st.eerie.max(st.disgust) < 0.22 || a.anchored || a.stance != Stance::Stand || !a.react.is_none() || a.bound != Bound::Free || a.ride.is_some() || a.plan.iter().take(2).any(|p| p.firm()) || (s.pos - a.pos).length() > 13.0 {
            return false;
        }
        let me = a.pos;
        let q = self.soc.p(a.id);
        let clock = self.soc.clock;
        let small = |st: &Stage, i: Id| { let y = st.soc.p(i).age(&clock); (1.5..10.0).contains(&y) };
        let by = |st: &Stage, ok: &dyn Fn(Id) -> bool| st.near(me, 6.0).filter(|k| k.id != a.id && k.kind == Being::Person && !k.down && ok(k.id)).min_by(|x, y| (x.pos - me).length().total_cmp(&(y.pos - me).length())).copied();
        if small(self, a.id) {
            let Some(p) = by(self, &|i| i == q.mother || i == q.father).filter(|p| st.eerie > 0.3 && (p.pos - me).length() > 0.9) else { return false };
            a.plan.push_front(Step::Do { act: Act::HugSelf, secs: 2.6, at: None });
            a.plan.push_front(Step::Near { who: p.id, gap: 0.6, pace: Pace::Run });
            a.t = 0.0;
            return true;
        }
        if q.children.is_empty() {
            return false;
        }
        let Some(kid) = by(self, &|i| q.children.contains(&i) && small(self, i) && self.get(i).is_some_and(|l| !l.anchored)) else { return false };
        a.plan.push_front(Step::Do { act: Act::HoldHands, secs: 3.0 + 3.0 * st.eerie, at: Some(kid.pos + Vec3::Y * kid.tall * 0.55) });
        a.plan.push_front(Step::Near { who: kid.id, gap: 0.55, pace: Pace::Brisk });
        a.t = 0.0;
        // (and whoever is held on to looks up, to see what it is about)
        self.mail.push((kid.id, Msg::Look { at: a.eye(), who: a.id, pull: 1.1 }));
        if a.say.is_none() && r.chance(0.45) {
            a.eyes.owes = Some((self.time + r.range(0.5, 1.4), kid.id, *r.pick(CLOSER)));
        }
        true
    }

    /// Once a second, for whoever has one of them before their eyes: is there anything to be said about it?
    pub(super) fn has_a_word_about_it(&mut self, a: &mut Live) {
        if a.eyes.seen.is_empty() && a.eyes.owes.is_none() || a.say.is_some() || a.chat.is_some() || a.busy_with_you || a.react.urgent() || matches!(a.react, React::Held { .. }) {
            return;
        }
        let now = self.time;
        if let Some((at, to, text)) = a.eyes.owes.filter(|o| now >= o.0) {
            a.eyes.owes = None;
            if now - at < 5.0 && self.shade(to).is_some_and(|s| (s.pos - a.pos).length() < 9.0) {
                self.speak(a, to, text.into(), 0.45);
            }
            return;
        }
        if now < a.eyes.quiet {
            return;
        }
        let Some(i) = a.eyes.seen.iter().position(|b| now >= b.word && a.seen.iter().any(|s| s.id == b.id && s.sure > 0.5 && s.t < 1.5)) else { return };
        let b = a.eyes.seen[i];
        let mut r = self.dice_over(a.id, b.id, 2);
        a.eyes.seen[i].word = now + r.range(70.0, 220.0);
        let Some(s) = self.shade(b.id).copied().filter(|s| !s.down && (s.pos - a.pos).length() < 10.0) else { return };
        let ph = self.soc.p(a.id).nature();
        let t = &ph.temper;
        let first = now - b.at < 15.0;
        let (warm, _) = regard(&self.soc, a.id, Some(b.id));
        let odds = (0.05 + 0.10 * warm.abs() + if first { 0.70 * b.stir.pull } else { 0.0 } + if s.head { 0.05 } else { 0.0 }) * (0.45 + 1.1 * t.extra);
        if !r.chance(odds) {
            return;
        }
        a.eyes.quiet = now + r.range(60.0, 240.0);
        if first && b.stir.pull > 0.30 && !s.head && r.chance(0.35 + 0.5 * b.stir.pull) {
            self.says_what_it_sees(a, &s, &b.stir, &mut r);
        } else {
            self.remark_on(a, b.id, &mut r);
        }
    }

    /// Of whatever there is about it that one cannot help seeing: to whoever is beside them, or to nobody.
    fn says_what_it_sees(&mut self, a: &mut Live, s: &Shade, st: &Stir, r: &mut Rng) {
        let Some(look) = s.made else { return };
        let me = a.pos;
        let clock = self.soc.clock;
        let small = self.soc.p(a.id).age(&clock) < 13.0;
        let mut mates: Vec<(f32, Id)> = self.near(me, 4.5).filter(|o| o.id > PLAYER && o.id != a.id && o.kind == Being::Person && !o.down && !self.soc.p(o.id).made()).map(|o| ((o.pos - me).length(), o.id)).collect();
        mates.sort_by(|x, y| x.0.total_cmp(&y.0));
        let grown = mates.iter().map(|m| m.1).find(|i| self.soc.p(*i).adult(&clock) && self.get(*i).is_some_and(|l| l.say.is_none() && l.chat.is_none() && l.react.is_none() && !l.busy_with_you));
        let to = grown.unwrap_or(0);
        if small {
            // ---- whoever is small asks; and whoever is grown has to say something
            let v: Lines = if look.gone > 0.4 { &["Why has it only got one?", "Where's its other one?"] } else if s.tall > 2.2 { &["Is it a house?", "Can I go on its shoulders?"] } else { KIDS };
            let l = *r.pick(v);
            self.speak(a, to, l.into(), 0.6);
            if to != 0 {
                let (warm, uneasy) = regard(&self.soc, to, Some(s.id));
                let l = *r.pick(if uneasy > 0.35 { TOLD_UNEASY } else if warm > 0.1 { TOLD_WARM } else { TOLD });
                let at = self.time + a.say.as_ref().map_or(1.6, |l| l.secs) + 0.5;
                if let Some(o) = self.get_mut(to) {
                    o.eyes.owes = Some((at, a.id, l));
                }
            }
            return;
        }
        let looks = self.get(s.id).is_some_and(|l| l.focus.who == a.id);
        let walks = s.vel.length() > 0.4;
        let sorry = st.pity >= st.disgust;
        let mut v: Vec<(f32, Lines)> = vec![];
        let mut add = |w: f32, l: Lines| if w > 0.05 { v.push((w, l)) };
        add(1.6 * (look.face - 0.35), if sorry { FACE_SORRY } else { FACE });
        add(1.3 * (look.gone - 0.30), if sorry { GONE_SORRY } else { GONE });
        add(1.1 * (look.patched - 0.30), PATCHED);
        add(if s.tall > 2.2 { 0.7 } else { 0.0 }, BIG);
        add(1.2 * st.eerie, if self.soc.clock.is_night() { NIGHT } else { EERIE });
        add(if looks { 1.0 * st.eerie } else { 0.0 }, LOOKS);
        add(if walks && s.tall < 2.2 { 0.5 * st.eerie } else { 0.0 }, WALKS);
        add(1.1 * st.wonder, WONDER);
        if v.is_empty() {
            return;
        }
        let w: Vec<f32> = v.iter().map(|x| x.0).collect();
        let i = r.weighted(&w);
        let l = *r.pick(v[i].1);
        self.speak(a, to, l.into(), if to == 0 { 0.28 } else { 0.42 });
        // and whoever it was said to has an opinion, or has not
        if to != 0 && r.chance(0.5) {
            let secs = a.say.as_ref().map_or(1.6, |l| l.secs) + 0.4;
            self.mail.push((to, Msg::Say { from: a.id, topic: Topic::Droid(super::clockwork::Cog::Of, None), secs }));
        }
    }
}

// ---------------------------------------------------------------------------------------- the words

const EERIE: Lines = &["Oh. It's one of those.", "Walk on this side. No, this side.", "Let it go first.", "They say that one gets used to them. When?", "I don't care for that. I don't care for that at all.", "It stands there as if it were waiting for something. What's it waiting for?"];
const NIGHT: Lines = &["I thought that was somebody. I thought that was SOMEBODY.", "What does it want out here, at this hour?", "It's only one of those. It's only one of those.", "Do they see in the dark? They see in the dark, don't they."];
const LOOKS: Lines = &["It's looking at me.", "Don't look at it. It looks back.", "It's seen us. Say good evening. Say something."];
const WALKS: Lines = &["You don't hear them breathing. That's what it is.", "It puts its feet down as if somebody were counting.", "Is it coming this way? It's coming this way."];
const BIG: Lines = &["How much does that weigh?", "Mind your feet. Mind EVERYBODY'S feet.", "Somebody lets that walk about where people are.", "You could put a roof on it."];
const WONDER: Lines = &["Look at that. No, LOOK at that.", "I've heard of them. I thought that somebody had made it up.", "Does somebody wind it?", "Somebody sat down one day and thought of that.", "It's got a name, I expect. What would you call it?"];
const PATCHED: Lines = &["None of it matches.", "How many of them did that use to be?", "That's never its own arm, or that's never its own body.", "They'll put anything on anything."];
const GONE: Lines = &["Where's the rest of it?", "They let it out like that?", "It ought to be mended or it ought to be put away. One or the other."];
const GONE_SORRY: Lines = &["Oh, look. It's lost its. Oh, the poor thing.", "Who takes a piece off somebody and leaves them switched on?", "And it's still going. Look at it. It's still going."];
const FACE: Lines = &["You can see in. You can see right in.", "Somebody ought to put a bag over that.", "I'd just had my dinner."];
const FACE_SORRY: Lines = &["Half its face has gone, and it's still trying to smile with it.", "Don't stare. It knows. Look at it, it knows.", "Somebody drew that face once. Somebody took trouble over that."];
/// Somebody small, to whoever they came with; and what whoever they came with says to that.
const KIDS: Lines = &["Is it real?", "Can it see me?", "Does it go to bed?", "What does it eat?", "Has it got a mum?", "Can we have one?"];
const TOLD: Lines = &["Don't stare.", "Come along.", "Ask your teacher.", "It's working. Leave it be."];
const TOLD_WARM: Lines = &["Why don't you ask it?", "Say good morning to it. Go on. It'll say it back.", "It isn't rude to look. It's rude to point.", "I don't know. I've often wondered."];
const TOLD_UNEASY: Lines = &["Don't look at it.", "Come away from there. Now, please.", "Don't you ever go near one of those by yourself.", "Hold my hand."];
/// And to a child whose hand has just been taken.
const CLOSER: Lines = &["Stay by me.", "Hold my hand.", "This side. Walk on this side.", "Come here a moment. No reason."];

#[cfg(test)]
mod tests {
    use super::super::duty::tests::{of_such_a_mind, until};
    use super::super::made::tests::one;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::style::{HEARTH, METRO};
    use crate::time::{DAY, HOUR};

    const AT: Vec3 = Vec3::new(5.0, 64.0, 5.0);

    /// So many grown people who were born and are nobody in particular, brought up among such a people, and of a middling temper.
    fn born(st: &mut Stage, n: usize, culture: u8) -> Vec<Id> {
        let c = st.soc.clock;
        let v: Vec<Id> = (20..9000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && !p.role.law() && p.role != Role::Stock && p.body.conscious() && p.culture == culture && p.children.is_empty() }).take(n).collect();
        assert_eq!(v.len(), n, "there are not so many of them");
        for id in &v {
            st.soc.p_mut(*id).tags.clear();
            of_such_a_mind(st, *id, |t| (t.empathy, t.agree, t.open, t.aggro, t.neuro, t.novelty, t.self_control, t.extra) = (0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5));
        }
        v
    }
    fn stand(st: &mut Stage, id: Id, at: Vec3, to: Vec3) {
        st.put_here(id, at);
        let a = st.get_mut(id).expect("there");
        a.plan.clear();
        a.plan.push_back(Step::Do { act: Act::None, secs: 500.0, at: None });
        (a.yaw, a.gaze) = (yaw_of(to - at), to + Vec3::Y * 1.4);
        (a.arrived, a.react) = (true, React::None);
    }
    fn by_day(st: &mut Stage, hour: f64) {
        st.soc.clock.t = (st.soc.clock.t / DAY).floor() * DAY + hour * HOUR;
        st.soc.pace = 0.0;
    }

    /// There is a street, and one of them is standing in it. How often somebody of such a people starts, and how far their heart jumps, how
    /// often they stand and stare.
    fn sights(culture: u8, hour: f64, mates: usize, each: impl Fn(&mut Stage, Id, Id)) -> (f32, f32, f32) {
        let (mut starts, mut stares, mut fear) = (0.0, 0.0, 0.0);
        const N: usize = 14;
        let mut st = Stage::new(world(5), floor());
        by_day(&mut st, hour);
        let v = born(&mut st, N + mates, culture);
        for k in 0..N {
            let id = one(&mut st.soc, Class::Basic);
            stand(&mut st, id, AT, AT + Vec3::Z * 4.0);
            stand(&mut st, v[k], AT + Vec3::Z * 4.2, AT);
            for (j, m) in v[N..].iter().enumerate() {
                stand(&mut st, *m, AT + Vec3::new(1.4 + j as f32, 0.0, 5.0), AT + Vec3::Z * 9.0);
            }
            each(&mut st, v[k], id);
            let (mut s, mut g, mut f) = (0.0f32, 0.0f32, 0.0f32);
            until(&mut st, 2.5, |st| {
                let a = st.get(v[k]).expect("there");
                s = s.max(matches!(a.react, React::Startle { .. }) as u8 as f32);
                g = g.max(matches!(a.react, React::Gawk { .. }) as u8 as f32);
                f = f.max(a.heat.fear);
                false
            });
            (starts, stares, fear) = (starts + s, stares + g, fear + f / N as f32);
            for i in v[N..].iter().chain([&v[k], &id]) {
                st.dismiss(*i);
            }
        }
        (starts, stares, fear)
    }

    /// Somebody out of the hills, by themselves at night, and there it stands; somebody from a town where there is one at every door walks by.
    #[test]
    fn whoever_has_never_seen_one_jumps() {
        let hills = sights(HEARTH, 23.0, 0, |_, _, _| {});
        let day = sights(HEARTH, 12.0, 2, |_, _, _| {});
        let town = sights(METRO, 23.0, 0, |_, _, _| {});
        eprintln!("starts, stares, fear: by night {hills:?}, by day with others {day:?}, in town {town:?}");
        assert!(hills.0 >= 7.0 && hills.2 > 0.35, "nobody starts: {hills:?}");
        assert!(day.0 < hills.0 && day.2 < hills.2 * 0.75, "it is no different by day, with people about: {day:?} {hills:?}");
        assert!(town.0 == 0.0 && town.2 < 0.08, "they jump at their own caretaker: {town:?}");
    }
}
