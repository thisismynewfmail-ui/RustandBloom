//! How animals get about: on feet that look where they are going, on wings that carry and settle, in
//! water that they do not leave; each keeping its distance from its neighbours, going the way they go,
//! and not letting itself be left behind. That is all there is to a herd, a flock or a shoal.

use super::nature::*;
use super::*;
use crate::world::block::{self, fast, meta, passable, st};
use glam::Quat;
use space::{DEEP, DOOR, FURN, HOT, WET};
use std::f32::consts::PI;

/// Which way, how fast.
#[derive(Clone, Copy, Default)]
struct Go {
    to: Vec3,
    speed: f32,
}
fn flat(v: Vec3) -> f32 {
    v.x.hypot(v.z)
}
/// What one body has in it, as a share of what the other takes.
fn bites(eater: f32, of: f32) -> f32 {
    (0.02 * (eater / of.max(0.3)).powf(0.8)).clamp(0.0006, 0.25)
}

impl Stage {
    /// A step in the life of something with blood in it.
    pub(super) fn animal(&mut self, c: &mut Creature, dt: f32, now: f64, r: &mut Reader, sol: &mut Solid) {
        let (n, q) = (nature(c.kind), c.kind());
        // whoever is far off lives in longer steps
        let far = flat(c.pos - self.you.pos);
        let every = if !self.you.here || far < 52.0 || c.air && far < 90.0 { 1 } else if far < 92.0 { 2 } else { 5 };
        if ((self.time * 20.0) as u32 + c.id) % every != 0 {
            return;
        }
        let dt = dt * every as f32;
        let beat = ((self.time * 20.0) as u32 + c.id) / every;
        c.t += dt;
        (c.cool, c.stun, c.strike) = ((c.cool - dt).max(0.0), (c.stun - dt).max(0.0), (c.strike - dt * 3.0).max(0.0));
        (c.voice, c.mute, c.pant, c.busy_t) = ((c.voice - dt * 1.1).max(0.0), (c.mute - dt).max(0.0), (c.pant - dt).max(0.0), (c.busy_t - dt).max(0.0));
        let size = c.size(now);
        if !c.alive() {
            self.lie_dead(c, n, q, size, dt, r, sol);
            return;
        }
        // ---- the body's own books, by the day
        let day = dt * self.soc.pace / 1440.0;
        let asleep = c.doing == Doing::Sleep;
        c.fed = (c.fed - day * if n.mass < 1.0 { 0.9 } else if n.meat() { 0.75 } else { 0.55 }).max(0.0);
        c.water = (c.water - day * match c.kind { CAMEL | ORYX | GAZELLE | TORTOISE | MONITOR => 0.25, _ => 1.05 }).max(0.0);
        c.rest = (c.rest + day * if asleep { 3.2 } else { -0.85 }).clamp(0.0, 1.0);
        c.alarm = (c.alarm - dt * 0.13).max(0.0);
        if c.fed <= 0.0 && c.owner == 0 {
            c.hp -= day * q.hp * 0.4;
        } else if c.fed > 0.5 {
            c.hp = (c.hp + day * q.hp * 0.5).min(q.hp);
        }
        if c.limp > 0 && c.hp > q.hp * 0.8 {
            c.limp = 0;
        }
        if self.perish(c) {
            return;
        }
        let sun = self.soc.clock.sun_height();
        if c.stun <= 0.0 {
            // (whoever has just been goaded looks neither right nor left)
            if beat % if every > 1 { 3 } else { 6 } == 0 && !matches!(c.urge, Urge::Driven(_)) {
                self.look_about_beast(c, r, sun);
            }
            c.seek -= dt;
            if c.seek <= 0.0 && !matches!(c.urge, Urge::Driven(_) | Urge::Flee(_) | Urge::Hunt(_) | Urge::Stalk(_) | Urge::Spar(_) | Urge::Drink | Urge::Feed(_) | Urge::Alert(_)) && c.busy_t <= 0.0 {
                self.choose(c, r, sun);
            }
        }
        let mut go = if c.stun > 0.0 { Go::default() } else { self.act(c, n, q, size, dt, r, sun) };
        self.go_along(c, n, q, size, &mut go);
        self.talk(c, n, sun, dt);
        match n.way {
            Way::Fin => self.swim(c, n, q, size, go, dt, r, sol),
            Way::Wing | Way::Cloud if c.air => self.wing(c, n, q, size, go, dt, r),
            _ => self.walk(c, n, q, size, go, dt, r, sol, every),
        }
        self.perish(c);
    }

    /// Hunger, fire or the river bank has been too much for it.
    fn perish(&mut self, c: &mut Creature) -> bool {
        if c.hp > 0.0 || !c.alive() {
            return false;
        }
        (c.urge, c.t, c.doing, c.alarm, c.goal) = (Urge::Dead, 0.0, Doing::Dead, 0.0, None);
        if c.owner == 0 {
            let land = self.soc.land.clone();
            self.soc.wild.count(&land.map, c.kind, c.pos.x, c.pos.z, -1.0);
        }
        true
    }

    /// What it is set on, as a way to go; and what the body does about it.
    #[allow(clippy::too_many_arguments)]
    fn act(&mut self, c: &mut Creature, n: &Nature, q: &Kind, size: f32, dt: f32, r: &mut Reader, sun: f32) -> Go {
        let eye = c.pos + Vec3::Y * q.size[1] * size * 0.8;
        let ahead = dir_of(c.yaw);
        let none = Go::default();
        let weak = if c.limp > 0 { 0.62 } else { 1.0 } * (0.55 + 0.45 * (c.hp / q.hp).min(1.0)) * if c.chase > n.wind { 0.62 } else { 1.0 };
        let (walk, run) = (q.walk * size.max(0.5).sqrt(), q.run * weak * lerp(0.72, 1.0, c.grown(self.soc.clock.t)) * (0.9 + 0.1 * c.coat().speed));
        let still = c.vel.length() < 0.3;
        match c.urge {
            Urge::Dead | Urge::Haul | Urge::Scan => none,
            Urge::Sleep => {
                c.doing = if c.t < 2.5 && !c.perch { Doing::Lie } else { Doing::Sleep };
                c.look = eye + ahead;
                none
            }
            Urge::Rest => {
                if let Some(g) = c.goal {
                    let d = g - c.pos;
                    if flat(d) > 1.6 && c.t < 30.0 {
                        c.doing = Doing::Stand;
                        c.look = eye + d.normalize_or_zero() * 3.0;
                        return Go { to: d, speed: walk };
                    }
                    c.goal = None;
                }
                c.doing = Doing::Lie;
                c.rest = (c.rest + dt * 0.0006).min(1.0);
                self.glance_round(c, eye, ahead);
                none
            }
            Urge::Graze => {
                if c.busy_t > 0.0 {
                    c.doing = c.busy;
                    if c.busy == Doing::Alert || c.busy == Doing::Stand {
                        self.glance_round(c, eye, ahead);
                    } else {
                        c.look = eye + ahead * 2.0 - Vec3::Y * 0.4;
                    }
                    return none;
                }
                self.graze(c, n, q, size, eye, dt, walk, r)
            }
            Urge::Roam => {
                c.doing = Doing::Stand;
                let Some(g) = c.goal else {
                    if n.way != Way::Fin && n.way != Way::Cloud {
                        c.urge = Urge::Graze;
                    }
                    return Go { to: ahead, speed: if n.way == Way::Fin { walk } else { 0.0 } };
                };
                let d = g - c.pos;
                c.look = eye + d.normalize_or_zero() * 3.0;
                if flat(d) < if c.air { 0.0 } else { 1.0 + q.size[2] * 0.4 } || c.t > 40.0 {
                    c.goal = None;
                    (c.urge, c.t) = (Urge::Graze, 0.0);
                    c.seek = c.seek.min(1.0);
                    return none;
                }
                // unhurried; but nobody likes to be last
                let hurry = if c.kin_vel.length() > walk * 1.4 && c.kin > 0.0 { c.kin_vel.length() * 1.05 } else { walk };
                Go { to: d, speed: hurry.min(run) }
            }
            Urge::Alert(at) => {
                c.doing = Doing::Alert;
                c.look = at + Vec3::Y * 1.0;
                let near = flat(at - c.pos);
                if c.t > 3.0 && q.bold >= 0.4 && n.mass > 60.0 && near < 6.0 && q.harm > 0.0 {
                    // it has said so as clearly as it can
                    let who = self.near(at, 3.0).filter(|s| s.id != c.id && !s.down && !s.head && (s.kind != Being::Person || self.soc.p(s.id).adult(&self.soc.clock))).map(|s| s.id).next();
                    if let Some(id) = who {
                        (c.urge, c.t, c.chase) = (Urge::Hunt(id), 0.0, n.wind * 0.6);
                        self.cry(c, true);
                    }
                } else if c.t > 4.5 {
                    (c.urge, c.t) = (Urge::Graze, 0.0);
                    if near < n.wary * 0.6 && q.bold < 0.4 && c.owner == 0 && n.way != Way::Cloud {
                        // better somewhere else, without making a fuss about it
                        let d = (c.pos - at).normalize_or(ahead);
                        (c.urge, c.goal) = (Urge::Roam, Some(c.pos + Vec3::new(d.x, 0.0, d.z) * 16.0));
                    }
                }
                if flat(dir_of(c.yaw) - (at - c.pos).normalize_or(ahead)) > 1.3 { Go { to: at - c.pos, speed: 0.03 } } else { none }
            }
            Urge::Driven(way) => {
                // a jump, a few steps at a run, and then on at a trot until it has forgotten why
                c.doing = Doing::Stand;
                if let Some(home) = c.goal {
                    // (and one that is sent home, until it is well inside or past the middle of it; and that is still where it belongs)
                    let d = Vec3::new(home.x - c.pos.x, 0.0, home.z - c.pos.z);
                    if d.length() < c.pen * 0.7 || d.dot(way) <= 0.0 || c.t > 11.0 {
                        (c.urge, c.t, c.goal) = (Urge::Graze, 0.0, None);
                        return none;
                    }
                } else if c.t > 5.0 {
                    // and here it stays
                    (c.urge, c.t, c.home) = (Urge::Graze, 0.0, c.pos);
                    return none;
                }
                if c.t < 0.0 {
                    return none;
                }
                c.look = eye + way * 3.0;
                let a = (c.id as f32 * 1.7 + self.time * 0.6).sin() * 0.25;
                Go { to: Quat::from_rotation_y(a) * way, speed: if c.t < 0.7 { run } else { (walk * 2.2).min(run) } }
            }
            Urge::Flee(from) => {
                c.doing = Doing::Stand;
                c.chase += dt;
                let mut d = c.pos - from;
                d.y = 0.0;
                let gone = d.length();
                c.look = eye + d.normalize_or_zero() * 4.0;
                if n.way == Way::Cloud {
                    c.urge = Urge::Roam;
                    c.up += 1.5;
                    return Go { to: d, speed: run };
                }
                let safe = (n.wary * 1.7).max(16.0) + if n.way == Way::Wing { 26.0 } else { 0.0 };
                if gone > safe || c.t > 16.0 || c.t > 7.0 && gone > safe * 0.6 {
                    (c.urge, c.t, c.seek) = (Urge::Alert(from), 0.0, 3.0);
                    c.chase = 0.0;
                    if c.air {
                        (c.urge, c.goal) = (Urge::Roam, Some(c.pos + d.normalize_or(ahead) * 24.0));
                    }
                    return Go { to: d, speed: if c.air { run * 0.7 } else { 0.0 } };
                }
                let mut to = d.normalize_or(ahead) + ahead * 0.35;
                // holes, and water for whoever is safer in it
                if matches!(n.home, Home::Burrow | Home::Water) || n.wet == Wet::Both && n.way == Way::Foot {
                    if n.home == Home::Burrow {
                        let h = c.home - c.pos;
                        // (one that has been tamed runs to somebody, and not under the ground)
                        if c.owner == 0 && flat(h) < 40.0 && h.normalize_or_zero().dot(d.normalize_or_zero()) > -0.5 {
                            to = h.normalize_or_zero();
                            if flat(h) < 1.2 {
                                // gone to ground
                                c.gone = true;
                            }
                        }
                    } else if c.depth < 0.4 {
                        if let Some(w) = self.seek(c.pos, 30.0, |p| p.water as f32, |p| p.wet_at) {
                            to = (w - c.pos).normalize_or_zero() + to * 0.3;
                        }
                    }
                }
                // a hare doubles back
                if matches!(c.kind, HARE | RABBIT | GAZELLE | SQUIRREL) {
                    let j = ((c.t * 1.6 + c.id as f32).sin() * 2.0).clamp(-1.0, 1.0) * 0.6;
                    to += Vec3::new(-to.z, 0.0, to.x) * j;
                }
                Go { to, speed: run }
            }
            Urge::Stalk(prey) => {
                let Some((at, vel, tall)) = self.target(prey) else { c.urge = Urge::Graze; return none };
                let d = at + vel * 0.4 - c.pos;
                let gap = flat(d);
                c.look = at + Vec3::Y * tall * 0.6;
                let spring = match c.kind { PITJAW => 2.6, CROCODILE => 5.0, HERON => 1.6, TICK => 5.0, VIPER | CINDER_ADDER => 1.6, _ if q.herd.1 > 2 => 13.0, _ => (run * 0.85).clamp(4.0, 9.0) };
                let seen = is_beast(prey) && self.beast(prey).is_some_and(|o| o.alarm > 0.5);
                if gap < spring || seen && gap < spring * 2.2 {
                    (c.urge, c.t, c.chase) = (Urge::Hunt(prey), 0.0, 0.0);
                    return Go { to: d, speed: run };
                }
                if gap > 48.0 || c.t > 45.0 || seen {
                    (c.urge, c.pant) = (Urge::Graze, 14.0);
                    return none;
                }
                c.doing = Doing::Stalk;
                // it waits in its pit, or on its log, or on one leg
                if matches!(c.kind, PITJAW | CROCODILE | HERON) { return if c.kind == HERON { Go { to: d, speed: walk * 0.35 } } else { none } }
                // it freezes whenever the other looks up
                let up = self.shade(prey).is_some_and(|s| s.vel.length() < 0.2) && (c.t * 0.7 + c.id as f32).sin() > 0.55;
                if c.air { return Go { to: at + Vec3::Y * 9.0 - c.pos, speed: run * 0.7 } }
                // (a pack comes round the sides)
                let side = if q.herd.1 > 2 && gap > 9.0 { Vec3::new(-d.z, 0.0, d.x) * if c.id % 2 == 0 { 0.7 } else { -0.7 } } else { Vec3::ZERO };
                Go { to: d + side, speed: if up { 0.0 } else { walk * 0.72 } }
            }
            Urge::Hunt(prey) => {
                c.doing = Doing::Stand;
                let Some((at, vel, tall)) = self.target(prey) else { (c.urge, c.pant) = (Urge::Graze, 5.0); return none };
                c.chase += dt;
                let d = at + vel * 0.28 - c.pos;
                let gap = flat(d);
                c.look = at + Vec3::Y * tall * 0.7;
                let reach = (q.reach + q.size[2] * 0.36 * size).max(0.7);
                let leash = if n.way == Way::Fin { !self.waded(at) } else { n.wet == Wet::Dry && self.waded(at) && self.store.get(at.x as i32, (at.y + 1.2) as i32, at.z as i32).is_some_and(|s| fast()[block::id(s) as usize].kind == block::Kind::Liquid) };
                // (what has taken to the air is gone, for whoever has no wings)
                let flown = !c.air && gap > reach && is_beast(prey) && self.beast(prey).is_some_and(|o| o.air && o.pos.y > c.pos.y + 1.4);
                if gap > 50.0 || flown || c.chase > n.wind || leash && gap > reach || matches!(c.kind, PITJAW) && gap > 3.6 || c.kind == CROCODILE && gap > 9.0 {
                    // let go: there will be another
                    (c.urge, c.t, c.pant) = (Urge::Rest, 0.0, 24.0 + c.rng(1) * 30.0);
                    c.goal = None;
                    c.fed = (c.fed - 0.03).max(0.0);
                    return none;
                }
                // the first few seconds are faster than anything that runs away; after that it is a matter of wind
                let run = run * if c.chase < 3.6 { 1.38 } else if q.herd.1 > 2 && c.kin > 0.0 { 1.06 } else { 1.0 };
                let high = (at.y + tall * 0.5 - c.pos.y).abs();
                if gap > reach || high > reach.max(1.4) {
                    let side = Vec3::new(-d.z, 0.0, d.x) * if c.id % 2 == 0 { 0.32 } else { -0.32 };
                    Go { to: d + if q.herd.1 > 2 && gap > 6.0 && !c.air { side } else { Vec3::ZERO }, speed: run }
                } else {
                    if c.cool <= 0.0 {
                        self.bite(c, prey, d.normalize_or_zero());
                    }
                    Go { to: d, speed: 0.02 }
                }
            }
            Urge::Spar(rival) => {
                let Some((at, ..)) = self.target(rival) else { c.urge = Urge::Graze; return none };
                let d = at - c.pos;
                let gap = flat(d);
                c.look = at + Vec3::Y * q.size[1] * 0.4;
                c.doing = Doing::Rut;
                let touch = q.size[2] * size * 0.95;
                if gap > 26.0 || c.t > 22.0 {
                    (c.urge, c.pant) = (Urge::Graze, 50.0);
                    return none;
                }
                if gap > touch {
                    return Go { to: d, speed: if gap < touch * 2.6 { run * 0.45 } else { walk } };
                }
                if c.cool <= 0.0 {
                    c.cool = 1.5 + c.rng(2);
                    c.strike = 1.0;
                    self.events.push(Event::Sound { name: "clash", at: c.pos + Vec3::Y * q.size[1] * 0.7, loud: 0.8 });
                    let win = c.hp / q.hp + size * 0.8 + c.rng(9) * 0.7;
                    let me = c.pos;
                    if let Some(o) = self.beast_mut(rival) {
                        o.hp = (o.hp - q.harm * 0.06).max(q.hp * 0.3);
                        o.vel += (o.pos - me).normalize_or_zero() * 2.2;
                        let other = o.hp / q.hp + o.kind().size[1] * 0.0 + hash01(o.id as u64, &[(o.t * 0.8) as i64, 9]) * 0.7 + 0.8;
                        if c.t > 5.0 && win > other + 0.25 {
                            // one of them has had enough
                            (o.urge, o.t, o.from, o.alarm, o.pant) = (Urge::Flee(me), 6.0, me, 0.45, 90.0);
                            (c.urge, c.pant) = (Urge::Graze, 60.0);
                            c.act(Doing::Rut, 2.0);
                            self.cry(c, true);
                        } else if !matches!(o.urge, Urge::Flee(_) | Urge::Spar(_)) {
                            (o.urge, o.t) = (Urge::Spar(c.id), 0.0);
                        }
                    }
                }
                Go { to: d, speed: 0.03 }
            }
            Urge::Drink => {
                let there = c.depth > 0.02 || c.goal.is_none_or(|g| flat(g - c.pos) < 1.5 + q.size[2] * 0.3);
                if !there && c.t < 60.0 {
                    let d = c.goal.unwrap_or(c.pos) - c.pos;
                    c.doing = Doing::Stand;
                    c.look = eye + d.normalize_or_zero() * 3.0;
                    return Go { to: d, speed: if c.air { run * 0.6 } else { walk } };
                }
                c.doing = Doing::Drink;
                c.look = eye + ahead - Vec3::Y * q.size[1];
                c.water = (c.water + dt * 0.10).min(1.0);
                if c.water > 0.97 || c.t > 70.0 {
                    (c.urge, c.t, c.goal, c.water) = (Urge::Graze, 0.0, None, c.water.max(0.8));
                    c.act(Doing::Alert, 2.0);
                }
                none
            }
            Urge::Feed(id) => self.feast(c, n, q, size, id, dt, walk, run, eye, ahead),
            Urge::Follow(who) => {
                let Some((at, vel, tall)) = self.target(who) else { (c.urge, c.mother) = (Urge::Graze, 0); return none };
                let d = at - c.pos;
                let gap = flat(d);
                c.look = at + Vec3::Y * tall * 0.7;
                let busy = self.beast(who).map(|m| (m.urge, m.doing));
                if gap > 26.0 || vel.length() > 2.0 {
                    c.doing = Doing::Stand;
                    return Go { to: d + Vec3::new(-d.z, 0.0, d.x) * 0.2, speed: run.min(vel.length().max(2.0) * 1.15 + gap * 0.1) };
                }
                if gap > 3.0 + q.size[2] {
                    c.doing = Doing::Stand;
                    return Go { to: d, speed: walk * 1.4 };
                }
                if matches!(busy, Some((Urge::Sleep | Urge::Rest, _))) {
                    c.doing = if sun < 0.0 || c.rng(4) < 0.7 { Doing::Sleep } else { Doing::Lie };
                    c.fed = (c.fed + dt * 0.004).min(1.0);
                    return none;
                }
                // the young have legs, and nothing to do with them
                if hash01(c.id as u64, &[(c.t * 0.14) as i64, 21]) < 0.42 {
                    c.doing = Doing::Stand;
                    let a = c.t * 1.9 + c.id as f32;
                    return Go { to: at + Vec3::new(a.sin(), 0.0, a.cos()) * (2.6 + q.size[2] * 1.6) - c.pos, speed: run * 0.42 };
                }
                c.fed = (c.fed + dt * 0.01).min(1.0);
                c.doing = if hash01(c.id as u64, &[(c.t * 0.1) as i64, 22]) < 0.5 && !n.meat() { Doing::Graze } else { Doing::Stand };
                none
            }
            Urge::Heel(who) => match self.target(who) {
                None => { c.urge = Urge::Roam; none }
                Some((at, vel, tall)) => {
                    let d = at - c.pos;
                    let gap = flat(d);
                    c.doing = if gap < 3.0 && still { if (c.t * 0.05 + c.id as f32).sin() > 0.3 { Doing::Lie } else { Doing::Stand } } else { Doing::Stand };
                    c.look = at + Vec3::Y * tall * 0.9;
                    if gap > 40.0 && who == PLAYER {
                        // nothing loyal is ever left behind for good
                        if let Some(p) = self.turf(at - vel.normalize_or(Vec3::X) * 6.0) {
                            c.pos = p;
                        }
                        none
                    } else if n.way == Way::Wing && gap > 9.0 && c.kind != HEN {
                        c.air = true;
                        c.goal = Some(at + Vec3::X * 1.2);
                        Go { to: d, speed: run * 0.7 }
                    } else if gap > 2.3 {
                        Go { to: d, speed: if gap > 6.0 { run * 0.8 } else { (vel.length() + 0.6).max(q.walk) } }
                    } else {
                        if c.kind == CAT || c.kind == DOG { c.fed = c.fed.max(0.5) }
                        none
                    }
                }
            },
            Urge::Soar => {
                c.doing = Doing::Soar;
                let m = c.goal.unwrap_or(c.home);
                let d = c.pos - m;
                let round = if c.kind == STARLING { 13.0 } else { 22.0 + (c.id % 5) as f32 * 3.0 };
                let turn = if c.id % 2 == 0 { 1.0 } else { -1.0 };
                let out = d.normalize_or(Vec3::X);
                c.look = c.pos + c.vel - Vec3::Y * 6.0;
                Go { to: Vec3::new(-out.z, 0.0, out.x) * turn + out * ((round - flat(d)) / round).clamp(-1.0, 1.0) * 1.4, speed: run * if c.kind == STARLING { 0.8 } else { 0.55 } }
            }
            Urge::Perch => {
                if c.perch {
                    c.doing = Doing::Perch;
                    self.glance_round(c, eye, ahead);
                    if self.soc.clock.is_night() && n.hours == Hours::Day {
                        (c.urge, c.t) = (Urge::Sleep, 0.0);
                    }
                    return none;
                }
                match c.goal {
                    Some(g) if c.air && c.t < 40.0 => Go { to: g - c.pos, speed: run * 0.7 },
                    _ => { c.urge = Urge::Graze; none }
                }
            }
        }
    }

    /// Head down, a step, head down. Most of a life goes by like this.
    #[allow(clippy::too_many_arguments)]
    fn graze(&mut self, c: &mut Creature, n: &Nature, q: &Kind, size: f32, eye: Vec3, dt: f32, walk: f32, r: &mut Reader) -> Go {
        let ahead = dir_of(c.yaw);
        if n.way == Way::Cloud {
            c.doing = Doing::Graze;
            c.fed = (c.fed + dt * 0.01).min(1.0);
            return Go::default();
        }
        let k = hash01(c.id as u64, &[(c.t * 0.12) as i64, 31]);
        if n.meat() && n.eats & (GRASS | LEAF | CROP | BUGS | SORE | RUST) == 0 || n.eats & nature::FISH != 0 && n.way == Way::Wing && c.depth > 0.0 {
            // standing and waiting is what a hunter does most of the time
            c.doing = if c.kind == HERON { Doing::Stalk } else { Doing::Stand };
            self.glance_round(c, eye, ahead);
            if c.kind == HERON && k < 0.25 {
                return Go { to: ahead, speed: 0.18 };
            }
            return Go::default();
        }
        // every now and then one of them looks up, so that the others need not
        if k < 0.16 {
            c.doing = Doing::Alert;
            self.glance_round(c, eye, ahead);
            return Go::default();
        }
        let high = n.eats & GRASS == 0 && n.eats & LEAF != 0 && self.plot_at(c.pos.x, c.pos.z).is_some_and(|p| p.cover > 0);
        c.doing = if high { Doing::Browse } else if n.eats & (BUGS | SORE | RUST) != 0 && k < 0.4 && n.way != Way::Wing && q.size[1] < 1.3 { Doing::Dig } else { Doing::Graze };
        c.look = if high { eye + ahead * 1.4 + Vec3::Y * 0.5 } else { c.pos + ahead * (q.size[2] * size * 0.7) };
        c.fed = (c.fed + dt * 0.013).min(1.0);
        if n.eats & CROP != 0 && c.cool <= 0.0 {
            self.nibble(c, q, size, r);
        }
        if k > 0.62 {
            // a mouthful further on, more or less the way the others are drifting
            let mut to = ahead + Vec3::new(-ahead.z, 0.0, ahead.x) * (c.t * 0.35 + c.id as f32).sin() * 0.9;
            if c.pen > 0.0 && flat(c.home - c.pos) > c.pen * 0.8 {
                to = c.home - c.pos;
            }
            if c.kin > 0.0 {
                to += (c.kin_at - c.pos).normalize_or_zero() * 0.35 * (flat(c.kin_at - c.pos) / 9.0).min(1.5);
            }
            return Go { to, speed: (walk * 0.26).max(0.12) };
        }
        Go::default()
    }

    /// Off somebody's field.
    fn nibble(&mut self, c: &mut Creature, q: &Kind, size: f32, r: &mut Reader) {
        let p = c.pos + dir_of(c.yaw) * q.size[2] * size * 0.5;
        for p in [p, c.pos] {
            let (x, y, z) = (p.x.floor() as i32, (c.pos.y + 0.2).floor() as i32, p.z.floor() as i32);
            let s = r.get(x, y, z);
            if fast()[block::id(s) as usize].kind == block::Kind::Crop && meta(s) & 7 > 0 {
                c.cool = 3.5;
                c.fed = (c.fed + 0.05).min(1.0);
                space::put(&self.store.clone(), x, y, z, st(block::id(s), (meta(s) & 7).saturating_sub(2)));
                self.changed((x, y, z));
                self.sown.entry((x, y, z)).or_insert(crate::life::plant::Sown { since: self.soc.clock.t, kin: 0 }).since = self.soc.clock.t;
                self.events.push(Event::Sound { name: "eat", at: p + Vec3::Y * 0.3, loud: 0.25 });
                return;
            }
        }
    }

    /// Heads turn to whatever there is to be seen or heard.
    fn glance_round(&mut self, c: &mut Creature, eye: Vec3, ahead: Vec3) {
        let k = (self.time * 0.31 + c.id as f32 * 0.7) as i64;
        let a = (hash01(c.id as u64, &[k, 41]) - 0.5) * 2.2;
        let at = self.near(c.pos, 16.0).filter(|s| s.id != c.id && s.vel.length() > 0.4).min_by(|a, b| (a.pos - c.pos).length_squared().total_cmp(&(b.pos - c.pos).length_squared())).map(|s| s.eye);
        c.look = match at { Some(e) if hash01(c.id as u64, &[k, 42]) < 0.6 => e, _ => eye + Quat::from_rotation_y(a) * ahead * 5.0 + Vec3::Y * (hash01(c.id as u64, &[k, 43]) - 0.4) * 1.4 };
    }

    /// At a carcass there is an order: the strong first, the others round about and waiting.
    #[allow(clippy::too_many_arguments)]
    fn feast(&mut self, c: &mut Creature, n: &Nature, q: &Kind, size: f32, id: Id, dt: f32, walk: f32, run: f32, eye: Vec3, ahead: Vec3) -> Go {
        let Some((at, left, mass, long)) = self.beast(id).filter(|o| !o.alive()).map(|o| (o.pos, o.left, nature(o.kind).mass, o.kind().size[2])) else {
            (c.urge, c.t) = (Urge::Graze, 0.0);
            return Go::default();
        };
        let floor = if n.eats & BONES != 0 { 0.015 } else { 0.10 };
        if c.fed >= 0.99 || left <= floor || c.t > 240.0 {
            (c.urge, c.t, c.goal) = (Urge::Rest, 0.0, None);
            c.seek = 12.0;
            return Go::default();
        }
        let d = at - c.pos;
        let gap = flat(d);
        c.look = at + Vec3::Y * 0.2;
        let reach = long * 0.42 + q.size[2] * size * 0.45;
        if c.air {
            c.goal = Some(at + Vec3::new(ahead.x, 0.0, ahead.z) * -(reach + 0.4));
            return Go { to: d, speed: run * 0.7 };
        }
        let strong = self.herd.iter().find(|o| o.id != 0 && o.id != c.id && o.alive() && matches!(o.urge, Urge::Feed(k) if k == id) && o.pack != c.pack && nature(o.kind).mass * o.kind().bold.max(0.1) > n.mass * q.bold.max(0.1) * 1.4 && (o.pos - at).length() < reach + 4.0).map(|o| o.pos);
        if let Some(p) = strong.filter(|_| gap < 9.0 + n.mass.sqrt()) {
            // not yet
            c.doing = Doing::Alert;
            let out = c.pos - p;
            if out.length() < 5.0 { return Go { to: out, speed: walk * 1.6 } }
            let a = self.time * 0.2 + c.id as f32;
            return if a.sin() > 0.4 { Go { to: Vec3::new(-d.z, 0.0, d.x), speed: walk * 0.6 } } else { Go::default() };
        }
        if gap > reach {
            c.doing = Doing::Stand;
            return Go { to: d, speed: if gap > 12.0 { walk * 1.7 } else { walk } };
        }
        c.doing = Doing::Eat;
        let k = dt * bites(n.mass, mass);
        c.fed = (c.fed + dt * 0.016).min(1.0);
        if let Some(o) = self.beast_mut(id) {
            o.left = (o.left - k).max(0.0);
        }
        if c.cool <= 0.0 {
            c.cool = 1.4 + c.rng(6);
            self.events.push(Event::Sound { name: if left < 0.2 { "crunch" } else { "flesh" }, at: at + Vec3::Y * 0.3, loud: (0.16 + n.mass * 0.002).min(0.5) });
        }
        let _ = eye;
        Go { to: d, speed: 0.02 }
    }

    /// Not on top of one another, going the way the others go, and not letting them get too far.
    fn go_along(&mut self, c: &mut Creature, n: &Nature, q: &Kind, size: f32, go: &mut Go) {
        if go.speed <= 0.0 || n.way == Way::Cloud && c.kind != STARLING && c.kind != BAT {
            return;
        }
        let wide = match n.way { Way::Fin => q.size[2] * 1.3, Way::Wing if c.air => q.size[2] * 3.4 + 0.8, _ => q.size[2] * 1.15 } * size;
        let (mut off, mut along, mut mid, mut k) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 0.0f32);
        for o in &self.herd {
            if o.id == 0 || o.id == c.id || o.urge == Urge::Dead {
                continue;
            }
            let d = c.pos - o.pos;
            let l2 = d.x * d.x + d.z * d.z;
            if l2 > 400.0 {
                continue;
            }
            let l = l2.sqrt();
            if l < wide && l > 0.01 && d.y.abs() < 2.5 {
                off += Vec3::new(d.x, 0.0, d.z) / (l * l) * wide;
            }
            if o.pack == c.pack && o.air == c.air && !matches!(o.urge, Urge::Hunt(_)) {
                along += o.vel;
                mid += o.pos;
                k += 1.0;
            }
        }
        let mut w = Vec3::new(go.to.x, 0.0, go.to.z).normalize_or_zero();
        if k > 0.0 && !matches!(c.urge, Urge::Driven(_) | Urge::Hunt(_) | Urge::Heel(_) | Urge::Stalk(_) | Urge::Follow(_) | Urge::Spar(_) | Urge::Perch | Urge::Feed(_)) {
            let run = matches!(c.urge, Urge::Flee(_));
            let mean = along / k;
            w += mean.with_y(0.0).normalize_or_zero() * (mean.length() / q.walk.max(0.2)).min(1.0) * if run { 0.85 } else { 0.40 };
            let d = mid / k - c.pos;
            w += d.with_y(0.0).normalize_or_zero() * (flat(d) / (6.0 + q.size[2] * 2.0)).min(1.6) * if run { 0.30 } else { 0.28 };
            if run || n.way == Way::Fin || c.air {
                // they fall in with one another's pace
                go.speed += (mean.with_y(0.0).length() - go.speed) * if run { 0.25 } else { 0.35 };
            }
        }
        go.to = (w + off * if go.speed < 0.3 { 0.35 } else { 0.8 }).with_y(0.0).normalize_or_zero();
    }

    /// How often one of them says something, when nothing is the matter.
    fn talk(&mut self, c: &mut Creature, n: &Nature, sun: f32, dt: f32) {
        if c.kind().call.is_empty() || c.mute > 0.0 || c.doing == Doing::Sleep && c.kind != FROG {
            return;
        }
        let season = self.soc.clock.season();
        let rut = n.rut >= 0.0 && { let d = (season - n.rut).rem_euclid(4.0); d.min(4.0 - d) < 0.4 };
        let dusk = (0.30 - (sun - 0.02).abs()).max(0.0) / 0.30;
        let night = (-sun * 4.0).clamp(0.0, 1.0);
        let wet = self.you.sky.rain.min(1.0);
        let often = match c.kind {
            FROG => 0.02 + 0.30 * dusk + 0.16 * night + 0.10 * wet,
            FINCH => if sun > -0.12 && sun < 0.35 { 0.24 } else if sun >= 0.35 { 0.07 } else { 0.0 },
            STARLING => 0.03 + 0.25 * dusk,
            OWL => 0.05 * night + 0.03 * dusk,
            WOLF => if sun < 0.05 { 0.006 } else { 0.0 },
            HYENA | CRACKER => 0.02 * night + 0.004,
            JACKAL | FOX => 0.012 * night + 0.006 * dusk,
            LION | TIGER => 0.010 * (night + dusk),
            ELK => if rut { 0.03 + 0.05 * dusk } else { 0.001 },
            MOOSE | DEER | BISON | REINDEER => if rut { 0.02 } else { 0.003 },
            CROW | GULL => if sun > -0.05 { 0.05 } else { 0.0 },
            GOOSE | CRANE => if c.air { 0.22 } else { 0.015 },
            DUCK | FLAMINGO | HEN => if sun > 0.0 { 0.035 } else { 0.004 },
            EAGLE | OSSIFRAGE => if c.air { 0.02 } else { 0.002 },
            BEES => 0.5,
            BAT => 0.12,
            TEAR_MOTH => 0.20,
            SHEEP | GOAT | COW => if sun > 0.0 { 0.03 } else { 0.003 },
            ELEPHANT | MAMMOTH => 0.006,
            MARMOT | CHAMOIS | TAPIR => 0.002,
            RASPER | SOLIFUGE | TICK | PITJAW | SEXTON => if matches!(c.urge, Urge::Hunt(_) | Urge::Stalk(_) | Urge::Feed(_)) { 0.20 } else { 0.014 },
            NAILBACK => 0.03 + 0.4 * c.alarm,
            RUST_RAT => 0.06,
            _ => if matches!(c.urge, Urge::Hunt(_)) { 0.20 } else { 0.007 },
        };
        // a pack does not howl one at a time
        let joins = c.kind == WOLF && self.herd.iter().any(|o| o.id != 0 && o.id != c.id && o.pack == c.pack && o.voice > 0.4) && c.rng(17) < 0.35;
        if hash01(c.id as u64, &[(self.time * 20.0) as i64, 7]) < often * dt || joins {
            if c.kind == WOLF && matches!(c.urge, Urge::Graze | Urge::Rest | Urge::Roam) {
                c.urge = Urge::Graze;
                c.act(Doing::Howl, 3.4);
            }
            self.cry(c, false);
            c.mute = match c.kind { FINCH | FROG | STARLING | BEES | BAT | GOOSE => 1.0, _ => 3.0 };
        }
    }

    // ------------------------------------------------------------- on foot

    /// The ground at a place as feet would find it from here: how high, and what about it.
    pub(super) fn footing_by(&mut self, x: f32, z: f32, y: f32, tall: f32) -> Option<(f32, u16)> {
        if self.shunned(x, z) { return None; }
        let (cx, cz) = (x.floor() as i32, z.floor() as i32);
        let s = self.space.spans(&self.store, cx >> 5, cz >> 5)?;
        let need = ((tall * 8.0) as u8).clamp(4, 30);
        s.at(cx, cz).iter().filter(|q| q.clear >= need && q.height() < y + 2.6 && (tall < 0.4 || !self.leafy(cx, q.height(), cz))).min_by(|a, b| (a.height() - y).abs().total_cmp(&(b.height() - y).abs())).map(|q| (q.height(), q.flags))
    }

    /// Look where one is going, and go round what one would not go through.
    fn pick_a_way(&mut self, c: &mut Creature, n: &Nature, to: Vec3, speed: f32, tall: f32, climb: f32) -> Vec3 {
        let (near, off) = (0.75 + speed * 0.10 + tall * 0.2, 1.9 + speed * 0.32);
        let flees = matches!(c.urge, Urge::Flee(_));
        let head = tall.min(2.0) * 0.9;
        let cost = |s: &mut Stage, d: Vec3, l: f32| -> f32 {
            let Some((h, fl)) = s.footing_by(c.pos.x + d.x * l, c.pos.z + d.z * l, c.pos.y, head) else { return 40.0 };
            let up = h - c.pos.y;
            let mut v = 0.0;
            if fl & (HOT | DOOR) != 0 { v += 60.0 }
            if fl & FURN != 0 { v += 24.0 }
            v += if up > climb { 40.0 } else if up > 0.65 { if tall > 1.1 { 0.8 } else { 2.2 } } else if up < -3.4 { 30.0 } else if up < -1.3 { 5.0 } else { 0.0 };
            if fl & DEEP != 0 {
                v += match n.wet { Wet::Dry => if flees { 6.0 } else { 18.0 }, Wet::Wades => 3.0, _ => 0.0 };
            } else if fl & WET != 0 {
                v += match n.wet { Wet::Dry => 2.4, _ => 0.0 };
            }
            v
        };
        let straight = cost(self, to, near) + 0.6 * cost(self, to, off);
        if straight < 1.0 {
            c.steer *= 0.6;
            if c.steer.abs() < 0.1 {
                return to;
            }
        }
        let mut best = (straight + c.steer.abs() * 0.4, 0.0f32);
        for a in [0.55f32, -0.55, 1.1, -1.1, 1.75, -1.75, 2.5, -2.5] {
            let d = Quat::from_rotation_y(a) * to;
            let v = cost(self, d, near) + 0.6 * cost(self, d, off) + a.abs() * 1.3 + (a - c.steer).abs() * 0.5;
            if v < best.0 {
                best = (v, a);
            }
        }
        c.steer = best.1;
        Quat::from_rotation_y(best.1) * to
    }

    #[allow(clippy::too_many_arguments)]
    fn walk(&mut self, c: &mut Creature, n: &Nature, q: &Kind, size: f32, go: Go, dt: f32, r: &mut Reader, sol: &mut Solid, every: u32) {
        let tall = q.size[1] * size;
        // long legs take a step a metre high in their stride
        let (step, climb) = if tall > 1.25 { (1.06, 1.3) } else if tall > 0.45 { (0.62, 1.25) } else { (0.56, 1.15) };
        // and at a run whoever has legs at all takes it like that: nobody stops at every ledge with something after it
        let step = if go.speed > 3.0 && tall > 0.42 { 1.06 } else { step };
        let mut to = go.to.normalize_or_zero();
        if go.speed > 0.1 && (((self.time * 20.0) as u32 + c.id) / every) % 4 == 0 {
            c.way = self.pick_a_way(c, n, to, go.speed, tall, climb);
        }
        if go.speed > 0.1 && c.way != Vec3::ZERO {
            to = c.way;
        }
        let afloat = c.depth > 0.35;
        let speed = go.speed * if c.depth > 0.12 { match n.wet { Wet::Both => if n.home == Home::Water { 1.0 } else { 0.8 }, Wet::Wades => 0.6, _ => 0.42 } } else { 1.0 };
        if every > 2 {
            // nobody is near enough to see how it gets there
            if speed > 0.0 {
                let p = c.pos + to * speed * dt;
                if let Some((h, _)) = self.footing_by(p.x, p.z, c.pos.y, tall.min(1.6) * 0.8).filter(|f| (f.0 - c.pos.y).abs() < 2.6 && f.1 & (HOT | FURN) == 0) {
                    c.pos = Vec3::new(p.x, h, p.z);
                }
            }
            c.vel = to * speed;
        } else {
            let k = Bulk { r: (q.size[0] * 0.5 * size).clamp(0.06, 0.5), h: (tall * 0.86).clamp(0.10, 1.9) };
            let grip = if c.touch.ground { if n.mass > 200.0 { 5.0 } else { 9.0 } } else { 1.5 };
            let v = to * speed * if c.stun > 0.0 { 0.0 } else { 1.0 };
            c.vel.x += (v.x - c.vel.x) * (dt * grip).min(1.0);
            c.vel.z += (v.z - c.vel.z) * (dt * grip).min(1.0);
            c.vel.y -= 20.0 * dt;
            if c.touch.water > 0.3 {
                // so much of it under, and no more
                let want = match n.wet { Wet::Both => 0.55, _ => 0.70 };
                c.vel.y += (20.0 + (c.touch.water - want) * 16.0) * dt;
                c.vel.y *= 0.88;
            }
            // over a wall or up a bank rather than along it for ever
            if speed > 0.1 && c.touch.ground {
                let next = self.footing_by(c.pos.x + to.x * (0.45 + k.r + speed * 0.10), c.pos.z + to.z * (0.45 + k.r + speed * 0.10), c.pos.y, k.h);
                let up = next.map_or(0.0, |f| f.0 - c.pos.y);
                if c.touch.wall.length_squared() > 0.1 && next.is_some_and(|_| up > 0.2) || up > step && up <= climb && speed > 0.8 {
                    c.vel.y = if tall > 0.7 { 7.0 } else { 6.6 };
                }
            }
            let m = Vec3::splat(k.r + 0.4) + c.vel.abs() * dt;
            let spans = self.space.spans(&self.store, c.pos.x.floor() as i32 >> 5, c.pos.z.floor() as i32 >> 5);
            sol.gather(r, spans.as_ref(), c.pos - m, c.pos + m + Vec3::Y * k.h);
            c.touch = space::slide(sol, r, &mut c.pos, &mut c.vel, k, dt, step);
            if c.touch.hot && n.home != Home::Burrow {
                c.hp -= dt * 14.0;
                let away = c.pos - to;
                self.startle(c, away, 1.0);
            }
        }
        c.depth = c.touch.water.min(1.0) * if every > 2 { 0.0 } else { 1.0 };
        c.perch &= speed < 0.1;
        if c.perch {
            c.vel = Vec3::ZERO;
        }
        if to.length_squared() > 0.01 && go.speed > 0.0 {
            let t = wrap(yaw_of(to) - c.yaw);
            let nimble = (4.2 / n.mass.max(1.0).powf(0.16)).clamp(1.4, 6.0);
            c.yaw = wrap(c.yaw + (t * (dt * if go.speed > q.walk * 1.2 { 8.0 } else { 3.5 }).min(1.0)).clamp(-nimble * dt * 1.6, nimble * dt * 1.6));
        }
        let _ = afloat;
    }

    // ------------------------------------------------------------- on the wing

    #[allow(clippy::too_many_arguments)]
    fn wing(&mut self, c: &mut Creature, n: &Nature, q: &Kind, size: f32, go: Go, dt: f32, r: &mut Reader) {
        let cloud = n.way == Way::Cloud;
        let run = q.run;
        let (bx, bz) = (c.pos.x.floor() as i32, c.pos.z.floor() as i32);
        let top = r.top(bx, bz).map_or(c.pos.y, |t| t as f32);
        let ahead = c.pos + c.vel.with_y(0.0) * 0.9;
        let rise = r.top(ahead.x.floor() as i32, ahead.z.floor() as i32).map_or(top, |t| t as f32);
        let flees = matches!(c.urge, Urge::Flee(_));
        let hunts = matches!(c.urge, Urge::Hunt(_));
        if c.up <= 0.0 {
            c.up = q.fly * (0.7 + 0.6 * hash01(c.id as u64, &[61]));
        }
        let mut want = go.to.with_y(0.0).normalize_or_zero() * go.speed.max(if cloud { 0.2 } else { run * 0.45 });
        let mut high = top.max(rise) + c.up;
        if cloud {
            // over the grass, not over the trees
            let floor = self.footing_by(c.pos.x, c.pos.z, c.pos.y, 0.6).map_or(top, |f| f.0);
            let g = if matches!(c.kind, STARLING | BAT) { top } else { floor };
            high = g + c.up + (self.time * 0.7 + c.id as f32).sin() * q.fly * 0.25;
            if let Some(t) = c.goal {
                want = (t - c.pos).with_y(0.0).normalize_or_zero() * if flat(t - c.pos) < 1.0 { 0.1 } else { q.run * if c.kind == STARLING || c.kind == BAT { 0.7 } else { 0.45 } };
            }
            c.up += (q.fly - c.up) * (dt * 0.15).min(1.0);
        }
        // ---- coming down
        let land = c.goal.filter(|_| !cloud && !flees && !hunts && !matches!(c.urge, Urge::Soar));
        if let Some(g) = land {
            let d = g - c.pos;
            let gap = flat(d);
            let g = if matches!(c.urge, Urge::Perch) { g } else { Vec3::new(g.x, self.pool(r, g.x, g.z, g.y).map_or_else(|| self.footing_by(g.x, g.z, g.y, 0.4).map_or(g.y, |f| f.0), |p| p.1 - 0.1), g.z) };
            let brake = 2.0 + gap * 0.9;
            want = d.with_y(0.0).normalize_or_zero() * go.speed.max(run * 0.5).min(brake);
            if gap < 5.0 + run * 0.9 {
                high = g.y + gap * 0.42;
            }
            if gap < 0.55 && (c.pos.y - g.y).abs() < 1.2 {
                (c.pos, c.air, c.vel) = (Vec3::new(g.x, g.y, g.z), false, Vec3::ZERO);
                c.perch = matches!(c.urge, Urge::Perch);
                c.goal = None;
                c.touch = Touch::default();
                c.touch.ground = true;
                if !c.perch {
                    (c.urge, c.t) = (if matches!(c.urge, Urge::Feed(_) | Urge::Drink) { c.urge } else { Urge::Graze }, 0.0);
                }
                return;
            }
        } else if !cloud && !flees && !hunts && !matches!(c.urge, Urge::Soar | Urge::Feed(_) | Urge::Stalk(_) | Urge::Heel(_)) {
            // up here with nowhere to go
            c.goal = Some(c.pos + dir_of(c.yaw) * 18.0);
            c.goal.as_mut().expect("just set").y = top;
        }
        if hunts {
            if let Urge::Hunt(p) = c.urge {
                if let Some((at, _, tall)) = self.target(p) {
                    // it falls on it
                    let d = at + Vec3::Y * tall * 0.5 - c.pos;
                    want = d.normalize_or_zero() * run * 1.25;
                    high = at.y + tall * 0.4;
                }
            }
        }
        // ---- a skein: each a little behind and to one side of the next
        if matches!(c.kind, GOOSE | CRANE) && c.kin > 1.0 && !flees && land.is_none_or(|g| flat(g - c.pos) > 30.0) {
            let lead = self.herd.iter().filter(|o| o.id != 0 && o.pack == c.pack && o.air && o.alive()).map(|o| o.id).min().unwrap_or(c.id);
            if lead < c.id {
                let rank = self.herd.iter().filter(|o| o.id != 0 && o.pack == c.pack && o.air && o.id < c.id).count() as f32;
                if let Some(o) = self.beast(lead) {
                    let f = o.vel.with_y(0.0).normalize_or(dir_of(o.yaw));
                    let side = Vec3::new(-f.z, 0.0, f.x) * if rank as i32 % 2 == 0 { 1.0 } else { -1.0 };
                    let place = o.pos - f * (rank * 0.5 + 0.5).floor() * 1.7 + side * (rank * 0.5 + 0.5).floor() * 1.5;
                    want = o.vel.with_y(0.0) + (place - c.pos).with_y(0.0) * 0.8;
                    high = place.y;
                }
            }
        }
        let rate = if cloud { 3.0 } else { (3.4 / n.mass.max(0.3).powf(0.22)).clamp(1.3, 4.2) };
        let limb = if hunts { 14.0 } else if flees { 5.0 } else { 3.6 };
        let vy = ((high - c.pos.y) * 1.3).clamp(-limb, limb * if n.mass > 6.0 { 0.6 } else { 1.0 });
        let v = Vec3::new(want.x, vy, want.z);
        // it cannot stop in the air, and it cannot turn on the spot
        let now = c.vel.with_y(0.0);
        let turn = if cloud || now.length() < 1.5 { v } else {
            let (a, b) = (yaw_of(now), yaw_of(v.with_y(0.0)));
            let t = wrap(b - a).clamp(-2.0 * dt * rate, 2.0 * dt * rate);
            let d = dir_of(a + t) * v.with_y(0.0).length();
            Vec3::new(d.x, v.y, d.z)
        };
        c.vel += (turn - c.vel) * (dt * rate).min(1.0);
        let next = c.pos + c.vel * dt;
        // never through a wall
        let hit = r.get(next.x.floor() as i32, (next.y + 0.2).floor() as i32, next.z.floor() as i32);
        if !passable(hit) && fast()[block::id(hit) as usize].kind != block::Kind::Leaves {
            c.vel = Vec3::new(-c.vel.x * 0.4, 3.0, -c.vel.z * 0.4);
            if land.is_some() && c.t > 3.0 {
                c.goal = None;
            }
        } else {
            c.pos = next;
        }
        c.depth = 0.0;
        if c.vel.with_y(0.0).length() > 0.25 {
            let t = wrap(yaw_of(c.vel) - c.yaw);
            c.yaw = wrap(c.yaw + t * (dt * 7.0).min(1.0));
        }
        let _ = size;
    }

    // ------------------------------------------------------------- under water

    #[allow(clippy::too_many_arguments)]
    fn swim(&mut self, c: &mut Creature, n: &Nature, q: &Kind, size: f32, go: Go, dt: f32, r: &mut Reader, sol: &mut Solid) {
        let tall = q.size[1] * size;
        let Some((bed, face)) = self.pool(r, c.pos.x, c.pos.z, c.pos.y).filter(|p| c.pos.y < p.1 + 0.4) else {
            // on the bank, where it has no business
            c.depth = 0.0;
            c.hp -= dt * c.kind().hp * 0.02;
            let k = Bulk { r: 0.12, h: 0.2 };
            c.vel.y -= 20.0 * dt;
            c.vel.x *= 0.9;
            c.vel.z *= 0.9;
            let m = Vec3::splat(0.8);
            sol.gather(r, None, c.pos - m, c.pos + m);
            c.touch = space::slide(sol, r, &mut c.pos, &mut c.vel, k, dt, 0.0);
            return;
        };
        c.depth = 1.0;
        let need = (tall * 1.2).max(0.5);
        let long = q.size[2] * size;
        let mut to = go.to.normalize_or(dir_of(c.yaw));
        let speed = go.speed.max(q.walk * 0.35);
        // round in the pool, never up the bank
        let clear = |s: &mut Stage, r: &mut Reader, d: Vec3| {
            let p = c.pos + d * (0.5 + long * 0.6 + speed * 0.25);
            s.pool(r, p.x, p.z, c.pos.y).is_some_and(|q| q.1 - q.0 >= need)
        };
        if !clear(self, r, to) {
            let s = if c.id % 2 == 0 { 1.0 } else { -1.0 };
            to = [0.6f32, -0.6, 1.2, -1.2, 1.9, -1.9, 2.6, PI].iter().map(|a| Quat::from_rotation_y(a * s) * to).find(|d| clear(self, r, *d)).unwrap_or(-to);
        } else if !matches!(c.urge, Urge::Flee(_) | Urge::Hunt(_) | Urge::Stalk(_)) {
            let a = (self.time * 0.35 + c.id as f32 * 1.7).sin() * 0.7 + (self.time * 0.11 + c.id as f32).cos() * 0.5;
            to = Quat::from_rotation_y(a * dt * 3.0) * to;
        }
        let deep = match c.kind { JELLYFISH => 0.6 + 0.3 * (self.time * 0.05 + c.id as f32).sin(), SHARK => 0.80, CARP | EEL => 0.15, _ => 0.35 + 0.3 * (self.time * 0.07 + c.id as f32).sin() };
        let mut y = bed + 0.1 + (face - bed - tall - 0.15).max(0.0) * deep;
        if let Urge::Hunt(p) = c.urge {
            if let Some((at, ..)) = self.target(p) {
                y = at.y.clamp(bed + 0.1, face - 0.1);
            }
        }
        let v = to * speed;
        c.vel += (Vec3::new(v.x, ((y - c.pos.y) * 1.4).clamp(-speed.max(0.5), speed.max(0.5)), v.z) - c.vel) * (dt * 3.4).min(1.0);
        let next = c.pos + c.vel * dt;
        if self.pool(r, next.x, next.z, c.pos.y).is_some_and(|q| q.1 - q.0 >= need * 0.8) {
            c.pos = next;
            c.pos.y = c.pos.y.clamp(bed + 0.02, (face - tall * 0.5).max(bed + 0.02));
        } else {
            c.vel *= -0.3;
            c.yaw = wrap(c.yaw + 0.6);
        }
        let t = wrap(yaw_of(to) - c.yaw);
        c.yaw = wrap(c.yaw + t * (dt * if matches!(c.urge, Urge::Flee(_)) { 9.0 } else { 3.0 }).min(1.0));
        c.doing = Doing::Swim;
        let _ = n;
    }

    /// What is left of it stays where it fell, until it does not.
    #[allow(clippy::too_many_arguments)]
    fn lie_dead(&mut self, c: &mut Creature, n: &Nature, q: &Kind, size: f32, dt: f32, r: &mut Reader, sol: &mut Solid) {
        c.doing = Doing::Dead;
        (c.alarm, c.air, c.perch) = (0.0, false, false);
        // small things take over where the large ones left off
        c.left = (c.left - dt * self.soc.pace / 1440.0 * if n.mass < 4.0 { 0.9 } else { 0.10 }).max(0.0);
        if c.t > 6.0 && c.touch.ground && c.vel.length_squared() < 0.01 {
            c.vel = Vec3::ZERO;
            return;
        }
        let k = Bulk { r: (q.size[0] * 0.5 * size).clamp(0.08, 0.4), h: (q.size[1] * size * 0.4).clamp(0.10, 0.8) };
        c.vel.y -= 20.0 * dt;
        (c.vel.x, c.vel.z) = (c.vel.x * (1.0 - dt * 5.0).max(0.0), c.vel.z * (1.0 - dt * 5.0).max(0.0));
        if c.touch.water > 0.2 {
            c.vel.y += 24.0 * dt;
            c.vel.y *= 0.86;
        }
        let m = Vec3::splat(k.r + 0.4) + c.vel.abs() * dt;
        sol.gather(r, None, c.pos - m, c.pos + m + Vec3::Y * k.h);
        c.touch = space::slide(sol, r, &mut c.pos, &mut c.vel, k, dt, 0.0);
        c.depth = c.touch.water.min(1.0);
    }
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
