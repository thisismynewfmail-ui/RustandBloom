//! What one of them notices of people, and what it does about it.
//!
//! It has been standing in that kitchen for nine years, and nobody looks at a face as somebody does who has nothing else to look at. The
//! way the door shut. That somebody has moved the plate a hand's breadth away from them, and not touched it. That there are two small shoes
//! under the curtain, and feet in them. How much of that it can make out goes by how well it knows the face, by what its eyes are still good
//! for, and by whether it minds ([`Society::reads`]). And then it is not told what to do ([`Society::moved_to`]): whoever is
//! fond of them goes and stands beside them, whoever has been hit goes and sees to something in another room, and there are those whom it does not
//! concern.
//!
//! And there is a hand going up. Whoever has never been struck by that hand sees somebody waving ([`Society::has_learnt`]). The other
//! ones have stepped back before they have thought anything; and whoever it was that waved has seen it.
//!
//! In sight they do it with their own feet and hands ([`Stage::minds_them`]). Out of sight one evening comes to the same
//! ([`Society::minds_its_people`]).

use super::clockwork::{regard, voice};
use super::duty::Manner;
use super::estate::Place;
use super::item::{goods, Stack, What};
use super::live::*;
use super::person::{Id, *};
use super::society::Society;
use super::stage::*;
use super::talk::cap;
use super::tidings::Tone;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::mood::Mood;
use crate::rng::{hash, Rng};
use crate::time::DAY;
use crate::world::props::{self, Use};
use glam::Vec3;

type Lines = &'static [&'static str];

/// What there is to be read in somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// it has been one of those days, and somebody is going to have to pay for it
    Cross,
    /// they are not going to say so
    Low,
    /// they have had more than they can carry
    Drunk,
    /// they have not eaten
    Empty,
    /// somebody small does not want to be found
    Hidden,
}
/// And what one might do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// there is something to be seen to at the other end of the house
    Away,
    /// stand there, or sit down
    Beside,
    /// something to eat, or a glass of water
    Bring,
    /// say something, and go on with whatever it was
    Say,
    /// it is not its business
    Leave,
}

/// What it has on its mind of the people round it. (Nobody writes that down.)
#[derive(Clone, Debug, Default)]
pub struct Care {
    /// when it will next look at a face
    pub next: f32,
    /// what it is carrying, and to whom, and until when it will go on trying
    pub brings: Option<(Id, u16, f32)>,
    /// whom it is going to, and what for
    pub goes: Option<(Id, Sign, f32)>,
    /// whom it has seen to, what about, and when
    pub seen_to: Vec<(Id, Sign, f32)>,
    /// whose hand it has last stepped back from, and when
    pub flinched: (Id, f32),
    /// who has just jumped at the sight of it, and when
    pub jumped: Option<(Id, f32)>,
}

/// Does somebody do that with an arm that somebody else might take for the beginning of something?
fn lifts_a_hand(act: Act) -> bool {
    matches!(act, Act::Point | Act::Wave | Act::Punch | Act::Slash | Act::Swing | Act::Cheer | Act::Hammer | Act::Chop | Act::Push | Act::Kick | Act::Throw | Act::CallHelp | Act::Stretch | Act::ScratchHead)
}

impl Society {
    /// What it has learnt of somebody's hand: nought for whoever has never raised it against it .. 1.
    pub fn has_learnt(&self, id: Id, of: Id) -> f32 {
        let q = self.p(id);
        let now = self.clock.t;
        let done: f32 = q.memory.iter().filter(|m| m.by == of && m.to == id).map(|m| match m.act { Deed::Hit => 0.45, Deed::Shocked => 0.7, Deed::Unlimbed | Deed::Shot => 0.8, Deed::Menaced => 0.3, _ => 0.0 } * (0.35 + 0.65 * m.vivid(now).min(1.0))).sum();
        (done + 0.5 * q.tie(of).map_or(0.0, |t| (t.fear - 0.10).max(0.0))).min(1.0)
    }

    /// What it can tell by looking at them, and how sure it is of that: by how well it knows that face, how good its eyes still are, and how far
    /// anybody is somebody to it. `heat`: what they feel at this moment, for whoever has them before it.
    pub fn reads(&self, id: Id, who: Id, heat: Option<&Mood>) -> Vec<(Sign, f32)> {
        let (q, w) = (self.p(id), self.p(who));
        let Some(d) = q.droid.as_ref().filter(|_| !w.made() && w.alive()) else { return vec![] };
        let ph = q.nature();
        let t = &ph.temper;
        let known = q.tie(who).map_or(0.0, |t| t.known);
        let able = (0.22 + 0.55 * known + 0.30 * t.empathy + 0.10 * t.consc) * (0.4 + 0.6 * d.able().sight.min(1.0));
        let their = w.nature();
        // (some people are an open book, and some are shut)
        let open = 0.75 + 0.35 * their.temper.extra - 0.35 * their.temper.self_control;
        let m = |f: &str| w.mood.get(f).max(heat.map_or(0.0, |h| h.get(f)));
        let mut v = vec![];
        let mut add = |s: Sign, x: f32| if x > 0.04 { v.push((s, x.min(1.0))) };
        add(Sign::Cross, (m("anger") * open - 0.28) * 1.6 * able);
        add(Sign::Low, (m("sadness").max(m("grief")).max(0.8 * m("shame")) * open - 0.26) * 1.6 * able);
        add(Sign::Drunk, (w.body.drunk - 0.35) * 1.4 * (0.4 + able));
        // (that somebody has not eaten one sees by the plate; and by their hands)
        add(Sign::Empty, (0.30 - w.need.food) * 3.2 * (0.25 + able));
        v
    }

    /// What it would do about that, by its own lights: each with how much there is to be said for it.
    pub fn moved_to(&self, id: Id, who: Id, s: Sign, much: f32) -> [(Move, f32); 5] {
        let (q, w) = (self.p(id), self.p(who));
        let ph = q.nature();
        let t = &ph.temper;
        let d = q.droid.as_ref();
        let (like, fear) = q.tie(who).map_or((0.0, 0.0), |t| (t.like, t.fear));
        let learnt = self.has_learnt(id, who);
        let class = d.map_or(0.0, |d| [0.0, 0.04, 0.16, -0.04, -0.06][d.class() as usize]);
        // (whoever is there for them has something of that in the governor; whoever has them for a master has it twice)
        let bound = d.map_or(0.0, |d| d.govern * if d.owner == who { 0.30 } else if self.under_one_roof(id, who) { 0.18 } else { 0.0 });
        let heart = 0.40 * t.empathy + 0.25 * t.bond + 0.55 * like + bound + class - 0.35 * fear - 0.35 * learnt;
        let nerve = 0.45 * t.neuro + 0.9 * learnt + 0.5 * fear - 0.15 * t.aggro;
        let hands = d.map_or(0, |d| d.able().hands) > 0;
        let small = w.age(&self.clock) < 14.0;
        let (away, beside, bring, say) = match s {
            // whoever has been struck before knows what that is the beginning of
            Sign::Cross => (0.15 + 1.1 * nerve, heart - 0.8 * learnt - 0.10, 0.55 * heart - 0.10, 0.35 * heart + 0.10 * t.extra),
            Sign::Low => (0.25 * nerve - 0.10, 0.20 + heart, 0.05 + 0.75 * heart, 0.10 + 0.5 * heart + 0.15 * t.extra),
            Sign::Drunk => (0.10 + 0.7 * nerve, 0.35 * heart, 0.10 + 0.9 * heart, 0.15 + 0.3 * t.aggro + 0.2 * heart),
            Sign::Empty => (0.0, 0.0, 0.25 + 1.1 * heart, 0.10 + 0.6 * heart),
            Sign::Hidden => (0.0, 0.35 + heart + 0.2 * t.empathy, 0.0, 0.20 + 0.3 * t.extra),
        };
        let shy = if small { 0.0 } else { 0.08 };
        [(Move::Away, away * much), (Move::Beside, (beside - shy) * much), (Move::Bring, if hands { bring * much } else { 0.0 }), (Move::Say, say * much), (Move::Leave, 0.14 + 0.10 * t.self_control)]
    }
    /// Do these two live in the same house?
    pub(super) fn under_one_roof(&self, a: Id, b: Id) -> bool {
        let at = |i: Id| self.p(i).home.map(|h| (h.town, h.lot));
        at(a).is_some() && at(a) == at(b)
    }
    /// Something to eat out of that house, if there is anything: which.
    pub(super) fn something_to_eat(&self, id: Id, l: Option<Place>) -> Option<(u16, bool)> {
        let feeds = |s: &Stack| matches!(s.def().kind, What::Food { food, .. } if food > 0.04) && !s.drained() && !s.locked();
        let of = |b: &super::item::Bag| b.find(feeds).and_then(|k| b.slots[k].as_ref()).map(|s| s.id);
        of(&self.p(id).bag).map(|i| (i, true)).or_else(|| of(&self.lots.get(&l?)?.stock).map(|i| (i, false)))
    }
    /// Somebody has been brought something, and has eaten it. It is only bread; and it was noticed.
    pub(super) fn is_fed_by(&mut self, who: Id, by: Id, item: u16, bag: bool) -> bool {
        let l = self.p(by).home.or(self.p(by).post).map(|h| (h.town, h.lot));
        let got = if bag { self.p_mut(by).bag.take(item, 1) } else { l.and_then(|l| self.lots.get_mut(&l)).map_or(0, |f| f.stock.take(item, 1)) };
        if got == 0 {
            return false;
        }
        let What::Food { food, water, .. } = super::item::def(item).kind else { return false };
        let now = self.clock.t;
        let q = self.p_mut(who);
        (q.need.food, q.need.water) = ((q.need.food + food.max(0.18)).min(1.0), (q.need.water + water).min(1.0));
        q.need.comfort = (q.need.comfort + 0.06).min(1.0);
        q.mood.joy = (q.mood.joy + 0.06).min(1.0);
        self.is_thought_of(who, by, 0.05);
        let q = self.p_mut(by);
        q.need.purpose = (q.need.purpose + 0.05).min(1.0);
        q.tie_mut(who, now).known += 0.01;
        true
    }
    /// It was noticed. That is a thing that people remember, and it is not always clear to them why. (Whoever takes it for a kettle has been
    /// brought a plate by a kettle.)
    pub(super) fn is_thought_of(&mut self, who: Id, by: Id, k: f32) {
        let (now, place) = (self.clock.t, self.p(who).town);
        let warm = regard(self, who, Some(by)).0;
        let k = k * (0.6 + warm).clamp(0.1, 1.4);
        let q = self.p_mut(who);
        q.need.company = (q.need.company + 0.05).min(1.0);
        let t = q.tie_mut(by, now);
        (t.like, t.trust, t.known) = ((t.like + k).min(1.0), (t.trust + 0.6 * k).min(1.0), (t.known + 0.02).min(1.0));
        // (one keeps the first of it, and not every evening)
        if who > PLAYER && warm > -0.1 && !q.memory.iter().any(|m| m.act == Deed::Kind && m.by == by && now - m.when < 5.0 * DAY) {
            self.lives_through(who, Memory { when: now, act: Deed::Kind, by, to: who, place, feel: 0.25 + 0.2 * warm.max(0.0), sure: 1.0, from: 0, note: "noticed".into() });
        }
        let o = self.p_mut(by);
        o.mood.joy = (o.mood.joy + 0.04).min(1.0);
        let t = o.tie_mut(who, now);
        t.known = (t.known + 0.015).min(1.0);
    }

    // ------------------------------------------------------------- with nobody looking

    /// How well it keeps out of the way of somebody who is in that sort of mood: 0 not at all .. nearly 1. Whoever has learnt to read a face has
    /// had a reason to.
    pub(super) fn keeps_clear(&self, id: Id, of: Id) -> f32 {
        let cross = self.reads(id, of, None).into_iter().find(|s| s.0 == Sign::Cross).map_or(0.0, |s| s.1);
        let away = self.moved_to(id, of, Sign::Cross, 1.0)[0].1;
        (1.8 * cross * away.clamp(0.0, 1.2)).clamp(0.0, 0.8)
    }
    /// One evening with those it lives with, as `minds_them` would have had it: who has not eaten, and who has not said a word.
    pub(super) fn minds_its_people(&mut self, id: Id) {
        let q = self.p(id);
        let Some(l) = q.home.map(|h| (h.town, h.lot)).filter(|_| q.alive() && q.wakeful() && !q.put() && !self.live.contains(&id)) else { return };
        let v: Vec<Id> = self.mortals(l.0 as usize).filter(|i| *i > PLAYER && self.p(*i).home.map(|h| (h.town, h.lot)) == Some(l) && !self.live.contains(i)).take(8).collect();
        let mut r = Rng::new(hash(self.seed, &[id as i64, self.clock.day(), 0x3B1D]));
        for w in v {
            for (s, much) in self.reads(id, w, None) {
                let m = self.moved_to(id, w, s, much);
                let k: Vec<f32> = m.iter().map(|x| x.1.max(0.0)).collect();
                match m[r.weighted(&k)].0 {
                    Move::Bring if matches!(s, Sign::Empty | Sign::Low) => {
                        if let Some((item, bag)) = self.something_to_eat(id, Some(l)) {
                            self.is_fed_by(w, id, item, bag);
                        }
                    }
                    Move::Beside => {
                        self.solace(w, id, 0.05);
                        self.is_thought_of(w, id, 0.03);
                    }
                    Move::Say | Move::Bring if s != Sign::Cross => self.is_thought_of(w, id, 0.012),
                    _ => continue,
                }
                break;
            }
        }
    }
}

// ---------------------------------------------------------------------------------------- where it can be seen

impl Stage {
    fn dice_of_care(&self, id: Id, who: Id, what: i64) -> Rng {
        Rng::new(hash(self.soc.seed ^ 0xCA2E, &[id as i64, who as i64, (self.time * 20.0) as i64, what]))
    }

    /// There is a hand going up, a yard and a half away. Four times a second: one cannot think about it any longer than that.
    pub(super) fn minds_the_hand(&mut self, a: &mut Live) {
        let q = self.soc.p(a.id);
        if !q.wakeful() || !(a.react.is_none() || matches!(a.react, React::Follow { .. } | React::Gawk { .. } | React::Held { .. })) || a.daze > 0.0 || self.time - a.eyes.care.flinched.1 < 4.0 && a.eyes.care.flinched.1 > 0.0 {
            return;
        }
        let me = a.pos;
        let up = self.near(me, 3.4).filter(|s| s.id != a.id && !s.down && matches!(s.kind, Being::Person | Being::You) && a.seen.iter().any(|w| w.id == s.id && w.sure > 0.35 && w.t < 1.0)).find(|s| {
            let arm = s.arm.is_some_and(|g| g.what.raised());
            arm || self.get(s.id).is_some_and(|l| lifts_a_hand(l.act) && l.t < 0.8)
        });
        let Some(s) = up.copied() else { return };
        let learnt = self.soc.has_learnt(a.id, s.id);
        if learnt < 0.12 {
            // (they are waving to somebody)
            return;
        }
        let mut r = self.dice_of_care(a.id, s.id, 1);
        let neuro = q.nature().temper.neuro;
        a.eyes.care.flinched = (s.id, self.time);
        if !r.chance(learnt * (0.75 + 0.6 * neuro)) {
            return;
        }
        let near = (s.pos - me).length();
        a.feel("fear", 0.25 + 0.55 * learnt);
        a.focus = Focus { at: s.eye - Vec3::Y * 0.35, who: s.id, pull: 1.5, until: self.time + 1.2 };
        a.chat = None;
        if !a.put {
            let follows = a.react;
            if learnt > 0.45 && near < 2.2 && !a.anchored && a.stance == Stance::Stand && !matches!(follows, React::Held { .. }) {
                a.plan.push_front(Step::Do { act: Act::CoverUp, secs: 1.1, at: None });
                a.t = 0.0;
            }
            if !matches!(follows, React::Held { .. }) {
                a.react = React::Startle { t: 0.55 };
            }
        }
        if a.say.is_none() && r.chance(0.35) {
            let class = q_class(self.soc.p(a.id));
            let l = voice((*r.pick(FLINCHED[class])).into(), self.soc.p(a.id), &mut r);
            self.speak(a, s.id, l, 0.35);
        }
        self.has_seen_it_flinch(s.id, a.id, &mut r);
    }
    /// And whoever has only waved has seen that. It is something to have seen; what, is a matter of who one is.
    fn has_seen_it_flinch(&mut self, who: Id, it: Id, r: &mut Rng) {
        let now = self.soc.clock.t;
        if who == PLAYER {
            let name = cap(&self.called(it).0);
            self.toast(Tone::Word, format!("{name} has flinched. You had only moved your hand."));
            return;
        }
        let q = self.soc.p(who);
        if q.made() || !q.adult(&self.soc.clock) {
            return;
        }
        let (warm, _) = regard(&self.soc, who, Some(it));
        let cruel = Manner::of(&self.soc, who, Some(it)) == Manner::Cruel;
        let Some(l) = self.get_mut(who) else { return };
        // (not if there was more to it than waving)
        if matches!(l.act, Act::Punch | Act::Slash | Act::Kick | Act::Push) {
            return;
        }
        let at = 1.2;
        if cruel {
            l.feel("joy", 0.10);
            if r.chance(0.4) {
                let line = *r.pick(GOOD);
                l.eyes.owes = Some((at, it, line.into()));
            }
        } else if warm > -0.05 {
            l.feel("shame", 0.15 + 0.5 * warm.max(0.0));
            l.feel("sadness", 0.10);
            if r.chance(0.35 + 0.4 * warm.max(0.0)) {
                let line = *r.pick(ONLY);
                l.eyes.owes = Some((at, it, line.into()));
            }
            let t = self.soc.p_mut(who).tie_mut(it, now);
            t.like = (t.like + 0.01).min(1.0);
        }
        let time = self.time;
        if let Some(o) = self.get_mut(who).and_then(|l| l.eyes.owes.as_mut()).filter(|o| o.0 == at) {
            // (a breath later)
            o.0 = time + at;
        }
    }

    /// Once a second, for one of them that is on, and has eyes. Every so often it looks at somebody's face.
    pub(super) fn minds_them(&mut self, a: &mut Live) {
        if !self.soc.p(a.id).wakeful() || a.chat.is_some() || a.busy_with_you || a.react.urgent() || a.daze > 0.0 || a.bound != Bound::Free {
            return;
        }
        self.has_got_there(a);
        if self.has_frightened_somebody(a) {
            return;
        }
        if self.time < a.eyes.care.next || a.say.is_some() || a.eyes.care.goes.is_some() || a.eyes.care.brings.is_some() {
            return;
        }
        let mut r = self.dice_of_care(a.id, 0, 2);
        a.eyes.care.next = self.time + r.range(4.0, 8.0);
        let now = self.time;
        a.eyes.care.seen_to.retain(|s| now - s.2 < 420.0);
        let me = a.pos;
        // ---- somebody of its own, or somebody it knows; or somebody small, whoever they are
        let clock = self.soc.clock;
        let v: Vec<Id> = self.near(me, 9.0).filter(|s| s.id != a.id && !s.down && matches!(s.kind, Being::Person | Being::You) && !self.soc.p(s.id).made() && a.seen.iter().any(|w| w.id == s.id && w.sure > 0.45 && w.t < 1.5)).map(|s| s.id).collect();
        let mut best: Option<(f32, Id, Sign, Move)> = None;
        for w in v {
            let q = self.soc.p(a.id);
            let known = q.tie(w).map_or(0.0, |t| t.known);
            let small = self.soc.p(w).age(&clock) < 14.0;
            let theirs = q.droid.as_ref().is_some_and(|d| d.owner == w) || self.soc.under_one_roof(a.id, w) || q.follows == w;
            let mut signs = if small && !theirs && known < 0.1 || !small && !theirs && known < 0.15 { vec![] } else { self.soc.reads(a.id, w, self.get(w).map(|l| &l.heat)) };
            if small && self.get(w).is_some_and(|l| matches!(l.react, React::Cower { .. }) || matches!(l.plan.front(), Some(Step::Stay(Stay::Hide)))) {
                signs.push((Sign::Hidden, 0.9));
            }
            for (s, much) in signs {
                if a.eyes.care.seen_to.iter().any(|x| x.0 == w && x.1 == s) {
                    continue;
                }
                let m = self.soc.moved_to(a.id, w, s, much);
                let k: Vec<f32> = m.iter().map(|x| x.1.max(0.0)).collect();
                let i = r.weighted(&k);
                if best.is_none_or(|b| much > b.0) {
                    best = Some((much, w, s, m[i].0));
                }
            }
        }
        let Some((_, who, s, what)) = best else { return };
        a.eyes.care.seen_to.push((who, s, now));
        if what == Move::Leave {
            return;
        }
        // it has seen it. That much one can see in its face
        a.focus = Focus { at: a.eye(), who, pull: 1.0, until: now + 2.4 };
        let free = !a.put && a.react.is_none() && !a.anchored && a.stance == Stance::Stand && a.ride.is_none() && !a.plan.iter().take(2).any(|p| p.firm()) && a.go != crate::droid::Go::Not;
        match what {
            // (whoever is going along with them has it out of its bag, and holds it out)
            Move::Bring if !free && !a.put && a.hold == [0; 2] && self.soc.something_to_eat(a.id, None).is_some() => {
                let item = self.soc.something_to_eat(a.id, None).map_or(0, |i| i.0);
                (a.eyes.care.brings, a.hold[1]) = (Some((who, item, now + 12.0)), item);
            }
            _ if !free => self.puts_it_into_words(a, who, s, &mut r),
            Move::Away => self.finds_something_to_do(a, who, &mut r),
            Move::Beside => {
                a.eyes.care.goes = Some((who, s, now + 14.0));
                a.plan.push_front(Step::Near { who, gap: if s == Sign::Hidden { 1.0 } else { 1.15 }, pace: Pace::Walk });
                a.t = 0.0;
            }
            Move::Bring => {
                let l = self.soc.land.lot_at(me.x.floor() as i32, me.z.floor() as i32);
                let own = self.soc.p(a.id).home.or(self.soc.p(a.id).post).map(|h| (h.town, h.lot)).filter(|h| Some(*h) == l);
                let Some((item, bag)) = self.soc.something_to_eat(a.id, own) else {
                    self.puts_it_into_words(a, who, s, &mut r);
                    return;
                };
                a.eyes.care.brings = Some((who, item, now + 40.0));
                a.plan.push_front(Step::Near { who, gap: 1.0, pace: Pace::Walk });
                a.plan.push_front(Step::Hold { right: item, left: 0 });
                if let Some(q) = (!bag).then(|| self.find_prop(me, 12.0, |q| matches!(props::DEFS[q.kind as usize].what, Use::Cook(_) | Use::Store(_)))).flatten() {
                    // (out of the cupboard)
                    a.plan.push_front(Step::Do { act: Act::Open, secs: 1.2, at: Some(Vec3::from(q.pos) + Vec3::Y * 0.9) });
                    a.plan.push_front(Step::Go { to: q.pos.into(), ok: 1.35, pace: Pace::Walk });
                }
                a.t = 0.0;
            }
            _ => self.puts_it_into_words(a, who, s, &mut r),
        }
    }
    /// Somebody has looked up, and there it was, and they have jumped. It did not do anything. It never has to. There are those of them who stand quite
    /// still, then, and say that they are only passing; and there are those to whom it is all the same by now.
    fn has_frightened_somebody(&mut self, a: &mut Live) -> bool {
        let Some((who, at)) = a.eyes.care.jumped.take() else { return false };
        if self.time - at > 3.0 || !a.seen.iter().any(|w| w.id == who && w.sure > 0.3 && w.t < 2.0) {
            return false;
        }
        let Some(s) = self.shade(who).copied().filter(|s| !s.down) else { return false };
        let mut r = self.dice_of_care(a.id, who, 5);
        let ph = self.soc.p(a.id).nature();
        let t = &ph.temper;
        // (the first time it is a thing to have happened. After some hundred of them it is the weather)
        a.feel("sadness", 0.10 + 0.25 * t.neuro);
        a.feel("shame", 0.20 * t.empathy);
        {
            let q = self.soc.p_mut(a.id);
            q.mood.sadness = (q.mood.sadness + 0.015).min(1.0);
        }
        if !r.chance(0.20 + 0.45 * t.empathy + 0.30 * t.agree - 0.35 * t.aggro) {
            return false;
        }
        a.focus = Focus { at: s.eye, who, pull: 1.1, until: self.time + 1.8 };
        if a.say.is_none() {
            let l = voice((*r.pick(ONLY_ME[q_class(self.soc.p(a.id))])).into(), self.soc.p(a.id), &mut r);
            self.speak(a, who, l, 0.4);
        }
        if (s.pos - a.pos).length() < 4.5 && !a.put && a.react.is_none() && !a.plan.iter().take(2).any(|p| p.firm()) {
            // it gives them the pavement
            a.elbow = Some(s.pos);
            self.give_room(a);
        }
        if let Some(o) = self.get_mut(who) {
            // (it is a little less, with a voice to it, and a step back)
            o.heat.fear *= 0.75;
        }
        true
    }
    /// It has got to whoever it was going to.
    fn has_got_there(&mut self, a: &mut Live) {
        let now = self.time;
        if let Some((who, item, till)) = a.eyes.care.brings {
            let arm = if a.react.is_none() { 1.8 } else { 2.8 };
            let near = self.shade(who).is_some_and(|s| !s.down && (s.pos - a.pos).length() < arm);
            if near && a.vel.length() < 0.6 && a.hold[1] == item {
                a.eyes.care.brings = None;
                let mut r = self.dice_of_care(a.id, who, 3);
                a.hold = [0; 2];
                let yaw = self.shade(who).map_or(a.yaw, |s| yaw_of(s.pos - a.pos));
                self.face(a, yaw, 0.3);
                a.plan.push_front(Step::Do { act: Act::Serve, secs: 1.6, at: None });
                a.t = 0.0;
                self.puts_it_into_words(a, who, Sign::Empty, &mut r);
                let bag = self.soc.p(a.id).bag.count(item) > 0;
                if who == PLAYER {
                    // (what one does with it is one's own affair)
                    let had = if bag { self.soc.p_mut(a.id).bag.take(item, 1) } else { self.soc.p(a.id).home.map(|h| (h.town, h.lot)).and_then(|l| self.soc.lots.get_mut(&l)).map_or(0, |f| f.stock.take(item, 1)) };
                    if had > 0 {
                        let left = self.soc.p_mut(PLAYER).bag.add(Stack::new(item, 1));
                        let (name, what) = (cap(&self.called(a.id).0), super::item::some(1, super::item::def(item).name));
                        self.toast(Tone::Gift, if left.is_none() { format!("{name} has brought you {what}.") } else { format!("{name} has brought you {what}, and you have no hand free for it.") });
                    }
                } else if self.soc.is_fed_by(who, a.id, item, bag) {
                    if let Some(o) = self.get_mut(who) {
                        o.feel("surprise", 0.15);
                        o.feel("joy", 0.15);
                        o.hold[1] = goods(props::p::BREAD);
                        if o.react.is_none() && o.chat.is_none() && !o.plan.iter().take(2).any(|p| p.firm()) {
                            o.plan.push_front(Step::Hold { right: 0, left: 0 });
                            o.plan.push_front(Step::Do { act: Act::Eat, secs: 6.0, at: None });
                            o.t = 0.0;
                        }
                    }
                }
            } else if now > till {
                (a.eyes.care.brings, a.hold) = (None, [0; 2]);
            }
        }
        if let Some((who, s, till)) = a.eyes.care.goes {
            let near = self.shade(who).copied().filter(|s| !s.down && (s.pos - a.pos).length() < 1.9);
            if let Some(at) = near.filter(|_| a.vel.length() < 0.6) {
                a.eyes.care.goes = None;
                let mut r = self.dice_of_care(a.id, who, 4);
                self.stands_by(a, who, s, &at, &mut r);
            } else if now > till {
                a.eyes.care.goes = None;
            }
        }
    }
    /// Beside them. It does not do anything there; it is there.
    fn stands_by(&mut self, a: &mut Live, who: Id, s: Sign, at: &Shade, r: &mut Rng) {
        let low = matches!(s, Sign::Hidden) || matches!(at.stance, Stance::Sit | Stance::Floor | Stance::Kneel);
        let knees = low && a.go == crate::droid::Go::Walk && a.tall < 2.2;
        a.plan.push_front(if knees { Step::Show { act: Act::None, stance: Stance::Kneel, secs: r.range(5.0, 9.0) } } else { Step::Wait(r.range(5.0, 10.0)) });
        a.t = 0.0;
        self.puts_it_into_words(a, who, s, r);
        if who == PLAYER {
            return;
        }
        self.soc.solace(who, a.id, 0.05);
        self.soc.is_thought_of(who, a.id, if s == Sign::Hidden { 0.05 } else { 0.03 });
        let uneasy = regard(&self.soc, who, Some(a.id)).1;
        self.mail.push((who, Msg::Look { at: a.eye(), who: a.id, pull: 1.0 }));
        if let Some(o) = self.get_mut(who) {
            // (it is only a face, and it has come to look for one. There are those whom that does not help)
            let k = if uneasy > 0.45 { 1.05 } else { 0.55 };
            o.heat.fear *= k;
            o.heat.sadness *= k;
            if s == Sign::Hidden && uneasy < 0.45 {
                if let React::Cower { t } = o.react {
                    o.react = React::Cower { t: t.min(2.0) };
                }
            }
        }
    }
    /// There is always something to be seen to at the other end of the house. It goes and sees to it, and it goes quietly.
    fn finds_something_to_do(&mut self, a: &mut Live, from: Id, r: &mut Rng) {
        let Some(s) = self.shade(from).map(|s| s.pos) else { return };
        let me = a.pos;
        let off = Vec3::new(me.x - s.x, 0.0, me.z - s.z).normalize_or(dir_of(a.yaw));
        let to = me + glam::Quat::from_rotation_y(r.range(-0.7, 0.7)) * off * r.range(4.0, 7.0);
        let far = (me - s).length();
        let q = self.step_off(to, 3, |q| (q - to).length() - 0.7 * (q - s).length().min(9.0));
        if let Some(q) = q.filter(|q| (*q - s).length() > far + 1.2 && self.handy(a, *q, 1500)) {
            a.eyes.shun = Some((from, 4.0));
            a.chore = None;
            a.act = Act::None;
            a.halt();
            a.plan.push_front(Step::Wait(r.range(6.0, 14.0)));
            a.plan.push_front(Step::Go { to: q, ok: 0.6, pace: Pace::Walk });
            a.t = 0.0;
        }
        a.feel("fear", 0.12);
        // (it does not say anything. That is part of it)
    }
    fn puts_it_into_words(&mut self, a: &mut Live, who: Id, s: Sign, r: &mut Rng) {
        if a.say.is_some() || self.soc.p(a.id).gist().is_some_and(|g| g.hush > self.soc.clock.t) {
            return;
        }
        let v = WORDS[s as usize][q_class(self.soc.p(a.id))];
        let l = r.pick(v).replace("{you}", &self.soc.p(who).given);
        let l = voice(l, self.soc.p(a.id), r);
        self.speak(a, who, l, if s == Sign::Hidden { 0.22 } else { 0.4 });
        if who > PLAYER {
            let now = self.soc.clock.t;
            let day = (now / DAY).floor();
            // (once a day it is something that somebody has said; more often it is that thing again)
            let q = self.soc.p_mut(who);
            if !q.memory.iter().any(|m| m.act == Deed::Kind && m.by == a.id && (m.when / DAY).floor() == day) {
                self.soc.is_thought_of(who, a.id, 0.012);
            }
        }
    }
}
fn q_class(q: &Person) -> usize {
    q.droid.as_ref().map_or(0, |d| d.class() as usize)
}

// ---------------------------------------------------------------------------------------- the words

/// What each class of them says to what it has seen (`Sign`, in that order; and then `Class`).
const WORDS: [[Lines; 5]; 5] = [
    // ---- they are cross
    [
        &["You shut the door harder than you usually do. I only mention it.", "I will be in the next room. I will be there for as long as you like.", "Would it help to be angry with me? I do not mind. It has been known to help."],
        &["Bad day, {you}? You needn't tell me. I've had it off your shoulders already.", "Sit. Shout, if you want to. The walls have heard worse, and so have I."],
        &["Oh dear. Was it them again, {you}?", "I've put everything that breaks on the top shelf. That's a joke. I haven't. Shall I?", "You needn't say anything, {you}. I'll be over here, being useful."],
        &["Who was it?", "You want something carried, {you}? It helps. Carrying."],
        &["{you} is loud. This one will be under the table.", "Is it the floor? It can be a different floor."],
    ],
    // ---- they are low
    [
        &["You have not turned a page for eleven minutes, {you}.", "I do not know what one says. I can stand here. I am good at standing here.", "You have sat like that before. It passed. I made a note of it at the time."],
        &["You've put your nice face away, {you}. You don't have to get it out for me.", "Come on. Tell me who, and I'll be rude about them.", "I'd hold your coat, if you wanted to go and have a good cry in the yard."],
        &["You've gone quiet, {you}. You don't have to say. I'll stop here a bit.", "Shall I open the window? It's a different sort of air. It doesn't fix anything. It's only different.", "I noticed. I wasn't going to say that I'd noticed. I noticed."],
        &["You're sad.", "I'll stand here, {you}. Nothing gets past me. That sort of thing doesn't either."],
        &["{you} is leaking. That is allowed.", "This one has brought a button. It is a good button."],
    ],
    // ---- they have had more than they can carry
    [
        &["There are two stairs there, {you}. There have always been two.", "I will stand on this side of you. You may lean. I am rated for it."],
        &["You're on your fourth sheet to the wind, darling. Shoes off. Then bed.", "You'll hate me for saying so tomorrow. Water. Drink that."],
        &["Give me your arm, {you}. No, the other one. That's a coat stand.", "There. Slowly. We've all been a bit unsteady. I was, when they changed my left foot."],
        &["You're listing, {you}.", "I'll carry you, if you fall. Don't fall."],
        &["{you} is going round corners that are not there.", "Mind the bucket! Mind the. It's all right. It was only the bucket."],
    ],
    // ---- they have not eaten
    [
        &["You have not eaten since yesterday, {you}. I keep count. I was not asked to.", "I have put it where you will see it. You need not say thank you to it.", "It is bread. I am told that one feels better for it."],
        &["You're all eyes and elbows, {you}. Eat something.", "I can't eat it myself, so it's no good looking at me like that. Eat."],
        &["You haven't touched your plate, {you}. I've warmed it up. I've warmed it up twice.", "Just a corner of it. To please me. I know that it oughtn't to please me. It does.", "You did say that you'd eat later. It's later."],
        &["Eat, {you}. One doesn't lift anything on nothing.", "You're light. I noticed when you went past."],
        &["{you} is empty! Low! {you} is low!", "Found this. It is not from the floor. It is not from the floor TODAY."],
    ],
    // ---- somebody small does not want to be found
    [
        &["I have not seen you. I shall go on not seeing you for as long as is required.", "I am standing in front of you. That is a coincidence."],
        &["Pull your foot in, sweetheart. There. Nobody'd know.", "I never saw a soul. Is it a game? Or is it not a game?"],
        &["I can't see anybody. There's nobody here at all. Are you all right, nobody?", "Move up. I'll be the wall. I'm very good at being a wall.", "Is it a game, {you}? Blink once if it's a game. Then I'll stay till it's over."],
        &["Get behind me.", "Nobody here. Only me. I'm wide."],
        &["Two feet under a curtain! No. This one saw no feet.", "It is a good place. This one goes there too."],
    ],
];
const FLINCHED: [Lines; 5] = [
    &["I beg your pardon. I thought that was for me.", "It is a reflex. I am told that I have not got any."],
    &["I wasn't. I just moved. I just felt like moving.", "Careful. I bruise. I don't, but I do."],
    &["Oh! No, I'm all right. I thought. I'm all right.", "I'm sorry! What did I do? I'm sorry."],
    &["Mm.", "Thought you were going to."],
    &["Not the boot!", "This one is going! This one is going!"],
];
/// To somebody who has jumped.
const ONLY_ME: [Lines; 5] = [
    &["I did not mean to be here so suddenly.", "I will stand still. I am told that it helps.", "It is all right. I am going the other way."],
    &["I know. It's the shoes. Nobody hears a thing until they do.", "Do I look as bad as that? Don't answer.", "It's only me. It's only ever me."],
    &["Oh! I'm so sorry! I ought to wear a bell.", "I'm only going home. I'm nobody at all.", "Please don't run. I never run after anybody."],
    &["Only passing.", "I'm slow. You've time.", "Go first."],
    &["This one is small! This one is very small!", "Not a rat. Nobody is a rat. Good evening.", "Backing up. Mind your feet. Backing up."],
];
/// And what whoever had only waved says to that.
const ONLY: Lines = &["I was only waving.", "I wasn't going to. I wouldn't.", "Hey. No. It's all right.", "Who did that to you? Was that me?"];
const GOOD: Lines = &["It's learning.", "That's right. You remember that.", "Look at that. You don't even have to touch it."];

#[cfg(test)]
mod tests {
    use super::super::beheld::tests::{at_hour, stand};
    use super::super::duty::tests::{of_such_a_mind, until};
    use super::super::made::tests::one;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::Class;

    const AT: Vec3 = Vec3::new(5.0, 64.0, 5.0);

    fn stage() -> Stage {
        let mut st = Stage::new(world(5), floor());
        at_hour(&mut st, 12.0);
        st
    }
    fn born(st: &mut Stage, ages: std::ops::Range<f32>) -> Id {
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && ages.contains(&p.age(&c)) && !p.role.law() && p.role != Role::Stock && p.body.conscious() && p.home.is_some() && st.get(*i).is_none() }).expect("somebody");
        st.soc.p_mut(id).tags.clear();
        of_such_a_mind(st, id, |t| (t.agree, t.aggro, t.neuro, t.self_control, t.empathy, t.extra) = (0.6, 0.4, 0.5, 0.4, 0.6, 0.6));
        st.soc.p_mut(id).need = Needs { food: 0.9, water: 0.9, ..Default::default() };
        id
    }

    /// Somebody waves. Whoever has never been struck by that hand sees somebody waving; whoever has been steps back; and whoever waved has seen it.
    #[test]
    fn a_hand_goes_up() {
        let mut back = vec![];
        for struck in [0, 4] {
            let mut st = stage();
            let who = born(&mut st, 25.0..50.0);
            let id = one(&mut st.soc, Class::Nandroid);
            of_such_a_mind(&mut st, id, |t| t.neuro = 0.8);
            let now = st.soc.clock.t;
            for k in 0..struck {
                let place = st.soc.p(id).town;
                st.soc.p_mut(id).remember(Memory { when: now - k as f64 * 0.3 * DAY, act: Deed::Hit, by: who, to: id, place, feel: -0.6, sure: 1.0, from: 0, note: String::new() });
            }
            st.soc.p_mut(id).tie_mut(who, now).fear = 0.15 * struck as f32;
            stand(&mut st, id, AT, AT + Vec3::Z);
            stand(&mut st, who, AT + Vec3::Z * 1.8, AT);
            until(&mut st, 1.5, |_| false);
            let mut n = 0;
            for _ in 0..5 {
                let a = st.get_mut(who).expect("there");
                a.plan.push_front(Step::Do { act: Act::Wave, secs: 1.2, at: None });
                a.t = 0.0;
                n += until(&mut st, 5.0, |st| st.get(id).is_some_and(|a| matches!(a.react, React::Startle { .. }))) as i32;
                until(&mut st, 3.0, |_| false);
            }
            back.push((n, st.soc.has_learnt(id, who) > 0.5));
        }
        assert_eq!(back[0], (0, false), "it steps back from somebody who waves");
        assert!(back[1].0 >= 3 && back[1].1, "it has learnt nothing: {back:?}");
    }

    /// A master comes in like that. One that has been struck finds something to do at the other end of the house, and one that is fond of them
    /// goes and stands by them. Neither has been told to.
    #[test]
    fn a_bad_evening() {
        let mut gap = vec![];
        for fond in [false, true] {
            let mut st = stage();
            let who = born(&mut st, 25.0..50.0);
            let id = one(&mut st.soc, Class::Nandroid);
            st.soc.give_android(id, who);
            let now = st.soc.clock.t;
            of_such_a_mind(&mut st, id, |t| (t.neuro, t.empathy, t.bond) = if fond { (0.2, 0.95, 0.9) } else { (0.9, 0.3, 0.3) });
            {
                let t = st.soc.p_mut(id).tie_mut(who, now);
                (t.known, t.like, t.fear) = if fond { (0.9, 0.8, 0.0) } else { (0.9, -0.2, 0.6) };
            }
            if !fond {
                let place = st.soc.p(id).town;
                for k in 0..3 {
                    st.soc.p_mut(id).remember(Memory { when: now - k as f64 * DAY, act: Deed::Hit, by: who, to: id, place, feel: -0.6, sure: 1.0, from: 0, note: String::new() });
                }
            }
            // twenty-five evenings: how often it has gone up to them, how often it has gone off, and how often it has done nothing of the kind.
            // (It does not do the same every evening, and out of seven of them one learns very little)
            let mut n = [0; 3];
            for k in 0..25 {
                stand(&mut st, id, AT, AT + Vec3::Z);
                stand(&mut st, who, AT + Vec3::Z * 3.0, AT);
                st.get_mut(id).expect("there").eyes = Default::default();
                // (the first of them is an ordinary one)
                st.soc.p_mut(who).mood = Mood { anger: if k == 0 { 0.0 } else { 0.9 }, ..Default::default() };
                let (mut least, mut most) = (f32::MAX, 0.0f32);
                until(&mut st, 16.0, |st| {
                    let (Some(a), Some(b)) = (st.get(id), st.get(who)) else { return true };
                    let d = (a.pos - b.pos).length();
                    (least, most) = (least.min(d), most.max(d));
                    false
                });
                if k == 0 {
                    assert!(least > 2.2 && most < 4.5, "there was nothing the matter: {least} {most}");
                } else {
                    n[if least < 2.2 { 0 } else if most > 5.0 { 1 } else { 2 }] += 1;
                }
                st.dismiss(id);
                st.dismiss(who);
            }
            assert!(st.soc.reads(id, who, None).iter().any(|s| s.0 == Sign::Cross && s.1 > 0.3), "{:?}", st.soc.reads(id, who, None));
            gap.push(n);
        }
        eprintln!("went up to them, went off, neither: afraid of them {:?}, fond of them {:?}", gap[0], gap[1]);
        assert!(gap[0][1] >= 10 && gap[0][0] <= 3, "it stands there: {gap:?}");
        assert!(gap[1][0] >= 5 && gap[1][0] > 2 * gap[0][0] && gap[1][1] * 2 < gap[0][1], "it does not go near them: {gap:?}");
    }

    /// Somebody has not eaten, and there is something in the house. It is brought to them, and they are the better for it, and it is one fewer in the
    /// larder; and they remember who it was.
    #[test]
    fn somebody_has_not_eaten() {
        let mut st = stage();
        let who = born(&mut st, 25.0..50.0);
        let id = one(&mut st.soc, Class::Nandroid);
        st.soc.give_android(id, who);
        of_such_a_mind(&mut st, id, |t| (t.empathy, t.bond, t.consc) = (0.95, 0.9, 0.9));
        let now = st.soc.clock.t;
        {
            let t = st.soc.p_mut(id).tie_mut(who, now);
            (t.known, t.like) = (0.8, 0.7);
        }
        let bread = goods(props::p::BREAD);
        // (now and then it only says that they ought to eat, and once in a while it leaves them in peace: so eight noons of it)
        let mut fed = 0;
        for _ in 0..8 {
            let had = st.soc.p(id).bag.count(bread);
            st.soc.p_mut(id).bag.give(bread, 2 - had as u16);
            st.soc.p_mut(who).need.food = 0.05;
            stand(&mut st, id, AT, AT + Vec3::Z);
            stand(&mut st, who, AT + Vec3::Z * 4.0, AT);
            st.get_mut(id).expect("there").eyes = Default::default();
            let ate = until(&mut st, 40.0, |st| st.soc.p(who).need.food > 0.15);
            assert_eq!(st.soc.p(id).bag.count(bread), 2 - ate as u32, "food {}", st.soc.p(who).need.food);
            fed += ate as i32;
            st.dismiss(id);
            st.dismiss(who);
        }
        eprintln!("somebody had not eaten, eight times over, and was brought something {fed} times");
        assert!(fed >= 3, "brought something {fed} times of eight");
        assert!(st.soc.p(who).memory.iter().any(|m| m.act == Deed::Kind && m.by == id));
        assert!(st.soc.p(who).tie(id).is_some_and(|t| t.like > 0.0));
        // and nobody brings anything to somebody who has
        let mut st = stage();
        let who = born(&mut st, 25.0..50.0);
        let id = one(&mut st.soc, Class::Nandroid);
        st.soc.give_android(id, who);
        st.soc.p_mut(id).bag.give(bread, 2);
        assert!(!st.soc.reads(id, who, None).iter().any(|s| s.0 == Sign::Empty));
    }

    /// The same with nobody looking: somebody at home has not eaten, there is bread in the house, and there is somebody in the kitchen who can count
    /// plates. And whoever can read a face is not standing there when a cruel man comes home.
    #[test]
    fn out_of_sight_it_minds_them_as_well() {
        let mut s = world(5);
        let c = s.clock;
        let id = one(&mut s, Class::Nandroid);
        let who = (20..9000).find(|i| { let p = s.p(*i); p.alive() && !p.made() && p.adult(&c) && p.town == s.p(id).town && p.home.is_some() && p.role != Role::Stock }).expect("somebody at home");
        s.give_android(id, who);
        {
            let home = s.p(who).home;
            let q = s.p_mut(id);
            q.home = home;
            q.pheno();
            let t = &mut std::sync::Arc::make_mut(q.pheno.as_mut().expect("a nature")).temper;
            (t.empathy, t.bond, t.consc) = (0.95, 0.9, 0.9);
            if let Some(d) = q.droid.as_deref_mut() {
                (d.on, d.boot, d.charge) = (true, 0.0, 1.0);
            }
        }
        let l = s.p(who).home.map(|h| (h.town, h.lot)).expect("a home");
        let bread = goods(props::p::BREAD);
        // (and nothing else in the larder)
        let f = s.lots.get_mut(&l).expect("a house");
        f.stock.slots.iter_mut().for_each(|q| *q = None);
        f.stock.give(bread, 6);
        let now = s.clock.t;
        s.p_mut(id).tie_mut(who, now).known = 0.8;
        let had = s.lots[&l].stock.count(bread);
        let mut brought = 0;
        for _ in 0..12 {
            s.clock.t += DAY;
            s.p_mut(who).need.food = 0.05;
            s.minds_its_people(id);
            brought += (s.p(who).need.food > 0.15) as u32;
        }
        assert!(brought >= 4 && s.lots[&l].stock.count(bread) < had, "{brought} of 12 evenings, {} of {had} left", s.lots[&l].stock.count(bread));
        assert!(s.p(who).memory.iter().any(|m| m.act == Deed::Kind && m.by == id));
        // ---- and the other thing
        assert_eq!(s.keeps_clear(id, who), 0.0, "nobody is cross");
        s.p_mut(who).mood.anger = 0.95;
        let knows = s.keeps_clear(id, who);
        let (place, now) = (s.p(id).town, s.clock.t);
        for k in 0..4 {
            s.p_mut(id).remember(Memory { when: now - k as f64 * DAY, act: Deed::Hit, by: who, to: id, place, feel: -0.6, sure: 1.0, from: 0, note: String::new() });
        }
        assert!(s.keeps_clear(id, who) > knows + 0.1, "it has learnt nothing by it: {knows} {}", s.keeps_clear(id, who));
    }

    /// Somebody small is hiding. It goes down on its knees, and says that it has seen nobody; and they are less afraid.
    #[test]
    fn two_feet_under_a_curtain() {
        let mut st = stage();
        let kid = born(&mut st, 5.0..9.0);
        let id = one(&mut st.soc, Class::Nandroid);
        of_such_a_mind(&mut st, id, |t| (t.empathy, t.bond) = (0.95, 0.9));
        stand(&mut st, id, AT, AT + Vec3::Z);
        stand(&mut st, kid, AT + Vec3::Z * 4.0, AT);
        {
            let a = st.get_mut(kid).expect("there");
            a.plan = [Step::Stay(Stay::Hide)].into();
            a.feel("fear", 0.9);
        }
        // (sometimes it only says something, from where it stands: `moved_to`. So half a dozen times of it)
        let (mut knelt, mut all) = (0, vec![]);
        for _ in 0..6 {
            let mut said = None;
            knelt += until(&mut st, 40.0, |st| {
                let a = st.get(id).expect("there");
                said = said.take().or_else(|| a.say.as_ref().map(|l| l.text.clone()));
                a.stance == Stance::Kneel && said.is_some()
            }) as u32;
            all.extend(said);
            st.dismiss(id);
            stand(&mut st, id, AT, AT + Vec3::Z);
            st.get_mut(id).expect("there").eyes = Default::default();
            let a = st.get_mut(kid).expect("there");
            a.plan = [Step::Stay(Stay::Hide)].into();
            a.feel("fear", 0.9);
        }
        eprintln!("down on its knees {knelt} times of 6: {all:?}");
        assert!(knelt >= 2 && all.len() >= 4, "nobody has noticed: {knelt} {all:?}");
        assert!(st.soc.p(kid).tie(id).is_some_and(|t| t.trust > 0.0));
    }

    /// Somebody has jumped at the sight of it. It knows that, and whoever has it in them says that it is only them, and gives them the pavement.
    #[test]
    fn it_knows_that_somebody_has_jumped() {
        let mut st = stage();
        at_hour(&mut st, 23.0);
        let c = st.soc.clock;
        let who = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.culture == crate::civ::style::HEARTH && !p.role.law() && p.children.is_empty() && p.body.conscious() }).expect("somebody from the hills");
        of_such_a_mind(&mut st, who, |t| (t.neuro, t.open) = (0.95, 0.1));
        let id = one(&mut st.soc, Class::Nandroid);
        of_such_a_mind(&mut st, id, |t| (t.empathy, t.agree, t.aggro) = (0.95, 0.95, 0.0));
        let mut said = 0;
        for _ in 0..4 {
            stand(&mut st, id, AT, AT + Vec3::Z * 4.0);
            stand(&mut st, who, AT + Vec3::Z * 3.8, AT);
            st.get_mut(who).expect("there").eyes = Default::default();
            said += until(&mut st, 6.0, |st| st.get(id).is_some_and(|a| a.say.as_ref().is_some_and(|l| l.to == who && ONLY_ME[2].iter().any(|w| l.text.contains(&w[..6]))))) as i32;
            st.dismiss(who);
            st.dismiss(id);
        }
        assert!(said >= 1, "it has not noticed");
    }

    /// Every one of them can say every one of those things, whatever is left of its voice.
    #[test]
    fn there_is_a_word_for_all_of_it() {
        for s in WORDS.iter() {
            for v in s {
                assert!(!v.is_empty() && v.iter().all(|l| l.len() < 130 && l.ends_with(['.', '?', '!'])));
            }
        }
        assert!(FLINCHED.iter().chain(&ONLY_ME).all(|v| !v.is_empty()));
    }
}
