//! The nervous system: eyes with a real field of view, ears, skin, attention, and what
//! each of them does to a person's heart before the mind has caught up.

use super::clockwork;
use super::item::{self, *};
use super::live::*;
use super::mind::Goal;
use super::person::{Id, *};
use super::recall::{About, Haunt};
use super::say;
use super::space;
use super::stage::*;
use super::talk::{self, Say, Topic};
use super::tidings::Tone;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::civ::arch::*;
use crate::civ::town::SpotKind;
use crate::world::block::*;
use crate::world::chunk::Reader;
use crate::world::props::{self, p, Use};
use glam::Vec3;

/// How well something at an angle from the line of sight is seen, 0..1. The sharp
/// middle is some thirty degrees across; the corner of the eye reaches past ninety.
pub fn field(ang: f32) -> f32 {
    if ang < 0.5 { 1.0 } else if ang < 1.05 { 1.0 - (ang - 0.5) / 0.55 * 0.6 } else if ang < 1.75 { 0.4 - (ang - 1.05) / 0.7 * 0.36 } else { 0.0 }
}
/// How far round somebody who was born can look without turning round, to either side: the head goes most of that way and the eyes the rest of it (`anim`: `look`). What is beyond that they do not see.
pub const ROUND: f32 = 1.55;
/// And how far down, past their own chin, and how far up: with one's hands on the ground that is not much.
pub fn tips(s: Stance) -> [f32; 2] {
    [-1.2, match s { Stance::Crawl => 0.45, Stance::Crouch => 1.0, _ => 1.1 }]
}
/// Metres at which a grown person in daylight becomes a smudge.
pub const SIGHT: f32 = 44.0;

/// How well a pair of eyes, right then left, serves so far round to the left. Straight
/// ahead either will do; out to the side each sees what the nose hides from the other.
pub fn by_eyes(eyes: [f32; 2], left: f32) -> f32 {
    let best = eyes[0].max(eyes[1]);
    let near = eyes[(left > 0.0) as usize];
    let out = ((left.abs() - 0.62) / 0.35).clamp(0.0, 1.0);
    best + (near - best) * out
}

impl Stage {
    /// How clearly `a` can make out `s` this instant.
    pub fn clarity(&self, r: &mut Reader, eye: Vec3, look: Vec3, s: &Shade) -> f32 {
        let to = s.eye - eye;
        let d = to.length();
        let f = field(look.angle_between(to));
        if f <= 0.0 {
            return 0.0;
        }
        let range = SIGHT * (0.22 + 0.78 * s.lit) * (0.6 + 0.4 * s.tall / 1.65);
        if d > range {
            return 0.0;
        }
        let mut v = f * (1.0 - d / range).powf(0.7) * (1.0 + (s.vel.length() * 0.18).min(0.5));
        if s.sneak {
            v *= 0.5;
            // crouched in tall grass one is mostly grass
            let c = s.pos.floor().as_ivec3();
            if fast()[id(r.get(c.x, c.y, c.z)) as usize].flags & f::COVER != 0 {
                v *= 0.3;
            }
        }
        if v < 0.02 {
            return 0.0;
        }
        let chest = s.pos + (s.eye - s.pos) * 0.72;
        v * space::sight(r, eye, s.eye).max(space::sight(r, eye, chest) * 0.8)
    }

    /// Everything that reaches someone from outside, and where it draws their eyes.
    pub fn notice(&mut self, a: &mut Live, noises: &[Noise], dt: f32) {
        if !self.soc.p(a.id).alive() || self.soc.p(a.id).droid.as_ref().is_some_and(|d| !d.on || d.boot > 0.0) {
            // (there is nobody in to notice)
            return;
        }
        if a.lay.is_some() {
            // whoever goes nowhere has time to listen, and not much else (`attended`)
            self.hearkens(a, noises, dt);
            return;
        }
        if self.soc.p(a.id).bare_faced() {
            // (they have eyes of their own, and mind other things: `nest::hunt`)
            self.a_cuckoo_notices(a, noises, dt);
            return;
        }
        for s in &mut a.seen {
            s.sure -= dt * 0.07;
            s.t += dt;
        }
        a.seen.retain(|s| s.sure > 0.02);
        for f in &mut a.felt {
            f.t += dt;
        }
        a.felt.retain(|f| f.t < 6.0);
        let asleep = matches!(a.plan.front(), Some(Step::Stay(Stay::Bed))) && a.anchored;
        // ---- ears
        // (whoever works in a scrap works has it in their ears all day, and does not look up for it: `mill::crew`)
        let deaf = self.soc.works_there(a.id).is_some();
        for n in noises {
            if n.by == a.id || deaf && n.plea == Plea::None {
                continue;
            }
            let d = (n.at - a.pos).length();
            let heard = n.loud / (1.0 + d * d * 0.05) * if asleep { 0.25 } else { 1.0 };
            if n.plea == Plea::Weight {
                // (one of those who were made, going by, or at work in the middle of the night)
                self.hears_it_about(a, n, heard, asleep);
                continue;
            }
            if n.plea != Plea::None && heard > 0.30 && !asleep && a.react.is_none() && a.chat.is_none() && !a.busy_with_you && self.soc.p(n.by).alive() {
                match n.plea {
                    Plea::Company if a.rng.chance(0.55) => self.heed(a, n),
                    Plea::Help => self.heed_help(a, n),
                    _ => {}
                }
            }
            if heard > 0.35 && !a.react.urgent() {
                if heard > a.focus.pull {
                    a.focus = Focus { at: n.at, who: n.by, pull: heard.min(1.6), until: self.time + 1.6 };
                }
                if asleep && heard > 0.9 {
                    self.wake(a);
                }
                if n.dire && a.react.is_none() {
                    self.alarmed(a, n.at, n.by, heard);
                }
            }
        }
        self.minds_iron(a);
        let tick = (self.time * 20.0) as u32;
        if (tick + a.id) % 5 == 2 && self.soc.p(a.id).made() {
            // (whoever has learnt what a hand can be for does not wait to see what this one is for: `mindful`)
            self.minds_the_hand(a);
        }
        // ---- skin
        if (tick + a.id) % 2 == 0 && !a.anchored {
            let me = a.pos;
            let hit = self.near(me, 0.55).find(|s| s.id != a.id && !s.kept && (s.pos.y - me.y).abs() < 1.4 && s.vel.length() > 0.5).copied();
            if let Some(s) = hit {
                if !a.felt.iter().any(|f| f.by == s.id && f.t < 1.5) {
                    self.touched(a, Felt { part: side_part(a, s.pos), by: s.id, force: s.vel.length(), t: 0.0, kind: Feel::Bump });
                }
            }
            self.leaned_on(a, 0.1);
        }
        // ---- eyes
        if (tick + a.id) % 5 == 0 && !asleep && a.stance != Stance::Down {
            let (eye, look) = (a.eye(), a.look());
            let eyes = self.soc.p(a.id).body.eyes();
            let ahead = yaw_of(look);
            let store = self.store.clone();
            let mut r = Reader::new(&store);
            // (of animals only a few at a glance: there are a great many of them, and most are sheep. And whoever is on a shelf
            // is easily missed, unless they say something)
            let turn = tick / 5 + a.id;
            // (whoever has a pair of eyes at the back of their head is not crept up on)
            let back = self.soc.helped(a.id, super::wrought::wares::Does::Behind).filter(|h| h.at == super::wrought::helps::At::Body).map(|h| h.much);
            let v: Vec<Shade> = self.near(a.pos, 34.0).filter(|s| s.id != a.id && (s.kind != Being::Beast && !s.head || (turn + s.id) % 4 == 0)).copied().collect();
            for s in v {
                let mut c = self.clarity(&mut r, eye, look, &s) * by_eyes(eyes, wrap(yaw_of(s.eye - eye) - ahead));
                if back.is_some_and(|far| c <= 0.02 && (s.eye - eye).length() < far) { c = self.clarity(&mut r, eye, -look, &s); }
                if c <= 0.02 {
                    continue;
                }
                let gain = c * 0.25 * 3.2 * if s.kind == Being::Beast || s.head { 3.0 } else { 1.0 };
                let fresh = match a.seen.iter_mut().find(|q| q.id == s.id) {
                    Some(q) => {
                        let was = q.sure;
                        q.sure = (q.sure + gain).min(1.0);
                        q.at = s.eye;
                        q.clear = c;
                        q.t = 0.0;
                        was < 0.5 && q.sure >= 0.5
                    }
                    None => {
                        a.seen.push(Seen { id: s.id, at: s.eye, sure: gain.min(1.0), clear: c, t: 0.0 });
                        gain >= 0.5
                    }
                };
                if fresh && !a.react.urgent() {
                    self.appraise(a, &s);
                } else if s.kind == Being::You && !a.react.urgent() && a.seen.iter().any(|q| q.id == s.id && q.sure > 0.5) {
                    // (whom one has seen a long way off, and who has come nearer)
                    self.outsider(a, &s);
                }
            }
        }
        self.attend(a, dt, asleep);
        // ---- and, once a second or so, what it all amounts to
        if (tick + a.id) % 20 == 0 {
            self.take_stock(a, 1.0, asleep);
        }
    }

    /// Where one is, who is about, and how that sits with one. `secs` since last time.
    fn take_stock(&mut self, a: &mut Live, secs: f32, asleep: bool) {
        a.led_out = (a.led_out - secs).max(0.0);
        if a.stance == Stance::Down || a.posed {
            return;
        }
        // (whoever cannot go anywhere has no need to look for the way out)
        if self.time >= a.scene.due && self.surveys > 0 && !asleep && !a.put {
            self.surveys -= 1;
            self.look_round(a);
        }
        if !asleep {
            self.mix(a, secs);
            if !a.put {
                self.judge(a, secs);
                self.wariness(a, secs);
            }
            self.overflow(a, secs);
            self.moved_by(a);
            self.takes_out_what_it_is_for(a);
            self.look_about(a);
            self.gaze_over(a);
            self.soc.tell_town(a.id);
            self.aftermath(a, secs);
            // ---- what they are for, and those who have stopped, and those who are theirs (`duty`)
            self.itch(a, secs);
            self.mind_the_dark(a);
            self.has_it_about(a);
            self.has_a_word_about_it(a);
            // ---- whoever has been kept awake by one of them; and one of them, that has eyes for people (`tread`, `mindful`)
            self.has_it_out(a);
            if self.soc.p(a.id).made() {
                self.minds_them(a);
            }
        }
    }

    /// Doorways, faces and things left lying: what is worth keeping of what is in view.
    fn look_about(&mut self, a: &mut Live) {
        let (id, me) = (a.id, a.pos);
        // the building one is in, or walking past
        let ahead = me + dir_of(a.yaw + a.head) * 9.0;
        let beside = me + dir_of(a.yaw + if a.rng.chance(0.5) { 1.4 } else { -1.4 }) * 7.0;
        for (p, by) in [(me, 0.10), (ahead, 0.05), (beside, 0.05)] {
            if let Some(l) = self.soc.land.lot_at(p.x as i32, p.z as i32) {
                self.soc.pass_by(id, l, by);
            }
        }
        // faces: and where they were standing, which is not where their eyes were
        let v: Vec<Id> = a.seen.iter().filter(|s| s.sure > 0.6 && s.t < 1.2 && !super::beast::is_beast(s.id)).map(|s| s.id).collect();
        for w in v {
            let Some(at) = self.shade(w).map(|s| s.pos) else { continue };
            let l = self.soc.land.lot_at(at.x as i32, at.z as i32);
            self.soc.sighted(id, w, l, at.into(), 0.35);
        }
        // something somebody has dropped
        if self.things.is_empty() || a.rng.chance(0.4) {
            return;
        }
        let (eye, look) = (a.eye(), a.look());
        let found = self.things.iter().filter(|t| t.age > 6.0 && t.stack.lump.is_none() && (t.pos - me).length() < 14.0 && field(look.angle_between(t.pos - eye)) > 0.3).map(|t| (t.stack.id, t.stack.value() * t.stack.n as f32, t.pos)).max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((item, worth, at)) = found {
            let now = self.soc.clock.t;
            let h = Haunt { worth: (worth / 40.0).clamp(0.05, 1.0), ..Haunt::new(About::Thing(item), None, at.into(), now) };
            self.soc.p_mut(id).impress(h, 0.6).worth = h.worth;
        }
    }

    /// Choose what to look at, and look at it.
    pub(super) fn attend(&mut self, a: &mut Live, dt: f32, asleep: bool) {
        let ahead = a.eye() + dir_of(a.yaw) * 6.0 - Vec3::Y * 0.25;
        if asleep || a.stance == Stance::Down {
            a.gaze = ahead;
            a.head = 0.0;
            return;
        }
        // nobody who was born has eyes in the back of their head. What is further round than a neck goes they look at if they can turn round to it, and will, or not at all. (Whoever was made has
        // a neck of their own: `Animator::neck_of`)
        let made = self.soc.p(a.id).made();
        let turns = a.vel.length() < 0.2 && !a.anchored && !a.put && a.tgt.is_none();
        let (eye, yaw) = (a.eye(), a.yaw);
        let behind = |at: Vec3| !made && wrap(yaw_of(at - eye) - yaw).abs() > ROUND;
        if self.time > a.focus.until {
            // weigh everything in view against everything else
            let mut best = Focus { at: ahead, who: 0, pull: 0.30, until: self.time + a.rng.range(0.7, 2.2) };
            let speed = a.vel.length();
            if let Some(t) = a.tgt.filter(|t| made || !behind(*t) && t.distance(eye) > 0.3) {
                best = Focus { at: t, who: 0, pull: 0.62, until: self.time + a.rng.range(0.5, 1.4) };
            } else if speed > 0.4 {
                best.at = a.eye() + a.vel.normalize_or_zero() * 5.0 - Vec3::Y * a.rng.range(0.2, 0.9);
            } else if let Some(at) = self.novelty(a) {
                best = Focus { at, who: 0, pull: 0.55, until: self.time + a.rng.range(1.2, 2.6) };
            } else if a.rng.chance(0.5) {
                let w = a.yaw + a.rng.range(-1.1, 1.1);
                best.at = a.eye() + dir_of(w) * a.rng.range(3.0, 14.0) + Vec3::Y * a.rng.range(-0.8, 1.2);
                best.pull = 0.24;
            }
            let was = a.focus.who;
            let chatty = a.chat.as_ref().map(|c| c.with);
            for s in &a.seen {
                if s.sure < 0.25 || s.t > 0.6 {
                    continue;
                }
                let t = self.soc.p(a.id).tie(s.id).copied();
                let (like, love, fear, known) = t.map_or((0.0, 0.0, 0.0, 0.0), |t| (t.like, t.love, t.fear, t.known));
                let d = (s.at - a.pos).length();
                let mut w = 0.16 + like.abs() * 0.22 + love * 0.5 + fear * 0.6 + (1.0 - known) * 0.10 - d * 0.012 + a.rng.f32() * 0.25;
                if s.id == PLAYER {
                    w += 0.12;
                }
                if chatty == Some(s.id) {
                    w += 0.9;
                }
                if was == s.id && chatty != Some(s.id) {
                    // one looks away before it becomes staring
                    w -= 0.35 - love * 0.3;
                }
                if !a.eyes.seen.is_empty() {
                    // (and then one looks again)
                    w += super::beheld::draws(&a.eyes.seen, s.id, self.time);
                }
                // (one talks to somebody back there over one's shoulder)
                if behind(s.at) && chatty != Some(s.id) && (!turns || w <= 0.36) {
                    continue;
                }
                if w > best.pull {
                    best = Focus { at: s.at, who: s.id, pull: w, until: self.time + a.rng.range(0.6, 1.8) * (1.0 + love) };
                }
            }
            if let React::Held { by } | React::Follow { who: by } = a.react {
                if let Some(s) = self.shade(by) {
                    if matches!(a.react, React::Held { .. }) || a.rng.chance(0.4) {
                        best = Focus { at: s.eye, who: by, pull: 1.0, until: self.time + a.rng.range(1.0, 2.4) };
                    }
                }
            }
            a.focus = best;
        }
        if a.focus.who != 0 {
            if let Some(s) = self.shade(a.focus.who) {
                a.focus.at = s.eye;
            } else if !made && a.focus.at.distance(eye) < 0.4 {
                // (they have gone, and nobody looks at the inside of their own head)
                (a.focus.at, a.focus.until) = (ahead, 0.0);
            }
        }
        // the eyes jump; what they rest on wanders a little
        let j = 0.05 * (a.focus.at - a.eye()).length().min(4.0);
        let n = |k: f32| ((self.time * 0.9 + k + a.id as f32).sin() * 1.7 + (self.time * 2.3 + k * 3.0).sin()) * 0.3;
        let mut goal = a.focus.at + Vec3::new(n(0.0), n(1.3) * 0.6, n(2.1)) * j;
        let shame = if made { 0.0 } else { super::passion::felt(self.soc.p(a.id), &a.heat).shame };
        if shame > 0.4 {
            // shame cannot meet anyone's eye: down, and to one side, now this one and now that. (So they do not see them either)
            let (d, side) = (goal - eye, if ((self.time + a.id as f32 * 3.7) * 0.07).sin() < 0.0 { -0.5 } else { 0.5 });
            let away = Vec3::new(yaw.cos(), 0.0, -yaw.sin()) * side - Vec3::Y * 0.75;
            goal = eye + (d.normalize_or(dir_of(yaw)) + away * shame).normalize() * d.length().max(1.0);
        }
        let k = 1.0 - (-dt * 16.0).exp();
        a.gaze += (goal - a.gaze) * k;
        let d = a.gaze - a.eye();
        let off = wrap(yaw_of(d) - a.yaw);
        if off.abs() > 1.28 {
            // the neck has turned as far as it goes: bring the body round, or let it be
            // (whoever has current in them, or is only just coming round, does not turn to look at anybody)
            let held = a.daze > 0.0 && self.soc.p(a.id).made();
            let idle = a.vel.length() < 0.2 && !a.anchored && !a.put && a.tgt.is_none() && !held;
            if idle && a.focus.pull > 0.36 {
                let y = yaw_of(d);
                self.turn(a, y, dt * 0.6);
            } else if off.abs() > 1.7 {
                a.focus.until = 0.0;
            }
        }
        a.head = off.clamp(-1.2, 1.2);
        let off = wrap(yaw_of(d) - a.yaw);
        let (tip, tips) = (d.y.atan2(d.x.hypot(d.z)), tips(a.stance));
        if !made && (off.abs() > ROUND || !(tips[0]..tips[1]).contains(&tip)) {
            let tip = tip.clamp(tips[0], tips[1]);
            a.gaze = a.eye() + (dir_of(a.yaw + off.clamp(-ROUND, ROUND)) * tip.cos() + Vec3::Y * tip.sin()) * d.length();
        }
    }

    /// Something in this street that was not here last week. The first good look at it
    /// settles what one thinks of it, and the town's taste shifts by a hair.
    fn novelty(&mut self, a: &mut Live) -> Option<Vec3> {
        if self.soc.fresh.is_empty() || !a.rng.chance(0.3) {
            return None;
        }
        let ahead = dir_of(a.yaw);
        let (l, at) = self.soc.fresh.iter().find_map(|(l, _)| {
            let q = &self.soc.land.towns[l.0 as usize].lots[l.1 as usize].stand;
            let (w, d) = q.span();
            let at = Vec3::new(q.x as f32 + w as f32 * 0.5, q.y as f32 + 4.0, q.z as f32 + d as f32 * 0.5);
            let to = Vec3::new(at.x - a.pos.x, 0.0, at.z - a.pos.z);
            (to.length() < 24.0 && to.length() > w.max(d) as f32 * 0.6 && to.normalize_or_zero().dot(ahead) > 0.3).then_some((*l, at))
        })?;
        if self.judged.insert((a.id, l)) {
            let liked = self.soc.admire(a.id, l);
            if liked > 0.60 {
                a.feel("joy", 0.18);
            } else if liked < 0.38 {
                a.feel("disgust", 0.12);
            }
            if a.chat.is_none() && a.say.is_none() && a.rng.chance(0.4) {
                let t = ["What an eyesore.", "They could have asked somebody first.", "Hm. It'll do.", "Now that's new.", "That's a handsome thing.", "Somebody took their time over that."];
                let k = if liked < 0.38 { 0 } else if liked < 0.60 { 2 } else { 4 } + a.rng.below(2);
                self.speak(a, 0, t[k].into(), 0.4);
            }
        }
        Some(at)
    }

    pub fn wake(&mut self, a: &mut Live) {
        if matches!(a.plan.front(), Some(Step::Stay(Stay::Bed))) {
            a.feel("surprise", 0.5);
            a.stance = Stance::Sit;
            a.plan.push_front(Step::Wait(2.5));
        }
    }

    /// Something touched them. Who, where and how decide what it means.
    pub fn touched(&mut self, a: &mut Live, f: Felt) {
        let t = self.soc.p(a.id).tie(f.by).copied().unwrap_or(Tie::new(f.by, 0.0));
        let ph = self.soc.p_mut(a.id).pheno();
        let shy = 0.4 + 0.25 * ph.temper.neuro;
        let grown = self.soc.p(a.id).adult(&self.soc.clock);
        match f.kind {
            Feel::Bump => {
                if f.force > 2.6 {
                    a.feel("surprise", 0.35);
                    a.feel("anger", 0.12 * (1.0 + ph.temper.aggro.max(0.0)) * (1.0 - t.like.max(0.0)));
                    if a.react.is_none() && a.chat.is_none() {
                        a.react = React::Startle { t: 0.5 };
                    }
                    if f.by == PLAYER && a.rng.chance(0.5) {
                        let now = self.soc.clock.t;
                        let q = self.soc.p_mut(a.id).tie_mut(PLAYER, now);
                        q.like = (q.like - 0.02).max(-1.0);
                    }
                }
                if f.by == PLAYER || a.rng.chance(0.1) {
                    a.focus = Focus { at: a.eye(), who: f.by, pull: 0.9, until: self.time + 1.1 };
                }
            }
            Feel::Pat => {
                if t.like > 0.25 {
                    a.feel("joy", 0.25);
                    if t.love > 0.3 && grown {
                        a.feel("love", 0.3);
                    }
                } else {
                    a.feel("surprise", 0.3);
                    a.feel("shame", shy * 0.2);
                }
                a.focus = Focus { at: a.eye(), who: f.by, pull: 1.0, until: self.time + 1.6 };
            }
            Feel::Grab => {
                a.feel("fear", (0.45 - t.trust * 0.4).max(0.05));
                a.feel("anger", (0.3 - t.like * 0.3).max(0.0));
                a.focus = Focus { at: a.eye(), who: f.by, pull: 1.3, until: self.time + 1.5 };
            }
            Feel::Rub => self.minds_it(a, &f),
            Feel::Crawl => self.feels_it_move(a, &f),
            Feel::Blow | Feel::Current | Feel::Heat => {
                a.feel("pain", (f.force * ph.med.pain).min(1.0));
                a.feel("fear", 0.3);
            }
        }
        a.felt.push(f);
    }

    /// In a city that nobody has ever come to (`elders`): somebody whom they do not know. Whoever sees them first goes to meet
    /// them, and says what has been ready to be said. False if that is not how it is.
    fn outsider(&mut self, a: &mut Live, s: &Shade) -> bool {
        let now = self.soc.clock.t;
        let q = self.soc.p(a.id);
        if !q.elder || s.kind != Being::You || a.chat.is_some() || a.busy_with_you || q.tie(s.id).is_some_and(|t| t.known >= 0.05) {
            return false;
        }
        let (town, grown, d) = (q.town, q.adult(&self.soc.clock), (s.pos - a.pos).length());
        // (the city is what nobody has ever come to. Whoever runs into one of them in the wood has not come to it)
        let c = &self.soc.land.history.places[town as usize];
        if (s.pos.x - c.x as f32).hypot(s.pos.z - c.z as f32) > self.soc.land.towns[town as usize].radius + 4.0 {
            return false;
        }
        if d >= 9.0 {
            // from across the street one looks; and one of them comes over
            if grown && !a.anchored && self.soc.towns[town as usize].first.is_none() && !a.plan.iter().take(2).any(|p| p.firm()) && a.react.is_none() {
                a.focus = Focus { at: s.eye, who: s.id, pull: 1.2, until: self.time + 3.0 };
                if !matches!(a.plan.front(), Some(Step::Go { to, .. }) if (*to - s.pos).length() < 6.0) {
                    a.plan.push_front(Step::Go { to: s.pos, ok: 3.0, pace: Pace::Walk });
                    a.t = 0.0;
                }
            }
            return false;
        }
        let first = self.soc.first_met(town, s.id);
        self.soc.p_mut(a.id).tie_mut(s.id, now).known = 0.06;
        a.feel("surprise", 0.9);
        a.feel("joy", 0.3);
        match first.as_ref().and_then(|t| t.split('"').nth(1)).map(str::to_string) {
            // (the very words that will be told of it; the children have been taught them too)
            Some(w) => self.speak(a, s.id, w, 0.6),
            None => { let t = if a.rng.chance(0.4) { Topic::Outside } else { Topic::Greet }; self.utter(a, s.id, &t) }
        }
        if first.is_some() {
            self.toast(Tone::Omen, format!("Nobody has ever come to {} from outside. You are the first.", self.soc.land.history.places[town as usize].name));
        }
        a.focus = Focus { at: s.eye, who: s.id, pull: 1.2, until: self.time + 4.0 };
        a.react = React::Gawk { at: s.pos, who: s.id, t: 3.5 };
        true
    }

    /// The first moment of recognition.
    fn appraise(&mut self, a: &mut Live, s: &Shade) {
        let now = self.soc.clock.t;
        let me = self.soc.p_mut(a.id).pheno();
        let q = self.soc.p(a.id);
        let grown = q.adult(&self.soc.clock);
        let role = q.role;
        let t = q.tie(s.id).copied();
        let like = t.map_or(0.0, |t| t.like);
        let brave = 0.35 * me.temper.aggro + 0.25 * me.temper.self_control - 0.35 * me.temper.neuro + if role.armed() { 0.9 } else { 0.0 };
        let busy = a.chat.is_some() || a.busy_with_you;
        // (the last of these: it is theirs, or its arm is, and somebody else has it: `whose`)
        if self.sees_one_of_them(a, s) || self.outsider(a, s) || self.has_had_enough(a, s) || self.over_iron(a, s) || self.knows_it_for_theirs(a, s) {
            return;
        }
        if self.soc.p(a.id).made() && self.soc.p(s.id).made() && self.soc.own_on_another(a.id, s.id) {
            // it is on somebody else, and it moves
            a.focus = Focus { at: s.eye, who: s.id, pull: 1.3, until: self.time + 6.0 };
            self.sees_its_own(a, s.id);
        }
        match s.kind {
            Being::Machine => {
                a.feel("fear", 0.9);
                a.feel("surprise", 0.8);
                self.utter(a, 0, &Topic::Alarm);
                // heard by whoever is near; for the rest there is the bell
                let m = Memory { when: now, act: Deed::Machine, by: 0, to: 0, place: self.soc.p(a.id).town, feel: -1.0, sure: 1.0, from: 0, note: String::new() };
                if grown && (brave > 0.05 || role.law()) {
                    self.soc.cry_danger(a.id, &m, s.pos.into());
                }
                a.react = if brave > 0.7 && role.armed() { React::Fight { foe: s.id, t: 0.0 } } else { React::Flee { from: s.pos, t: 14.0 } };
                return;
            }
            Being::Beast => {
                self.meet_beast(a, s, brave);
                return;
            }
            _ => {}
        }
        if self.soc.storming && !s.down && self.meet_raider(a, s, brave, grown) {
            return;
        }
        if s.head {
            self.notes_a_head(a, s);
            self.meets_a_head(a, s, busy);
            return;
        }
        if s.down {
            // somebody on the ground
            a.feel("surprise", 0.6);
            a.feel("fear", 0.35);
            let dead = !self.soc.p(s.id).alive();
            if like > 0.3 && dead {
                a.feel("grief", 0.8);
            }
            self.utter(a, 0, &Topic::Shock);
            a.react = if !dead && me.temper.empathy > -0.4 && grown { React::Help { who: s.id, t: 0.0 } } else { React::Gawk { at: s.pos, who: s.id, t: 3.5 } };
            return;
        }
        // somebody being led about by the neck
        if self.get(s.id).is_some_and(|l| l.bound == Bound::Led) && !busy && !self.sees_the_chain(a, s) {
            let known = self.soc.p(a.id).memory.iter().any(|m| m.act == Deed::Seized && m.to == s.id);
            if !known {
                a.feel("surprise", 0.7);
                a.feel("fear", 0.2);
                let m = Memory { when: now, act: Deed::Seized, by: PLAYER, to: s.id, place: self.soc.p(a.id).town, feel: -0.9, sure: 1.0, from: 0, note: String::new() };
                self.soc.hear(a.id, &m, PLAYER);
                self.soc.take_up(a.id, &m, s.pos.into(), 1);
                self.utter(a, 0, &Topic::Shock);
                if !role.law() {
                    a.react = React::Gawk { at: s.pos, who: s.id, t: 2.6 };
                    return;
                }
            }
        }
        if role.law() && !busy && self.soc.holds_against(a.id, s.id) > super::law::MINOR && self.soc.p(a.id).tie(s.id).is_none_or(|t| t.like < 0.7) {
            self.utter(a, s.id, &Topic::Halt);
            a.react = React::Arrest { who: s.id, t: 0.0 };
            return;
        }
        // whoever did it to them
        if self.shies(a, s) {
            return;
        }
        if let Some(g) = s.arm.filter(|_| s.drawn && !self.soc.p(s.id).role.law() && like < 0.5) {
            // a weapon in somebody's hand. Which one, and what are they doing with it?
            let f = g.piece.facts();
            let q = self.soc.p(a.id);
            if q.sees_weapon(&f) {
                let (dire, tool) = (f.dire + 0.9 * q.flinches(&f, now), g.piece.class.is_tool());
                let up = g.what.raised() && !tool;
                a.feel("fear", ((0.35 - brave * 0.3) * if up { 1.0 } else { 0.25 + 0.6 * dire }).clamp(0.0, 0.8));
                if role.law() && !tool {
                    self.utter(a, s.id, &if up { Topic::Halt } else { Topic::Arms(Say::PutAway, g.piece.facts().name.clone()) });
                    a.react = React::Gawk { at: s.pos, who: s.id, t: 3.0 };
                } else if brave < 0.0 && !busy && a.rng.chance(if up { 0.5 } else { 0.35 * dire }) {
                    a.react = React::Flee { from: s.pos, t: 6.0 };
                } else {
                    a.focus = Focus { at: s.eye, who: s.id, pull: if up { 1.1 } else { 0.9 }, until: self.time + if up { 3.0 } else { 1.6 } };
                }
                if up || dire > 0.4 {
                    return;
                }
            }
        }
        if s.foe != 0 && !role.armed() {
            a.feel("fear", 0.25);
            a.react = if brave > -0.1 { React::Gawk { at: s.pos, who: s.id, t: 4.0 } } else { React::Flee { from: s.pos, t: 5.0 } };
            return;
        }
        if (s.blood > 0.03 || s.hurt > 0.45) && grown && me.temper.empathy > -0.2 && !busy && like > -0.4 {
            self.utter(a, s.id, &Topic::Blood);
            if a.rng.chance(0.5 + like * 0.4) || matches!(role, Role::Medic | Role::Nurse) {
                a.react = React::Help { who: s.id, t: 0.0 };
            }
            return;
        }
        // it is one of those who were made (`beheld`)
        if s.made.is_some() && self.beholds(a, s, busy) {
            return;
        }
        if !busy && self.sees_dress(a, s) {
            return;
        }
        let d = (s.pos - a.pos).length();
        if let Some(t) = t {
            if t.love > 0.4 {
                a.feel("love", 0.4 * t.love);
                a.feel("joy", 0.25);
                a.focus = Focus { at: s.eye, who: s.id, pull: 1.0, until: self.time + 2.5 };
            } else if t.like < -0.35 {
                a.feel("anger", 0.2);
            } else if t.fear > 0.4 {
                a.feel("fear", t.fear * 0.5);
                if t.fear > 0.6 && brave < 0.3 && !busy && d < 12.0 {
                    a.react = React::Flee { from: s.pos, t: 5.0 };
                    return;
                }
            }
            let last = a.met.get(&s.id).copied().unwrap_or(-1e9);
            if t.known > 0.12 && t.like > -0.1 && d < 9.0 && now - last > 90.0 && !busy && !a.anchored && a.stance == Stance::Stand && a.act == Act::None {
                a.met.insert(s.id, now);
                a.feel("joy", 0.08 + 0.2 * t.like.max(0.0));
                a.plan.push_front(Step::Do { act: if t.like > 0.35 { Act::Wave } else { Act::Nod }, secs: 1.0, at: None });
                a.t = 0.0;
                if d < 6.0 && a.rng.chance(0.6) {
                    self.utter(a, s.id, &Topic::Greet);
                }
            }
        }
    }

    /// Strangers with their hands in the tills, as whoever lives there sees them, and as they see whoever lives there.
    /// True if there is nothing else to be thought about.
    fn meet_raider(&mut self, a: &mut Live, s: &Shade, brave: f32, grown: bool) -> bool {
        let (mine, theirs) = (self.soc.raider(a.id), self.soc.raider(s.id));
        let d = (s.pos - a.pos).length();
        let whole = self.soc.p(a.id).body.plight() < 0.35;
        if let (None, Some(town)) = (mine, theirs) {
            let q = self.soc.p(a.id);
            if q.town != town {
                return false;
            }
            let law = q.role.law();
            a.feel("surprise", 0.7);
            a.feel(if law { "anger" } else { "fear" }, 0.6);
            self.utter(a, 0, &Topic::Raiders);
            // the watch, and whoever has it in them, go for the nearest; everybody else goes the other way
            a.react = if grown && whole && (law || brave > 0.75) { React::Fight { foe: s.id, t: 0.0 } } else { React::Flee { from: s.pos, t: 12.0 } };
            return true;
        }
        if mine.is_some() {
            // (nobody lifts a hand against a child, and one's own are one's own)
            let small = !self.soc.p(s.id).adult(&self.soc.clock);
            let threat = s.foe == a.id || s.drawn && d < 9.0 || self.soc.p(s.id).role.law() && d < 11.0;
            if theirs.is_none() && !small && threat {
                a.react = if whole { React::Fight { foe: s.id, t: 0.0 } } else { React::Flee { from: s.pos, t: 10.0 } };
            }
            return true;
        }
        false
    }

    /// A gunshot, a scream, the bell.
    fn alarmed(&mut self, a: &mut Live, at: Vec3, by: Id, loud: f32) {
        let me = self.soc.p_mut(a.id).pheno();
        let role = self.soc.p(a.id).role;
        a.feel("surprise", 0.7);
        a.feel("fear", (0.3 + loud * 0.2 + 0.15 * me.temper.neuro).clamp(0.0, 0.9));
        a.chat = None;
        a.react = if role.law() {
            React::Gawk { at, who: by, t: 2.0 }
        } else if (at - a.pos).length() < 26.0 && a.rng.f32() < 0.55 + 0.2 * me.temper.neuro {
            React::Flee { from: at, t: 9.0 }
        } else {
            React::Startle { t: 0.8 }
        };
        if role.law() {
            a.plan.push_front(Step::Go { to: at, ok: 5.0, pace: Pace::Run });
            a.t = 0.0;
        }
    }

    pub fn deliver(&mut self, to: Id, m: Msg) {
        if matches!(m, Msg::Say { from: PLAYER, .. } | Msg::Chat { from: PLAYER, .. } | Msg::Later { from: PLAYER, .. }) && self.overlooks_you(to) { return }
        let Some(i) = self.at.get(&to).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        match m {
            Msg::Chat { from, turns } => {
                let free = a.react.is_none() && a.chat.is_none() && !a.busy_with_you && !matches!(a.plan.front(), Some(Step::Stay(Stay::Bed))) && !a.plan.iter().take(2).any(|s| s.firm());
                if free && self.soc.p(to).alive() {
                    a.chat = Some(Chat { with: from, lead: false, left: turns, next: 0.0, mine: false, last: None, secs: 0.0, told: false });
                    a.halt();
                } else {
                    self.mail.push((from, Msg::ChatEnd));
                }
            }
            Msg::ChatEnd => a.chat = None,
            Msg::Say { from, topic, .. } => {
                if a.say.is_none() && a.react.is_none() {
                    self.utter(&mut a, from, &topic);
                    a.focus = Focus { at: a.eye(), who: from, pull: 1.0, until: self.time + 2.0 };
                }
            }
            Msg::Words { from, text } | Msg::Later { from, text, .. } => {
                if a.react.is_none() {
                    self.speak(&mut a, from, text, 0.5);
                    a.focus = Focus { at: a.eye(), who: from, pull: 1.0, until: self.time + 2.0 };
                }
            }
            Msg::Word { from, word } => {
                // told to their face. They take it in, say so, and go
                self.utter(&mut a, from, &Topic::Coming);
                a.focus = Focus { at: a.eye(), who: from, pull: 1.3, until: self.time + 1.4 };
                self.live[i] = Some(a);
                self.told(to, from, &word);
                return;
            }
            Msg::Out { lot, now } => self.asked_out(&mut a, lot, now),
            Msg::Stung { from, how } => self.stung(&mut a, from, how),
            Msg::Bid { from, row } => self.bidden(&mut a, from, row),
            Msg::Felt(f) => self.touched(&mut a, f),
            Msg::Look { at, who, pull } => a.focus = Focus { at, who, pull, until: self.time + 1.5 },
        }
        self.live[i] = Some(a);
    }

    /// One of the watch has been told something. Whoever goes, goes from where they are.
    pub(super) fn told(&mut self, guard: Id, from: Id, w: &super::law::Word) {
        self.soc.tell_watch(from, guard, w);
        for g in self.soc.answer_call(guard, w) {
            self.rouse(g);
        }
        // and if whoever did it is standing there
        let Some(i) = self.at.get(&guard).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        let v: Vec<Id> = a.seen.iter().filter(|s| s.sure > 0.5 && s.t < 1.5).map(|s| s.id).collect();
        for s in v {
            if let Some(q) = self.shade(s).copied() {
                if q.id == w.m.by {
                    self.appraise(&mut a, &q);
                }
            }
        }
        self.live[i] = Some(a);
    }
    /// They have a new errand and are to start on it now.
    pub(super) fn rouse(&mut self, id: Id) {
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        self.dismount(&mut a);
        a.chat = None;
        a.lived = 0.0;
        self.script(&mut a, false);
        self.live[i] = Some(a);
    }

    /// Whoever hangs in a scrap works, or has a lever there, does not say what anybody in the street would say to that: nobody calls "Hold on, I'm coming!" out of an iron frame. (What they do say stands with
    /// the works: `mill/talk.rs`, `mill/words.rs`.)
    fn has_other_words(&self, id: Id, t: &Topic) -> bool {
        matches!(t, Topic::Blood | Topic::Answer | Topic::Naked | Topic::Halt | Topic::Raiders | Topic::Calm | Topic::Comfort | Topic::Shock)
            && (self.soc.p(id).droid.as_deref().is_some_and(|d| d.berth.line().is_some()) || self.soc.works_there(id).is_some())
    }

    /// The same, at so many decibels.
    pub fn utter_at(&mut self, a: &mut Live, to: Id, t: &Topic, loud: f32) {
        if self.has_other_words(a.id, t) { return; }
        let text = self.soc.small_talk(a.id, to, t, &mut a.rng);
        self.speak(a, to, text, loud);
    }
    /// Say something aloud.
    pub fn utter(&mut self, a: &mut Live, to: Id, t: &Topic) {
        if self.has_other_words(a.id, t) { return; }
        let text = self.soc.small_talk(a.id, to, t, &mut a.rng);
        // (whoever has a model for a mind has words of their own for whatever does not get out of one before one has thought. A cry does, and so does what goes
        // over a counter: that is said as it is always said)
        if !matches!(t, Topic::Alarm | Topic::Fear | Topic::Halt | Topic::Threat | Topic::Pain | Topic::Yield | Topic::Blood | Topic::Raiders | Topic::Price(..) | Topic::Bell | Topic::Shutting(_) | Topic::Report(_) | Topic::Arms(..) | Topic::Droid(..)) && self.finds_the_words(a.id, to, &text) {
            return;
        }
        let loud = match t { Topic::Alarm | Topic::Fear | Topic::Halt | Topic::Threat | Topic::Pain => 1.0, Topic::Pray => 0.2, Topic::Arms(k, _) => say::loud(*k), Topic::Droid(k, _) => clockwork::loud(*k), _ => 0.5 };
        self.speak(a, to, text, loud);
        if let Topic::Arms(k, x) = t {
            self.answer_back(a, to, *k, x);
        }
    }
    pub fn speak(&mut self, a: &mut Live, to: Id, text: String, loud: f32) {
        // (nobody talks to somebody of whom they do not know that they are there: `nest::unseen`)
        if to == PLAYER && self.overlooks_you(a.id) { return }
        // (out of a block of steel it comes as if from the next room)
        let loud = loud * self.soc.p(a.id).droid.as_ref().and_then(|d| d.block()).map_or(1.0, |q| q.lets_out());
        let secs = 0.9 + text.chars().count() as f32 * 0.052;
        a.say = Some(Line { text: text.clone(), to, t: 0.0, secs, loud });
        if to == PLAYER {
            let now = self.soc.clock.t;
            self.soc.p_mut(a.id).keep_word(now, Voice::Them, text.clone());
        }
        self.words_pass(a.id, to, &text, loud, Some(a.pos), crate::llm::agent::Via::Aloud);
        self.events.push(Event::Say { who: a.id, to, text, secs, loud });
        if loud > 0.8 {
            self.noises.push(Noise { at: a.pos, loud: 14.0, by: a.id, dire: false, plea: Plea::None });
        }
    }

    /// Taking turns.
    pub fn converse(&mut self, a: &mut Live, dt: f32) {
        let Some(mut c) = a.chat.clone() else { return };
        c.secs += dt;
        let Some(s) = self.shade(c.with).copied().filter(|s| (s.pos - a.pos).length() < 7.0 && !s.down) else {
            a.chat = None;
            a.act = Act::None;
            return;
        };
        self.face(a, yaw_of(s.pos - a.pos), dt);
        a.focus = Focus { at: s.eye, who: s.id, pull: 0.95, until: self.time + 0.3 };
        // speaking hands, listening heads
        if a.say.is_none() && a.act != Act::None && a.t > 2.2 {
            a.act = Act::None;
        }
        a.t += dt;
        if c.lead {
            c.next -= dt;
            if c.next <= 0.0 {
                if c.left == 0 || c.secs > 75.0 {
                    a.chat = None;
                    a.act = Act::None;
                    self.mail.push((c.with, Msg::ChatEnd));
                    self.parting(a, c.with, c.secs);
                    return;
                }
                if c.last.is_none() {
                    let own = self.brain.agents.on(a.id) || self.brain.agents.on(c.with);
                    if own || (a.pos - self.you.pos).length() < 15.0 {
                        self.brain.overhear(a.id, c.with);
                    }
                    // (what somebody says who has a model for a mind is worth waiting for, a little)
                    if own && c.secs < 14.0 && !self.brain.scripts.contains_key(&(a.id, c.with)) && self.brain.is_finding_out(a.id, c.with) {
                        c.next = 0.4;
                        a.chat = Some(c);
                        return;
                    }
                }
                if let Some((who, words)) = self.brain.scripts.get_mut(&(a.id, c.with)).and_then(|v| v.pop_front()) {
                    let n = words.chars().count();
                    if who == a.id {
                        self.speak(a, c.with, words, 0.5);
                        a.act = if a.rng.chance(0.6) { Act::Gesture } else { Act::Explain };
                    } else {
                        self.mail.push((c.with, Msg::Words { from: a.id, text: words }));
                        a.act = if a.rng.chance(0.5) { Act::Nod } else { Act::None };
                    }
                    a.t = 0.0;
                    c.next = 1.3 + n as f32 * 0.054;
                    c.last = Some(Topic::Small);
                    c.mine = who != a.id;
                    c.left = c.left.saturating_sub(1).max(1);
                    a.chat = Some(c);
                    return;
                }
                let t = match (&c.last, c.mine) {
                    (None, _) => Topic::Greet,
                    (Some(l), true) => if a.rng.chance(0.5) { talk::topic(&self.soc, a.id, c.with, &mut a.rng) } else { talk::reply(&self.soc, a.id, c.with, l, &mut a.rng) },
                    (Some(l), false) => talk::reply(&self.soc, c.with, a.id, l, &mut a.rng),
                };
                let mut t = if c.left == 1 { Topic::Bye } else { t };
                // somewhere in the middle of it: "if it's water you want..."
                if !c.told && c.left > 1 && c.last.is_some() && a.rng.chance(0.3) {
                    let (from, to) = if c.mine { (a.id, c.with) } else { (c.with, a.id) };
                    if let Some(tip) = self.soc.share(from, to) {
                        t = self.soc.put(&tip, a.pos.into());
                        c.told = true;
                    }
                }
                let text = if c.mine {
                    let x = self.soc.small_talk(a.id, c.with, &t, &mut a.rng);
                    let n = x.chars().count();
                    self.speak(a, c.with, x, 0.5);
                    a.act = gesture(&t, &mut a.rng);
                    a.t = 0.0;
                    n
                } else {
                    self.mail.push((c.with, Msg::Say { from: a.id, topic: t.clone(), secs: 0.0 }));
                    a.act = if a.rng.chance(0.55) { listen(&t, &mut a.rng) } else { Act::None };
                    a.t = 0.0;
                    34
                };
                c.next = 1.3 + text as f32 * 0.054;
                c.last = Some(t);
                c.mine = !c.mine;
                c.left -= 1;
            }
        } else if a.say.is_some() && a.act == Act::None {
            a.act = if a.rng.chance(0.5) { Act::Gesture } else { Act::Explain };
            a.t = 0.0;
        }
        a.chat = Some(c);
    }

    /// How it ends depends on how it went.
    fn parting(&mut self, a: &mut Live, with: Id, secs: f32) {
        let m = self.soc.meet(a.id, with, (secs * self.soc.pace / 60.0 * 2.0).max(0.2));
        let grown = self.soc.p(a.id).adult(&self.soc.clock) && self.soc.p(with).adult(&self.soc.clock);
        let near = self.shade(with).map(|s| s.pos);
        if m.quarrel {
            a.feel("anger", 0.5);
            a.play(Act::Point, 1.4);
            self.utter(a, with, &Topic::Insult);
            self.mail.push((with, Msg::Say { from: a.id, topic: Topic::Insult, secs: 0.0 }));
            let hot = self.soc.p_mut(a.id).pheno().temper.aggro + a.heat.anger > 1.2;
            if hot && grown {
                a.react = React::Fight { foe: with, t: 0.0 };
            }
        } else if (m.engaged || m.kiss) && grown {
            a.feel("love", 0.6);
            a.feel("joy", 0.5);
            a.plan.push_front(Step::Do { act: Act::Hug, secs: 3.0, at: near.map(|p| p + Vec3::Y * 1.1) });
            a.t = 0.0;
        } else if m.warm[0] > 0.02 {
            a.feel("joy", 0.2);
            a.play(if m.warm[0] > 0.05 { Act::Wave } else { Act::Nod }, 1.0);
            a.t = 0.0;
        }
    }

    // ------------------------------------------------------------- the body overrules

    pub fn respond(&mut self, a: &mut Live, dt: f32) -> Vec3 {
        let mut want = Vec3::ZERO;
        match a.react {
            React::None => {}
            React::Startle { t } => {
                a.act = Act::Recoil;
                a.react = if t - dt <= 0.0 { a.act = Act::None; React::None } else { React::Startle { t: t - dt } };
            }
            React::Gawk { at, who, t } => {
                let at = self.shade(who).map_or(at, |s| s.pos);
                self.face(a, yaw_of(at - a.pos), dt);
                a.focus = Focus { at: at + Vec3::Y, who, pull: 1.2, until: self.time + 0.3 };
                a.act = if a.heat.fear > 0.5 { Act::CoverUp } else { Act::None };
                a.react = if t - dt <= 0.0 { a.act = Act::None; React::None } else { React::Gawk { at, who, t: t - dt } };
            }
            React::Flee { from, t } => {
                let from = self.near(from, 6.0).find(|s| s.kind == Being::Machine || s.drawn).map_or(from, |s| s.pos);
                a.act = Act::None;
                a.hold = [0; 2];
                let away = a.pos - from;
                let d = away.length();
                if t - dt <= 0.0 || d > 42.0 {
                    a.react = if a.heat.fear > 0.55 && a.rng.chance(0.5) { React::Cower { t: 5.0 } } else { React::None };
                    a.halt();
                    return want;
                }
                // home if it is that way, else simply away
                let home = self.soc.p(a.id).home.map(|h| Vec3::from(self.soc.entry((h.town, h.lot))));
                let to = home.filter(|h| (*h - from).length() > (a.pos - from).length() + 4.0 && (*h - a.pos).length() < 70.0).unwrap_or_else(|| {
                    let k = (self.time / 3.0).floor() + a.id as f32;
                    let side = (k * 2.4).sin() * 0.6;
                    let v = Vec3::new(away.x, 0.0, away.z).normalize_or(Vec3::X);
                    a.pos + (v + Vec3::new(-v.z, 0.0, v.x) * side) * 16.0
                });
                match self.go(a, to, 2.0, Pace::Run, dt) {
                    Reach::Going(v) => {
                        want = v;
                        a.react = React::Flee { from, t: t - dt };
                    }
                    Reach::There => a.react = React::Cower { t: 4.0 },
                    Reach::Cannot => {
                        a.halt();
                        a.react = React::Cower { t: 4.0 };
                    }
                }
            }
            React::Cower { t } => {
                a.stance = Stance::Floor;
                a.act = Act::Cower;
                if t - dt <= 0.0 {
                    a.stance = Stance::Stand;
                    a.act = Act::None;
                    a.react = React::None;
                } else {
                    a.react = React::Cower { t: t - dt };
                }
            }
            React::Yield { to, t } => {
                a.act = Act::HandsUp;
                a.drawn = false;
                if let Some(s) = self.shade(to) {
                    let y = yaw_of(s.pos - a.pos);
                    self.turn(a, y, dt);
                }
                a.react = if t - dt <= 0.0 { a.act = Act::None; React::Flee { from: self.shade(to).map_or(a.pos, |s| s.pos), t: 6.0 } } else { React::Yield { to, t: t - dt } };
            }
            React::Fight { foe, t } => want = self.fight(a, foe, t, dt, false),
            React::Arrest { who, t } => want = self.fight(a, who, t, dt, true),
            React::Shield { who, from, t } => want = self.stands_between(a, who, from, t, dt),
            React::Help { who, t } => {
                let Some(s) = self.shade(who).copied() else {
                    a.react = React::None;
                    return want;
                };
                let d = s.pos - a.pos;
                if d.length() > 1.15 {
                    match self.go(a, s.pos, 1.0, Pace::Run, dt) {
                        Reach::Going(v) => want = v,
                        Reach::There => {}
                        Reach::Cannot => a.react = React::None,
                    }
                    if t > 14.0 {
                        a.react = React::None;
                    }
                } else {
                    a.halt();
                    self.turn(a, yaw_of(d), dt);
                    a.stance = if s.down { Stance::Kneel } else { Stance::Stand };
                    a.act = Act::Sew;
                    a.tgt = Some(s.pos + Vec3::Y * if s.down { 0.3 } else { 1.0 });
                    a.sub += dt;
                    if a.sub > 5.0 {
                        a.sub = 0.0;
                        let k = self.soc.p(a.id).skill(Skill::Medicine) + if matches!(self.soc.p(a.id).role, Role::Medic | Role::Nurse) { 0.2 } else { 0.0 };
                        if self.soc.p(who).made() { self.kneels_by(who, a.id) } else { self.soc.mend(who, a.id, k) }
                        a.stance = Stance::Stand;
                        a.act = Act::None;
                        a.tgt = None;
                        a.react = React::None;
                    }
                }
                if let React::Help { who, .. } = a.react {
                    a.react = React::Help { who, t: t + dt };
                }
            }
            React::Down { t } => {
                self.slump(a);
                a.stance = Stance::Down;
                a.act = Act::None;
                a.hold = [0; 2];
                a.drawn = false;
                let ok = self.soc.p(a.id).body.conscious();
                a.react = if t - dt <= 0.0 && ok { a.stance = Stance::Stand; self.up_again(a) } else { React::Down { t: (t - dt).max(0.0) } };
            }
            React::Held { by } => {
                if let Some(s) = self.shade(by).copied() {
                    if !a.anchored {
                        self.turn(a, yaw_of(s.pos - a.pos), dt);
                    }
                }
                if a.say.is_none() && matches!(a.act, Act::Gesture | Act::Explain) {
                    a.act = Act::None;
                }
            }
            React::Follow { who } => {
                if let Some(v) = self.fall_in(a, who, dt) {
                    // into whatever the other has got into
                    return v;
                }
                let Some(s) = self.shade(who).copied() else { return want };
                let d = s.pos - a.pos;
                let l = Vec3::new(d.x, 0.0, d.z).length();
                // take up whatever fight the one they follow is in
                let foe = self.near(s.pos, 18.0).find(|q| q.foe == who || q.kind == Being::Machine).map(|q| q.id);
                if let Some(f) = foe.filter(|f| *f != a.id) {
                    if self.soc.p(a.id).skill(Skill::Fight) > 0.2 && self.soc.may_strike(a.id, f) {
                        want = self.fight(a, f, 1.0, dt, false);
                        a.react = React::Follow { who };
                        return want;
                    }
                }
                a.act = Act::None;
                if l > 2.6 {
                    let pace = if l > 9.0 || s.vel.length() > 2.6 { Pace::Run } else if l > 4.5 { Pace::Brisk } else { Pace::Walk };
                    match self.go(a, s.pos - d.normalize_or_zero() * 1.7, 0.8, if s.sneak && l < 9.0 { Pace::Sneak } else { pace }, dt) {
                        Reach::Going(v) => want = v,
                        _ => a.halt(),
                    }
                } else {
                    a.stance = if s.sneak { Stance::Crouch } else { Stance::Stand };
                    self.fidget(a, dt);
                    self.goes_on_by_itself(a);
                }
            }
        }
        want
    }

    // ------------------------------------------------------------- being there

    /// Spend the time an errand is for.
    pub fn stay(&mut self, a: &mut Live, k: Stay, dt: f32) -> Vec3 {
        let mut want = Vec3::ZERO;
        a.sub -= dt;
        // (whoever is on the staff of a scrap works has a lever: `mill::crew`)
        if !matches!(k, Stay::Bed) {
            if let Some(v) = self.at_the_lever(a, dt) {
                return v;
            }
        }
        if matches!(k, Stay::Serve | Stay::Bench | Stay::Mill | Stay::Teach | Stay::Tend) {
            self.last_orders(a);
        }
        match k {
            Stay::Duty => return self.at_their_duty(a, dt),
            Stay::Bed => {
                a.act = Act::None;
                if a.stance == Stance::Sit {
                    a.stance = Stance::Lie;
                }
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(25.0, 70.0);
                    a.stance = if a.rng.chance(0.5) { Stance::Side } else { Stance::Lie };
                    self.tosses(a);
                }
            }
            Stay::Bench => {
                // (whoever has somebody lying there is over there with them)
                if let Some(v) = self.fitting(a, dt) {
                    return v;
                }
                let e = self.soc.errands[a.id as usize].clone();
                let mut spot = e.as_ref().and_then(|e| e.lot.and_then(|l| self.soc.spot(l, e.spot)).copied());
                if let Some(e) = e.as_ref().filter(|e| e.lot.is_none() && e.goal == Goal::Work) {
                    let c = Vec3::from(e.to).floor().as_ivec3();
                    let b = self.store.get(c.x, c.y, c.z).map_or(0, crate::world::block::id);
                    spot = Some(crate::civ::town::Spot { at: e.to, dir: 0, what: SpotKind::Bench(b), room: "workshop", unit: 0 });
                }
                if a.sub <= 0.0 {
                    let bench = spot.map_or(0, |s| if let SpotKind::Bench(b) = s.what { b } else { 0 });
                    if a.act != Act::None && a.rng.chance(0.35) {
                        a.act = Act::None;
                        a.tgt = None;
                        a.sub = a.rng.range(1.2, 3.0);
                        if a.rng.chance(0.25) {
                            a.act = Act::WipeBrow;
                            a.sub = 1.5;
                        }
                    } else {
                        a.act = labour_act(bench, self.soc.p(a.id).role, &mut a.rng);
                        a.tgt = spot.map(|s| Vec3::from(s.at) + Vec3::Y * 0.98);
                        a.sub = a.rng.range(5.0, 14.0);
                        a.rate = a.rng.range(0.85, 1.15);
                        a.hold[1] = tool_for(a.act);
                    }
                }
                if let Some(s) = spot {
                    self.turn(a, yaw_of(Vec3::from(s.at) - a.pos), dt);
                }
                self.clang(a);
            }
            Stay::Serve => {
                let e = self.soc.errands[a.id as usize].clone();
                let spot = e.and_then(|e| e.lot.and_then(|l| self.soc.spot(l, e.spot)).copied());
                // eyes on the door, a word for whoever comes
                let me = a.pos;
                let guest = self.near(me, 4.2).filter(|s| s.id != a.id && !s.head && s.vel.length() < 0.6 && !matches!(s.stance, Stance::Sit | Stance::Lie)).min_by(|x, y| (x.pos - me).length().total_cmp(&(y.pos - me).length())).copied();
                if let Some(g) = guest {
                    self.turn(a, yaw_of(g.pos - a.pos), dt);
                    let now = self.soc.clock.t;
                    if a.say.is_none() && now - a.met.get(&g.id).copied().unwrap_or(-1e9) > 45.0 {
                        a.met.insert(g.id, now);
                        self.utter(a, g.id, &Topic::Sell);
                        a.act = Act::Gesture;
                        a.sub = 2.2;
                    }
                } else if let Some(s) = spot {
                    self.turn(a, yaw_of(Vec3::from(s.at) - a.pos), dt);
                }
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(3.0, 9.0);
                    a.act = *a.rng.pick(&[Act::None, Act::None, Act::Scrub, Act::LookAround, Act::HandsOnHips, Act::Write, Act::CrossArms, Act::Pour]);
                    a.tgt = spot.filter(|_| matches!(a.act, Act::Scrub | Act::Write | Act::Pour)).map(|s| Vec3::from(s.at) + Vec3::Y);
                }
            }
            Stay::Seat => {
                let item = a.hold[1];
                let kind = item::prop_of(item).map(|k| props::DEFS[k as usize].what);
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(4.0, 11.0);
                    a.act = match kind {
                        Some(Use::Eat(_)) => Act::Eat,
                        Some(Use::Drink(..)) => if a.rng.chance(0.55) { Act::Drink } else { Act::None },
                        Some(Use::Read(_)) => Act::Read,
                        _ => *a.rng.pick(&[Act::None, Act::None, Act::Think, Act::LookAround, Act::Yawn]),
                    };
                    if a.act == Act::Drink {
                        a.sub = 2.6;
                    }
                    // plates empty in the end
                    if matches!(kind, Some(Use::Eat(_))) && a.t > 40.0 {
                        a.hold[1] = 0;
                    }
                    // company at the table
                    if a.act == Act::None && a.rng.chance(0.4) {
                        let me = a.pos;
                        let w = self.near(me, 2.4).find(|s| s.id != a.id && s.id != PLAYER && s.kind == Being::Person && s.stance == Stance::Sit).map(|s| s.id);
                        if let Some(w) = w {
                            a.plan.push_front(Step::Talk { who: w, turns: 4 });
                            a.t = 0.0;
                        }
                    }
                    // sat long enough: there is something else in the room
                    if a.t > 24.0 && a.hold == [0; 2] && a.plan.len() < 3 && a.rng.chance(0.35) {
                        if let Some(q) = self.diversion(a, 6.0, |u| !matches!(u, Use::Sit(_) | Use::Sleep(_) | Use::Hide)) {
                            if a.anchored {
                                let (at, yaw, h) = (a.pos, a.bearing, a.seat);
                                a.plan.push_front(Step::Sit { at, yaw, h });
                                a.plan.push_front(Step::Go { to: at, ok: 1.3, pace: Pace::Walk });
                                self.dismount(a);
                            }
                            self.take_up(a, &q);
                            return want;
                        }
                    }
                }
            }
            Stay::Mill | Stay::Patrol | Stay::Field => {
                let field = k == Stay::Field;
                // whoever digs or fells for a living has a real place to do it, if there is one
                if field {
                    if let Some(v) = self.hew_on(a, dt) {
                        return v;
                    }
                }
                if !field && self.give_room(a) {
                    return want;
                }
                if k == Stay::Patrol && a.goal.is_none() && a.sub <= 0.0 && a.rng.chance(0.7) && self.next_door(a) {
                    a.sub = a.rng.range(3.0, 7.0);
                    return want;
                }
                if k == Stay::Mill && a.sub <= 0.0 && a.goal.is_none() && a.rng.chance(0.5) {
                    // rather than wander about: what is there to do here?
                    if let Some(q) = self.diversion(a, 7.0, |u| !matches!(u, Use::Sleep(_))) {
                        a.sub = a.rng.range(4.0, 9.0);
                        self.take_up(a, &q);
                        return want;
                    }
                }
                if a.sub <= 0.0 && a.goal.is_none() {
                    let e = self.soc.errands[a.id as usize].clone();
                    let home = e.as_ref().map_or(a.pos, |e| Vec3::from(e.to));
                    let r = if k == Stay::Patrol { 34.0 } else if field { 9.0 } else { 6.0 };
                    let w = a.rng.f32() * std::f32::consts::TAU;
                    let d = a.rng.range(2.0, r);
                    let to = home + Vec3::new(w.cos(), 0.0, w.sin()) * d;
                    // not into the thick of it, unless that is what they like
                    let warm = self.soc.social(a.id).warm;
                    let all: Vec<Vec3> = self.near(to, 5.0).filter(|s| s.id != a.id && !s.head).map(|s| s.pos).collect();
                    let press = |q: Vec3| all.iter().map(|p| (1.0 - (*p - q).length() / 3.0).max(0.0)).sum::<f32>() * (1.4 - 1.5 * warm).max(0.15);
                    let q = self.step_off(Vec3::new(to.x, home.y, to.z), 2, |q| (q - to).length() + press(q) * 2.0);
                    if let Some(q) = q.filter(|q| self.handy(a, *q, if k == Stay::Patrol { 3000 } else { 500 })) {
                        a.far.clear();
                        a.goal = None;
                        a.tgt = None;
                        a.act = Act::None;
                        a.felt.retain(|f| f.t < 3.0);
                        a.plan.push_front(Step::Go { to: q, ok: 0.7, pace: if k == Stay::Patrol { Pace::Walk } else { Pace::Stroll } });
                        a.t = 0.0;
                    }
                    a.sub = a.rng.range(6.0, 16.0);
                } else if field {
                    if a.act == Act::None {
                        let role = self.soc.p(a.id).role;
                        a.act = labour_act(0, role, &mut a.rng);
                        a.hold[1] = tool_for(a.act);
                        a.tgt = Some(a.pos + dir_of(a.yaw) * 0.7);
                    }
                    self.clang(a);
                } else {
                    self.fidget(a, dt);
                    self.strike_up(a, 0.012);
                }
            }
            Stay::Pray => {
                a.stance = Stance::Kneel;
                a.act = Act::Pray;
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(12.0, 30.0);
                    if a.rng.chance(0.3) {
                        self.utter(a, 0, &Topic::Pray);
                    }
                }
            }
            Stay::Dance => {
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(6.0, 16.0);
                    a.act = *a.rng.pick(&[Act::Dance, Act::Groove, Act::Dance, Act::Clap, Act::Cheer]);
                    a.yaw += a.rng.range(-0.8, 0.8);
                    a.feel("joy", 0.2);
                }
            }
            Stay::Watch => {
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(3.0, 9.0);
                    a.act = *a.rng.pick(&[Act::None, Act::None, Act::None, Act::Clap, Act::Laugh]);
                }
            }
            Stay::Study => {
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(5.0, 12.0);
                    a.act = *a.rng.pick(&[Act::Write, Act::Read, Act::Think, Act::None, Act::Yawn]);
                    a.hold[1] = if a.act == Act::Read { goods(p::BOOK) } else { 0 };
                }
            }
            Stay::Teach => {
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(4.0, 10.0);
                    let role = self.soc.p(a.id).role;
                    a.act = match role { Role::Minstrel => Act::Strum, Role::Actor => *a.rng.pick(&[Act::Bow, Act::Gesture, Act::Explain, Act::Point]), Role::Priest => *a.rng.pick(&[Act::Pray, Act::Explain, Act::Read]), _ => *a.rng.pick(&[Act::Explain, Act::Point, Act::Read, Act::Gesture]) };
                    a.hold[1] = match a.act { Act::Strum => goods(p::GUITAR), Act::Read => goods(p::BOOK), _ => 0 };
                }
            }
            Stay::Play => {
                // tag: run at whoever is nearest, then away
                let me = a.pos;
                if a.sub <= 0.0 && a.rng.chance(0.3) {
                    // or the swings, if they are free
                    if let Some(q) = self.diversion(a, 14.0, |u| matches!(u, Use::Play(_) | Use::Music(_))) {
                        self.take_up(a, &q);
                        return want;
                    }
                }
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(2.0, 5.0);
                    a.halt();
                    a.act = Act::None;
                    if a.rng.chance(0.3) {
                        a.act = *a.rng.pick(&[Act::Cheer, Act::Laugh, Act::Clap, Act::Wave]);
                    }
                    let e = self.soc.errands[a.id as usize].as_ref().map_or(me, |e| Vec3::from(e.to));
                    let mate = self.near(me, 14.0).filter(|s| s.id != a.id && !s.head && s.tall < 1.5).map(|s| s.pos).next();
                    let w = a.rng.f32() * std::f32::consts::TAU;
                    a.goal = None;
                    a.tgt = Some(mate.filter(|_| a.rng.chance(0.6)).unwrap_or(e + Vec3::new(w.cos(), 0.0, w.sin()) * a.rng.range(2.0, 8.0)));
                }
                if let Some(t) = a.tgt.filter(|_| a.act != Act::None && !self.soc.p(a.id).made()) {
                    // (one waves to somebody with one's face to them)
                    self.turn(a, yaw_of(t - me), dt);
                }
                if a.act == Act::None {
                    if let Some(t) = a.tgt {
                        match self.go(a, t, 1.0, Pace::Run, dt) {
                            Reach::Going(v) => want = v * 0.85,
                            _ => a.sub = a.sub.min(0.4),
                        }
                    }
                }
            }
            Stay::Hide => {
                a.stance = Stance::Floor;
                a.act = if a.heat.fear + self.soc.p(a.id).mood.fear > 0.6 { Act::Cower } else { Act::HugSelf };
            }
            Stay::Build => return self.build_on(a, dt),
            Stay::Tend => return self.at_its_work(a, dt),
            Stay::Charge => self.takes_current(a, dt),
            Stay::Busk => self.busk(a),
            Stay::Outside => self.stand_outside(a, dt),
            Stay::Beg => {
                a.stance = Stance::Floor;
                let me = a.pos;
                let by = self.near(me, 5.0).find(|s| s.id != a.id && s.vel.length() > 0.4).map(|s| s.id);
                a.act = if by.is_some() { Act::Gesture } else { Act::HugSelf };
                if let Some(b) = by.filter(|_| a.sub <= 0.0) {
                    a.sub = a.rng.range(7.0, 16.0);
                    self.utter(a, b, &Topic::Beg);
                }
            }
            Stay::Mourn => {
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(6.0, 14.0);
                    let g = self.soc.p(a.id).mood.grief;
                    a.act = if a.rng.chance(g) { Act::Cry } else { *a.rng.pick(&[Act::None, Act::Pray, Act::HugSelf]) };
                }
            }
            Stay::Still => {
                if !self.give_room(a) {
                    self.fidget(a, dt);
                }
            }
            Stay::Alone => {
                a.stance = Stance::Floor;
                if a.sub <= 0.0 {
                    a.sub = a.rng.range(6.0, 16.0);
                    let bookish = self.soc.p(a.id).has_tag("bookish");
                    a.act = *a.rng.pick(if bookish { &[Act::Read, Act::Read, Act::None, Act::Think] } else { &[Act::None, Act::Think, Act::HugSelf, Act::LookAround, Act::Sigh] });
                    a.hold[1] = if a.act == Act::Read { goods(p::BOOK) } else { 0 };
                }
                // found again. Up, and somewhere else
                let me = a.pos;
                if a.t > 5.0 && self.near(me, 7.0).any(|s| s.id != a.id && !s.head && matches!(s.kind, Being::Person | Being::You) && a.seen.iter().any(|q| q.id == s.id && q.t < 1.0)) && self.soc.p(a.id).crowded > 0.45 && a.rng.chance(dt * 0.4) {
                    a.feel("anger", 0.15);
                    a.hold = [0; 2];
                    if let Some(q) = self.hideaway(a, me) {
                        a.stance = Stance::Stand;
                        a.act = Act::None;
                        a.plan.push_front(Step::Go { to: q, ok: 0.8, pace: Pace::Walk });
                        a.t = 0.0;
                    }
                }
            }
        }
        want
    }

    /// Now and then, someone with time on their hands speaks to whoever is standing near.
    pub(super) fn strike_up(&mut self, a: &mut Live, chance: f32) {
        // whoever has had enough of people does not go looking for another
        let q = self.soc.p(a.id);
        if a.chat.is_some() || !a.rng.chance(chance * (1.5 - 1.6 * q.crowded).max(0.0) * (1.3 - q.need.company)) || q.need.company > 0.92 {
            return;
        }
        let me = a.pos;
        let c: Vec<Id> = self.near(me, 7.0).filter(|s| s.id != a.id && s.kind == Being::Person && s.vel.length() < 1.0 && !s.down).map(|s| s.id).filter(|i| self.soc.worth_a_word(a.id, *i)).collect();
        let w = c.into_iter().filter(|i| self.soc.p(a.id).tie(*i).map_or(a.rng.chance(0.2), |t| t.like > -0.1)).next();
        if let Some(w) = w {
            a.plan.push_front(Step::Talk { who: w, turns: 4 + a.rng.below(5) as u8 });
            a.t = 0.0;
        }
    }

    /// The small business of having a body with nothing to do.
    pub(super) fn fidget(&mut self, a: &mut Live, _dt: f32) {
        if a.sub > 0.0 {
            return;
        }
        a.sub = a.rng.range(2.5, 7.0);
        if a.act != Act::None {
            a.act = Act::None;
            return;
        }
        if let Some((act, secs)) = self.at_its_own_hands(a) {
            (a.act, a.sub) = (act, secs);
            return;
        }
        let q = self.soc.p(a.id);
        let ill = q.body.ill;
        let m = &q.mood;
        let w: [(Act, f32); 16] = [
            (Act::None, 3.0),
            (Act::LookAround, 1.4),
            (Act::HandOnHip, if q.male { 0.3 } else { 1.0 }),
            (Act::HandsOnHips, 0.6),
            (Act::CrossArms, 0.6 + m.anger),
            (Act::Think, 0.5),
            (Act::FixHair, 0.5),
            (Act::CheckNails, if q.has_tag("vain") { 1.2 } else { 0.15 }),
            (Act::ScratchHead, 0.4),
            (Act::Stretch, 0.35 + (0.4 - q.need.comfort).max(0.0) * 2.0),
            (Act::Yawn, (0.5 - q.need.sleep).max(0.0) * 4.0),
            (Act::HugSelf, (self.soc.cold - 0.55).max(0.0) * 5.0 + m.sadness),
            (Act::WipeBrow, (0.2 - self.soc.cold).max(0.0) * 6.0),
            (Act::Cough, ill * 5.0),
            (Act::Phone, if q.bag.count(HANDSET) > 0 { 1.2 } else { 0.0 }),
            (Act::Shade, if self.soc.clock.sun_height() > 0.7 && self.soc.rain < 0.1 { 0.4 } else { 0.0 }),
        ];
        let k: Vec<f32> = w.iter().map(|x| x.1).collect();
        a.act = w[a.rng.weighted(&k)].0;
        a.hold[1] = if a.act == Act::Phone { HANDSET } else { 0 };
    }

    /// Work can be heard down the street.
    pub(super) fn clang(&mut self, a: &mut Live) {
        let n = match a.act { Act::Hammer => "hammer", Act::Saw => "saw", Act::Mine => "pick", Act::Dig | Act::Hoe => "dig", Act::Swing => "chop", Act::Chop => "knife", _ => return };
        let beat = match a.act { Act::Hammer | Act::Saw => 0.9, Act::Chop => 0.56, _ => 1.25 };
        a.air_t += 0.05;
        if a.air_t >= beat {
            a.air_t = 0.0;
            self.events.push(Event::Sound { name: n, at: a.pos + Vec3::Y, loud: 0.5 });
            self.works_by_night(a, n);
        }
    }

    /// Is there anywhere at all this person can be from here? For the overlay.
    pub fn goal_of(&self, id: Id) -> Option<Goal> {
        self.soc.errands.get(id as usize)?.as_ref().map(|e| e.goal)
    }
}

/// Which side of someone a touch came from.
fn side_part(a: &Live, from: Vec3) -> super::med::Part {
    use super::med::Part;
    let d = from - a.pos;
    let right = Vec3::new(a.yaw.cos(), 0.0, -a.yaw.sin());
    let s = d.dot(right);
    if s > 0.12 { Part::UpArmR } else if s < -0.12 { Part::UpArmL } else { Part::Chest }
}

fn gesture(t: &Topic, r: &mut crate::rng::Rng) -> Act {
    match t {
        Topic::Greet => Act::Wave,
        Topic::Bye => Act::Wave,
        Topic::Insult | Topic::Threat => Act::Point,
        Topic::Laugh | Topic::Joke => Act::Laugh,
        Topic::Feeling | Topic::Need => *r.pick(&[Act::Shrug, Act::HugSelf, Act::Gesture]),
        Topic::Refuse => Act::ShakeHead,
        Topic::Agree | Topic::Thanks | Topic::Noted(_) => Act::Nod,
        Topic::Flirt => *r.pick(&[Act::FixHair, Act::Giggle, Act::Gesture]),
        Topic::Comfort => Act::HoldHands,
        Topic::Dream | Topic::Tale(_) => Act::Explain,
        Topic::Where(..) | Topic::Avoid(_) | Topic::Sight(..) => Act::Point,
        Topic::Arms(k, _) => say::gesture(*k, r),
        Topic::Droid(k, seat) => clockwork::gesture(*k, *seat, r),
        _ => *r.pick(&[Act::Gesture, Act::Explain, Act::HandOnHip, Act::Gesture]),
    }
}
fn listen(t: &Topic, r: &mut crate::rng::Rng) -> Act {
    match t {
        Topic::Joke => Act::Laugh,
        Topic::Tale(m) if m.feel < -0.5 => Act::ShakeHead,
        Topic::Insult => Act::CrossArms,
        Topic::Arms(k, _) if say::listen(*k).is_some() => say::listen(*k).unwrap_or(Act::Nod),
        _ => *r.pick(&[Act::Nod, Act::Nod, Act::Think, Act::CrossArms, Act::HandOnHip]),
    }
}

/// What the hands do at each bench.
pub fn labour_act(bench: Id16, role: Role, r: &mut crate::rng::Rng) -> Act {
    let v: &[Act] = match bench {
        ST_WORKBENCH => &[Act::Hammer, Act::Saw, Act::Operate],
        ST_FORGE => &[Act::Operate, Act::Push, Act::Hammer],
        ST_ANVIL => &[Act::Hammer],
        ST_OVEN => &[Act::Knead, Act::Place, Act::Knead],
        ST_STOVE => &[Act::Stir, Act::Chop, Act::Pour],
        ST_BUTCHER => &[Act::Chop],
        ST_LOOM => &[Act::Operate, Act::Sew],
        ST_SEWING | ST_JEWELER | ST_BARBER | ST_SURGERY => &[Act::Sew],
        ST_WHEEL => &[Act::Knead],
        ST_KILN => &[Act::Place, Act::Operate],
        ST_SAW => &[Act::Saw],
        ST_TANNER => &[Act::Scrub],
        ST_BREWER => &[Act::Stir, Act::Pour],
        ST_CHEESE | ST_MILL => &[Act::Push, Act::Operate],
        ST_APOTHECARY | ST_LAB => &[Act::Stir, Act::Pour, Act::Write],
        ST_DESK | ST_GUARD => &[Act::Write],
        ST_TERMINAL => &[Act::Type],
        ST_LECTERN => &[Act::Explain, Act::Read],
        ST_ALTAR => &[Act::Pray],
        ST_STAGE => &[Act::Strum],
        ST_BEEHIVE | ST_COOP => &[Act::Gather],
        ST_TROUGH => &[Act::Pour, Act::Milk],
        ST_COMPOST => &[Act::Dig],
        ST_PRESS | ST_GENERATOR | ST_VAULT | ST_LEVER => &[Act::Operate],
        _ => match role {
            Role::Farmer => &[Act::Hoe, Act::Sow, Act::Gather, Act::Water],
            Role::Miner => &[Act::Mine, Act::Dig],
            Role::Woodcutter => &[Act::Swing],
            Role::Mason => &[Act::Hammer, Act::Mine],
            Role::Gardener => &[Act::Water, Act::Gather, Act::Dig],
            Role::Fisher | Role::Sailor => &[Act::Fish],
            Role::Herder => &[Act::Milk, Act::Gather, Act::Pour],
            Role::Gravedigger => &[Act::Dig],
            Role::Caretaker | Role::Servant | Role::Waiter | Role::Porter => &[Act::Sweep, Act::Scrub, Act::Carry],
            Role::Painter => &[Act::Paint],
            Role::Gladiator | Role::Trainer | Role::Soldier => &[Act::Punch, Act::Guard, Act::Slash],
            Role::Hunter | Role::Explorer | Role::Wanderer => &[Act::Gather, Act::LookAround],
            _ => &[Act::Operate, Act::LookAround],
        },
    };
    *r.pick(v)
}
type Id16 = crate::world::block::Id;

pub(super) fn tool_for(a: Act) -> u16 {
    match a {
        Act::Hammer => HAMMER,
        Act::Saw => SAW,
        Act::Mine => PICKAXE,
        Act::Dig => SHOVEL,
        Act::Hoe => HOE,
        Act::Swing => AXE,
        Act::Chop => CLEAVER,
        Act::Fish => ROD,
        Act::Sew => NEEDLE,
        Act::Sweep => goods(p::BROOM),
        Act::Water => goods(p::WATERING_CAN),
        Act::Strum => goods(p::GUITAR),
        _ => 0,
    }
}

/// Buildings whose doors are open to anyone at any hour.
pub fn public(a: u16) -> bool {
    matches!(kin(a), PARK | GRAVEYARD | WELLHOUSE | MONUMENT | PLAYGROUND | SHRINE | CHAPEL | CATHEDRAL | TEMPLE | STATION | GATEHOUSE | TOILETS | WATCH_HOUSE | HOSPITAL | CLINIC)
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    fn somebody(st: &Stage, made: bool) -> Id {
        let clock = st.soc.clock;
        (20..20000).find(|i| { let p = st.soc.p(*i); p.alive() && p.made() == made && p.adult(&clock) && p.body.gait() > 0.9 }).expect("somebody")
    }
    /// What lies right under their nose, or a little behind that, they look at as far as a chin goes down, and what is straight over them as far as it goes up.
    #[test]
    fn nobody_looks_through_their_own_chin() {
        let mut st = Stage::new(world(5), floor());
        let id = somebody(&st, false);
        for (at, up) in [(Vec3::new(4.5, 64.0, 4.45), false), (Vec3::new(4.55, 64.9, 4.75), false), (Vec3::new(4.5, 70.0, 4.6), true)] {
            let mut a = Live::new(id, Vec3::new(4.5, 64.0, 4.5), 0.0, 1.7, 3);
            for _ in 0..60 {
                st.time += 0.05;
                a.focus = Focus { at, who: 0, pull: 0.3, until: st.time + 1.0 };
                st.attend(&mut a, 0.05, false);
            }
            let (tip, tips) = (a.look().y.asin(), tips(Stance::Stand));
            assert!((tips[0] - 0.01..tips[1] + 0.01).contains(&tip) && (tip > 0.0) == up && tip.abs() > 0.8 && round(&a) < ROUND + 0.01, "{at}: {tip}, and {} round", round(&a));
        }
    }

    /// How far round from where they are turned they look.
    fn round(a: &Live) -> f32 {
        wrap(yaw_of(a.gaze - a.eye()) - a.yaw).abs()
    }

    /// There is somebody behind them whom they would dearly like to keep an eye on. On the way somewhere they look where they are going; on a chair as well, or over their shoulder as far as a neck
    /// goes; and whoever just stands there turns round. Nobody looks through the back of their own head. (Whoever was made has a neck of their own.)
    #[test]
    fn nobody_looks_out_of_the_back_of_their_head() {
        let mut st = Stage::new(world(5), floor());
        let (one, made) = (somebody(&st, false), somebody(&st, true));
        let other = (one + 1..20000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() }).expect("another");
        let mut go = |st: &mut Stage, id: Id, vel: f32, sits: bool| {
            let now = st.soc.clock.t;
            st.soc.p_mut(id).tie_mut(other, now).fear = 1.0;
            let mut a = Live::new(id, Vec3::new(4.5, 64.0, 4.5), 0.0, 1.7, 3);
            (a.vel, a.anchored) = (Vec3::new(0.0, 0.0, -vel), sits);
            if sits { a.stance = Stance::Sit; }
            let at = Vec3::new(5.5, 65.5, 10.5);
            let (mut most, mut ahead) = (0.0f32, 0);
            for _ in 0..400 {
                st.time += 0.05;
                a.seen = vec![Seen { id: other, at, sure: 1.0, clear: 1.0, t: 0.0 }];
                st.attend(&mut a, 0.05, false);
                most = most.max(round(&a));
                ahead += (round(&a) < 1.2) as i32;
            }
            (most, ahead, wrap(yaw_of(at - a.pos) - a.yaw).abs())
        };
        for (what, vel, sits) in [("walking", 1.3, false), ("sitting", 0.0, true)] {
            let (most, ahead, _) = go(&mut st, one, vel, sits);
            assert!(most < ROUND + 0.01, "{what}: {most}");
            assert!(ahead > 380, "{what}: looked ahead of them {ahead} times of 400");
        }
        let (most, _, left) = go(&mut st, one, 0.0, false);
        assert!(most < ROUND + 0.01 && left < 1.3, "standing: {most}, and still {left} to go");
        let (most, ..) = go(&mut st, made, 1.3, false);
        assert!(most > ROUND + 0.5, "one of the others: {most}");
    }

    /// Whoever is ashamed looks at the floor beside one, and does not see one's face; and whoever has nothing to be ashamed of looks one in the eye.
    #[test]
    fn shame_cannot_meet_anybodys_eye() {
        let mut st = Stage::new(world(5), floor());
        let id = somebody(&st, false);
        for (shame, least, most) in [(0.0, 0.0, 0.08), (1.0, 0.45, 1.1)] {
            let p = st.soc.p_mut(id);
            p.mood = Default::default();
            p.mood.shame = shame;
            let mut a = Live::new(id, Vec3::new(4.5, 64.0, 4.5), 0.0, 1.7, 3);
            a.heat.shame = shame;
            let face = Vec3::new(4.5, 65.5, 2.0);
            for _ in 0..60 {
                st.time += 0.05;
                a.focus = Focus { at: face, who: 0, pull: 1.0, until: st.time + 1.0 };
                st.attend(&mut a, 0.05, false);
            }
            let off = a.look().angle_between(face - a.eye());
            assert!((least..most).contains(&off), "with {shame} of it they look {off} past one's face");
            assert!(shame == 0.0 || a.look().y < -0.25, "{}", a.look());
        }
    }
}
