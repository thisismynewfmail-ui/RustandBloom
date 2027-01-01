//! Whoever was born, and something has hold of them that is stronger than they are: a field of light over a stand (`stand`), a frame, a
//! cradle, a wall in a nest.
//!
//! What has them says where they are, how it holds them and how that is to bear ([`Seat`]). Everything else is theirs. They know where
//! they are and who did it as anybody does who is held (`aware`): what they have on their wrists is one sign among others. What they do
//! about it ([`Way`]) is chosen anew every few seconds out of who they are, how much hope there is, how much it hurts, who stands there
//! and what they are to them; nothing is in a fixed order, and nobody does what the one beside them does. It is seen (`anim/fasten.rs`:
//! they wrench at it, hang there, try to look behind them), it is heard, and it is remembered.
//!
//! On the stage that is [`Stage::held_fast`]. Off it, the diary has them down as captives, and the hours go by.
//!
//! **Grown people only.** Whatever puts somebody into such a thing asks [`Society::may_be_held`] first, and somebody who is made younger
//! than that in the middle of it is out of it at once.

use super::aware::Plight;
use super::live::*;
use super::med::Part;
use super::mind::{Errand, Goal};
use super::person::{Id, *};
use super::society::Society;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::anim::fasten::Fastened;
use crate::anim::Stance;
use crate::rng::Rng;
use crate::time::HOUR;
use bloom_mill::body::Ask;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What has hold of somebody. It is written down with them; where it is and how it is set, with the thing itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum By {
    /// a display stand: the number of the piece of furniture
    Stand(u32),
    /// something in a nest: which place, and who it is (where they are in it, the nest knows: `life/nest/held.rs`)
    Nest(u16, u32),
}
impl By {
    /// Does it keep everything as it was: neither hungry, nor thirsty, nor tired?
    pub fn stills(self) -> bool {
        matches!(self, By::Stand(_))
    }
}

/// Which part of it is the worst.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Ache { #[default] None, /** arms held up for too long */ Arms, /** it is round the bone */ Tight, /** it does not stop going round */ Giddy, /** all their blood is in their head, or their feet */ Lean, /** it is a long way down */ High, /** what is done to them there */ Work }

/// Where somebody is who is held, and how it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Seat {
    /// where their soles are, or would be, and which way they face
    pub at: Vec3,
    pub yaw: f32,
    pub how: Fastened,
    /// how they are, if they do not stand or hang in it: on their back in a cell, say
    pub stance: Stance,
    /// 0 as in a warm bath .. 1 nobody could bear it for long; and what of it is the worst
    pub strain: f32,
    pub ache: Ache,
    /// nothing they say gets out
    pub hushed: bool,
    /// how much of what they try the thing swallows, 0 .. 1
    pub damps: f32,
}

/// What somebody does about it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Way {
    /// it has only just happened
    #[default]
    Dazed,
    /// looks how it is made, and where the door is
    Look,
    Wrench,
    Plead,
    /// for anybody who might hear
    Shout,
    /// talks it over with whoever did it
    Reason,
    Rage,
    /// hangs there
    Limp,
    Weep,
    Pray,
    /// something to hold on to: numbers, what is on the shelf
    Count,
    /// tells somebody they like to stay away from it, and to fetch somebody
    Warn,
    Sing,
    /// it is easier if one does not fight it
    Rest,
    /// it was a friend who did it, and they can take a joke
    Jest,
    /// shuts their eyes, and is somewhere else
    Shut,
}
impl Way {
    pub const ALL: [Way; 16] = [Way::Dazed, Way::Look, Way::Wrench, Way::Plead, Way::Shout, Way::Reason, Way::Rage, Way::Limp, Way::Weep, Way::Pray, Way::Count, Way::Warn, Way::Sing, Way::Rest, Way::Jest, Way::Shut];
    /// How much they fight it meanwhile, how long that goes on, how likely it is that they say something as they begin, how loud, and
    /// what is seen of it.
    fn manner(self) -> (f32, [f32; 2], f32, f32, Option<Ask>) {
        match self {
            Way::Dazed => (0.55, [2.0, 4.0], 1.0, 0.6, Some(Ask::Behind)),
            Way::Look => (0.22, [4.0, 9.0], 0.35, 0.35, Some(Ask::Crane)),
            Way::Wrench => (1.0, [4.0, 9.0], 0.40, 0.8, Some(Ask::Pull(1))),
            Way::Plead => (0.35, [5.0, 9.0], 1.0, 0.6, Some(Ask::Plead)),
            Way::Shout => (0.70, [3.0, 5.0], 1.0, 1.0, Some(Ask::Warn)),
            Way::Reason => (0.15, [6.0, 11.0], 1.0, 0.5, Some(Ask::Bargain)),
            Way::Rage => (0.95, [3.5, 7.0], 1.0, 0.95, Some(Ask::No)),
            Way::Limp => (0.04, [9.0, 22.0], 0.25, 0.3, Some(Ask::GiveUp)),
            Way::Weep => (0.12, [7.0, 15.0], 0.40, 0.4, Some(Ask::Slack)),
            Way::Pray => (0.06, [8.0, 18.0], 0.75, 0.25, Some(Ask::Hush)),
            Way::Count => (0.10, [8.0, 16.0], 0.80, 0.25, Some(Ask::Count)),
            Way::Warn => (0.45, [3.0, 6.0], 1.0, 0.8, Some(Ask::No)),
            Way::Sing => (0.08, [8.0, 14.0], 0.90, 0.35, Some(Ask::Sing)),
            Way::Rest => (0.03, [10.0, 24.0], 0.30, 0.35, None),
            Way::Jest => (0.10, [6.0, 12.0], 0.90, 0.5, Some(Ask::Nod)),
            Way::Shut => (0.02, [8.0, 20.0], 0.10, 0.2, Some(Ask::Hush)),
        }
    }
    /// And what that is on somebody who is held by nothing but bars, or by a cord at her neck, and stands on her own feet.
    fn on_foot(self) -> Act {
        match self {
            Way::Dazed => Act::HoldHead, Way::Look => Act::LookAround, Way::Wrench => Act::Struggle, Way::Plead => Act::Beg, Way::Shout => Act::CallHelp, Way::Reason => Act::Explain, Way::Rage => Act::Stomp, Way::Limp => Act::Droop,
            Way::Weep => Act::Cry, Way::Pray => Act::Pray, Way::Count => Act::Fidget, Way::Warn => Act::WaveOff, Way::Sing => Act::None, Way::Rest => Act::CrossArms, Way::Jest => Act::Shrug, Way::Shut => Act::HugSelf,
        }
    }
}

/// What is said by somebody who is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Say {
    /// what goes with what they are about
    Way(Way),
    /// what hurts most
    Ache(Ache),
    /// somebody has made it easier, or harder
    Better,
    Worse,
    /// whoever they look for has just come round into view again
    Round,
}

/// How it is with somebody who is held, while they are in sight.
#[derive(Clone, Debug, Default)]
pub struct Fast {
    pub seat: Option<Seat>,
    pub way: Way,
    /// seconds of it left
    pub left: f32,
    /// until they have something to say again
    pub mute: f32,
    /// did they see whoever did it a moment ago? One comes round, and one goes
    pub sees: bool,
}

impl Society {
    /// Somebody who may be put into such a thing at all: grown, and alive, and born. Everybody who has a hand in it asks here.
    pub fn may_be_held(&self, id: Id) -> Result<(), String> {
        let p = self.p(id);
        if id <= PLAYER { return Err("Not oneself.".into()) }
        if !p.adult(&self.clock) { return Err("No. Not a child.".into()) }
        if !p.alive() { return Err("There is nobody in there any more.".into()) }
        if p.made() { return Err("It looks for a pulse, and lets go again. It is not made for those who were made.".into()) }
        if p.fast.is_some() { return Err("Something has hold of them already.".into()) }
        Ok(())
    }
    /// Where whatever has hold of somebody has them: their soles, and which way they face. Nothing, if there is no such thing any more.
    pub fn held_at(&self, by: By) -> Option<([f32; 3], f32)> {
        match by {
            By::Stand(prop) => self.stands.iter().find(|s| s.prop == prop && s.who != 0).map(|s| s.has_them_at()),
            By::Nest(nest, id) => self.nest_seat(nest, id, 0.0).map(|s| (s.at.to_array(), s.yaw)),
        }
    }
    /// The diary of somebody who is held: they are there, and that is all.
    pub(super) fn stays_fast(&mut self, id: Id) -> bool {
        let Some(by) = self.p(id).fast else { return false };
        let Some((at, yaw)) = self.held_at(by) else {
            // (whatever that was is gone, and nobody was looking)
            self.p_mut(id).fast = None;
            return false;
        };
        let now = self.clock.t;
        let until = now + self.rng.range(50.0, 90.0) as f64;
        let p = self.p_mut(id);
        (p.at, p.yaw) = (at, yaw);
        let q = p.plight.get_or_insert_with(|| Box::new(Plight { since: now, at, ..Default::default() }));
        (q.taken, q.sure, q.hope) = (true, q.sure.max(0.9), (q.hope - 0.012).max(0.0));
        self.set(id, Errand { goal: Goal::Captive, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until, from: at, to: at, why: "it does not let go".into(), task: 0, haste: false });
        true
    }
    /// It has let go of them, wherever they are now. (Whoever is in sight sees to the rest on the stage.)
    pub(super) fn loosens(&mut self, id: Id) {
        self.p_mut(id).fast = None;
        self.stands.iter_mut().filter(|s| s.who == id).for_each(|s| s.lets_go());
    }
}

impl Stage {
    /// Where somebody is who is held, and how that is just now.
    fn seat_of(&self, id: Id, by: By) -> Option<Seat> {
        match by {
            By::Stand(prop) => self.soc.stands.iter().find(|s| s.prop == prop && s.who == id).map(|s| s.seat(self.time)),
            By::Nest(nest, _) => self.soc.nest_seat(nest, id, 0.0),
        }
    }

    /// Somebody who is held comes into sight: there, and nowhere else.
    pub(super) fn as_it_has_them(&mut self, id: Id) {
        let Some(by) = self.soc.p(id).fast else { return };
        let Some(seat) = self.seat_of(id, by) else { self.soc.loosens(id); return };
        let mut a = self.body_of(id, seat.at);
        (a.pos, a.yaw, a.stance, a.bound) = (seat.at, seat.yaw, seat.stance, Bound::Fast);
        // (they have been there for a while, and are past the first of it)
        a.fast = Some(Box::new(Fast { way: Way::Look, left: 1.0 + a.rng.f32() * 6.0, mute: 2.0 + a.rng.f32() * 8.0, seat: Some(seat), sees: false }));
        (a.scene.free, a.scene.due) = (false, 0.0);
        if self.soc.errands[id as usize].is_none() { self.soc.stays_fast(id); }
        self.enter(a);
    }

    /// Something takes hold of somebody who stands on the stage. (Whether it may, and what everybody makes of it, has been seen to.)
    pub(super) fn takes_hold_of(&mut self, id: Id, by: By, who: Id) {
        self.unbind(id, who);
        self.wrest(id);
        self.soc.p_mut(id).fast = Some(by);
        self.taken(id, who);
        self.soc.drop_errand(id);
        self.soc.stays_fast(id);
        let Some(a) = self.get_mut(id) else { return };
        a.ride = None;
        (a.anchored, a.seat, a.chat, a.react, a.act, a.tgt, a.drawn, a.hold, a.leap, a.knee) = (false, 0.0, None, React::None, Act::None, None, false, [0; 2], None, 0.0);
        a.plan.clear();
        a.halt();
        a.vel = Vec3::ZERO;
        a.bound = Bound::Fast;
        a.fast = Some(Box::new(Fast { left: 2.4, ..Default::default() }));
        (a.scene.free, a.scene.due) = (false, 0.0);
        a.feel("surprise", 1.0);
        for part in [Part::HandL, Part::HandR, Part::FootL, Part::FootR] { a.felt.push(Felt { part, by: who, force: 0.5, t: 0.0, kind: Feel::Grab }) }
    }

    /// It lets go of them. They come down on whatever is under them, and what they make of it then is up to them.
    pub(super) fn comes_down(&mut self, id: Id) {
        self.soc.loosens(id);
        self.soc.p_mut(id).plight = None;
        let Some(i) = self.at.get(&id).copied() else {
            self.soc.drop_errand(id);
            if self.soc.p(id).alive() && !self.soc.live.contains(&id) { self.soc.next(id) }
            return;
        };
        let Some(mut a) = self.live[i].take() else { return };
        a.fast = None;
        a.bound = Bound::Free;
        (a.stance, a.act, a.tgt, a.anchored) = (Stance::Stand, Act::None, None, false);
        a.ploy = super::aware::Ploy::None;
        (a.scene.due, a.scene.free) = (0.0, true);
        a.touch.ground = false;
        a.was = a.pos;
        // (their arms have forgotten what they are for)
        a.dizzy = a.dizzy.max(1.2);
        self.soc.drop_errand(id);
        if self.soc.p(id).alive() {
            self.soc.next(id);
            self.script(&mut a, false);
        }
        self.live[i] = Some(a);
    }

    /// One step for somebody who is held: they are where that has them, and make of it what they make of it. False, if nothing has.
    pub(super) fn held_fast(&mut self, a: &mut Live, dt: f32) -> bool {
        let by = self.soc.p(a.id).fast;
        // (somebody has seen to it that nothing has them any more, while nobody stood by)
        if by.is_none() && a.fast.is_none() { return false }
        let Some((by, seat)) = by.and_then(|by| Some((by, self.seat_of(a.id, by)?))) else {
            // (it is not there any more, whatever it was)
            self.soc.loosens(a.id);
            (a.fast, a.bound, a.stance) = (None, Bound::Free, Stance::Stand);
            self.soc.p_mut(a.id).plight = None;
            return false;
        };
        a.vel = (seat.at - a.pos) / dt.max(1e-3);
        a.vel = a.vel.clamp_length_max(6.0);
        (a.pos, a.was, a.yaw, a.stance, a.bound) = (seat.at, seat.at, seat.yaw, seat.stance, Bound::Fast);
        a.plan.clear();
        a.halt();
        // there is no running from anything, nor after it
        if !matches!(a.react, React::None | React::Held { .. } | React::Startle { .. } | React::Gawk { .. }) { a.react = React::None }
        a.knee = 0.0;
        if self.reeling(a, dt).is_none() {
            let was = (a.yaw, a.stance);
            if !a.react.is_none() { let _ = self.respond(a, dt); } else if a.chat.is_some() { self.converse(a, dt); }
            (a.yaw, a.stance) = was;
        }
        a.act = Act::None;
        let mut f = a.fast.take().unwrap_or_default();
        self.bears_it(a, &mut f, &seat, dt);
        // (whatever has her hands has them, and she can do with the rest of herself what she likes; and whoever's hands are her own is seen to do something)
        if seat.stance != Stance::Held && a.chat.is_none() && !a.busy_with_you { a.act = self.soc.nest_act(a.id).unwrap_or(if seat.damps > 0.8 { Act::None } else { f.way.on_foot() }); }
        f.seat = Some(seat);
        a.fast = Some(f);
        self.live_through(a, dt);
        if self.soc.errands[a.id as usize].as_ref().is_none_or(|e| self.soc.clock.t >= e.until) { self.soc.drop_errand(a.id); self.soc.stays_fast(a.id); }
        true
    }

    /// What it is like, and what they do about it.
    fn bears_it(&mut self, a: &mut Live, f: &mut Fast, s: &Seat, dt: f32) {
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        // ---- how it is to bear
        let much = (s.strain * (1.0 + 0.25 * t.neuro)).clamp(0.0, 1.0);
        a.feel("pain", (much - 0.35).max(0.0) * 0.30 * dt);
        a.feel("fear", 0.05 * dt * (1.0 + 0.4 * t.neuro).max(0.2));
        if s.ache == Ache::Giddy { a.dizzy = a.dizzy.max(5.0 * much) }
        self.soc.p_mut(a.id).need.comfort = (self.soc.p(a.id).need.comfort + (0.62 - much - self.soc.p(a.id).need.comfort) * (dt * 0.04).min(1.0)).clamp(0.0, 1.0);
        // ---- whoever did it goes by, and is gone, and is there again: one turns, and they stand still
        let by = self.soc.p(a.id).plight.as_deref().map_or(0, |q| q.by);
        let sees = by != 0 && a.seen.iter().any(|q| q.id == by && q.sure > 0.5 && q.t < 0.5);
        let round = sees && !f.sees && f.way != Way::Dazed;
        f.sees = sees;
        f.mute = (f.mute - dt).max(0.0);
        if round && f.mute <= 0.0 && a.say.is_none() && a.chat.is_none() && a.rng.chance(0.30) {
            self.lets_out(a, f, s, by, Say::Round, 0.5);
        }
        f.left -= dt;
        if f.left > 0.0 { return }
        // ---- and now?
        let ways = self.ways_for(a, s, by);
        f.way = Way::ALL[a.rng.weighted(&ways)];
        let (_, [least, most], says, loud, _) = f.way.manner();
        f.left = a.rng.range(least, most) * (1.25 - 0.5 * (a.heat.fear + a.heat.anger).min(1.0));
        let to = if matches!(f.way, Way::Plead | Way::Reason | Way::Rage | Way::Jest) { by } else if f.way == Way::Warn { self.dear_to(a) } else { 0 };
        if to != 0 {
            let at = if to == PLAYER { self.you.eye } else { self.get(to).map_or(a.gaze, |o| o.eye()) };
            a.focus = Focus { at, who: to, pull: 1.4, until: self.time + f.left.min(4.0) };
        }
        match f.way {
            Way::Wrench | Way::Rage => a.feel("anger", 0.25),
            Way::Weep => a.feel("sadness", 0.5),
            Way::Plead | Way::Shout => a.feel("fear", 0.25),
            Way::Limp | Way::Shut => a.feel("sadness", 0.2),
            Way::Rest | Way::Jest => a.heat.fade_one("fear", 0.6),
            _ => {}
        }
        // (what they try counts, and so does that it does not help)
        if matches!(f.way, Way::Wrench | Way::Shout | Way::Plead) {
            if let Some(q) = self.soc.p_mut(a.id).plight.as_deref_mut() {
                q.fails = q.fails.saturating_add(1);
                q.hope = (q.hope - 0.012).max(0.0);
            }
        }
        if f.way == Way::Shout && !s.hushed { self.noises.push(Noise { at: a.pos + Vec3::Y, loud: 26.0, by: a.id, dire: true, plea: Plea::Help }) }
        if f.mute <= 0.0 && a.say.is_none() && a.chat.is_none() && a.rng.chance(says) {
            // (what hurts most comes out first)
            let ache = s.ache != Ache::None && much > 0.45 && !matches!(f.way, Way::Shut | Way::Jest | Way::Warn) && a.rng.chance(0.2 + 0.5 * much);
            self.lets_out(a, f, s, to, if ache { Say::Ache(s.ache) } else { Say::Way(f.way) }, loud);
        }
    }
    /// They say it; and if nothing they say gets out, one only sees that they do.
    fn lets_out(&mut self, a: &mut Live, f: &mut Fast, s: &Seat, to: Id, what: Say, loud: f32) {
        f.mute = a.rng.range(5.0, 14.0);
        if s.hushed {
            a.say = Some(Line { text: String::new(), to, t: 0.0, secs: 2.2, loud });
        } else {
            self.utter_at(a, to, &Topic::Fast(what), loud);
        }
    }
    /// Somebody they are fond of who is near enough to be spoken to, and does not hang there as well.
    fn dear_to(&self, a: &Live) -> Id {
        let q = self.soc.p(a.id);
        self.near(a.pos, 9.0).filter(|o| o.id != a.id && matches!(o.kind, Being::Person | Being::You) && !o.down).filter(|o| self.soc.p(o.id).fast.is_none() && q.tie(o.id).is_some_and(|t| t.like > 0.3)).map(|o| o.id).next().unwrap_or(0)
    }

    /// How much there is to be said for each of the things one can do, for this one, just now.
    fn ways_for(&self, a: &Live, s: &Seat, by: Id) -> [f32; 16] {
        let q = self.soc.p(a.id);
        let n = q.nature();
        let t = &n.temper;
        let now = self.soc.clock.t;
        let (hope, hours) = q.plight.as_deref().map_or((0.8, 0.0), |p| (p.hope, ((now - p.since) / HOUR) as f32));
        let near = |id: Id, r: f32| id != 0 && self.near(a.pos, r).any(|o| o.id == id);
        let there = near(by, 7.0);
        let tie = q.tie(by).copied();
        // (a friend who has a sense of humour, and has not left one there for hours)
        let fond = tie.map_or(0.0, |t| (t.like * 0.7 + t.trust * 0.6).max(0.0)) * (1.0 - hours / 2.0).clamp(0.0, 1.0) * (1.0 - s.strain);
        let dear = self.dear_to(a);
        let others = self.near(a.pos, 16.0).filter(|o| o.id != a.id && o.id != by && matches!(o.kind, Being::Person)).count() as f32;
        let (fear, anger) = ((q.mood.fear + a.heat.fear).min(1.0), (q.mood.anger + a.heat.anger).min(1.0));
        let tag = |w: &str| q.has_tag(w) as u8 as f32;
        let lost = 1.0 - hope;
        let mut v = [0.0f32; 16];
        let mut put = |w: Way, x: f32| v[w as usize] = x.max(0.0);
        put(Way::Look, 0.7 + 0.35 * t.open + 0.3 * t.self_control);
        put(Way::Wrench, (0.55 + 0.5 * t.aggro + 0.5 * tag("brave") + 0.7 * anger + 0.5 * fear) * (0.15 + hope) * (0.6 + 0.7 * s.strain) * (1.0 - 0.7 * s.damps));
        put(Way::Plead, there as u8 as f32 * (0.35 + 0.7 * fear + 0.3 * t.agree - 0.35 * t.aggro) * (0.4 + 0.6 * hope));
        put(Way::Shout, (0.25 + 0.55 * fear + 0.2 * t.extra) * hope * (0.4 + 0.25 * others.min(3.0)) * if s.hushed { 0.25 } else { 1.0 });
        put(Way::Reason, there as u8 as f32 * (0.30 + 0.4 * t.consc + 0.4 * t.self_control + 0.3 * tag("clever")) * (1.0 - 0.5 * fear));
        put(Way::Rage, there as u8 as f32 * (0.10 + 0.9 * anger + 0.4 * t.aggro));
        put(Way::Limp, 0.12 + 1.3 * lost + (hours / 14.0).min(0.9));
        put(Way::Weep, 0.10 + 0.8 * q.mood.sadness + 0.4 * lost + 0.25 * t.neuro);
        put(Way::Pray, 0.10 + 0.7 * tag("devout") + 0.4 * tag("pious") + 0.2 * lost);
        put(Way::Count, 0.15 + 0.35 * t.self_control + 0.25 * t.consc);
        put(Way::Warn, if dear != 0 { 1.1 + 0.4 * t.empathy } else { 0.0 });
        put(Way::Sing, 0.06 + 0.5 * tag("musical") + 0.15 * t.open);
        put(Way::Rest, (0.30 + 0.25 * hours.min(2.0) + 0.3 * t.self_control) * (0.7 - s.strain).max(0.0) * 1.3);
        put(Way::Jest, if there { 2.6 * fond * (0.7 + 0.35 * t.extra + 0.3 * tag("funny")) } else { 0.0 });
        put(Way::Shut, 0.15 - 0.25 * t.extra + 0.6 * lost + 0.4 * s.strain);
        // (nobody does the same thing twice running, if there is anything else they could do)
        if let Some(f) = &a.fast { v[f.way as usize] *= 0.35 }
        v
    }

    /// What of all that the picture is told.
    pub fn as_fastened(&self, a: &Live) -> Option<Fastened> {
        let f = a.fast.as_deref()?;
        let s = f.seat.as_ref()?;
        if s.stance != Stance::Held { return None }
        let (fight, _, _, _, asks) = f.way.manner();
        let hot = (a.heat.fear * 0.35 + a.heat.anger * 0.35 + a.heat.pain * 0.3).min(0.5);
        Some(Fastened { fight: ((fight + hot * (fight > 0.05) as u8 as f32) * (1.0 - 0.85 * s.damps)).clamp(0.02, 1.0), asks: if a.chat.is_some() || a.busy_with_you { Some(Ask::Talk) } else { asks }, ..s.how })
    }

    /// Somebody has done something to what has hold of them: it is easier to bear than it was, or harder. They notice, and look who that was.
    pub(super) fn feels_the_change(&mut self, id: Id, by: Id, was: f32, is: f32) {
        let now = self.soc.clock.t;
        let more = is - was;
        let (eye, time) = (self.you.eye, self.time);
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        for part in [Part::HandL, Part::HandR] { a.felt.push(Felt { part, by, force: 0.35, t: 0.0, kind: Feel::Grab }) }
        a.feel("surprise", 0.25);
        if by == PLAYER { a.focus = Focus { at: eye, who: PLAYER, pull: 1.5, until: time + 2.2 } }
        if more.abs() > 0.08 {
            let t = self.soc.p_mut(id).tie_mut(by, now);
            if more > 0.0 {
                (t.like, t.fear) = ((t.like - 0.10 * more).max(-1.0), (t.fear + 0.18 * more).min(1.0));
                a.feel("fear", 0.4 * more);
            } else {
                // (nobody is thanked for much for that)
                t.like = (t.like - 0.06 * more).min(1.0);
                a.heat.fade_one("pain", 0.4);
            }
            if let Some(mut f) = a.fast.take() {
                if let Some(s) = f.seat.clone() {
                    if f.mute < 7.0 && a.say.is_none() { self.lets_out(&mut a, &mut f, &s, by, if more > 0.0 { Say::Worse } else { Say::Better }, if more > 0.0 { 0.8 } else { 0.5 }) }
                }
                a.fast = Some(f);
            }
        }
        self.live[i] = Some(a);
    }
}

// ------------------------------------------------------------------------------------------ what is said

/// What there is to be said by somebody who is held: only what is so.
pub(super) fn line(s: &Society, a: Id, b: Id, k: Say, r: &mut Rng) -> String {
    let q = s.p(a);
    let Some(by) = q.fast else { return r.pick(&["Let me go.", "Somebody. Please."]).to_string() };
    let v = match by {
        By::Stand(prop) => { let Some(st) = s.stands.iter().find(|x| x.prop == prop) else { return String::new() }; on_a_stand(s, st, a, b, k) }
        By::Nest(nest, _) => { let Some(n) = s.nest(nest) else { return String::new() }; super::nest::words::said(s, n, a, b, k) }
    };
    if v.is_empty() { "...".into() } else { r.pick(&v).to_string() }
}

fn on_a_stand(s: &Society, st: &super::stand::Standing, a: Id, b: Id, k: Say) -> Vec<&'static str> {
    let set = &st.set;
    let q = s.p(a);
    let n = q.nature();
    let (turns, high) = (set.spin.abs() > 4.0, set.high > 0.8);
    let hours = ((s.clock.t - st.since) / HOUR) as f32;
    let yours = b != 0 && b == st.by;
    let mut v: Vec<&'static str> = vec![];
    match k {
        Say::Way(Way::Dazed) => {
            v.extend(["What. What is this. Where's the floor?", "My feet. I can't find the floor.", "I'm not touching anything. I'm not. I'm not touching anything.", "Who switched that on? Switch it off!", "It's got my hands. It's only light and it's got my hands."]);
            if q.tie(st.by).is_some_and(|t| t.like > 0.4) { v.extend(["You said come and look at it. You said LOOK.", "Is this what it does? You might have told me what it does!"]) }
        }
        Say::Way(Way::Look) => {
            v.extend(["It hums. It comes up through the plate.", "There's nobody holding it. It's just on.", "If I hold still, it holds still.", "Four of them. One each. As if somebody had measured me.", "There's a ring down there with marks on it. It's a dial. It's a DIAL."]);
            if turns { v.extend(["The door. The wall. The window. The door.", "It goes round so that one can be seen from everywhere. That's what it's for."]) }
        }
        Say::Way(Way::Wrench) => {
            v.extend(["Come OFF!", "It gives. A finger's breadth. It gives!", "Nearly. Nearly. No.", "It's only light. One can't be held by LIGHT."]);
            if set.give > 0.10 { v.push("There's room in this one. There's room in this one!") }
            if set.calm > 0.5 { v.push("It's like pulling at treacle. The harder I pull the thicker it gets.") }
        }
        Say::Way(Way::Plead) if yours => v.extend(["Please let me down. I won't say anything. I'll just go.", "You've seen how it works. Now turn it off. Please.", "I've left a pan on. That isn't a joke. I've left a pan on.", "Just my feet. Just let me have my feet on something.", "I'll stand still if you turn it off. I'll stand exactly here. I promise."]),
        Say::Way(Way::Plead) => v.extend(["Please. It's that ring down there, by your foot. Turn it. Please.", "Could you. Would you. It isn't locked, I don't think it's even locked."]),
        Say::Way(Way::Shout) => v.extend(["Help! In here! Somebody!", "HELLO! Is anybody there? It won't let me down!", "Can anybody HEAR me?", "Somebody! I'm in the light! I can't get out of the light!"]),
        Say::Way(Way::Reason) if yours => {
            v.extend(["Say I stay for an hour. And then you turn it off. That's a bargain, isn't it?", "What is it you want? People generally tell one.", "Somebody will come looking. I'd sooner you let me down before they do.", "You can't want this. What does one DO with somebody on a stand?", "Let's both pretend I tripped."]);
            if n.temper.self_control > 0.4 { v.push("I'm going to talk quite calmly, and you're going to put your hand on that dial.") }
        }
        Say::Way(Way::Reason) => v.extend(["Think. What goes on goes off again. Think.", "It has to have a switch. Somebody made it, so it has a switch."]),
        Say::Way(Way::Rage) => {
            v.extend(["When I get down, I'm going to remember every minute of this.", "Look at me when I'm shouting at you!", "I'm not a VASE!", "Put your own arms in it! Go on! See how you like it!"]);
            if turns { v.push("Stand where I can SEE you when I tell you what you are!") }
        }
        Say::Way(Way::Limp) => {
            v.extend(["All right. All right.", "It doesn't get tired. I do.", "I've stopped noticing my hands.", "One could dust me."]);
            if hours > 3.0 { v.extend(["I'm not even hungry. Why am I not hungry?", "It was dinner time hours ago, and nothing in me knows it."]) }
        }
        Say::Way(Way::Weep) => v.extend(["I want to go home.", "I can't even wipe my nose.", "They'll have laid a place for me.", "Don't look. Please don't look."]),
        Say::Way(Way::Pray) => v.extend(["Whoever it is that listens. I'm in the light. I'm up here.", "I'll be better. I'll be so much better. Only my feet on the ground."]),
        Say::Way(Way::Count) => {
            v.extend(["Four hundred and six. Four hundred and seven.", "Eleven planks. Eleven planks. Eleven.", "My name is my name. I had an egg this morning. It's my own coat."]);
            if turns { v.push("That's sixty times round. Sixty-one.") }
        }
        Say::Way(Way::Warn) => v.extend(["Stay back! Don't step on the plate!", "Don't touch me, it'll have you as well! Fetch somebody! GO!", "It's the ring. At the bottom. Turn the ring, don't touch the light!"]),
        Say::Way(Way::Sing) => v.extend(["Hm, hm, hmm. Hm, hm.", "...and the kettle on the hob, and the cat upon the stair..."]),
        Say::Way(Way::Rest) => v.extend(["If one doesn't fight it, it's like lying on water.", "My back hasn't been this straight since I was seventeen.", "It's quite warm. That's the worst of it. It's quite warm."]),
        Say::Way(Way::Jest) => {
            v.extend(["Well? Do I go with the curtains?", "If you dust me, I'm leaving.", "Higher. I want to see what you keep on top of that cupboard.", "Is there a plaque? There ought to be a plaque."]);
            if !set.plate.is_empty() { v.push("I've read my plaque. I have some corrections.") }
        }
        Say::Way(Way::Shut) => v.extend(["I'm not here.", "Not here. In the garden. By the wall, where it's warm."]),
        Say::Ache(Ache::Arms) => v.extend(["My arms. Lower. Please, lower.", "I can't feel my fingers. They're up there somewhere, and I can't feel them.", "It pulls right down into my ribs."]),
        Say::Ache(Ache::Tight) => v.extend(["It's too tight. It's round the bone.", "Looser. A finger's breadth. That's all I ask."]),
        Say::Ache(Ache::Giddy) => v.extend(["Slower. Please. Slower, or I'll be sick.", "Make it stop going ROUND!", "The room's going on when I stop. Is it still going? Am I still going?"]),
        Say::Ache(Ache::Lean) => v.extend(["All my blood's in one end of me.", "Straighten it. Please. It's like falling over and never getting there."]),
        Say::Ache(Ache::High) => v.extend(["That's too high. I don't like high. I've never liked high.", "If that goes off now, I'll break both legs."]),
        Say::Ache(_) => v.extend(["It hurts.", "It hurts. It hurts, do you hear?"]),
        Say::Better => v.extend(["Oh. Oh, that's better.", "Thank you. That. Yes. And now the rest of it.", "There. That was all. Was that so hard?"]),
        Say::Worse => v.extend(["What did you do? Put it back. Put it BACK!", "No. No, the other way. The OTHER way!", "You're doing that on purpose."]),
        Say::Round => {
            v.extend(["There you are again.", "Still there? Good. No. Not good."]);
            if turns { v.extend(["There you are. And there you go.", "Don't go away while I'm facing the wall."]) }
        }
    }
    if high && matches!(k, Say::Way(Way::Look | Way::Dazed)) { v.push("Don't look down. Why does one always look down.") }
    v
}

/// What a language model is told about it: only what whoever hangs there knows.
pub fn straits(s: &Society, id: Id) -> Option<String> {
    match s.p(id).fast? {
        By::Stand(prop) => {
            let st = s.stands.iter().find(|x| x.prop == prop)?;
            let hours = ((s.clock.t - st.since) / HOUR) as f32;
            let who = if st.by == PLAYER { "the person you are talking to put you there".to_string() } else if st.by != 0 { format!("{} put you there", s.p(st.by).given) } else { "you do not know who put you there".into() };
            let (strain, ache) = st.set.strain();
            let how = match ache { _ if strain < 0.3 => "It does not hurt.", Ache::Arms => "Your arms are held too high and hurt.", Ache::Tight => "The cuffs are too tight.", Ache::Giddy => "It turns too fast and you feel sick.", Ache::Lean => "It holds you leaning over, and the blood runs to one end of you.", Ache::High => "It holds you much too high up.", _ => "It is hard to bear." };
            Some(format!("You are being held in the air over a metal plate by a field of light, by the wrists and the ankles{}. You cannot get down by yourself; there is a dial on the plate that could let you down. {who}, {}. {how} You do not get hungry, thirsty or tired in it, which frightens you.{}", if st.set.spin.abs() > 4.0 { ", and it turns you slowly round and round like something in a shop window" } else { "" }, if hours < 1.0 { "only just now".to_string() } else { format!("some {} hours ago", hours.round() as i32) }, if st.set.hush { " Nothing you say gets out of it." } else { "" }))
        }
        By::Nest(nest, _) => super::nest::words::straits(s, s.nest(nest)?, id),
    }
}
