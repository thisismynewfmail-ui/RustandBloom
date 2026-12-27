//! Violence, and the ways people avoid it.

use super::item::{self, *};
use super::live::*;
use super::med::Part;
use super::person::{Id, *};
use super::space;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::body::wardrobe::Slot;
use crate::world::chunk::Reader;
use glam::Vec3;

/// Coins for each point somebody is wanted for.
const FINE: f32 = 1.5;

/// Protection over a part, 0..1, from what someone is wearing.
pub fn armour(p: &Person, part: Part) -> f32 {
    let slots: &[Slot] = match part.region() {
        0 => &[Slot::Hat, Slot::Face],
        1 => &[Slot::OuterTop, Slot::Jacket],
        2 | 3 => &[Slot::Jacket, Slot::Hands, Slot::OuterTop],
        _ => &[Slot::OuterBottom, Slot::FeetOuter],
    };
    slots.iter().filter_map(|s| p.wear.get(*s)).map(|g| g.def().armor * (1.15 - 0.15 * g.quality as f32)).fold(0.0, f32::max)
}

/// The best thing to hand for hurting someone, or for stopping them.
pub fn best_arm(p: &Person, gentle: bool) -> Option<(u16, Arm)> {
    p.bag
        .iter()
        .chain(p.hand.iter())
        .filter_map(|s| if let What::Weapon(a) = s.def().kind { Some((s.id, a)) } else { None })
        .filter(|(_, a)| a.ammo == 0 || p.bag.count(a.ammo) > 0 || a.how == How::Shock)
        .max_by(|x, y| {
            let v = |a: &Arm| if gentle { if a.how == How::Shock { 100.0 } else { -a.damage } } else { a.damage * a.pellets as f32 / a.pace.max(0.2) + a.reach.min(40.0) };
            v(&x.1).total_cmp(&v(&y.1))
        })
}

impl Stage {
    /// One step of a fight or an arrest. Returns where the feet want to go.
    pub fn fight(&mut self, a: &mut Live, foe: Id, t: f32, dt: f32, arrest: bool) -> Vec3 {
        let mut want = Vec3::ZERO;
        let Some(s) = self.shade(foe).copied() else {
            self.stand_down(a);
            return want;
        };
        let me = self.soc.p_mut(a.id).pheno();
        let q = self.soc.p(a.id);
        let (plight, wits, muscle) = (q.body.plight(), q.body.wits, q.muscle);
        let arms = q.body.arms();
        let grown = q.adult(&self.soc.clock);
        let best = best_arm(q, arrest);
        let d = s.pos - a.pos;
        let dist = d.length();
        // enough is enough
        let nerve = 0.55 + 0.18 * me.temper.aggro + 0.15 * me.temper.self_control - 0.18 * me.temper.neuro + if q.role.armed() { 0.25 } else { 0.0 };
        if plight > nerve || (s.down && !arrest) || !grown || t > 60.0 {
            let run = plight > nerve;
            self.stand_down(a);
            if run {
                a.react = if dist < 3.0 && a.rng.chance(0.5) { React::Yield { to: foe, t: 5.0 } } else { React::Flee { from: s.pos, t: 12.0 } };
                self.utter(a, foe, &if dist < 3.0 { Topic::Yield } else { Topic::Fear });
            }
            return want;
        }
        let yields = matches!(self.get(foe).map(|f| f.react), Some(React::Yield { .. })) || s.down;
        if arrest && (yields || foe == PLAYER && !s.drawn && t > 0.5) && dist < 1.8 {
            self.take_in(a, foe);
            return want;
        }
        if t <= 0.0 && a.say.is_none() {
            self.utter(a, foe, &if arrest { Topic::Halt } else { Topic::Threat });
        }
        let (id, arm) = best.unwrap_or((0, Arm { how: How::Blunt, damage: 9.0 + 9.0 * muscle, reach: 1.25, pace: 0.7, ammo: 0, load: 0, spread: 0.0, pellets: 1, two: false, noise: 4.0 }));
        a.hold = [0, id];
        a.drawn = id != 0;
        let ranged = matches!(arm.how, How::Gun | How::Bow);
        a.focus = Focus { at: s.eye, who: foe, pull: 2.0, until: self.time + 0.3 };
        self.turn(a, yaw_of(d), dt * 1.6);
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let clear = dist < 2.0 || space::sight(&mut r, a.eye(), s.eye - Vec3::Y * 0.4) > 0.4;
        let near = if ranged { 7.0 } else { 0.0 };
        let far = if ranged { arm.reach.min(24.0) } else { arm.reach * 0.82 + 0.2 };
        if !clear || dist > far {
            match self.go(a, s.pos, if ranged { 6.0 } else { 0.9 }, Pace::Run, dt) {
                Reach::Going(v) => want = v,
                Reach::There => {}
                Reach::Cannot => {
                    self.stand_down(a);
                    return want;
                }
            }
            a.aim = 0.0;
        } else if dist < near {
            want = -d.normalize_or_zero() * 2.4;
        } else if a.cool > 0.0 {
            // circle, never standing where one was
            let side = if (self.time * 0.4 + a.id as f32).sin() > 0.0 { 1.0 } else { -1.0 };
            want = Vec3::new(-d.z, 0.0, d.x).normalize_or_zero() * side * 1.1;
        }
        if clear && dist <= far + 0.4 {
            if ranged {
                a.act = if arm.how == How::Bow { Act::DrawBow } else if arm.two { Act::AimRifle } else { Act::AimPistol };
                a.tgt = Some(s.eye - Vec3::Y * 0.35);
                a.aim += dt;
                let steady = 0.5 + 0.5 * (1.0 - self.soc.p(a.id).skill(Skill::Aim));
                if a.aim > steady && a.cool <= 0.0 {
                    let aim = s.eye - Vec3::Y * 0.3 + s.vel * 0.05;
                    let from = a.eye() - Vec3::Y * 0.12 + dir_of(a.yaw) * 0.45;
                    let spread = arm.spread + 5.0 * (1.0 - self.soc.p(a.id).skill(Skill::Aim)) * (1.0 + 0.6 * me.temper.neuro.max(0.0)) + if arms[1] < 0.6 { 4.0 } else { 0.0 };
                    a.cool = arm.pace * 1.3 + a.rng.range(0.1, 0.5);
                    if a.load == 0 {
                        a.load = arm.load as u32;
                        a.act = Act::Reload;
                        a.cool = 1.9;
                        a.aim = 0.0;
                    } else {
                        a.load -= 1;
                        if arm.ammo != 0 && a.id != PLAYER {
                            self.soc.p_mut(a.id).bag.take(arm.ammo, 1);
                        }
                        self.shoot(a.id, from, aim - from, &arm, spread);
                        a.act = Act::Fire;
                    }
                }
            } else {
                a.act = if a.cool > 0.0 { if a.cool < arm.pace * 0.55 { Act::Guard } else { a.act } } else { Act::Guard };
                if a.cool <= 0.0 && arms[1].max(arms[0]) > 0.15 && wits > 0.3 {
                    a.cool = arm.pace * a.rng.range(1.1, 1.9);
                    a.act = match arm.how { How::Edge => Act::Slash, How::Point | How::Shock => Act::Stab, _ => if a.rng.chance(0.25) { Act::Kick } else { Act::Punch } };
                    let skill = self.soc.p(a.id).skill(Skill::Fight);
                    let dodge = 0.10 + 0.35 * self.soc.p(foe).skill(Skill::Fight) * (s.vel.length() > 0.5) as u8 as f32;
                    if a.rng.chance(0.55 + 0.4 * skill - dodge) {
                        let h = a.rng.normal(0.72, 0.16).clamp(0.1, 0.98);
                        let side = a.rng.range(-0.8, 0.8);
                        let k = 0.75 + 0.5 * self.soc.p(a.id).muscle + 0.3 * skill;
                        self.wound(foe, a.id, h, side, &arm, k, d.normalize_or_zero());
                    } else {
                        self.events.push(Event::Sound { name: "swish", at: a.pos + Vec3::Y, loud: 0.4 });
                    }
                    self.soc.p_mut(a.id).practise(Skill::Fight, 0.15);
                }
            }
        }
        // still at it
        match &mut a.react {
            React::Fight { t, .. } | React::Arrest { t, .. } => *t += dt,
            _ => {}
        }
        want
    }

    pub fn stand_down(&mut self, a: &mut Live) {
        a.react = React::None;
        a.act = Act::None;
        a.tgt = None;
        a.hold = [0; 2];
        a.drawn = false;
        a.aim = 0.0;
        a.halt();
    }

    /// What it would cost the player to be taken by the arm just now.
    pub fn bounty(&self) -> f32 {
        self.fine(PLAYER)
    }
    /// And what it would cost anybody else.
    pub fn fine(&self, id: Id) -> f32 {
        self.soc.p(id).wanted * FINE
    }

    /// Taken by the arm: a fine if they can pay, a cell if they cannot.
    fn take_in(&mut self, a: &mut Live, who: Id) {
        let town = self.soc.p(a.id).town;
        let known = self.soc.holds_against(a.id, who);
        let q = self.soc.p_mut(who);
        let fine = q.wanted.max(known) * FINE;
        let paid = fine.min(q.coins);
        q.coins -= paid;
        let owed = fine - paid;
        self.soc.settle_up(who);
        self.soc.towns[town as usize].treasury += paid;
        self.soc.deed(Deed::Arrested, a.id, who, town, None, String::new());
        if who == PLAYER {
            if owed > 0.5 {
                let hours = (6.0 + owed * 1.5).min(24.0);
                self.toast(super::tidings::Tone::Warn, format!("Arrested. They took {paid:.0} coins, and will have {hours:.0} hours of your life for the rest."));
                self.events.push(Event::Jailed { hours });
            } else {
                self.toast(super::tidings::Tone::Warn, format!("Arrested and fined {paid:.0} coins."));
            }
        } else {
            let hours = 6.0 + owed * 1.5;
            let cell = self.cell(town);
            if let Some(b) = self.get_mut(who) {
                b.react = React::None;
                b.act = Act::None;
                b.drawn = false;
                if let Some(c) = cell {
                    b.plan.clear();
                    b.halt();
                    b.plan.push_back(Step::Go { to: c, ok: 1.5, pace: Pace::Walk });
                    b.plan.push_back(Step::Stay(Stay::Seat));
                }
            }
            let until = self.soc.clock.t + hours as f64 * 60.0;
            if let Some(e) = &mut self.soc.errands[who as usize] {
                e.until = until;
                e.why = "behind bars".into();
            }
        }
        self.soc.p_mut(a.id).practise(Skill::Fight, 0.5);
        self.stand_down(a);
    }
    fn cell(&self, town: u16) -> Option<Vec3> {
        let t = &self.soc.land.towns[town as usize];
        t.lots.iter().flat_map(|l| &l.spots).find(|s| matches!(s.room, "cell" | "cells")).map(|s| Vec3::from(s.at))
    }

    /// A shot or an arrow, scattered by an unsteady hand.
    pub fn shoot(&mut self, by: Id, from: Vec3, dir: Vec3, arm: &Arm, spread: f32) {
        self.events.push(Event::Sound { name: match arm.how { How::Bow => "bow", _ if arm.pellets > 1 => "shotgun", _ if arm.damage > 50.0 => "rifle", _ => "pistol" }, at: from, loud: if arm.how == How::Bow { 0.4 } else { 1.0 } });
        self.noises.push(Noise { at: from, loud: arm.noise, by, dire: arm.how != How::Bow, plea: Plea::None });
        let dir = dir.normalize_or(Vec3::NEG_Z);
        let store = self.store.clone();
        for _ in 0..arm.pellets.max(1) {
            let s = spread.to_radians();
            let up = if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
            let x = dir.cross(up).normalize();
            let y = x.cross(dir);
            let (e, f) = (self.rng.gauss() * s * 0.5, self.rng.gauss() * s * 0.5);
            let d = (dir + x * e + y * f).normalize();
            let mut r = Reader::new(&store);
            let wall = space::cast(&mut r, from, d, arm.reach, false);
            let mut most = wall.map_or(arm.reach, |h| h.dist);
            // the first body along the way
            let inv = d.map(|v| if v.abs() < 1e-6 { 1e6 } else { 1.0 / v });
            let mut hit: Option<(f32, Shade)> = None;
            for q in &self.shades {
                if q.id == by {
                    continue;
                }
                let (lo, hi) = hull(q);
                if let Some((t, _)) = space::ray_box(from, inv, lo, hi) {
                    if t < most {
                        most = t;
                        hit = Some((t, *q));
                    }
                }
            }
            let end = from + d * most;
            self.events.push(Event::Shot { from, to: end, by });
            if let Some((_, q)) = hit {
                let h = ((end.y - q.pos.y) / q.tall.max(0.4)).clamp(0.02, 0.99);
                let right = Vec3::new(q.yaw.cos(), 0.0, -q.yaw.sin());
                let side = ((end - q.pos).dot(right) / 0.26).clamp(-1.0, 1.0);
                self.wound(q.id, by, h, side, arm, 1.0, d);
            } else if wall.is_some() {
                self.events.push(Event::Spark { at: end });
            }
        }
    }

    /// A blow lands: on whom, at what height, from whose hand.
    #[allow(clippy::too_many_arguments)]
    pub fn wound(&mut self, who: Id, by: Id, h: f32, side: f32, arm: &Arm, k: f32, dir: Vec3) {
        if self.wound_other(who, by, arm, k, dir) || who == PLAYER && (self.god || self.creative) {
            return;
        }
        let Some(s) = self.shade(who).copied() else { return };
        let front = dir.dot(dir_of(s.yaw)) < 0.2;
        let mut r = self.rng.fork("wound");
        let part = Part::at(h, side, front, &mut r);
        let ph = self.soc.p_mut(who).pheno();
        let cover = armour(self.soc.p(who), part);
        let was = self.soc.p(who).body.conscious();
        let mut b = self.soc.p_mut(who).body.strike(part, arm.how, arm.damage * k, cover, &ph.med, &mut self.rng);
        if self.soc.p(who).fate.deathless {
            // it hurts, and that is all it does
            (b.killed, b.downed) = (false, false);
            let whole = &mut self.soc.p_mut(who).body;
            whole.endure(whole.health(), 0.0);
        }
        let at = s.pos + Vec3::Y * h * s.tall;
        self.events.push(Event::Strike { who, part, dir, force: b.depth });
        self.say_blow(who, by, arm.how, part);
        // blood finds its way onto everything
        if !matches!(arm.how, How::Shock | How::Blunt) || b.depth > 0.6 {
            self.events.push(Event::Blood { at, dir, amount: b.depth });
            for g in &mut self.soc.p_mut(who).wear.items {
                g.blood = (g.blood + b.depth * 0.12).min(1.0);
            }
            if arm.reach < 3.0 && by > 0 {
                for g in &mut self.soc.p_mut(by).wear.items {
                    g.blood = (g.blood + b.depth * 0.05).min(1.0);
                }
            }
        }
        self.events.push(Event::Sound { name: match arm.how { How::Shock => "zap", How::Edge | How::Point => "slash", How::Blunt => "thud", _ => "flesh" }, at, loud: 0.8 });
        self.noises.push(Noise { at, loud: 8.0, by, dire: b.depth > 0.3, plea: Plea::None });
        let town = self.soc.p(who).town;
        let act = match arm.how { How::Gun | How::Bow => Deed::Shot, How::Shock => Deed::Shocked, _ => Deed::Hit };
        let known = self.soc.p(who).memory.iter().any(|m| m.act == act && m.by == by && (m.when - self.soc.clock.t).abs() < 20.0);
        if !known && by != 0 && !super::beast::is_beast(by) {
            self.soc.deed(act, by, who, town, None, String::new());
            // everyone who saw it knows, and some of them will do something about it
            let seen = self.onlookers(&[by, who]);
            self.soc.wrong(act, by, who, act.weigh().0, s.pos.into(), &seen);
        }
        if who == PLAYER {
            self.events.push(Event::Hurt { part, force: b.depth });
            if b.killed {
                self.soc.die(PLAYER, "violence", by);
                self.events.push(Event::Died { who });
            }
            return;
        }
        let i = self.at.get(&who).copied();
        let mut a = i.and_then(|i| self.live[i].take());
        if let Some(a) = &mut a {
            self.dismount(a);
            a.chat = None;
            a.feel("pain", b.depth.min(1.0));
            a.feel("fear", 0.4);
            a.feel("surprise", 0.6);
            a.felt.push(Felt { part, by, force: b.depth, t: 0.0, kind: if arm.how == How::Shock { Feel::Current } else { Feel::Blow } });
            a.vel += dir * (1.2 + 2.6 * b.depth.min(1.0));
            a.halt();
            let armed = best_arm(self.soc.p(who), false).is_some();
            let bold = 0.35 * ph.temper.aggro - 0.3 * ph.temper.neuro + if armed { 0.7 } else { 0.0 } + self.soc.p(who).muscle - 0.6;
            let grown = self.soc.p(who).adult(&self.soc.clock);
            a.react = if b.downed || b.killed || !self.soc.p(who).body.conscious() {
                React::Down { t: 3.0 + b.depth * 6.0 }
            } else if grown && bold > 0.1 && self.soc.p(who).body.plight() < 0.6 && by != 0 {
                React::Fight { foe: by, t: 0.01 }
            } else {
                React::Flee { from: s.pos - dir * 2.0, t: 12.0 }
            };
            if was && !b.killed && a.say.is_none() {
                self.utter(a, by, &Topic::Pain);
            }
            a.look_key = self.soc.p(who).look_key();
        }
        if let Some(i) = i {
            self.live[i] = a;
        }
        if b.killed {
            self.kill(who, by, match arm.how { How::Gun => "a gunshot", How::Bow => "an arrow", How::Edge | How::Point => "a blade", How::Shock => "the current", How::Blunt => "a beating" });
        }
    }

    pub fn kill(&mut self, who: Id, by: Id, how: &str) {
        if self.soc.p(who).fate.deathless {
            return;
        }
        let by = if super::beast::is_beast(by) { 0 } else { by };
        let seen = self.onlookers(&[by, who]);
        self.unleash(who, false);
        self.soc.live.remove(&who);
        self.soc.die_before(who, how, by, &seen);
        for w in seen {
            if let Some(a) = self.get_mut(w) {
                a.pressed = 0.0;
            }
        }
        if by > 0 && !self.soc.p(by).role.law() {
            let (town, now) = (self.soc.p(who).town, self.soc.clock.t);
            self.soc.p_mut(by).remember(Memory { when: now, act: Deed::Killed, by, to: who, place: town, feel: -0.6, sure: 1.0, from: 0, note: how.into() });
        }
        if let Some(a) = self.get_mut(who) {
            a.react = React::Down { t: 1e9 };
            a.plan.clear();
        }
        self.events.push(Event::Died { who });
    }

    /// Bodies go on bleeding, healing and failing while they are in sight.
    pub fn bodies(&mut self, dt: f32) {
        let ambient = super::keep::outdoors(self.soc.cold);
        for i in 0..self.live.len() {
            let Some(a) = &self.live[i] else { continue };
            let id = a.id;
            let still = a.vel.length_squared() < 0.04;
            if !self.soc.p(id).alive() || still && self.soc.p(id).body == Default::default() {
                continue;
            }
            let effort = (a.vel.length() / 5.0).min(1.0);
            let (pos, down) = (a.pos, matches!(a.react, React::Down { .. }));
            let ph = self.soc.p_mut(id).pheno();
            let mut r = self.rng.fork("body");
            let fate = self.soc.p(id).fate;
            let (was, whole) = (self.soc.p(id).body.wind, self.soc.p(id).body.health());
            let mut gone = self.soc.p_mut(id).body.live(dt * 1.0, effort, ambient, &ph.med, &mut r);
            if fate.deathless {
                self.soc.p_mut(id).body.endure(whole, dt);
                gone = false;
            }
            if fate.paused {
                let b = &mut self.soc.p_mut(id).body;
                b.wind = b.wind.max(was);
            }
            let bleed = self.soc.p(id).body.bleeding();
            if bleed > 0.02 && self.rng.chance((bleed * 3.0 * dt).min(0.5)) {
                self.events.push(Event::Blood { at: pos + Vec3::Y * 0.6, dir: Vec3::NEG_Y, amount: bleed.min(0.4) });
            }
            if gone {
                self.kill(id, 0, "their wounds");
            } else if !self.soc.p(id).body.conscious() && !down {
                if let Some(a) = self.get_mut(id) {
                    a.react = React::Down { t: 4.0 };
                }
            }
        }
        if self.you.here && self.soc.p(PLAYER).alive() {
            let ph = self.soc.p_mut(PLAYER).pheno();
            let effort = (self.you.vel.length() / 5.5).min(1.0);
            let mut r = self.rng.fork("you");
            let skin = super::keep::ambient(self.keep.feels + effort * 3.0);
            if self.soc.p_mut(PLAYER).body.live(dt, effort, skin, &ph.med, &mut r) {
                self.soc.die(PLAYER, "your wounds", 0);
                self.events.push(Event::Died { who: PLAYER });
            }
        }
    }

    /// Beasts and machines take blows their own way. True if this was one of them.
    fn wound_other(&mut self, who: Id, by: Id, arm: &Arm, k: f32, dir: Vec3) -> bool {
        if !super::beast::is_beast(who) {
            return false;
        }
        let iron = self.beast(who).is_some_and(|c| c.kind().machine);
        if arm.how == How::Shock {
            if let Some(c) = self.beast_mut(who) {
                c.stun = c.stun.max(if iron { 3.5 } else { 2.0 });
            }
        }
        // teeth and knives do little to plate; weight and lead do more
        let harm = arm.damage * k * match (iron, arm.how) { (true, How::Edge | How::Point | How::Bow) => 0.45, (true, How::Shock) => 1.6, _ => 1.0 };
        let at = self.beast(who).map(|c| c.pos).unwrap_or_default();
        self.noises.push(Noise { at, loud: 9.0, by, dire: iron, plea: Plea::None });
        self.hurt_beast(who, by, harm, dir);
        true
    }
}

/// The box a shot has to pass through.
pub fn hull(s: &Shade) -> (Vec3, Vec3) {
    use crate::anim::Stance;
    let r = s.wide;
    match s.stance {
        Stance::Lie | Stance::Side | Stance::Down => (s.pos - Vec3::new(0.75, 0.0, 0.75), s.pos + Vec3::new(0.75, 0.6 + (s.eye.y - s.pos.y).max(0.0) * 0.6, 0.75)),
        _ => (s.pos - Vec3::new(r, 0.0, r), Vec3::new(s.pos.x + r, s.eye.y + 0.16, s.pos.z + r)),
    }
}

/// Name of the thing in someone's hand, for lines and labels.
pub fn arm_name(id: u16) -> &'static str {
    if id == 0 { "bare hands" } else { item::def(id).name }
}
