//! What the handshake does, option by option, on the beat: beat 0 is when the table stands. `clasp.rs` is what it is made of.
//!
//! A hand is always spoken of by its wrist: where that is, which way the forearm runs up from it, and where the palm looks ([`turned`]). Whether it is still on somebody or lies there by itself is
//! all the same to whoever writes a step ([`Arm`]).

use super::clasp::{bar, hidden, held, joint, looks, needle, BELT, HUB, REST, UPRIGHT};
use super::cradle::{self, beats, kind_of, lies, round_an_arm, ware, Table, GRIP};
use super::cradle_asks::{asks, bides, bides_between, goes_wrong, Asked, Gap, Wrong};
use super::*;
use crate::body::{Build, Figure, Part, ELBOW, FINGERS, J, THUMB, WRIST};
use crate::kit::Id;
use crate::phrases::{made_at, stood};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Limb, Share, Voice, What};
use glam::{Affine3A, Quat};
use std::f32::consts::PI;

const DOWN: Vec3 = Vec3::NEG_Y;
const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// An arm it works on: theirs, or one that lies there.
#[derive(Clone, Copy)]
struct Arm {
    /// 0 a left one, 1 a right one
    side: usize,
    part: Part,
    limb: Limb,
    /// which thing it is, or is going to be
    n: u8,
    loose: bool,
    share: Share,
}
impl Arm {
    fn sign(&self) -> f32 { if self.side == 1 { 1.0 } else { -1.0 } }
    fn wrist(&self) -> J { [J::WristL, J::WristR][self.side] }
    fn elbow(&self) -> J { [J::ElbowL, J::ElbowR][self.side] }
    fn shoulder(&self) -> J { [J::ShoulderL, J::ShoulderR][self.side] }
}
/// A wrist that is there, with the forearm running up from it that way and the palm looking there: y up along the forearm, as a limb has it.
fn turned(side: usize, at: Vec3, up: Vec3, palm: Vec3) -> Affine3A {
    stood(at, up, if side == 1 { -palm } else { palm })
}
fn parts(x: Affine3A) -> (Vec3, Quat) {
    let (_, q, p) = x.to_scale_rotation_translation();
    (p, q)
}

struct Work<'a> {
    rig: &'a Rig,
    j: &'a Job,
    house: u8,
    q: Table,
    t0: f32,
    /// the hand at the street, the one at the fire, and the neck
    l: Hand,
    r: Hand,
    bow: Hand,
    /// where the neck hangs just now, and how far its head is on one side
    hangs: (Vec3, f32),
    needle: Id,
    /// theirs, in metres: upper arm, forearm; and how large they are to an ordinary one
    u: f32,
    f: f32,
    k: f32,
    kind: u8,
}

pub fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let own = ["sidearm", "stick", "roadster", "helve", "stitch", "nightwatch", "lantern", "latchkey"][(j.option as usize).min(7)];
    let kind = if j.kind == 0 { kind_of(own) } else { j.kind };
    let q = Table::of(rig, j);
    let b = Build::of(j.tall);
    let mut w = Work { rig, j, house: sp.house, q, t0: 0.0, l: s.hand(rig.arm("l")), r: s.hand(rig.arm("r")), bow: s.hand(rig.arm("bow")), hangs: (UPRIGHT.into(), 0.0), needle: rig.bone("needle"), u: b.long(J::ShoulderR, J::ElbowR), f: b.long(J::ElbowR, J::WristR), k: j.tall / 1.65, kind };
    w.all_mine(&mut s);
    w.t0 = q.comes(&mut s, rig, j);
    // (it looks who is coming; or it does not trouble to)
    if s.dice.chance(0.7) { let t = s.dice.range(2.6, 5.2); w.bowed(&mut s, t, 1.4, V(0.15, 3.05, 0.10), V(2.4, 2.0, -2.4), 0.8); }
    let end = match j.option {
        0 => w.grip(&mut s),
        1 => w.open(&mut s),
        2 => w.fold(&mut s),
        3 => w.blade(&mut s),
        4 => w.pinch(&mut s),
        5 => w.bolt(&mut s),
        6 => w.shelter(&mut s),
        7 => w.cuff(&mut s),
        _ => w.looks_on(&mut s),
    };
    w.leaves(&mut s, end);
    s.done()
}

impl Work<'_> {
    // ------------------------------------------------------------- small things

    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
    /// A place on the table, in the room.
    fn on(&self, p: Vec3) -> Vec3 { self.q.at + p }
    /// Which stop on its road this is.
    fn stop(&self) -> u8 {
        if self.q.stop > 0 { return self.q.stop; }
        match (self.j.option, ware(self.kind)) { (5, "burden" | "orderly") => 5, (7, "hound" | "orderly") => 5, (1 | 5, "doorward" | "nightwatch" | "journeyman" | "wireless") => 3, (2, _) => 2, (4 | 7, _) => 3, _ => 1 }
    }
    /// Everything that its habit moves is the score's as long as this lasts, and stands as it stands when nothing is going on.
    fn all_mine(&self, s: &mut Score) {
        let n = |x: &str| self.rig.bone(x);
        s.mine(self.needle);
        s.set(self.needle, Dof::RZ, needle(0.0) + 1.4);
        for b in ["wheel", "quill", "shoe", "snips.jaw", "cuff0.jaw", "cuff1.jaw", "hasp.leaf", "flame"] { s.mine(n(b)); }
        s.set(n("snips.jaw"), Dof::RX, 16.0);
        for b in ["cuff0.jaw", "cuff1.jaw"] { s.set(n(b), Dof::RY, 96.0); }
        s.set(n("hasp.leaf"), Dof::RX, -38.0);
        s.set(n("flame"), Dof::Size, GONE - 1.0);
        for b in hidden(self.rig) { s.mine(b); s.set(b, Dof::Size, GONE - 1.0); }
        for i in 0..2 { for j in 0..3 { for l in 0..2 { s.shown(n(&format!("cut{i}{j}.{l}")), 0.0, 0.0, false); } } }
        // (what its practising may have in hand is laid back)
        for b in ["wood.a", "wood.b", "pad"] { self.back(s, n(b), 0.0); }
    }
    /// A part is where it was made.
    fn back(&self, s: &mut Score, b: Id, t: f32) {
        let q = &self.rig.bones[b as usize];
        let (_, turn, at) = q.rest.to_scale_rotation_translation();
        s.rides(self.rig, b, t, 0.0, Spot::On(q.on, at), turn, Ease::Line, [0.0; 3]);
    }
    /// What has become part of the thing is drawn with it from now on, and stands ready again for the next one once the table has gone.
    fn given(&self, s: &mut Score, b: Id, t: f32) {
        s.shown(b, t, 0.04, false);
        self.back(s, b, t + 0.10);
        s.shown(b, self.b(0.0).max(t) + beats(5.4), 0.35, true);
    }
    /// The needle goes to so many kilos, and trembles there as long as somebody holds.
    fn kilos(&self, s: &mut Score, t: f32, long: f32, kg: f32) -> f32 {
        let hub = Spot::At(HUB.into());
        s.sound(t, "arm.mill.kilos", hub, 0.4, 0.8 + kg * 0.012);
        let e = s.go(self.needle, Dof::RZ, t, long, needle(kg), Ease::Out);
        let a = s.dice.range(1.2, 2.4);
        s.go(self.needle, Dof::RZ, e, 0.12, needle(kg - a), Ease::Soft);
        s.go(self.needle, Dof::RZ, e + 0.12, 0.16, needle(kg), Ease::Soft)
    }
    /// The neck is wanted there by then, to look at that; and until it is, it is about ([`Work::watches`]).
    fn bows(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, nod: f32) {
        self.watches(s, t - long, to);
        self.bowed(s, t, long, at, to, nod);
    }
    /// As long as nothing else is wanted of it the neck does as it pleases: it hangs over the hand they are at work on, comes before her face, goes up again and looks out into the hall, or along the row.
    fn watches(&mut self, s: &mut Score, until: f32, work: Vec3) {
        if self.bow.t <= 0.0 { return; }
        let mut last = 9;
        loop {
            let long = s.dice.range(0.7, 1.7);
            let t = self.bow.t + s.dice.range(0.9, 3.6) + long;
            if t > until - 0.6 { break; }
            let mut i = s.dice.weighted(&[3.0, 2.6, 1.5, 1.6, 0.9]);
            if i == last { i = (i + 1) % 5; }
            last = i;
            let (at, to, nod) = match i {
                0 => (V(0.17, 1.79, -0.15), work, 1.0),
                1 => (V(0.11, 1.88, -0.10), self.on(V(-0.62, 1.34, 0.0)), 1.0),
                2 => (V(0.30, 2.02, -0.17), V(s.dice.range(-1.2, 1.4), 1.55, -4.2), 0.8),
                3 => (V(0.21, 1.97, -0.06), self.on(V(0.46, 1.02, 0.0)), 1.0),
                _ => (V(0.17, 2.32, 0.03), V(s.dice.sign() * 3.4, 1.7, -1.6), 0.6),
            };
            self.bowed(s, t, long, at, to, nod);
        }
    }
    /// The neck goes there, or thereabouts, sooner or later, and whoever is on it looks at that: straight, or with their head on one side.
    fn bowed(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, nod: f32) {
        let d = &mut s.dice;
        let at = at + V(d.range(-0.10, 0.10), d.range(-0.06, 0.12), d.range(-0.13, 0.09));
        let (t, long) = (t + d.range(-0.25, 0.30), long * d.range(0.85, 1.25));
        let tilt = if d.chance(0.45) { d.sign() * d.range(9.0, 23.0) } else { d.range(-3.0, 3.0) };
        self.hangs = (at, tilt);
        self.bows_to(s, t, long, at, to, nod, tilt);
    }
    /// The same to the hair, with its head so far on one side, in degrees.
    #[allow(clippy::too_many_arguments)]
    fn bows_to(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, nod: f32, tilt: f32) {
        let (up, roll) = looks(at, to, nod);
        let up = Quat::from_axis_angle((to - at).normalize_or(DOWN), tilt.to_radians()) * up;
        self.bow.t = self.bow.t.max(t - long);
        let long = (t - self.bow.t).max(0.2);
        s.point(&self.bow, Way::Dir(up), long);
        s.roll(&self.bow, roll, long, Ease::Soft);
        { let mut h = self.bow; s.over(&mut h, Spot::At(at), long, Ease::Soft, [0.0, 0.05, 0.0]); self.bow = h; }
    }
    /// It comes down to her, and looks her in the face; and nods once what has been asked for has been done.
    fn asks_her(&mut self, s: &mut Score, from: f32, by: f32, about: [&'static str; 3]) -> Asked {
        let face = self.on(V(-0.50, 1.36, 0.0));
        let here = V(0.30, 1.86, -0.12);
        self.bows(s, self.b(from) - 0.2, beats(2.4), here, face, 0.9);
        let t0 = self.t0;
        let temper = self.q.temper;
        let a = asks(s, self.rig, &self.q, self.j, self.house, temper, t0, from, by, about);
        // (it comes nearer every time it has to say it again)
        let (here, tilt) = self.hangs;
        for i in 1..a.times { let t = self.b(from + ((by - from) / 3.0).clamp(2.0, 4.0) * i as f32); self.bows_to(s, t, 0.9, here + V(-0.09, -0.07, -0.07) * i as f32, face, 1.0, tilt * (1.0 + 0.4 * i as f32)); }
        self.bows_to(s, a.t + 1.5, 0.5, here + V(-0.04, -0.09, -0.04), face, 1.2, 0.0);
        self.bows_to(s, a.t + 2.3, 0.7, here + V(0.05, 0.10, 0.10), self.on(V(-0.10, 0.95, 0.0)), 1.0, 0.0);
        a
    }
    /// What may go wrong at the table in between, in whichever of these times.
    fn wrong(&self, s: &mut Score, gaps: &[Gap], most: usize) -> Vec<Wrong> {
        goes_wrong(s, self.rig, &self.q, self.j, self.q.temper, gaps, most)
    }
    /// How far somebody's elbow is bent whose wrist is there.
    fn elbow_at(&self, side: usize, wrist: Vec3) -> f32 {
        let (deg, _) = self.q.leans(side, wrist);
        let (sn, c) = deg.to_radians().sin_cos();
        let x = if side == 0 { 0.206 * self.k } else { -0.206 * self.k };
        let root = self.q.sits.seat + V(-sn * 0.381 * self.k, c * 0.381 * self.k, x);
        let d = root.distance(wrist).clamp((self.u - self.f).abs() + 0.01, self.u + self.f - 0.002);
        180.0 - ((self.u * self.u + self.f * self.f - d * d) / (2.0 * self.u * self.f)).clamp(-1.0, 1.0).acos().to_degrees()
    }
    /// Where the shoulder and the elbow of an arm of theirs are, measured as the table is, while the wrist is there.
    fn joints_at(&self, side: usize, wrist: Vec3) -> [Vec3; 2] {
        let (deg, _) = self.q.leans(side, wrist);
        let (sn, c) = deg.to_radians().sin_cos();
        let z = if side == 0 { 1.0 } else { -1.0 };
        let root = self.q.sits.seat + V(-sn * 0.381 * self.k, c * 0.381 * self.k, z * 0.206 * self.k);
        let (e, _) = crate::body::two(root, wrist, self.u, self.f, self.q.elbow_goes(side, deg));
        [root, e]
    }
    /// Where a piece of an arm of theirs is parted from them, as the table is measured, while the wrist is there; and which way it goes on from there.
    fn seam(&self, a: &Arm, wrist: Vec3) -> (Vec3, Vec3) {
        let [sh, el] = self.joints_at(a.side, wrist);
        match a.share { Share::All | Share::Upper => (sh, (el - sh).normalize_or(DOWN)), Share::Lower => (el, (wrist - el).normalize_or(DOWN)), _ => { let d = (el - wrist).normalize_or(Vec3::X); (wrist + d * 0.115 * self.k, -d) } }
    }
    /// How far from the wrist the joint is that such a piece begins at.
    fn from_wrist(&self, share: Share) -> f32 {
        match share { Share::Lower => self.f, Share::All | Share::Upper => self.u + self.f, _ => 0.0 }
    }
    /// Where the wrist of such a piece is, seen from the joint at which the piece begins, bent as it is told to be at that second: y runs up along the forearm.
    fn wrist_in(&self, s: &Score, a: &Arm, t: f32) -> Affine3A {
        let mut bend = s.bent(a.limb, t);
        bend[WRIST] = Some(0.0);
        let b = Figure::new(self.j.tall).arm_bent(a.side == 1, &bend);
        let [sh, el, wr] = [[J::ShoulderL, J::ElbowL, J::WristL], [J::ShoulderR, J::ElbowR, J::WristR]][a.side];
        let first = match a.share { Share::Lower => el, Share::Hand => wr, _ => sh };
        b.at(first).inverse() * b.at(wr)
    }
    /// Which of their arms is meant: 1 the right one, 0 the left one.
    fn meant(&self) -> Vec<usize> {
        let both = lies(self.kind).hands == 2 || self.j.many & cradle::with::BOTH != 0;
        if both { return vec![1, 0]; }
        if self.q.arms[0] && (!self.q.arms[1] || self.j.many & cradle::with::LEFT != 0) { vec![0] } else { vec![1] }
    }
    /// The arms this is about: `wanted` of those that sit there; and if there is none it comes off the belt, and is laid on the cloth before anything else ([`Work::off_the_belt`]).
    fn arms(&mut self, s: &mut Score, wanted: &[usize], share: Share, wrist_deg: f32) -> Vec<Arm> {
        let there: Vec<usize> = wanted.iter().copied().filter(|i| self.q.arms[*i]).collect();
        let loose = there.is_empty();
        let sides = if loose { wanted.to_vec() } else { there };
        sides.into_iter().map(|side| {
            let part = [Part::ArmL, Part::ArmR][side];
            if loose {
                let rest = turned(side, Vec3::from(BELT) + V(0.0, 0.0, 0.5), Vec3::Z, Vec3::Y) * Affine3A::from_translation(Vec3::Y * self.from_wrist(share));
                let (p, turn) = parts(rest);
                let n = s.limb(part, Spot::At(p), turn);
                s.share(n, share);
                s.bends(Limb::Thing(n), ELBOW, 0.0, 0.0, Some(0.0), Ease::Line);
                return Arm { side, part, limb: Limb::Thing(n), n, loose, share };
            }
            let a = Arm { side, part, limb: Limb::On(0, side), n: s.things() as u8, loose, share };
            let (at, turn) = self.as_it_is_on(&a, wrist_deg);
            let n = s.thing(at, turn);
            s.share(n, share);
            a
        }).collect()
    }
    /// Where a piece of their arm begins while it is still on them, with their wrist bent so far when it comes off.
    fn as_it_is_on(&self, a: &Arm, wrist_deg: f32) -> (Spot, Quat) {
        if a.share == Share::All { return (Spot::limb(a.shoulder(), [0.0; 3]), Quat::IDENTITY); }
        let q = Quat::from_rotation_z((a.sign() * wrist_deg).to_radians());
        (Spot::Limb(a.wrist(), q * (Vec3::Y * self.from_wrist(a.share))), q)
    }
    /// Something at their wrist, `o` from it as an unbent arm has it (y up along the forearm, the palm at -x of a right one): while it is on them and bent so far, or once it is a thing.
    fn at_wrist(&self, a: &Arm, on: Option<f32>, o: Vec3, turn: Quat) -> (Spot, Quat) {
        match on {
            Some(deg) if !a.loose => { let q = Quat::from_rotation_z((a.sign() * deg).to_radians()); (Spot::Limb(a.wrist(), q * o), q * turn) }
            _ => (Spot::Thing(a.n, o - Vec3::Y * self.from_wrist(a.share)), turn),
        }
    }
    /// The wrist goes there, and lies like that ([`turned`]), whoever's it is. (On somebody the forearm runs as it must.) Says when it is there.
    #[allow(clippy::too_many_arguments)]
    fn goes_to(&self, s: &mut Score, a: &Arm, t: f32, long: f32, at: Vec3, up: Vec3, palm: Vec3, e: Ease, arc: [f32; 3]) -> f32 {
        if a.loose { return self.lay(s, a, t, long, turned(a.side, at, up, palm), e, arc); }
        s.palm(0, a.side, t, long, Some(palm));
        self.q.reaches(s, a.side, t, long, at, e)
    }
    /// The thing it has become is laid there, by its wrist.
    #[allow(clippy::too_many_arguments)]
    fn lay(&self, s: &mut Score, a: &Arm, t: f32, long: f32, wrist: Affine3A, e: Ease, arc: [f32; 3]) -> f32 {
        let (p, turn) = parts(wrist * Affine3A::from_translation(Vec3::Y * self.from_wrist(a.share)));
        s.lay(a.n, t, long, Spot::On(self.q.root, p), turn, e, arc)
    }
    /// How what it is made into lies on the cloth ([`cradle::lies`]), by its wrist; the second hand of two beside the first.
    fn rests_at(&self, a: &Arm) -> Affine3A {
        let l = lies(self.kind);
        let x = Affine3A::from_rotation_translation(l.turn, Vec3::from(l.at));
        let x = if a.side == 0 && l.hands == 2 { Affine3A::from_translation(V(0.0, 0.0, -2.0 * l.at[2])) * x } else { x };
        // (two of a kind that are two things lie side by side)
        let x = if l.hands == 1 && self.j.many & cradle::with::BOTH != 0 { Affine3A::from_translation(V(0.0, 0.0, if a.side == 1 { -0.11 } else { 0.11 })) * x } else { x };
        x * Affine3A::from_translation(Vec3::NEG_Y * self.from_wrist(l.share))
    }
    /// Those that come off the belt: the flap goes up, a hand of the machine has them, and lays them on the cloth, palms up. Two come together, in one grip, and its fingers push them apart as they open.
    fn off_the_belt(&mut self, s: &mut Score, v: &[Arm]) {
        let v: Vec<Arm> = v.iter().filter(|a| a.loose).copied().collect();
        let Some(first) = v.first().copied() else { return };
        let two = v.len() > 1;
        let t = beats(2.0);
        let flap = self.id("flap.in");
        s.go(flap, Dof::RX, t - 0.5, 0.4, -70.0, Ease::Soft);
        s.go(flap, Dof::RX, t + 1.0, 0.4, 0.0, Ease::Drop);
        s.sound(t + 1.4, "arm.mill.flapdown", Spot::At(BELT.into()), 0.4, 1.0);
        // (so far each of two is from the middle of them, while one hand has both)
        let beside = |a: &Arm| if two { 0.043 * -a.sign() } else { 0.0 };
        // (not before the table stands there)
        let down = (t + 1.5).max(self.t0 + 0.1);
        for a in &v {
            let lies = self.on_cloth(a);
            let z = lies.translation.z;
            let near = Affine3A::from_translation(V(0.0, 0.0, if two { beside(a) - z } else { 0.0 })) * lies;
            self.lay(s, a, t - 0.7, 0.6, turned(a.side, Vec3::from(BELT) - self.q.at - V(beside(a), 0.10, 0.06), Vec3::Z, Vec3::Y), Ease::Soft, [0.0; 3]);
            self.lay(s, a, t + 0.3, down - t - 0.3, Affine3A::from_translation(Vec3::Y * 0.10) * near, Ease::Soft, [0.1, 0.35, 0.0]);
            self.lay(s, a, down, 0.3, near, Ease::Oil, [0.0; 3]);
            if two { self.lay(s, a, down + 0.36, 0.22, lies, Ease::Out, [0.0; 3]); }
        }
        let across = parts(self.on_cloth(&first)).1.inverse() * Vec3::Z * -beside(&first);
        let hold = Spot::Thing(first.n, Vec3::NEG_Y * (self.from_wrist(first.share) * 0.55 + 0.02) + across);
        s.point(&self.l, Way::Dir(V(0.35, -0.75, 0.55).normalize()), 0.8);
        s.open(&self.l, 0.9, 0.3, Ease::Out);
        { let mut h = self.l; s.by(&mut h, t, 1.4, hold, Ease::Soft, [0.0, 0.1, 0.0]); s.open(&h, if two { 0.34 } else { 0.2 }, 0.2, Ease::Hit); self.l = h; }
        s.sound(t + 0.1, "arm.mill.clamp", hold, 0.4, 1.1);
        s.point(&self.l, Way::Dir(V(0.0, -0.90, -0.42).normalize()), down - t - 0.3);
        { let mut h = self.l; s.by(&mut h, down + 0.3, down - t, hold, Ease::Line, [0.0; 3]); self.l = h; }
        for (i, _) in v.iter().enumerate() { s.sound(down + 0.3 + 0.12 * i as f32, "arm.mill.felt", self.q.on([-0.1, 0.8, 0.0]), 0.5, 0.9 - 0.06 * i as f32); }
        s.open(&self.l, 0.9, 0.2, Ease::Out);
        { let mut h = self.l; s.wait(&mut h, 0.2); self.l = h; }
        { let mut h = self.l; s.by(&mut h, down + 0.9, 0.4, Spot::At(self.on(V(-0.2, 1.35, 0.35))), Ease::Out, [0.0; 3]); self.l = h; }
    }
    /// Where one lies on the cloth before anything is done with it.
    fn on_cloth(&self, a: &Arm) -> Affine3A {
        let z = if a.side == 1 { -0.10 } else { 0.10 };
        turned(a.side, V(-0.04, 0.787 + 0.035 * self.k, z), Vec3::X, Vec3::Y)
    }
    /// The one at the fire takes the arm and does it with it: for whoever will not, and for whoever is not there to be asked. `at`, `up`: where the wrist goes, and how the forearm runs up from it there.
    #[allow(clippy::too_many_arguments)]
    fn helps(&mut self, s: &mut Score, a: &Arm, t: f32, long: f32, at: Vec3, up: Vec3) {
        let mut h = self.r;
        self.leads(s, &mut h, a, t, long, at, up);
        self.r = h;
    }
    /// The same with whichever hand is free.
    #[allow(clippy::too_many_arguments)]
    fn leads(&self, s: &mut Score, h: &mut Hand, a: &Arm, t: f32, long: f32, at: Vec3, up: Vec3) {
        let far = 0.10 * self.k;
        let hold = if a.loose { Spot::Thing(a.n, Vec3::NEG_Y * (self.from_wrist(a.share) - far)) } else { Spot::limb(a.wrist(), [0.0, far, 0.0]) };
        // (it takes it as it lies there, and turns with it)
        let lies = if a.loose { parts(self.on_cloth(a)).0 } else { self.q.sits.wrists[a.side] };
        let runs = if a.loose { Vec3::X } else { (self.joints_at(a.side, lies)[1] - lies).normalize_or(Vec3::X) };
        let way = V(if h.arm == self.l.arm { 0.25 } else { -0.25 }, -0.88, -0.40);
        s.open(h, 1.0, 0.3, Ease::Out);
        round_an_arm(s, self.rig, h, 0.6, self.on(lies + runs * far), way, runs);
        s.by(h, t - 0.25, 1.2, hold, Ease::Stalk, [0.1, 0.2, 0.1]);
        s.open(h, GRIP, 0.16, Ease::Hit);
        s.sound(t - 0.1, "arm.mill.grasp", hold, 0.7, 0.9);
        round_an_arm(s, self.rig, &Hand { arm: h.arm, t: h.t.max(t) }, long * 0.8, self.on(at + up * far), way, up);
        s.by(h, t + long, long, hold, Ease::Line, [0.0; 3]);
        if !a.loose && self.q.she && self.j.awake { s.cue(t, What::Hurt(0.3)); s.fight(0, t - 0.4, 0.3, 0.9); s.fight(0, t + long + 0.5, 1.0, 0.35); }
    }
    /// The same with both arms at once: one hand comes down over the two of them, and gathers them in. `at`: where the two wrists go; their forearms run up from there along the table.
    fn gathers(&mut self, s: &mut Score, v: &[Arm], t: f32, long: f32, at: &[Vec3]) {
        let (Some(a), Some(p)) = (v.first(), at.first()) else { return };
        if v.len() < 2 || at.len() < 2 { return self.helps(s, a, t, long, *p, Vec3::X); }
        let far = Vec3::X * 0.10 * self.k + Vec3::Y * 0.02;
        let mid = |a: Vec3, b: Vec3| Spot::At(self.on((a + b) * 0.5 + far));
        let lie: Vec<Vec3> = v.iter().map(|a| if a.loose { parts(self.on_cloth(a)).0 } else { self.q.sits.wrists[a.side] }).collect();
        let (from, to) = (mid(lie[0], lie[1]), mid(at[0], at[1]));
        s.open(&self.r, 1.0, 0.3, Ease::Out);
        round_an_arm(s, self.rig, &self.r, 0.6, self.on(at[0] + far), V(-0.20, -0.90, -0.38), Vec3::X);
        { let mut h = self.r; s.by(&mut h, t - 0.25, 1.2, from, Ease::Stalk, [0.1, 0.2, 0.1]); self.r = h; }
        s.open(&self.r, 0.42, long * 0.6, Ease::Soft);
        s.sound(t - 0.1, "arm.mill.grasp", from, 0.7, 0.8);
        { let mut h = self.r; s.by(&mut h, t + long, long, to, Ease::Soft, [0.0, 0.05, 0.0]); self.r = h; }
        if !a.loose && self.q.she && self.j.awake { s.cue(t, What::Hurt(0.3)); s.fight(0, t - 0.4, 0.3, 0.9); s.fight(0, t + long + 0.5, 1.0, 0.35); }
    }

    /// Whatever is a part of this and has gone somewhere comes back, both hands go home, the neck rises; and then the table is let go. Nothing of it is over the table any more when its ribs rise.
    fn leaves(&mut self, s: &mut Score, t: f32) {
        for h in [&mut self.l, &mut self.r] { h.t = h.t.max(t - 0.4); s.home(h, 1.3); s.open(h, 0.62, 0.8, Ease::Soft); }
        s.go(self.needle, Dof::RZ, t + 0.4, 0.9, needle(0.0) + 1.4, Ease::Soft);
        self.watches(s, t, self.on(V(-0.15, 0.85, 0.0)));
        let (up, _) = looks(UPRIGHT.into(), V(0.0, 1.2, -3.0), 0.1);
        self.bow.t = self.bow.t.max(t);
        s.point(&self.bow, Way::Dir(up), 1.8);
        s.roll(&self.bow, 0.0, 1.8, Ease::Soft);
        { let mut h = self.bow; s.to(&mut h, Spot::At(UPRIGHT.into()), 1.8, Ease::Soft); self.bow = h; }
        s.say(t + 0.5, Voice::Head, "next");
        if s.dice.chance(0.5) { s.say(t + 1.6, Voice::Staff, if s.dice.clone().chance(0.7) { "away with it" } else { "one of them" }); }
        self.q.goes(s, self.rig, t + beats(1.4));
    }

    // ------------------------------------------------------------- five pins

    /// The hand at the fire has the pad, and it hangs over a place (`at`: where its face is going to be when it strikes) from `from` on, a finger lower at every beat; and at `t` it falls.
    /// `with`: a cuff that hangs under it. What the pins go into holds them from then on.
    fn strikes(&mut self, s: &mut Score, from: f32, t: f32, at: Affine3A, with: Option<usize>, a: &Arm, on: Option<f32>) {
        let (rig, pad) = (self.rig, self.id("pad"));
        let grip = bar(0.135);
        let take = from - beats(if with.is_some() { 3.4 } else { 1.8 });
        { let mut h = self.r; s.fetches(rig, &mut h, pad, grip, made_at(rig, pad), take, 1.3, "arm.mill.take"); self.r = h; }
        if let Some(i) = with {
            // it is set down on the cuff, and has it
            let c = self.id(&format!("cuff{i}"));
            let rest = Vec3::from(made_at(rig, c).translation);
            let over = stood(rest + V(0.0, 0.106, 0.0), Vec3::Y, Vec3::X);
            { let mut h = self.r; s.carries(rig, &mut h, grip, over, take + beats(1.3), 1.0, Ease::Soft, [0.0, 0.12, 0.0]); self.r = h; }
            s.sound(take + beats(1.3), "arm.mill.clip", Spot::At(rest), 0.4, 1.1);
            s.rides(rig, c, take + beats(1.3), 0.10, Spot::On(pad, V(0.0, -0.052, 0.0)), Quat::from_rotation_z(-PI * 0.5), Ease::Soft, [0.0; 3]);
        }
        let up = at.transform_vector3(Vec3::Y);
        let far = |d: f32| Affine3A::from_translation(up * d) * at;
        { let mut h = self.r; s.carries(rig, &mut h, grip, far(0.44), from, 1.6, Ease::Soft, [0.1, 0.15, 0.1]); self.r = h; }
        s.cue(from, What::Dread(0.3));
        // ---- lower, at every beat
        let n = ((t - from) / beats(1.0)).round().max(1.0) as i32;
        for i in 1..n { let e = *s.dice.pick(&[Ease::Notch(2), Ease::Snap, Ease::Hit]); { let mut h = self.r; s.carries(rig, &mut h, grip, far(0.44 - 0.24 * i as f32 / n as f32), t - beats((n - i) as f32), 0.35, e, [0.0; 3]); self.r = h; } s.cue(t - beats((n - i) as f32), What::Dread(0.08)); }
        // ---- and up once more, before it falls
        { let mut h = self.r; s.carries(rig, &mut h, grip, far(0.38), t - 0.16, 0.45, Ease::Out, [0.0; 3]); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, grip, at, t, 0.13, Ease::In, [0.0; 3]); self.r = h; }
        self.struck(s, t, at, a, on);
        if let Some(i) = with { self.cuffed(s, i, t, a, on, 0.0, -PI * 0.5); }
        // ---- it stays there as long as it takes to be sure; and back with it
        { let mut h = self.r; s.wait(&mut h, 0.55); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, grip, far(0.40), t + 1.25, 0.6, Ease::Soft, [0.0; 3]); self.r = h; }
        { let mut h = self.r; s.puts_back(rig, &mut h, pad, grip, made_at(rig, pad), t + beats(2.3), 1.3, "arm.mill.set"); self.r = h; }
    }
    /// The blow itself: the pins are in, all five.
    fn struck(&self, s: &mut Score, t: f32, at: Affine3A, a: &Arm, on: Option<f32>) {
        let (p, _) = parts(at);
        let here = self.q.on((p - self.q.at).into());
        s.sound(t, "arm.mill.pinned", here, 1.0, 1.0);
        s.cue(t, What::Jolt(0.16));
        s.cue(t, What::Hurt(0.7));
        s.fx(t, 0.16, Fx::Shards, here, [0.0, 1.0, 0.0], 0.5);
        s.fx(t + 0.02, 0.25, Fx::Crackle, here, [0.0, 1.0, 0.0], 0.7);
        for i in 0..5 { let b = self.id(&format!("pin{i}")); self.stays(s, b, t, at * Affine3A::from_translation(V(0.0, 0.004, -0.036 + 0.018 * i as f32)), a, on); }
        if s.dice.chance(0.6) { s.say(t + 2.4, Voice::Watcher, "saw that"); }
        if !a.loose && self.q.she && self.j.awake {
            s.say(t + 0.25, Voice::Victim, "pinned");
            for e in 0..2 { s.lid(0, e, t, 0.05, Some(0.0)); s.lid(0, e, t + 0.35 + 0.08 * e as f32, 0.2, Some(1.2)); s.lid(0, e, t + 3.0, 0.5, None); }
            s.fight(0, t, 0.05, 0.9);
            s.fight(0, t + 1.2, 1.5, 0.2 + 0.3 * self.j.fight);
        }
    }
    /// A part that is in such a place in the room just now stays at their wrist from then on, exactly so.
    fn stays(&self, s: &mut Score, b: Id, t: f32, at: Affine3A, a: &Arm, on: Option<f32>) {
        let w = self.wrist_now(s, a, t);
        let (o, turn) = parts(w.inverse() * at);
        let (spot, q) = self.at_wrist(a, on, o, turn);
        s.rides(self.rig, b, t, 0.02, spot, q, Ease::Line, [0.0; 3]);
    }
    /// Where their wrist was told to be last, unbent, in the room; the forearm as it runs then.
    fn wrist_now(&self, s: &Score, a: &Arm, _t: f32) -> Affine3A {
        let _ = s;
        let w = WHERE.with(|w| w.get()[a.side]);
        Affine3A::from_translation(self.q.at) * w
    }
    /// It is written down where a wrist is, for whatever is fastened to it.
    fn wrist_is(&self, a: &Arm, at: Vec3, up: Vec3, palm: Vec3) {
        WHERE.with(|w| { let mut v = w.get(); v[a.side] = turned(a.side, at, up, palm); w.set(v); });
    }
    /// A brass cuff shuts about their wrist, so far up from it. `round`: how it is turned about the arm: its hinge is where one sees it from above.
    fn cuffed(&self, s: &mut Score, i: usize, t: f32, a: &Arm, on: Option<f32>, high: f32, round: f32) {
        let (c, jaw) = (self.id(&format!("cuff{i}")), self.id(&format!("cuff{i}.jaw")));
        let (spot, q) = self.at_wrist(a, on, V(0.0, high + 0.012 * self.k, 0.0), Quat::from_rotation_y(round));
        s.rides(self.rig, c, t, 0.03, spot, q, Ease::Line, [0.0; 3]);
        s.go(jaw, Dof::RY, t + 0.05, 0.16, 0.0, Ease::Hit);
        s.sound(t + 0.20, "arm.mill.cuff", spot, 0.7, 1.05);
    }

    // ------------------------------------------------------------- parting

    /// It is drawn away from where it was on: an end of steel on either side, and between them the leads. `gap`: where on them it was, and which way what is left of them lies from there.
    fn drawn(&self, s: &mut Score, i: usize, t: f32, a: &Arm, from: (Spot, Quat)) {
        let (ea, eb) = (self.id(&format!("end.a{i}")), self.id(&format!("end.b{i}")));
        s.rides(self.rig, ea, 0.0, 0.0, from.0, from.1, Ease::Line, [0.0; 3]);
        s.rides(self.rig, eb, 0.0, 0.0, Spot::Thing(a.n, Vec3::Y * if a.share == Share::Hand { 0.115 * self.k } else { 0.0 }), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        for b in [ea, eb] { s.shown(b, t, 0.08, true); }
        for j in 0..3 { for l in 0..2 { s.shown(self.id(&format!("cut{i}{j}.{l}")), t + 0.03, 0.10, true); } }
    }
    /// One strand of them is bitten through at that second: the hand at the fire has the jaw in it, and is there. `at`: where, as she has it before her.
    fn bites(&mut self, s: &mut Score, t: f32, long: f32, i: usize, j: usize, at: Spot) {
        let jaw = self.id("snips.jaw");
        let o = [s.dice.range(-0.012, 0.012), 0.062, s.dice.range(-0.010, 0.010)];
        s.go(jaw, Dof::RX, t - 0.40, 0.25, 30.0, Ease::Soft);
        { let mut h = self.r; s.by(&mut h, t - 0.08, (long - 0.08).max(0.2), self.over_jaw(at, o.into()), Ease::Stalk, [0.0; 3]); self.r = h; }
        s.go(jaw, Dof::RX, t - 0.07, 0.07, -5.0, Ease::Hit);
        s.go(jaw, Dof::RX, t + 0.22, 0.3, 18.0, Ease::Soft);
        s.sound(t, "arm.mill.snip", at, 0.8, 0.9 + 0.05 * j as f32);
        s.cue(t, What::Hurt(0.35));
        s.fx(t, 0.14, Fx::Crackle, at, [0.0, 1.0, 0.0], 0.8);
        s.fx(t, 0.5, Fx::Oil, at, [0.0, -1.0, 0.0], 0.3);
        for l in 0..2 { s.shown(self.id(&format!("cut{i}{j}.{l}")), t, 0.10, false); }
        s.shake(&self.r, 0.18, 0.006, 22.0);
        { let mut h = self.r; s.by(&mut h, t + 0.24, 0.2, self.over_jaw(at, V(0.0, 0.13, 0.03)), Ease::Out, [0.0; 3]); self.r = h; }
    }
    /// Where the hand is while the teeth of the jaw it holds are `o` over a place. (It holds it from above.)
    fn over_jaw(&self, at: Spot, o: Vec3) -> Spot {
        // (a spot on somebody goes by their directions: so it is measured from the table)
        match at { Spot::On(b, p) => Spot::On(b, p + o + Vec3::Y * 0.085), at => at.off((o + Vec3::Y * 0.085).into()) }
    }
    fn takes_snips(&mut self, s: &mut Score, t: f32) {
        let b = self.id("snips");
        { let mut h = self.r; s.fetches(self.rig, &mut h, b, bar(0.085), made_at(self.rig, b), t, 1.2, "arm.mill.take"); self.r = h; }
    }
    fn snips_back(&mut self, s: &mut Score, t: f32) {
        let b = self.id("snips");
        { let mut h = self.r; s.puts_back(self.rig, &mut h, b, bar(0.085), made_at(self.rig, b), t, 1.2, "arm.mill.set"); self.r = h; }
        s.go(self.id("snips.jaw"), Dof::RX, t - 0.3, 0.3, 16.0, Ease::Soft);
    }
    /// What is wrong with the leads makes a hand twitch that is shut for good: a degree or two, and back.
    fn twitches(&self, s: &mut Score, a: &Arm, t: f32, deg: f32) {
        let d = s.dice.range(3.0, 7.0);
        s.bends(a.limb, FINGERS, t, 0.05, Some(deg - d), Ease::Out);
        s.bends(a.limb, FINGERS, t + 0.06, 0.16, Some(deg), Ease::Soft);
    }
    /// It is fastened, and is a thing: what the game has made of it is there from this second on.
    fn made(&self, s: &mut Score, t: f32, fits: &[u8]) {
        for (i, n) in fits.iter().enumerate() { s.deed(t + 0.01 * i as f32, Deed::Fit(*n)); }
        s.deed(t + 0.03, Deed::Serve(self.stop()));
    }

    // ------------------------------------------------------------- the options

    /// *Shake hands.* For a sidearm: her hand is the grip, and one holds the hand that holds it.
    fn grip(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        const BENT: f32 = 78.0;
        let side = if self.q.arms[0] && (!self.q.arms[1] || self.j.many & cradle::with::LEFT != 0) { 0 } else { 1 };
        let a = self.arms(s, &[side], Share::Lower, BENT)[0];
        s.work = Some(a.n);
        // (what is left of it stays on her until the jaw has it)
        let over = if a.loose { None } else { let n = s.thing(Spot::limb(a.shoulder(), [0.0; 3]), Quat::IDENTITY); s.rest_of(n, a.n); Some(n) };
        self.off_the_belt(s, &[a]);
        let (x, k, sg) = (Vec3::X, self.k, a.sign());
        let palm = Vec3::Z * sg;
        // ---- a wooden hand is held out to her, as large as the one that signed
        let wood = self.id(if side == 1 { "wood.a" } else { "wood.b" });
        let size = if self.j.much > 0.02 { (self.j.much / 0.17).clamp(0.75, 1.35) } else { 1.0 };
        s.go(wood, Dof::Size, beats(0.6), 0.02, size - 1.0, Ease::Line);
        let by_shank = held([0.0, 0.105, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
        let wr = V(HUB[0], 1.050, -0.06 * sg);
        let out = |d: f32| Affine3A::from_translation(self.q.at) * stood(wr + V(-0.150 * k - d, 0.0, 0.040 * k * sg), Vec3::NEG_X, palm);
        let first = if a.loose { self.b(1.6) } else { beats(5.6) };
        let from = made_at(rig, wood);
        // (the second hangs at the other side, and is fetched by the other hand)
        if side == 1 {
            { let mut h = self.l; s.fetches(rig, &mut h, wood, by_shank, from, first, 1.4, "arm.mill.unhook"); self.l = h; }
            { let mut h = self.l; s.carries(rig, &mut h, by_shank, out(0.30), self.b(4.2), 1.9, Ease::Soft, [0.0, 0.25, -0.1]); self.l = h; }
        } else {
            { let mut h = self.r; s.fetches(rig, &mut h, wood, by_shank, from, first - 0.6, 1.4, "arm.mill.unhook"); self.r = h; }
            { let mut h = self.r; s.carries(rig, &mut h, by_shank, Affine3A::from_translation(V(0.30, 0.75, 0.55)) * out(0.30), first + 1.2, 1.4, Ease::Soft, [0.0, 0.2, 0.0]); self.r = h; }
            // (they pass it on between them, over the table)
            let t = first + 1.5;
            let (tip, way, roll) = crate::phrases::tool_for(rig, self.l.arm, by_shank, Affine3A::from_translation(V(0.30, 0.75, 0.55)) * out(0.30));
            s.point(&self.l, Way::Dir(way), 1.0); s.roll(&self.l, roll, 1.0, Ease::Soft); s.open(&self.l, 0.9, 0.3, Ease::Out);
            { let mut h = self.l; s.by(&mut h, t, 1.2, Spot::At(tip), Ease::Soft, [0.0; 3]); self.l = h; }
            s.holds(rig, self.l.arm, wood, by_shank, t); s.open(&self.l, 0.1, 0.15, Ease::Hit); s.open(&self.r, 1.0, 0.2, Ease::Out);
            { let mut h = self.r; s.home(&mut h, 1.2); self.r = h; }
            { let mut h = self.l; s.carries(rig, &mut h, by_shank, out(0.30), self.b(4.2), 1.6, Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
        }
        { let mut h = self.l; s.carries(rig, &mut h, by_shank, out(0.0), self.b(6.0) - 0.15, 0.9, Ease::Soft, [0.0; 3]); self.l = h; }
        let t1 = beats(6.4);
        bides(s, &self.q, self.j, self.q.temper, t1, self.b(5.6), Spot::On(wood, Vec3::ZERO), Spot::On(rig.arms[self.l.arm].tool, Vec3::ZERO), [true, true]);
        let ask = self.asks_her(s, 6.0, 17.5, ["shake hands", "shake hands, again", "shake hands, last"]);
        s.sees(0, ask.t - 0.3, Some(Spot::On(wood, V(0.0, -0.06, 0.0))));
        // ---- she takes it
        let there = ask.t + if ask.helped || ask.nobody { 1.9 } else { 1.25 };
        if ask.helped || ask.nobody { self.helps(s, &a, ask.t, there - ask.t, wr, x); }
        s.bends(a.limb, FINGERS, ask.t, 0.5, Some(5.0), Ease::Soft);
        s.bends(a.limb, THUMB, ask.t, 0.5, Some(0.0), Ease::Soft);
        s.bends(a.limb, WRIST, ask.t, 0.5, Some(0.0), Ease::Soft);
        self.goes_to(s, &a, ask.t, there - ask.t, wr, x, palm, Ease::Soft, [0.0, 0.10, 0.0]);
        self.wrist_is(&a, wr, x, palm);
        let on = Some(0.0);
        s.shuts(a.limb, there, 0.40, 50.0, 30.0, Ease::Soft);
        s.sound(there + 0.2, "arm.mill.grasp", self.q.on(wr.into()), 0.35, 1.3);
        // (from now on it is in her hand; and the machine goes along with that)
        let in_hers = |s: &mut Score, w: &Work, t: f32, deg: f32| {
            let o = V(-0.040 * k * sg, -0.150 * k, 0.0);
            let flex = Quat::from_rotation_z((-sg * deg).to_radians());
            if a.loose { s.rides(rig, wood, t, 0.10, Spot::Thing(a.n, flex * o - Vec3::Y * w.f), flex * Quat::from_rotation_z(PI), Ease::Soft, [0.0; 3]); } else { s.rides(rig, wood, t, 0.10, Spot::Limb(a.wrist(), o), Quat::from_rotation_z(PI), Ease::Soft, [0.0; 3]); }
        };
        in_hers(s, self, there + 0.15, 0.0);
        let shank = |deg: f32| { let o = V(-0.040 * k * sg, -0.150 * k - 0.105, 0.0); if a.loose { Spot::Thing(a.n, Quat::from_rotation_z((-sg * deg).to_radians()) * o - Vec3::Y * self.f) } else { Spot::Limb(a.wrist(), o) } };
        { let mut h = self.l; s.by(&mut h, there + 0.3, 0.12, shank(0.0), Ease::Soft, [0.0; 3]); self.l = h; }
        if ask.helped || ask.nobody { s.open(&self.r, 1.0, 0.25, Ease::Out); { let mut h = self.r; s.by(&mut h, there + 1.0, 0.6, Spot::At(self.on(V(0.55, 1.65, 0.45))), Ease::Out, [0.0; 3]); self.r = h; } }
        self.kilos(s, there + 0.25, 0.4, 9.0);
        s.say(there + 0.7, Voice::Head, "pleased");
        if ask.times > 0 && !ask.nobody { s.say(there + 1.6, Voice::Victim, "holds"); }
        // ---- up and down with it, as one does: three times, on the beat
        let mut n = ((there + 0.5 - self.t0) / beats(1.0)).ceil();
        let mut shakes = 0;
        while n < 18.6 && shakes < 3 + (self.j.cruel * 2.0) as i32 {
            for (i, y) in [(0.0f32, -0.030f32), (0.5, 0.012)] { s.pin(0, a.wrist(), self.b(n + i) - 0.12, 0.26, self.q.on((wr + Vec3::Y * y).into()), 1.0, Ease::Soft); if a.loose { self.lay(s, &a, self.b(n + i) - 0.12, 0.26, turned(side, wr + Vec3::Y * y, x, palm), Ease::Soft, [0.0; 3]); } }
            s.sound(self.b(n), "arm.mill.joint", self.q.on(wr.into()), 0.25, 1.2);
            n += 1.0; shakes += 1;
        }
        s.pin(0, a.wrist(), self.b(n) - 0.1, 0.3, self.q.on(wr.into()), 1.0, Ease::Soft);
        if a.loose { self.lay(s, &a, self.b(n) - 0.1, 0.3, turned(side, wr, x, palm), Ease::Soft, [0.0; 3]); }
        if n < 17.0 { self.kilos(s, self.b((n + 18.0) * 0.5), 0.6, 12.0); s.say(self.b((n + 18.0) * 0.5) + 0.8, Voice::Head, "a little more"); }
        // ---- the anvil comes out under her wrist
        let (quill, shoe, wheel) = (self.id("quill"), self.id("shoe"), self.id("wheel"));
        let reach = -(HUB[2] - 0.125 - (self.q.at.z + wr.z));
        s.go(quill, Dof::Z, self.b(18.2), beats(2.0), reach, Ease::Soft);
        s.hum_to(self.b(18.2), beats(2.0), "arm.on.mill.screws", Spot::On(quill, Vec3::ZERO), [0.25, 0.4], [0.9, 1.1]);
        s.sound(self.b(20.2), "arm.mill.home", self.q.on(wr.into()), 0.5, 1.0);
        self.kilos(s, self.b(19.6), 0.6, 16.0);
        // (sometimes she loses it once more before that, and has it again)
        if !a.loose && s.dice.chance(0.45) {
            let t = self.b(19.6) - s.dice.range(0.75, 0.95);
            for (j, v) in [(FINGERS, 20.0), (THUMB, 10.0)] { s.bends(a.limb, j, t, 0.10, Some(v), Ease::Snap); }
            s.shuts(a.limb, t + 0.42, 0.20, 52.0, 32.0, Ease::Hit);
            s.go(self.needle, Dof::RZ, t + 0.02, 0.12, needle(2.0), Ease::Drop);
            s.sound(t, "arm.mill.slip", self.q.on(wr.into()), 0.45, 1.2);
            s.sound(t + 0.55, "arm.mill.grasp", self.q.on(wr.into()), 0.40, 1.2);
        }
        // (its peg stands at the back of the hand, whichever side that is)
        if side == 0 { s.set(shoe, Dof::RY, 180.0); }
        // ---- the wrist is bent, a quarter turn of the wheel at every beat; and she holds on. (Or it sticks, and makes up for it)
        s.sees(0, self.b(20.4), Some(Spot::On(wheel, V(0.0, 0.2, 0.0))));
        let turns = *s.dice.pick(&[[21.0f32, 22.0, 23.0, 24.0, 25.0, 26.0], [21.0, 22.0, 22.5, 23.5, 25.0, 26.0], [21.0, 21.5, 22.0, 24.5, 25.25, 26.0], [21.5, 23.0, 23.5, 24.5, 25.0, 26.0]]);
        for i in 1..=6 {
            let (t, deg) = (self.b(turns[i as usize - 1]), BENT * i as f32 / 6.0);
            s.go(wheel, Dof::RZ, t - 0.06, 0.34, -90.0 * i as f32, Ease::Snap);
            s.go(shoe, Dof::RY, t - 0.02, 0.34, if side == 0 { 180.0 } else { 0.0 } + sg * deg, Ease::Snap);
            s.bends(a.limb, WRIST, t - 0.02, 0.34, Some(deg), Ease::Snap);
            if a.loose { in_hers(s, self, t + 0.1, deg); }
            s.roll(&Hand { arm: self.l.arm, t: t - 0.02 }, -sg * deg, 0.34, Ease::Snap);
            { let mut h = self.l; s.by(&mut h, t + 0.32, 0.30, shank(deg), Ease::Snap, [0.0; 3]); self.l = h; }
            // (it strains at it for as long as it sticks)
            if i > 1 && turns[i as usize - 1] - turns[i as usize - 2] > 1.4 { let u = self.b(turns[i as usize - 2]) + 0.55; s.go(wheel, Dof::RZ, u, 0.12, -90.0 * (i - 1) as f32 - 11.0, Ease::Out); s.go(wheel, Dof::RZ, u + 0.30, 0.10, -90.0 * (i - 1) as f32, Ease::Snap); s.sound(u, "arm.mill.stall", Spot::On(wheel, Vec3::ZERO), 0.35, 1.2); }
            s.sound(t, "arm.mill.screw", Spot::On(wheel, Vec3::ZERO), 0.7, 0.85 + 0.03 * i as f32);
            s.sound(t + 0.1, "arm.mill.knuckle", self.q.on(wr.into()), 0.3, 1.1 - 0.05 * i as f32);
            s.cue(t, What::Hurt(0.12 + 0.03 * i as f32));
            s.bends(a.limb, FINGERS, t, 0.2, Some(50.0 + 3.0 * i as f32), Ease::Soft);
            if i == 3 && !ask.nobody { s.say(t + 0.3, Voice::Victim, "bent"); }
        }
        if !ask.nobody { s.sees(0, self.b(23.4), Some(Spot::On(self.id("pad"), Vec3::ZERO))); }
        // ---- five pins at one blow, and the brass cuff
        let blow = self.b(27.0);
        let face = Affine3A::from_translation(self.on(wr + V(0.0, 0.048 * k, 0.0))) * Affine3A::from_rotation_y(0.0);
        self.strikes(s, self.b(21.5), blow, face, Some(0), &a, on.map(|_| BENT));
        s.go(self.needle, Dof::RZ, blow, 0.07, needle(33.0), Ease::Hit);
        s.go(self.needle, Dof::RZ, blow + 0.10, 0.9, needle(17.0), Ease::Soft);
        s.say(blow + beats(0.9), Voice::Head, "keep it so");
        // ---- the wooden hand is turned out of it like a key
        let key = self.b(28.33);
        s.holds(rig, self.l.arm, wood, by_shank, key);
        let w = Affine3A::from_translation(self.q.at) * turned(side, wr, x, palm) * Affine3A::from_quat(Quat::from_rotation_z((-sg * BENT).to_radians())) * Affine3A::from_rotation_translation(Quat::from_rotation_z(PI), V(-0.040 * k * sg, -0.150 * k, 0.0));
        let key_turn = w * Affine3A::from_rotation_y(sg * 0.85);
        { let mut h = self.l; s.carries(rig, &mut h, by_shank, key_turn, key + 0.55, 0.5, Ease::Notch(3), [0.0; 3]); self.l = h; }
        s.sound(key + 0.3, "arm.mill.keyturn", self.q.on(wr.into()), 0.6, 1.0);
        let drawn = key_turn * Affine3A::from_translation(V(0.0, 0.30, 0.0));
        { let mut h = self.l; s.carries(rig, &mut h, by_shank, drawn, key + 1.15, 0.55, Ease::Soft, [0.0; 3]); self.l = h; }
        s.shuts(a.limb, key + 0.75, 0.55, 84.0, 58.0, Ease::Soft);
        s.sound(key + 1.1, "arm.mill.grasp", self.q.on(wr.into()), 0.4, 1.1);
        s.go(self.needle, Dof::RZ, key + 0.8, 0.5, needle(0.0), Ease::Drop);
        s.sees(0, key + 0.6, Some(joint(a.wrist())));
        s.say(key + 1.5, Voice::Victim, "nothing in it");
        { let mut h = self.l; s.puts_back(rig, &mut h, wood, by_shank, if side == 1 { from } else { made_at(rig, wood) }, self.b(31.0), 1.6, "arm.mill.hook"); self.l = h; }
        if side == 0 { self.back(s, wood, self.b(31.2)); }
        // ---- the arm parts at the elbow, and the five leads that open it are cut. Those that shut it she keeps
        let grip = V(0.0, 0.10 * k, 0.0);
        let (hold, _) = self.at_wrist(&a, Some(BENT), grip, Quat::IDENTITY);
        s.point(&self.l, Way::Dir(V(0.0, -0.96, -0.28).normalize()), 0.7);
        s.roll(&self.l, 0.0, 0.7, Ease::Soft);
        s.open(&self.l, 0.9, 0.3, Ease::Out);
        { let mut h = self.l; s.by(&mut h, self.b(32.6), 1.2, hold, Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
        s.open(&self.l, GRIP, 0.2, Ease::Hit);
        self.takes_snips(s, self.b(31.6));
        let part = self.b(33.0);
        let apart = wr + V(-0.150, 0.030, 0.0);
        let first = turned(side, wr, x, palm);
        if !a.loose {
            s.deed(part, Deed::Loose(a.part, a.n));
            self.drawn(s, 0, part, &a, (Spot::limb(a.elbow(), [0.0; 3]), Quat::from_rotation_x(PI)));
            self.drawn(s, 1, part, &a, (Spot::limb(a.elbow(), [0.0; 3]), Quat::from_rotation_x(PI) * Quat::from_rotation_y(0.5)));
        }
        // (from here on it is a thing: what is on its wrist goes with that)
        let gone = Arm { loose: true, ..a };
        for i in 0..5 { let b = self.id(&format!("pin{i}")); self.stays(s, b, part, Affine3A::from_translation(self.q.at) * first * (first.inverse() * Affine3A::from_translation(-self.q.at) * face * Affine3A::from_translation(V(0.0, 0.004, -0.036 + 0.018 * i as f32))), &gone, None); }
        { let (spot, q) = self.at_wrist(&gone, None, V(0.0, 0.012 * k, 0.0), Quat::from_rotation_y(-PI * 0.5)); s.rides(rig, self.id("cuff0"), part, 0.02, spot, q, Ease::Line, [0.0; 3]); }
        let grip_on = |w: &Work, o: Vec3| Spot::Thing(a.n, o - Vec3::Y * w.f);
        self.lay(s, &gone, part, 0.55, turned(side, apart, x, palm), Ease::Snap, [0.0; 3]);
        { let mut h = self.l; s.by(&mut h, part + 0.02, 0.02, grip_on(self, grip), Ease::Line, [0.0; 3]); self.l = h; }
        s.sound(part + 0.1, "arm.mill.tear", self.q.on([0.22, 1.05, wr.z]), 0.6, 1.2);
        s.cue(part + 0.1, What::Hurt(0.7));
        s.cue(part, What::Dread(0.2));
        s.go(quill, Dof::Z, part + 0.5, beats(2.2), 0.0, Ease::Soft);
        s.go(shoe, Dof::RY, part + 1.2, 1.2, 0.0, Ease::Soft);
        // (five strands: which of them first is thrown)
        let mut order = [(0usize, 0usize), (0, 1), (0, 2), (1, 0), (1, 1)];
        s.dice.shuffle(&mut order);
        let gap = self.q.on((apart + V(self.f + 0.065, 0.0, 0.0)).into());
        if !a.loose {
            if !ask.nobody { s.sees(0, self.b(33.6), Some(gap)); s.say(self.b(33.4), Voice::Head, "five that open"); }
            for (n, (i, j)) in order.into_iter().enumerate() {
                let t = self.b(34.0 + n as f32);
                self.bites(s, t, beats(1.0) - 0.25, i, j, gap);
                self.twitches(s, &a, t + 0.03, 84.0);
            }
        }
        let off = self.b(38.0);
        if !a.loose { s.deed(off + 0.05, Deed::Off(a.part, a.n)); }
        // ---- she tells it to open
        if !ask.nobody && !a.loose { s.sees(0, off + 0.3, Some(Spot::thing(a.n))); s.say(off + 0.6, Voice::Victim, "it won't open"); for i in 0..3 { self.twitches(s, &a, off + 0.7 + 0.35 * i as f32, 84.0); } }
        // ---- what is left of it: the jaw has it, and it goes where such things go
        if let Some(n) = over {
            let snips = self.id("snips");
            // (where it hangs, and not on the thing: that is going to be in the jaw itself)
            let mid = Spot::limb(a.shoulder(), [0.0, -self.u * 0.6, 0.0]);
            s.go(self.id("snips.jaw"), Dof::RX, off + 0.35, 0.3, 42.0, Ease::Soft);
            { let mut h = self.r; s.by(&mut h, self.b(39.0), 0.75, mid.off([0.0, 0.0, 0.0]), Ease::Stalk, [0.05, 0.12, 0.0]); self.r = h; }
            s.go(self.id("snips.jaw"), Dof::RX, self.b(39.0), 0.1, 6.0, Ease::Hit);
            s.sound(self.b(39.0) + 0.05, "arm.mill.jaw", mid, 0.7, 1.2);
            let t = self.b(39.0) + 0.22;
            s.lay(n, t, 0.12, Spot::On(snips, V(0.0, -0.075 + self.u * 0.6 * 0.2, 0.0)), Quat::from_rotation_z(-0.35), Ease::Soft, [0.0; 3]);
            s.sound(t, "arm.mill.joint", Spot::limb(a.shoulder(), [0.0; 3]), 0.7, 0.9);
            s.fx(t, 0.4, Fx::Oil, Spot::limb(a.shoulder(), [0.0; 3]), [0.0, -1.0, 0.0], 0.5);
            for e in ["end.a0", "end.a1"] { s.shown(self.id(e), t, 0.05, false); }
            for l in 0..2 { s.shown(self.id(&format!("cut12.{l}")), t - 0.02, 0.05, false); }
            let flap = self.id("flap.out");
            s.go(flap, Dof::RX, self.b(40.4), 0.4, -78.0, Ease::Soft);
            s.point(&self.r, Way::Dir(V(0.10, -0.70, 0.70).normalize()), 1.0);
            { let mut h = self.r; s.by(&mut h, self.b(41.0), 1.7, Spot::At(Vec3::from(REST) + V(0.0, 0.42, -0.14)), Ease::Soft, [0.25, 0.35, -0.15]); self.r = h; }
            s.go(self.id("snips.jaw"), Dof::RX, self.b(41.0), 0.15, 36.0, Ease::Snap);
            s.lay(n, self.b(41.0), 0.45, Spot::At(Vec3::from(REST) + V(0.0, 0.05, 0.40)), Quat::from_rotation_x(0.9), Ease::In, [0.0; 3]);
            s.size(n, self.b(41.0) + 0.42, 0.05, GONE, Ease::Line);
            s.deed(self.b(41.0) + 0.45, Deed::Out(n, 1));
            s.go(flap, Dof::RX, self.b(41.0) + 0.5, 0.4, 0.0, Ease::Drop);
            s.sound(self.b(41.0) + 0.9, "arm.mill.flapdown", Spot::At(REST.into()), 0.5, 0.9);
            s.point(&self.r, Way::DOWN, 0.6);
        }
        self.snips_back(s, self.b(42.0) - 0.1);
        // ---- it is laid on the cloth as it will lie from now on, and a barrel goes up through it from behind
        self.lay(s, &gone, self.b(38.9), beats(1.7), self.rests_at(&a), Ease::Soft, [0.0, 0.05, 0.0]);
        s.sound(self.b(40.6), "arm.mill.felt", self.q.on([-0.1, 0.8, 0.0]), 0.4, 0.9);
        let barrel = self.id("barrel");
        let breech = held([0.0, 0.135, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
        { let mut h = self.r; s.fetches(rig, &mut h, barrel, breech, made_at(rig, barrel), self.b(42.7), 0.7, "arm.mill.take"); self.r = h; }
        let end = parts(self.rests_at(&a)).0 + V(self.f, 0.0, 0.0);
        let table = self.q.at;
        let bore = |d: f32| stood(table + end + V(d, 0.0, 0.0), x, V(0.0, 0.0, -1.0));
        // (there is no room between it and them: so it is drawn aside, and goes back to its place with the barrel)
        const ASIDE: f32 = 0.10;
        self.lay(s, &gone, self.b(42.7), 0.6, Affine3A::from_translation(V(-ASIDE, 0.0, 0.0)) * self.rests_at(&a), Ease::Soft, [0.0; 3]);
        s.sound(self.b(42.7) + 0.3, "arm.mill.felt", self.q.on([-0.2, 0.8, 0.0]), 0.25, 1.1);
        { let mut h = self.r; s.carries(rig, &mut h, breech, bore(0.225 - ASIDE), self.b(43.4), 0.75, Ease::Soft, [0.0, 0.10, 0.0]); self.r = h; }
        s.shown(self.id("end.b0"), self.b(43.4), 0.15, false);
        s.shown(self.id("end.b1"), self.b(43.4), 0.15, false);
        { let mut h = self.r; s.carries(rig, &mut h, breech, bore(0.06 - ASIDE), self.b(44.2), 0.6, Ease::Oil, [0.0; 3]); self.r = h; }
        s.hum_to(self.b(43.5), beats(0.8), "arm.on.mill.grind", self.q.on(end.into()), [0.15, 0.3], [0.8, 1.2]);
        let click = self.b(44.5);
        { let mut h = self.r; s.carries(rig, &mut h, breech, bore(0.0), click, 0.16, Ease::Hit, [0.0; 3]); self.r = h; }
        self.lay(s, &gone, click - 0.16, 0.16, self.rests_at(&a), Ease::Hit, [0.0; 3]);
        s.sound(click, "arm.mill.hook_home", self.q.on(end.into()), 0.8, 1.15);
        s.cue(click, What::Jolt(0.05));
        let (p, tq) = parts(self.rests_at(&a).inverse() * Affine3A::from_translation(-self.q.at) * bore(0.0));
        s.rides(rig, barrel, click, 0.02, Spot::Thing(a.n, p - Vec3::Y * self.f), tq, Ease::Line, [0.0; 3]);
        s.say(click + 0.5, Voice::Head, "a click");
        self.made(s, click + 0.05, &[a.n]);
        for b in ["pin0", "pin1", "pin2", "pin3", "pin4", "cuff0", "barrel"] { self.given(s, self.id(b), click + 0.08); }
        s.go(self.id("cuff0.jaw"), Dof::RY, click + 1.0, 0.05, 96.0, Ease::Line);
        s.open(&self.r, 1.0, 0.2, Ease::Out);
        s.open(&self.l, 1.0, 0.2, Ease::Out);
        self.bows(s, self.b(36.5), 1.6, V(0.24, 1.90, -0.06), self.on(gap_at(gap)), 1.0);
        self.bows(s, self.b(42.0), 1.4, V(0.12, 1.80, -0.14), self.on(V(-0.15, 0.85, 0.0)), 1.0);
        if !ask.nobody { bides(s, &self.q, self.j, self.q.temper, self.b(39.8), click + 1.0, Spot::thing(a.n), Spot::On(rig.arms[self.r.arm].tool, Vec3::ZERO), [side == 1, side == 0]); }
        let lean = self.q.leans(side, wr).0;
        if !a.loose { self.wrong(s, &[Gap::at_the_arm(there.max(self.b(12.0)) + 1.0, self.b(26.4), side, wr, lean), Gap { hands: [side == 1, side == 0], leans: lean, trunk: false, ..Gap::new(self.b(33.8), self.b(39.4)) }], 2); }
        click
    }
    /// *Give me your hand.* For whatever is to take hold and let go: a wooden hand is laid in hers until hers comes to meet it.
    fn open(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let share = lies(self.kind).share;
        let v = { let m = self.meant(); self.arms(s, &m, share, 0.0) };
        s.work = Some(v[0].n);
        self.off_the_belt(s, &v);
        let k = self.k;
        // ---- where they lie: on the cloth, and then the palm goes up
        let at = |w: &Work, a: &Arm| if a.loose { let (p, _) = parts(w.on_cloth(a)); p } else { w.q.sits.wrists[a.side] };
        let asked = self.asks_her(s, 1.2, 6.0, ["your hand", "your hand, again", "your hand, last"]);
        let by_street = v.len() == 1 && v[0].side == 0;
        for a in &v {
            self.wrist_is(a, at(self, a), Vec3::X, Vec3::Y);
            if a.loose { continue; }
            let t = asked.t + if a.side == 0 { beats(0.5) } else { 0.0 };
            // (whoever has only the left one: the hand at the fire comes with the wooden one, and so the other does it)
            if asked.helped { let mut h = if by_street { self.l } else { self.r }; self.leads(s, &mut h, a, t, 0.9, at(self, a), Vec3::X); if by_street { self.l = h } else { self.r = h } }
            s.palm(0, a.side, t, 0.8, Some(Vec3::Y));
            s.pin(0, a.wrist(), t, 0.8, self.q.on((at(self, a) + V(-0.03, 0.012, 0.0)).into()), 1.0, Ease::Soft);
            for (j, d) in [(WRIST, 0.0), (FINGERS, 12.0), (THUMB, 8.0)] { s.bends(a.limb, j, t, 0.7, Some(d), Ease::Soft); }
            self.wrist_is(a, at(self, a) + V(-0.03, 0.012, 0.0), Vec3::X, Vec3::Y);
        }
        if asked.helped { let mut h = if by_street { self.l } else { self.r }; s.open(&h, 0.9, 0.2, Ease::Out); s.home(&mut h, 1.0); if by_street { self.l = h } else { self.r = h } }
        s.sees(0, asked.t, Some(self.q.wrist(v[0].side)));
        // ---- nine times, one every two beats, and each time more lightly
        let over = |side: usize| held([0.0, 0.105, 0.0], [if side == 1 { -1.0 } else { 1.0 }, 0.0, 0.0], [0.0, 1.0, 0.0]);
        // (how the wooden one lies in hers: palm to palm, its fingers at her wrist)
        let laid = |w: &Work, a: &Arm, high: f32| { let h = Affine3A::from_translation(w.q.at) * WHERE.with(|q| q.get()[a.side]); Affine3A::from_translation(Vec3::Y * high) * h * Affine3A::from_rotation_translation(Quat::from_rotation_z(PI), V(-0.044 * k * a.sign(), -0.150 * k, 0.0)) };
        let one = v.len() == 1;
        // (evenly; or quicker and quicker; or it waits once, as if it had forgotten something. And once hers may have shut before there was anything in it)
        let strokes = *s.dice.pick(&[
            [7.0f32, 9.0, 11.0, 13.0, 15.0, 17.0, 19.0, 21.0, 23.0], [7.0, 9.5, 12.0, 14.25, 16.25, 18.0, 19.75, 21.5, 23.0], [7.0, 9.0, 11.0, 12.75, 15.75, 17.5, 19.25, 21.25, 23.0],
            [7.0, 8.5, 10.5, 12.0, 14.0, 15.5, 18.5, 20.5, 23.0], [7.5, 9.0, 10.5, 12.0, 13.5, 16.5, 18.5, 20.5, 22.5],
        ]);
        let early_one = if s.dice.chance(0.6) { 4 + s.dice.below(4) } else { 99 };
        for a in &v {
            let wood = self.id(if a.side == 1 { "wood.a" } else { "wood.b" });
            let g = over(a.side);
            let off = if a.side == 0 && !one { 0.5 } else { 0.0 };
            let n = if a.side == 0 { 8 } else { 9 };
            let from = made_at(rig, wood);
            let first = if one || a.side == 1 { self.b(3.6) } else { self.b(4.0) };
            let mut h = if a.side == 1 { self.l } else { self.r };
            s.fetches(rig, &mut h, wood, g, from, first, 1.5, "arm.mill.unhook");
            for i in 0..n {
                let t = self.b(strokes[i as usize] + off);
                let light = i as f32 / 8.0;
                if i as usize == early_one && a.side == v[0].side {
                    s.shuts(a.limb, t - 0.98, 0.16, 56.0, 38.0, Ease::Hit);
                    s.shuts(a.limb, t - 0.56, 0.26, 10.0, 8.0, Ease::Soft);
                    s.sound(t - 0.92, "arm.mill.grasp", self.q.on(at(self, a).into()), 0.28, 1.4);
                    s.sees(0, t - 0.75, Some(self.q.wrist(a.side)));
                }
                let up = 0.24 - 0.13 * light;
                s.carries(rig, &mut h, g, laid(self, a, up), t - 0.30, 0.8, Ease::Soft, [0.0; 3]);
                s.carries(rig, &mut h, g, laid(self, a, 0.0), t, 0.28, if i < 4 { Ease::Oil } else { Ease::Soft }, [0.0; 3]);
                s.sound(t, if i < 3 { "arm.mill.felt" } else { "arm.mill.glove" }, self.q.on([0.05, 0.85, 0.0]), 0.55 - 0.42 * light, 0.95 + 0.05 * light);
                if a.side == v[0].side { self.kilos(s, t + 0.05, 0.15, 6.0 - 5.0 * light); s.go(self.needle, Dof::RZ, t + 0.55, 0.5, needle(0.0) + 1.4, Ease::Soft); }
                // (it shuts after it has been touched; and later on before. In the end it goes up to meet it)
                let early = (i as f32 - 3.0) * 0.09;
                let shut = 16.0 + 5.5 * i as f32;
                s.bends(a.limb, FINGERS, t + 0.22 - early, 0.30, Some(shut), Ease::Soft);
                s.bends(a.limb, THUMB, t + 0.26 - early, 0.28, Some(shut * 0.6), Ease::Soft);
                let rises = ((i as f32 - 4.0) / 4.0).clamp(0.0, 1.0);
                s.bends(a.limb, WRIST, t - 0.45, 0.40, Some(26.0 * rises), Ease::Soft);
                let stays = beats(0.9 - 0.45 * light);
                s.wait(&mut h, stays);
                s.carries(rig, &mut h, g, laid(self, a, up), t + stays + 0.4, 0.38, Ease::Soft, [0.0; 3]);
                s.bends(a.limb, FINGERS, t + stays + 0.05, 0.45, Some(9.0 + 1.5 * i as f32), Ease::Soft);
                s.bends(a.limb, THUMB, t + stays + 0.05, 0.45, Some(8.0), Ease::Soft);
                s.bends(a.limb, WRIST, t + stays + 0.15, 0.5, Some(9.0 * rises), Ease::Soft);
                if a.side == v[0].side { if i == 1 || i == 4 { s.say(t + 0.6, Voice::Head, "again, please"); } if i == 2 { s.say(t + 0.7, Voice::Victim, "a wooden one"); } if i == 6 { s.say(t + 0.4, Voice::Victim, "by itself"); } }
            }
            // (the one at the fire has other things to do now)
            if a.side == 0 { s.puts_back(rig, &mut h, wood, g, from, self.b(24.6 + off - 0.4), 1.4, "arm.mill.hook"); self.back(s, wood, self.b(25.0)); }
            if a.side == 1 { self.l = h } else { self.r = h }
        }
        // ---- the leads are cut
        let cut = self.b(27.0);
        self.takes_snips(s, self.b(26.0) - 0.15);
        if !asked.nobody { s.sees(0, self.b(25.4), Some(Spot::On(self.id("snips"), Vec3::ZERO))); }
        for (i, a) in v.iter().enumerate() {
            let t = cut + beats(0.75) * i as f32;
            if a.loose { continue; }
            let w = parts(WHERE.with(|q| q.get()[a.side])).0;
            let (seam, _) = self.seam(a, w);
            self.bites(s, t, if i == 0 { beats(0.9) } else { beats(0.6) }, i, 0, self.q.on((seam + V(0.0, 0.03, 0.0)).into()));
            s.bends(a.limb, ELBOW, t - 0.02, 0.01, Some(if share == Share::All { self.elbow_at(a.side, w) } else { 0.0 }), Ease::Line);
            s.deed(t + 0.02, Deed::Off(a.part, a.n));
            self.twitches(s, a, t + 0.03, 12.0);
            s.shown(self.id(&format!("end.b{i}")), t, 0.05, true);
            s.rides(rig, self.id(&format!("end.b{i}")), 0.0, 0.0, Spot::Thing(a.n, Vec3::Y * if share == Share::Hand { 0.115 * k } else { 0.0 }), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            self.q.strap(s, a.side, t + 0.35, 0.3, false);
        }
        self.snips_back(s, self.b(29.3));
        // ---- the wooden hand comes once more, and hers takes it
        let a = v[0];
        let (wood, g) = (self.id("wood.a"), over(1));
        if a.side == 0 { { let mut h = self.l; s.fetches(rig, &mut h, wood, g, made_at(rig, wood), self.b(26.0), 1.6, "arm.mill.unhook"); self.l = h; } }
        // (a right hand laid in a left one lies the other way round: its back is up all the same)
        let meets = |w: &Work, x: Affine3A| Affine3A::from_translation(w.q.at) * x * Affine3A::from_mat3_translation(glam::Mat3::from_cols(Vec3::X * -a.sign(), Vec3::NEG_Y, Vec3::Z * a.sign()), V(-0.044 * k * a.sign(), -0.150 * k, 0.0));
        let is = WHERE.with(|q| q.get()[a.side]);
        let takes = self.b(28.5);
        { let mut h = self.l; s.carries(rig, &mut h, g, Affine3A::from_translation(Vec3::Y * 0.16) * meets(self, is), takes - 0.35, 1.0, Ease::Soft, [0.0; 3]); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, g, meets(self, is), takes, 0.32, Ease::Soft, [0.0; 3]); self.l = h; }
        s.bends(a.limb, WRIST, takes - 0.55, 0.45, Some(22.0), Ease::Soft);
        s.shuts(a.limb, takes - 0.02, 0.26, 62.0, 42.0, Ease::Hit);
        s.sound(takes + 0.1, "arm.mill.grasp", self.q.on(parts(is).0.into()), 0.7, 1.2);
        self.kilos(s, takes + 0.1, 0.2, 8.0);
        if !asked.nobody { s.sees(0, takes + 0.2, Some(Spot::thing(a.n))); s.say(takes + 0.9, Voice::Victim, "not me"); s.say(takes + 2.6, Voice::Head, "no"); s.cue(takes + 0.3, What::Dread(0.4)); }
        // ---- and by that hand it is led to where it is to lie
        let to = self.rests_at(&a);
        let go = self.b(30.2);
        s.bends(a.limb, WRIST, go, 0.5, Some(4.0), Ease::Soft);
        if share == Share::All { s.bends(a.limb, ELBOW, go, 0.9, Some(lies(self.kind).bend[0]), Ease::Soft); }
        let hold = |w: &Work, o: Vec3| Spot::Thing(a.n, o - Vec3::Y * w.from_wrist(share));
        let (o, q) = parts(is.inverse() * Affine3A::from_translation(-self.q.at) * meets(self, is));
        // (it goes with her wrist, and that with her elbow, which is still being bent as it is laid down)
        let with = |w: &Work, s: &Score, t: f32| w.wrist_in(s, &a, t) * Affine3A::from_rotation_translation(q, o);
        { let (p, turn) = parts(with(self, s, takes)); s.rides(rig, wood, takes + 0.05, 0.06, Spot::Thing(a.n, p), turn, Ease::Line, [0.0; 3]); }
        { let at = with(self, s, takes).transform_point3(V(0.0, 0.105, 0.0)); let mut h = self.l; s.by(&mut h, takes + 0.12, 0.08, Spot::Thing(a.n, at), Ease::Soft, [0.0; 3]); self.l = h; }
        self.lay(s, &a, go, beats(1.9), to, Ease::Soft, [0.0, 0.05, 0.0]);
        let turned_by = { let x = |m: Affine3A| (m * Affine3A::from_quat(q)).transform_vector3(Vec3::Y); let (p, r) = (x(is), x(to)); p.cross(r).dot(DOWN).atan2(p.dot(r)).to_degrees() };
        s.roll(&Hand { arm: self.l.arm, t: go }, s.rolled_to(self.l.arm) + turned_by, beats(1.9), Ease::Soft);
        self.l.t = self.l.t.max(go);
        const N: usize = 8;
        for i in 1..=N {
            let (dt, t) = (0.96 / N as f32, go + 0.96 * i as f32 / N as f32);
            let x = with(self, s, t);
            let (p, turn) = parts(x);
            s.rides(rig, wood, t - dt, dt, Spot::Thing(a.n, p), turn, Ease::Line, [0.0; 3]);
            { let mut h = self.l; s.by(&mut h, t, dt, Spot::Thing(a.n, x.transform_point3(V(0.0, 0.105, 0.0))), Ease::Line, [0.0; 3]); self.l = h; }
        }
        self.l.t = self.l.t.max(go + beats(1.9));
        s.sound(go + beats(1.9), "arm.mill.felt", self.q.on([-0.1, 0.8, 0.0]), 0.4, 0.9);
        // the second one is laid beside it by the other hand
        if let Some(b) = v.get(1) {
            let t = self.b(30.3);
            let mid = Spot::Thing(b.n, Vec3::NEG_Y * (self.from_wrist(share) - 0.10 * k));
            s.point(&self.r, Way::Dir(V(0.0, -0.94, -0.34).normalize()), 0.6);
            s.open(&self.r, 0.9, 0.3, Ease::Out);
            { let mut h = self.r; s.by(&mut h, t, 0.9, mid, Ease::Soft, [0.0, 0.1, 0.0]); self.r = h; }
            s.open(&self.r, GRIP, 0.15, Ease::Hit);
            self.lay(s, b, t + 0.2, beats(1.6), self.rests_at(b), Ease::Soft, [0.0, 0.08, 0.0]);
            if share == Share::All { s.bends(b.limb, ELBOW, t + 0.2, 0.9, Some(lies(self.kind).bend[0]), Ease::Soft); }
            { let mut h = self.r; s.wait(&mut h, 0.2); self.r = h; }
            { let mut h = self.r; s.by(&mut h, t + 0.2 + beats(1.6), beats(1.6), mid, Ease::Line, [0.0; 3]); self.r = h; }
            s.open(&self.r, 0.9, 0.2, Ease::Out);
            { let mut h = self.r; s.wait(&mut h, 0.15); self.r = h; }
        }
        // ---- it is to let go as well: twice it is asked by a tug, and the third time it does it by itself
        let tugs = *s.dice.pick(&[[33.0f32, 34.0], [32.5, 34.0], [33.0, 33.5], [32.75, 33.75]]);
        for t in tugs.map(|n| self.b(n)) {
            s.sound(t, "arm.mill.taut", hold(self, Vec3::ZERO), 0.35, 1.2);
            let pull = Affine3A::from_translation(V(-0.018, 0.004, 0.0)) * to;
            self.lay(s, &a, t, 0.12, pull, Ease::Out, [0.0; 3]);
            self.lay(s, &a, t + 0.16, 0.3, to, Ease::Soft, [0.0; 3]);
        }
        let lets = self.b(35.0);
        s.shuts(a.limb, lets, 0.8, 16.0, 12.0, Ease::Soft);
        s.go(self.needle, Dof::RZ, lets, 0.6, needle(0.0) + 1.4, Ease::Soft);
        s.holds(rig, self.l.arm, wood, g, lets + 0.55);
        // (as it lies: the root of it is known, and from there on it is bent)
        let there = Affine3A::from_translation(self.q.at) * to * Affine3A::from_translation(Vec3::Y * self.from_wrist(share)) * with(self, s, lets);
        let (tip, _, _) = crate::phrases::tool_for(rig, self.l.arm, g, there);
        self.l.t = self.l.t.max(lets + 0.6);
        { let mut h = self.l; s.to(&mut h, Spot::At(tip + V(-0.03, 0.22, 0.0)), 0.6, Ease::Soft); self.l = h; }
        { let mut h = self.l; s.puts_back(rig, &mut h, wood, g, made_at(rig, wood), self.b(38.0), 1.7, "arm.mill.hook"); self.l = h; }
        // ---- a clock spring is wound in at the wrist
        let (spring, key) = (self.id("spring"), self.id("spring.key"));
        let kg = held([0.0, 0.080, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]);
        { let mut h = self.r; s.fetches(rig, &mut h, spring, kg, made_at(rig, spring), self.b(33.6), 1.1, "arm.mill.take"); self.r = h; }
        let (wr, _) = parts(to * Affine3A::from_translation(Vec3::Y * self.from_wrist(share)) * self.wrist_in(s, &a, lets));
        let seat = self.on(wr + V(0.0, 0.040 * k, 0.0));
        { let mut h = self.r; s.carries(rig, &mut h, kg, Affine3A::from_translation(seat + Vec3::Y * 0.10), self.b(34.4), 0.8, Ease::Soft, [0.0, 0.08, 0.0]); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, kg, Affine3A::from_translation(seat), self.b(34.8), 0.35, Ease::Oil, [0.0; 3]); self.r = h; }
        let done = self.b(38.4);
        // (it sits there from now on, and the hand only turns its key)
        { let (o, q) = parts(to.inverse() * Affine3A::from_translation(-self.q.at) * Affine3A::from_translation(seat)); s.rides(rig, spring, self.b(34.8) + 0.04, 0.03, hold(self, o), q, Ease::Line, [0.0; 3]); }
        let winds = *s.dice.pick(&[[35.2f32, 35.8, 36.4, 37.0, 37.6], [35.2, 35.7, 36.2, 37.1, 37.6], [35.2, 36.0, 36.5, 37.0, 37.5]]);
        for (i, n) in winds.into_iter().enumerate() {
            let t = self.b(n);
            let roll = s.rolled_to(self.r.arm);
            s.go(key, Dof::RY, t, 0.30, -150.0 * (i + 1) as f32, Ease::Snap);
            s.roll(&Hand { arm: self.r.arm, t }, roll + 75.0, 0.30, Ease::Snap);
            s.roll(&Hand { arm: self.r.arm, t: t + 0.32 }, roll, 0.26, Ease::Soft);
            s.sound(t, "arm.mill.wind", Spot::At(seat), 0.5, 0.9 + 0.06 * i as f32);
            s.bends(a.limb, FINGERS, t, 0.25, Some(16.0 + 5.0 * (i + 1) as f32 * if i % 2 == 0 { 1.0 } else { 0.3 }), Ease::Snap);
        }
        s.bends(a.limb, FINGERS, done, 0.5, Some(lies(self.kind).bend[2]), Ease::Soft);
        s.bends(a.limb, THUMB, done, 0.5, Some(lies(self.kind).bend[3]), Ease::Soft);
        s.bends(a.limb, WRIST, done, 0.5, Some(lies(self.kind).bend[1]), Ease::Soft);
        // ---- and the collar goes on
        s.open(&self.r, 0.9, 0.2, Ease::Out);
        s.shown(key, done + 0.1, 0.05, false);
        self.collar(s, 1, self.b(39.9), &a, if share == Share::Hand { 0.095 * k } else { self.from_wrist(share) - 0.02 });
        let end = self.b(40.1);
        for (j, b) in v.iter().enumerate().skip(1) { let l = lies(self.kind).bend; for (n, q) in [(WRIST, 1), (FINGERS, 2), (THUMB, 3)] { s.bends(b.limb, n, done + 0.2 * j as f32, 0.6, Some(l[q]), Ease::Soft); } }
        self.made(s, end, &v.iter().map(|a| a.n).collect::<Vec<_>>());
        for b in ["spring", "cuff1"] { self.given(s, self.id(b), end + 0.05); }
        for i in 0..2 { s.shown(self.id(&format!("end.b{i}")), end + 0.05, 0.05, false); }
        s.shown(key, end + 1.0, 0.05, true);
        s.go(self.id("cuff1.jaw"), Dof::RY, end + 1.0, 0.05, 96.0, Ease::Line);
        if !asked.nobody { bides(s, &self.q, self.j, self.q.temper, self.b(31.5), end, Spot::thing(a.n), Spot::On(rig.arms[self.r.arm].tool, Vec3::ZERO), [!v.iter().any(|a| a.side == 0), !v.iter().any(|a| a.side == 1)]); }
        let free = [!v.iter().any(|a| a.side == 0), !v.iter().any(|a| a.side == 1)];
        let held = if one && !a.loose { Some((a.side, at(self, &a) + V(-0.03, 0.012, 0.0))) } else { None };
        if !a.loose { self.wrong(s, &[Gap { hands: free, held, ..Gap::new(asked.t + 1.6, self.b(24.4)) }, Gap { hands: [false; 2], trunk: false, ..Gap::new(self.b(30.6), self.b(40.0)) }], 2); }
        self.bows(s, self.b(26.2), 1.4, V(0.24, 1.92, -0.08), self.on(V(0.05, 0.85, 0.0)), 1.0);
        self.bows(s, self.b(29.6), 1.0, V(0.22, 1.80, -0.14), self.on(V(-0.60, 1.35, 0.0)), 1.0);
        self.bows(s, self.b(33.4), 1.4, V(0.20, 1.88, -0.10), self.on(V(-0.15, 0.85, 0.0)), 1.0);
        end
    }
    /// A brass collar is let down over a forearm that lies on the cloth, so far up from its wrist, and shuts at that second.
    fn collar(&mut self, s: &mut Score, i: usize, t: f32, a: &Arm, high: f32) {
        let rig = self.rig;
        let c = self.id(&format!("cuff{i}"));
        // (by its hinge, which is on top)
        let g = held([-0.052, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        { let mut h = self.r; s.fetches(rig, &mut h, c, g, made_at(rig, c), t - 1.15, 0.9, "arm.mill.clip"); self.r = h; }
        let w = self.rests_at(a);
        let along = w.transform_vector3(Vec3::Y);
        let at = self.on(parts(w * Affine3A::from_translation(Vec3::Y * high)).0);
        // (its axis along the arm, its hinge up)
        let x = |d: f32| stood(at + Vec3::Y * d, if along.x < 0.0 { -along } else { along }, DOWN);
        { let mut h = self.r; s.carries(rig, &mut h, g, x(0.12), t - 0.40, 0.75, Ease::Soft, [0.0, 0.10, 0.0]); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, g, x(0.0), t - 0.12, 0.28, Ease::Oil, [0.0; 3]); self.r = h; }
        let (o, q) = parts(w.inverse() * Affine3A::from_translation(-self.q.at) * x(0.0));
        s.rides(rig, c, t - 0.05, 0.03, Spot::Thing(a.n, o - Vec3::Y * self.from_wrist(a.share)), q, Ease::Line, [0.0; 3]);
        s.go(self.id(&format!("cuff{i}.jaw")), Dof::RY, t, 0.16, 0.0, Ease::Hit);
        s.sound(t + 0.14, "arm.mill.collar", Spot::At(at), 0.8, 1.05);
        s.open(&self.r, 1.0, 0.18, Ease::Out);
    }

    /// *Fold your hands.* For a roadster: both come round the collar in which the steering is going to turn, the one shut over the other, and there they stay.
    fn fold(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        let v = self.arms(s, &[1, 0], Share::All, 12.0);
        // (the iron came with the table, and stands on it: a crank at the street, and in front of her the collar)
        let l = lies(kind_of("roadster"));
        s.work = Some(s.making(Spot::On(self.q.root, Vec3::from(l.at)), l.turn));
        self.off_the_belt(s, &v);
        let collar = Vec3::from(l.at) + V(self.u + self.f + 0.055 * k, 0.0, -l.at[2]);
        // how a wrist is, either side of it; the left one a hand higher
        let at = |side: usize, open: f32| collar + V(0.060 * k + open * 0.6, if side == 0 { 0.060 * k } else { -0.020 * k }, (if side == 0 { 1.0 } else { -1.0 }) * (0.040 * k + open));
        let palm = |side: usize| if side == 0 { V(0.0, 0.0, -1.0) } else { V(0.0, 0.0, 1.0) };
        // ---- both arms are laid along it: the machine has her by the forearms
        for (a, h) in v.iter().zip([1usize, 0]) {
            let _ = h;
            // (each has the one that is nearer to it: her left is at the wall, and that is where they come from)
            let mut of = if a.side == 1 { self.r } else { self.l };
            let hand = &mut of;
            let hold = if a.loose { Spot::Thing(a.n, Vec3::NEG_Y * (self.u + self.f - 0.11 * k)) } else { Spot::limb(a.wrist(), [0.0, 0.11 * k, 0.0]) };
            s.open(hand, 1.0, 0.3, Ease::Out);
            s.point(hand, Way::Dir(V(if a.side == 1 { -0.32 } else { 0.32 }, -0.90, -0.30).normalize()), 1.0);
            s.by(hand, self.b(1.6), 1.7, hold, Ease::Soft, [0.0, 0.1, 0.0]);
            s.open(hand, GRIP, 0.2, Ease::Hit);
            s.sound(self.b(1.6), "arm.mill.felt", hold, 0.5, 0.9);
            s.by(hand, self.b(6.0), beats(3.6), hold, Ease::Line, [0.0; 3]);
            s.open(hand, 1.0, 0.25, Ease::Out);
            s.wait(hand, 0.2);
            if a.side == 1 { self.r = of } else { self.l = of }
        }
        for a in &v { for (j, d) in [(WRIST, 0.0), (FINGERS, 6.0), (THUMB, 4.0)] { s.bends(a.limb, j, self.b(1.8), 0.8, Some(d), Ease::Soft); } self.goes_to(s, a, self.b(2.0), beats(3.4), at(a.side, 0.075), Vec3::X, palm(a.side), Ease::Soft, [0.0, 0.07, 0.0]); }
        let t = self.b(7.6);
        for (h, x) in [(&mut self.l, -0.55f32), (&mut self.r, 0.62)] { s.by(h, t, 1.4, Spot::At(V(x, 1.75, -0.35)), Ease::Soft, [0.0; 3]); }
        let ask = self.asks_her(s, 6.0, 17.5, ["fold", "fold, again", "fold, last"]);
        // ---- the right one, and over it the left
        let made_to = ask.helped || ask.nobody;
        if made_to { let to: Vec<Vec3> = v.iter().map(|a| at(a.side, 0.0)).collect(); self.gathers(s, &v, ask.t, 1.2, &to); }
        for (i, a) in v.iter().enumerate() {
            let t = ask.t + if made_to { 0.10 } else { 0.55 } * i as f32;
            let long = if made_to { 1.2 } else { 0.8 };
            self.goes_to(s, a, t, long, at(a.side, 0.0), Vec3::X, palm(a.side), Ease::Soft, [0.0; 3]);
            self.wrist_is(a, at(a.side, 0.0), Vec3::X, palm(a.side));
            s.shuts(a.limb, t + long * 0.75, 0.45, 60.0, 38.0, Ease::Soft);
            s.bends(a.limb, WRIST, t + long * 0.6, 0.4, Some(12.0), Ease::Soft);
            s.sound(t + long, "arm.mill.grasp", self.q.on(collar.into()), 0.4, 1.15 - 0.1 * i as f32);
        }
        if ask.helped || ask.nobody { let t = ask.t + 2.2; s.open(&self.r, 1.0, 0.2, Ease::Out); { let mut h = self.r; s.by(&mut h, t + 0.6, 0.6, Spot::At(V(0.62, 1.75, -0.35)), Ease::Out, [0.0; 3]); self.r = h; } }
        let first = ((ask.t + 1.9 - self.t0) / beats(1.0)).ceil();
        self.kilos(s, self.b(first), 0.5, 11.0);
        s.say(self.b(first) + 0.4, Voice::Head, "beautifully");
        self.kilos(s, self.b(21.0_f32.max(first + 1.0)), 0.5, 16.0);
        self.kilos(s, self.b(23.4), 0.5, 21.0);
        s.say(self.b(24.2), Voice::Head, "another five");
        // (one of them slips off it once, and comes back)
        if s.dice.chance(0.5) {
            let a = &v[s.dice.below(v.len())];
            let t = self.b(22.1) + s.dice.range(0.0, 0.25);
            if !a.loose {
                for (j, d) in [(FINGERS, 26.0), (THUMB, 12.0)] { s.bends(a.limb, j, t, 0.10, Some(d), Ease::Snap); }
                self.goes_to(s, a, t + 0.02, 0.16, at(a.side, 0.050), Vec3::X, palm(a.side), Ease::Out, [0.0; 3]);
                self.goes_to(s, a, t + 0.42, 0.30, at(a.side, 0.0), Vec3::X, palm(a.side), Ease::Hit, [0.0; 3]);
                s.go(self.needle, Dof::RZ, t + 0.02, 0.12, needle(6.0), Ease::Drop);
                s.sound(t, "arm.mill.slip", self.q.on(collar.into()), 0.45, 1.1);
            }
        }
        for a in &v { s.shuts(a.limb, self.b(23.2), 0.8, 72.0, 48.0, Ease::Soft); s.shuts(a.limb, self.b(25.4), 0.7, 80.0, 55.0, Ease::Soft); }
        if !ask.nobody { s.say(self.b(25.6), Voice::Victim, "harder"); }
        // ---- twenty-six, and five pins
        let blow = self.b(27.0);
        let lead = v[0];
        let face = Affine3A::from_translation(self.on(collar + V(0.0, 0.060 * k + 0.045 * k, 0.0))) * Affine3A::from_rotation_y(PI * 0.5);
        self.strikes(s, self.b(21.0), blow, face, None, &lead, Some(12.0));
        // (they are through both and in the iron: from here on it is the iron they go with)
        for i in 0..5 { let (p, turn) = parts(Affine3A::from_translation(-self.q.at) * face * Affine3A::from_translation(V(0.0, 0.004, -0.036 + 0.018 * i as f32))); s.rides(rig, self.id(&format!("pin{i}")), blow + 0.05, 0.02, Spot::On(self.q.root, p), turn, Ease::Line, [0.0; 3]); }
        self.kilos(s, blow, 0.08, 26.0);
        s.say(blow + 1.1, Voice::Head, "keep it so");
        // ---- the other one leans on it with all it has; and it carries
        s.point(&self.l, Way::DOWN, 0.8);
        s.roll(&self.l, 90.0, 0.8, Ease::Soft);
        s.open(&self.l, 0.30, 0.4, Ease::Soft);
        let top = self.on(collar + V(0.0, 0.060 * k + 0.055 * k + 0.02, 0.0));
        { let mut h = self.l; s.by(&mut h, self.b(29.0), 1.3, Spot::At(top + Vec3::Y * 0.10), Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
        let leans = *s.dice.pick(&[[29.6f32, 30.6, 31.6], [29.6, 30.35, 31.75], [29.5, 30.75, 31.6]]);
        for (i, t) in leans.map(|n| self.b(n)).into_iter().enumerate() {
            { let mut h = self.l; s.by(&mut h, t, 0.35, Spot::At(top - Vec3::Y * 0.004 * i as f32), Ease::Hit, [0.0; 3]); self.l = h; }
            s.shake(&self.l, 0.5, 0.004, 14.0);
            s.sound(t, "arm.mill.lean", Spot::At(top), 0.6, 0.95 - 0.06 * i as f32);
            s.sound(t + 0.2, "arm.mill.groan", self.q.on([-0.2, 0.6, 0.0]), 0.35, 1.0);
            s.go(self.needle, Dof::RZ, t, 0.12, needle(29.0 + i as f32), Ease::Hit);
            s.go(self.needle, Dof::RZ, t + 0.25, 0.5, needle(26.0), Ease::Soft);
            { let mut h = self.l; s.wait(&mut h, 0.35); self.l = h; }
            { let mut h = self.l; s.by(&mut h, t + 0.62, 0.25, Spot::At(top + Vec3::Y * 0.07), Ease::Out, [0.0; 3]); self.l = h; }
        }
        s.say(self.b(32.2), Voice::Head, "it carries");
        // ---- two bolts at either shoulder; and the balls go into two cups at the crank
        let [rs, _] = self.joints_at(1, at(1, 0.0));
        let [ls, _] = self.joints_at(0, at(0, 0.0));
        let off = [self.b(33.2), self.b(35.4)];
        if !lead.loose {
            s.open(&self.r, 0.5, 0.3, Ease::Soft);
            s.point(&self.r, Way::Dir(V(-0.22, -0.85, -0.48).normalize()), 0.8);
            for (i, p) in v.iter().map(|a| if a.side == 1 { rs } else { ls }).enumerate() {
                for j in 0..2 {
                    let t = off[i] - beats(1.0 - 0.8 * j as f32);
                    let q = Spot::At(self.on(p + V(0.0, 0.055 + 0.02 * j as f32, 0.02 - 0.04 * j as f32)));
                    { let mut h = self.r; s.by(&mut h, t - 0.12, 0.7, q, Ease::Soft, [0.0, 0.08, 0.0]); self.r = h; }
                    let roll = s.rolled_to(self.r.arm);
                    s.roll(&self.r, roll + 80.0, 0.30, Ease::Snap);
                    s.sound(t, "arm.mill.bolt", q, 0.6, 1.0 + 0.1 * j as f32);
                    s.fx(t, 0.12, Fx::Shards, q, [0.0, 1.0, 0.0], 0.3);
                    { let mut h = self.r; s.wait(&mut h, 0.3); self.r = h; }
                    s.roll(&self.r, roll, 0.25, Ease::Soft);
                }
            }
            for (i, a) in v.iter().enumerate() {
                let t = off[i] + 0.15;
                s.bends(a.limb, ELBOW, t - 0.02, 0.01, Some(self.elbow_at(a.side, at(a.side, 0.0))), Ease::Line);
                s.deed(t, Deed::Loose(a.part, a.n));
                s.sound(t, "arm.mill.joint", Spot::limb(a.shoulder(), [0.0; 3]), 0.8, 0.85);
                s.fx(t, 0.5, Fx::Oil, Spot::limb(a.shoulder(), [0.0; 3]), [0.0, -1.0, 0.0], 0.5);
                s.cue(t, What::Hurt(0.6));
            }
        }
        // (they turn about the collar, as oars are shipped, hands where they are: past the hall, and lie along the iron)
        for (i, a) in v.iter().enumerate() {
            let t = off[i] + 0.25;
            let way = |deg: f32| { let q = Quat::from_rotation_y(deg.to_radians()); Affine3A::from_translation(collar) * Affine3A::from_quat(q) * Affine3A::from_translation(-collar) * turned(a.side, at(a.side, 0.0), Vec3::X, palm(a.side)) };
            // (the right one goes round by the hall, the left by the wall)
            let s_ = if a.side == 1 { 1.0 } else { -1.0 };
            s.bends(a.limb, ELBOW, t, 0.7, Some(4.0), Ease::Soft);
            let e = self.lay(s, a, t, beats(0.75), way(88.0 * s_), Ease::In, [0.0, 0.04, 0.0]);
            // (their wrists lie where they were; what goes round is all the rest. And in the end each is on the side it will be on)
            let e = self.lay(s, a, e, beats(0.75), { let r = self.rests_at(a); let w = way(180.0 * s_); Affine3A { matrix3: r.matrix3, translation: w.translation } }, Ease::Out, [0.0, 0.02, 0.0]);
            s.sound(e, "arm.mill.home", self.q.on([-0.45, 0.85, 0.0]), 0.7, 0.9);
            let cap = self.id(&format!("cap{i}"));
            s.rides(rig, cap, 0.0, 0.0, Spot::Thing(a.n, V(0.0, 0.012, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.shown(cap, e, 0.08, true);
            if !a.loose { self.drawn(s, i, e + 0.05, a, (Spot::On(self.q.root, V(-0.52, 0.800, 0.05 * -s_)), Quat::from_rotation_z(0.5))); }
        }
        if !ask.nobody { s.sees(0, off[0] + 0.3, Some(Spot::thing(v[0].n))); s.say(off[0] + 0.9, Voice::Victim, "nothing there"); s.say(self.b(38.2), Voice::Victim, "there they are"); }
        // ---- solder runs into the knuckles
        let (iron, bead) = (self.id("solder"), self.id("bead"));
        let g = held([0.0, 0.0, 0.055], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]);
        { let mut h = self.l; s.fetches(rig, &mut h, iron, g, made_at(rig, iron), self.b(37.8), 1.6, "arm.mill.take"); self.l = h; }
        for (i, (dy, t)) in [(0.055f32, 39.0f32), (0.020, 40.2), (-0.020, 41.4)].into_iter().enumerate() {
            let p = self.on(collar + V(-0.045 * k, dy * k + 0.01, -0.050 * k));
            // (its copper end is at -z of it, and looks down there)
            let x = Affine3A::from_translation(p) * Affine3A::from_rotation_x(-0.85) * Affine3A::from_rotation_y(0.5) * Affine3A::from_translation(V(0.0, 0.0, 0.130));
            { let mut h = self.l; s.carries(rig, &mut h, g, Affine3A::from_translation(V(0.0, 0.07, 0.03)) * x, self.b(t) - 0.3, 0.8, Ease::Soft, [0.0; 3]); self.l = h; }
            { let mut h = self.l; s.carries(rig, &mut h, g, x, self.b(t), 0.28, Ease::Oil, [0.0; 3]); self.l = h; }
            s.sound(self.b(t), "arm.mill.solder", Spot::At(p), 0.7, 1.0 + 0.05 * i as f32);
            s.fx(self.b(t), 0.7, Fx::Steam, Spot::At(p), [0.0, 1.0, 0.0], 0.3);
            s.rides(rig, bead, self.b(t) - 0.02, 0.01, Spot::At(p), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.shown(bead, self.b(t), 0.10, true);
            s.go(bead, Dof::Y, self.b(t) + 0.1, 0.5, -0.03, Ease::Oil);
            s.shown(bead, self.b(t) + 0.75, 0.2, false);
            s.go(bead, Dof::Y, self.b(t) + 0.98, 0.01, 0.0, Ease::Line);
            if i == 0 && !ask.nobody { s.say(self.b(t) + 0.3, Voice::Victim, "warm"); }
        }
        { let mut h = self.l; s.puts_back(rig, &mut h, iron, g, made_at(rig, iron), self.b(43.8), 1.4, "arm.mill.set"); self.l = h; }
        // ---- six leads, one a beat: first those that move, then those that feel
        self.takes_snips(s, self.b(44.8));
        s.say(self.b(45.0), Voice::Head, "first those that move");
        let first = s.dice.below(2);
        for i in 0..6 {
            let t = self.b(46.0 + i as f32);
            let (n, j) = ((i + first) % 2, i / 2);
            if let Some(a) = v.get(n).filter(|a| !a.loose) {
                self.bites(s, t, beats(1.0) - 0.25, n, j, self.q.on([-0.48, 0.86, if a.side == 1 { -0.05 } else { 0.05 }]));
                if i > 3 { s.deed(t + 0.05, Deed::Off(a.part, a.n)); }
            }
            if i == 3 { s.say(t + 0.3, Voice::Head, "now those that feel"); }
        }
        if !ask.nobody { s.say(self.b(50.2), Voice::Victim, "holding on"); s.sees(0, self.b(45.4), Some(self.q.on(collar.into()))); s.sees(0, self.b(51.4), Some(self.q.over_there())); }
        self.snips_back(s, self.b(52.8));
        // ---- does it steer?
        let end = self.b(54.5);
        s.sound(end, "arm.mill.hook_home", self.q.on(collar.into()), 0.7, 0.95);
        self.made(s, end, &v.iter().map(|a| a.n).collect::<Vec<_>>());
        for b in ["pin0", "pin1", "pin2", "pin3", "pin4"] { self.given(s, self.id(b), end + 0.05); }
        for n in ["cap0", "cap1", "end.a0", "end.a1", "end.b0", "end.b1"] { s.shown(self.id(n), end + 0.04, 0.05, false); }
        self.bows(s, self.b(28.6), 1.2, V(0.30, 1.84, -0.10), self.on(collar), 1.0);
        self.bows(s, self.b(34.0), 1.4, V(0.10, 1.95, -0.02), self.on(V(-0.45, 1.3, 0.0)), 1.0);
        self.bows(s, self.b(45.0), 1.6, V(0.30, 1.80, -0.12), self.on(V(-0.55, 1.3, 0.0)), 1.0);
        if !ask.nobody { bides(s, &self.q, self.j, self.q.temper, self.b(41.8), self.b(45.0), self.q.on(collar.into()), Spot::On(rig.arms[self.l.arm].tool, Vec3::ZERO), [false; 2]); }
        if !lead.loose {
            let last = v[v.len() - 1].side;
            let lean = self.q.leans(last, at(last, 0.0)).0;
            let none = |a: f32, b: f32, trunk: bool| Gap { hands: [false; 2], leans: lean, trunk, ..Gap::new(a, b) };
            self.wrong(s, &[none(ask.t + 2.4, self.b(26.4), false), none(self.b(38.6), self.b(54.0), true)], 2);
        }
        end
    }

    /// *Hold this.* For a helve: the iron comes into the palm, and a pin through both.
    fn blade(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        let v = { let m = self.meant(); self.arms(s, &m[..1], Share::All, 0.0) };
        let a = v[0];
        s.work = Some(a.n);
        self.off_the_belt(s, &v);
        let sg = a.sign();
        let wr = V(0.02, 0.830, -0.07 * sg);
        let x = Vec3::X;
        // ---- it is laid out for her, palm up; and the iron comes, cold
        self.goes_to(s, &a, self.b(2.4), beats(2.4), wr, x, Vec3::Y, Ease::Soft, [0.0, 0.08, 0.0]);
        self.wrist_is(&a, wr, x, Vec3::Y);
        for (j, d) in [(WRIST, 0.0), (FINGERS, 8.0), (THUMB, 4.0)] { s.bends(a.limb, j, self.b(2.4), 0.8, Some(d), Ease::Soft); }
        let iron = self.id("iron");
        // (its eye at the thumb, which looks to the hall if it is a right one)
        let g = held([0.0, -0.045, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
        let across = stood(self.on(wr + V(-0.082 * k, 0.048 * k, 0.0)), Vec3::NEG_Z, Vec3::NEG_X);
        { let mut h = self.l; s.fetches(rig, &mut h, iron, g, made_at(rig, iron), self.b(3.2), 1.6, "arm.mill.take"); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, g, Affine3A::from_translation(V(0.0, 0.30, 0.10)) * across, self.b(5.0), 1.6, Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, g, across, self.b(7.0) - 0.2, 0.9, Ease::Oil, [0.0; 3]); self.l = h; }
        s.sound(self.b(7.0) - 0.2, "arm.mill.set", self.q.on(wr.into()), 0.5, 0.9);
        s.say(self.b(7.0) + 0.2, Voice::Victim, "cold");
        let ask = self.asks_her(s, 6.6, 17.0, ["hold this", "hold this, again", "hold this, last"]);
        let there = ask.t + if ask.helped || ask.nobody { 1.0 } else { 0.4 };
        if ask.helped || ask.nobody { self.helps(s, &a, ask.t, 0.9, wr, x); }
        let t = there.max(self.b(7.4));
        s.shuts(a.limb, t, 0.45, 62.0, 44.0, Ease::Soft);
        s.sound(t + 0.3, "arm.mill.grasp", self.q.on(wr.into()), 0.5, 0.95);
        let (o, q) = parts(WHERE.with(|w| w.get()[a.side]).inverse() * Affine3A::from_translation(-self.q.at) * across);
        let on_her = self.at_wrist(&a, Some(0.0), o, q);
        s.rides(rig, iron, t + 0.40, 0.04, on_her.0, on_her.1, Ease::Line, [0.0; 3]);
        s.open(&self.l, 1.0, 0.25, Ease::Out);
        self.l.t = self.l.t.max(t + 0.5);
        { let mut h = self.l; s.by(&mut h, t + 1.3, 0.7, Spot::At(self.on(V(-0.42, 1.55, 0.50))), Ease::Out, [0.0; 3]); self.l = h; }
        if ask.helped || ask.nobody { self.r.t = self.r.t.max(t + 0.6); s.open(&self.r, 1.0, 0.2, Ease::Out); { let mut h = self.r; s.by(&mut h, t + 1.5, 0.7, Spot::At(self.on(V(0.65, 1.6, 0.45))), Ease::Out, [0.0; 3]); self.r = h; } }
        // ---- fourteen, twenty, twenty-five, thirty
        let from = ((t + 0.6 - self.t0) / beats(1.0)).ceil().clamp(8.0, 19.0);
        let by = *s.dice.pick(&[[0.0f32, 0.333, 0.667, 1.0], [0.0, 0.5, 0.7, 1.0], [0.0, 0.2, 0.75, 1.0]]);
        for (i, kg) in [14.0f32, 20.0, 25.0, 30.0].into_iter().enumerate() {
            let t = self.b(from + (25.0 - from) * by[i]);
            self.kilos(s, t, 0.6, kg);
            s.shuts(a.limb, t - 0.1, 0.7, 66.0 + 7.0 * i as f32, 46.0 + 5.0 * i as f32, Ease::Soft);
            if i == 1 { s.say(t + 0.7, Voice::Head, "another five"); }
            if i == 2 && !ask.nobody { s.say(t + 0.6, Voice::Victim, "harder"); }
        }
        // ---- a pin through fist and iron
        let (nail, ng) = (self.id("nail"), bar(0.030));
        { let mut h = self.r; s.fetches(rig, &mut h, nail, ng, made_at(rig, nail), self.b(20.2), 1.3, "arm.mill.take"); self.r = h; }
        let hit = Affine3A::from_translation(self.on(wr + V(-0.082 * k, 0.104 * k, 0.0)));
        let up = |d: f32| Affine3A::from_translation(Vec3::Y * d) * hit;
        { let mut h = self.r; s.carries(rig, &mut h, ng, up(0.52), self.b(21.8), 1.4, Ease::Soft, [0.0, 0.1, 0.0]); self.r = h; }
        // (lower and lower. And sometimes the first blow does not go through: the iron has something against it)
        let bounces = s.dice.chance(0.5);
        for i in 0..4 {
            let t = self.b(23.0 + i as f32);
            s.cue(t, What::Dread(0.12));
            if i < 3 || !bounces { let mut h = self.r; s.carries(rig, &mut h, ng, up(0.46 - 0.06 * i as f32), t, 0.35, Ease::Notch(2), [0.0; 3]); self.r = h; continue; }
            { let mut h = self.r; s.carries(rig, &mut h, ng, up(0.010), t, 0.13, Ease::In, [0.0; 3]); self.r = h; }
            { let mut h = self.r; s.carries(rig, &mut h, ng, up(0.30), t + 0.36, 0.30, Ease::Out, [0.0; 3]); self.r = h; }
            let p = self.q.on((wr + V(-0.082 * k, 0.05, 0.0)).into());
            s.sound(t, "arm.mill.knock", p, 0.45, 1.5);
            s.fx(t, 0.14, Fx::Sparks, p, [0.3, 1.0, -0.2], 0.4);
            s.cue(t, What::Hurt(0.2));
            s.go(self.needle, Dof::RZ, t, 0.08, needle(33.0), Ease::Hit);
            s.go(self.needle, Dof::RZ, t + 0.10, 0.5, needle(29.0), Ease::Soft);
        }
        if !ask.nobody { s.sees(0, self.b(22.0), Some(Spot::On(nail, Vec3::ZERO))); }
        let blow = self.b(27.0);
        { let mut h = self.r; s.carries(rig, &mut h, ng, up(0.40), blow - 0.18, 0.4, Ease::Out, [0.0; 3]); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, ng, hit, blow, 0.14, Ease::In, [0.0; 3]); self.r = h; }
        let here = self.q.on(wr.into());
        s.sound(blow, "arm.mill.blow", here, 1.0, 1.1);
        s.sound(blow + 0.03, "arm.mill.pinned", here, 0.7, 0.8);
        s.cue(blow, What::Jolt(0.18));
        s.cue(blow, What::Hurt(0.8));
        s.fx(blow, 0.2, Fx::Sparks, here, [0.0, 1.0, 0.0], 0.8);
        s.go(self.needle, Dof::RZ, blow, 0.08, needle(34.0), Ease::Hit);
        s.go(self.needle, Dof::RZ, blow + 0.1, 0.9, needle(30.0), Ease::Soft);
        self.stays(s, nail, blow, hit, &a, Some(0.0));
        if !ask.nobody { s.say(blow + 0.3, Voice::Victim, "pinned"); s.fight(0, blow, 0.05, 0.9); s.fight(0, blow + 1.2, 1.5, 0.3); }
        s.open(&self.r, 1.0, 0.2, Ease::Out);
        { let mut h = self.r; s.wait(&mut h, 0.3); self.r = h; }
        // ---- the leads: it is drawn from her by a hand's breadth, and six are bitten through, one a beat
        let part = self.b(29.4);
        let off = self.b(35.0);
        let away = wr + V(-0.17, 0.0, 0.0);
        if !a.loose {
            let hold = Spot::limb(a.wrist(), [0.0, 0.10 * k, 0.0]);
            s.point(&self.l, Way::Dir(V(0.30, -0.88, -0.36).normalize()), 0.8);
            { let mut h = self.l; s.by(&mut h, self.b(28.9), 1.2, hold, Ease::Soft, [0.0; 3]); self.l = h; }
            s.open(&self.l, GRIP, 0.2, Ease::Hit);
            self.takes_snips(s, self.b(28.9));
            s.bends(a.limb, ELBOW, part - 0.02, 0.01, Some(self.elbow_at(a.side, wr)), Ease::Line);
            s.deed(part, Deed::Loose(a.part, a.n));
            s.sound(part, "arm.mill.joint", Spot::limb(a.shoulder(), [0.0; 3]), 0.7, 0.9);
            s.cue(part, What::Hurt(0.6));
            for i in 0..2 { self.drawn(s, i, part, &a, (Spot::limb(a.shoulder(), [0.0; 3]), Quat::from_rotation_x(PI) * Quat::from_rotation_y(0.5 * i as f32))); }
        }
        let gone = Arm { loose: true, ..a };
        // (what is in the hand goes with the thing from here on)
        { let (p, tq) = parts(WHERE.with(|w| w.get()[a.side]).inverse() * Affine3A::from_translation(-self.q.at) * hit); let q2 = self.at_wrist(&gone, None, p, tq); s.rides(rig, nail, part, 0.02, q2.0, q2.1, Ease::Line, [0.0; 3]); let q3 = self.at_wrist(&gone, None, o, q); s.rides(rig, iron, part, 0.02, q3.0, q3.1, Ease::Line, [0.0; 3]); }
        s.bends(a.limb, ELBOW, part, 0.6, Some(0.0), Ease::Soft);
        self.lay(s, &gone, part, 0.6, turned(a.side, away, x, Vec3::Y), Ease::Snap, [0.0; 3]);
        let mid = Spot::Thing(a.n, Vec3::NEG_Y * (self.u + self.f - 0.10 * k));
        { let mut h = self.l; s.by(&mut h, part + 0.02, 0.02, mid, Ease::Line, [0.0; 3]); self.l = h; }
        if !a.loose {
            let gap = self.q.on((away + V(self.u + self.f + 0.05, 0.05, 0.0)).into());
            let mut order = [(0usize, 0usize), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)];
            s.dice.shuffle(&mut order);
            for (n, (i, j)) in order.into_iter().enumerate() { let t = self.b(30.0 + n as f32); self.bites(s, t, beats(1.0) - 0.25, i, j, gap); self.twitches(s, &a, t + 0.03, 87.0); }
            s.deed(off + 0.05, Deed::Off(a.part, a.n));
            for e in ["end.a0", "end.a1"] { s.shown(self.id(e), off + 1.2, 0.1, false); }
            if !ask.nobody { s.sees(0, off + 0.2, Some(Spot::thing(a.n))); s.say(off + 0.4, Voice::Victim, "it won't open"); s.say(off + 2.2, Voice::Head, "no"); }
            self.snips_back(s, self.b(36.8));
        }
        // ---- and it is laid as it will lie from now on
        self.lay(s, &gone, self.b(36.0), beats(2.0), self.rests_at(&a), Ease::Soft, [0.0, 0.10, 0.0]);
        for (j, d) in lies(self.kind).bend.into_iter().enumerate() { s.bends(a.limb, j, self.b(36.0), 0.6, Some(d), Ease::Soft); }
        { let mut h = self.l; s.wait(&mut h, 0.0); self.l = h; }
        { let mut h = self.l; s.by(&mut h, self.b(38.0), beats(2.0), mid, Ease::Line, [0.0; 3]); self.l = h; }
        s.open(&self.l, 1.0, 0.2, Ease::Out);
        let end = self.b(39.4);
        self.made(s, end, &[a.n]);
        for b in ["nail", "iron"] { self.given(s, self.id(b), end + 0.05); }
        for b in ["end.b0", "end.b1"] { s.shown(self.id(b), end + 0.05, 0.05, false); }
        self.bows(s, self.b(28.4), 1.2, V(0.26, 1.86, -0.10), self.on(V(-0.60, 1.3, 0.0)), 1.0);
        self.bows(s, self.b(35.6), 1.2, V(0.16, 1.80, -0.14), self.on(V(-0.60, 1.3, 0.0)), 1.1);
        if !ask.nobody { bides(s, &self.q, self.j, self.q.temper, self.b(37.4), end, Spot::thing(a.n), Spot::On(rig.arms[self.l.arm].tool, Vec3::ZERO), [a.side == 1, a.side == 0]); }
        let lean = self.q.leans(a.side, wr).0;
        if !a.loose { self.wrong(s, &[Gap::at_the_arm(t + 1.6, self.b(26.4), a.side, wr, lean), Gap { hands: [a.side == 1, a.side == 0], leans: lean, trunk: false, ..Gap::new(self.b(30.0), self.b(37.0)) }], 2); }
        end
    }

    /// *Hold it up to the light.* For a stitch: a needle between finger and thumb. In the end it takes a stitch by itself.
    fn pinch(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        let v = { let m = self.meant(); self.arms(s, &m[..1], Share::Hand, 0.0) };
        let a = v[0];
        s.work = Some(a.n);
        self.off_the_belt(s, &v);
        let sg = a.sign();
        // ---- the needle is held up to her
        let (needle_, g) = (self.id("sewing"), held([0.0, 0.050, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]));
        { let mut h = self.l; s.fetches(rig, &mut h, needle_, g, made_at(rig, needle_), self.b(1.4), 1.6, "arm.mill.glint"); self.l = h; }
        let wr = V(0.05, 1.000, -0.09 * sg);
        let up = V(0.94, -0.34, 0.0).normalize();
        let palm = V(0.0, 0.0, 1.0) * sg;
        let h = turned(a.side, wr, up, palm);
        // (between the ends of her fingers and her thumb, pointing on the way they do)
        let pinched = Affine3A::from_translation(self.q.at) * h * Affine3A::from_rotation_translation(Quat::from_rotation_z(-sg * 0.45), V(-0.062 * k * sg, -0.115 * k, -0.018 * k));
        { let mut h = self.l; s.carries(rig, &mut h, held([0.0, 0.050, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]), Affine3A::from_translation(self.on(V(-0.14, 1.16, 0.0))) * Affine3A::from_rotation_z(0.5), self.b(3.6), 1.6, Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
        let ask = self.asks_her(s, 4.0, 12.0, ["to the light", "to the light, again", "to the light, last"]);
        s.sees(0, self.b(3.0), Some(Spot::On(needle_, Vec3::ZERO)));
        let long = if ask.helped || ask.nobody { 1.6 } else { 1.1 };
        if ask.helped || ask.nobody { self.helps(s, &a, ask.t, long, wr, up); }
        for (j, d) in [(WRIST, -10.0), (FINGERS, 30.0), (THUMB, 20.0)] { s.bends(a.limb, j, ask.t, 0.6, Some(d), Ease::Soft); }
        self.goes_to(s, &a, ask.t, long, wr, up, palm, Ease::Soft, [0.0, 0.05, 0.0]);
        self.wrist_is(&a, wr, up, palm);
        let there = ask.t + long;
        let (tip, way, roll) = crate::phrases::tool_for(rig, self.l.arm, g, pinched * Affine3A::from_rotation_z(sg * 0.2));
        let _ = roll;
        s.point(&self.l, Way::Dir(way), 0.8);
        { let mut h = self.l; s.by(&mut h, there + 0.25, 0.7, Spot::At(tip), Ease::Soft, [0.0; 3]); self.l = h; }
        s.shuts(a.limb, there + 0.1, 0.35, 48.0, 46.0, Ease::Soft);
        s.bends(a.limb, WRIST, there + 0.3, 0.6, Some(-35.0), Ease::Soft);
        let (o, q) = (V(-0.062 * k * sg, -0.115 * k, -0.018 * k), Quat::from_rotation_z(-sg * 0.45));
        // (in the hand, not on the arm: it goes with whatever the wrist does)
        let in_hand = |s: &mut Score, w: &Work, t: f32, deg: f32, thing: bool| if thing || a.loose { let f = Quat::from_rotation_z((-sg * deg).to_radians()); s.rides(rig, needle_, t, 0.04, Spot::Thing(a.n, f * o), f * q, Ease::Soft, [0.0; 3]); let _ = w; } else { s.rides(rig, needle_, t, 0.08, Spot::Limb(a.wrist(), o), q, Ease::Soft, [0.0; 3]); };
        in_hand(s, self, there + 0.35, -10.0, false);
        s.sound(there + 0.4, "arm.mill.glint", self.q.on(wr.into()), 0.4, 1.2);
        s.open(&self.l, 0.8, 0.2, Ease::Out);
        self.l.t = self.l.t.max(there + 0.5);
        { let mut h = self.l; s.by(&mut h, there + 1.3, 0.7, Spot::At(self.on(V(-0.40, 1.65, 0.45))), Ease::Out, [0.0; 3]); self.l = h; }
        self.kilos(s, there + 0.4, 0.3, 2.0);
        if !ask.nobody { s.say(there + 0.9, Voice::Victim, "threads it"); }
        // ---- a thread is drawn through it, three pulls, to see whether it holds
        let from = ((there + 1.0 - self.t0) / beats(1.0)).ceil().max(10.0);
        let eye = self.on(wr + V(-0.10, 0.06, 0.02));
        s.point(&self.r, Way::Dir(V(-0.45, -0.80, -0.40).normalize()), 0.8);
        s.open(&self.r, 0.15, 0.3, Ease::Soft);
        if from < 14.6 { let mut h = self.r; s.by(&mut h, self.b(from), 1.2, Spot::At(eye + V(0.02, 0.10, 0.06)), Ease::Soft, [0.0, 0.2, 0.0]); self.r = h; }
        // (whoever had to be asked for long has fewer of them, or none)
        let often = if from < 11.6 { 3 } else if from < 13.1 { 2 } else if from < 14.6 { 1 } else { 0 };
        if often > 0 { for l in 0..6 { s.shown(self.id(&format!("thread.{l}")), self.b(from) - 0.05, 0.10, true); } }
        let pulls = *s.dice.pick(&[[1.0f32, 2.0, 3.0], [1.0, 1.9, 3.1], [0.9, 2.2, 3.05]]);
        for i in 0..often {
            let t = self.b(from + pulls[i as usize]);
            { let mut h = self.r; s.by(&mut h, t, 0.4, Spot::At(eye + V(0.22 + 0.05 * i as f32, 0.26 + 0.03 * i as f32, 0.10)), if i == 2 { Ease::Hit } else { Ease::Snap }, [0.0; 3]); self.r = h; }
            s.sound(t, "arm.mill.thread", Spot::At(eye), 0.45, 0.9 + 0.12 * i as f32);
            self.kilos(s, t, 0.12, 3.0 + 1.5 * i as f32);
            { let mut h = self.r; s.wait(&mut h, 0.15); self.r = h; }
            { let mut h = self.r; s.by(&mut h, t + 0.7, 0.4, Spot::At(eye + V(0.04, 0.11, 0.06)), Ease::Soft, [0.0; 3]); self.r = h; }
        }
        if often > 0 { s.say(self.b(from + often as f32 + 0.4), Voice::Head, "it holds"); }
        let last = self.b(from + often as f32 + 0.8);
        for l in 0..6 { s.shown(self.id(&format!("thread.{l}")), last, 0.15, false); }
        // ---- pinned
        let blow = self.b(21.0);
        let face = Affine3A::from_translation(self.on(wr + V(-0.02, 0.040 * k, 0.0)));
        self.strikes(s, self.b((from + if often > 0 { often as f32 + 3.7 } else { 3.1 }).clamp(18.0, 19.8)), blow, face, None, &a, Some(-35.0));
        s.say(blow + 1.0, Voice::Head, "keep it so");
        // ---- the leads, two of them, at the forearm
        let cut = self.b(24.0);
        self.takes_snips(s, self.b(22.6) + 0.55);
        if !a.loose {
            let (seam, _) = self.seam(&a, wr);
            round_an_arm(s, rig, &self.l, 0.8, self.on(wr + up * 0.05 * k), V(0.30, -0.85, -0.42), up);
            { let mut h = self.l; s.by(&mut h, self.b(23.0), 1.4, Spot::limb(a.wrist(), [0.0, 0.05 * k, 0.0]), Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
            s.open(&self.l, GRIP, 0.2, Ease::Hit);
            self.bites(s, cut, beats(0.4), 0, 0, self.q.on((seam + V(0.0, 0.02, 0.0)).into()));
            s.deed(cut + 0.02, Deed::Off(a.part, a.n));
            s.shown(self.id("end.b0"), cut, 0.05, true);
            s.rides(rig, self.id("end.b0"), 0.0, 0.0, Spot::Thing(a.n, Vec3::Y * 0.115 * k), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        }
        let gone = Arm { loose: true, ..a };
        in_hand(s, self, cut, -35.0, true);
        for i in 0..5 { let b = self.id(&format!("pin{i}")); self.stays(s, b, cut, face * Affine3A::from_translation(V(0.0, 0.004, -0.036 + 0.018 * i as f32)), &gone, None); }
        if !ask.nobody { s.say(cut + 0.4, Voice::Victim, "off"); s.sees(0, cut + 0.1, Some(Spot::thing(a.n))); }
        // ---- it is stood on the cloth; and takes a stitch by itself
        let stands = self.rests_at(&a);
        self.lay(s, &gone, cut + 0.25, beats(1.5), stands, Ease::Soft, [0.0, 0.08, 0.0]);
        { let mut h = self.l; s.wait(&mut h, 0.2); self.l = h; }
        { let mut h = self.l; s.by(&mut h, cut + 0.25 + beats(1.5), beats(1.5), Spot::Thing(a.n, V(0.0, 0.05 * k, 0.0)), Ease::Line, [0.0; 3]); self.l = h; }
        s.open(&self.l, 1.0, 0.2, Ease::Out);
        { let mut h = self.l; s.by(&mut h, self.b(26.6), 0.6, Spot::At(self.on(V(-0.45, 1.50, 0.45))), Ease::Out, [0.0; 3]); self.l = h; }
        self.snips_back(s, self.b(26.0));
        // (four of them; and nobody could say where it is going)
        let (stitches, z) = (*s.dice.pick(&[[27.0f32, 28.5, 29.5, 30.2], [27.0, 27.9, 29.3, 30.2], [27.0, 28.2, 28.95, 30.1]]), s.dice.sign() * s.dice.range(0.008, 0.020));
        for (i, n) in stitches.into_iter().enumerate() {
            let t = self.b(n);
            let step = Affine3A::from_translation(V(-0.022 * i as f32, 0.0, z * i as f32));
            self.lay(s, &gone, t - 0.22, 0.22, step * Affine3A::from_translation(V(0.0, -0.030, 0.0)) * stands, if i == 0 { Ease::Hit } else { Ease::Snap }, [0.0; 3]);
            for (u, long, deg) in [(t - 0.20, 0.20, -8.0f32), (t + 0.10, 0.35, -35.0)] { s.bends(a.limb, WRIST, u, long, Some(deg), Ease::Soft); in_hand(s, self, u + long * 0.5, deg, true); }
            self.lay(s, &gone, t + 0.10, 0.32, Affine3A::from_translation(V(-0.022, 0.0, z)) * step * stands, Ease::Soft, [0.0, 0.03, 0.0]);
            s.sound(t, "arm.mill.needle", self.q.on([-0.17, 0.80, 0.0]), 0.5, 1.0 + 0.05 * i as f32);
            s.sound(t + 0.25, "arm.mill.thread", self.q.on([-0.17, 0.85, 0.0]), 0.25, 1.3);
        }
        if !ask.nobody { s.say(self.b(27.5), Voice::Victim, "it goes on"); s.cue(self.b(27.2), What::Dread(0.4)); }
        let end = self.b(31.0);
        self.lay(s, &gone, end - 0.3, 0.25, stands, Ease::Soft, [0.0; 3]);
        self.made(s, end, &[a.n]);
        for b in ["pin0", "pin1", "pin2", "pin3", "pin4", "sewing"] { self.given(s, self.id(b), end + 0.05); }
        s.shown(self.id("end.b0"), end + 0.05, 0.05, false);
        let lean = self.q.leans(a.side, wr).0;
        if !a.loose { self.wrong(s, &[Gap::at_the_arm(there + 1.4, self.b(20.6), a.side, wr, lean), Gap { hands: [a.side == 1, a.side == 0], leans: lean, trunk: false, ..Gap::new(cut + 0.8, end) }], 2); }
        self.bows(s, self.b(22.0), 1.2, V(0.28, 1.86, -0.10), self.on(wr), 1.0);
        self.bows(s, self.b(26.4), 1.0, V(0.16, 1.74, -0.16), self.on(V(-0.17, 0.85, 0.0)), 1.1);
        end
    }

    /// *Open. Shut. Open.* For hands that stay on whoever it is: what they are to hold is laid in them, and they do it three times to the word. The third time nobody has said it.
    fn bolt(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        let v: Vec<Arm> = { let m = self.meant(); let m: Vec<usize> = m.into_iter().filter(|i| self.q.arms[*i]).collect(); m.into_iter().map(|side| Arm { side, part: [Part::ArmL, Part::ArmR][side], limb: Limb::On(0, side), n: 0, loose: false, share: Share::All }).collect() };
        // (whoever has no hands has nothing to learn here)
        if v.is_empty() { return self.looks_on(s); }
        let what = match ware(self.kind) { "wireless" => "knob", "burden" => "hasp", "orderly" => "cup", _ => "toggle" };
        let a = v[0];
        let sg = a.sign();
        let wr = V(0.06, 0.835, -0.09 * sg);
        let ask = self.asks_her(s, 1.0, 5.0, ["your hand", "your hand, again", "your hand, last"]);
        for b in &v {
            let w = V(wr.x, wr.y, wr.z * b.sign() * sg);
            if ask.helped && b.side == a.side { self.helps(s, b, ask.t, 1.0, w, Vec3::X); }
            self.goes_to(s, b, ask.t, 1.0, w, Vec3::X, Vec3::Y, Ease::Soft, [0.0, 0.06, 0.0]);
            self.wrist_is(b, w, Vec3::X, Vec3::Y);
            for (j, d) in [(WRIST, 0.0), (FINGERS, 10.0), (THUMB, 6.0)] { s.bends(b.limb, j, ask.t, 0.7, Some(d), Ease::Soft); }
        }
        if ask.helped { s.open(&self.r, 1.0, 0.2, Ease::Out); { let mut h = self.r; s.home(&mut h, 1.0); self.r = h; } }
        // ---- the thing is laid in it
        let b = self.id(what);
        let (g, seat, turn) = match what {
            // (how it is taken up; where in the palm it is, from the wrist as the arm has it; how it lies there)
            "knob" => (held([0.0, -0.040, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]), V(-0.070 * k * sg, -0.090 * k, 0.0), Quat::from_rotation_z(PI * 0.5 * sg)),
            "cup" => (held([0.063, 0.004, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]), V(-0.062 * k * sg, -0.088 * k, 0.0), Quat::from_rotation_x(PI * 0.5)),
            "hasp" => (held([0.0, -0.020, -0.018], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]), V(-0.050 * k * sg, -0.088 * k, 0.0), Quat::from_rotation_z(PI * 0.5 * sg)),
            _ => (held([0.0, 0.090, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]), V(-0.042 * k * sg, -0.084 * k, 0.0), Quat::from_rotation_z(PI * 0.5 * sg) * Quat::from_rotation_y(PI * 0.5)),
        };
        let w = Affine3A::from_translation(self.q.at) * WHERE.with(|q| q.get()[a.side]);
        let in_palm = w * Affine3A::from_rotation_translation(turn, seat);
        { let mut h = self.l; s.fetches(rig, &mut h, b, g, made_at(rig, b), self.b(2.8), 1.7, "arm.mill.take"); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, g, Affine3A::from_translation(V(-0.02, 0.24, 0.06)) * in_palm, self.b(4.8), 1.5, Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, g, in_palm, self.b(6.0), 0.8, Ease::Oil, [0.0; 3]); self.l = h; }
        s.sound(self.b(6.0), "arm.mill.set", self.q.on(wr.into()), 0.4, 1.0);
        let (spot, q) = (Spot::Limb(a.wrist(), seat), turn);
        s.rides(rig, b, self.b(6.2), 0.06, spot, q, Ease::Line, [0.0; 3]);
        s.open(&self.l, 1.0, 0.2, Ease::Out);
        self.l.t = self.l.t.max(self.b(6.4));
        { let mut h = self.l; s.by(&mut h, self.b(7.4), 0.8, Spot::At(self.on(V(-0.48, 1.60, 0.45))), Ease::Out, [0.0; 3]); self.l = h; }
        // ---- open, shut, open. Open, shut, open. And open, shut, open
        let shut = match what { "cup" => 44.0, "knob" => 46.0, _ => 70.0 };
        // (the last word of the third time is the one that nobody says. And sometimes the hand that was not meant has learnt it as well)
        let words = *s.dice.pick(&[[8.0f32, 10.0, 12.0, 16.0, 18.0, 20.0, 24.0, 25.5, 27.0], [8.0, 9.5, 12.0, 15.5, 17.5, 20.0, 23.0, 25.0, 27.0], [8.0, 10.5, 12.0, 16.0, 17.5, 19.0, 23.5, 25.0, 27.0]]);
        let other = 1 - a.side;
        let learns = v.len() == 1 && self.q.arms[other] && s.dice.chance(0.55);
        let slow = s.dice.range(0.55, 1.45);
        for (i, n) in words.into_iter().enumerate() {
            let t = self.b(n);
            let opens = i % 3 != 1;
            let nobody_says = i >= 6;
            if !nobody_says { s.say(t - 0.15, Voice::Head, if opens { "=open" } else { "=shut" }); if self.house == 1 { s.sound(t - 0.1, "arm.mill.tap3", self.q.on([-0.2, 0.8, 0.1]), 0.35, if opens { 1.2 } else { 0.9 }); } }
            // (the first time it is she who does it, a little late; the second time it is quicker than she is; the third time she only looks)
            let late = [0.45, 0.45, 0.40, 0.16, 0.10, 0.06, 0.0, 0.0, 0.0][i] * slow;
            for b in &v {
                let d = if b.side != a.side { 0.10 } else { 0.0 };
                s.shuts(b.limb, t + late + d, if nobody_says { 0.22 } else { 0.40 }, if opens { 6.0 } else { shut }, if opens { 3.0 } else { shut * 0.62 }, if nobody_says { Ease::Snap } else { Ease::Soft });
            }
            if learns && i >= 4 { let d = [0.55, 0.40, 0.22, 0.12, 0.02][i - 4]; s.shuts(Limb::On(0, other), t + d, 0.24, if opens { 5.0 } else { 52.0 }, if opens { 4.0 } else { 30.0 }, Ease::Snap); s.sound(t + d + 0.15, "arm.mill.felt", self.q.wrist(other), 0.22, 1.3); }
            s.sound(if nobody_says { t } else { t + late + 0.2 }, if opens { "arm.mill.finger" } else { "arm.mill.grasp" }, self.q.on(wr.into()), if nobody_says { 0.5 } else { 0.3 }, 1.1);
            self.kilos(s, t + late + 0.1, 0.25, if opens { 0.0 } else { 7.0 + i as f32 });
            if what == "hasp" { s.go(self.id("hasp.leaf"), Dof::RX, t + late + 0.15, 0.2, if opens { -70.0 } else { 0.0 }, Ease::Snap); }
            if what == "knob" && nobody_says { s.bends(a.limb, WRIST, t + 0.3, 0.3, Some(if opens { 0.0 } else { 14.0 }), Ease::Soft); }
        }
        s.say(self.b(13.4), Voice::Head, "good");
        if !ask.nobody {
            s.sees(0, self.b(6.4), Some(Spot::On(b, Vec3::ZERO)));
            s.say(self.b(21.4), Voice::Victim, "quicker than me");
            s.sees(0, self.b(22.4), Some(Spot::On(self.id("tutor"), V(0.0, 0.2, -0.2))));
            s.sees(0, self.b(words[6]) + 0.3, Some(Spot::limb(a.wrist(), [0.0, -0.08, 0.0])));
            if learns { s.sees(0, self.b(27.4), Some(self.q.wrist(other))); }
            s.say(self.b(26.1), Voice::Victim, "nobody said it");
            s.cue(self.b(27.0), What::Dread(0.5));
            for e in 0..2 { s.lid(0, e, self.b(words[7]) + 0.1, 0.2, Some(1.2)); s.lid(0, e, self.b(29.0), 0.4, None); }
        }
        self.bows(s, self.b(22.8), 1.2, V(0.26, 1.80, -0.14), self.on(wr), 1.0);
        self.bows(s, self.b(28.6), 0.9, V(0.24, 1.86, -0.12), self.on(V(-0.60, 1.35, 0.0)), 1.0);
        // ---- a cuff, and four screws. The leads stay on: these hands go with her
        let c = self.id("cuff0");
        let cg = held([-0.052, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        { let mut h = self.r; s.fetches(rig, &mut h, c, cg, made_at(rig, c), self.b(28.4), 1.4, "arm.mill.clip"); self.r = h; }
        let at = self.on(wr + V(0.040 * k, 0.0, 0.0));
        let x = |d: f32| stood(at + Vec3::Y * d, Vec3::X, DOWN);
        { let mut h = self.r; s.carries(rig, &mut h, cg, x(0.14), self.b(29.4), 0.9, Ease::Soft, [0.0, 0.1, 0.0]); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, cg, x(0.0), self.b(29.8), 0.3, Ease::Oil, [0.0; 3]); self.r = h; }
        self.stays(s, c, self.b(29.85), x(0.0), &Arm { share: Share::Hand, ..a }, Some(0.0));
        s.go(self.id("cuff0.jaw"), Dof::RY, self.b(29.9), 0.16, 0.0, Ease::Hit);
        s.sound(self.b(30.0), "arm.mill.cuff", Spot::At(at), 0.7, 1.05);
        let mut holes = [0usize, 1, 2, 3];
        s.dice.shuffle(&mut holes);
        for (n, i) in [30.0f32, 31.4, 32.6, 34.0].into_iter().zip(holes) {
            let t = self.b(n);
            let p = Spot::At(at + V(if i % 2 == 0 { -0.02 } else { 0.02 }, 0.060, if i < 2 { -0.014 } else { 0.014 }));
            { let mut h = self.r; s.by(&mut h, t - 0.05, 0.35, p, Ease::Hit, [0.0, 0.03, 0.0]); self.r = h; }
            let roll = s.rolled_to(self.r.arm);
            for q in 0..2 { s.roll(&Hand { arm: self.r.arm, t: t + 0.42 * q as f32 }, roll + 70.0, 0.24, Ease::Snap); s.roll(&Hand { arm: self.r.arm, t: t + 0.42 * q as f32 + 0.25 }, roll, 0.16, Ease::Soft); s.sound(t + 0.42 * q as f32, "arm.mill.screw", p, 0.55, 1.0 + 0.05 * i as f32); }
            s.cue(t, What::Hurt(0.25));
            { let mut h = self.r; s.wait(&mut h, 0.8); self.r = h; }
        }
        s.open(&self.r, 1.0, 0.2, Ease::Out);
        // ---- what it held is taken out of it again; and it goes on
        s.point(&self.l, Way::Dir(V(0.0, -1.0, 0.0)), 0.7);
        s.open(&self.l, 1.0, 0.3, Ease::Out);
        { let mut h = self.l; s.carries(rig, &mut h, g, Affine3A::from_translation(Vec3::Y * 0.12) * in_palm, self.b(34.2), 1.0, Ease::Soft, [0.0; 3]); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, g, in_palm, self.b(34.8), 0.4, Ease::Oil, [0.0; 3]); self.l = h; }
        s.holds(rig, self.l.arm, b, g, self.b(34.9));
        s.open(&self.l, 0.12, 0.15, Ease::Hit);
        { let mut h = self.l; s.puts_back(rig, &mut h, b, g, made_at(rig, b), self.b(37.0), 1.7, "arm.mill.set"); self.l = h; }
        // (it does not mind how often)
        let goes_on = *s.dice.pick(&[[35.4f32, 36.2, 37.0, 37.8], [35.4, 35.9, 36.9, 37.8], [35.4, 36.4, 36.9, 37.8]]);
        for (i, n) in goes_on.into_iter().enumerate() { for q in &v { s.shuts(q.limb, self.b(n), 0.25, if i % 2 == 0 { shut } else { 6.0 }, if i % 2 == 0 { shut * 0.6 } else { 3.0 }, Ease::Snap); } s.sound(self.b(n) + 0.1, "arm.mill.finger", self.q.on(wr.into()), 0.35, 1.0); }
        if !ask.nobody { s.say(self.b(36.4), Voice::Victim, "it goes on"); }
        let end = self.b(37.8);
        // (the hand that learns it too has no time for anything else)
        let free = |side: usize| v.len() == 1 && side != a.side && !learns;
        let gap = |a0: f32, b0: f32| Gap { hands: [free(0), free(1)], held: if v.len() == 1 { Some((a.side, wr)) } else { None }, leans: self.q.leans(a.side, wr).0, trunk: false, ..Gap::new(a0, b0) };
        let wrong = self.wrong(s, &[gap(self.b(6.6), self.b(15.2)), gap(self.b(28.2), self.b(36.0))], 2);
        if !ask.nobody { bides_between(s, &self.q, self.j, self.q.temper, self.b(7.4), self.b(21.8), Spot::limb(a.wrist(), [0.0, -0.08, 0.0]), Spot::On(self.id("tutor"), V(0.0, 0.2, -0.2)), [free(0), free(1)], &wrong); }
        s.deed(end + 0.03, Deed::Serve(self.stop()));
        self.given(s, c, end + 0.10);
        s.go(self.id("cuff0.jaw"), Dof::RY, end + 1.0, 0.05, 96.0, Ease::Line);
        end + 0.3
    }

    /// *Would you mind the draught.* For a lantern: her two hands come round a candle, as anybody's would; and are kept so.
    fn shelter(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        let v = self.arms(s, &[1, 0], Share::Hand, 0.0);
        s.work = Some(v[0].n);
        self.off_the_belt(s, &v);
        let c = V(-0.17, 0.787, 0.0);
        // ---- a candle is set before her, alight
        let (candle, flame) = (self.id("candle"), self.id("flame"));
        let cg = held([0.0, 0.036, 0.120], [0.0, -0.62, -0.78], [-1.0, 0.0, 0.0]);
        // (where the hands had to be brought first, everything of this comes later)
        let late = v[0].loose;
        let start = if late { self.b(2.1) } else { beats(5.4) };
        { let mut h = self.l; s.fetches(rig, &mut h, candle, cg, made_at(rig, candle), start, 1.4, "arm.mill.take"); self.l = h; }
        s.shown(flame, start + 0.3, 0.2, true);
        s.sound(start + 0.3, "arm.mill.strike", Spot::On(candle, Vec3::ZERO), 0.45, 1.3);
        { let mut h = self.l; s.carries(rig, &mut h, cg, Affine3A::from_translation(self.on(c + V(0.0, 0.20, 0.06))), self.b(1.2).max(start + 1.4), 1.5, Ease::Soft, [0.1, 0.1, 0.0]); self.l = h; }
        let set = self.b(2.2).max(start + 1.9);
        { let mut h = self.l; s.carries(rig, &mut h, cg, Affine3A::from_translation(self.on(c)), set, 0.5, Ease::Oil, [0.0; 3]); self.l = h; }
        s.rides(rig, candle, set, 0.05, Spot::On(self.q.root, c), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.sound(set, "arm.mill.set", self.q.on(c.into()), 0.4, 1.1);
        s.open(&self.l, 1.0, 0.2, Ease::Out);
        { let mut h = self.l; s.wait(&mut h, 0.1); self.l = h; }
        s.sees(0, set - 0.6, Some(Spot::On(flame, Vec3::ZERO)));
        // ---- and a bellows breathes on it, from behind
        let (bel, bag, lid) = (self.id("bellows"), self.id("bellows.bag"), self.id("bellows.lid"));
        let bg = held([0.0, 0.092, 0.088], [0.0, -0.80, -0.60], [-1.0, 0.0, 0.0]);
        { let mut h = self.l; s.fetches(rig, &mut h, bel, bg, made_at(rig, bel), self.b(if late { 5.3 } else { 3.8 }), 1.2, "arm.mill.take"); self.l = h; }
        let blows = Affine3A::from_translation(self.on(c + V(-0.06, 0.155, 0.36))) * Affine3A::from_rotation_y(-0.16);
        { let mut h = self.l; s.carries(rig, &mut h, bg, blows, self.b(if late { 6.5 } else { 5.0 }), 1.2, Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
        for b in [bag, lid] { s.mine(b); }
        let hub = Spot::On(flame, Vec3::ZERO);
        let puff = |s: &mut Score, t: f32, much: f32| {
            s.go(bag, Dof::Long, t - 0.55, 0.5, 0.45, Ease::Soft);
            s.go(lid, Dof::Y, t - 0.55, 0.5, 0.032, Ease::Soft);
            s.go(bag, Dof::Long, t, 0.45, -0.25 * much, Ease::Out);
            s.go(lid, Dof::Y, t, 0.45, -0.018 * much, Ease::Out);
            s.sound(t, "arm.mill.breath", Spot::On(bel, Vec3::ZERO), 0.35 + 0.3 * much, 1.1);
        };
        // (it leans away from it, and grows small, and comes up again; and once there are hands round it, it stands)
        let ask_from = 6.0;
        let mut n = if late { 7.0 } else { 5.0 };
        while n < 26.0 {
            let t = self.b(n);
            let much = s.dice.range(0.55, 0.95);
            puff(s, t, much);
            n += if n < 12.0 { 2.0 } else { 3.0 };
        }
        let ask = self.asks_her(s, ask_from, 17.5, ["the draught", "the draught, again", "the draught, last"]);
        let mut t = self.b(5.0);
        while t < self.b(26.0) {
            let calm = ((t - ask.t - 0.8) / 1.0).clamp(0.0, 1.0);
            let much = (1.0 - 0.85 * calm) * s.dice.range(0.6, 1.0);
            s.go(flame, Dof::RX, t + 0.10, 0.16, -46.0 * much, Ease::Out);
            s.go(flame, Dof::Size, t + 0.10, 0.16, -0.40 * much, Ease::Out);
            s.go(flame, Dof::RX, t + 0.45, 0.4, 8.0 * much, Ease::Soft);
            s.go(flame, Dof::Size, t + 0.45, 0.4, 0.06, Ease::Soft);
            t += beats(if t < self.b(12.0) { 2.0 } else { 3.0 });
        }
        // (and once it is down to a bead, and everybody holds their breath, whoever has one)
        if s.dice.chance(0.5) {
            let u = self.b(*s.dice.pick(&[7.0f32, 9.0])) + 1.15;
            if u + 0.9 < ask.t {
                s.go(flame, Dof::Size, u, 0.10, -0.90, Ease::In);
                s.go(flame, Dof::Size, u + 0.55, 0.30, 0.10, Ease::Soft);
                s.sound(u, "arm.mill.hush", hub, 0.30, 1.4);
                s.fx(u + 0.05, 0.8, Fx::Smoke, self.q.on((c + V(0.0, 0.10, 0.0)).into()), [0.0, 1.0, 0.0], 0.12);
            }
        }
        // ---- her hands come over the table and round it, heel to heel. Nobody has told them how
        let at = |a: &Arm, open: f32| c + V(0.105 * k, 0.090 + 0.012 * k, (0.052 * k + open) * -a.sign());
        let palm = |a: &Arm| V(0.0, 0.0, 1.0) * a.sign();
        let made_to = ask.helped || ask.nobody;
        if made_to { let to: Vec<Vec3> = v.iter().map(|a| at(a, 0.0)).collect(); self.gathers(s, &v, ask.t, 1.6, &to); }
        for (i, a) in v.iter().enumerate() {
            let t = ask.t + if made_to { 0.06 } else { 0.22 } * i as f32;
            let long = if made_to { 1.5 } else { 1.05 };
            for (j, d) in [(WRIST, 8.0), (FINGERS, 16.0), (THUMB, 10.0)] { s.bends(a.limb, j, t, 0.6, Some(d), Ease::Soft); }
            self.goes_to(s, a, t, long * 0.75, at(a, 0.09), Vec3::X, palm(a), Ease::Soft, [0.0, 0.07, 0.0]);
            self.goes_to(s, a, t + long * 0.75, long * 0.5, at(a, 0.0), Vec3::X, palm(a), Ease::Soft, [0.0; 3]);
            self.wrist_is(a, at(a, 0.0), Vec3::X, palm(a));
            s.bends(a.limb, FINGERS, t + long, 0.6, Some(38.0), Ease::Soft);
            s.bends(a.limb, THUMB, t + long, 0.6, Some(20.0), Ease::Soft);
        }
        if ask.helped || ask.nobody { let t = ask.t + 2.3; s.open(&self.r, 1.0, 0.2, Ease::Out); { let mut h = self.r; s.by(&mut h, t + 0.5, 0.6, Spot::At(self.on(V(0.62, 1.6, 0.45))), Ease::Out, [0.0; 3]); self.r = h; } }
        s.say(ask.t + 2.6, Voice::Head, "how kind");
        if !ask.nobody { s.say(ask.t + 3.6, Voice::Victim, "warm"); }
        self.kilos(s, ask.t + 1.6, 0.6, 3.0);
        // ---- five pins, through the heels, one a beat: the hand at the fire has the pad there, and puts one finger down after the other
        let (pad, pg) = (self.id("pad"), bar(0.135));
        let lead = v[0];
        let face = Affine3A::from_translation(self.on(c + V(0.105 * k, 0.090 + 0.060 * k, 0.0)));
        { let mut h = self.r; s.fetches(rig, &mut h, pad, pg, made_at(rig, pad), self.b(18.2).max(ask.t + 3.4), 1.3, "arm.mill.take"); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, pg, Affine3A::from_translation(Vec3::Y * 0.34) * face, self.b(19.6).max(ask.t + 4.6), 1.3, Ease::Soft, [0.0, 0.1, 0.0]); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, pg, Affine3A::from_translation(Vec3::Y * 0.085) * face, self.b(20.6).max(ask.t + 5.2), 0.6, Ease::Stalk, [0.0; 3]); self.r = h; }
        // (from the one side, from the other, from the middle, from without; and one of them may want two blows)
        let order = *s.dice.pick(&[[0usize, 1, 2, 3, 4], [4, 3, 2, 1, 0], [2, 1, 3, 0, 4], [0, 4, 1, 3, 2]]);
        let twice = if s.dice.chance(0.45) { 1 + s.dice.below(4) } else { 9 };
        for (n, i) in order.into_iter().enumerate() {
            let t = self.b(21.0 + n as f32);
            if n == twice {
                let f = self.id(&format!("r.f{i}"));
                let u = t - 0.62;
                s.go(f, Dof::RX, u - 0.05, 0.06, -12.0, Ease::Hit);
                s.go(f, Dof::RX, u + 0.10, 0.12, 0.0, Ease::Out);
                s.sound(u, "arm.mill.tap", self.q.on((c + V(0.105 * k, 0.10, 0.0)).into()), 0.45, 0.8);
                s.cue(u, What::Hurt(0.2));
            }
            let pin = self.id(&format!("pin{i}"));
            let f = self.id(&format!("r.f{i}"));
            s.go(f, Dof::RX, t - 0.30, 0.22, 24.0, Ease::Soft);
            s.go(f, Dof::RX, t - 0.05, 0.06, -26.0, Ease::Hit);
            s.go(f, Dof::RX, t + 0.35, 0.3, 0.0, Ease::Soft);
            s.go(pin, Dof::Y, t - 0.04, 0.05, -0.085, Ease::Hit);
            // (it is in both of them now; it goes with the first)
            self.stays(s, pin, t + 0.03, face * Affine3A::from_translation(V(0.0, 0.085, -0.036 + 0.018 * i as f32)), &lead, Some(8.0));
            let here = self.q.on((c + V(0.105 * k, 0.10, 0.0)).into());
            s.sound(t, "arm.mill.pin", here, 0.8, 0.9 + 0.05 * n as f32);
            s.cue(t, What::Hurt(0.35));
            for a in &v { self.twitches(s, a, t + 0.02, 38.0); }
        }
        { let mut h = self.r; s.wait(&mut h, 0.2); self.r = h; }
        self.r.t = self.r.t.max(self.b(25.4));
        { let mut h = self.r; s.carries(rig, &mut h, pg, Affine3A::from_translation(Vec3::Y * 0.36) * face, self.b(26.0), 0.6, Ease::Soft, [0.0; 3]); self.r = h; }
        { let mut h = self.r; s.puts_back(rig, &mut h, pad, pg, made_at(rig, pad), self.b(27.4), 1.2, "arm.mill.set"); self.r = h; }
        if !ask.nobody { s.say(self.b(22.4), Voice::Victim, "pinned"); }
        // ---- the candle is blown out; and the hands go on
        let out = self.b(27.0);
        s.go(bag, Dof::Long, out - 1.1, 1.0, 0.75, Ease::Soft);
        s.go(lid, Dof::Y, out - 1.1, 1.0, 0.052, Ease::Soft);
        s.go(bag, Dof::Long, out - 0.05, 0.22, -0.45, Ease::Hit);
        s.go(lid, Dof::Y, out - 0.05, 0.22, -0.030, Ease::Hit);
        s.go(flame, Dof::RX, out, 0.10, -70.0, Ease::Out);
        s.go(flame, Dof::Size, out, 0.14, GONE - 1.0, Ease::In);
        s.sound(out - 0.02, "arm.mill.hush", hub, 0.8, 0.9);
        s.fx(out + 0.1, 2.4, Fx::Steam, self.q.on((c + V(0.0, 0.10, 0.0)).into()), [0.0, 1.0, 0.0], 0.15);
        s.go(self.needle, Dof::RZ, out + 0.2, 0.8, needle(5.0), Ease::Soft);
        s.say(out + 1.2, Voice::Head, "keep it so");
        if !ask.nobody { s.say(out + 2.6, Voice::Victim, "it is out"); s.cue(out, What::Dread(0.4)); }
        s.go(bag, Dof::Long, out + 1.0, 0.8, 0.0, Ease::Soft);
        s.go(lid, Dof::Y, out + 1.0, 0.8, 0.0, Ease::Soft);
        { let mut h = self.l; s.puts_back(rig, &mut h, bel, bg, made_at(rig, bel), self.b(29.2), 1.4, "arm.mill.set"); self.l = h; }
        // ---- the wrists part, first the one, then the other
        self.takes_snips(s, self.b(28.9));
        let cuts = if v.len() == 2 && s.dice.chance(0.5) { [self.b(33.4), self.b(30.0)] } else { [self.b(30.0), self.b(33.4)] };
        let mut both: Vec<(usize, &Arm)> = v.iter().enumerate().collect();
        both.sort_by(|x, y| cuts[x.0].total_cmp(&cuts[y.0]));
        for (i, a) in both {
            if a.loose { continue; }
            let (seam, _) = self.seam(a, at(a, 0.0));
            for j in 0..2 { self.bites(s, cuts[i] + beats(j as f32), beats(1.0) - 0.25, i, j, self.q.on((seam + V(0.0, 0.025 - 0.01 * j as f32, 0.0)).into())); }
            let t = cuts[i] + beats(1.0) + 0.03;
            s.deed(t, Deed::Off(a.part, a.n));
            if i == 0 { for p in 0..5 { self.stays(s, self.id(&format!("pin{p}")), t, face * Affine3A::from_translation(V(0.0, 0.085, -0.036 + 0.018 * p as f32)), &Arm { loose: true, ..lead }, None); } }
            s.shown(self.id(&format!("end.b{i}")), t, 0.05, true);
            s.rides(rig, self.id(&format!("end.b{i}")), 0.0, 0.0, Spot::Thing(a.n, Vec3::Y * 0.115 * k), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        }
        self.snips_back(s, self.b(36.2));
        // ---- the candle is lifted out from between them, and an empty glass set in its place
        { let mut h = self.l; s.carries(rig, &mut h, cg, Affine3A::from_translation(V(0.0, 0.10, 0.03)) * Affine3A::from_translation(self.on(c)), self.b(30.6), 1.0, Ease::Soft, [0.0; 3]); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, cg, Affine3A::from_translation(self.on(c)), self.b(31.0), 0.35, Ease::Oil, [0.0; 3]); self.l = h; }
        s.open(&self.l, 0.12, 0.12, Ease::Hit);
        s.holds(rig, self.l.arm, candle, cg, self.b(31.05));
        { let mut h = self.l; s.carries(rig, &mut h, cg, Affine3A::from_translation(self.on(c + V(0.0, 0.34, 0.06))), self.b(32.0), 0.9, Ease::Soft, [0.0; 3]); self.l = h; }
        { let mut h = self.l; s.puts_back(rig, &mut h, candle, cg, made_at(rig, candle), self.b(33.6), 1.4, "arm.mill.set"); self.l = h; }
        let glass = self.id("glass");
        let gg = held([0.0, 0.060, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]);
        { let mut h = self.l; s.fetches(rig, &mut h, glass, gg, made_at(rig, glass), self.b(34.8), 1.0, "arm.mill.glass"); self.l = h; }
        // (they are stood up meanwhile on what was the end of them, the fingers up)
        for (i, a) in v.iter().enumerate() {
            let t = self.b(35.0) + 0.12 * i as f32;
            self.lay(s, a, t, beats(1.6), self.rests_at(a), Ease::Soft, [0.0, 0.06, 0.0]);
            for (j, q) in [WRIST, FINGERS, THUMB].into_iter().zip(1usize..) { s.bends(a.limb, j, t, 1.0, Some(lies(self.kind).bend[q] - if j == FINGERS { 16.0 } else { 0.0 }), Ease::Soft); }
        }
        let foot = parts(self.rests_at(&v[0])).0 * V(1.0, 1.0, 0.0);
        { let mut h = self.l; s.carries(rig, &mut h, gg, Affine3A::from_translation(self.on(foot + V(0.0, 0.40, 0.03))), self.b(36.4), 1.2, Ease::Soft, [0.0; 3]); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, gg, Affine3A::from_translation(self.on(foot + V(0.0, 0.02, 0.0))), self.b(38.0), 1.4, Ease::Oil, [0.0; 3]); self.l = h; }
        s.sound(self.b(38.0), "arm.mill.glass", self.q.on(foot.into()), 0.6, 0.9);
        s.rides(rig, glass, self.b(38.0), 0.03, Spot::On(self.q.root, foot + V(0.0, 0.02, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.open(&self.l, 1.0, 0.25, Ease::Out);
        for a in &v { s.bends(a.limb, FINGERS, self.b(38.6), 0.9, Some(lies(self.kind).bend[2]), Ease::Soft); }
        s.sound(self.b(39.2), "arm.mill.grasp", self.q.on(foot.into()), 0.35, 1.3);
        if !ask.nobody { s.sees(0, self.b(38.2), Some(self.q.on(foot.into()))); s.say(self.b(39.4), Voice::Victim, "nothing in it"); }
        let end = self.b(41.2);
        self.made(s, end, &v.iter().map(|a| a.n).collect::<Vec<_>>());
        for b in ["pin0", "pin1", "pin2", "pin3", "pin4", "glass"] { self.given(s, self.id(b), end + 0.05); }
        for b in ["end.b0", "end.b1"] { s.shown(self.id(b), end + 0.05, 0.05, false); }
        // (whoever has one hand only has that one round it)
        let last = v[v.len() - 1];
        let lean = self.q.leans(last.side, at(&last, 0.0)).0;
        if !lead.loose { self.wrong(s, &[Gap { hands: [false; 2], leans: lean, trunk: false, ..Gap::new(ask.t + 2.6, self.b(26.2)) }, Gap { hands: [false; 2], leans: lean, trunk: true, ..Gap::new(self.b(35.4), self.b(41.0)) }], 2); }
        self.bows(s, self.b(25.0), 1.2, V(0.26, 1.80, -0.12), self.on(c), 1.0);
        self.bows(s, self.b(28.4), 1.0, V(0.28, 1.84, -0.10), self.on(V(-0.60, 1.35, 0.0)), 1.0);
        self.bows(s, self.b(37.6), 1.2, V(0.12, 1.76, -0.16), self.on(foot), 1.0);
        end
    }

    /// *Laced over.* The place where it ended gets leather, nine holes, a bow, and a collar on that.
    fn cuff(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        // (what it is done to came with the table: it lies there as it lies, or hangs behind on the hook)
        let l = lies(self.kind);
        let hangs = matches!(ware(self.kind), "hound" | "orderly");
        let (at, turn) = if hangs { (Vec3::from(cradle::HOOKS[0]) + V(0.0, 0.0, 0.0), Quat::from_rotation_y(PI)) } else { (Vec3::from(l.at), l.turn) };
        s.work = Some(s.making(Spot::On(self.q.root, at), turn));
        // the end of it, and which way the arm runs up from there
        let up = if hangs { Vec3::X } else { l.turn * Vec3::Y };
        let end_at = if hangs { at + V(0.10, -0.30, -0.10) } else { at + up * if l.share == Share::Hand { 0.115 * k } else { 0.0 } } - up * 0.045;
        let table = self.q.at;
        let lies_ = |d: f32| stood(table + end_at + up * d, up, DOWN);
        // ---- a sleeve of leather over it
        let (leather, g) = (self.id("leather"), held([-0.046, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
        { let mut h = self.l; s.fetches(rig, &mut h, leather, g, made_at(rig, leather), beats(6.8), 1.5, "arm.mill.rustle"); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, g, Affine3A::from_translation(Vec3::Y * 0.10) * lies_(0.20), self.b(1.8), 1.6, Ease::Soft, [0.0, 0.15, 0.0]); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, g, lies_(0.13), self.b(2.3), 0.5, Ease::Soft, [0.0; 3]); self.l = h; }
        { let mut h = self.l; s.carries(rig, &mut h, g, lies_(0.0), self.b(3.0), 0.7, Ease::Oil, [0.0; 3]); self.l = h; }
        s.sound(self.b(2.5), "arm.mill.rustle", self.q.on(end_at.into()), 0.5, 0.9);
        s.rides(rig, leather, self.b(3.05), 0.04, Spot::On(self.q.root, parts(Affine3A::from_translation(-self.q.at) * lies_(0.0)).0), parts(lies_(0.0)).1, Ease::Line, [0.0; 3]);
        s.open(&self.l, 0.9, 0.2, Ease::Out);
        if self.q.she && self.j.awake { s.sees(0, self.b(2.2), Some(Spot::On(leather, Vec3::ZERO))); s.say(self.b(4.0), Voice::Victim, "laced"); }
        // ---- nine holes: left, right, and pulled tight each time
        let tie = self.id("tie");
        for i in 0..2 { for l in 0..4 { s.shown(self.id(&format!("tie{i}.{l}")), self.b(5.2), 0.2, true); } }
        // (the holes look to the hall; the two hands stand before it, the one a little to the street, the other to the fire)
        let hole = |j: f32| table + end_at + up * (-0.036 + 0.011 * j) + V(0.0, 0.0, -0.055);
        let side = |h: usize, out: f32, j: f32| hole(j) + V(if h == 0 { -0.10 - 0.14 * out } else { 0.10 + 0.14 * out }, 0.05 + 0.13 * out, -0.02 - 0.03 * out);
        let mut two = [self.l, self.r];
        let t = self.b(5.6);
        for (h, x) in [(0usize, 0.42f32), (1, -0.42)] {
            s.point(&two[h], Way::Dir(V(x, -0.80, -0.42).normalize()), 1.0);
            s.open(&two[h], 0.15, 0.4, Ease::Soft);
            let at = Spot::At(side(h, 0.1, 0.0));
            s.by(&mut two[h], t, 1.5, at, Ease::Soft, [0.0, 0.1, 0.0]);
        }
        // (evenly; or quicker and quicker; or it has to begin again in the middle, and hurries after that. And one of them is drawn out once more)
        let holes = *s.dice.pick(&[[6.0f32, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0], [6.0, 8.3, 10.5, 12.6, 14.6, 16.5, 18.3, 20.0, 21.7], [6.0, 7.8, 9.6, 11.4, 14.6, 16.4, 18.2, 20.0, 21.8]]);
        let anew = if s.dice.chance(0.55) { 1 + s.dice.below(6) } else { 99 };
        for j in 0..9 {
            let t = self.b(holes[j]);
            let lace = self.id(&format!("lace{j}"));
            if j == anew {
                let u = t + beats(1.12);
                s.shown(lace, u, 0.08, false);
                s.shown(lace, u + beats(0.34), 0.10, true);
                s.sound(u, "arm.mill.cord", Spot::At(hole(j as f32)), 0.35, 0.7);
                s.sound(u + beats(0.34), "arm.mill.thread", Spot::At(hole(j as f32)), 0.35, 1.2);
            }
            let first = j % 2;
            for (n, h) in [first, 1 - first].into_iter().enumerate() {
                let u = t + beats(0.75) * n as f32;
                let hand = &mut two[h];
                s.by(hand, u - 0.10, 0.42, Spot::At(side(h, 0.0, j as f32)), Ease::Stalk, [0.0; 3]);
                let e = *s.dice.pick(&[Ease::Snap, Ease::Hit]);
                let far = s.dice.range(0.75, 1.15);
                s.by(hand, u + 0.20, 0.28, Spot::At(side(h, far, j as f32)), e, [0.0; 3]);
                s.sound(u + 0.12, if n == 0 { "arm.mill.thread" } else { "arm.mill.cord" }, Spot::At(hole(j as f32)), 0.40, 0.9 + 0.04 * j as f32);
            }
            s.shown(lace, t + 0.02, 0.12, true);
            s.go(lace, Dof::X, t, 0.2, if first == 0 { -0.003 } else { 0.003 }, Ease::Out);
            s.go(lace, Dof::X, t + beats(0.75), 0.2, 0.0, Ease::Out);
            s.go(tie, Dof::Y, t + 0.02, 0.2, 0.011 * j as f32, Ease::Soft);
            s.sound(t + beats(0.75) + 0.2, "arm.mill.strap", Spot::At(hole(j as f32)), 0.25, 1.2);
            // (it creaks, and is a little narrower)
            s.go(leather, Dof::Wide, t + beats(0.75), 0.25, -0.008 * (j + 1) as f32, Ease::Soft);
            if j == 4 { s.say(t + 1.0, Voice::Head, "four and five"); }
        }
        // ---- a bow
        let bow = self.b(24.0);
        s.go(tie, Dof::Y, bow - 0.5, 0.3, 0.094, Ease::Soft);
        for (i, h) in two.iter_mut().enumerate() { s.by(h, bow - 0.35, 0.4, Spot::At(side(1 - i, -0.35, 8.6)), Ease::Soft, [0.0, 0.02, if i == 0 { -0.03 } else { 0.03 }]); s.by(h, bow + 0.05, 0.35, Spot::At(side(i, 0.8, 8.6)), Ease::Snap, [0.0; 3]); }
        [self.l, self.r] = two;
        s.shown(self.id("bow"), bow - 0.12, 0.25, true);
        s.sound(bow, "arm.mill.knot", Spot::At(hole(8.6)), 0.6, 1.0);
        for i in 0..2 { for l in 0..4 { s.shown(self.id(&format!("tie{i}.{l}")), bow + 0.1, 0.12, false); } }
        s.say(bow + 0.8, Voice::Head, "a bow");
        // ---- the end is bitten off, and the collar shuts
        self.takes_snips(s, self.b(25.9));
        let bite = self.b(27.0);
        let p = hole(8.0) + V(0.0, -0.045, -0.02);
        let jaw = self.id("snips.jaw");
        s.go(jaw, Dof::RX, bite - 0.5, 0.3, 32.0, Ease::Soft);
        { let mut h = self.r; s.by(&mut h, bite - 0.10, 0.9, Spot::At(p + V(0.0, 0.062 + 0.085, 0.0)), Ease::Stalk, [0.0; 3]); self.r = h; }
        s.go(jaw, Dof::RX, bite - 0.06, 0.06, -5.0, Ease::Hit);
        s.sound(bite, "arm.mill.snip", Spot::At(p), 0.9, 0.9);
        s.sound(bite + 0.02, "arm.mill.tooth", Spot::At(p), 0.5, 1.2);
        s.shown(self.id("bow.ends"), bite, 0.05, false);
        s.go(jaw, Dof::RX, bite + 0.3, 0.3, 16.0, Ease::Soft);
        if self.q.she && self.j.awake { s.cue(bite, What::Dread(0.3)); s.say(bite + 0.6, Voice::Victim, "bitten"); }
        // (the other one has the collar meanwhile, and pats what it has done)
        { let mut h = self.r; s.wait(&mut h, 0.2); self.r = h; }
        self.snips_back(s, self.b(28.4));
        let a = Arm { side: 1, part: Part::ArmR, limb: Limb::Thing(0), n: 0, loose: true, share: l.share };
        let end = self.b(30.6);
        if hangs { s.sound(end - 0.2, "arm.mill.collar", Spot::At(self.on(end_at)), 0.6, 1.0); } else {
            let high = if l.share == Share::Hand { 0.115 * k } else { self.from_wrist(l.share) } + 0.020;
            self.collar(s, 1, end - 0.1, &a, high);
        }
        s.point(&self.l, Way::Dir(V(0.20, -0.90, -0.38).normalize()), 0.8);
        s.open(&self.l, 0.3, 0.3, Ease::Soft);
        for i in 0..2 { let t = self.b(28.2 + 0.6 * i as f32); { let mut h = self.l; s.by(&mut h, t - 0.2, 0.5, Spot::At(self.on(end_at) + V(-0.10, 0.12, 0.0)), Ease::Soft, [0.0; 3]); self.l = h; } { let mut h = self.l; s.by(&mut h, t, 0.14, Spot::At(self.on(end_at) + V(-0.10, 0.052, 0.0)), Ease::Hit, [0.0; 3]); self.l = h; } s.sound(t, "arm.mill.glove", self.q.on(end_at.into()), 0.4, 1.0); }
        { let mut h = self.l; s.by(&mut h, self.b(29.8), 0.6, Spot::At(self.on(V(-0.45, 1.55, 0.45))), Ease::Out, [0.0; 3]); self.l = h; }
        s.deed(end + 0.03, Deed::Serve(self.stop()));
        for b in ["leather", "cuff1"] { self.given(s, self.id(b), end + 0.08); }
        for j in 0..9 { s.shown(self.id(&format!("lace{j}")), end + 0.05, 0.05, false); }
        s.shown(self.id("bow"), end + 0.05, 0.05, false);
        s.go(self.id("cuff1.jaw"), Dof::RY, end + 1.0, 0.05, 96.0, Ease::Line);
        self.bows(s, self.b(4.6), 1.6, V(0.16, 1.80, -0.12), self.on(end_at), 1.0);
        self.bows(s, self.b(24.6), 0.9, V(0.14, 1.72, -0.16), self.on(end_at), 1.0);
        self.bows(s, self.b(28.0), 0.9, V(0.24, 1.86, -0.12), self.on(V(-0.60, 1.35, 0.0)), 1.0);
        let t = self.q.temper;
        // (nobody wants anything of her here but that she sits still)
        let wrong = self.wrong(s, &[Gap::new(self.b(4.8), self.b(24.4))], 2);
        bides_between(s, &self.q, self.j, t, self.b(5.0), self.b(26.0), Spot::On(leather, Vec3::ZERO), Spot::On(self.id("tutor"), V(0.0, 0.2, -0.2)), [true, true], &wrong);
        end
    }
    /// The table stands here for the stroke, for nothing here is wanted of it: whoever is at it is looked at, and her sheet; and a hand is laid on the table for a while, as one does.
    fn looks_on(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let long = if self.j.much > 4.0 { self.j.much.min(100.0) } else { 20.0 };
        let face = self.on(V(-0.55, 1.36, 0.0));
        self.bows(s, self.b(1.4), 1.8, V(0.24, 1.84, -0.12), face, 1.0);
        s.say(self.b(2.0), Voice::Head, "not here");
        self.bows(s, self.b(6.0), 1.2, V(0.20, 1.72, -0.16), self.on(V(-0.27, 0.80, -0.17)), 1.1);
        self.bows(s, self.b(9.0), 1.2, V(0.10, 1.90, -0.08), self.on(V(0.50, 1.0, 0.0)), 1.0);
        self.bows(s, self.b(12.0), 1.4, V(0.24, 1.86, -0.12), face, 1.0);
        // ---- a finger goes along the sheet, from her heel to her hair
        s.point(&self.l, Way::Dir(V(0.22, -0.90, -0.36).normalize()), 1.0);
        s.open(&self.l, 0.35, 0.5, Ease::Soft);
        for (i, p) in [V(-0.36, 0.86, -0.17), V(-0.27, 0.835, -0.15), V(-0.19, 0.835, -0.18)].into_iter().enumerate() { { let mut h = self.l; s.by(&mut h, self.b(5.0 + 1.5 * i as f32), if i == 0 { 1.5 } else { 1.0 }, Spot::At(self.on(p)), Ease::Stalk, [0.0; 3]); self.l = h; } }
        s.sound(self.b(5.0), "arm.mill.paper", self.q.on([-0.27, 0.80, -0.17]), 0.4, 1.0);
        { let mut h = self.l; s.by(&mut h, self.b(9.4), 1.0, Spot::At(self.on(V(-0.45, 1.55, 0.45))), Ease::Out, [0.0; 3]); self.l = h; }
        // ---- and the other one comes to lie beside hers, and stays there, as if they were waiting for the same thing
        let mut t = self.b(8.0);
        s.point(&self.r, Way::Dir(V(-0.20, -0.86, -0.46).normalize()), 1.0);
        { let mut h = self.r; s.by(&mut h, t, 1.6, Spot::At(self.on(V(0.02, 0.86, 0.02))), Ease::Soft, [0.0, 0.1, 0.0]); self.r = h; }
        s.sound(t, "arm.mill.felt", self.q.on([0.02, 0.8, 0.02]), 0.35, 0.8);
        let stop = self.b(long - 2.0);
        while t < stop {
            let f = s.dice.below(4);
            let b = rig.bone(&format!("r.f{f}"));
            s.go(b, Dof::RX, t + 0.6, 0.18, 16.0, Ease::Soft);
            s.go(b, Dof::RX, t + 0.8, 0.10, 0.0, Ease::Hit);
            s.sound(t + 0.88, "arm.mill.tap", self.q.on([0.0, 0.8, 0.0]), 0.18, 1.2);
            t += beats(s.dice.int(1, 4) as f32);
        }
        let wrong = self.wrong(s, &[Gap::new(self.b(1.0), self.b(long - 2.0))], 2);
        bides_between(s, &self.q, self.j, self.q.temper, self.b(0.5), self.b(long - 1.0), Spot::On(self.q.sheet, Vec3::ZERO), Spot::On(self.id("tutor"), V(0.0, 0.2, -0.2)), [true, true], &wrong);
        self.b(long - 1.4)
    }
}
/// Where something on the table is, as the table is measured.
fn gap_at(s: Spot) -> Vec3 { if let Spot::On(_, p) = s { p } else { Vec3::ZERO } }

thread_local! {
    /// Where their wrists were told to be last, left and right, measured as the table is: only while a score is being written.
    static WHERE: std::cell::Cell<[Affine3A; 2]> = const { std::cell::Cell::new([Affine3A::IDENTITY; 2]) };
}

/// What it practises while nobody is there, on the beat, a new thing every time: `i`, the how manieth. Whoever looks across from the other side of the hall knows then what it is for.
pub fn rehearses(s: &mut Score, rig: &Rig, i: u64) {
    let (mut l, mut r) = (s.hand(rig.arm("l")), s.hand(rig.arm("r")));
    let n = rig.bone("needle");
    let hub = Spot::At(HUB.into());
    match (i + s.dice.below(2) as u64) % 5 {
        // ---- it shakes hands with itself. Nine, twelve, sixteen; and lets go
        0 | 3 => {
            let m = V(0.0, 2.05, -0.20);
            for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] {
                s.point(h, Way::Dir(V(-x * 0.94, -0.28, -0.18).normalize()), 1.6);
                s.open(h, 1.0, 0.6, Ease::Soft);
                s.by(h, beats(3.0), 2.4, Spot::At(m + V(x * 0.22, 0.0, 0.0)), Ease::Soft, [0.0; 3]);
                s.by(h, beats(4.0), 0.7, Spot::At(m + V(x * 0.02, 0.0, x * 0.05)), Ease::Oil, [0.0; 3]);
                s.open(h, 0.18, 0.3, Ease::Hit);
                for j in 0..4 { for (u, y) in [(0.0f32, -0.05f32), (0.5, 0.03)] { s.by(h, beats(6.0 + 2.0 * j as f32 + u), 0.3, Spot::At(m + V(x * 0.02, y, x * 0.05)), Ease::Soft, [0.0; 3]); } }
                s.by(h, beats(16.0), 0.4, Spot::At(m + V(x * 0.02, 0.0, x * 0.05)), Ease::Soft, [0.0; 3]);
                h.t = beats(20.0);
                s.open(h, 1.0, 0.5, Ease::Soft);
                s.by(h, beats(21.4), 1.2, Spot::At(m + V(x * 0.26, 0.05, 0.0)), Ease::Soft, [0.0; 3]);
                s.home(h, 2.2);
            }
            s.sound(beats(4.0), "arm.mill.grasp", Spot::At(m), 0.6, 0.8);
            for (j, kg) in [9.0f32, 12.0, 16.0, 16.5].into_iter().enumerate() { s.go(n, Dof::RZ, beats(6.0 + 2.0 * j as f32), 0.35, kg * super::clasp::KILO, Ease::Out); s.sound(beats(6.0 + 2.0 * j as f32), "arm.mill.kilos", hub, 0.3, 0.9 + 0.05 * j as f32); }
            s.go(n, Dof::RZ, beats(20.0), 0.8, 0.0, Ease::Soft);
        }
        // ---- it holds a wooden hand out to whoever may be there. Nobody takes it. It waits as long as one waits
        1 | 4 => {
            let b = rig.bone("wood.a");
            let g = held([0.0, 0.105, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
            s.fetches(rig, &mut l, b, g, made_at(rig, b), beats(3.0), 2.2, "arm.mill.unhook");
            let out = |y: f32| stood(V(-0.10, 1.22 + y, -0.98), Vec3::NEG_X, Vec3::Z);
            s.carries(rig, &mut l, g, out(0.12), beats(5.4), 1.8, Ease::Soft, [0.0, 0.2, 0.0]);
            s.carries(rig, &mut l, g, out(0.0), beats(6.0), 0.5, Ease::Oil, [0.0; 3]);
            for j in 0..3 { let t = 12.0 + 4.0 * j as f32; s.carries(rig, &mut l, g, out(0.05), beats(t), 0.35, Ease::Soft, [0.0; 3]); s.carries(rig, &mut l, g, out(-0.03), beats(t + 0.5), 0.35, Ease::Soft, [0.0; 3]); s.carries(rig, &mut l, g, out(0.0), beats(t + 1.0), 0.4, Ease::Soft, [0.0; 3]); }
            s.puts_back(rig, &mut l, b, g, made_at(rig, b), beats(25.0), 2.4, "arm.mill.hook");
            s.home(&mut l, 2.0);
            // the other one looks for what is keeping them
            s.point(&r, Way::Dir(V(-0.10, -0.55, -0.80).normalize()), 1.0);
            s.by(&mut r, beats(14.0), 1.8, Spot::At(V(0.55, 1.9, -1.0)), Ease::Stalk, [0.0; 3]);
            s.shake(&r, 1.0, 0.004, 6.0);
            s.wait(&mut r, 1.4);
            s.home(&mut r, 1.8);
        }
        // ---- the shaft comes out over the table that is not there, and bends the wrist of nobody, a quarter turn a beat
        _ => {
            let (quill, shoe, wheel) = (rig.bone("quill"), rig.bone("shoe"), rig.bone("wheel"));
            s.go(quill, Dof::Z, beats(2.0), beats(2.0), -1.07, Ease::Soft);
            s.hum(beats(2.0), beats(2.0), "arm.on.mill.screws", Spot::On(quill, Vec3::ZERO), 0.25, 1.0);
            for j in 0..6 { let t = beats(6.0 + j as f32); s.go(wheel, Dof::RZ, t, 0.34, -90.0 * (j + 1) as f32, Ease::Snap); s.go(shoe, Dof::RY, t, 0.34, 13.0 * (j + 1) as f32, Ease::Snap); s.sound(t, "arm.mill.screw", Spot::On(wheel, Vec3::ZERO), 0.45, 0.85 + 0.03 * j as f32); }
            s.go(shoe, Dof::RY, beats(15.0), 1.6, 0.0, Ease::Soft);
            s.go(wheel, Dof::RZ, beats(15.0), 2.0, -720.0, Ease::Soft);
            s.go(quill, Dof::Z, beats(17.0), beats(2.4), 0.0, Ease::Soft);
            // the five fingers of the one try the five pins, as one tries a flute
            for f in 0..5 { let b = rig.bone(&format!("r.f{f}")); let t = beats(21.0 + 0.5 * f as f32); s.go(b, Dof::RX, t, 0.12, -22.0, Ease::Hit); s.go(b, Dof::RX, t + 0.2, 0.25, 0.0, Ease::Soft); s.sound(t + 0.1, "arm.mill.finger", Spot::On(b, Vec3::ZERO), 0.3, 0.9 + 0.08 * f as f32); }
        }
    }
}
