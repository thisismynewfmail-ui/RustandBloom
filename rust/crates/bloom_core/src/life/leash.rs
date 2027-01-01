//! A collar of cold iron, a chain, and who is at each end of it.
//!
//! The chain only ever does one thing: it is as long as it is. Everything else is two people
//! leaning on it. How hard somebody holds against it depends on their weight, on what they
//! are standing on, and on whether they mean to; how they mean to depends on who they are.
//! (What the links do in the air is drawn, not decided: see `links` in the engine's half.)

use super::item::COLLAR;
use super::live::*;
use super::med::Part;
use super::person::{Id, *};
use super::space;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::anim::Stance;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// All the chain there is, metres; and as short as it can be hauled in.
pub const LONG: f32 = 3.4;
pub const SHORT: f32 = 1.05;

/// How somebody on the end of a chain is taking it, just now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bearing {
    /// what is this?
    #[default]
    Stunned,
    /// does as the chain says, eyes on the ground
    Meek,
    /// goes where they are taken, and not one step before
    Stiff,
    /// heels dug in
    Balk,
    /// both hands on the chain, pulling the other way
    Haul,
    /// begs
    Plead,
    /// waits for a slack chain, and runs
    Bolt,
    /// sits down in the road
    Drop,
    /// takes it for a joke, from somebody they are fond of
    Jest,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Leash {
    pub who: Id,
    /// is the other end in the player's hand?
    pub held: bool,
    /// how much of it is paid out
    pub out: f32,
    /// where the loose end lies, when nobody has it
    pub end: Vec3,
    pub since: f64,
    /// whom they were following before
    #[serde(default)]
    pub before: Id,
    /// how roughly they have been handled of late, 0..1
    #[serde(default)]
    pub rough: f32,
    /// newtons in the chain, and how many they can hold against it
    #[serde(skip)]
    pub pull: f32,
    #[serde(skip)]
    pub hold: f32,
    #[serde(skip)]
    pub bearing: Bearing,
    #[serde(skip)]
    bearing_t: f32,
    #[serde(skip)]
    sore: f32,
}

/// One chain as the screen needs it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tether {
    pub who: Id,
    pub held: bool,
    pub out: f32,
    pub end: Vec3,
    pub pull: f32,
    pub hold: f32,
}

impl Live {
    /// The middle of the neck, for something that goes round it.
    pub fn neck(&self) -> Vec3 {
        if matches!(self.stance, Stance::Lie | Stance::Side | Stance::Down) || self.lay.is_some() {
            return self.pos + Vec3::Y * (self.seat + 0.16);
        }
        let under = match self.stance { Stance::Crouch => 0.10, Stance::Crawl => 0.06, _ => 0.13 } * self.level.neck / 0.13;
        self.eye() - Vec3::Y * self.tall * under
    }
}

impl Stage {
    pub fn leash(&self, who: Id) -> Option<&Leash> {
        self.leashes.iter().find(|l| l.who == who)
    }
    pub fn tethers(&self) -> Vec<Tether> {
        self.leashes.iter().map(|l| Tether { who: l.who, held: l.held, out: l.out, end: l.end, pull: l.pull, hold: l.hold }).collect()
    }
    /// The collar in the player's bag that belongs with somebody, or any that is free (0).
    fn collar_slot(&mut self, who: Id) -> Option<&mut super::item::Stack> {
        self.me().bag.slots.iter_mut().flatten().find(|s| s.id == COLLAR && s.data == who)
    }

    /// Close it round somebody's neck. Grown people only. Says what went wrong, if anything.
    pub fn collar(&mut self, who: Id) -> Result<(), String> {
        let clock = self.soc.clock;
        let given = self.soc.p(who).given.clone();
        if !self.soc.p(who).adult(&clock) {
            return Err("No. Not a child.".into());
        }
        if !self.soc.p(who).alive() || self.leash(who).is_some() || self.get(who).is_none() {
            return Err(String::new());
        }
        let Some(s) = self.collar_slot(0) else { return Err("That one is round somebody's neck already.".into()) };
        s.data = who;
        let now = clock.t;
        let before = self.soc.p(who).follows;
        self.soc.p_mut(who).follows = 0;
        self.unbind_ropes(who);
        self.leashes.push(Leash { who, held: true, out: LONG, end: self.you.hand, since: now, before, rough: 0.0, pull: 0.0, hold: 0.0, bearing: Bearing::Stunned, bearing_t: 1.4, sore: 0.0 });
        self.taken(who, PLAYER);
        let (like, trust) = self.soc.p(who).tie(PLAYER).map_or((0.0, 0.0), |t| (t.like, t.trust));
        let fond = (like + trust * 0.5).clamp(0.0, 1.0);
        let at = self.get(who).map_or(Vec3::ZERO, |a| a.pos);
        self.events.push(Event::Sound { name: "collar", at: at + Vec3::Y * 1.4, loud: 0.9 });
        self.noises.push(Noise { at, loud: 5.0, by: PLAYER, dire: false, plea: Plea::None });
        self.events.push(Event::Strike { who, part: Part::Neck, dir: self.you.look, force: 0.25, how: super::item::How::Blunt, at: Vec3::ZERO });
        if let Some(a) = self.get_mut(who) {
            a.bound = Bound::Led;
            a.chat = None;
            a.react = React::None;
            a.halt();
            a.act = Act::None;
            a.drawn = false;
            a.hold = [0; 2];
            a.scene.due = 0.0;
            a.feel("surprise", 0.9);
            a.feel("fear", 0.55 * (1.0 - fond * 0.8));
            a.feel("anger", 0.35 * (1.0 - fond));
            a.feel("shame", 0.4);
        }
        {
            let t = self.soc.p_mut(who).tie_mut(PLAYER, now);
            t.like = (t.like - 0.45 * (1.0 - fond * 0.6)).max(-1.0);
            t.trust = (t.trust - 0.7 * (1.0 - fond * 0.5)).max(-1.0);
            t.fear = (t.fear + 0.4 * (1.0 - fond)).min(1.0);
        }
        // whoever saw it saw it
        let seen = self.onlookers(&[PLAYER, who]);
        // (whose was it? To whoever was born that is not a question: `whose`)
        if self.soc.p(who).made() { self.soc.made_fast(PLAYER, who, at.into(), &seen) } else { self.soc.wrong(Deed::Seized, PLAYER, who, -0.9, at.into(), &seen); }
        for w in seen {
            if let Some(a) = self.get_mut(w) {
                a.feel("surprise", 0.7);
                a.feel("fear", 0.25);
                a.pressed = 0.0;
            }
        }
        self.soc.p_mut(who).keep_word(now, Voice::Deed, format!("You closed an iron collar round {given}'s neck."));
        Ok(())
    }

    /// Everybody who can see any of these people clearly at this moment.
    pub fn onlookers(&self, of: &[Id]) -> Vec<Id> {
        self.live.iter().flatten().filter(|l| !of.contains(&l.id) && l.seen.iter().any(|q| of.contains(&q.id) && q.sure > 0.5 && q.t < 1.5)).map(|l| l.id).collect()
    }

    /// Take it off again. What they were doing they can go back to; what they think of it,
    /// they keep.
    pub fn uncollar(&mut self, who: Id) -> bool {
        if !self.unleash(who, true) {
            return false;
        }
        let at = self.get(who).map_or(self.you.pos, |a| a.pos);
        self.events.push(Event::Sound { name: "collar", at: at + Vec3::Y * 1.4, loud: 0.7 });
        let now = self.soc.clock.t;
        let given = self.soc.p(who).given.clone();
        self.soc.p_mut(who).keep_word(now, Voice::Deed, format!("You took the collar off {given}."));
        self.with_their_neck_their_own(who);
        true
    }
    /// The player has let go of them, whatever it was that had them: and now? No two people do the same with that.
    pub(super) fn with_their_neck_their_own(&mut self, who: Id) {
        let now = self.soc.clock.t;
        let ph = self.soc.p_mut(who).pheno();
        let t = &ph.temper;
        let q = self.soc.p(who);
        let tie = q.tie(PLAYER).copied().unwrap_or(Tie::new(PLAYER, now));
        let bold = 0.4 * t.aggro - 0.4 * t.neuro + 0.25 * t.self_control + 0.3 * q.has_tag("brave") as u8 as f32 + q.muscle - 0.55 - tie.fear * 0.4;
        let armed = super::fight::best_arm(q, false).is_some() as u8 as f32;
        let v = [
            (0u8, 0.5 + 0.9 * tie.fear + 0.3 * t.neuro),               // run
            (1, (0.9 * bold + 0.35 * armed - 0.25 * t.agree).max(0.0)), // go for them
            (2, 0.55 + 0.6 * bold.max(0.0)),                           // tell them what they are
            (3, 0.35 + 0.35 * t.self_control.max(0.0)),                // walk off without a word
            (4, (tie.like + tie.trust * 0.4 + 0.1).max(0.0) * 2.0),    // let it go, this once
            (5, 0.25 + 0.4 * tie.fear),                                // go down where they stand
        ];
        let Some(i) = self.at.get(&who).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        let k = v[a.rng.weighted(&v.map(|x| x.1.max(0.0)))].0;
        a.feel("surprise", 0.3);
        a.focus = Focus { at: self.you.eye, who: PLAYER, pull: 1.6, until: self.time + 1.6 };
        let from = self.you.pos;
        match k {
            0 => {
                a.feel("fear", 0.4);
                a.react = React::Flee { from, t: 12.0 };
                self.utter_at(&mut a, PLAYER, &Topic::Loosed(0), 0.8);
            }
            1 => {
                a.feel("anger", 0.8);
                a.react = React::Fight { foe: PLAYER, t: 0.01 };
                self.utter_at(&mut a, PLAYER, &Topic::Loosed(1), 1.0);
            }
            2 => {
                a.feel("anger", 0.55);
                a.plan.push_front(Step::Do { act: Act::Point, secs: 2.2, at: Some(self.you.eye) });
                self.utter_at(&mut a, PLAYER, &Topic::Loosed(1), 0.9);
            }
            4 => {
                a.feel("joy", 0.15);
                a.plan.push_front(Step::Do { act: Act::RubNeck, secs: 2.4, at: None });
                self.utter_at(&mut a, PLAYER, &Topic::Loosed(2), 0.5);
            }
            5 => {
                a.feel("sadness", 0.6);
                a.feel("fear", 0.3);
                a.react = React::Cower { t: 5.0 };
            }
            _ => a.plan.push_front(Step::Do { act: Act::RubNeck, secs: 1.8, at: None }),
        }
        a.t = 0.0;
        self.live[i] = Some(a);
    }

    /// Undo the chain itself, and put back what it interrupted. `whole`: and go on with the
    /// errand they were on when it closed.
    pub(super) fn unleash(&mut self, who: Id, whole: bool) -> bool {
        let Some(k) = self.leashes.iter().position(|l| l.who == who) else { return false };
        let l = self.leashes.remove(k);
        if let Some(s) = self.collar_slot(who) {
            s.data = 0;
        }
        let now = self.soc.clock.t;
        self.soc.p_mut(who).follows = l.before;
        if whole {
            self.soc.p_mut(who).plight = None;
        }
        // the hours they lost do not count against what they were doing
        if let Some(e) = &mut self.soc.errands[who as usize] {
            let lost = now - l.since;
            if e.until > l.since {
                e.until += lost;
                e.arrive += if e.arrive > l.since { lost } else { 0.0 };
            }
        }
        if let Some(i) = self.at.get(&who).copied() {
            if let Some(mut a) = self.live[i].take() {
                a.bound = Bound::Free;
                a.ploy = super::aware::Ploy::None;
                a.act = Act::None;
                a.tgt = None;
                if !matches!(a.stance, Stance::Down | Stance::Swim) && !a.anchored {
                    a.stance = Stance::Stand;
                }
                a.scene.due = 0.0;
                if whole && self.soc.p(who).alive() {
                    self.script(&mut a, false);
                    if l.before != 0 {
                        a.react = React::Follow { who: l.before };
                    }
                }
                self.live[i] = Some(a);
            }
        }
        true
    }

    /// Let the end go, or take hold of it again. True when it is in the hand afterwards.
    pub fn grip(&mut self, who: Id) -> Option<bool> {
        let (hand, neck) = (self.you.hand, self.get(who)?.neck());
        let l = self.leashes.iter_mut().find(|l| l.who == who)?;
        if l.held {
            l.held = false;
            l.end = hand;
        } else {
            // within reach of either end of it, or of any of it in between
            let ab = neck - l.end;
            let k = ((hand - l.end).dot(ab) / ab.length_squared().max(0.01)).clamp(0.0, 1.0);
            if (l.end + ab * k - hand).length() > 2.2 {
                return Some(false);
            }
            l.held = true;
            l.out = LONG;
        }
        Some(l.held)
    }

    /// A jerk on the chain.
    pub fn tug(&mut self, who: Id) {
        let hand = self.you.hand;
        let Some(l) = self.leashes.iter_mut().find(|l| l.who == who && l.held) else { return };
        l.rough = (l.rough + 0.22).min(1.0);
        l.sore = 0.6;
        l.out = (l.out - 0.5).max(SHORT);
        let Some(a) = self.get_mut(who) else { return };
        let d = hand - a.neck();
        let dir = Vec3::new(d.x, 0.0, d.z).normalize_or_zero();
        a.vel += dir * 2.6;
        a.feel("fear", 0.2);
        a.feel("anger", 0.18);
        a.feel("pain", 0.25);
        let at = a.pos;
        self.events.push(Event::Strike { who, part: Part::Neck, dir, force: 0.55, how: super::item::How::Blunt, at: Vec3::ZERO });
        self.events.push(Event::Sound { name: "chain_taut", at: at + Vec3::Y * 1.3, loud: 0.8 });
        self.soc.p_mut(who).tie_mut(PLAYER, 0.0).like -= 0.02;
    }

    /// What the chain does to those on it, once a step.
    pub(super) fn pull_chains(&mut self, dt: f32) {
        if self.leashes.is_empty() {
            return;
        }
        // (a hand is never further off than an arm is long, whatever we have been told)
        let chest = self.you.pos + Vec3::Y * self.you.tall * 0.66;
        if self.you.hand.distance_squared(chest) > 9.0 {
            self.you.hand = chest;
        }
        let you = self.you.clone();
        // a dead hand holds nothing
        let gone = !self.soc.p(PLAYER).alive();
        let mut slipped = vec![];
        let mut all = std::mem::take(&mut self.leashes);
        for l in &mut all {
            let Some(i) = self.at.get(&l.who).copied() else {
                slipped.push(l.who);
                continue;
            };
            let Some(mut a) = self.live[i].take() else { continue };
            let muscle = self.soc.p(l.who).muscle;
            let mass = 24.0 + 26.0 * a.tall + 14.0 * self.soc.p(l.who).fat;
            let neck = a.neck();
            if gone && l.held {
                (l.held, l.end) = (false, you.hand);
            }
            if !l.held {
                // the loose end trails after them
                let d = l.end - neck;
                let far = d.length();
                if far > l.out {
                    l.end = neck + d * (l.out / far);
                }
                l.end.y = l.end.y.min(a.pos.y + 0.05).max(a.pos.y - 1.5);
                (l.pull, l.hold) = (12.0, 0.0);
                self.live[i] = Some(a);
                continue;
            }
            let d = you.hand - neck;
            let far = d.length().max(0.01);
            // nobody holds on to somebody who has gone down a well, or been set down in another town
            if far > LONG + 7.0 {
                l.held = false;
                l.end = neck + Vec3::NEG_Y;
                self.live[i] = Some(a);
                continue;
            }
            let to = if you.reel { SHORT } else { LONG };
            l.out += (to - l.out).clamp(-1.7 * dt, 2.6 * dt);
            l.rough = (l.rough - dt * 0.012).max(0.0);
            let dir = d / far;
            let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
            let over = far - l.out;
            // weight, what is underfoot, and whether they mean to stay
            let grip = match a.stance { Stance::Floor | Stance::Down | Stance::Lie => 0.62, Stance::Kneel | Stance::Crawl => 0.55, _ => 0.42 };
            let mean = match l.bearing { Bearing::Meek | Bearing::Jest => 0.10, Bearing::Stunned => 0.35, Bearing::Stiff | Bearing::Plead => 0.30, Bearing::Balk | Bearing::Haul => 1.55, Bearing::Bolt => 1.1, Bearing::Drop => 1.0 };
            l.hold = if a.touch.ground { mass * 9.8 * grip * mean * (0.65 + 0.8 * muscle) } else { 0.0 };
            let was = l.pull;
            if over > 0.0 {
                let opening = (you.vel - a.vel).dot(flat).max(0.0);
                l.pull = (over * 2400.0 + opening * 180.0).min(1100.0);
                if l.pull > l.hold {
                    // they go: a step at a time if they can keep up, on their knees if not
                    let v = (you.vel.dot(flat).max(0.0) + over * 5.0).clamp(0.4, 6.0) * (1.0 - l.hold / l.pull * 0.6);
                    let along = a.vel.dot(flat);
                    if along < v {
                        a.vel += flat * (v - along) * 0.75;
                    }
                    // come to a step, they scramble up it, willing or not
                    if a.touch.ground && a.touch.wall.dot(flat) < -0.3 {
                        if let Some(rise) = self.ledge(a.pos + flat * 0.55, a.tall) {
                            a.vel.y = (2.0 * 22.0 * (rise + 0.18)).sqrt();
                        }
                    }
                    if over > 0.35 {
                        // no chain stretches
                        let step = (dir * (over - 0.35)).clamp_length_max(0.45);
                        let c = (a.pos + step + Vec3::Y * 0.6).floor().as_ivec3();
                        if self.store.get(c.x, c.y, c.z).is_some_and(crate::world::block::passable) {
                            a.pos += Vec3::new(step.x, step.y.max(0.0), step.z);
                        }
                    }
                }
                if was < 60.0 && l.pull > 160.0 {
                    // the slack runs out
                    let force = (0.12 + opening * 0.10 + l.pull * 0.0002).min(0.7);
                    self.events.push(Event::Strike { who: l.who, part: Part::Neck, dir: flat, force, how: super::item::How::Blunt, at: Vec3::ZERO });
                    self.events.push(Event::Sound { name: "chain_taut", at: neck, loud: (0.3 + force).min(1.0) });
                    if opening > 2.4 && !matches!(l.bearing, Bearing::Meek | Bearing::Jest) {
                        l.rough = (l.rough + 0.08).min(1.0);
                        a.feel("pain", 0.2);
                        // off their feet
                        if opening > 3.6 && a.rng.chance(0.5) && a.stance == Stance::Stand {
                            a.stumble = 1.5;
                            self.utter_at(&mut a, PLAYER, &Topic::Pain, 0.9);
                        }
                    }
                }
                if l.pull > 260.0 {
                    l.sore += dt;
                    a.feel("pain", 0.10 * dt);
                    a.feel("fear", 0.06 * dt);
                    let q = self.soc.p_mut(l.who);
                    q.body.wind = (q.body.wind - 0.05 * dt).max(0.15);
                    if l.sore > 9.0 {
                        l.sore = 0.0;
                        q.hurt(Part::Neck, super::item::How::Blunt, 2.4, 0.0, &mut a.rng);
                        a.look_key = self.soc.p(l.who).look_key();
                    }
                }
            } else {
                l.pull = 9.0 * l.out;
                l.sore = (l.sore - dt * 0.5).max(0.0);
            }
            a.stumble = (a.stumble - dt).max(0.0);
            self.live[i] = Some(a);
        }
        self.leashes = all;
        for w in slipped {
            // out of sight, somebody finds a file
            self.unleash(w, true);
            let who = self.soc.p(w).given.clone();
            self.toast(super::tidings::Tone::Warn, format!("{who} has got out of the collar."));
        }
    }

    /// How high the step is that lies there, if a body can get up it.
    fn ledge(&mut self, at: Vec3, tall: f32) -> Option<f32> {
        let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
        let s = self.space.spans(&self.store, x >> 5, z >> 5)?;
        s.at(x, z).iter().filter(|s| s.flags & (space::DEEP | space::HOT) == 0 && s.clear as f32 / 8.0 >= space::stoop(tall)).map(|s| s.height() - at.y).filter(|r| (0.55..1.4).contains(r)).min_by(f32::total_cmp)
    }

    /// What somebody does of their own accord, on the end of it.
    pub(super) fn on_the_chain(&mut self, a: &mut Live, dt: f32) -> Vec3 {
        let Some(k) = self.leashes.iter().position(|l| l.who == a.id) else {
            a.bound = Bound::Free;
            return Vec3::ZERO;
        };
        if a.anchored {
            self.dismount(a);
        }
        let mut l = self.leashes[k].clone();
        l.bearing_t -= dt;
        if l.bearing_t <= 0.0 {
            l.bearing = self.take_it(a, &l);
            l.bearing_t = a.rng.range(4.0, 11.0);
            a.sub = 0.0;
        }
        self.leashes[k].bearing = l.bearing;
        self.leashes[k].bearing_t = l.bearing_t;
        a.sub -= dt;
        a.t += dt;
        a.tgt = None;
        let hand = if l.held { self.you.hand } else { l.end };
        let d = hand - a.neck();
        let flat = Vec3::new(d.x, 0.0, d.z);
        let far = flat.length().max(0.01);
        let taut = l.pull > 120.0 && l.held;
        let mut want = Vec3::ZERO;
        if a.stumble > 0.0 {
            a.stance = if a.stumble > 0.7 { Stance::Crawl } else { Stance::Kneel };
            a.act = Act::None;
            return want;
        }
        // loose, and nobody has the other end
        if !l.held {
            a.stance = Stance::Stand;
            a.act = Act::None;
            let from = self.you.pos;
            let away = Vec3::new(a.pos.x - from.x, 0.0, a.pos.z - from.z);
            if away.length() < 30.0 && !matches!(l.bearing, Bearing::Jest | Bearing::Meek) || l.bearing == Bearing::Meek && a.t > 6.0 && !self.shade(PLAYER).is_some_and(|s| dir_of(s.yaw).dot(away.normalize_or_zero()) > 0.4) {
                let to = a.pos + away.normalize_or(Vec3::X) * 14.0;
                if let Reach::Going(v) = self.go(a, to, 2.0, Pace::Run, dt) {
                    want = v;
                }
            }
            return want;
        }
        let eye = Focus { at: self.you.eye, who: PLAYER, pull: 1.5, until: self.time + 0.4 };
        match l.bearing {
            Bearing::Stunned => {
                a.stance = Stance::Stand;
                a.act = Act::Collar;
                a.focus = if a.t < 1.6 { Focus { at: a.pos + dir_of(a.yaw) * 0.6 + Vec3::Y * a.tall * 0.4, who: 0, pull: 1.6, until: self.time + 0.3 } } else { eye };
            }
            Bearing::Meek | Bearing::Jest | Bearing::Stiff => {
                a.stance = Stance::Stand;
                // keep up before it has to be said: the meek leave it slack, the stiff do not
                let gap = if l.bearing == Bearing::Stiff { l.out * 0.97 } else { (l.out * 0.62).max(1.1) };
                if far > gap {
                    let pace = if far > gap + 1.2 || self.you.vel.length() > 3.6 { Pace::Run } else if self.you.vel.length() > 2.0 { Pace::Brisk } else { Pace::Walk };
                    let to = self.you.pos - flat / far * gap.min(1.4);
                    match self.go(a, to, 0.9, if l.bearing == Bearing::Stiff { Pace::Walk } else { pace }, dt) { Reach::Going(v) => want = v, _ => a.halt() }
                    a.act = Act::None;
                } else {
                    a.halt();
                    self.turn(a, yaw_of(flat), dt * 0.5);
                    if a.sub <= 0.0 {
                        a.sub = a.rng.range(2.5, 6.0);
                        a.act = match l.bearing { Bearing::Meek => *a.rng.pick(&[Act::HugSelf, Act::None, Act::Fidget]), Bearing::Jest => *a.rng.pick(&[Act::Giggle, Act::HandOnHip, Act::Shrug]), _ => *a.rng.pick(&[Act::CrossArms, Act::None, Act::Collar]) };
                    }
                }
                if l.bearing == Bearing::Meek && a.focus.who != PLAYER {
                    a.focus = Focus { at: a.pos + dir_of(a.yaw) * 1.4, who: 0, pull: 1.0, until: self.time + 0.5 };
                }
            }
            Bearing::Balk | Bearing::Haul => {
                a.halt();
                a.stance = Stance::Stand;
                self.turn(a, yaw_of(flat), dt);
                a.focus = eye;
                if l.bearing == Bearing::Haul || taut {
                    a.act = Act::Heave;
                    a.tgt = Some(a.neck() + flat / far * 0.42 - Vec3::Y * 0.18);
                    if l.bearing == Bearing::Haul {
                        want = -flat / far * if taut { 0.5 } else { 1.2 };
                        if a.sub <= 0.0 && taut {
                            // and now and then with everything they have
                            a.sub = a.rng.range(1.6, 3.4);
                            let force = (2.0 + 4.0 * self.soc.p(a.id).muscle) * a.rng.range(0.7, 1.2);
                            self.events.push(Event::Tugged { dir: -flat / far, force });
                            self.events.push(Event::Sound { name: "chain_taut", at: a.pos + Vec3::Y, loud: 0.7 });
                        }
                    }
                } else {
                    a.act = Act::CrossArms;
                }
            }
            Bearing::Plead => {
                a.halt();
                self.turn(a, yaw_of(flat), dt);
                a.focus = eye;
                a.stance = if a.heat.fear > 0.6 { Stance::Kneel } else { Stance::Stand };
                a.act = Act::Beg;
            }
            Bearing::Bolt => {
                a.stance = Stance::Stand;
                a.act = Act::None;
                if taut {
                    // the end of it, already
                    l.bearing_t = l.bearing_t.min(0.8);
                    self.leashes[k].bearing_t = l.bearing_t;
                    a.act = Act::Heave;
                    a.tgt = Some(a.neck() + flat / far * 0.42);
                }
                want = -flat / far * 4.2;
            }
            Bearing::Drop => {
                a.halt();
                a.stance = Stance::Floor;
                a.act = if a.heat.anger > a.heat.fear { Act::CrossArms } else { Act::HugSelf };
                self.turn(a, yaw_of(flat), dt * 0.4);
            }
        }
        if a.say.is_none() && a.rng.chance(dt * 0.11) {
            let k = l.bearing;
            self.utter_at(a, PLAYER, &Topic::Collared(k), if matches!(k, Bearing::Haul | Bearing::Balk) { 0.9 } else { 0.5 });
        }
        want
    }

    /// How somebody takes being led about: out of temper, courage, fear, what they think of
    /// whoever has the other end, how they have been treated, and how long it has been.
    fn take_it(&mut self, a: &mut Live, l: &Leash) -> Bearing {
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let q = self.soc.p(a.id);
        let tie = q.tie(PLAYER).copied().unwrap_or(Tie::new(PLAYER, 0.0));
        let has = |s: &str| q.has_tag(s) as u8 as f32;
        let hours = ((self.soc.clock.t - l.since) / crate::time::HOUR) as f32;
        let hope = q.plight.as_ref().map_or(0.6, |p| p.hope);
        let bold = (0.5 + 0.22 * t.aggro - 0.22 * t.neuro + 0.10 * t.self_control + 0.25 * has("brave") + 0.18 * has("stubborn") + 0.15 * has("hot-tempered") - 0.15 * has("gentle") - 0.12 * has("shy") + 0.4 * (q.muscle - 0.4) - 0.35 * tie.fear).clamp(0.02, 1.4);
        let fear = (a.heat.fear + q.mood.fear * 0.5 + tie.fear * 0.4).min(1.3);
        let anger = (a.heat.anger + q.mood.anger * 0.5).min(1.2);
        let fond = (tie.like + 0.45 + tie.trust * 0.3).clamp(0.0, 1.0);
        let worn = (hours / 5.0).min(1.0) + q.body.pain * 0.3;
        // nobody looking this way?
        let me = a.pos;
        let blind = self.shade(PLAYER).is_some_and(|s| self.you.look.dot((me - s.eye).normalize_or_zero()) < 0.2);
        let v = [
            (Bearing::Meek, 0.25 + 1.0 * fear * (1.1 - bold).max(0.1) + 0.8 * worn + 0.7 * l.rough * (1.0 - bold * 0.6) + 0.25 * t.agree),
            (Bearing::Stiff, 0.45 + 0.35 * t.self_control.max(0.0) + 0.3 * bold),
            (Bearing::Balk, 0.75 * bold * (1.0 - worn * 0.6).max(0.1) + 0.35 * has("stubborn")),
            (Bearing::Haul, (0.9 * bold * (0.35 + anger) - 0.5 * worn).max(0.0)),
            (Bearing::Plead, (0.5 * fear + 0.15 * t.agree + 0.2) * hope.max(0.15) * (1.0 - bold * 0.4)),
            (Bearing::Bolt, (0.55 * hope * (0.4 + fear) * if blind { 2.4 } else { 0.5 } - 0.3 * worn).max(0.0)),
            (Bearing::Drop, 0.10 + 0.55 * worn + 0.25 * has("stubborn") + 0.25 * (1.0 - hope)),
            (Bearing::Jest, (fond * fond * (0.6 + 1.0 * has("joker") + 0.4 * has("life of the party")) * (1.0 - fear).max(0.0) * (1.0 - l.rough * 2.0).max(0.0)) * 2.0 * (tie.like > 0.3) as u8 as f32),
        ];
        // enough is enough, and there is somebody within reach to say it to
        if bold > 0.75 && anger > 0.75 && (self.you.pos - a.pos).length() < 2.2 && a.rng.chance(0.4 * bold) {
            a.react = React::Fight { foe: PLAYER, t: 0.01 };
        }
        v[a.rng.weighted(&v.map(|x| x.1.max(0.0)))].0
    }

    /// Any ropes on somebody, before the iron goes on.
    fn unbind_ropes(&mut self, who: Id) {
        let v: Vec<u32> = self.ropes.iter().filter(|r| r.ends.iter().any(|e| matches!(e, super::ropes::End::Body(i, _) if *i == who))).map(|r| r.id).collect();
        for r in v {
            self.untie(r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::item::Stack;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    fn led(adult: bool) -> (Stage, Id) {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) == adult && p.age(&c) > 8.0 && p.body.gait() > 0.9 }).expect("somebody");
        st.live.push(Some(Box::new(Live::new(id, Vec3::new(5.0, 64.0, 5.0), 0.0, 1.7, 3))));
        st.at.insert(id, 0);
        st.soc.live.insert(id);
        st.you = You { pos: Vec3::new(5.0, 64.0, 7.0), eye: Vec3::new(5.0, 65.6, 7.0), hand: Vec3::new(5.0, 65.0, 7.0), look: Vec3::NEG_Z, here: true, ..Default::default() };
        st.soc.people[PLAYER as usize].died = None;
        st.me().bag = super::super::item::Bag::sized(36);
        let _ = st.me().bag.add(Stack::new(COLLAR, 1));
        st.me().bag.slots.iter_mut().flatten().for_each(|s| s.data = 0);
        (st, id)
    }

    #[test]
    fn never_on_a_child() {
        let (mut st, kid) = led(false);
        assert!(st.collar(kid).is_err() && st.leashes.is_empty() && st.get(kid).expect("there").bound == Bound::Free);
    }

    /// Whoever is on the end of it, and however they feel about it, when the hand goes they
    /// go: never further from it than the chain is long.
    #[test]
    fn as_long_as_it_is() {
        for k in 0..6u64 {
            let (mut st, id) = led(true);
            st.get_mut(id).expect("there").rng = crate::rng::Rng::new(k * 77 + 1);
            st.collar(id).expect("closed");
            assert!(st.get(id).expect("there").bound == Bound::Led && st.me().bag.iter().any(|s| s.id == COLLAR && s.data == id));
            let mut most: f32 = 0.0;
            for i in 0..500 {
                // off down the road at a walk, with a stop in the middle
                let v = if (180..260).contains(&i) { 0.0 } else { 2.0 };
                st.you.vel = Vec3::new(0.0, 0.0, v);
                st.you.pos.z += v * 0.05;
                st.you.hand = st.you.pos + Vec3::Y * 1.0;
                st.sit_in(0.05);
                let far = (st.you.hand - st.get(id).expect("there").neck()).length();
                if i > 20 {
                    most = most.max(far);
                }
                // (walls of the test world)
                if st.you.pos.z > 60.0 {
                    st.you.pos.z = 60.0;
                }
            }
            assert!(most < LONG + 1.1, "round {k}: {most} m of chain");
            assert!(st.get(id).expect("there").pos.z > 25.0, "round {k}: left behind at {}", st.get(id).expect("there").pos);
        }
    }

    /// Somebody is set down in another place, chain in hand, and for a moment nobody knows where
    /// the hand has got to.
    #[test]
    fn it_does_not_slip_by_itself() {
        let (mut st, id) = led(true);
        st.collar(id).expect("closed");
        for i in 0..200 {
            st.you.hand = if i % 7 == 3 { Vec3::Y } else { st.you.pos + Vec3::Y };
            st.sit_in(0.05);
            assert!(st.leashes.first().is_some_and(|l| l.held), "it was let go of at step {i}");
        }
        // but nobody holds on to somebody who really is out of reach
        st.you.pos.x += 40.0;
        st.you.hand.x += 40.0;
        st.sit_in(0.05);
        assert!(st.leashes.first().is_some_and(|l| !l.held));
    }

    #[test]
    fn put_on_and_taken_off() {
        let (mut st, id) = led(true);
        let now = st.soc.clock.t;
        let was = st.soc.errands[id as usize].clone().expect("an errand");
        st.soc.p_mut(id).tie_mut(PLAYER, now).like = 0.1;
        st.collar(id).expect("closed");
        assert!(st.collar(id).is_err(), "one collar, one neck");
        // while it is on somebody it stays in the bag it came out of
        let k = st.me().bag.find(|s| s.id == COLLAR).expect("still there");
        use super::super::hands::Box_;
        assert!(!st.shift((Box_::Me, k), (Box_::Person(id), 0), 1) && st.gift(id, k).is_none() && st.deal(id, k, 1, true).is_err());
        assert!(st.me().bag.slots[k].as_ref().is_some_and(|s| s.locked()));
        for _ in 0..60 {
            st.sit_in(0.05);
        }
        assert!(st.uncollar(id));
        let a = st.get(id).expect("there");
        assert_eq!((a.bound, st.leashes.len()), (Bound::Free, 0));
        assert!(st.me().bag.iter().any(|s| s.id == COLLAR && s.data == 0));
        assert_eq!(st.soc.errands[id as usize].as_ref().map(|e| (e.goal, e.lot)), Some((was.goal, was.lot)), "back to what they were doing");
        let p = st.soc.p(id);
        assert!(p.tie(PLAYER).is_some_and(|t| t.like < 0.0 && t.trust < 0.0) && p.memory.iter().any(|m| m.act == Deed::Seized), "and they have not forgotten");
    }

    /// A chain leads up a step as well as along the flat. The willing climb it on their own two
    /// feet, with the chain slack; the others are dragged up it.
    #[test]
    fn up_the_step_after_you() {
        for (k, bearing) in [Bearing::Meek, Bearing::Jest, Bearing::Meek, Bearing::Balk, Bearing::Bolt].into_iter().enumerate() {
            let (mut st, id) = led(true);
            for x in -10..20 {
                for z in 16..60 {
                    space::put(&st.store, x, 64, z, crate::world::block::STONE);
                }
            }
            st.get_mut(id).expect("there").rng = crate::rng::Rng::new(k as u64 * 31 + 5);
            st.collar(id).expect("closed");
            let (mut most, mut pull): (f32, f32) = (0.0, 0.0);
            for i in 0..320 {
                (st.leashes[0].bearing, st.leashes[0].bearing_t) = (bearing, 9.0);
                // a stroll, so that nobody has to be hurried
                st.you.vel = Vec3::new(0.0, 0.0, 1.6);
                st.you.pos.z = (st.you.pos.z + 0.08).min(30.0);
                st.you.pos.y = if st.you.pos.z > 15.7 { 65.0 } else { 64.0 };
                st.you.hand = st.you.pos + Vec3::Y * 1.0;
                st.sit_in(0.05);
                most = most.max((st.you.hand - st.get(id).expect("there").neck()).length());
                if i > 20 {
                    pull = pull.max(st.leashes[0].pull);
                }
            }
            let a = st.get(id).expect("there");
            eprintln!("{bearing:?}: at {:.1}, at most {most:.1} m away, and {pull:.0} N on the chain", a.pos);
            assert!(a.pos.y > 64.9 && a.pos.z > 24.0, "{bearing:?}: left at the foot of it, {}", a.pos);
            // (the hand in this story walks on as if there were nobody at the other end; one's own is held back)
            assert!(most < LONG + 1.7, "{bearing:?}: {most} m of chain");
            if matches!(bearing, Bearing::Meek | Bearing::Jest) {
                assert!(pull < 250.0, "{bearing:?}: up by the neck, with {pull} N");
            }
        }
    }
}
