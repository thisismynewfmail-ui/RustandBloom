//! What the magpie does with somebody.
//!
//! Its head goes where it likes (`Bird::flies`); the neck has to see how it follows, and the claws hold the branch. It moves as birds do: very quickly, and then not at all. When it looks at
//! something it does not turn its beak to it, but its glass, and to do that it has to put its head on one side; when it wants it, it turns its beak to it, and that is the last moment.
//!
//! Everything it takes it plays with first (`plays`): it cannot help that. In the end it lies on the belt all the same, and it minds.

use super::magpie::{claw_at, MIRROR, neck, throat, RESTS, SITS, AWAY, BAUBLE, BIG, BIRD, GLASS, HEAD, JUNK, LEFT, LIMB, NAPE, NEST, PERCH, REACH, SHUT, TAIL, TIP, TO_BELT, WING, WOUND};
use super::porter_hands::{laid, upright};
use super::rattle_plate::{self as plate, Plate};
use super::*;
use crate::body::{Part, J};
use crate::kit::{Id, P3};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use glam::{Mat3, Quat};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Where the belt runs, and how high its top is.
const BELT_Z: f32 = 1.95;
const BELT_Y: f32 = 0.80;
/// Where they have their pockets: at the outside of the hip, on either side, for 1.65 m.
const POCKET: P3 = [0.285, 0.800, 0.030];
/// Between the two halves of the beak, a thumb's breadth behind its end.
const PINCH: P3 = [0.0, -0.057 * BIG, -0.425 * BIG];

/// How something is had by a beak.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Has {
    /// it hangs from it, and hangs straight down however the head is held; so far under it is its middle
    Hangs(f32),
    /// across it, like a twig
    Across,
}

struct Bird<'a> {
    rig: &'a Rig,
    j: &'a Job,
    p: Plate,
    k: f32,
    /// how long things take: 1 when it has time
    pace: f32,
    head: Id,
    bird: Id,
    jaw: Id,
    neck: usize,
    /// its clock; where its head is, and how it is held
    t: f32,
    at: Vec3,
    q: Quat,
    /// where on the branch it sits, how far it is turned (0: to the front, 90: to their left) and how far it leans
    x: f32,
    round: f32,
    /// from when on it has both feet on it again
    sits: f32,
    has: Option<(u8, Has)>,
    /// or something of its own, out of the nest
    own: Option<usize>,
    /// what they have, by pocket: their left, their right
    pocket: [Vec<u8>; 2],
    next: f32,
    said: f32,
    fights: f32,
    /// it is laid over whatever it is about already ([`notice`]): only the head is told where it is, and all the rest how far from where it was
    over: bool,
}

pub fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut b = Bird::begins(&mut s, rig, j);
    if j.option != 4 { b.hides(&mut s); }
    match j.option {
        1 => b.magnet(&mut s),
        2 => b.last(&mut s),
        3 => b.dear(&mut s),
        4 => b.nest(&mut s),
        _ => b.eye(&mut s),
    }
    s.done()
}

/// A head whose beak points that way, tilted so many degrees to its right.
fn beak(d: Vec3, tilt: f32) -> Quat {
    let z = -d.normalize_or(Vec3::NEG_Z);
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)) * Quat::from_rotation_z(tilt.to_radians())
}
/// One whose glass looks that way, and whose beak goes as nearly as it can along `f`.
fn glass(d: Vec3, f: Vec3) -> Quat {
    let x = d.normalize_or(Vec3::X);
    let z = -(f - x * f.dot(x)).normalize_or(if x.y.abs() < 0.9 { Vec3::Y.cross(x) } else { Vec3::Z });
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
}
/// How something of its own hangs from a beak that is held like that: straight down, and its flat side to the beak. (They lie on their backs in the nest.)
fn dangles(q: Quat) -> Quat {
    let f = q * Vec3::NEG_Z;
    yaw((-f.x).atan2(-f.z).to_degrees()) * Quat::from_rotation_x(0.9)
}
fn yaw(deg: f32) -> Quat {
    Quat::from_rotation_y(deg.to_radians())
}

impl<'a> Bird<'a> {
    fn begins(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Bird<'a> {
        let part = |n: &str| rig.bone(n);
        let (head, bird, jaw, neck) = (part("head"), part("bird"), part("jaw"), rig.cord("neck"));
        s.pays(rig, neck, 0.0, 0.0, super::magpie::neck(RESTS), Ease::Line);
        s.rides(rig, head, 0.0, 0.0, Spot::at(HEAD), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        Self::rests(s, rig);
        s.mine(part("limb"));
        s.set(part("limb"), Dof::RY, LEFT);
        for n in ["cable", "current"] { s.pays(rig, rig.cord(n), 0.0, 0.0, 0.0, Ease::Line); }
        // (the lamp in the crown is out)
        for (i, l) in rig.lamps.iter().enumerate() { if l.bone == part("crown") { s.mine_lamp(i); s.lamp(i, 0.0, 0.01, 0.04); } }
        s.mine_lamp(throat(rig));
        s.lamp(throat(rig), 0.0, 0.01, 0.0);
        // ---- what they have, and in which pocket. Whoever has said nothing has it in the one or the other
        let mut pocket = [vec![], vec![]];
        for (i, q) in j.things.iter().enumerate().filter(|(_, q)| q.there()) {
            let w = match q.from { from::POCKET_L | from::HAND_L | from::ARM_L | from::SHIN_L => 0, from::POCKET_R | from::HAND_R | from::ARM_R | from::SHIN_R | from::FIST => 1, _ => s.dice.below(2) };
            pocket[w].push(i as u8);
        }
        let n = (pocket[0].len() + pocket[1].len()) as f32;
        Bird { rig, j, p: Plate::of(rig), k: Plate::big(j), pace: (0.80 + 0.35 * j.cruel) * (1.12 - 0.055 * n).clamp(0.66, 1.0), head, bird, jaw, neck, t: 0.0, at: HEAD.into(), q: Quat::IDENTITY, x: BIRD[0], round: SITS, sits: 0.0, has: None, own: None, pocket, next: 0.0, said: -9.0, fights: if j.awake { j.fight } else { 0.0 }, over: false }
    }
    /// For something that is laid over what it is doing already.
    fn over(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Bird<'a> {
        let (head, bird, jaw, neck_) = (rig.bone("head"), rig.bone("bird"), rig.bone("jaw"), rig.cord("neck"));
        s.rides(rig, head, 0.0, 0.0, Spot::at(HEAD), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.pays(rig, neck_, 0.0, 0.0, neck(RESTS), Ease::Line);
        Bird { rig, j, p: Plate::of(rig), k: 1.0, pace: 0.9, head, bird, jaw, neck: neck_, t: 0.0, at: HEAD.into(), q: Quat::IDENTITY, x: BIRD[0], round: SITS, sits: 0.0, has: None, own: None, pocket: [vec![], vec![]], next: 0.0, said: -9.0, fights: 0.0, over: true }
    }
    /// How it sits as it begins: as the habit has it (`magpie::rests`).
    fn rests(s: &mut Score, rig: &Rig) {
        let part = |n: &str| rig.bone(n);
        let (bird, jaw) = (part("bird"), part("jaw"));
        for (leg, x) in [("leg.r", 1.0f32), ("leg.l", -1.0)] { let a = rig.arm(leg); s.rests(a, claw_at(BIRD[0], x, 0.0), Way::DOWN); s.rolled(a, 180.0); }
        s.mine(bird);
        s.set(bird, Dof::RY, SITS);
        s.mine(jaw);
        s.set(jaw, Dof::RX, 1.0);
        s.mine(part("tail"));
        s.set(part("tail"), Dof::RX, 22.0);
        for (name, x) in [("wing.r", 1.0f32), ("wing.l", -1.0)] {
            s.mine(part(name));
            s.set(part(name), Dof::RZ, x * 6.0);
            for i in 0..WING { let f = part(&format!("{name}{i}")); s.mine(f); s.set(f, Dof::RX, SHUT[0] + SHUT[1] * i as f32); }
        }
        for i in 0..TAIL { let f = part(&format!("tail{i}")); s.mine(f); s.set(f, Dof::RY, (i as f32 - 3.0) * 1.6); }
        for i in 0..5 { let f = part(&format!("crest{i}")); s.mine(f); s.set(f, Dof::RX, 24.0 + 3.0 * i as f32); }
        for (i, a) in AWAY.into_iter().enumerate() { let f = part(&format!("lens{i}")); s.mine(f); s.set(f, Dof::RX, a); }
    }
    fn part(&self, n: &str) -> Id {
        self.rig.bone(n)
    }
    fn thing(&self, i: u8) -> Thing {
        self.j.things[i as usize]
    }
    /// A place on them, for somebody of 1.65 m who stands on the plate.
    fn on(&self, p: P3) -> Vec3 {
        Plate::place(self.j, 0.0, p)
    }
    /// Where their face is, and a place so far before it.
    fn face(&self, far: f32) -> Vec3 {
        self.on([0.0, 1.45, -0.165]) + Vec3::new(0.0, 0.0, -far)
    }
    fn pocket_at(&self, w: usize) -> Vec3 {
        let x = [-1.0f32, 1.0][w];
        // (whoever is asleep has an arm hanging before it: it is come at from behind that)
        self.on([POCKET[0] * x, POCKET[1], POCKET[2] + if self.j.awake { 0.0 } else { 0.11 }])
    }

    // ------------------------------------------------------------- how it moves

    /// Its head goes there and is held like that, `secs` from now; and whatever it has goes along, and hangs.
    fn flies(&mut self, s: &mut Score, secs: f32, at: Vec3, q: Quat, e: Ease, arc: P3) {
        // (it is quick, but not so quick that nobody sees it; and with something in its beak it takes a little more care)
        let most = if matches!(e, Ease::Snap | Ease::In | Ease::Out) { 4.2 } else { 5.6 } * if self.has.is_some() || self.own.is_some() { 0.86 } else { 1.0 };
        let round = if self.has.is_some() || self.own.is_some() { self.q.angle_between(q) * 0.5 } else { 0.0 };
        let secs = secs.max(0.05).max(((at - self.at).length() + Vec3::from(arc).length() + round) / most).max(self.q.angle_between(q) / 15.0);
        s.rides(self.rig, self.head, self.t, secs, Spot::At(at), q, e, arc);
        // (as much of the neck comes out of it as that needs, a joint at a time; the rest stays where it keeps it)
        let far = (at - self.nape()).length().max((self.at.lerp(at, 0.5) + Vec3::from(arc) - self.nape()).length() - 0.15);
        s.pays(self.rig, self.neck, self.t, secs, neck(far), Ease::Soft);
        if let Some((i, Has::Hangs(far))) = self.has {
            let (o, r) = self.hangs(i, far, q);
            s.lay(i, self.t, secs, Spot::On(self.head, o), r, Ease::Soft, [0.0; 3]);
        }
        if let Some(n) = self.own { s.rides(self.rig, self.part(JUNK[n]), self.t, secs, Spot::On(self.head, PINCH.into()), q.inverse() * dangles(q), Ease::Soft, [0.0; 3]); }
        (self.at, self.q) = (at, q);
        self.t += secs;
    }
    fn waits(&mut self, s: &mut Score, secs: f32) {
        self.t += secs;
        s.end(self.t);
    }
    /// How a thing hangs from the beak when the head is held like that: measured from the head.
    fn hangs(&self, i: u8, far: f32, q: Quat) -> (Vec3, Quat) {
        let f = q * Vec3::NEG_Z;
        let side = yaw((-f.x).atan2(-f.z).to_degrees() + 90.0);
        (Vec3::from(PINCH) + q.inverse() * (Vec3::NEG_Y * far), q.inverse() * side * upright(&self.thing(i)))
    }
    /// So that the end of its beak is there, and the beak points along `d`.
    fn tip_at(&self, tip: Vec3, d: Vec3, tilt: f32) -> (Vec3, Quat) {
        let q = beak(d, tilt);
        (tip - q * Vec3::from(TIP), q)
    }
    /// The same at a pocket of theirs: its glass is on the side away from them, and the neck comes over their shoulder from behind.
    fn at_pocket(&self, w: usize, tip: Vec3, d: Vec3, tilt: f32) -> (Vec3, Quat) {
        if w == 0 { return self.tip_at(tip, d, tilt); }
        let z = -d.normalize();
        let out = Vec3::new(0.85, 0.0, -0.53);
        let x = (out - z * out.dot(z)).normalize();
        let q = Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)) * Quat::from_rotation_z(tilt.to_radians());
        (tip - q * Vec3::from(TIP), q)
    }
    /// It looks at a place with its glass, from so far off: from which side, and which way its beak goes meanwhile.
    fn eyes(&self, to: Vec3, from: Vec3, far: f32, f: Vec3) -> (Vec3, Quat) {
        let d = (to - from).normalize_or(Vec3::NEG_Z);
        let q = glass(d, f);
        (to - d * far - q * Vec3::from(GLASS), q)
    }
    /// The beak: so many degrees open.
    fn opens(&self, s: &mut Score, t: f32, secs: f32, deg: f32) {
        s.go(self.jaw, Dof::RX, t, secs, if self.over { -deg } else { 1.0 - deg }, if deg > 3.0 { Ease::Out } else { Ease::Hit });
    }
    fn crest(&self, s: &mut Score, t: f32, up: bool) {
        for i in 0..5 { let (f, down) = (self.part(&format!("crest{i}")), 24.0 + 3.0 * i as f32); s.go(f, Dof::RX, t + 0.02 * i as f32, 0.12, if up { -52.0 + 12.0 * i as f32 } else { down } - if self.over { down } else { 0.0 }, if up { Ease::Snap } else { Ease::Soft }); }
        if up { s.sound(t, "arm.mill.blade", Spot::On(self.head, Vec3::ZERO), 0.22, 1.7); }
    }
    /// One of the glasses is swung before the eye, or away from it.
    fn lens(&self, s: &mut Score, t: f32, i: usize, before: bool) {
        const TO: [f32; 3] = [128.4, 54.0, -26.3];
        let f = self.part(&format!("lens{i}"));
        s.go(f, Dof::RX, t, 0.10, if before { TO[i] } else { AWAY[i] } - if self.over { AWAY[i] } else { 0.0 }, Ease::Hit);
        s.sound(t + 0.09, "arm.mill.lens", Spot::On(self.head, GLASS.into()), 0.42, 1.0 + 0.14 * i as f32);
    }
    /// The wings, 0 shut .. 1 as wide as they go, every knife in them to be seen; the tail opens with them.
    fn spreads(&self, s: &mut Score, t: f32, secs: f32, open: f32, e: Ease) {
        for (name, x) in [("wing.r", 1.0f32), ("wing.l", -1.0)] {
            s.go(self.part(name), Dof::RZ, t, secs, x * (6.0 + 12.0 * open), e);
            s.go(self.part(name), Dof::RY, t, secs, x * 82.0 * open, e);
            for i in 0..WING { let (shut, wide) = (SHUT[0] + SHUT[1] * i as f32, 48.0 - 17.5 * i as f32); s.go(self.part(&format!("{name}{i}")), Dof::RX, t + secs * 0.03 * i as f32, secs, shut + open * (wide - shut), e); }
        }
        for i in 0..TAIL { s.go(self.part(&format!("tail{i}")), Dof::RY, t, secs, (i as f32 - 3.0) * (1.6 + 9.0 * open), e); }
        s.sound(t, "arm.mill.knives", Spot::On(self.bird, Vec3::ZERO), 0.25 + 0.4 * open, 1.2 - 0.3 * open);
    }
    fn tail(&self, s: &mut Score, t: f32, secs: f32, deg: f32) {
        s.go(self.part("tail"), Dof::RX, t, secs, deg, Ease::Snap);
    }
    /// It has let go of it.
    fn lets(&mut self, s: &mut Score) {
        s.lamp(throat(self.rig), self.t + 0.05, 0.25, 0.0);
        self.has = None;
    }
    /// With its back to them, so that they see that it has finished: as far round as whoever is before it leaves room for its tail.
    fn back(&self) -> f32 {
        if self.k > 1.2 { 118.0 } else { 164.0 }
    }
    /// It turns on the branch: 0 to the front, 90 to their left, 180 to the wall. If that is its back it has to change feet.
    fn turns(&mut self, s: &mut Score, t: f32, secs: f32, deg: f32) {
        if (deg - self.round).abs() < 2.0 { return; }
        let t = t.max(self.sits);
        let other = (deg.abs() > 90.0) != (self.round.abs() > 90.0);
        let secs = secs.max((deg - self.round).abs() / 480.0);
        self.round = deg;
        s.go(self.bird, Dof::RY, t, secs, deg, Ease::Soft);
        s.go(self.bird, Dof::Y, t, secs * 0.5, 0.07, Ease::Out);
        s.go(self.bird, Dof::Y, t + secs * 0.5, secs * 0.5, 0.0, Ease::In);
        if other { for (l, x) in [("leg.r", 1.0f32), ("leg.l", -1.0)] { let mut h = s.hand_at(self.rig.arm(l), t); s.over(&mut h, claw_at(self.x, x, deg), secs, Ease::Soft, [0.0, 0.16, 0.10 * x]); } }
        // (and it cocks its tail, or that would be in somebody's hair)
        self.tail(s, t, secs, if deg.abs() > 90.0 { -14.0 } else { 22.0 });
        s.sound(t + secs, "arm.mill.perch", Spot::On(self.bird, Vec3::ZERO), 0.35, 1.2);
        self.sits = t + secs;
    }
    fn leans(&self, s: &mut Score, t: f32, secs: f32, fore: f32, side: f32) {
        s.go(self.bird, Dof::RX, t, secs, -fore, Ease::Soft);
        s.go(self.bird, Dof::RZ, t, secs, side, Ease::Soft);
    }
    /// It hops along the branch until it is there, both feet at once, its wings out for a moment at every hop. Says when it sits. (Its head has a clock of its own.)
    fn hops(&mut self, s: &mut Score, t: f32, to: f32) -> f32 {
        let far = to - self.x;
        if far.abs() < 0.06 { return t; }
        let n = (far.abs() / 0.40).ceil();
        let mut t = t.max(self.sits);
        let legs = [("leg.r", 1.0f32), ("leg.l", -1.0)].map(|(l, x)| (self.rig.arm(l), x));
        for i in 1..=n as i32 {
            let x = self.x + far * i as f32 / n;
            s.go(self.bird, Dof::Y, t, 0.07, -0.05, Ease::Out);
            s.go(self.bird, Dof::Y, t + 0.07, 0.11, 0.17, Ease::Out);
            s.go(self.bird, Dof::Y, t + 0.18, 0.11, -0.03, Ease::In);
            s.go(self.bird, Dof::Y, t + 0.29, 0.09, 0.0, Ease::Soft);
            s.go(self.bird, Dof::X, t + 0.07, 0.22, x - BIRD[0], Ease::Soft);
            for (a, side) in legs { let mut h = s.hand_at(a, t + 0.07); s.over(&mut h, claw_at(x, side, self.round), 0.22, Ease::Soft, [0.0, 0.14, 0.0]); }
            self.spreads(s, t + 0.06, 0.10, 0.20, Ease::Out);
            self.spreads(s, t + 0.18, 0.16, 0.0, Ease::Soft);
            self.tail(s, t + 0.05, 0.10, -8.0);
            self.tail(s, t + 0.20, 0.25, 22.0);
            s.sound(t + 0.29, "arm.mill.perch", Spot::At(Vec3::new(x, PERCH[0], PERCH[1])), 0.55, 1.0 + 0.05 * i as f32);
            t += 0.40;
        }
        self.x = to;
        self.sits = t;
        s.end(t);
        t
    }
    /// Where the neck comes out of it just now.
    fn nape(&self) -> Vec3 {
        Vec3::new(self.x, BIRD[1], BIRD[2]) + yaw(self.round) * Vec3::from(NAPE)
    }
    /// It says something, as a magpie does.
    fn chatters(&self, s: &mut Score, t: f32, n: i32) {
        for i in 0..n { let u = t + 0.075 * i as f32; self.opens(s, u, 0.03, 11.0); self.opens(s, u + 0.04, 0.03, 0.0); }
        s.sound(t, "arm.mill.chatter", Spot::On(self.head, Vec3::ZERO), 0.6, 1.0);
        s.end(t + 0.075 * n as f32);
    }
    fn answers(&mut self, s: &mut Score, t: f32, about: &'static str) {
        if !self.j.awake || self.j.has & 1 == 0 || t < self.said + 2.0 { return; }
        self.said = t;
        s.say(t, Voice::Victim, about);
    }
    fn staff(&mut self, s: &mut Score, t: f32, about: &'static str) {
        if t < self.said + 1.6 { return; }
        self.said = t;
        s.say(t, Voice::Staff, about);
    }
    fn sees(&self, s: &mut Score, t: f32, at: Spot) {
        if self.j.awake { s.sees(0, t, Some(at)); }
    }
    /// They look down at that side of themselves.
    fn down(&self, s: &mut Score, t: f32, w: usize) {
        let x = [-1.0f32, 1.0][w];
        self.sees(s, t, Spot::On(self.p.plate, Vec3::new(0.46 * x, 0.90, -0.48) * self.k));
    }
    /// They look up at what it does with it, as far as one can turn one's head for that.
    fn up_there(&self, s: &mut Score, t: f32) {
        self.sees(s, t, Spot::At(Vec3::new(self.aside() * 0.80, 2.05 + 0.45 * self.k, -1.45)));
    }
    /// Their arm on that side is held away from the pocket, or over it; or it hangs.
    fn arm(&self, s: &mut Score, t: f32, secs: f32, w: usize, how: Option<P3>) {
        // (nobody who is asleep takes an arm away)
        if self.j.has & [Part::ArmL, Part::ArmR][w].bit() == 0 || !self.j.awake { return; }
        let jw = [J::WristL, J::WristR][w];
        let x = [-1.0f32, 1.0][w];
        match how {
            Some(p) => { let low = Plate::low(self.j); s.pin(0, jw, t, secs, Spot::On(self.p.plate, Vec3::new(p[0] * x, (p[1] - low).max(0.1), p[2]) * self.k), 1.0, Ease::Soft); }
            None => if let Some(at) = s.pinned(0, jw) { s.pin(0, jw, t, secs, at, 0.0, Ease::Soft); },
        }
    }

    // ------------------------------------------------------------- they come

    /// The things are where they are: out of sight, in a pocket.
    fn hides(&self, s: &mut Score) {
        let n = self.j.things.iter().rposition(|q| q.there()).map_or(0, |i| i + 1);
        for i in 0..n as u8 {
            let w = self.pocket[1].contains(&i) as usize;
            let x = [-1.0f32, 1.0][w];
            let low = Plate::low(self.j);
            s.thing(Spot::On(self.p.plate, Vec3::new(POCKET[0] * x * 0.9, POCKET[1] - low, POCKET[2]) * self.k), upright(&self.thing(i)));
            s.size(i, 0.0, 0.0, 0.0, Ease::Line);
        }
    }
    /// They come; it has heard them long before, and follows them with its glass, a jerk at a time. Then it is over them, and looks them in the face, upside down if need be. Says when.
    fn comes(&mut self, s: &mut Score) -> f32 {
        let t = self.p.comes(s, self.rig, self.j);
        // ---- it looks into its nest, for something it had there; and then it hears the chain
        let (at, q) = self.eyes(Vec3::new(1.9, 1.45, plate::SLOT), Vec3::new(self.x + 0.2, 2.9, -0.5), 0.95, Vec3::new(-0.3, -0.2, -1.0));
        self.t = 0.55;
        self.flies(s, 0.18, at, q, Ease::Snap, [0.0; 3]);
        self.crest(s, self.t, true);
        // (it takes them in, a jerk at a time)
        for i in 0..3 {
            self.waits(s, 0.26 + s.dice.clone().range(0.0, 0.2));
            let u = (self.t / t).clamp(0.0, 1.0);
            let them = Vec3::new(2.3 * (1.0 - u), 1.45 * self.k, plate::SLOT);
            let away = Vec3::new(self.x + 0.35 - 0.3 * u, 2.75 + 0.1 * i as f32, -0.75 - 0.10 * i as f32);
            let f = Vec3::new(-0.3 + 0.5 * (i % 2) as f32, -0.35, -1.0);
            let (at, q) = self.eyes(them, away, 0.85 + 0.15 * self.k, f);
            self.flies(s, 0.15, at, q, Ease::Snap, [0.0; 3]);
        }
        self.crest(s, self.t, false);
        self.hops(s, t - 1.3, 0.05);
        self.t = self.t.max(t - 0.55);
        // ---- round before them, and into their face: first with the one eye
        self.before_them(s, 0.55, 1.0);
        self.sees(s, self.t - 0.3, Spot::On(self.head, GLASS.into()));
        self.t
    }
    /// Its head is before their face, an arm's length away, its glass to them.
    fn before_them(&mut self, s: &mut Score, secs: f32, side: f32) {
        let face = self.face(0.0);
        let from = face + Vec3::new(0.34 * side, 0.20, -0.95);
        let (at, q) = self.eyes(face, from, 0.62, Vec3::new(-0.55 * side, -0.55, 0.35));
        self.leans(s, self.t, secs, 10.0, 0.0);
        // (round their head, however large it is)
        self.flies(s, secs, at, q, Ease::Soft, [0.55 * side * self.k.max(1.0).powi(2), 0.25, -0.10]);
    }

    // ------------------------------------------------------------- what it does with somebody

    /// It has seen something: the head goes over, stops, the crest is up.
    fn spots(&mut self, s: &mut Score, w: usize, quick: f32) {
        let x = [-1.0f32, 1.0][w];
        let at = self.pocket_at(w);
        let far = 0.40 + 0.10 * s.dice.clone().f();
        let (o, q) = self.eyes(at, at + Vec3::new(0.80 * x, 0.55, -0.35), far, Vec3::new(-0.20 * x, -0.85, 0.40));
        self.flies(s, (0.24 * quick).max(0.14), o, q, Ease::Snap, [0.25 * x, 0.06, -0.05]);
        self.crest(s, self.t - 0.05, true);
        // (nearer, and with a stronger glass)
        self.waits(s, 0.20 * quick);
        if quick > 0.8 { let n = s.dice.below(3); self.lens(s, self.t, n, true); self.waits(s, 0.22); let (o, q) = self.eyes(at, at + Vec3::new(0.80 * x, 0.45, -0.25), far * 0.55, Vec3::new(-0.10 * x, -0.90, 0.30)); self.flies(s, 0.16, o, q, Ease::Snap, [0.0; 3]); self.waits(s, 0.25 * quick); self.lens(s, self.t, n, false); }
    }
    /// Into the pocket, from above and outside, and out again with something. Says when it has it.
    fn pecks(&mut self, s: &mut Score, w: usize, i: u8, quick: f32) -> f32 {
        let x = [-1.0f32, 1.0][w];
        let at = self.pocket_at(w);
        let d = Vec3::new(-0.34 * x, -0.93, 0.06 + s.dice.range(-0.06, 0.06)).normalize();
        self.arm(s, self.t - 0.1, 0.35, w, Some([0.46, 0.98, -0.20]));
        let tilt = s.dice.range(-14.0, 14.0);
        let (o, q) = self.at_pocket(w, at - d * 0.26, d, tilt);
        self.flies(s, 0.20 * quick, o, q, Ease::Soft, [0.10 * x, 0.05, 0.0]);
        self.opens(s, self.t - 0.05, 0.08, 15.0);
        self.waits(s, 0.10 + 0.12 * quick);
        s.cue(self.t, What::Dread(0.07));
        let (o, q) = self.at_pocket(w, at + d * 0.045, d, tilt);
        self.flies(s, 0.085, o, q, Ease::In, [0.0; 3]);
        self.opens(s, self.t, 0.05, self.gape(i));
        s.sound(self.t, "arm.mill.peck", Spot::At(at), 0.6, s.dice.clone().range(0.9, 1.15));
        // it does not come at once
        for _ in 0..1 + (self.fights > 0.6) as usize {
            let (o, q) = self.at_pocket(w, at - d * 0.03, d, tilt);
            self.flies(s, 0.10, o, q, Ease::Out, [0.0; 3]);
            let (o, q) = self.at_pocket(w, at + d * 0.020, d, tilt);
            self.flies(s, 0.10, o, q, Ease::Soft, [0.0; 3]);
        }
        self.grabs(s, i, self.t, 0.02);
        s.size(i, self.t + 0.02, 0.14, 1.0, Ease::Line);
        let up = at + Vec3::new(0.26 * x, 0.42, -0.10);
        let (o, q) = self.at_pocket(w, up, Vec3::new(-0.45 * x, -0.70, -0.35), tilt);
        self.flies(s, 0.24, o, q, Ease::Out, [0.08 * x, 0.0, 0.0]);
        s.deed(self.t - 0.03, Deed::Take(i));
        s.sound(self.t - 0.10, "arm.mill.key", Spot::On(self.head, TIP.into()), 0.4, 1.2);
        self.crest(s, self.t, false);
        self.arm(s, self.t + 0.5, 0.8, w, None);
        self.t
    }
    /// How wide the beak has to stand round it.
    fn gape(&self, i: u8) -> f32 {
        let q = self.thing(i);
        let up = upright(&q);
        let thick = if up == Quat::IDENTITY { q.size[2].min(q.size[0]) } else { q.size[1] };
        (thick / 0.012).clamp(0.5, 16.0)
    }
    /// From now on it has it.
    fn grabs(&mut self, s: &mut Score, i: u8, t: f32, secs: f32) {
        let q = self.thing(i);
        let up = upright(&q);
        let (high, wide) = if up == Quat::IDENTITY { (q.size[1], q.size[0].max(q.size[2])) } else { (q.size[2], q.size[0]) };
        let long = high > 0.15 && high > 2.2 * wide && q.mass < 3.0;
        let how = if long { Has::Across } else { Has::Hangs((high * 0.5 - (high * 0.42).min(0.030)).max(0.0)) };
        let (o, r) = match how { Has::Across => (Vec3::from(PINCH), Quat::from_rotation_z(-FRAC_PI_2) * up), Has::Hangs(far) => self.hangs(i, far, self.q) };
        s.lay(i, t, secs, Spot::On(self.head, o), r, Ease::Soft, [0.0; 3]);
        s.lamp(throat(self.rig), t, 0.15, 1.0);
        self.has = Some((i, how));
    }
    /// Where it has room for that: to one side of whoever stands before it.
    fn aside(&self) -> f32 {
        if self.x.abs() < 0.5 { if self.x < 0.0 { -0.62 } else { 0.62 } } else { self.x }
    }
    /// It cannot help playing with it, for as long as nobody hurries it. `how`: which of the things it does (they are different each time).
    fn plays(&mut self, s: &mut Score, how: usize) {
        let Some((i, _)) = self.has else { return };
        let q = self.thing(i);
        let heavy = q.mass > 1.6 || q.size.iter().any(|v| *v > 0.34);
        let how = if heavy && matches!(how % 6, 0 | 2 | 4) { 3 } else { how % 6 };
        match how {
            0 => self.tosses(s, i),
            1 => self.taps(s),
            2 => self.holds_it_up(s, i),
            3 => self.shows(s, i),
            4 => self.under_its_wing(s, i),
            _ => self.into_the_nest(s, i),
        }
    }
    /// Up with it, and it turns over in the light, and is caught again. And once more, for they are looking.
    fn tosses(&mut self, s: &mut Score, i: u8) {
        let base = Vec3::new(self.aside() * 1.05, 2.86, -0.62);
        let d = Vec3::new(0.0, 0.62, -0.78);
        for n in 0..1 + s.dice.below(2) {
            let (o, q) = (base, beak(Vec3::new(0.0, -0.15, -1.0), 0.0));
            self.flies(s, 0.26 * self.pace, o - Vec3::Y * 0.10, q, Ease::Soft, [0.0, 0.0, -0.1]);
            let q = beak(d, 0.0);
            self.flies(s, 0.13, base + Vec3::Y * 0.06, q, Ease::In, [0.0; 3]);
            let high = 0.42 + 0.16 * n as f32;
            let up = 2.0 * (2.0 * high / 9.81f32).sqrt();
            self.opens(s, self.t - 0.03, 0.05, 26.0);
            // (out of the beak, and into it again)
            let (i_, how) = self.has.take().expect("it has something");
            let (o, r) = match how { Has::Across => (Vec3::from(PINCH), Quat::from_rotation_z(-FRAC_PI_2) * upright(&self.thing(i))), Has::Hangs(far) => self.hangs(i, far, q) };
            let turn = Quat::from_rotation_x(s.dice.sign() * TAU * 0.999);
            s.lay(i, self.t, up * 0.5, Spot::On(self.head, o), r * Quat::from_rotation_x(3.0) * turn, Ease::Line, [0.0, high * 0.75, 0.0]);
            s.lay(i, self.t + up * 0.5, up * 0.5, Spot::On(self.head, o), r, Ease::Line, [0.0, high * 0.75, 0.0]);
            s.sound(self.t, "arm.mill.glint", Spot::On(self.head, TIP.into()), 0.4, 1.0 + 0.1 * n as f32);
            self.up_there(s, self.t);
            self.flies(s, up * 0.5, base + Vec3::new(0.0, -0.05, 0.02), q, Ease::Soft, [0.0; 3]);
            self.flies(s, up * 0.5, base, q, Ease::Soft, [0.0; 3]);
            self.has = Some((i_, how));
            self.opens(s, self.t - 0.03, 0.05, self.gape(i));
            s.sound(self.t, "arm.mill.peck", Spot::On(self.head, TIP.into()), 0.5, 1.3);
        }
    }
    /// What does it sound like? It is struck on the branch, and listened to; and struck again.
    fn taps(&mut self, s: &mut Score) {
        let x = (self.x + 0.42).min(1.15);
        let rail = Vec3::new(x, PERCH[0] + 0.030, PERCH[1]);
        let low = self.has.map_or(0.0, |(i, h)| match h { Has::Hangs(far) => far + self.thing(i).size[1].min(0.2) * 0.4, Has::Across => 0.0 });
        let d = Vec3::new(0.30, -0.72, 0.42);
        self.leans(s, self.t, 0.3, 14.0, -6.0);
        for n in 0..3 {
            let (o, q) = self.tip_at(rail + Vec3::Y * (0.10 + low), d, 8.0);
            self.flies(s, if n == 0 { 0.34 * self.pace } else { 0.11 }, o, q, Ease::Soft, [0.0, 0.05, 0.0]);
            let (o, q) = self.tip_at(rail + Vec3::Y * (0.012 + low), d, 8.0);
            self.flies(s, 0.07, o, q, Ease::In, [0.0; 3]);
            s.sound(self.t, "arm.mill.perch", Spot::At(rail), 0.45, 1.6 + 0.12 * n as f32);
        }
        // an ear to it. (Nobody knows whether it has one)
        let (o, q) = self.eyes(rail + Vec3::Y * 0.1, rail + Vec3::new(-0.2, 0.9, -0.3), 0.42, Vec3::new(0.2, -0.3, -1.0));
        self.flies(s, 0.16, o, q, Ease::Snap, [0.0; 3]);
        self.waits(s, 0.45 * self.pace);
        self.leans(s, self.t, 0.3, 8.0, 0.0);
    }
    /// A foot takes it from the beak and holds it up, and it is looked at through one glass after another.
    fn holds_it_up(&mut self, s: &mut Score, i: u8) {
        let leg = self.rig.arm("leg.r");
        let hold = Vec3::new(self.x + 0.24, 2.22, -0.06);
        let mut h = s.hand_at(leg, self.t);
        s.point(&h, Way::Dir(Vec3::new(0.10, 0.35, -0.93).normalize()), 0.3);
        s.over(&mut h, Spot::At(hold), 0.34, Ease::Soft, [0.0, 0.0, -0.12]);
        self.leans(s, self.t, 0.3, -4.0, 9.0);
        let (o, q) = self.tip_at(hold + Vec3::new(0.0, 0.10, -0.03), Vec3::new(0.12, -0.80, 0.25), 0.0);
        self.flies(s, 0.40 * self.pace + 0.05, o, q, Ease::Soft, [0.0, 0.08, -0.12]);
        let thing = self.thing(i);
        let up = upright(&thing);
        // (from the beak to the claws)
        self.lets(s);
        s.lay(i, self.t, 0.12, Spot::At(hold + Vec3::new(0.0, 0.02, -0.03)), yaw(18.0) * up, Ease::Soft, [0.0; 3]);
        self.opens(s, self.t, 0.08, 14.0);
        self.waits(s, 0.10);
        let mut side = 1.0f32;
        self.up_there(s, self.t);
        for n in 0..2 + s.dice.below(2) {
            let (o, q) = self.eyes(hold, hold + Vec3::new(-0.55 * side, 0.35, -0.55), 0.27 - 0.03 * n as f32, Vec3::new(0.5 * side, -0.3, 0.6));
            self.flies(s, 0.17, o, q, Ease::Snap, [0.0, 0.05, -0.08]);
            self.lens(s, self.t, n % 3, true);
            self.waits(s, 0.34 * self.pace);
            self.lens(s, self.t, n % 3, false);
            side = -side;
        }
        // and back into the beak
        self.opens(s, self.t, 0.08, 15.0);
        let (o, q) = self.tip_at(hold + Vec3::new(0.0, 0.07, -0.03), Vec3::new(0.10, -0.75, 0.35), 0.0);
        self.flies(s, 0.24, o, q, Ease::Soft, [0.0, 0.05, -0.05]);
        self.grabs(s, i, self.t, 0.08);
        self.opens(s, self.t, 0.05, self.gape(i));
        let mut h = s.hand_at(leg, self.t + 0.08);
        s.point(&h, Way::DOWN, 0.3);
        s.over(&mut h, claw_at(self.x, 1.0, self.round), 0.32, Ease::Soft, [0.0, 0.10, -0.05]);
        self.leans(s, self.t + 0.1, 0.3, 6.0, 0.0);
        self.waits(s, 0.08);
    }
    /// It is dangled beside their face, just too far off; to and fro; and it watches what their eyes do.
    fn shows(&mut self, s: &mut Score, i: u8) {
        let side = s.dice.sign();
        let face = self.face(0.62);
        let d = Vec3::new(-0.30 * side, -0.25, 0.60);
        let (o, q) = self.tip_at(face + Vec3::new(0.40 * side, 0.06, 0.0), d, 10.0 * side);
        self.leans(s, self.t, 0.4, 14.0, 0.0);
        self.flies(s, 0.46 * self.pace, o, q, Ease::Soft, [0.55 * side * self.k.max(1.0).powi(2), 0.20, -0.20]);
        self.sees(s, self.t - 0.2, Spot::Thing(i, Vec3::ZERO));
        self.answers(s, self.t + 0.1, if self.thing(i).dear > 130 { "dear" } else { "mine" });
        // (never before it: they are to see it, and one is to see them see it)
        for (n, x) in [0.58f32, 0.32].into_iter().enumerate() {
            let (o, q) = self.tip_at(face + Vec3::new(x * side * self.k.max(1.0), 0.03 + 0.05 * n as f32, 0.0), d, if n == 0 { 18.0 } else { -8.0 } * side);
            self.flies(s, 0.42 * self.pace, o, q, Ease::Soft, [0.0, 0.06, 0.0]);
            self.waits(s, 0.16 * self.pace);
        }
        s.cue(self.t, What::Dread(0.06));
    }
    /// It goes under a wing; and then it looks as if it had never had anything. And then it has to see whether it is still there.
    fn under_its_wing(&mut self, s: &mut Score, i: u8) {
        let x = s.dice.sign();
        let side = if x > 0.0 { "wing.r" } else { "wing.l" };
        let there = Vec3::new(self.x + 0.30 * x, 2.36, 0.42);
        s.go(self.part(side), Dof::RZ, self.t, 0.25, x * 34.0, Ease::Snap);
        self.leans(s, self.t, 0.3, 0.0, -8.0 * x);
        let (o, q) = self.tip_at(there + Vec3::new(0.10 * x, 0.02, -0.02), Vec3::new(-0.45 * x, -0.45, 0.75), 0.0);
        self.flies(s, 0.40 * self.pace, o, q, Ease::Soft, [0.35 * x, 0.15, -0.25]);
        self.lets(s);
        s.lay(i, self.t, 0.10, Spot::On(self.bird, Vec3::new(0.27 * x, -0.02, -0.06)), upright(&self.thing(i)), Ease::Soft, [0.0; 3]);
        self.opens(s, self.t, 0.08, 14.0);
        self.waits(s, 0.08);
        let away = Vec3::new(self.x - 0.35 * x, 3.05, -0.62);
        s.go(self.part(side), Dof::RZ, self.t + 0.12, 0.25, x * 10.0, Ease::Soft);
        self.flies(s, 0.30 * self.pace, away, beak(Vec3::new(-0.7 * x, 0.25, -0.7), 0.0), Ease::Soft, [0.0, 0.0, -0.25]);
        self.opens(s, self.t, 0.10, 0.0);
        self.waits(s, 0.50 * self.pace);
        self.flies(s, 0.14, away, beak(Vec3::new(0.4 * x, 0.15, -0.9), 12.0), Ease::Snap, [0.0; 3]);
        self.waits(s, 0.35 * self.pace);
        // ---- is it still there?
        s.go(self.part(side), Dof::RZ, self.t, 0.18, x * 34.0, Ease::Snap);
        self.opens(s, self.t, 0.10, 15.0);
        self.flies(s, 0.24, o, q, Ease::Soft, [0.25 * x, 0.10, -0.25]);
        self.grabs(s, i, self.t, 0.08);
        self.opens(s, self.t, 0.05, self.gape(i));
        self.waits(s, 0.06);
        s.go(self.part(side), Dof::RZ, self.t + 0.15, 0.25, x * 6.0, Ease::Soft);
        self.leans(s, self.t, 0.3, 6.0, 0.0);
    }
    /// Among all the others; it is pushed down, and patted. It would look well there. And then it is taken out again.
    fn into_the_nest(&mut self, s: &mut Score, i: u8) {
        let x = s.dice.sign();
        let c = Vec3::from(NEST);
        let spot = Vec3::new(c.x + 0.46 * x, c.y + 0.29, c.z - 0.20);
        self.turns(s, self.t, 0.35, -108.0 * x);
        let d = Vec3::new(0.10 * x, -0.86, 0.28);
        let (o, q) = self.tip_at(spot + Vec3::Y * 0.10, d, 0.0);
        self.flies(s, 0.46 * self.pace, o, q, Ease::Soft, [0.40 * x, 0.35, 0.0]);
        let (o, q) = self.tip_at(spot, d, 0.0);
        self.flies(s, 0.12, o, q, Ease::In, [0.0; 3]);
        self.lets(s);
        let (turn, high) = laid(&self.thing(i));
        s.lay(i, self.t, 0.08, Spot::At(spot + Vec3::Y * high * 0.4), yaw(40.0 * x) * turn, Ease::Soft, [0.0; 3]);
        s.sound(self.t, "arm.mill.coins", Spot::At(spot), 0.4, 1.1);
        self.opens(s, self.t, 0.08, 12.0);
        for n in 0..2 { let (o, q) = self.tip_at(spot + Vec3::new(0.03 * n as f32, 0.09, 0.0), d, 0.0); self.flies(s, 0.10, o, q, Ease::Out, [0.0; 3]); let (o, q) = self.tip_at(spot + Vec3::new(0.03 * n as f32, 0.03, 0.0), d, 0.0); self.flies(s, 0.08, o, q, Ease::In, [0.0; 3]); s.sound(self.t, "arm.mill.tick", Spot::At(spot), 0.35, 1.0); }
        let (o, q) = self.eyes(spot, spot + Vec3::new(-0.3 * x, 0.9, -0.5), 0.46, Vec3::new(0.7 * x, -0.2, -0.4));
        self.flies(s, 0.20, o, q, Ease::Snap, [0.0; 3]);
        self.waits(s, 0.55 * self.pace);
        self.opens(s, self.t, 0.08, 15.0);
        let (o, q) = self.tip_at(spot + Vec3::Y * 0.02, d, 0.0);
        self.flies(s, 0.18, o, q, Ease::Soft, [0.0; 3]);
        self.grabs(s, i, self.t, 0.08);
        self.opens(s, self.t, 0.05, self.gape(i));
        self.waits(s, 0.08);
    }
    /// A free place on the belt, about there.
    fn belt(&mut self, s: &mut Score, x: f32) -> Vec3 {
        self.next += 1.0;
        let x = x + 0.34 * ((self.next * 0.618).fract() - 0.5) + s.dice.range(-0.03, 0.03);
        Vec3::new(x.clamp(-2.0, 2.0), BELT_Y, BELT_Z + s.dice.range(-0.05, 0.05))
    }
    /// It is on the belt, and that is the end of it.
    fn out(&mut self, s: &mut Score, i: u8, t: f32, at: Vec3) {
        let q = self.thing(i);
        s.sound(t, match q.sort { sort::MONEY => "arm.mill.coins", sort::TRINKET => "arm.mill.coin", _ if q.mass > 6.0 => "arm.mill.dropload", _ => "arm.mill.tick" }, Spot::At(at), 0.5, 1.0);
        s.deed(t, Deed::Out(i, 1));
        s.size(i, t + 0.02, 0.04, 0.0, Ease::Line);
    }
    /// It is put down on the belt, over its own back; and has to be pushed, for the bird does not like to see it go. (`grudges`: it takes it back once.)
    fn gives_up(&mut self, s: &mut Score, grudges: bool) -> f32 {
        let (i, _) = self.has.expect("it has something");
        let side = if self.x > 0.0 { 1.0f32 } else { -1.0 };
        let (turn, high) = laid(&self.thing(i));
        let at = self.belt(s, self.x + 0.30 * side);
        let down = at + Vec3::Y * (high * 0.5);
        let low = self.low(i);
        self.turns(s, self.t, 0.32, -110.0 * side);
        let d = Vec3::new(0.06 * side, -0.80, 0.42);
        let (o, q) = self.tip_at(down + Vec3::Y * (low + 0.20), d, 0.0);
        self.flies(s, 0.50 * self.pace + 0.08, o, q, Ease::Soft, [0.42 * side, 0.46, 0.0]);
        for n in 0..1 + grudges as usize {
            let (o, q) = self.tip_at(down + Vec3::Y * (low + 0.005), d, 0.0);
            self.flies(s, 0.16, o, q, Ease::Soft, [0.0; 3]);
            if n == 0 && grudges { self.waits(s, 0.10); let (o, q) = self.tip_at(down + Vec3::Y * (low + 0.30), d, 14.0); self.flies(s, 0.18, o, q, Ease::Snap, [0.0; 3]); self.waits(s, 0.50 * self.pace); }
        }
        let t = self.t;
        self.lets(s);
        s.lay(i, t, 0.08, Spot::At(down), yaw(-50.0 * side) * turn, Ease::Soft, [0.0; 3]);
        self.opens(s, t, 0.10, 12.0);
        self.out(s, i, t + 0.09, at);
        let (o, q) = self.eyes(at, at + Vec3::new(-0.2 * side, 0.9, -0.55), 0.55, Vec3::new(-0.8 * side, 0.1, -0.3));
        self.flies(s, 0.20, o, q, Ease::Snap, [0.0; 3]);
        self.opens(s, self.t - 0.05, 0.10, 0.0);
        t + 0.09
    }
    /// How far under the beak the middle of what it has is.
    fn low(&self, i: u8) -> f32 {
        self.has.map_or(0.0, |(n, h)| match h { Has::Hangs(far) if n == i => far, _ => 0.0 }) - (PINCH[1] - TIP[1]).abs()
    }
    /// Or it is thrown there with a jerk of the head, and not looked after.
    fn flicks(&mut self, s: &mut Score) -> f32 {
        let (i, _) = self.has.expect("it has something");
        let side = if self.x > 0.0 { 1.0f32 } else { -1.0 };
        let (turn, high) = laid(&self.thing(i));
        let at = self.belt(s, self.x + 0.25 * side);
        let end = at + Vec3::Y * (high * 0.5);
        self.flies(s, 0.24 * self.pace, Vec3::new(self.x - 0.10 * side, 2.70, -0.74), beak(Vec3::new(-0.35 * side, -0.35, -0.9), 0.0), Ease::Soft, [0.0; 3]);
        self.flies(s, 0.16, Vec3::new(self.x + 0.16 * side, 3.02, -0.28), beak(Vec3::new(0.80 * side, 0.55, 0.22), 0.0), Ease::In, [0.0, 0.08, 0.0]);
        let t = self.t;
        self.opens(s, t - 0.04, 0.05, 24.0);
        self.lets(s);
        let far = s.lay(i, t - 0.02, 0.58, Spot::At(end), yaw(-50.0 * side) * turn, Ease::Line, [0.0, 0.50, 0.0]);
        s.lay(i, far, 0.14, Spot::At(end - Vec3::X * 0.04), yaw(-50.0 * side) * turn, Ease::Line, [0.0, 0.05, 0.0]);
        s.sound(t, "arm.mill.glint", Spot::On(self.head, TIP.into()), 0.35, 1.2);
        self.out(s, i, far + 0.15, at);
        self.up_there(s, t);
        self.flies(s, 0.16, Vec3::new(self.x, 2.95, -0.62), beak(Vec3::new(-0.2 * side, -0.05, -1.0), 0.0), Ease::Snap, [0.0; 3]);
        self.opens(s, self.t, 0.08, 0.0);
        far + 0.15
    }
    /// They go. It looks after them, first with the one eye and then with the other; it shakes itself, and sits.
    fn ends(&mut self, s: &mut Score, t: f32) {
        let t = t.max(self.t - 0.6);
        for w in 0..2 { self.arm(s, t, 0.6, w, None); }
        self.sees(s, t + 0.3, Spot::on(self.p.plate, [-1.2, 1.5, -1.6]));
        let end = self.p.goes(s, self.rig, self.j, t + 0.1);
        self.t = self.t.max(t);
        self.turns(s, self.t, 0.35, 0.0);
        self.leans(s, self.t, 0.5, 0.0, 0.0);
        for u in [0.35f32, 0.75] {
            let them = Vec3::new(-2.3 * u, 1.45 * self.k, plate::SLOT);
            let (o, q) = self.eyes(them, Vec3::new(self.x + 0.25, 2.85, -0.75), 0.95, Vec3::new(0.3 - 0.8 * u, -0.25, -1.0));
            self.flies(s, 0.20, o, q, Ease::Snap, [0.0, 0.1, -0.1]);
            self.waits(s, 0.55);
        }
        let u = self.t;
        self.shakes(s, u);
        let back = self.hops(s, self.t + 0.2, BIRD[0]);
        self.t = self.t.max(end - 1.5);
        self.flies(s, 0.8, HEAD.into(), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        self.opens(s, self.t - 0.5, 0.2, 0.0);
        for i in 0..3 { self.lens(s, self.t - 0.6, i, false); }
        s.end(end.max(self.t).max(back) + 0.75);
    }
    /// It shakes itself, from the crest to the tail, and all the knives ring.
    fn shakes(&mut self, s: &mut Score, t: f32) {
        self.spreads(s, t, 0.14, 0.34, Ease::Out);
        for i in 0..5 { let v = if i % 2 == 0 { 7.0 } else { -7.0 } * (1.0 - 0.15 * i as f32); s.go(self.bird, Dof::RZ, t + 0.06 * i as f32, 0.06, v, Ease::Soft); }
        s.go(self.bird, Dof::RZ, t + 0.30, 0.10, 0.0, Ease::Soft);
        self.spreads(s, t + 0.30, 0.30, 0.0, Ease::Soft);
        self.t = self.t.max(t + 0.4);
    }

    // ------------------------------------------------------------- by the eye

    /// All that they have, in the order in which it sees it: what lies on top, now on this side and now on that.
    fn order(&self, s: &mut Score) -> Vec<(usize, u8)> {
        let mut v: Vec<(usize, u8)> = [0usize, 1].into_iter().flat_map(|w| self.pocket[w].iter().map(move |i| (w, *i))).collect();
        s.dice.shuffle(&mut v);
        // (the smaller, and the brighter, first; but it changes its mind)
        v.sort_by_key(|(_, i)| (self.thing(*i).mass * 2.0) as i32 + (self.thing(*i).dear > 200) as i32 * 3);
        v
    }
    /// It hops to that side, for a neck has to come from somewhere.
    fn comes_round(&mut self, s: &mut Score, w: usize) {
        let to = [-0.62f32, 0.62][w];
        self.turns(s, self.t - 0.25, 0.22, [26.0, -26.0][w]);
        self.hops(s, self.t - 0.15, to);
    }
    fn eye(&mut self, s: &mut Score) {
        self.comes(s);
        self.staff(s, self.t - 0.2, "looks");
        self.lens(s, self.t, 1, true);
        self.waits(s, 0.45 * self.pace);
        self.lens(s, self.t, 1, false);
        self.before_them(s, 0.30, -1.0);
        self.answers(s, self.t, "here");
        self.waits(s, 0.45 * self.pace);
        let v = self.order(s);
        if v.is_empty() { self.finds_nothing(s); return; }
        let n = v.len();
        let mut last = usize::MAX;
        let mut end = self.t;
        for (m, (w, i)) in v.into_iter().enumerate() {
            let q = self.thing(i);
            // (what there is much of goes quickly; what somebody minds does not)
            let quick = if n > 4 && q.dear < 150 { 0.62 } else { 1.0 };
            self.comes_round(s, w);
            self.down(s, self.t + 0.2, w);
            self.spots(s, w, quick);
            if m == 0 || q.dear > 150 { self.staff(s, self.t, "there"); }
            if self.fights > 0.45 && (m == 0 || q.dear > 150) { self.hand_over_it(s, w); }
            self.pecks(s, w, i, quick);
            if q.dear > 130 { self.answers(s, self.t, "dear"); }
            if m == 1 { s.say(self.t, Voice::Watcher, "watches"); }
            let how = loop { let h = s.dice.below(6); if h != last { break h; } };
            last = how;
            if quick > 0.9 || s.dice.chance(0.35) { self.plays(s, how); }
            end = if quick > 0.9 && how != 5 && s.dice.chance(0.62) { let g = s.dice.chance(0.4); self.gives_up(s, g) } else { self.flicks(s) };
        }
        // ---- is that all?
        self.waits(s, 0.15);
        self.before_them(s, 0.45, s.dice.clone().sign());
        self.answers(s, self.t + 0.1, "gone");
        self.waits(s, 0.6 * self.pace);
        self.ends(s, self.t.max(end) - 0.3);
    }
    /// They have a hand over it. It is asked, once, on the knuckles.
    fn hand_over_it(&mut self, s: &mut Score, w: usize) {
        if self.j.has & [Part::ArmL, Part::ArmR][w].bit() == 0 { return; }
        let x = [-1.0f32, 1.0][w];
        self.arm(s, self.t - 0.3, 0.22, w, Some([0.33, 0.82, 0.02]));
        s.fist(0, w, self.t - 0.3, 0.2, Some(0.6));
        self.waits(s, 0.30);
        let at = self.on([0.40 * x, 0.80, -0.01]);
        let d = Vec3::new(-0.62 * x, -0.72, 0.10);
        let (o, q) = self.eyes(at, at + Vec3::new(0.7 * x, 0.6, -0.3), 0.40, Vec3::new(-0.2 * x, -0.8, 0.4));
        self.flies(s, 0.16, o, q, Ease::Snap, [0.0; 3]);
        self.waits(s, 0.40 * self.pace);
        for n in 0..2 {
            let (o, q) = self.at_pocket(w, at - d * 0.16, d, 0.0);
            self.flies(s, if n == 0 { 0.18 } else { 0.10 }, o, q, Ease::Soft, [0.0; 3]);
            let (o, q) = self.at_pocket(w, at - d * 0.012, d, 0.0);
            self.flies(s, 0.07, o, q, Ease::In, [0.0; 3]);
            s.sound(self.t, "arm.mill.knuckle", Spot::At(at), 0.45, 1.2);
            s.cue(self.t, What::Hurt(0.06));
        }
        self.arm(s, self.t + 0.05, 0.25, w, Some([0.46, 0.98, -0.20]));
        s.fist(0, w, self.t + 0.05, 0.2, None);
        self.answers(s, self.t + 0.1, "mine");
        let (o, q) = self.at_pocket(w, at - d * 0.30, d, 0.0);
        self.flies(s, 0.20, o, q, Ease::Out, [0.0; 3]);
        self.waits(s, 0.15);
    }
    /// Nothing. It does not believe it: it looks at the one side, at the other, into their face; and knocks on a pocket. Then it is offended.
    fn finds_nothing(&mut self, s: &mut Score) {
        for (n, w) in [1usize, 0].into_iter().enumerate() {
            self.comes_round(s, w);
            self.down(s, self.t + 0.2, w);
            self.spots(s, w, 0.9);
            if n == 1 {
                let x = [-1.0f32, 1.0][w];
                let at = self.pocket_at(w);
                let d = Vec3::new(-0.40 * x, -0.90, 0.05);
                self.arm(s, self.t - 0.1, 0.35, w, Some([0.46, 0.98, -0.20]));
                for m in 0..2 { let (o, q) = self.at_pocket(w, at - d * 0.18, d, 0.0); self.flies(s, if m == 0 { 0.2 } else { 0.1 }, o, q, Ease::Soft, [0.0; 3]); let (o, q) = self.at_pocket(w, at - d * 0.01, d, 0.0); self.flies(s, 0.08, o, q, Ease::In, [0.0; 3]); s.sound(self.t, "arm.mill.felt", Spot::At(at), 0.4, 1.2); }
                self.arm(s, self.t + 0.4, 0.6, w, None);
            }
        }
        self.answers(s, self.t, "nothing");
        self.before_them(s, 0.40, 1.0);
        self.waits(s, 0.7);
        self.staff(s, self.t, "nothing");
        // (it turns its back)
        let r = self.back();
        self.turns(s, self.t, 0.35, r);
        self.flies(s, 0.45, Vec3::new(self.x - 0.1, 2.95, 0.55), beak(Vec3::new(0.1, 0.15, 1.0), 0.0), Ease::Soft, [-0.35, 0.2, 0.0]);
        let u = self.t;
        self.shakes(s, u);
        self.waits(s, 0.3);
        let t = self.t;
        self.ends(s, t - 0.8);
    }

    // ------------------------------------------------------------- by the magnet

    /// The crown is so many degrees round and so high up (its middle, in the room).
    fn crown(&self, s: &mut Score, t: f32, secs: f32, round: f32, y: f32, e: Ease) -> f32 {
        let (l, c) = (self.part("limb"), self.part("crown"));
        if (s.now(l, Dof::RY, t) - round).abs() > 0.1 {
            s.go(l, Dof::RY, t, secs, round, e);
            s.hum(t, secs, "arm.on.mill.ringgear", Spot::at(LIMB), 0.45, 0.7);
            // (it swings after)
            let v = (round - s.now(l, Dof::RY, t)).signum() * 7.0;
            for (d, u, q) in [(0.0f32, 0.35f32, v), (secs, 0.35, -v * 0.8), (secs + 0.35, 0.4, v * 0.4), (secs + 0.75, 0.4, 0.0)] { s.go(c, Dof::RZ, t + d, u, q, Ease::Soft); }
        }
        let wound = LIMB[1] + REACH[1] - WOUND;
        if (s.now(c, Dof::Y, t) - (y - wound)).abs() > 0.01 { s.go(c, Dof::Y, t, secs, y - wound, e); s.hum(t, secs, "arm.on.mill.winch", Spot::On(c, Vec3::ZERO), 0.40, 1.1); }
        s.end(t + secs);
        t + secs
    }
    /// The current is put on, or off.
    fn current(&self, s: &mut Score, t: f32, on: bool) {
        let c = self.part("crown");
        for (i, l) in self.rig.lamps.iter().enumerate() { if l.bone == c { s.lamp(i, t, 0.12, if on { 1.25 } else { 0.04 }); } }
        s.sound(t, if on { "arm.mill.magnet_on" } else { "arm.mill.magnet_off" }, Spot::On(c, Vec3::ZERO), 0.8, 1.1);
        if on { s.fx(t, 0.35, Fx::Crackle, Spot::On(c, Vec3::Y * -0.1), [0.0, -1.0, 0.0], 1.0); }
        // whatever hangs in the tree leans that way
        for (i, b) in BAUBLE.into_iter().enumerate() {
            let b = self.part(b);
            let v = [[26.0f32, 30.0f32], [8.0, 24.0], [30.0, -18.0], [20.0, 24.0], [16.0, 34.0], [10.0, -30.0]][i];
            for (d, q) in [(Dof::RX, v[0]), (Dof::RZ, v[1])] { s.go(b, d, t + 0.03 * i as f32, if on { 0.25 } else { 0.5 }, if on { q } else { 0.0 }, if on { Ease::Snap } else { Ease::Soft }); }
        }
    }
    fn magnet(&mut self, s: &mut Score) {
        let t = self.comes(s);
        let top = self.j.tall + 0.14 - Plate::low(self.j) * self.k;
        let over = (top + 0.42).max(1.75);
        // ---- it hears the wheel up there, and does not like it at all
        let t = self.crown(s, t - 0.9, 1.25 * self.pace + 0.2, 0.0, over.max(3.1), Ease::Oil);
        self.sees(s, t - 0.5, Spot::On(self.part("crown"), Vec3::ZERO));
        let crown = Vec3::new(LIMB[0] + REACH[0], 0.0, LIMB[2] + REACH[2]);
        let (o, q) = self.eyes(Vec3::new(crown.x, 3.2, crown.z), Vec3::new(self.x - 0.3, 2.5, -0.1), 0.80, Vec3::new(-0.5, -0.1, -0.8));
        self.flies(s, 0.18, o, q, Ease::Snap, [0.0; 3]);
        self.crest(s, self.t, true);
        self.chatters(s, self.t + 0.1, 7);
        let down = self.crown(s, t, 0.85 * self.pace, 0.0, over, Ease::Oil);
        self.hops(s, down - 1.3, -0.96);
        // ---- their hands go up by themselves
        for w in 0..2 { self.arm(s, down - 0.6 + 0.12 * w as f32, 0.6, w, Some([0.43, 1.40, -0.22])); }
        self.answers(s, down - 0.4, "crown");
        self.staff(s, down - 0.1, "crown");
        // ---- the beak round the branch, and the claws: it is made of knives
        self.t = self.t.max(down - 0.45);
        self.leans(s, self.t, 0.35, 34.0, 0.0);
        let rail = Vec3::new(self.x - 0.30, PERCH[0] + 0.02, PERCH[1]);
        self.opens(s, self.t, 0.15, 13.0);
        let (o, q) = self.tip_at(rail + Vec3::new(0.0, -0.02, 0.05), Vec3::new(-0.10, -0.62, 0.55), 0.0);
        self.flies(s, 0.36, o, q, Ease::Soft, [-0.15, 0.0, -0.15]);
        self.opens(s, self.t, 0.06, 6.0);
        self.current(s, down, true);
        let hum = s.hums.len();
        s.hum(down, 1.0, "arm.on.mill.magnet", Spot::On(self.part("crown"), Vec3::ZERO), 0.7, 1.0);
        self.spreads(s, down + 0.05, 0.22, 0.42, Ease::Snap);
        self.tail(s, down + 0.05, 0.22, -46.0);
        // ---- whatever they have wakes up in their pockets
        let mut v = self.order(s);
        v.sort_by(|a, b| self.thing(a.1).mass.total_cmp(&self.thing(b.1).mass));
        let c = self.part("crown");
        let mut t = down + 0.35;
        let mut stuck = vec![];
        let mut same = [0usize; 2];
        for (m, (w, i)) in v.iter().copied().enumerate() {
            let x = [-1.0f32, 1.0][w];
            let q = self.thing(i);
            let up = upright(&q);
            let high = if up == Quat::IDENTITY { q.size[1] } else { q.size[2] };
            // (it peeps out, and points: each its own way)
            let n = same[w] as f32;
            same[w] += 1;
            let at = self.pocket_at(w) + Vec3::new((0.05 + 0.025 * n) * x, 0.02 + high * 0.30, [0.0, -0.075, 0.075, -0.13, 0.13, 0.0, -0.05, 0.05][same[w] - 1]);
            let lean = Quat::from_rotation_x(-(at.z - self.pocket_at(w).z) * 3.0) * Quat::from_rotation_z((0.34 + 0.10 * n) * x);
            s.lay(i, down + 0.02 + 0.05 * m as f32, 0.16, Spot::At(at), lean * up, Ease::Snap, [0.0; 3]);
            s.size(i, down + 0.02 + 0.05 * m as f32, 0.10, 1.0, Ease::Line);
            let hard = (0.35 + 0.16 * q.mass.min(6.0) + 0.5 * self.fights * (q.dear > 130) as u8 as f32) * self.pace;
            let mut u = down + 0.22 + 0.05 * m as f32;
            while u < t + hard - 0.10 {
                let o = Vec3::new(s.dice.range(-0.012, 0.012), s.dice.range(-0.010, 0.030), s.dice.range(-0.012, 0.012));
                let r = Quat::from_rotation_z(s.dice.range(-0.14, 0.14)) * Quat::from_rotation_x(s.dice.range(-0.14, 0.14));
                u = s.lay(i, u, 0.075, Spot::At(at + o), r * lean * up, Ease::Line, [0.0; 3]);
            }
            if m == 0 { self.answers(s, down + 0.7, "pulls"); }
            self.down(s, (t + 0.10).max(down + 0.2), w);
            t += hard;
            // ---- and is up there, past their elbow. It is heard before it is seen
            let a = m as f32 * 2.399 + 0.5;
            let under = -0.150 - high * 0.5;
            let slot = Vec3::new(a.cos() * 0.255, under, a.sin() * 0.255);
            let far = ((over - at.y).abs() + 0.5) / 4.2 + 0.03 * q.mass.min(4.0);
            let hit = s.lay(i, t, far, Spot::On(c, slot), Quat::from_rotation_y(-a) * up, Ease::Soft, [0.42 * x, -0.10, -0.10]);
            s.sound(t, "arm.mill.whip", Spot::At(at), 0.25, 1.4);
            s.sound(hit, "arm.mill.caught", Spot::On(c, slot), (0.45 + 0.1 * q.mass).min(0.95), (1.25 - 0.08 * q.mass).max(0.8));
            s.deed(hit + 0.02, Deed::Take(i));
            let dip = (0.012 + 0.02 * q.mass).min(0.12);
            let y = s.now(c, Dof::Y, hit);
            s.go(c, Dof::Y, hit, 0.05, y + dip * 0.5, Ease::Out);
            s.go(c, Dof::Y, hit + 0.05, 0.22, y, Ease::Snap);
            s.go(c, Dof::RX, hit, 0.10, -5.0 * a.sin(), Ease::Out);
            s.go(c, Dof::RX, hit + 0.10, 0.4, 0.0, Ease::Soft);
            self.sees(s, t + 0.12, Spot::On(c, Vec3::new(0.0, -0.15, -0.1)));
            if q.dear > 130 { self.answers(s, hit + 0.2, "dear"); }
            stuck.push((i, high, slot));
            t = t.max(hit - 0.12) + s.dice.range(0.05, 0.25) * self.pace;
        }
        // ---- it stays on for a moment longer than one would think
        let t = t + if v.is_empty() { 1.4 } else { 0.7 * self.pace };
        if v.is_empty() { self.answers(s, t - 0.8, "nothing"); }
        for w in 0..2 { self.arm(s, t + 0.6, 0.7, w, None); }
        // ---- up, round, and down over the belt
        let up = self.crown(s, t, 0.45, 0.0, over.max(3.1), Ease::Soft);
        let r = self.crown(s, up - 0.15, 1.35 * self.pace + 0.2, TO_BELT, 3.1, Ease::Oil);
        let lowest = stuck.iter().map(|q| q.1).fold(0.0, f32::max);
        let y = BELT_Y + 0.55 + lowest;
        // (it lets go of the branch as soon as that is over the wall; and has a word to say about it)
        self.t = self.t.max(up + 0.5);
        self.spreads(s, self.t - 0.1, 0.30, 0.0, Ease::Soft);
        self.tail(s, self.t - 0.1, 0.30, 22.0);
        self.leans(s, self.t, 0.35, 4.0, 0.0);
        self.opens(s, self.t, 0.10, 12.0);
        let low = Vec3::new(LIMB[0] + yaw(TO_BELT).mul_vec3(REACH.into()).x, y + 0.2, LIMB[2] + yaw(TO_BELT).mul_vec3(REACH.into()).z);
        let round_to_it = |b: &mut Self, s: &mut Score| { b.turns(s, b.t, 0.35, -112.0); let (o, q) = b.eyes(low, Vec3::new(b.x + 0.5, 2.7, 0.7), 0.85, Vec3::new(-0.9, 0.1, -0.2)); b.flies(s, 0.45, o, q, Ease::Soft, [0.30, 0.25, 0.0]); };
        round_to_it(self, s);
        self.crest(s, self.t, true);
        // ---- one of them it has off the crown before it is let down: that one, it had seen first
        let mut own = None;
        if stuck.len() > 2 && s.dice.chance(0.75) { own = stuck.iter().position(|q| self.thing(q.0).mass < 0.6); }
        let d = self.crown(s, r - 0.1, 0.70 * self.pace, TO_BELT, y, Ease::Oil);
        if let Some(n) = own {
            let (i, high, slot) = stuck.remove(n);
            self.t = self.t.max(d - 0.10);
            let at = low - Vec3::Y * 0.2 + yaw(TO_BELT) * (slot - Vec3::Y * high * 0.2);
            let dir = (at - Vec3::new(self.x + 0.45, 2.3, 0.9)).normalize();
            let (o, q) = self.tip_at(at - dir * 0.16, dir, 0.0);
            self.flies(s, 0.28, o, q, Ease::Soft, [0.1, 0.1, 0.0]);
            let (o, q) = self.tip_at(at, dir, 0.0);
            self.flies(s, 0.09, o, q, Ease::In, [0.0; 3]);
            self.grabs(s, i, self.t, 0.08);
            self.opens(s, self.t, 0.05, self.gape(i));
            s.sound(self.t, "arm.mill.peck", Spot::At(at), 0.6, 1.1);
            // (the crown does not like to let go either)
            s.shake(&s.hand_at(self.rig.arm("leg.r"), self.t), 0.2, 0.0, 1.0);
            let (o, q) = self.tip_at(at - dir * 0.05, dir, 6.0);
            self.flies(s, 0.22, o, q, Ease::Oil, [0.0; 3]);
            self.flies(s, 0.24, Vec3::new(self.x + 0.30, 2.95, 0.10), beak(Vec3::new(0.3, -0.1, -1.0), 0.0), Ease::Snap, [0.0, 0.1, 0.0]);
        }
        // ---- the current goes off
        let off = d.max(if own.is_some() { self.t - 0.35 } else { d }) + 0.15;
        self.current(s, off, false);
        s.hums[hum].long = off - down;
        let mut end = off;
        for (m, (i, _, slot)) in stuck.into_iter().enumerate() {
            let q = self.thing(i);
            let (turn, tall) = laid(&q);
            let from = low - Vec3::Y * 0.2 + yaw(TO_BELT) * slot;
            let at = Vec3::new(low.x + (m as f32 - 3.0) * 0.17 + s.dice.range(-0.04, 0.04), BELT_Y, BELT_Z + s.dice.range(-0.07, 0.07));
            let u = off + 0.03 * m as f32;
            let to = at + Vec3::Y * tall * 0.5;
            let e = s.drop(i, u, Spot::At(to), yaw(s.dice.clone().range(-60.0, 60.0)) * turn, (from.y - to.y).max(0.08));
            self.out(s, i, e, at);
            end = end.max(e);
        }
        s.sound(off + 0.33, "arm.mill.tumble", Spot::At(low.with_y(BELT_Y)), 0.7, 1.2);
        if own.is_some() {
            let how = s.dice.below(6);
            self.plays(s, how);
            end = end.max(self.flicks(s));
        }
        // the crown goes back to where it is left
        let back = self.crown(s, off + 0.8, 0.5, TO_BELT, 3.45, Ease::Soft);
        let home = self.crown(s, back - 0.1, 2.0, LEFT, 3.45, Ease::Oil);
        s.end(home + 1.4);
        self.t = self.t.max(end - 0.3);
        self.before_them(s, 0.5, -1.0);
        self.answers(s, self.t, "gone");
        self.waits(s, 0.4);
        self.ends(s, self.t - 0.6);
    }

    // ------------------------------------------------------------- to the last one

    /// One after another, quickly. Then it has finished, and turns its back; and then it has not.
    fn last(&mut self, s: &mut Score) {
        self.comes(s);
        self.answers(s, self.t, "here");
        self.waits(s, 0.35 * self.pace);
        let mut v = self.order(s);
        // (what they would miss most comes last. It has known that from the beginning)
        v.sort_by_key(|(_, i)| self.thing(*i).dear);
        let end = v.pop();
        for (m, (w, i)) in v.into_iter().enumerate() {
            self.comes_round(s, w);
            self.down(s, self.t + 0.2, w);
            self.spots(s, w, 0.6);
            self.pecks(s, w, i, 0.7);
            if m == 0 { self.staff(s, self.t, "there"); }
            if m == 1 { s.say(self.t, Voice::Watcher, "watches"); }
            if s.dice.chance(0.3) { let h = s.dice.below(6); self.plays(s, h); }
            self.flicks(s);
        }
        // ---- so that was that
        self.before_them(s, 0.40, 1.0);
        self.waits(s, 0.45 * self.pace);
        for w in 0..2 { self.arm(s, self.t, 0.7, w, None); }
        let r = self.back();
        self.turns(s, self.t, 0.35, r);
        self.flies(s, 0.50, Vec3::new(self.x - 0.1, 2.90, 0.62), beak(Vec3::new(0.2, -0.25, 1.0), 0.0), Ease::Soft, [-0.35, 0.2, 0.0]);
        self.sees(s, self.t, Spot::on(self.p.plate, [-0.5, 1.4, -1.6]));
        self.answers(s, self.t, "over");
        let u = self.t;
        self.whets(s, u);
        let times = if end.is_some() { 1 } else { 2 };
        for n in 0..times {
            self.waits(s, 0.35 * self.pace + 0.2);
            // ---- it stops
            self.waits(s, 0.55);
            self.crest(s, self.t, true);
            let w = end.map_or(n % 2, |e| e.0);
            self.turns(s, self.t, 0.20, 0.0);
            let x = [-1.0f32, 1.0][w];
            let at = self.pocket_at(w);
            let (o, q) = self.eyes(at, at + Vec3::new(0.80 * x, 0.55, -0.35), 0.44, Vec3::new(-0.20 * x, -0.85, 0.40));
            self.flies(s, 0.24, o, q, Ease::Snap, [0.45 * x, 0.35, 0.0]);
            s.sound(self.t, "arm.mill.whip", Spot::On(self.head, Vec3::ZERO), 0.4, 0.8);
            s.cue(self.t, What::Dread(0.16));
            self.sees(s, self.t, Spot::On(self.head, GLASS.into()));
            self.staff(s, self.t + 0.1, "once_more");
            self.waits(s, 0.6 * self.pace);
            let Some((w, i)) = end else { self.crest(s, self.t, false); if n + 1 < times { let r = self.back(); self.turns(s, self.t, 0.3, r); self.flies(s, 0.45, Vec3::new(self.x - 0.1, 2.90, 0.62), beak(Vec3::new(0.2, -0.25, 1.0), 0.0), Ease::Soft, [-0.35, 0.3, 0.0]); } continue };
            self.comes_round(s, w);
            if self.fights > 0.35 { self.hand_over_it(s, w); }
            self.pecks(s, w, i, 1.0);
            self.answers(s, self.t, if self.thing(i).dear > 130 { "dear" } else { "mine" });
            // ---- and it is held up for the whole hall to see, with everything it has spread
            self.flies(s, 0.42, Vec3::new(self.x, 3.22, -0.70), beak(Vec3::new(0.0, 0.42, -0.9), 0.0), Ease::Soft, [0.0, 0.2, -0.25]);
            self.spreads(s, self.t - 0.25, 0.32, 1.0, Ease::Snap);
            self.tail(s, self.t - 0.25, 0.30, -38.0);
            self.up_there(s, self.t);
            self.waits(s, 0.9 * self.pace);
            self.spreads(s, self.t, 0.40, 0.0, Ease::Soft);
            self.tail(s, self.t, 0.40, 22.0);
            let g = s.dice.chance(0.6);
            self.gives_up(s, g);
        }
        if end.is_none() { self.answers(s, self.t, "nothing"); }
        self.waits(s, 0.2);
        self.before_them(s, 0.45, -1.0);
        self.answers(s, self.t, "gone");
        self.waits(s, 0.5);
        self.ends(s, self.t - 0.5);
    }
    /// It draws the longest of its feathers through its beak, for something to do; sparks come off it.
    fn whets(&mut self, s: &mut Score, t: f32) {
        self.t = self.t.max(t).max(self.sits);
        self.tail(s, self.t, 0.35, 2.0);
        let f = yaw(self.round);
        let from = Vec3::new(self.x, BIRD[1], BIRD[2]);
        let (root, end) = (from + f * Vec3::new(0.0, 0.135, 0.66), from + f * Vec3::new(0.0, 0.090, 1.50));
        let d = f * Vec3::new(0.30, -0.78, 0.40);
        self.opens(s, self.t, 0.15, 10.0);
        let (o, q) = self.tip_at(root + Vec3::Y * 0.10, d, 0.0);
        self.flies(s, 0.40, o, q, Ease::Soft, [0.0, 0.25, 0.0]);
        let (o, q) = self.tip_at(root - Vec3::Y * 0.015, d, 0.0);
        self.flies(s, 0.10, o, q, Ease::In, [0.0; 3]);
        self.opens(s, self.t, 0.08, 2.0);
        let (o, q) = self.tip_at(end - Vec3::Y * 0.015, d, 0.0);
        s.hum(self.t, 0.55, "arm.on.mill.grind", Spot::On(self.head, TIP.into()), 0.22, 1.7);
        s.fx(self.t + 0.05, 0.45, Fx::Sparks, Spot::On(self.head, TIP.into()), (f * Vec3::new(0.2, -0.3, 0.9)).into(), 0.35);
        self.flies(s, 0.55, o, q, Ease::Oil, [0.0; 3]);
        let (o, q) = self.tip_at(end + f * Vec3::new(0.0, 0.16, 0.05), d, 0.0);
        self.flies(s, 0.16, o, q, Ease::Out, [0.0; 3]);
        self.opens(s, self.t, 0.1, 0.0);
        self.tail(s, self.t + 0.1, 0.35, if self.round.abs() > 90.0 { -14.0 } else { 22.0 });
    }

    // ------------------------------------------------------------- what is it to you?

    /// One thing after another is held up before them, and laid in a row on the edge of the nest; and it is not the thing that is looked at through the glass, but their face.
    fn dear(&mut self, s: &mut Score) {
        self.comes(s);
        self.staff(s, self.t, "ask");
        self.answers(s, self.t + 0.4, "here");
        self.waits(s, 0.4 * self.pace);
        let v = self.order(s);
        if v.is_empty() { self.finds_nothing(s); return; }
        let n = v.len();
        let mut row = vec![];
        for (m, (w, i)) in v.into_iter().enumerate() {
            let quick = if n > 3 { 0.6 } else { 0.9 };
            self.comes_round(s, w);
            self.pecks(s, w, i, quick);
            // ---- held out to one side of its own head, so that it can see them past it
            let side = if m % 2 == 0 { 1.0f32 } else { -1.0 };
            let face = self.face(0.62);
            let (o, q) = self.tip_at(face + Vec3::new(0.36 * side * self.k.max(1.0), 0.02, 0.0), Vec3::new(-0.62 * side, -0.20, 0.42), 14.0 * side);
            self.leans(s, self.t, 0.3, 12.0, 0.0);
            self.flies(s, 0.36 * quick + 0.08, o, q, Ease::Soft, [0.50 * side * self.k.max(1.0).powi(2), 0.15, -0.20]);
            self.sees(s, self.t - 0.1, Spot::Thing(i, Vec3::ZERO));
            let dear = self.thing(i).dear;
            self.waits(s, (0.30 + 0.5 * dear as f32 / 255.0) * self.pace);
            if dear > 130 {
                // (there: that was it)
                self.lens(s, self.t, 2, true);
                self.crest(s, self.t, true);
                self.answers(s, self.t + 0.05, "dear");
                self.waits(s, 0.55 * self.pace);
                self.lens(s, self.t, 2, false);
                self.crest(s, self.t, false);
            }
            // ---- on the edge of the nest with it, beside the last one
            let spot = Vec3::new(NEST[0] - 0.62 + 1.24 * (m as f32 + 0.5) / n as f32, NEST[1] + 0.045, NEST[2] - 0.47);
            let (turn, high) = laid(&self.thing(i));
            let low = self.low(i);
            let d = Vec3::new(0.05, -0.84, 0.36);
            let place = spot + Vec3::Y * high * 0.5;
            let (o, q) = self.tip_at(place + Vec3::Y * (low + 0.02), d, 0.0);
            self.turns(s, self.t, 0.25, -110.0 * side);
            self.flies(s, 0.38 * quick + 0.10, o, q, Ease::Soft, [0.35 * side, 0.50, 0.0]);
            self.lets(s);
            s.lay(i, self.t, 0.08, Spot::At(place), yaw(s.dice.clone().range(-40.0, 40.0)) * turn, Ease::Soft, [0.0; 3]);
            s.sound(self.t + 0.06, "arm.mill.coin", Spot::At(spot), 0.4, 1.0);
            self.opens(s, self.t, 0.08, 14.0);
            self.waits(s, 0.08);
            row.push((i, place, turn, high));
        }
        // ---- now then. The one they looked at
        self.opens(s, self.t, 0.1, 0.0);
        self.before_them(s, 0.42, 1.0);
        self.waits(s, 0.6 * self.pace);
        let k = (0..row.len()).max_by_key(|k| self.thing(row[*k].0).dear).expect("there is one at least");
        let (i, place, ..) = row.remove(k);
        self.turns(s, self.t, 0.25, 110.0);
        let d = Vec3::new(0.05, -0.84, 0.36);
        // (over the row with its glass, to and fro, as if it did not know)
        for r in row.iter().take(2) { let (o, q) = self.eyes(r.1, r.1 + Vec3::new(-0.2, 0.8, -0.3), 0.34, Vec3::new(0.8, -0.2, -0.3)); self.flies(s, 0.22, o, q, Ease::Snap, [0.0, 0.05, 0.0]); self.waits(s, 0.18 * self.pace); }
        self.opens(s, self.t, 0.1, 15.0);
        let low = 0.02;
        let (o, q) = self.tip_at(place + Vec3::Y * low, d, 0.0);
        self.flies(s, 0.26, o, q, Ease::Soft, [-0.10, 0.10, 0.0]);
        self.grabs(s, i, self.t, 0.08);
        self.opens(s, self.t, 0.05, self.gape(i));
        self.waits(s, 0.08);
        self.turns(s, self.t, 0.30, 0.0);
        self.staff(s, self.t, "that_one");
        self.shows(s, i);
        // it is thrown up; and it is thrown up higher; and it is caught a hand's breadth over the floor
        if self.thing(i).mass < 1.6 { self.tosses(s, i); self.nearly_lost(s, i); }
        self.into_the_nest(s, i);
        let mut end = self.gives_up(s, true);
        // ---- and all the rest at once, with a wing
        if !row.is_empty() {
            self.turns(s, self.t, 0.30, 90.0);
            self.flies(s, 0.35, Vec3::new(self.x - 0.35, 3.0, 0.05), beak(Vec3::new(-0.7, -0.35, 0.5), 0.0), Ease::Soft, [0.0, 0.2, 0.0]);
            let t = self.t;
            self.spreads(s, t, 0.26, 0.8, Ease::Snap);
            self.spreads(s, t + 0.30, 0.20, 0.10, Ease::In);
            s.go(self.bird, Dof::RY, t + 0.28, 0.24, 124.0, Ease::Out);
            self.round = 124.0;
            s.sound(t + 0.34, "arm.mill.knives", Spot::at(NEST), 0.7, 0.8);
            for (m, (i, _, turn, high)) in row.into_iter().enumerate() {
                let at = self.belt(s, -0.55 + 0.22 * m as f32);
                let to = at + Vec3::Y * high * 0.5;
                let u = t + 0.34 + 0.05 * m as f32;
                let round = yaw(s.dice.range(-60.0, 60.0)) * turn;
                let far = s.lay(i, u, 0.46 + 0.02 * m as f32, Spot::At(to), round, Ease::Line, [0.0, 0.42, 0.0]);
                let far = s.lay(i, far, 0.12, Spot::At(to - Vec3::X * 0.03), round, Ease::Line, [0.0, 0.04, 0.0]);
                self.out(s, i, far, at);
                end = end.max(far);
            }
            self.t = t + 0.75;
            self.spreads(s, self.t, 0.3, 0.0, Ease::Soft);
        }
        self.turns(s, self.t, 0.3, 0.0);
        self.before_them(s, 0.45, -1.0);
        self.answers(s, self.t, "gone");
        self.waits(s, 0.5);
        self.ends(s, self.t.max(end) - 0.4);
    }
    /// It slips out of the beak. It falls past the branch, and past them, and there it is caught.
    fn nearly_lost(&mut self, s: &mut Score, i: u8) {
        let (_, how) = self.has.expect("it has something");
        let x = 0.74f32;
        let top = Vec3::new(x, 2.10, -1.12);
        let d = Vec3::new(0.0, -0.45, -0.70);
        let (o, q) = self.tip_at(top, d, 0.0);
        self.flies(s, 0.36, o, q, Ease::Soft, [0.2, 0.2, -0.1]);
        self.waits(s, 0.20);
        self.opens(s, self.t, 0.05, 12.0);
        self.lets(s);
        let low = Vec3::new(x, 0.42, -1.16);
        let fall = (2.0 * (top.y - low.y) / 9.81f32).sqrt();
        let up = upright(&self.thing(i));
        s.lay(i, self.t, fall, Spot::At(low), Quat::from_rotation_x(2.6) * up, Ease::Drop, [0.0; 3]);
        self.sees(s, self.t, Spot::Thing(i, Vec3::ZERO));
        s.cue(self.t + 0.1, What::Dread(0.18));
        // (after it, head first: the neck is just long enough)
        let (o, q) = self.tip_at(low + Vec3::new(0.0, 0.05, 0.03), Vec3::new(0.10, -0.92, -0.10), 0.0);
        self.leans(s, self.t, 0.3, 30.0, -8.0);
        self.flies(s, fall, o, q, Ease::In, [0.25, 0.10, 0.0]);
        self.has = Some((i, how));
        self.grabs(s, i, self.t, 0.04);
        self.opens(s, self.t, 0.04, self.gape(i));
        s.sound(self.t, "arm.mill.peck", Spot::At(low), 0.7, 0.9);
        self.waits(s, 0.45 * self.pace);
        self.answers(s, self.t, "plays");
        self.leans(s, self.t, 0.5, 6.0, 0.0);
    }

    // ------------------------------------------------------------- the nest is turned over

    /// What is theirs lies somewhere in it. Other people's things fly over its shoulder until it has found it.
    fn nest(&mut self, s: &mut Score) {
        // ---- they have nothing: it is all in there
        let n = self.j.things.iter().rposition(|q| q.there()).map_or(0, |i| i + 1);
        let c = Vec3::from(NEST);
        let mut lies = vec![];
        for i in 0..n as u8 {
            let q = self.thing(i);
            let (turn, high) = laid(&q);
            let at = Vec3::new(c.x - 0.70 + 1.40 * ((i as f32 * 0.618 + 0.3).fract()), c.y + 0.12 + 0.02 * (i % 3) as f32, c.z - 0.26 + 0.10 * (i % 2) as f32);
            s.thing(Spot::At(at + Vec3::Y * (high * 0.25)), yaw(i as f32 * 77.0) * Quat::from_rotation_x(0.4) * turn);
            if !q.there() { s.size(i, 0.0, 0.0, 0.0, Ease::Line); } else { lies.push((i, at)); }
        }
        for b in JUNK { s.mine(self.part(b)); }
        self.comes(s);
        self.staff(s, self.t, "back");
        self.waits(s, 0.5 * self.pace);
        if lies.is_empty() { self.finds_nothing(s); return; }
        s.dice.shuffle(&mut lies);
        let many = lies.len();
        let mut junk = 0;
        for (m, (i, at)) in lies.into_iter().enumerate() {
            let side = if at.x > c.x { 1.0f32 } else { -1.0 };
            self.turns(s, self.t, 0.30, -108.0 * side);
            self.hops(s, self.t, (at.x - 0.10 * side).clamp(-0.9, 0.9));
            // ---- not that. Not that either
            for _ in 0..if m == 0 { 2 } else { (many < 4) as usize } { if junk < JUNK.len() { self.not_that(s, junk, side); junk += 1; } }
            // ---- its head goes in up to the eyes
            let d = Vec3::new(-0.10 * side, -0.90, 0.22);
            self.opens(s, self.t, 0.1, 14.0);
            let (o, q) = self.tip_at(at + Vec3::Y * 0.12, d, 0.0);
            self.flies(s, 0.30 * self.pace, o, q, Ease::Soft, [0.10 * side, 0.20, 0.0]);
            let (o, q) = self.tip_at(at + Vec3::Y * 0.01, d, 0.0);
            self.flies(s, 0.12, o, q, Ease::In, [0.0; 3]);
            s.sound(self.t, "arm.mill.hoard", Spot::At(at), 0.6, 1.0);
            for n in 0..2 { let (o, q) = self.tip_at(at + Vec3::new(if n == 0 { 0.05 } else { -0.05 }, 0.02, 0.0), d, 0.0); self.flies(s, 0.11, o, q, Ease::Soft, [0.0; 3]); }
            self.grabs(s, i, self.t, 0.08);
            self.opens(s, self.t, 0.05, self.gape(i));
            s.size(i, self.t, 0.08, 1.0, Ease::Line);
            let (o, q) = self.tip_at(at + Vec3::new(0.0, 0.62, -0.10), Vec3::new(-0.2 * side, -0.5, 0.4), 0.0);
            self.flies(s, 0.24, o, q, Ease::Out, [0.0; 3]);
            // ---- is it this? It is held up to them
            let back = self.thing(i);
            self.turns(s, self.t, 0.28, 0.0);
            let w = match back.from { from::POCKET_L | from::HAND_L => 0usize, from::POCKET_R | from::HAND_R => 1, _ => m % 2 };
            if m == 0 || back.dear > 130 {
                let face = self.face(0.66);
                let (o, q) = self.tip_at(face + Vec3::new(0.36 * side * self.k.max(1.0), 0.02, 0.0), Vec3::new(-0.45 * side, -0.25, 0.55), 10.0 * side);
                self.flies(s, 0.46 * self.pace, o, q, Ease::Soft, [0.55 * side, 0.25, -0.15]);
                self.sees(s, self.t - 0.15, Spot::Thing(i, Vec3::ZERO));
                self.waits(s, 0.55 * self.pace);
                self.answers(s, self.t - 0.3, "back");
                // (they nod)
                s.sees(0, self.t, Some(Spot::on(self.p.plate, [0.0, 1.1, -1.2])));
                self.waits(s, 0.30);
                self.sees(s, self.t, Spot::Thing(i, Vec3::ZERO));
            }
            // ---- into the pocket with it, and patted; and it has to think about something else at once
            let x = [-1.0f32, 1.0][w];
            self.hops(s, self.t - 0.2, 0.62 * x);
            let at = self.pocket_at(w);
            let d = Vec3::new(-0.34 * x, -0.93, 0.05);
            self.arm(s, self.t, 0.35, w, Some([0.46, 0.98, -0.20]));
            let low = self.low(i).max(0.0);
            let (o, q) = self.at_pocket(w, at - d * (0.20 + low * 1.6), d, 0.0);
            self.flies(s, 0.42 * self.pace, o, q, Ease::Soft, [0.35 * x, 0.10, -0.10]);
            let (o, q) = self.at_pocket(w, at - d * 0.01, d, 0.0);
            self.flies(s, 0.24, o, q, Ease::Soft, [0.0; 3]);
            self.lets(s);
            let into = Spot::On(self.p.plate, Vec3::new(POCKET[0] * x * 0.9, POCKET[1] - Plate::low(self.j) - 0.05, POCKET[2]) * self.k);
            s.lay(i, self.t - 0.08, 0.14, into, upright(&back), Ease::In, [0.0; 3]);
            s.size(i, self.t - 0.06, 0.13, 0.0, Ease::Line);
            s.deed(self.t + 0.06, Deed::Fit(i));
            self.opens(s, self.t, 0.08, 10.0);
            for _ in 0..2 { let (o, q) = self.at_pocket(w, at - d * 0.09, d, 0.0); self.flies(s, 0.10, o, q, Ease::Out, [0.0; 3]); let (o, q) = self.at_pocket(w, at - d * 0.012, d, 0.0); self.flies(s, 0.08, o, q, Ease::In, [0.0; 3]); s.sound(self.t, "arm.mill.felt", Spot::At(at), 0.3, 1.2); }
            self.arm(s, self.t + 0.2, 0.7, w, None);
            self.crest(s, self.t, false);
            let (o, q) = self.at_pocket(w, at - d * 0.40, d, 0.0);
            self.flies(s, 0.16, o, q, Ease::Out, [0.08 * x, 0.0, 0.0]);
        }
        // ---- it looks at that pocket. It knows now what is in it. It has to be led away by itself
        let w = 1;
        self.spots(s, w, 1.0);
        self.waits(s, 0.5);
        self.answers(s, self.t, "back");
        let x = [-1.0f32, 1.0][w];
        let at = self.pocket_at(w);
        let (o, q) = self.eyes(at, at + Vec3::new(0.9 * x, 0.8, -0.4), 0.85, Vec3::new(-0.20 * x, -0.85, 0.40));
        self.flies(s, 0.5, o, q, Ease::Soft, [0.0; 3]);
        self.crest(s, self.t, false);
        let t = self.t;
        self.ends(s, t - 0.3);
        // (what flew over its shoulder lies where it lay: it has fetched all of it again by the time anybody looks)
        for (n, b) in JUNK.into_iter().enumerate().take(junk) { let b = self.part(b); s.shown(b, t + 1.5 + 0.2 * n as f32, 0.3, true); }
    }
    /// Where one of its own things lies.
    fn lies(&self, n: usize) -> Vec3 {
        let rest = &self.rig.bones[self.part(JUNK[n]) as usize].rest;
        Vec3::new(NEST[0], NEST[1] - 0.20, NEST[2]) + Vec3::from(rest.translation) * Vec3::new(1.0, 0.86, 1.0)
    }
    /// It takes up something of its own.
    fn takes_up(&mut self, s: &mut Score, n: usize, side: f32) {
        let at = self.lies(n);
        let d = Vec3::new(-0.12 * side, -0.88, 0.22);
        self.opens(s, self.t, 0.1, 14.0);
        let (o, q) = self.tip_at(at + Vec3::Y * 0.10, d, 0.0);
        self.flies(s, 0.28 * self.pace, o, q, Ease::Soft, [0.10 * side, 0.20, 0.0]);
        let (o, q) = self.tip_at(at + Vec3::Y * 0.02, d, 0.0);
        self.flies(s, 0.10, o, q, Ease::In, [0.0; 3]);
        s.sound(self.t, "arm.mill.peck", Spot::At(at), 0.45, 1.2);
        self.opens(s, self.t, 0.05, 3.0);
        self.own = Some(n);
        s.lamp(throat(self.rig), self.t, 0.15, 1.0);
        let (o, q) = self.tip_at(at + Vec3::Y * 0.03, d, 0.0);
        self.flies(s, 0.08, o, q, Ease::Line, [0.0; 3]);
    }
    /// And there it lies again, or somewhere else on the heap.
    fn puts_down(&mut self, s: &mut Score, at: Vec3, turn: Quat, side: f32) {
        let Some(n) = self.own else { return };
        let d = Vec3::new(-0.12 * side, -0.88, 0.22);
        let (o, q) = self.tip_at(at + Vec3::Y * 0.12, d, 0.0);
        self.flies(s, 0.30, o, q, Ease::Soft, [0.10 * side, 0.12, 0.0]);
        let (o, q) = self.tip_at(at + Vec3::Y * 0.03, d, 0.0);
        self.flies(s, 0.14, o, q, Ease::Soft, [0.0; 3]);
        self.own = None;
        s.lamp(throat(self.rig), self.t + 0.05, 0.25, 0.0);
        let b = self.part(JUNK[n]);
        let q = &self.rig.bones[b as usize];
        if at.distance(self.lies(n)) < 0.02 { s.rides(self.rig, b, self.t, 0.10, Spot::On(q.on, Vec3::from(q.rest.translation)), Quat::IDENTITY, Ease::Soft, [0.0; 3]); } else { s.rides(self.rig, b, self.t, 0.10, Spot::At(at), turn, Ease::Soft, [0.0; 3]); }
        s.sound(self.t + 0.06, "arm.mill.coin", Spot::At(at), 0.4, 1.1);
        self.opens(s, self.t, 0.08, 12.0);
        let (o, q) = self.tip_at(at + Vec3::Y * 0.14, d, 0.0);
        self.flies(s, 0.14, o, q, Ease::Out, [0.0; 3]);
        self.opens(s, self.t, 0.08, 0.0);
    }
    /// Something of somebody else's: seen, and not wanted. It goes over the shoulder, and comes down in the nest again on the other side.
    fn not_that(&mut self, s: &mut Score, n: usize, side: f32) {
        let b = self.part(JUNK[n]);
        let at = self.lies(n);
        self.takes_up(s, n, side);
        let (o, q) = self.tip_at(at + Vec3::new(0.10 * side, 0.70, -0.30), Vec3::new(-0.3 * side, -0.2, -0.6), 0.0);
        self.flies(s, 0.24, o, q, Ease::Out, [0.0; 3]);
        // (one look, and away with it)
        self.waits(s, 0.26 * self.pace);
        let q = beak(Vec3::new(0.7 * side, 0.5, 0.5), 0.0);
        self.flies(s, 0.13, self.at + Vec3::new(0.10 * side, 0.12, 0.10), q, Ease::In, [0.0; 3]);
        self.opens(s, self.t - 0.03, 0.05, 20.0);
        self.own = None;
        s.lamp(throat(self.rig), self.t + 0.05, 0.25, 0.0);
        let land = Vec3::new(NEST[0] + 0.55 * side - 0.3 * n as f32 * side, NEST[1] + 0.05, NEST[2] + 0.22);
        let far = s.rides(self.rig, b, self.t, 0.55, Spot::At(land), Quat::from_rotation_x(TAU * 0.8), Ease::Line, [0.0, 0.50, 0.0]);
        s.shown(b, far, 0.10, false);
        s.sound(far, "arm.mill.coin", Spot::At(land), 0.5, 1.0);
        let q = &self.rig.bones[b as usize];
        s.rides(self.rig, b, far + 0.3, 0.05, Spot::On(q.on, Vec3::from(q.rest.translation)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
    }

    // ------------------------------------------------------------- when nobody is there

    fn does(&mut self, s: &mut Score, what: u64) {
        match what {
            0 => self.sorts(s),
            1 => { let side = if self.x > 0.1 { -98.0 } else { 98.0 }; self.turns(s, self.t, 0.35, side); self.waits(s, 0.3); let t = self.t; self.whets(s, t); self.waits(s, 0.3); self.whets(s, t); self.shakes(s, self.t + 0.1); self.waits(s, 0.4); }
            2 => self.admires(s),
            3 => self.scolds(s),
            4 => self.dozes(s),
            _ => self.strolls(s),
        }
    }
    /// One of its things would look better over there. It lays it there, steps back, puts its head on one side, and on the other. It looked better where it was.
    fn sorts(&mut self, s: &mut Score) {
        let n = s.dice.below(JUNK.len());
        let at = self.lies(n);
        let side = if at.x > NEST[0] { 1.0f32 } else { -1.0 };
        self.turns(s, self.t, 0.32, -108.0 * side);
        self.hops(s, self.t, (at.x + 0.20 * side).clamp(-0.9, 0.9));
        self.waits(s, 0.5);
        self.takes_up(s, n, side);
        // (seen against the light)
        let up = Vec3::new(self.x - 0.10 * side, 2.62, 0.42);
        let (o, q) = self.tip_at(up, Vec3::new(-0.5 * side, 0.25, 0.4), 12.0 * side);
        self.flies(s, 0.45, o, q, Ease::Soft, [0.0, 0.1, 0.0]);
        self.waits(s, 0.7);
        let (o, q) = self.tip_at(up, Vec3::new(-0.6 * side, 0.15, 0.1), -14.0 * side);
        self.flies(s, 0.25, o, q, Ease::Snap, [0.0; 3]);
        self.waits(s, 0.5);
        let there = Vec3::new(NEST[0] - 0.42 * side, NEST[1] + 0.20, NEST[2] - 0.26);
        self.puts_down(s, there, yaw(70.0 * side) * Quat::from_rotation_x(-0.2), side);
        for v in [1.0f32, -1.0] {
            let (o, q) = self.eyes(there, there + Vec3::new(0.55 * v, 0.75, -0.40), 0.62, Vec3::new(-0.7 * v, -0.2, 0.3));
            self.flies(s, 0.22, o, q, Ease::Snap, [0.0, 0.08, 0.0]);
            self.waits(s, 0.75);
        }
        let d = Vec3::new(-0.12 * side, -0.88, 0.22);
        self.opens(s, self.t, 0.1, 14.0);
        let (o, q) = self.tip_at(there + Vec3::Y * 0.05, d, 0.0);
        self.flies(s, 0.26, o, q, Ease::Soft, [0.0, 0.10, 0.0]);
        self.opens(s, self.t, 0.05, 3.0);
        self.own = Some(n);
        let (o, q) = self.tip_at(there + Vec3::Y * 0.08, d, 0.0);
        self.flies(s, 0.10, o, q, Ease::Line, [0.0; 3]);
        self.puts_down(s, at, Quat::IDENTITY, side);
        self.waits(s, 0.3);
    }
    /// There is a looking glass at the end of the branch. Somebody has hung it there, or it has fetched it. It looks at itself from the one side, and from the other; and with everything spread.
    fn admires(&mut self, s: &mut Score) {
        self.hops(s, self.t, -0.70);
        self.turns(s, self.sits, 0.30, 58.0);
        self.t = self.t.max(self.sits);
        let m = Vec3::from(MIRROR);
        for (n, v) in [1.0f32, -1.0, 1.0].into_iter().enumerate() {
            let (o, q) = self.eyes(m, m + Vec3::new(0.75, 0.18 * v, -0.45 * v), 0.56 - 0.06 * n as f32, Vec3::new(-0.15, 0.2 * v, 0.9 * v));
            self.flies(s, 0.30, o, q, Ease::Soft, [0.10, 0.10, 0.0]);
            if n == 1 { self.lens(s, self.t, 0, true); }
            self.waits(s, 0.75);
            if n == 1 { self.lens(s, self.t, 0, false); }
        }
        // now all of it
        self.flies(s, 0.40, m + Vec3::new(0.86, 0.36, -0.10), beak(Vec3::new(-0.9, 0.12, 0.1), 0.0), Ease::Soft, [0.0; 3]);
        self.crest(s, self.t - 0.2, true);
        self.spreads(s, self.t - 0.15, 0.40, 0.92, Ease::Snap);
        self.tail(s, self.t - 0.15, 0.35, -34.0);
        self.waits(s, 1.5);
        self.flies(s, 0.22, m + Vec3::new(0.80, 0.30, -0.26), beak(Vec3::new(-0.9, 0.0, 0.35), 22.0), Ease::Snap, [0.0; 3]);
        self.waits(s, 0.9);
        self.chatters(s, self.t, 6);
        self.waits(s, 0.4);
        self.spreads(s, self.t, 0.45, 0.0, Ease::Soft);
        self.tail(s, self.t, 0.45, 22.0);
        self.crest(s, self.t, false);
    }
    /// It cannot stand that thing with the magnets, and tells it so, and pecks at it; and then it moves, and that is worse.
    fn scolds(&mut self, s: &mut Score) {
        let c = self.part("crown");
        let at = Vec3::from(LIMB) + yaw(LEFT) * Vec3::from(REACH) - Vec3::Y * (WOUND + 0.02);
        self.hops(s, self.t, 0.42);
        self.turns(s, self.sits, 0.25, -34.0);
        let rim = at + Vec3::new(-0.27, -0.02, 0.18);
        let (o, q) = self.eyes(rim, rim + Vec3::new(-0.45, -0.45, 0.55), 0.52, Vec3::new(0.2, 0.9, 0.2));
        self.flies(s, 0.26, o, q, Ease::Snap, [0.0; 3]);
        self.crest(s, self.t, true);
        self.waits(s, 0.8);
        let d = Vec3::new(0.72, 0.36, -0.50);
        let (o, q) = self.tip_at(rim - d.normalize() * 0.30, d, 0.0);
        self.flies(s, 0.24, o, q, Ease::Soft, [0.0; 3]);
        self.chatters(s, self.t, 9);
        self.waits(s, 1.0);
        for n in 0..2 {
            let (o, q) = self.tip_at(rim, d, 0.0);
            self.flies(s, 0.08, o, q, Ease::In, [0.0; 3]);
            s.sound(self.t, "arm.mill.caught", Spot::On(c, Vec3::ZERO), 0.6, 1.3 + 0.1 * n as f32);
            let hard = 6.0 + 5.0 * n as f32;
            for (k, v) in [1.0f32, -0.8, 0.55, -0.35, 0.18, 0.0].into_iter().enumerate() { let u = self.t + 0.48 * k as f32; s.go(c, Dof::RZ, u, 0.46, -hard * v, Ease::Soft); s.go(c, Dof::RX, u, 0.46, -hard * 0.6 * v, Ease::Soft); }
            // ---- back, at once, and down behind its own shoulder
            self.flies(s, 0.20, Vec3::new(self.x - 0.24, 2.72, -0.30), beak(Vec3::new(0.5, 0.35, -0.6), 16.0), Ease::Snap, [0.0; 3]);
            self.waits(s, if n == 0 { 0.8 } else { 1.6 });
            if n == 0 { let (o, q) = self.tip_at(rim - d.normalize() * 0.26, d, 0.0); self.flies(s, 0.40, o, q, Ease::Soft, [0.0; 3]); self.waits(s, 0.15); }
        }
        self.crest(s, self.t, false);
    }
    /// Its head goes under a wing, and the light in its glass goes down. It does not sleep. Something in the nest has moved.
    fn dozes(&mut self, s: &mut Score) {
        let glass = (0..self.rig.lamps.len()).rfind(|i| self.rig.lamps[*i].bone == self.head).expect("it has an eye");
        s.mine_lamp(glass);
        self.turns(s, self.t, 0.3, -14.0);
        self.t = self.t.max(self.sits);
        s.go(self.part("wing.r"), Dof::RZ, self.t, 0.5, 40.0, Ease::Soft);
        let under = Vec3::new(self.x + 0.40, 2.44, 0.30);
        let (o, q) = self.tip_at(under, Vec3::new(-0.42, -0.42, 0.72), 0.0);
        self.flies(s, 1.1, o, q, Ease::Soft, [0.25, 0.10, -0.25]);
        s.go(self.part("wing.r"), Dof::RZ, self.t, 0.7, 17.0, Ease::Soft);
        s.lamp(glass, self.t, 1.2, 0.10);
        let t = self.t;
        for n in 0..3 { let u = t + 0.2 + 1.5 * n as f32; s.go(self.bird, Dof::Y, u, 0.7, 0.020, Ease::Soft); s.go(self.bird, Dof::Y, u + 0.75, 0.7, 0.0, Ease::Soft); }
        self.waits(s, 4.7);
        s.lamp(glass, self.t, 0.05, 1.0);
        s.sound(self.t - 0.25, "arm.mill.hoard", Spot::at(NEST), 0.40, 0.95);
        s.go(self.part("wing.r"), Dof::RZ, self.t, 0.12, 40.0, Ease::Snap);
        let (o, q) = self.eyes(Vec3::from(NEST) + Vec3::Y * 0.2, Vec3::new(self.x + 0.5, 2.9, 0.0), 1.30, Vec3::new(-0.9, 0.1, 0.0));
        self.flies(s, 0.30, o, q, Ease::Snap, [0.25, 0.1, -0.15]);
        self.crest(s, self.t - 0.2, true);
        s.go(self.part("wing.r"), Dof::RZ, self.t, 0.3, 6.0, Ease::Soft);
        self.waits(s, 1.1);
        let (o, q) = self.eyes(Vec3::new(0.2, 0.9, -2.0), Vec3::new(self.x, 2.8, -0.5), 1.30, Vec3::new(0.9, 0.0, -0.3));
        self.flies(s, 0.30, o, q, Ease::Snap, [0.0, 0.0, -0.2]);
        self.waits(s, 0.9);
        self.crest(s, self.t, false);
    }
    /// From the one end of its branch to the other. It looks down to where they come from; it looks down to where they go. It knocks on the branch, and listens.
    fn strolls(&mut self, s: &mut Score) {
        let t = self.hops(s, self.t, 0.82);
        self.t = self.t.max(t - 0.4);
        let gate = Vec3::new(2.3, 1.1, plate::SLOT);
        let (o, q) = self.eyes(gate, Vec3::new(1.2, 2.6, -0.6), 1.25, Vec3::new(0.2, -0.3, -0.9));
        self.flies(s, 0.24, o, q, Ease::Snap, [0.0; 3]);
        self.waits(s, 1.1);
        self.taps(s);
        let t = self.hops(s, self.t + 0.1, -0.72);
        self.flies(s, 0.9, Vec3::new(-0.55, 2.86, -0.62), beak(Vec3::new(-0.4, -0.1, -0.9), 0.0), Ease::Soft, [0.0, 0.15, 0.0]);
        self.t = self.t.max(t - 0.2);
        let (o, q) = self.eyes(Vec3::new(-2.3, 0.9, plate::SLOT), Vec3::new(-1.1, 2.6, -0.7), 1.25, Vec3::new(0.2, -0.3, -0.9));
        self.flies(s, 0.24, o, q, Ease::Snap, [0.0; 3]);
        self.waits(s, 1.0);
    }
    /// So that the next thing can begin where this one began.
    fn sits_again(&mut self, s: &mut Score, end: f32) {
        self.t = self.t.max(end - 3.4);
        self.turns(s, self.t, 0.35, SITS);
        self.hops(s, self.t + 0.3, BIRD[0]);
        self.leans(s, self.t, 0.5, 0.0, 0.0);
        self.flies(s, 0.9, HEAD.into(), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        for i in 0..5 { s.go(self.part(&format!("crest{i}")), Dof::RX, self.t, 0.2, 24.0 + 3.0 * i as f32, Ease::Soft); }
    }
    /// It looks at whoever stands there, over so far, and `low` under their eyes: at what they have about them.
    fn peers(&mut self, s: &mut Score, secs: f32, off: P3, low: f32, f: P3) {
        let you = self.rig.bone("you.near");
        let off = Vec3::from(off);
        let q = glass(-off, f.into());
        let o = off - q * Vec3::from(GLASS) - Vec3::Y * low;
        s.rides(self.rig, self.head, self.t, secs, Spot::On(you, o), q, Ease::Snap, [0.0; 3]);
        // (how far off they are it finds out as it goes: as much neck as there is)
        s.pays(self.rig, self.neck, self.t, secs.max(0.3), 2.05, Ease::Soft);
        if let Some(n) = self.own { s.rides(self.rig, self.part(JUNK[n]), self.t, secs, Spot::On(self.head, PINCH.into()), q.inverse() * dangles(q), Ease::Soft, [0.0; 3]); }
        (self.at, self.q) = (Vec3::new(0.3, 1.62, -1.8) + o, q);
        self.t += secs;
        s.end(self.t);
    }
}

/// How long it is about one thing and another when nobody is there; and what that is: as many as there is time for, and never the same twice running.
pub const ACT: f32 = 26.0;
pub fn act(s: &mut Score, rig: &Rig, i: u64) {
    let j = Job { tall: 1.65, has: crate::body::WHOLE, awake: true, cruel: 0.6, seed: i, ..Default::default() };
    let mut b = Bird::begins(s, rig, &j);
    let mut what = (i * 5 + 1) % 6;
    b.t = 0.6 + s.dice.range(0.0, 0.8);
    for n in 0..4 {
        if b.t > ACT - 8.0 { break; }
        // (there is only time for something short)
        if b.t > ACT - 12.6 { what = 1; }
        if n > 0 { b.waits(s, 0.3); b.turns(s, b.t, 0.3, SITS); b.leans(s, b.t, 0.4, 0.0, 0.0); b.waits(s, 0.4); }
        b.does(s, what);
        what = (what + 1 + (i / 6 + n) % 4) % 6;
    }
    b.sits_again(s, ACT);
}
/// What it does when somebody comes near: it has seen them before they have seen it. It would like to know what they have. It would like to swap.
pub fn notice(s: &mut Score, rig: &Rig) {
    let j = Job { tall: 1.65, has: crate::body::WHOLE, awake: true, cruel: 0.6, seed: 77, ..Default::default() };
    let mut b = Bird::over(s, rig, &j);
    b.crest(s, 0.05, true);
    b.peers(s, 0.34, [0.28, 0.42, 1.15], 0.0, [0.2, -0.5, -0.2]);
    b.waits(s, 0.7);
    b.peers(s, 0.20, [-0.42, 0.16, 0.95], 0.0, [0.3, -0.9, 0.0]);
    b.lens(s, b.t, 1, true);
    b.waits(s, 0.9);
    // ---- and what is that?
    b.peers(s, 0.22, [0.20, 0.30, 0.90], 0.72, [-0.7, -0.5, 0.0]);
    b.lens(s, b.t, 1, false);
    b.lens(s, b.t + 0.15, 0, true);
    b.waits(s, 1.2);
    b.lens(s, b.t, 0, false);
    b.crest(s, b.t, false);
    // ---- it fetches something of its own, and holds it out to them, and looks at them past it
    b.takes_up(s, 1, -1.0);
    b.peers(s, 0.65, [0.30, 0.30, 1.05], 0.10, [-0.6, -0.3, -0.5]);
    b.waits(s, 1.0);
    b.peers(s, 0.25, [0.10, 0.44, 0.98], 0.16, [-0.7, -0.4, -0.4]);
    b.waits(s, 1.6);
    // (no? No. It is far too good for them)
    let at = b.lies(1);
    b.puts_down(s, at, Quat::IDENTITY, -1.0);
    b.peers(s, 0.50, [-0.30, 0.40, 1.10], 0.0, [0.4, -0.6, -0.2]);
    b.waits(s, 2.0);
}

#[cfg(test)]
mod tests {
    use super::super::rattle_plate::BELT;
    use crate::body::{Figure, Part, WHOLE};
    use crate::check::{about_them, moment};
    use crate::rig::Spot;
    use crate::score::{Deed, What};
    use crate::station::{by_id, from, lines, Job, Spec, Temper, Thing, THINGS};
    use glam::Vec3;
    use std::collections::BTreeSet;

    /// Whoever comes: as usual, very large, very small, with one arm, asleep; with nothing, with one thing, with eight, with what is too heavy for a pocket.
    fn whoever(o: usize, n: u64) -> (Job, Figure) {
        let v: [(f32, u8, &[&str], u8); 7] = [
            (1.65, WHOLE, &["watch"], from::POCKET_L),
            (3.00, WHOLE, &["letter", "key", "loaf", "bottle"], from::BAG),
            (0.95, WHOLE, &["needle", "photo", "key", "coins", "letter", "watch", "apple", "knife"], from::NOWHERE),
            (1.72, WHOLE & !Part::ArmL.bit(), &["sack", "needle"], from::NOWHERE),
            (1.80, WHOLE & !Part::ArmR.bit(), &["rifle", "book", "hammer"], from::HAND_L),
            (1.60, WHOLE, &[], from::NOWHERE),
            (2.10, WHOLE, &["key", "coins", "scarf"], from::FIST),
        ];
        let (tall, has, what, at) = v[n as usize % 7];
        let mut things = [Thing::default(); THINGS];
        for (i, (q, w)) in things.iter_mut().zip(what).enumerate() { *q = Thing { to: 1, dear: ((i as u64 * 90 + n * 60) % 256) as u8, from: if i == 0 { at } else { from::NOWHERE }, ..Thing::common(w) }; }
        if n > 6 { things = about_them(n); }
        let fig = Figure { has, ..Figure::new(tall) };
        (Job { option: o as u8, seed: n * 7919 + o as u64, has, tall: fig.build.tall, grade: 4, awake: n % 4 != 3, cruel: (n % 3) as f32 / 2.0, fight: (n % 5) as f32 / 4.0, things, ..Default::default() }, fig)
    }

    /// The porter and the magpie, by every one of their options, in both houses and in all that there are of them: each thing somebody has about them is taken once, at a second at which
    /// the machine has it and they have not; it goes on once after that, from where it lies on the belt; and at the end there is nothing of it left there. Where things are given back
    /// each of them is, once, and nothing is taken.
    #[test]
    fn what_they_have_is_taken_once_and_goes_on() {
        let mut bad = vec![];
        for id in ["porter", "magpie"] {
            let m = by_id(id).expect("it is there");
            for v in 0..3u8 {
                let spec = Spec { long: 6.0, house: v % 2, variant: v };
                let rig = m.bones(&spec);
                let plate = rig.bone("plate");
                let on_them = |mut b| loop { if b == plate { return true } if b == crate::kit::BASE { return false } b = rig.bones[b as usize].on; };
                for (o, c) in m.options.iter().enumerate() {
                    for n in 0..10 {
                        let (j, fig) = whoever(o, n);
                        let s = (m.score)(&rig, &spec, &j);
                        let at = |d: Deed| s.cues.iter().filter(|c| c.what == What::Deed(d)).map(|c| c.t).collect::<Vec<f32>>();
                        for (i, t) in j.things.iter().enumerate() {
                            let name = format!("{id}:{}, {v}, {n}, thing {i}", c.id);
                            let i = i as u8;
                            let (take, out, fit) = (at(Deed::Take(i)), at(Deed::Out(i, 1)), at(Deed::Fit(i)));
                            if !t.there() { if take.len() + out.len() + fit.len() > 0 { bad.push(format!("{name}: there is no such thing")); } continue; }
                            if ["back", "nest"].contains(&c.id) { if fit.len() != 1 || take.len() + out.len() > 0 { bad.push(format!("{name}: given back at {fit:?}, taken at {take:?}, gone at {out:?}")); } continue; }
                            if take.len() != 1 || out.len() != 1 || out[0] <= take[0] || out[0] > s.long - 1.0 || !fit.is_empty() { bad.push(format!("{name}: taken at {take:?}, gone at {out:?} of {:.1}", s.long)); continue; }
                            let see = |t: f32| { let (p, f, _) = moment(m, &spec, &rig, Some(&s), &fig, t); (p.things[i as usize].to.0, p.things[i as usize].grow, Vec3::from(f.things[i as usize].translation)) };
                            let (has, large, _) = see(take[0] + 0.001);
                            if large < 0.5 || match has { Spot::On(b, _) => on_them(b), Spot::At(_) => false, _ => true } { bad.push(format!("{name}: at {:.2} it is said to be taken, and is {has:?}, {large:.2} of its size", take[0])); }
                            let (_, _, lies) = see(out[0]);
                            if (lies.z - BELT[2]).abs() > 0.24 || !(0.78..1.30).contains(&lies.y) || lies.x.abs() > 2.31 { bad.push(format!("{name}: it goes on from {lies:.2}, and there is no belt")); }
                            let (_, left, _) = see(s.long - 0.02);
                            if left > 0.01 { bad.push(format!("{name}: it is still there at the end")); }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
    }
    /// Whatever is said there can be said, by whoever says it, in whatever temper they are; and there is enough of it that one does not hear the same twice in an evening.
    #[test]
    fn there_is_always_something_to_say() {
        for id in ["porter", "magpie"] {
            let m = by_id(id).expect("it is there");
            let spec = Spec { long: 6.0, house: 0, variant: 0 };
            let rig = m.bones(&spec);
            let mut asked = BTreeSet::new();
            for o in 0..m.options.len() { for n in 0..14 { for c in &(m.score)(&rig, &spec, &whoever(o, n).0).cues { if let What::Say(who, about) = c.what { asked.insert((format!("{who:?}"), about)); } } } }
            let l = lines(id);
            let dumb: Vec<_> = asked.iter().filter(|(who, about)| !l.iter().any(|l| format!("{:?}", l.who) == *who && l.about == *about && l.temper == Temper::Any)).collect();
            assert!(dumb.is_empty(), "{id}: nobody knows what to say: {dumb:?}");
            assert!(l.len() >= 100 && l.iter().map(|l| (l.about, l.text)).collect::<BTreeSet<_>>().len() == l.len(), "{id}: {} lines, or one of them twice", l.len());
            for t in [Temper::Pleads, Temper::Bargains, Temper::Fights, Temper::Talks, Temper::Warns, Temper::Proud, Temper::Numb, Temper::Exact, Temper::Fond, Temper::Sour, Temper::Soft, Temper::Keen] {
                assert!(l.iter().filter(|l| l.temper == t).count() >= 5, "{id} has hardly anything {t:?}");
            }
        }
    }
}
