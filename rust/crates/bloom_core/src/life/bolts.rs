//! What comes out of a weapon, and what it does where it arrives.
//!
//! Lead and light are there at once. An arrow, a ball of star fire, a bomb and a tongue of flame take their time,
//! and can be stepped out of the way of. Current looks for whoever is nearest, and then for whoever is nearest to
//! them. All of them end in [`Stage::land`], which is where a weapon stops being a number and becomes a hole in
//! a particular part of a particular person.

use super::fight::hull;
use super::item::*;
use super::live::*;
use super::med::Part;
use super::person::Id;
use super::space;
use super::stage::*;
use crate::anim::Stance;
use crate::rng::Rng;
use crate::world::block;
use crate::world::chunk::Reader;
use glam::Vec3;

/// Where one of the things that came out of a weapon ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct End {
    pub at: Vec3,
    pub normal: Vec3,
    /// what it struck, if that was not somebody: a block, or 0
    pub on: u16,
    pub who: Id,
}

/// Something that takes its time.
#[derive(Clone, Debug)]
pub struct Bolt {
    pub id: u32,
    pub by: Id,
    pub arm: Arm,
    pub pos: Vec3,
    pub vel: Vec3,
    /// how fast it falls, metres a second a second
    pub fall: f32,
    pub age: f32,
    pub life: f32,
    pub k: f32,
    pub skips: u8,
    /// those it has been through already
    pub past: Vec<Id>,
}

/// How hard a thing falls that has been let go of.
pub(super) fn weighs(how: How, c: Option<Class>) -> f32 {
    match (how, c) {
        (How::Bow, _) => 7.0,
        (How::Blast, _) | (_, Some(Class::Thumper)) => 13.0,
        (How::Fire, _) => 2.4,
        _ => 0.0,
    }
}

impl Stage {
    /// It goes off. `from` is the end of the barrel, `spread` how unsteadily it is held besides its own scatter,
    /// degrees, and `k` how much harder than usual it hits.
    #[allow(clippy::too_many_arguments)]
    pub fn discharge(&mut self, by: Id, arm: &Arm, from: Vec3, dir: Vec3, spread: f32, k: f32, charge: f32) {
        let dire = arm.noise > 12.0;
        self.noises.push(Noise { at: from, loud: arm.noise, by, dire, plea: Plea::None });
        let dir = dir.normalize_or(Vec3::NEG_Z);
        let mut k = k * (1.0 + 1.1 * charge);
        if arm.has(Trick::Sun) {
            k *= 0.85 + 0.45 * self.you.sky_light(&self.soc.clock);
        }
        let c = arm.class();
        if c == Some(Class::Arc) {
            self.leap_across(by, arm, from, dir, k);
            return;
        }
        let shots = arm.pellets.max(1) as u32 * if arm.has(Trick::Triple) { 3 } else { 1 };
        let k = if arm.has(Trick::Triple) { k * 0.55 } else { k };
        let mut ends = vec![];
        // (an unsteady hand sends all of it the wrong way, and not each pellet somewhere else)
        let dir = scatter(dir, spread, &mut self.rng);
        for _ in 0..shots {
            let d = scatter(dir, arm.spread, &mut self.rng);
            if arm.speed > 0.0 {
                let v = d * arm.speed * self.rng.range(0.96, 1.04);
                self.loose_bolt(by, arm, from, v, k);
            } else {
                self.ray(by, arm, from, d, k, &mut ends);
            }
        }
        if let Some(p) = arm.piece {
            self.events.push(Event::Fired { by, piece: p, from, ends, charge });
        } else {
            for e in ends {
                self.events.push(Event::Shot { from, to: e.at, by });
            }
        }
    }

    /// Lead, or light.
    fn ray(&mut self, by: Id, arm: &Arm, from: Vec3, dir: Vec3, k: f32, ends: &mut Vec<End>) {
        let store = self.store.clone();
        let (mut from, mut d, mut k, mut left) = (from, dir, k, arm.reach);
        let mut past: Vec<Id> = vec![by];
        // through one and into the next; off one wall and into another
        for _ in 0..4 {
            let mut r = Reader::new(&store);
            let wall = space::cast(&mut r, from, d, left, false);
            let most = wall.map_or(left, |h| h.dist);
            let hit = self.first_body(from, d, most, &past);
            let gone = 1.0 - left / arm.reach.max(1.0);
            // (pellets lose heart sooner than bullets)
            let tired = if arm.how == How::Shot { 1.0 - 0.75 * gone } else { 1.0 - 0.35 * gone };
            if let Some((t, q)) = hit {
                let at = from + d * t;
                ends.push(End { at, normal: -d, on: 0, who: q.id });
                self.land(q.id, by, at, d, arm, k * tired);
                past.push(q.id);
                let through = arm.has(Trick::Pierce) || matches!(arm.how, How::Heavy | How::Beam) && k > 0.5;
                if !through {
                    return;
                }
                left -= t;
                from = at;
                k *= 0.55;
                continue;
            }
            let end = from + d * most;
            let Some(h) = wall else {
                ends.push(End { at: end, normal: -d, on: 0, who: 0 });
                return;
            };
            ends.push(End { at: h.at, normal: h.normal, on: block::id(h.state), who: 0 });
            self.scar(h.at, h.normal, block::id(h.state), arm.how, (arm.damage * k / 60.0).clamp(0.25, 1.6));
            if !arm.has(Trick::Skip) || k < 0.4 {
                return;
            }
            left -= h.dist;
            d = (d - h.normal * 2.0 * d.dot(h.normal)).normalize_or(h.normal);
            from = h.at + h.normal * 0.02;
            k *= 0.65;
        }
    }

    /// The first body along a line, not counting some.
    pub(super) fn first_body(&self, from: Vec3, d: Vec3, most: f32, past: &[Id]) -> Option<(f32, Shade)> {
        let inv = d.map(|v| if v.abs() < 1e-6 { 1e6 } else { 1.0 / v });
        let (mut most, mut hit) = (most, None);
        for q in &self.shades {
            if past.contains(&q.id) {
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
        hit
    }

    /// Current, through the air: to whoever is nearest to where it is pointed, and on from there.
    fn leap_across(&mut self, by: Id, arm: &Arm, from: Vec3, dir: Vec3, k: f32) {
        let mut path = vec![from];
        let mut past = vec![by];
        let store = self.store.clone();
        let mut here = from;
        let jumps = if arm.has(Trick::Chain) { 4 } else { 2 };
        for n in 0..jumps {
            let reach = if n == 0 { arm.reach } else { 4.2 };
            let next = self
                .shades
                .iter()
                .filter(|q| !past.contains(&q.id))
                .filter_map(|q| {
                    let at = q.middle(0.62);
                    let v = at - here;
                    let far = v.length();
                    let off = if n == 0 { v.normalize_or_zero().dot(dir) } else { 1.0 };
                    // iron draws it from further off
                    let far = far * if q.kind == Being::Machine || q.kind == Being::Person && self.soc.p(q.id).made() { 0.6 } else { 1.0 };
                    (far < reach && off > 0.93).then_some((far - off * 2.0, *q, at))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, q, at)) = next else { break };
            let mut r = Reader::new(&store);
            if space::sight(&mut r, here, at) < 0.4 {
                break;
            }
            path.push(at);
            past.push(q.id);
            self.land(q.id, by, at, (at - here).normalize_or(dir), arm, k * 0.72f32.powi(n));
            here = at;
        }
        if path.len() == 1 {
            // nobody there: into the ground, or nowhere
            let mut r = Reader::new(&store);
            let d = scatter(dir, 9.0, &mut self.rng);
            match space::cast(&mut r, from, d, arm.reach, true) {
                Some(h) => {
                    path.push(h.at);
                    self.scar(h.at, h.normal, block::id(h.state), How::Shock, 0.5);
                }
                None => path.push(from + d * arm.reach * 0.7),
            }
        }
        if let Some(p) = arm.piece {
            self.events.push(Event::Arced { by, piece: p, path, force: k });
        }
    }

    fn loose_bolt(&mut self, by: Id, arm: &Arm, from: Vec3, vel: Vec3, k: f32) {
        self.next_bolt = self.next_bolt.wrapping_add(1);
        let id = self.next_bolt;
        let fall = weighs(arm.how, arm.class());
        let life = match arm.how { How::Fire => arm.reach / arm.speed.max(1.0) * 1.25, How::Blast => 3.0, _ => (arm.reach / arm.speed.max(1.0) * 1.6).max(0.5) };
        let skips = if arm.has(Trick::Skip) { 2 } else if arm.how == How::Blast { 2 } else { 0 };
        if let Some(p) = arm.piece {
            self.events.push(Event::Loosed { id, by, piece: p, from, vel, fall });
        }
        self.bolts.push(Bolt { id, by, arm: *arm, pos: from, vel, fall, age: 0.0, life, k, skips, past: vec![by] });
        if self.bolts.len() > 400 {
            self.bolts.remove(0);
        }
    }

    /// Everything on its way goes on for a step.
    pub(super) fn fly(&mut self, dt: f32) {
        if self.bolts.is_empty() {
            return;
        }
        let store = self.store.clone();
        for mut b in std::mem::take(&mut self.bolts) {
            b.age += dt;
            if b.arm.has(Trick::Seek) {
                self.lean_toward(&mut b, dt);
            }
            b.vel.y -= b.fall * dt;
            let step = b.vel * dt;
            let (d, far) = (step.normalize_or(Vec3::NEG_Y), step.length());
            let mut r = Reader::new(&store);
            let wall = space::cast(&mut r, b.pos, d, far, b.arm.how == How::Fire);
            let most = wall.map_or(far, |h| h.dist);
            if let Some((t, q)) = self.first_body(b.pos, d, most, &b.past) {
                let at = b.pos + d * t;
                b.past.push(q.id);
                if b.arm.how == How::Blast {
                    self.events.push(Event::Landed { id: b.id, at, normal: -d, on: 0, who: q.id });
                    self.burst(at, b.by, &b.arm, b.k);
                    continue;
                }
                self.land(q.id, b.by, at, d, &b.arm, b.k);
                // a flame licks round people; anything that pierces goes on
                if b.arm.has(Trick::Pierce) || b.arm.how == How::Fire {
                    b.k *= 0.6;
                    b.pos = at + d * 0.3;
                    self.bolts.push(b);
                } else {
                    self.events.push(Event::Landed { id: b.id, at, normal: -d, on: 0, who: q.id });
                }
                continue;
            }
            if let Some(h) = wall {
                let on = block::id(h.state);
                if b.skips > 0 && b.vel.length() > 5.0 {
                    b.skips -= 1;
                    b.vel = (b.vel - h.normal * 2.0 * b.vel.dot(h.normal)) * 0.55;
                    b.pos = h.at + h.normal * 0.05;
                    self.events.push(Event::Bounced { id: b.id, at: b.pos, vel: b.vel });
                    self.bolts.push(b);
                    continue;
                }
                self.events.push(Event::Landed { id: b.id, at: h.at, normal: h.normal, on, who: 0 });
                if b.arm.how == How::Blast || b.arm.extra.is_some_and(|e| e.0 == How::Blast) {
                    self.burst(h.at + h.normal * 0.1, b.by, &b.arm, b.k);
                } else {
                    self.scar(h.at, h.normal, on, b.arm.how, (b.arm.damage / 50.0).clamp(0.3, 1.2));
                }
                continue;
            }
            b.pos += step;
            if b.age > b.life {
                self.events.push(Event::Landed { id: b.id, at: b.pos, normal: Vec3::Y, on: 0, who: 0 });
                if b.arm.how == How::Blast {
                    self.burst(b.pos, b.by, &b.arm, b.k);
                }
                continue;
            }
            self.bolts.push(b);
        }
    }
    /// Some of them know where they would rather go.
    fn lean_toward(&self, b: &mut Bolt, dt: f32) {
        let v = b.vel.normalize_or(Vec3::NEG_Z);
        let best = self.shades.iter().filter(|q| !b.past.contains(&q.id) && !q.down).map(|q| q.middle(0.6) - b.pos).filter(|d| d.length() < 14.0 && d.normalize_or_zero().dot(v) > 0.82).min_by(|a, c| a.length().total_cmp(&c.length()));
        if let Some(d) = best {
            b.vel = (v + (d.normalize_or(v) - v) * (dt * 3.2).min(1.0)).normalize_or(v) * b.vel.length();
        }
    }

    /// It goes off, and takes in whoever is standing about.
    pub fn burst(&mut self, at: Vec3, by: Id, arm: &Arm, k: f32) {
        let size = (1.6 + arm.damage * k * 0.028).clamp(1.4, 6.0);
        self.events.push(Event::Burst { at, how: arm.how, size });
        self.noises.push(Noise { at, loud: 80.0, by, dire: true, plea: Plea::None });
        let store = self.store.clone();
        let v: Vec<Shade> = self.shades.iter().filter(|q| (q.middle(0.5) - at).length() < size + 0.5).copied().collect();
        for q in v {
            let mid = q.middle(0.5);
            let mut r = Reader::new(&store);
            if space::sight(&mut r, at + Vec3::Y * 0.15, mid) < 0.3 {
                continue;
            }
            let near = 1.0 - ((mid - at).length() / (size + 0.5)).clamp(0.0, 1.0);
            let d = (mid - at + Vec3::Y * 0.4).normalize_or(Vec3::Y);
            let hit = mid + Vec3::Y * self.rng.range(-0.3, 0.3) * if q.head { 0.3 } else { q.tall };
            self.land(q.id, by, hit - d * 0.25, d, &Arm { how: How::Blast, ..*arm }, k * (0.25 + 0.9 * near));
        }
        let mut r = Reader::new(&store);
        if let Some(h) = space::cast(&mut r, at + Vec3::Y * 0.3, Vec3::NEG_Y, 2.5, false) {
            self.scar(h.at, h.normal, block::id(h.state), How::Blast, size * 0.5);
        }
    }

    fn scar(&mut self, at: Vec3, normal: Vec3, on: u16, how: How, size: f32) {
        self.events.push(Event::Scar { at, normal, on, how, size });
    }

    /// Something arrives in somebody, just here.
    pub fn land(&mut self, who: Id, by: Id, at: Vec3, dir: Vec3, arm: &Arm, k: f32) {
        let Some(s) = self.shade(who).copied() else { return };
        let mut r = self.rng.fork("where");
        let (h, side, turn) = whereabouts(&s, at, &mut r);
        self.wound_at(who, by, h, side, turn, arm, k, dir);
    }
}

/// How high up, how far to their own right (-1 .. 1), and how far round from the middle of the front (0 .. 1, by
/// way of their right side) a point of the world is on somebody.
pub fn whereabouts(s: &Shade, at: Vec3, r: &mut Rng) -> (f32, f32, f32) {
    let q = at - s.pos;
    let ahead = dir_of(s.yaw);
    let right = Vec3::new(s.yaw.cos(), 0.0, -s.yaw.sin());
    if matches!(s.stance, Stance::Lie | Stance::Side | Stance::Down) {
        // stretched out on their back, the feet the way they were facing: the length of them is what counts
        let h = (0.5 - q.dot(ahead) / s.tall.max(0.6)).clamp(0.02, 0.97);
        return (h, (q.dot(right) / 0.26).clamp(-1.0, 1.0), r.f32());
    }
    // (whoever is sitting or kneeling has less of themselves to the metre)
    let high = ((s.eye.y - s.pos.y) / s.brow).max(s.tall * 0.35);
    let low = s.tall - high;
    let h = ((q.y + low) / s.tall.max(0.4)).clamp(0.02, 0.99);
    let (x, z) = (q.dot(right), q.dot(ahead));
    let turn = (x.atan2(z) / std::f32::consts::TAU).rem_euclid(1.0);
    // (somebody three metres tall has rather more to them than that)
    let half = if s.wide > 0.27 { s.wide * 0.963 } else { 0.26 };
    (h, (x / half).clamp(-1.0, 1.0), turn)
}

/// A direction a little off this one.
fn scatter(dir: Vec3, spread: f32, r: &mut Rng) -> Vec3 {
    let s = spread.to_radians();
    let up = if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let x = dir.cross(up).normalize_or(Vec3::X);
    let y = x.cross(dir);
    (dir + x * r.gauss() * s * 0.5 + y * r.gauss() * s * 0.5).normalize_or(dir)
}

/// Where the joints of somebody are who was born, and what those heights are in [`part_at`], which counts as people were drawn once: the head was smaller, and the shoulders were higher. So a blow finds on anybody
/// what one sees it land on, an eye where that face has it, a child's knee where a child has one.
pub struct Heights { at: [(f32, f32); 11], half: [(f32, f32); 4] }
impl Heights {
    pub fn of(s: &crate::body::shape::Shape) -> Heights {
        let q = |y: f32| (y / s.h).clamp(0.0, 1.0);
        let k = s.head_h / 8.0;
        let (low, high) = s.born.as_ref().map_or((0.805, 0.853), |b| (q(s.chin + (8.0 - b.face.foot / 8.0) * k), q(s.chin + (8.0 - b.face.top / 8.0) * k)));
        let across = |r: f32| (q(s.torso(r).y), (s.torso(r).hw / 32.0 / 0.26).max(0.05));
        Heights {
            at: [(0.0, 0.0), (q(s.ankle), 0.055), (q(s.knee), 0.257), (q(s.crotch), 0.445), (q(s.waist), 0.575), (q(s.shoulder - s.yoke * s.s), 0.70), (q(s.shoulder), 0.735), (q(s.chin), 0.765), (low, 0.805), (high, 0.853), (1.0, 1.0)],
            // half as wide as the trunk is, from the hips up: beside that there is an arm
            half: [across(18.0), across(12.0), across(6.0), across(1.5)],
        }
    }
    /// How high that would have been, and how far to one side.
    pub fn on(&self, h: f32, side: f32) -> (f32, f32) {
        let along = |v: &[(f32, f32)], x: f32| { let i = v.windows(2).position(|w| x <= w[1].0).unwrap_or(v.len() - 2); let (a, b) = (v[i], v[i + 1]); a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0).max(1e-4)).clamp(0.0, 1.0) };
        let to = along(&self.at, h);
        // (a head is as broad as it is, and a leg is found by which side of them it is on)
        let side = if (0.42..0.735).contains(&to) { side * 0.80 / along(&self.half, h).max(0.2) } else { side };
        (to, side.clamp(-1.0, 1.0))
    }
}

/// The part of the body a blow of this height and side finds, when it is known from which way it came. Heights are
/// shares of the whole, as people are drawn.
pub fn part_at(h: f32, side: f32, turn: f32, r: &mut Rng) -> Part {
    let front = !(0.25..0.75).contains(&turn);
    let right = if side.abs() < 0.10 { r.chance(0.5) } else { side > 0.0 };
    let pick = |a: Part, b: Part| if right { a } else { b };
    // from straight in front an arm hangs beside the trunk, and from the side it is in front of it
    let flank = (turn - 0.25).abs() < 0.11 || (turn - 0.75).abs() < 0.11;
    let arm = side.abs() > 0.80 || flank && r.chance(0.72);
    if h > 0.765 {
        if front && (0.805..0.853).contains(&h) && (0.24..0.61).contains(&side.abs()) && !flank { pick(Part::EyeR, Part::EyeL) } else { Part::Head }
    } else if h > 0.725 {
        Part::Neck
    } else if h > 0.605 {
        if arm { pick(Part::UpArmR, Part::UpArmL) } else if h > 0.63 { Part::Chest } else { Part::Belly }
    } else if h > 0.48 {
        if arm { pick(Part::ForeArmR, Part::ForeArmL) } else if h > 0.535 { Part::Belly } else { Part::Hips }
    } else if h > 0.42 {
        if arm { pick(Part::HandR, Part::HandL) } else if h > 0.445 { Part::Hips } else { pick(Part::ThighR, Part::ThighL) }
    } else if h > 0.257 {
        pick(Part::ThighR, Part::ThighL)
    } else if h > 0.055 {
        pick(Part::ShinR, Part::ShinL)
    } else {
        pick(Part::FootR, Part::FootL)
    }
}
/// How far down that part it is, 0 the top of it .. 1 the bottom.
pub fn down_the(p: Part, h: f32) -> f32 {
    let (top, end) = match p {
        Part::Head | Part::EyeR | Part::EyeL => (1.0, 0.765),
        Part::Neck => (0.765, 0.725),
        Part::Chest => (0.755, 0.63),
        Part::Belly => (0.63, 0.535),
        Part::Hips => (0.535, 0.445),
        Part::UpArmR | Part::UpArmL => (0.755, 0.605),
        Part::ForeArmR | Part::ForeArmL => (0.605, 0.48),
        Part::HandR | Part::HandL => (0.48, 0.42),
        Part::ThighR | Part::ThighL => (0.45, 0.257),
        Part::ShinR | Part::ShinL => (0.257, 0.055),
        Part::FootR | Part::FootL => (0.055, 0.0),
    };
    ((top - h) / (top - end)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::shape::{Condition, Shape};
    use crate::genome::{Genome, Pheno, Population, HUMAN};

    /// What one sees it land on is what it has hit: the eye where that face has its eyes, the arm where that arm hangs, and a child's knee where a child has one.
    #[test]
    fn it_hits_what_it_lands_on() {
        let mut bad = vec![];
        for (n, age) in [6.0f32, 12.0, 27.0, 34.0, 74.0, 17.0].into_iter().enumerate() {
            let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), n % 2 == 0, &mut Rng::new(9 + n as u64)));
            let s = Shape::new(&p, &Condition::natural(&p, age));
            let q = Heights::of(&s);
            let mut hits = |what: &str, y: f32, x: f32, want: &[Part]| {
                for k in 0..12 {
                    let (h, side) = q.on(y / s.h, x / 32.0 / 0.26);
                    let got = part_at(h, side, 0.0, &mut Rng::new(k));
                    if !want.contains(&got) { bad.push(format!("{what} of somebody of {age}: {got:?} ({h:.3}, {side:.2})")); break; }
                }
            };
            let (r, l) = (s.eye(1), s.eye(0));
            hits("the right eye", r.y, r.x, &[Part::EyeR]);
            hits("the left eye", l.y, l.x, &[Part::EyeL]);
            hits("the forehead", s.chin + s.head_h * 0.9, 0.0, &[Part::Head]);
            hits("the breastbone", s.torso(4.0).y, 0.0, &[Part::Chest]);
            hits("the navel", s.torso(11.5).y, 0.0, &[Part::Belly]);
            hits("the hips", s.torso(18.0).y, 0.0, &[Part::Hips]);
            hits("the right arm", s.torso(5.0).y, s.arm_at(1.0).x, &[Part::UpArmR]);
            hits("the left arm", s.torso(5.0).y, -s.arm_at(-1.0).x, &[Part::UpArmL]);
            let (th, sh) = (s.leg(1.0, 7.0), s.leg(-1.0, 18.0));
            hits("the right thigh", th.y, th.cx, &[Part::ThighR]);
            hits("the left shin", sh.y, sh.cx, &[Part::ShinL]);
            hits("the right foot", s.ankle * 0.4, th.cx, &[Part::FootR]);
        }
        assert!(bad.is_empty(), "\n  {}", bad.join("\n  "));
    }
}
