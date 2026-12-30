//! What the heron does, option by option, on the beat: beat 0 is when the table stands. `husk.rs` is what it is made of.
//!
//! Whoever sits there is spoken of as they sit at the table; [`Ctx::round`] says where a place on them goes when the chair is turned. A plate is a thing from the second on in which it is peeled off
//! ([`Score::plate`], [`Score::peels`]), and the bill has it by one of its edges: how it lies there ([`Ctx::by_the_top`]) is the same from then on until it lets go.

use super::cradle::{self, beats, faces_fire, Table, CHAIR, CUP, FELT};
use super::cradle_asks::bides;
use super::husk::*;
use super::*;
use crate::body::{Build, Part, FINGERS, J, THUMB};
use crate::kit::Id;
use crate::peel::Plate;
use crate::phrases::{lies_in, rhythm, tool_for};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Limb, Voice, What};
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, PI};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// What is the same all through a job.
#[derive(Clone, Copy)]
struct Ctx<'a> {
    rig: &'a Rig,
    j: &'a Job,
    q: Table,
    /// when the table stands
    t0: f32,
    /// how large they are to an ordinary one, and how they are made
    k: f32,
    b: Build,
    /// nobody sat there when it began: a trunk that is nobody's came in by the gate
    brought: bool,
}
struct Heron<'a> { c: Ctx<'a>, neck: Hand, l: Hand, r: Hand }

fn parts(x: Affine3A) -> (Vec3, Quat) {
    let (_, q, p) = x.to_scale_rotation_translation();
    (p, q)
}
fn at(p: Vec3, q: Quat) -> Affine3A {
    Affine3A::from_rotation_translation(q, p)
}

pub fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let c = Ctx { rig, j, q, t0: cradle::COMES, k: j.tall / 1.65, b: Build::of(j.tall), brought: j.many & cradle::with::TRUNK_ON != 0 && q.trunk };
    let mut w = Heron { c, neck: s.hand(rig.arm("neck")), l: s.hand(rig.arm("l")), r: s.hand(rig.arm("r")) };
    w.all_mine(&mut s);
    q.comes(&mut s, rig, j);
    if c.brought { w.brings(&mut s); }
    let end = match j.option {
        _ if !q.trunk => w.looks_on(&mut s),
        0 => w.back(&mut s, 0.0),
        1 => w.all(&mut s, false),
        2 => w.caps(&mut s),
        3 => w.spine(&mut s),
        4 => w.all(&mut s, true),
        _ => w.looks_on(&mut s),
    };
    w.leaves(&mut s, end);
    s.done()
}

impl<'a> Ctx<'a> {
    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
    fn has(&self, p: Part) -> bool { self.j.has & p.bit() != 0 }
    /// Is there somebody in the cup who sees it?
    fn awake(&self) -> bool { self.q.she && self.j.awake }
    fn stop(&self) -> u8 { if self.q.stop > 0 { self.q.stop } else if self.j.option == 1 || self.j.option == 4 { 2 } else { 1 } }
    /// The bill: its tip, and where its two blades are hinged.
    fn tip(&self) -> Spot { Spot::On(self.rig.arms[self.rig.arm("neck")].tool, Vec3::NEG_Y * BILL) }
    fn pane(&self) -> usize { let b = self.id("pane"); self.rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) }
    /// Where a place on them, or on their chair, goes when that is turned so far: measured from the floor under the middle of the table, as everything on it is.
    fn round(&self, p: Vec3, deg: f32) -> Vec3 { let c = Vec3::from(CHAIR); c + Quat::from_rotation_y(deg.to_radians()) * (p - c) }
    /// How they face then: 0 to the table, -90 to the hall, 90 to the wall.
    fn faces(&self, deg: f32) -> Quat { Quat::from_rotation_y(deg.to_radians()) * cradle::faces_street() }
    /// One of the joints of their trunk, in the room, while the chair stands like that.
    fn trunk(&self, j: J, deg: f32) -> Affine3A {
        let q = self.faces(deg);
        at(self.q.at + self.round(self.q.sits.seat, deg) + q * self.b.from(J::Seat, j), q)
    }
    /// Their knees and feet: on the rest while they sit at the table, and hanging before the chair otherwise.
    fn legs(&self, side: usize, deg: f32) -> [Vec3; 2] {
        let (n, a) = (self.q.sits.knees[side], self.q.sits.ankles[side]);
        if deg.abs() < 1.0 { return [n, a]; }
        let foot = V(n.x + 0.035 * self.k, (n.y - 0.262 * self.k).max(0.13), n.z * 1.02);
        [self.round(n, deg), self.round(foot, deg)]
    }
    /// The knee as a joint, with the shin down from it, in the room.
    fn shin(&self, side: usize, deg: f32) -> Affine3A {
        let [n, a] = self.legs(side, deg);
        let y = (n - a).normalize_or(Vec3::Y);
        let back = self.faces(deg) * Vec3::Z;
        let z = (back - Vec3::Y * 1.2).normalize_or(back);
        let z = (z - y * z.dot(y)).normalize_or(back);
        Affine3A::from_mat3_translation(glam::Mat3::from_cols(y.cross(z), y, z), self.q.at + n)
    }
    /// The elbow of an arm whose hand lies on the cloth.
    fn elbow(&self, side: usize) -> Affine3A {
        let sh = Vec3::from(self.trunk([J::ShoulderL, J::ShoulderR][side], 0.0).translation);
        let w = self.q.at + self.q.sits.wrists[side];
        let z = if side == 0 { 1.0 } else { -1.0 };
        let (e, w) = crate::body::two(sh, w, self.b.long(J::ShoulderL, J::ElbowL), self.b.long(J::ElbowL, J::WristL), V(1.0, -0.2, z * 0.4));
        let y = (e - w).normalize_or(Vec3::Y);
        // (the palm looks down: so what is outside otherwise looks up)
        let out = (Vec3::Y - y * y.y).normalize_or(Vec3::Y);
        let x = out * if side == 1 { 1.0 } else { -1.0 };
        Affine3A::from_mat3_translation(glam::Mat3::from_cols(x, y, x.cross(y)), e)
    }
    fn size(&self, p: Plate) -> Vec3 { p.on(self.j.tall).1 }

    // ------------------------------------------------------------- how a plate lies in the bill

    /// By the middle of its upper edge, one blade within and one without, the bill coming from above and a little from its hollow side.
    fn by_the_top(&self, p: Plate, deep: f32) -> Affine3A {
        lies_in(BILL, V(0.0, self.size(p).y * 0.5 - deep, 0.010 * self.k), V(-0.05, -0.97, 0.22), Vec3::NEG_X)
    }
    /// How what has been taken lies on the cloth until the next machine wants it: its outside up. A back in the middle, a little to the street; shins and forearms before it.
    fn on_the_cloth(&self, p: Plate) -> Affine3A {
        let k = self.k.min(1.25);
        let alone = !matches!(self.j.option, 1 | 4);
        let (x, z, y, turn) = match p {
            Plate::Back => (if alone { FELT[0] } else { -0.335 }, 0.0, 0.050, if alone { 0.0 } else { FRAC_PI_2 }),
            Plate::ShinL => (-0.055, 0.085 * k, 0.024, FRAC_PI_2),
            Plate::ShinR => (-0.055, -0.085 * k, 0.024, FRAC_PI_2),
            Plate::ForeL => (-0.055, 0.225 * k, 0.018, FRAC_PI_2),
            Plate::ForeR => (-0.055, -0.225 * k, 0.018, FRAC_PI_2),
            Plate::CapL => (FELT[0], 0.115 * k, 0.034, 0.0),
            Plate::CapR => (FELT[0], -0.115 * k, 0.034, 0.0),
        };
        // (caps lie on their backs, the hollow side up)
        let lies = if matches!(p, Plate::CapL | Plate::CapR) { Quat::from_rotation_x(-FRAC_PI_2) } else { Quat::from_rotation_x(FRAC_PI_2) };
        at(self.q.at + V(x, FELT[1] + y * self.k, z), Quat::from_rotation_y(turn) * lies)
    }
}

impl<'a> Heron<'a> {
    // ------------------------------------------------------------- small things

    fn all_mine(&self, s: &mut Score) {
        let c = self.c;
        for w in ["wing.r", "wing.l"] { s.mine(c.id(w)); for r in 0..RIBS { let b = c.id(&format!("{w}{r}")); s.mine(b); s.set(b, Dof::RZ, 0.0); } }
        for i in 0..HOLES { let b = c.id(&format!("hole{i}")); s.mine(b); s.set(b, Dof::Size, GONE - 1.0); }
        for b in ["root", "eye.lid"] { s.mine(c.id(b)); s.set(c.id(b), Dof::Size, GONE - 1.0); }
        s.mine_lamp(c.pane());
        s.lamp(c.pane(), 0.0, 0.01, 0.05);
        for b in ["bill.u", "bill.l"] { s.set(c.id(b), Dof::RX, 0.0); }
    }
    /// The neck goes there with what is in its bill (`lies`): that is so at `t`.
    #[allow(clippy::too_many_arguments)]
    fn carries(&mut self, s: &mut Score, lies: Affine3A, to: Affine3A, t: f32, long: f32, e: Ease, arc: [f32; 3]) {
        s.carries(self.c.rig, &mut self.neck, lies, to, t, long, e, arc);
    }
    /// It is with its tip at a place at `t`, and points that way.
    #[allow(clippy::too_many_arguments)]
    fn goes(&mut self, s: &mut Score, p: Vec3, way: Vec3, t: f32, long: f32, e: Ease, arc: [f32; 3]) {
        self.neck.t = self.neck.t.max(t - long);
        let secs = (t - self.neck.t).max(0.06);
        s.point(&self.neck, Way::Dir(way.normalize_or(Vec3::NEG_Y)), secs * 0.92);
        s.by(&mut self.neck, t, secs, Spot::At(p), e, arc);
    }
    /// It puts its head on one side; and it is some time before it goes on. Says to which side.
    fn considers(&mut self, s: &mut Score, t: f32, deg: f32) {
        let h = Hand { arm: self.neck.arm, t };
        s.roll(&h, deg, 0.38, Ease::Snap);
        s.sound(t, "arm.mill.joint", self.c.tip(), 0.20, 1.45);
        s.cue(t + 0.1, What::Dread(0.12));
        s.shown(self.c.id("eye.lid"), t + 0.75, 0.06, true);
        s.shown(self.c.id("eye.lid"), t + 0.92, 0.08, false);
    }
    /// The chair is turned with whoever sits on it, and they go along: from so far to so far. Their hands lie on their own knees meanwhile, or go back to the cloth.
    fn turns(&mut self, s: &mut Score, t: f32, long: f32, from: f32, to: f32) -> f32 {
        let (c, q) = (self.c, self.c.q);
        let out = to.abs() > 1.0;
        // ---- off the cloth, and out of the straps
        if from.abs() < 1.0 {
            for i in 0..2 { if q.arms[i] { q.strap(s, i, t - 0.55 + 0.12 * i as f32, 0.25, false); s.palm(0, i, t - 0.3, 0.5, Some(Vec3::NEG_Y)); } }
            s.shown(q.loops, t - 0.35, 0.15, false);
            s.floor(0, t, None);
        }
        // (whatever pulled at them has let go)
        if s.pinned(0, J::Chest).is_some() { s.pin(0, J::Chest, t - 0.3, 0.28, q.on(q.sits.seat.into()).off([0.0, 0.262 * c.k, 0.0]), 0.0, Ease::Soft); }
        s.sound(t, "arm.mill.turn", Spot::On(q.root, V(CHAIR[0], 0.45, 0.0)), 0.5, 0.85);
        s.go(q.chair, Dof::RY, t, long, to, Ease::Soft);
        const N: usize = 6;
        let hand = |i: usize, deg: f32| { let n = q.sits.knees[i]; c.round(V(n.x + 0.050 * c.k, n.y + 0.074 * c.k, n.z * 0.92), deg) };
        for n in 1..=N {
            let (a, dt) = (t + long * (n - 1) as f32 / N as f32, long / N as f32);
            let deg = from + (to - from) * Ease::Soft.at(n as f32 / N as f32);
            s.seat(0, a, dt, Spot::On(q.root, c.round(q.sits.seat, deg)), c.faces(deg), Ease::Line);
            for i in 0..2 {
                let [kn, an] = c.legs(i, if deg.abs() < 1.0 { if out { 1.5 } else { 0.0 } } else { deg });
                s.pin(0, [J::KneeL, J::KneeR][i], a, dt, Spot::On(q.root, kn), 0.8, Ease::Line);
                s.pin(0, [J::AnkleL, J::AnkleR][i], a, dt, Spot::On(q.root, an), 1.0, Ease::Line);
                if q.arms[i] && (out || n < N) { s.pin(0, [J::WristL, J::WristR][i], a, dt, Spot::On(q.root, hand(i, deg)), 0.9, Ease::Line); }
            }
        }
        let end = t + long;
        s.sound(end, "arm.mill.home", Spot::On(q.chair, Vec3::Y * 0.3), 0.4, 1.0);
        if !out {
            s.floor(0, end - 0.1, Some(q.on([0.15, 0.185, 0.0])));
            if c.has(Part::LegL) || c.has(Part::LegR) { s.shown(q.loops, end + 0.05, 0.15, true); s.sound(end + 0.1, "arm.mill.strap", Spot::On(q.loops, Vec3::ZERO), 0.35, 1.0); }
            for i in 0..2 { q.lies(s, i, end + 0.08 + 0.16 * i as f32, 0.55); }
        }
        end
    }
    /// The two padded hands are laid on their shoulders, from behind, and stay there: from `t` on until `until`.
    fn steadies(&mut self, s: &mut Score, t: f32, until: f32) {
        for (i, h) in [&mut self.l, &mut self.r].into_iter().enumerate() {
            let x = if i == 0 { -1.0f32 } else { 1.0 };
            let on = Spot::limb([J::ShoulderL, J::ShoulderR][i], [x * 0.020, 0.062 * self.c.k, 0.020]);
            let late = 0.18 * i as f32;
            // (from wherever they are: a second and a half if there is that much time)
            let long = (t + late - h.t).clamp(0.35, 1.5);
            h.t = h.t.max(t + late - long);
            let there = h.t + long;
            s.open(h, 0.75, 0.3_f32.min(long), Ease::Soft);
            s.point(h, Way::Dir(V(-x * 0.20, -0.86, -0.46).normalize()), long * 0.6);
            s.by(h, there, long, on, Ease::Soft, [x * 0.15, 0.10, 0.10]);
            s.open(h, 0.42, 0.3, Ease::Soft);
            s.sound(there, "arm.mill.glove", on, 0.35, 0.9);
            if until > there { s.by(h, until, until - there, on, Ease::Line, [0.0; 3]); }
        }
    }
    /// They let go, and stay near.
    fn a_little_back(&mut self, s: &mut Score, t: f32) {
        for (i, h) in [&mut self.l, &mut self.r].into_iter().enumerate() {
            let x = if i == 0 { -1.0f32 } else { 1.0 };
            h.t = h.t.max(t);
            s.open(h, 0.9, 0.25, Ease::Out);
            let near = self.c.q.at + self.c.q.sits.seat + V(0.10, 0.92, -x * 0.26);
            s.to(h, Spot::At(near), 0.45, Ease::Out);
        }
    }
    /// And they draw back.
    fn lets_be(&mut self, s: &mut Score, t: f32) {
        for h in [&mut self.l, &mut self.r] { h.t = h.t.max(t); s.home(h, 1.6); }
    }
    /// She feels it over there: the hands on those knees shut, and by and by they open again.
    fn clenches(&self, s: &mut Score, t: f32, much: f32) {
        if !self.c.awake() { return; }
        for i in 0..2 {
            if !self.c.q.arms[i] { continue; }
            let (d, late) = (s.dice.range(0.8, 1.1), s.dice.range(0.0, 0.08));
            s.bends(Limb::On(0, i), FINGERS, t + late, 0.10, Some(66.0 * much * d), Ease::Snap);
            s.bends(Limb::On(0, i), THUMB, t + late, 0.12, Some(38.0 * much * d), Ease::Snap);
            s.bends(Limb::On(0, i), FINGERS, t + 0.55 + late, 0.9, Some(12.0), Ease::Soft);
            s.bends(Limb::On(0, i), THUMB, t + 0.60 + late, 0.9, Some(12.0), Ease::Soft);
        }
    }
    /// It hurts, over there, and she shuts her eyes for it.
    fn winces(&self, s: &mut Score, t: f32, much: f32) {
        let how = s.dice.range(0.85, 1.2);
        s.cue(t, What::Hurt(much * how));
        if !self.c.awake() { return; }
        for e in 0..2 { s.lid(0, e, t, 0.06, Some(0.15)); s.lid(0, e, t + 0.28 + 0.3 * much, 0.22, None); }
        s.lips(0, t, 0.08, Some(0.25 + 0.5 * much));
        s.lips(0, t + 0.5, 0.4, None);
    }

    /// Whatever is a part of this and has gone somewhere comes back; the hands go home, the neck rises; and then the table is let go.
    fn leaves(&mut self, s: &mut Score, t: f32) {
        let c = self.c;
        for h in [&mut self.l, &mut self.r] { h.t = h.t.max(t - 0.3); s.home(h, 1.4); }
        bill(s, c.rig, t, 0.4, 0.0, Ease::Soft);
        self.neck.t = self.neck.t.max(t);
        s.home(&mut self.neck, 1.9);
        wings(s, c.rig, t - 0.6, 1.6, [0.0; 2], Ease::Soft);
        s.lamp(c.pane(), t - 0.5, 0.6, 0.05);
        s.say(t + 0.6, Voice::Staff, if s.dice.clone().chance(0.6) { "next" } else { "away with it" });
        c.q.goes(s, c.rig, t + beats(1.4));
    }

    /// Nobody sits there: the strips part, a trunk comes in on the rollers, sitting as it sat; and the bill sets it down on the chair by the ring of its neck, as one sets down a cup.
    fn brings(&mut self, s: &mut Score) {
        let (c, q) = (self.c, self.c.q);
        let turn = Quat::IDENTITY;
        let high = V(0.0, 0.10 + 0.0 * c.k, 0.0);
        let on = |z: f32| Vec3::from(GATE) + high + V(0.0, 0.0, z);
        // (it was not there before: no leads, no collar, no strap on it)
        q.leads_over_there(s, c.rig, 0.0, 0.0, false);
        s.set(q.collar, Dof::Size, GONE - 1.0);
        s.set(q.loops, Dof::Size, GONE - 1.0);
        for i in 0..2 { s.set(q.straps[i], Dof::RX, [118.0, -118.0][i]); }
        s.seat(0, 0.0, 0.0, Spot::At(on(0.75)), turn, Ease::Line);
        s.floor(0, 0.01, None);
        let legs = |s: &mut Score, t: f32, long: f32, seat: Spot| for i in 0..2 {
            let x = if i == 0 { -0.058f32 } else { 0.058 } * c.k;
            // (their shins hang down before the rollers, side by side; their hands lie on their knees)
            s.pin(0, [J::KneeL, J::KneeR][i], t, long, seat.off([x, 0.02 * c.k, -0.37 * c.k]), 0.8, Ease::Line);
            s.pin(0, [J::AnkleL, J::AnkleR][i], t, long, seat.off([x, -0.22 * c.k, -0.42 * c.k]), 0.9, Ease::Line);
            s.pin(0, [J::WristL, J::WristR][i], t, long, seat.off([x * 0.9, 0.094 * c.k, -0.32 * c.k]), 0.9, Ease::Line);
        };
        legs(s, 0.0, 0.0, Spot::At(on(0.75)));
        let comes = beats(2.2);
        for i in 0..5 { s.go(c.id(&format!("strip{i}")), Dof::RX, comes + 0.1 * (i % 3) as f32, 0.6, -38.0, Ease::Out); s.go(c.id(&format!("strip{i}")), Dof::RX, comes + 1.6, 0.8, 0.0, Ease::Soft); }
        s.sound(comes, "arm.mill.slide", Spot::At(GATE.into()), 0.5, 0.8);
        s.hum(comes, 1.4, "arm.on.mill.rollers", Spot::At(GATE.into()), 0.4, 0.9);
        s.seat(0, comes, 1.4, Spot::At(on(-0.02)), turn, Ease::Soft);
        legs(s, comes, 1.4, Spot::At(on(-0.02)));
        // ---- the ring of its neck in the bill, and up with it
        let ring = c.b.from(J::Seat, J::Neck);
        let neck = on(-0.02) + ring;
        let take = beats(5.4);
        self.goes(s, neck + V(0.0, 0.30, 0.0), Vec3::NEG_Y, take - 0.5, 1.9, Ease::Soft, [0.3, 0.3, -0.2]);
        bill(s, c.rig, take - 0.8, 0.3, 13.0, Ease::Out);
        self.goes(s, neck + V(0.0, -0.015, 0.0), Vec3::NEG_Y, take, 0.4, Ease::Oil, [0.0; 3]);
        bill(s, c.rig, take, 0.10, 3.0, Ease::Hit);
        s.sound(take, "arm.mill.beak", Spot::At(neck), 0.55, 0.9);
        let tool = c.rig.arms[self.neck.arm].tool;
        // (how it hangs there: as it sat, straight under the tip)
        let x = crate::phrases::tool_at(c.rig, self.neck.arm, neck, Vec3::NEG_Y, 0.0);
        let (p, tq) = parts(x.inverse() * at(on(-0.02), turn));
        let hangs = Spot::On(tool, p);
        s.seat(0, take + 0.05, 0.05, hangs, tq, Ease::Line);
        for i in 0..2 { for j in [[J::KneeL, J::KneeR][i], [J::AnkleL, J::AnkleR][i], [J::WristL, J::WristR][i]] { s.pin(0, j, take + 0.05, 0.3, hangs, 0.0, Ease::Line); } }
        let (chair, over) = (q.at + q.sits.seat, |h: f32| q.at + q.sits.seat + ring + V(0.0, h, 0.0));
        let _ = chair;
        self.goes(s, neck + V(-0.10, 0.75, -0.30), Vec3::NEG_Y, take + 1.2, 1.1, Ease::Soft, [0.0; 3]);
        s.roll(&Hand { arm: self.neck.arm, t: take + 1.0 }, 90.0, 1.8, Ease::Soft);
        self.goes(s, over(0.42), Vec3::NEG_Y, beats(8.0) - 0.2, 1.4, Ease::Soft, [0.12, 0.10, 0.0]);
        let down = beats(8.8);
        self.goes(s, over(-0.015), Vec3::NEG_Y, down, 0.6, Ease::Oil, [0.0; 3]);
        s.seat(0, down, 0.06, q.on(q.sits.seat.into()), cradle::faces_street(), Ease::Line);
        for i in 0..2 {
            let [n, a] = c.legs(i, 0.0);
            s.pin(0, [J::KneeL, J::KneeR][i], down - 0.7, 0.75, Spot::On(q.root, n), 0.8, Ease::Soft);
            s.pin(0, [J::AnkleL, J::AnkleR][i], down - 0.7, 0.75, Spot::On(q.root, a), 1.0, Ease::Soft);
            s.pin(0, [J::WristL, J::WristR][i], down - 0.4, 0.45, q.wrist(i).off([0.0, 0.10, 0.0]), 1.0, Ease::Soft);
        }
        s.floor(0, down, Some(q.on([0.15, 0.185, 0.0])));
        s.sound(down, "arm.mill.felt", q.on([0.5, 0.6, 0.0]), 0.55, 0.8);
        s.cue(down, What::Jolt(0.04));
        bill(s, c.rig, down + 0.12, 0.18, 14.0, Ease::Out);
        for i in 0..2 { q.lies(s, i, down + 0.10 + 0.15 * i as f32, 0.35); }
        s.shown(q.loops, down + 0.3, 0.15, c.has(Part::LegL) || c.has(Part::LegR));
        s.shown(q.collar, down + 0.35, 0.10, true);
        q.leads_over_there(s, c.rig, down + 0.55, 0.35, true);
        s.sound(down + 0.75, "arm.mill.plug", q.on([0.5, 1.0, 0.0]), 0.6, 1.0);
        self.goes(s, over(0.45), Vec3::NEG_Y, down + 0.9, 0.7, Ease::Soft, [0.0; 3]);
        s.roll(&Hand { arm: self.neck.arm, t: down + 0.6 }, 0.0, 1.0, Ease::Soft);
        bill(s, c.rig, down + 0.7, 0.3, 0.0, Ease::Soft);
        if c.awake() { s.sees(0, take, Some(Spot::At(neck))); s.sees(0, down, Some(q.over_there())); s.say(down + 0.9, Voice::Victim, "a stranger"); }
    }

    // ------------------------------------------------------------- the back

    /// It looks: from behind, over what sits there, with its head on one side and then on the other.
    fn looks(&mut self, s: &mut Score, from: f32, to: f32, what: Vec3) {
        let c = self.c;
        let side = s.dice.sign();
        let (t0, t1) = (c.b(from), c.b(to));
        let o = V(side * s.dice.range(0.16, 0.30), s.dice.range(0.50, 0.66), s.dice.range(0.26, 0.40));
        let way = |o: Vec3| (Vec3::Y * 0.05 - o).normalize_or(Vec3::NEG_Y);
        self.goes(s, what + o, way(o), t0 + (t1 - t0) * 0.30, 1.6, Ease::Soft, [0.0, 0.15, 0.0]);
        self.considers(s, t0 + (t1 - t0) * 0.34, side * s.dice.clone().range(34.0, 52.0));
        let p = V(-side * s.dice.range(0.12, 0.26), s.dice.range(0.36, 0.52), s.dice.range(0.18, 0.34));
        self.goes(s, what + p, way(p), t0 + (t1 - t0) * 0.68, 0.7, Ease::Stalk, [0.0; 3]);
        self.considers(s, t0 + (t1 - t0) * 0.72, -side * s.dice.clone().range(26.0, 44.0));
        s.roll(&Hand { arm: self.neck.arm, t: t1 - 0.45 }, 0.0, 0.4, Ease::Soft);
    }
    /// The chair is turned with its back to it, and the hands lie on its shoulders. From `from` to `to`.
    fn turned_away(&mut self, s: &mut Score, from: f32, to: f32, until: f32) {
        let c = self.c;
        self.steadies(s, c.b(from) - 0.15, c.b(until));
        self.turns(s, c.b(from) + 0.45, c.b(to) - c.b(from) - 0.45, 0.0, -90.0);
        if c.awake() { s.sees(0, c.b(from), Some(c.q.over_there())); s.say(c.b(from) + 0.9, Voice::Victim, "turned round"); }
    }
    /// The bill goes in at the ring of the neck, behind; four catches, one after another; and the back comes up out of the collar as a letter comes out of an envelope. `at`: in beats, when it goes in, when
    /// the first catch gives, when it begins to come, and when it is out. Says which thing it is.
    fn draws_out(&mut self, s: &mut Score, goes_in: f32, first: f32, comes: f32, out: f32) -> u8 {
        let c = self.c;
        let n = s.plate(Plate::Back, c.j.tall);
        let on = c.trunk(J::Chest, -90.0) * Plate::Back.stands(c.j.tall);
        let size = c.size(Plate::Back);
        let hold = c.by_the_top(Plate::Back, 0.050 * c.k);
        let away = |d: Vec3| Affine3A::from_translation(d) * on;
        // ---- over it, open a hand's breadth; and in, slowly
        self.carries(s, hold, away(V(0.0, 0.34, 0.05)), c.b(goes_in), 0.9, Ease::Soft, [0.0; 3]);
        bill(s, c.rig, c.b(goes_in) - 0.3, 0.4, 7.0, Ease::Soft);
        s.cue(c.b(goes_in), What::Dread(0.35));
        s.say(c.b(goes_in) + 0.3, Voice::Victim, "goes in");
        let deep = c.by_the_top(Plate::Back, 0.150 * c.k);
        self.carries(s, deep, on, c.b(first) - 0.75, c.b(first) - c.b(goes_in) - 0.85, Ease::Stalk, [0.0; 3]);
        s.hum_to(c.b(goes_in) + 0.4, c.b(first) - c.b(goes_in) - 1.3, "arm.on.mill.brush", c.tip(), [0.05, 0.16], [0.7, 0.9]);
        // ---- four catches, in whatever order; one of them wants to be asked twice
        let mut four = [(-1.0f32, 1.0f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
        s.dice.shuffle(&mut four);
        let stuck = s.dice.below(6);
        for (i, (x, y)) in four.into_iter().enumerate() {
            let t = c.b(first + i as f32);
            // (the tip goes there: the same bill, at another place of the plate)
            let there = lies_in(BILL, V(-x * size.x * 0.34, y * size.y * 0.30 - 0.01, 0.012 * c.k), V(-0.05 + x * 0.10, -0.97, 0.22), Vec3::NEG_X);
            self.carries(s, there, on, t - 0.16, 0.55, Ease::Soft, [0.0; 3]);
            let twist = x * y * 11.0;
            let was = s.rolled_to(self.neck.arm);
            if i == stuck {
                s.roll(&Hand { arm: self.neck.arm, t: t - 0.55 }, was + twist * 0.6, 0.12, Ease::Hit);
                s.roll(&Hand { arm: self.neck.arm, t: t - 0.35 }, was, 0.15, Ease::Out);
                s.sound(t - beats(0.5), "arm.mill.strain", Spot::thing(n), 0.45, 1.2);
            }
            s.roll(&Hand { arm: self.neck.arm, t: t - 0.03 }, was + twist, 0.09, Ease::Hit);
            s.roll(&Hand { arm: self.neck.arm, t: t + 0.12 }, was, 0.25, Ease::Soft);
            s.sound(t, "arm.mill.snick", Spot::thing(n), 0.75, 0.88 + 0.05 * i as f32);
            s.sound(t + 0.03, "arm.mill.pawl", Spot::thing(n), 0.45, 0.8);
            self.jerks(s, t, V(x * 0.012, 0.010, -0.006));
            self.clenches(s, t + 0.05, 0.55 + 0.15 * i as f32);
            self.winces(s, t, 0.16 + 0.05 * i as f32);
            if i == 1 { s.say(t + 0.35, Voice::Victim, "catches"); }
        }
        // ---- it has it by the upper edge: two blades shut on a plate
        self.carries(s, hold, on, c.b(comes) - 0.22, 0.5, Ease::Soft, [0.0; 3]);
        bill(s, c.rig, c.b(comes) - 0.12, 0.12, 2.6, Ease::Hit);
        s.sound(c.b(comes), "arm.mill.beak", Spot::thing(n), 0.7, 1.0);
        let t = c.b(comes);
        s.peels(t, n);
        self.neck.t = self.neck.t.max(t);
        { let mut h = self.neck; s.takes_as_it_is(c.rig, &mut h, n, hold); self.neck = h; }
        // ---- and up with it: so much at every beat, and every third time it sticks
        let steps = (out - comes).floor().max(3.0) as usize;
        let rise = 0.56 * c.k;
        let sticks = s.dice.below(3);
        s.sound(t + 0.12, "arm.mill.envelope", Spot::thing(n), 0.8, 1.0);
        for i in 0..steps {
            let (a, u) = (c.b(comes + (out - comes) * i as f32 / steps as f32), (i + 1) as f32 / steps as f32);
            let one = beats((out - comes) / steps as f32);
            let to = away(V(0.0, rise * u.powf(1.15), 0.02 * u));
            if i % 3 == sticks && i + 1 < steps {
                self.carries(s, hold, away(V(0.0, rise * (u - 0.6 / steps as f32).max(0.0).powf(1.15), 0.01)), a + one * 0.35, one * 0.3, Ease::Oil, [0.0; 3]);
                s.shake(&self.neck, one * 0.4, 0.005, 19.0);
                s.sound(a + one * 0.4, "arm.mill.strain", Spot::thing(n), 0.40, 0.9);
                self.jerks(s, a + one * 0.4, V(0.0, 0.016, 0.004));
                self.carries(s, hold, to, a + one * 0.92, 0.14, Ease::Hit, [0.0; 3]);
                self.winces(s, a + one * 0.9, 0.30);
                self.clenches(s, a + one * 0.88, 0.9);
            } else {
                self.carries(s, hold, to, a + one * 0.80, one * 0.70, Ease::Oil, [0.0; 3]);
                s.cue(a + 0.2, What::Hurt(0.10));
            }
        }
        s.hum_to(t + 0.3, beats(out - comes) - 0.4, "arm.on.mill.brush", Spot::thing(n), [0.12, 0.22], [0.55, 0.85]);
        s.say(c.b(comes + (out - comes) * 0.45), Voice::Victim, "it comes");
        // (a drop or two runs down where it was)
        s.fx(c.b(out) - 0.2, 1.4, Fx::Oil, Spot::thing(n).off([0.0, -size.y * 0.5, 0.0]), [0.0, -1.0, 0.0], 0.35);
        s.sound(c.b(out), "arm.mill.unstick", Spot::thing(n), 0.6, 0.9);
        self.jerks(s, c.b(out), V(0.0, -0.010, 0.020));
        n
    }
    /// What sits there is pulled at, and falls back.
    fn jerks(&self, s: &mut Score, t: f32, d: Vec3) {
        let (c, q) = (self.c, self.c.q);
        let chest = |d: Vec3| Spot::At(Vec3::from(c.trunk(J::Chest, -90.0).translation) + d);
        let _ = q;
        s.pin(0, J::Chest, t - 0.02, 0.07, chest(d * 2.4), 1.0, Ease::Out);
        s.pin(0, J::Chest, t + 0.10, 0.35, chest(Vec3::ZERO), 1.0, Ease::Soft);
    }
    /// It is held against the pane, and the light comes through wherever something ever went through her; a counter goes along. From beat `from` to beat `to`.
    fn against_the_light(&mut self, s: &mut Score, n: u8, p: Plate, lies: Affine3A, from: f32, to: f32) {
        let c = self.c;
        let k = c.k.min(1.35);
        let pose = at(Vec3::from(PANE) + V(0.0, 0.0, -0.085 * k), Quat::from_rotation_z(s.dice.range(-0.06, 0.06)));
        s.lamp(c.pane(), c.b(from) - 0.9, 0.5, 1.0);
        s.sound(c.b(from) - 0.9, "arm.mill.switch", Spot::At(PANE.into()), 0.5, 1.0);
        self.carries(s, lies, pose, c.b(from), beats(1.7), Ease::Soft, [0.05, 0.22, 0.10]);
        let grade = c.j.grade.clamp(1, 5) as i32;
        let many = ((5 - grade) + s.dice.int(1, 3)).clamp(1, HOLES as i32) as usize;
        let size = c.size(p);
        let room = (to - from - 0.5).max(1.0);
        let step = (room / many as f32).min(0.5);
        let mut was: Vec<Vec3> = vec![];
        for i in 0..many {
            let t = c.b(from + 0.5 + step * i as f32);
            let mut o = Vec3::ZERO;
            for _ in 0..12 {
                o = V(s.dice.range(-0.40, 0.40) * size.x, s.dice.range(-0.36, 0.34) * size.y, 0.0);
                if was.iter().all(|w| w.distance(o) > 0.045) { break; }
            }
            was.push(o);
            // (on the outside, which falls away to the sides)
            let u = o.x / (size.x * 0.5);
            let face = V(o.x, o.y, -size.z * (0.52 - 0.42 * u * u) - 0.004);
            let b = c.id(&format!("hole{i}"));
            s.rides(c.rig, b, 0.0, 0.0, Spot::Thing(n, face), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.shown(b, t, 0.05, true);
            s.shown(b, c.b(to) + 0.1, 0.15, false);
            s.sound(t, "arm.mill.tick", Spot::At(Vec3::from(PANE) - Vec3::Y * 0.55), 0.35, 1.0 + 0.03 * i as f32);
            s.go(c.id("tally0"), Dof::RX, t, 0.12, -36.0 * (i + 1) as f32, Ease::Snap);
        }
        s.go(c.id("tally0"), Dof::RX, c.b(to) + 2.6, 0.7, 0.0, Ease::Soft);
        if c.awake() { s.sees(0, c.b(from) - 0.4, Some(Spot::thing(n))); }
        s.say(c.b(from + 1.2), Voice::Staff, if many > 4 { "many holes" } else { "few holes" });
        s.say(c.b(from + 2.4), Voice::Victim, "holes");
        s.lamp(c.pane(), c.b(to) + 0.1, 0.4, 0.05);
    }
    /// Its outside is turned to her at beat `on`: held before her with the hollow side first. `until`: how long it stays there.
    fn turned_to_her(&mut self, s: &mut Score, n: u8, lies: Affine3A, on: f32, until: f32) {
        let (c, q) = (self.c, self.c.q);
        let p = q.there(CUP) + V(0.70, 0.215, 0.0);
        let looks = |deg: f32, d: Vec3| at(p + d, Quat::from_rotation_y(deg.to_radians()));
        self.carries(s, lies, looks(-88.0, V(0.06, 0.04, 0.0)), c.b(on) - 0.55, beats(1.5), Ease::Soft, [0.0, 0.10, -0.18]);
        self.carries(s, lies, looks(90.0, Vec3::ZERO), c.b(on) + 0.14, 0.46, Ease::Snap, [0.0; 3]);
        s.sound(c.b(on), "arm.mill.sheeted", Spot::thing(n), 0.75, 1.0);
        s.cue(c.b(on), What::Dread(0.6));
        if c.awake() {
            s.sees(0, c.b(on) - 0.8, Some(Spot::thing(n)));
            for e in 0..2 { s.lid(0, e, c.b(on) + 0.15, 0.16, Some(1.2)); s.lid(0, e, c.b(on) + 2.0 + 0.1 * e as f32, 0.4, Some(0.75)); s.lid(0, e, c.b(until), 0.4, None); }
            s.lips(0, c.b(on) + 0.3, 0.3, Some(0.35));
            s.lips(0, c.b(until) - 0.6, 0.5, None);
        }
        s.say(c.b(on) + 1.5, Voice::Victim, "never seen");
        // (it holds it quite still; and once it tilts it, so that the light runs over it)
        let tilt = s.dice.sign() * s.dice.range(7.0, 12.0);
        self.carries(s, lies, at(p, Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(tilt.to_radians())), c.b((on + until) * 0.5) + 0.4, 0.9, Ease::Soft, [0.0; 3]);
        self.carries(s, lies, looks(90.0, Vec3::ZERO), c.b(until), 0.8, Ease::Soft, [0.0; 3]);
    }
    /// It is stood on the cloth on its lower edge, let go, and lies down by itself. Says when it lies.
    fn lays_down(&mut self, s: &mut Score, n: u8, p: Plate, lies: Affine3A, t: f32, long: f32) -> f32 {
        let c = self.c;
        let rest = c.on_the_cloth(p);
        let (r, q) = parts(rest);
        let size = c.size(p);
        // (leaning the way it is going to fall)
        let top = q * Vec3::Y;
        let foot = r - top * size.y * 0.5;
        let lean = Quat::from_rotation_arc(top, (Vec3::Y * 0.95 + top * 0.30).normalize()) * q;
        let stands = at(foot + lean * Vec3::Y * size.y * 0.5 + Vec3::Y * 0.004, lean);
        self.carries(s, lies, Affine3A::from_translation(Vec3::Y * 0.14) * stands, t - 0.7, long - 0.7, Ease::Soft, [0.0, 0.12, 0.0]);
        self.carries(s, lies, stands, t - 0.34, 0.34, Ease::Oil, [0.0; 3]);
        s.sound(t - 0.34, "arm.mill.felt", c.q.on([-0.2, 0.8, 0.0]), 0.35, 1.1);
        bill(s, c.rig, t - 0.30, 0.10, 9.0, Ease::Out);
        let (sp, sq) = parts(stands);
        s.lay(n, t - 0.30, 0.02, Spot::On(c.q.root, sp - c.q.at), sq, Ease::Line, [0.0; 3]);
        { let mut h = self.neck; h.t = h.t.max(t - 0.28); let up = s.told(&h).off([0.0, 0.30, 0.0]); s.to(&mut h, up, 0.30, Ease::Out); self.neck = h; }
        s.lay(n, t - 0.24, 0.24, Spot::On(c.q.root, r - c.q.at), q, Ease::Drop, [0.0; 3]);
        s.sound(t, "arm.mill.plate", c.q.on([-0.2, 0.8, 0.0]), 0.40, 1.1);
        bill(s, c.rig, t + 0.2, 0.3, 0.0, Ease::Soft);
        t
    }

    /// *The back.* `more`: so many beats longer she has it before her.
    fn back(&mut self, s: &mut Score, more: f32) -> f32 {
        let c = self.c;
        let from = if c.brought { 1.9 } else { 0.3 };
        let nape = Vec3::from(c.trunk(J::Neck, -90.0).translation);
        self.turned_away(s, from, from + 1.9, 22.8);
        self.looks(s, from + 0.5, 5.0, nape + V(0.0, -0.05, 0.12));
        s.say(c.b(from + 2.6), Voice::Victim, "looks");
        let n = self.draws_out(s, 5.2, 10.0, 13.75, 22.0);
        s.work = Some(n);
        let hold = c.by_the_top(Plate::Back, 0.050 * c.k);
        // ---- it wants it dark for this
        let dark = s.dice.range(19.5, 20.6);
        let wide = [s.dice.range(0.90, 1.0), s.dice.range(0.86, 1.0)];
        wings(s, c.rig, c.b(dark), 2.4, wide, Ease::Soft);
        s.sound(c.b(dark) + 0.5, "arm.mill.umbrella", Spot::On(c.id("wing.r"), Vec3::NEG_Y * 0.8), 0.65, 1.0);
        s.sound(c.b(dark) + 0.8, "arm.mill.umbrella", Spot::On(c.id("wing.l"), Vec3::NEG_Y * 0.8), 0.50, 0.94);
        s.say(c.b(dark) + 2.2, Voice::Victim, "dark");
        if s.dice.chance(0.5) { s.say(c.b(dark) + 3.2, Voice::Watcher, "wings"); }
        self.against_the_light(s, n, Plate::Back, hold, 23.6, 25.7);
        // ---- meanwhile the padded hands lay the cloth straight where it was
        self.smooths(s, c.b(23.0), c.b(29.0));
        self.turned_to_her(s, n, hold, 27.0, 30.4 + more);
        let fold = c.b(28.4 + more * 0.8);
        wings(s, c.rig, fold, 2.0, [0.0; 2], Ease::Soft);
        s.sound(fold + 1.5, "arm.mill.furl", Spot::On(c.id("body"), Vec3::Y * 0.4), 0.5, 1.0);
        // ---- back to the table with what sits there; and what it was before lies on the cloth
        self.steadies(s, c.b(30.3 + more), c.b(32.4 + more));
        self.turns(s, c.b(30.6 + more), beats(1.7), -90.0, 0.0);
        self.lets_be(s, c.b(32.5 + more));
        let end = self.lays_down(s, n, Plate::Back, hold, c.b(33.4 + more), beats(2.4));
        s.deed(end + 0.05, Deed::Serve(c.stop()));
        if c.awake() { s.sees(0, end - 0.6, Some(Spot::thing(n))); bides(s, &c.q, c.j, c.q.temper, end + 0.6, end + 1.8, Spot::thing(n), c.tip(), [false; 2]); }
        s.say(end + 0.5, Voice::Victim, "on the cloth");
        end + 0.45
    }
    /// Two padded hands draw the cloth straight over the shoulders, and pat it down: it has nothing behind it now.
    fn smooths(&mut self, s: &mut Score, t: f32, until: f32) {
        let c = self.c;
        let swap = s.dice.chance(0.5);
        for (i, h) in [&mut self.l, &mut self.r].into_iter().enumerate() {
            let x = if i == 0 { -1.0f32 } else { 1.0 };
            let on = |a: f32, y: f32| Spot::limb([J::ShoulderL, J::ShoulderR][i], [-x * a * c.k, y * c.k, 0.075 * c.k]);
            let mut u = t + if (i == 0) == swap { 0.0 } else { 0.7 };
            s.open(h, 0.30, 0.3, Ease::Soft);
            while u + 1.6 < until {
                let d = s.dice.range(0.9, 1.2);
                s.by(h, u, 0.4, on(0.02, 0.052), Ease::Soft, [0.0; 3]);
                s.by(h, u + 0.9 * d, 0.8 * d, on(0.10, -0.07), Ease::Soft, [0.0; 3]);
                s.sound(u + 0.3, "arm.mill.glove", on(0.06, 0.0), 0.22, 0.9);
                u += 1.5 * d;
            }
        }
        s.say(t + 0.8, Voice::Staff, "lays it straight");
    }

    // ------------------------------------------------------------- what else can be worn

    /// *Back, shins, forearms*; and, if `show`, every piece is held before her.
    fn all(&mut self, s: &mut Score, show: bool) -> f32 {
        let c = self.c;
        let more = if show { 7.0 } else { 0.0 };
        self.back_of(s, more, show);
        let mut n = 33.6 + more;
        let one = if show { 7.6 } else { 3.1 };
        // ---- the chair goes round with its face to the wall: shins off legs that stay where they are
        let legs: Vec<usize> = { let mut v: Vec<usize> = (0..2).filter(|i| c.has([Part::LegL, Part::LegR][*i])).collect(); s.dice.shuffle(&mut v); v };
        if !legs.is_empty() {
            self.turns(s, c.b(n), beats(1.5), -90.0, 90.0);
            n += 1.6;
            for (i, side) in legs.iter().enumerate() { self.small(s, [Plate::ShinL, Plate::ShinR][*side], c.shin(*side, 90.0), n + one * i as f32, one, show, i == 0); }
            n += one * legs.len() as f32;
            self.turns(s, c.b(n), beats(1.3), 90.0, 0.0);
        } else { self.turns(s, c.b(n), beats(1.5), -90.0, 0.0); n += 0.4; }
        n += 1.9;
        // ---- and forearms off hands that lie on the cloth
        let arms: Vec<usize> = { let mut v: Vec<usize> = (0..2).filter(|i| c.q.arms[*i]).collect(); s.dice.shuffle(&mut v); v };
        for (i, side) in arms.iter().enumerate() { self.small(s, [Plate::ForeL, Plate::ForeR][*side], c.elbow(*side), n + one * i as f32, one, show, i == 0); }
        n += one * arms.len() as f32;
        let end = c.b(n);
        for (i, k) in (0..s.things() as u8).filter(|k| Some(*k) != s.work && s.plate_of(*k).is_some()).collect::<Vec<_>>().into_iter().enumerate() { s.deed(end + 0.02 * i as f32, Deed::Fit(k)); }
        s.deed(end + 0.12, Deed::Serve(c.stop()));
        s.say(end + 0.4, Voice::Victim, "on the cloth");
        end + 0.4
    }
    /// The first half of it: as in [`Heron::back`], but what sits there is not turned to the table yet.
    fn back_of(&mut self, s: &mut Score, more: f32, show: bool) {
        let c = self.c;
        let from = if c.brought { 1.9 } else { 0.3 };
        let nape = Vec3::from(c.trunk(J::Neck, -90.0).translation);
        self.turned_away(s, from, from + 1.9, 22.8);
        self.looks(s, from + 0.5, 5.0, nape + V(0.0, -0.05, 0.12));
        s.say(c.b(from + 2.6), Voice::Victim, "looks");
        let n = self.draws_out(s, 5.2, 10.0, 13.75, 22.0);
        s.work = Some(n);
        let hold = c.by_the_top(Plate::Back, 0.050 * c.k);
        if show {
            wings(s, c.rig, c.b(20.0), 2.4, [1.0, 0.95], Ease::Soft);
            s.sound(c.b(20.0) + 0.5, "arm.mill.umbrella", Spot::On(c.id("wing.r"), Vec3::NEG_Y * 0.8), 0.65, 1.0);
            s.say(c.b(22.4), Voice::Victim, "dark");
        }
        self.against_the_light(s, n, Plate::Back, hold, 23.6, 25.7);
        self.smooths(s, c.b(23.0), c.b(29.0));
        self.turned_to_her(s, n, hold, 27.0, 29.6 + more);
        // (whoever is at the desk waits until she has said something)
        if show { s.say(c.b(28.6), Voice::Staff, "waits for it"); s.say(c.b(33.0), Voice::Victim, "says something"); s.say(c.b(34.6), Voice::Staff, "thank you"); }
        self.lays_down(s, n, Plate::Back, hold, c.b(32.2 + more), beats(2.0));
        self.lets_be(s, c.b(32.4 + more));
    }
    /// One of the small ones: a blade under its edge, a click, and it is off; looked at; and laid with the others. `n`: from which beat on; `one`: how many it has for it.
    #[allow(clippy::too_many_arguments)]
    fn small(&mut self, s: &mut Score, p: Plate, joint: Affine3A, n: f32, one: f32, show: bool, first: bool) {
        let (c, q) = (self.c, self.c.q);
        let i = s.plate(p, c.j.tall);
        let on = joint * p.stands(c.j.tall);
        let size = c.size(p);
        let (_, turn) = parts(on);
        // (from above, along it: however it lies, the bill comes from the wall and from over it)
        let d = turn.inverse() * V(0.0, -0.90, -0.42).normalize();
        let edge = if (turn * Vec3::Y).y > 0.4 { size.y * 0.44 } else { 0.0 };
        let side = if edge > 0.0 { 0.0 } else { size.x * 0.40 };
        let up = if (turn * Vec3::X).z > 0.0 { side } else { -side };
        let across = turn.inverse() * if edge > 0.0 { Vec3::X } else { turn * Vec3::Y };
        let lies = lies_in(BILL, V(up, edge, 0.004), d, across);
        let t = crate::pulse::on_beat(c.b(n + 1.1));
        self.carries(s, lies, Affine3A::from_translation(V(0.0, 0.26, 0.10)) * on, t - 0.75, 0.8, Ease::Soft, [0.0, 0.08, 0.0]);
        bill(s, c.rig, t - 0.75, 0.3, 8.0, Ease::Out);
        self.carries(s, lies, on, t - 0.12, 0.55, Ease::Stalk, [0.0; 3]);
        bill(s, c.rig, t - 0.10, 0.10, 2.4, Ease::Hit);
        s.sound(t, "arm.mill.snick", Spot::thing(i), 0.7, 1.05);
        s.sound(t + 0.02, "arm.mill.beak", Spot::thing(i), 0.45, 1.2);
        s.peels(t, i);
        self.winces(s, t, 0.32);
        if matches!(p, Plate::ForeL | Plate::ForeR) { let a = Limb::On(0, (p == Plate::ForeR) as usize); if c.awake() { s.bends(a, FINGERS, t, 0.10, Some(58.0), Ease::Snap); s.bends(a, FINGERS, t + 0.7, 0.8, Some(10.0), Ease::Soft); } }
        self.neck.t = self.neck.t.max(t);
        { let mut h = self.neck; s.takes_as_it_is(c.rig, &mut h, i, lies); self.neck = h; }
        self.carries(s, lies, Affine3A::from_translation(V(0.0, 0.30, 0.06)) * on, t + 0.55, 0.40, Ease::Out, [0.0; 3]);
        s.fx(t + 0.05, 0.4, Fx::Shards, Spot::thing(i), [0.0, 1.0, 0.0], 0.25);
        if first { s.say(t + 0.5, Voice::Victim, if matches!(p, Plate::ShinL | Plate::ShinR) { "shins" } else { "forearms" }); }
        let last = c.b(n + one) - 0.05;
        if show {
            // ---- before her, its outside to her, for as long as it takes her to know it again
            let p0 = q.there(CUP) + V(0.58, 0.20, 0.0);
            self.carries(s, lies, at(p0, Quat::from_rotation_y(FRAC_PI_2)), t + 1.7, 1.1, Ease::Soft, [0.0, 0.15, 0.0]);
            if c.awake() { s.sees(0, t + 0.4, Some(Spot::thing(i))); }
            self.considers(s, t + 2.6, s.rolled_to(self.neck.arm));
            let tilt = s.dice.sign() * 0.30;
            self.carries(s, lies, at(p0, Quat::from_rotation_y(FRAC_PI_2 + tilt)), t + 3.6, 0.9, Ease::Soft, [0.0; 3]);
            self.carries(s, lies, at(p0, Quat::from_rotation_y(FRAC_PI_2)), last - 1.6, 0.9, Ease::Soft, [0.0; 3]);
        }
        self.lays_small(s, i, p, lies, last, if show { 1.5 } else { 1.0 });
    }
    /// Laid with the others: it is let go a finger's breadth over the cloth.
    fn lays_small(&mut self, s: &mut Score, i: u8, p: Plate, lies: Affine3A, t: f32, long: f32) {
        let c = self.c;
        let rest = c.on_the_cloth(p);
        let (r, q) = parts(rest);
        // (tilted, as one lets a coin slide out of one's hand)
        let over = at(r + V(0.0, 0.075, 0.03), Quat::from_rotation_x(-0.55) * q);
        self.carries(s, lies, over, t - 0.22, long - 0.22, Ease::Soft, [0.0, 0.14, 0.0]);
        bill(s, c.rig, t - 0.20, 0.10, 8.0, Ease::Out);
        let (op, oq) = parts(over);
        s.lay(i, t - 0.20, 0.02, Spot::On(c.q.root, op - c.q.at), oq, Ease::Line, [0.0; 3]);
        s.lay(i, t - 0.16, 0.16, Spot::On(c.q.root, r - c.q.at), q, Ease::Drop, [0.0; 3]);
        s.sound(t, "arm.mill.plate", c.q.on([-0.05, 0.8, 0.0]), 0.35, 1.35);
        { let mut h = self.neck; h.t = h.t.max(t - 0.14); let up = s.told(&h).off([0.0, 0.26, 0.05]); s.to(&mut h, up, 0.30, Ease::Out); self.neck = h; }
        bill(s, c.rig, t + 0.12, 0.25, 0.0, Ease::Soft);
    }

    // ------------------------------------------------------------- the shoulders

    /// *The shoulders.* Both at once: a blade under either cap, two clicks, and they are off like two lids; what was round there is square now.
    fn caps(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let from = if c.brought { 1.9 } else { 0.2 };
        let two: Vec<usize> = (0..2).filter(|i| c.q.arms[*i]).collect();
        let nape = Vec3::from(c.trunk(J::Neck, -90.0).translation);
        self.turned_away(s, from, from + 1.8, 5.6);
        self.looks(s, from + 0.4, 4.6, nape + V(0.0, 0.02, 0.05));
        s.say(c.b(from + 2.6), Voice::Victim, "looks");
        if two.is_empty() { self.lets_be(s, c.b(6.0)); return self.nothing_there(s, 6.0); }
        self.lets_be(s, c.b(5.7));
        // ---- the bill from above and behind, turned a quarter, and wide open: a tip at either shoulder
        let things: Vec<(usize, u8)> = two.iter().map(|i| (*i, s.plate([Plate::CapL, Plate::CapR][*i], c.j.tall))).collect();
        s.work = Some(things[0].1);
        let sh = [Vec3::from(c.trunk(J::ShoulderL, -90.0).translation), Vec3::from(c.trunk(J::ShoulderR, -90.0).translation)];
        let half = (sh[1].x - sh[0].x) * 0.5;
        let l = BILL - 0.180;
        let wide = 2.0 * (half / l).min(0.62).asin().to_degrees();
        // (where the tip of the shut bill would be, so that both blades come to lie in the seam under the caps)
        let drop = l * (1.0 - (wide * 0.5).to_radians().cos());
        let mid = (sh[0] + sh[1]) * 0.5 + V(0.0, 0.004 * c.k, 0.0);
        let way = V(0.0, -0.93, -0.36).normalize();
        let quarter = s.dice.sign() * 90.0;
        let over = |d: Vec3| mid + d + way * drop;
        self.neck.t = self.neck.t.max(c.b(4.7));
        s.roll(&self.neck, quarter, 0.8, Ease::Soft);
        self.goes(s, over(V(0.0, 0.40, 0.16)), way, c.b(5.6), 0.9, Ease::Soft, [0.0; 3]);
        s.cue(c.b(5.6), What::Dread(0.3));
        self.both_blades(s, c.b(5.3), 0.6, wide * 1.12, Ease::Soft);
        self.goes(s, over(Vec3::ZERO), way, c.b(6.0) + 0.25, 0.5, Ease::Stalk, [0.0; 3]);
        self.both_blades(s, c.b(6.0) + 0.3, 0.4, wide, Ease::Soft);
        s.sound(c.b(6.0) + 0.3, "arm.mill.tap", Spot::At(mid), 0.35, 1.2);
        s.say(c.b(7.4), Voice::Victim, "under the shoulders");
        // ---- two clicks
        let mut order = things.clone();
        s.dice.shuffle(&mut order);
        let when = [[10.0f32, 12.0], [9.0, 12.0], [10.0, 13.0], [9.5, 11.5]][s.dice.below(4)];
        // (one of them may sit fast, and want to be asked twice)
        let fast = s.dice.below(3);
        for (k, (i, n)) in order.iter().enumerate() {
            let t = c.b(when[k]);
            let x = if *i == 0 { -1.0f32 } else { 1.0 };
            if k == fast {
                s.roll(&Hand { arm: self.neck.arm, t: t - 0.62 }, quarter + x * 3.0, 0.12, Ease::Hit);
                s.roll(&Hand { arm: self.neck.arm, t: t - 0.40 }, quarter, 0.16, Ease::Out);
                s.sound(t - 0.60, "arm.mill.strain", Spot::thing(*n), 0.45, 1.2);
                self.jerks(s, t - 0.60, V(x * 0.007, 0.006, 0.0));
                self.winces(s, t - 0.60, 0.25);
            }
            s.roll(&Hand { arm: self.neck.arm, t: t - 0.03 }, quarter + x * 5.0, 0.08, Ease::Hit);
            s.roll(&Hand { arm: self.neck.arm, t: t + 0.10 }, quarter, 0.25, Ease::Soft);
            s.sound(t, "arm.mill.snick", Spot::thing(*n), 0.8, 0.9 + 0.08 * k as f32);
            s.sound(t + 0.03, "arm.mill.pawl", Spot::thing(*n), 0.5, 0.85);
            self.jerks(s, t, V(x * 0.014, 0.012, 0.0));
            self.clenches(s, t + 0.05, 0.8);
            self.winces(s, t, 0.35);
        }
        if order.len() == 1 { s.sound(c.b(12.0), "arm.mill.snick", Spot::At(sh[1 - order[0].0]), 0.35, 1.3); s.say(c.b(12.6), Voice::Staff, "one is not there"); }
        // ---- and off, both at once, like two lids
        let off = c.b(16.0);
        for (i, n) in &things {
            let blade = c.id(if (*i == 1) == (quarter > 0.0) { "bill.l" } else { "bill.u" });
            // (as it lies on the end of its blade just then)
            let p = [Plate::CapL, Plate::CapR][*i];
            let on = c.trunk([J::ShoulderL, J::ShoulderR][*i], -90.0) * p.stands(c.j.tall);
            let x = self.blade_at(s, blade, over(Vec3::ZERO), way, quarter, wide);
            let (o, tq) = parts(x.inverse() * on);
            s.peels(off + 0.01 * *i as f32, *n);
            s.lay(*n, off + 0.01 * *i as f32, 0.04, Spot::On(blade, o), tq, Ease::Line, [0.0; 3]);
        }
        s.sound(off, "arm.mill.beak", Spot::At(mid), 0.7, 0.9);
        s.sound(off + 0.06, "arm.mill.lid", Spot::At(mid), 0.6, 1.1);
        self.clenches(s, off, 1.0);
        self.winces(s, off, 0.5);
        self.goes(s, over(V(0.0, 0.32, 0.06)), way, off + 0.55, 0.5, Ease::Out, [0.0; 3]);
        s.say(off + 1.1, Voice::Victim, "caps off");
        // ---- against the light, the one beside the other
        s.lamp(c.pane(), c.b(18.6), 0.5, 1.0);
        s.sound(c.b(18.6), "arm.mill.switch", Spot::At(PANE.into()), 0.5, 1.0);
        let down = V(0.02, -0.985, 0.17).normalize();
        self.goes(s, Vec3::from(PANE) + V(0.0, -0.02, -0.10), down, c.b(20.0), beats(2.2), Ease::Soft, [0.0, 0.20, 0.0]);
        if c.awake() { s.sees(0, c.b(19.0), Some(Spot::thing(things[0].1))); }
        self.considers(s, c.b(21.0), quarter + s.dice.clone().sign() * 14.0);
        // (and a counter goes along, a tooth for every hole that light comes through)
        for i in 0..1 + s.dice.below(5) { let u = c.b(20.3 + 0.36 * i as f32) + s.dice.range(-0.05, 0.05); s.sound(u, "arm.mill.tick", Spot::At(PANE.into()), 0.30, 1.1); }
        s.roll(&Hand { arm: self.neck.arm, t: c.b(22.4) }, quarter, 0.5, Ease::Soft);
        s.say(c.b(21.4), Voice::Staff, "a pair");
        s.lamp(c.pane(), c.b(23.6), 0.4, 0.05);
        // ---- meanwhile what sits there goes back to the table
        self.steadies(s, c.b(18.4), c.b(20.6));
        self.turns(s, c.b(18.7), beats(1.6), -90.0, 0.0);
        self.lets_be(s, c.b(20.8));
        if c.awake() { bides(s, &c.q, c.j, c.q.temper, c.b(22.6), c.b(25.6), c.q.over_there(), c.tip(), [false; 2]); }
        s.say(c.b(23.4), Voice::Victim, "square");
        // ---- side by side on the cloth, the hollow side up
        let cloth = c.q.at + V(FELT[0], FELT[1] + 0.10, 0.0);
        let turn = quarter + 90.0 * if quarter > 0.0 { 1.0 } else { -1.0 };
        s.roll(&Hand { arm: self.neck.arm, t: c.b(24.0) }, turn, 1.2, Ease::Soft);
        self.goes(s, cloth + V(0.0, 0.26, 0.04), V(0.0, -0.97, -0.24), c.b(25.8), beats(1.9), Ease::Soft, [0.0, 0.15, 0.0]);
        self.goes(s, cloth + V(0.0, 0.03, 0.02), V(0.0, -0.97, -0.24), c.b(27.0) - 0.16, 0.8, Ease::Oil, [0.0; 3]);
        for (i, n) in &things {
            let (r, q) = parts(c.on_the_cloth([Plate::CapL, Plate::CapR][*i]));
            s.lay(*n, c.b(27.0) - 0.16, 0.16, Spot::On(c.q.root, r - c.q.at), q, Ease::Drop, [0.0; 3]);
        }
        s.sound(c.b(27.0), "arm.mill.plate", c.q.on([-0.17, 0.8, 0.1]), 0.55, 1.0);
        s.sound(c.b(27.0) + 0.05, "arm.mill.plate", c.q.on([-0.17, 0.8, -0.1]), 0.50, 1.12);
        s.cue(c.b(27.0), What::Dread(0.3));
        self.both_blades(s, c.b(27.0) + 0.15, 0.5, 0.0, Ease::Soft);
        self.goes(s, cloth + V(0.0, 0.46, 0.06), V(0.0, -0.97, -0.24), c.b(28.0), 0.7, Ease::Out, [0.0; 3]);
        s.roll(&Hand { arm: self.neck.arm, t: c.b(27.6) }, 0.0, 1.4, Ease::Soft);
        if let Some((_, n)) = things.get(1) { s.deed(c.b(27.0) + 0.05, Deed::Fit(*n)); }
        s.deed(c.b(27.0) + 0.10, Deed::Serve(c.stop()));
        if c.awake() { s.sees(0, c.b(26.6), Some(Spot::thing(things[0].1))); }
        s.say(c.b(28.0), Voice::Victim, "two lids");
        c.b(28.3)
    }
    /// The blades by themselves, both of them as far from the middle.
    fn both_blades(&self, s: &mut Score, t: f32, long: f32, deg: f32, e: Ease) {
        s.go(self.c.id("bill.u"), Dof::RX, t, long, deg * 0.5, e);
        s.go(self.c.id("bill.l"), Dof::RX, t, long, -deg * 0.5, e);
    }
    /// How a blade stands in the room while the tip of the shut bill would be there and it is so far open.
    fn blade_at(&self, _: &Score, blade: Id, tip: Vec3, way: Vec3, roll: f32, wide: f32) -> Affine3A {
        let x = crate::phrases::tool_at(self.c.rig, self.neck.arm, tip, way, roll);
        let up = blade == self.c.id("bill.u");
        x * self.c.rig.bones[blade as usize].rest * Affine3A::from_rotation_x((if up { wide } else { -wide } * 0.5).to_radians())
    }

    // ------------------------------------------------------------- what holds it up

    /// *What holds it up.* Seventeen bones, one to a beat, out of the ring of the neck; and what sits there leans forward on to the table, and is put straight.
    fn spine(&mut self, s: &mut Score) -> f32 {
        let (c, q) = (self.c, self.c.q);
        let from = if c.brought { 1.9 } else { 0.2 };
        let nape = Vec3::from(c.trunk(J::Neck, 0.0).translation);
        let work = s.making(Spot::On(q.root, cradle::lies(cradle::kind_of("backbone")).at.into()), cradle::lies(cradle::kind_of("backbone")).turn);
        s.size(work, 0.0, 0.001, 0.0, Ease::Line);
        self.steadies(s, c.b(from + 1.2), c.b(26.6));
        self.looks(s, from, 5.4, nape + V(0.02, 0.0, 0.06));
        s.say(c.b(from + 2.2), Voice::Victim, "looks");
        // ---- the ring that the leads go in by is lifted aside; the bill goes in, and has the topmost by its spur
        let way = V(-0.10, -0.97, -0.20).normalize();
        self.goes(s, nape + V(0.03, 0.34, 0.07), way, c.b(6.6), 0.9, Ease::Soft, [0.0; 3]);
        bill(s, c.rig, c.b(6.4), 0.4, 11.0, Ease::Out);
        s.cue(c.b(6.6), What::Dread(0.4));
        self.goes(s, nape + V(0.0, -0.035 * c.k, 0.0), way, c.b(9.0), beats(2.2), Ease::Stalk, [0.0; 3]);
        s.say(c.b(7.6), Voice::Victim, "goes in");
        bill(s, c.rig, c.b(10.0) - 0.10, 0.10, 3.0, Ease::Hit);
        s.sound(c.b(10.0), "arm.mill.beak", Spot::At(nape), 0.75, 0.85);
        self.winces(s, c.b(10.0), 0.4);
        // ---- up it comes, bone after bone: every one of them has its click
        let root = c.id("root");
        let cord = c.rig.cord("bones");
        s.rides(c.rig, root, 0.0, 0.0, Spot::limb(J::Neck, [0.0, -0.030 * c.k, 0.0]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.pays(c.rig, cord, 0.0, 0.0, 0.0, Ease::Line);
        s.shown(root, c.b(10.0) + 0.02, 0.03, true);
        let long = BONES as f32 * BONE;
        // (whoever has a larger back has it longer: so it is lifted farther, and the bones lie as far apart as they are long)
        let sway = s.dice.range(-0.10, 0.10);
        let up = |u: f32| nape + V(0.06 * u + sway * (u * PI).sin(), -0.035 * c.k + (long + 0.05) * u, 0.10 * u);
        let slow = [s.dice.int(3, 6) as usize, s.dice.int(9, 14) as usize];
        let keeps = rhythm(&mut s.dice);
        for i in 0..BONES {
            let (t, u) = (c.b(10.0 + i as f32 + if slow.contains(&i) { 0.0 } else { 0.5 * keeps[i % 4] }), (i + 1) as f32 / BONES as f32);
            let hard = slow.contains(&i);
            if hard {
                s.shake(&Hand { arm: self.neck.arm, t }, beats(0.45), 0.006, 21.0);
                s.sound(t, "arm.mill.strain", Spot::At(nape), 0.5, 0.95);
            }
            let (a, l) = if hard { (t + beats(0.5), 0.12) } else { (t + 0.04, 0.24) };
            self.goes(s, up(u), way, a + l, l, if hard { Ease::Hit } else { Ease::Oil }, [0.0; 3]);
            s.pays(c.rig, cord, a, l, long * u, if hard { Ease::Hit } else { Ease::Oil });
            s.sound(if hard { t + beats(0.5) } else { t }, "arm.mill.bones", Spot::At(nape), 0.62, 1.12 - 0.022 * i as f32);
            let how = s.dice.range(0.85, 1.2);
            s.cue(t, What::Hurt((0.12 + 0.012 * i as f32) * how));
            // (what it held up gives a little with every one)
            s.fold(0, a, l, 0.10 * u * u, Ease::Soft);
            if i % 4 == 1 { self.clenches(s, a, 0.5 + 0.4 * u); }
            if hard { self.winces(s, a, 0.45); }
        }
        s.fx(c.b(12.0), beats(14.0), Fx::Oil, Spot::limb(J::Neck, [0.0; 3]), [0.0, -1.0, 0.0], 0.25);
        if c.awake() { s.sees(0, c.b(9.4), Some(c.tip())); s.sees(0, c.b(14.0), Some(Spot::At(nape + Vec3::Y * 0.2))); s.sees(0, c.b(20.0), Some(c.tip())); }
        s.say(c.b(14.6), Voice::Victim, "bone by bone");
        s.say(c.b(18.6), Voice::Staff, "counts");
        s.say(c.b(22.6), Voice::Victim, "still more");
        if s.dice.chance(0.5) { s.say(c.b(20.6), Voice::Watcher, "a spine"); }
        // ---- it is out. What sits there leans forward on to the table
        let out = c.b(26.6);
        self.a_little_back(s, out);
        let last = up(1.0);
        s.rides(c.rig, root, out, 0.45, Spot::At(last + V(0.0, -long, 0.02)), Quat::IDENTITY, Ease::Soft, [0.06, 0.0, 0.0]);
        s.sound(out, "arm.mill.root_in", Spot::At(nape), 0.5, 0.8);
        let fall = c.b(27.0);
        self.slumps(s, fall);
        s.say(fall + 1.2, Voice::Victim, "leans");
        // ---- it hangs from the bill, and is let down on the cloth, end first
        let lies = cradle::lies(cradle::kind_of("backbone"));
        let (a, d) = (q.at + Vec3::from(lies.at), lies.turn * Vec3::NEG_Y);
        let end = |u: f32| a + d * (long * 0.98 * u);
        self.goes(s, end(0.0) + V(0.0, long * 0.92, 0.0) + d * 0.10, V(0.0, -0.98, -0.14), c.b(28.0), beats(1.3), Ease::Soft, [0.0, 0.08, 0.0]);
        s.rides(c.rig, root, c.b(26.9), beats(1.1), Spot::At(end(1.0) + V(0.0, 0.10, 0.0)), Quat::IDENTITY, Ease::Soft, [0.0, 0.04, 0.0]);
        s.rides(c.rig, root, c.b(28.0), 0.25, Spot::At(end(1.0)), Quat::IDENTITY, Ease::Oil, [0.0; 3]);
        self.goes(s, end(0.0) + V(0.0, 0.03, 0.0), V(0.0, -0.98, -0.14), c.b(29.0), beats(0.8), Ease::Oil, [0.0; 3]);
        for i in 0..4 { s.sound(c.b(28.2) + 0.17 * i as f32, "arm.mill.bones", Spot::At(end(1.0 - 0.3 * i as f32)), 0.30, 1.3 + 0.05 * i as f32); }
        // ---- there it lies, and is a thing
        let t = c.b(29.0) + 0.05;
        s.size(work, t, 0.02, 1.0, Ease::Line);
        s.shown(root, t, 0.02, false);
        bill(s, c.rig, t, 0.15, 10.0, Ease::Out);
        s.deed(t + 0.02, Deed::Serve(c.stop()));
        s.say(t + 0.5, Voice::Victim, "it lies there");
        t + 0.35
    }
    /// It leans forward until it lies on the cloth; and two padded hands put it straight.
    fn slumps(&mut self, s: &mut Score, t: f32) {
        let (c, q) = (self.c, self.c.q);
        // (from the waist: the chair has the rest)
        let (sn, co) = 13f32.to_radians().sin_cos();
        s.pin(0, J::Chest, t - 0.30, 0.34, q.on((q.sits.seat + V(-sn * 0.262 * c.k, co * 0.262 * c.k, 0.0)).into()), 0.4, Ease::Soft);
        s.fold(0, t - 0.30, 0.34, 0.38, Ease::In);
        s.sound(t, "arm.mill.set", q.on([0.10, 0.85, 0.0]), 0.75, 0.8);
        s.cue(t, What::Jolt(0.06));
        s.cue(t, What::Dread(0.5));
        for i in 0..2 { if q.arms[i] { s.bends(Limb::On(0, i), FINGERS, t, 0.2, Some(4.0), Ease::Out); } }
        for p in [Part::ArmL, Part::ArmR] { s.numbs(0, p, t, true); s.numbs(0, p, t + beats(1.7), !c.awake()); }
        if c.awake() { s.sees(0, t - 0.2, Some(q.over_there())); for e in 0..2 { s.lid(0, e, t, 0.1, Some(1.2)); s.lid(0, e, t + 1.6, 0.5, None); } }
        // ---- by the shoulders, up again; and it stays, more or less
        let up = t + beats(0.95);
        self.steadies(s, up, up + beats(1.3));
        let left = s.dice.range(5.0, 11.0);
        q.leans_over(s, up + 0.15, beats(0.85), left * 0.6);
        s.fold(0, up + 0.15, beats(0.85), left * 0.008, Ease::Soft);
        self.lets_be(s, up + beats(1.4));
        s.say(up + 0.6, Voice::Staff, "puts it straight");
    }

    // ------------------------------------------------------------- nothing to be done

    /// Whoever has not got what is wanted: it looks for it all the same, on both sides, and goes away.
    fn nothing_there(&mut self, s: &mut Score, n: f32) -> f32 {
        let c = self.c;
        let nape = Vec3::from(c.trunk(J::Neck, -90.0).translation);
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
            let t = c.b(n + 2.0 * i as f32 + 1.0);
            self.goes(s, nape + V(x * 0.24, 0.02, 0.10), V(-x * 0.2, -0.9, -0.35), t, 0.9, Ease::Stalk, [0.0, 0.05, 0.0]);
            s.sound(t, "arm.mill.tap", c.tip(), 0.3, 1.2);
            self.considers(s, t + 0.3, x * 30.0);
        }
        s.say(c.b(n + 4.0), Voice::Staff, "one is not there");
        self.turns(s, c.b(n + 4.0), beats(1.6), -90.0, 0.0);
        s.deed(c.b(27.0), Deed::Serve(c.stop()));
        s.sound(c.b(27.0), "arm.mill.beak", c.tip(), 0.4, 1.0);
        s.roll(&Hand { arm: self.neck.arm, t: c.b(n + 6.0) }, 0.0, 0.8, Ease::Soft);
        self.goes(s, Vec3::from(REST.0), REST.1.into(), c.b(n + 8.0), 1.8, Ease::Soft, [0.0; 3]);
        c.b(27.3)
    }
    /// The table only stands here: it is looked at, from both sides, and nothing is taken.
    fn looks_on(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let long = if c.j.much > 1.0 && c.j.option as usize >= MAKE.options.len() { c.j.much } else { 20.0 };
        let mut n = 0.6;
        let she = c.q.there(CUP) + V(0.10, 0.25, 0.0);
        while n + 4.5 < long {
            let what = match s.dice.weighted(&[1.4, if c.q.trunk { 1.0 } else { 0.0 }, 0.7]) { 0 => she, 1 => Vec3::from(c.trunk(J::Neck, 0.0).translation), _ => c.q.at + Vec3::from(FELT) };
            let o = V(s.dice.range(0.10, 0.45), s.dice.range(0.35, 0.60), s.dice.range(0.35, 0.60));
            self.goes(s, what + o, -o, c.b(n + 1.6), 1.7, Ease::Soft, [0.0, 0.1, 0.0]);
            if c.awake() { s.sees(0, c.b(n + 1.0), Some(c.tip())); }
            self.considers(s, c.b(n + 1.9), s.dice.clone().sign() * 38.0);
            if s.dice.chance(0.5) { self.considers(s, c.b(n + 3.1), -s.dice.clone().sign() * 24.0); }
            n += s.dice.range(3.6, 5.4);
        }
        // (some of them look at the machine, and some at who sits there, and will not have it that they know them)
        if c.awake() { let (a, sees) = (s.dice.range(2.5, 6.0), s.dice.chance(0.4) && c.q.trunk); if sees { s.sees(0, c.b(a) - 0.5, Some(c.q.over_there())); } s.say(c.b(a), Voice::Victim, if sees { "a stranger" } else { "what is that" }); }
        s.roll(&Hand { arm: self.neck.arm, t: c.b(long - 1.2) }, 0.0, 0.8, Ease::Soft);
        let _ = (faces_fire(), tool_for);
        c.b(long)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{harp, husk, last, lines, rasp, saddler};
    use super::*;
    use crate::score::What;

    /// The five that work on what she was, as far as they are there: as long as there is only a plinth in the place of one it has hardly anything to say yet, and nothing is asked of it.
    fn five() -> Vec<Make> {
        [husk::MAKE, last::MAKE, rasp::MAKE, harp::MAKE, saddler::MAKE].into_iter().filter(|m| lines(m.id).len() >= 40).collect()
    }
    /// One of many people that they may be given, by number: large and small, with one arm, with none, with one leg; asleep; in every temper.
    fn job(option: u8, n: u64) -> Job {
        let mut d = crate::dice::Dice::new(crate::dice::mix(n.wrapping_mul(0x9E37) ^ (option as u64) << 32));
        let without = [0, 0, Part::ArmL.bit(), 0, Part::ArmR.bit(), Part::ArmL.bit() | Part::ArmR.bit(), Part::LegR.bit(), 0][(n % 8) as usize];
        Job { option, seed: n, has: 0b111111 & !without, tall: d.range(1.42, 2.05), grade: 1 + d.below(5) as u8, awake: n % 5 != 4, cruel: d.f(), fight: d.f(), much: [0.5, 0.0, 9.0, 26.0][(n / 2 % 4) as usize], temper: (n % 8) as u8, asked: [0, 0, 1, 2][(n / 3 % 4) as usize], at: V(d.range(-1.2, 1.2), 1.6, -2.6), ..Default::default() }
    }
    /// Every job there is at them, in both houses, with so many people to each.
    fn every_job(runs: u64, mut look: impl FnMut(&Make, &Rig, &Job, &Score, &str)) {
        for m in five() {
            for house in 0..2u8 {
                let spec = Spec { long: 6.0, house, variant: house };
                let rig = m.bones(&spec);
                for o in 0..m.options.len() {
                    for n in 0..runs {
                        let j = job(o as u8, n);
                        look(&m, &rig, &j, &(m.score)(&rig, &spec, &j), &format!("{} {}, house {house}, {n}, who has {:06b}", m.id, m.options[o].id, j.has));
                    }
                }
            }
        }
    }
    /// The shell of a part comes off once, of a part that is there; both of a pair, if both are there; and not a second after the thing it was wanted for has been served. Nobody but the heron does it.
    #[test]
    fn a_plate_comes_off_whole_and_once_and_only_where_there_is_one() {
        let mut bad = vec![];
        every_job(16, |m, _, j, s, name| {
            let off: Vec<(f32, Part)> = s.cues.iter().filter_map(|c| match c.what { What::Deed(Deed::Peel(p)) => Some((c.t, p)), _ => None }).collect();
            let mut say = |what: String| bad.push(format!("{name}: {what}"));
            if m.id != "husk" { if !off.is_empty() { say(format!("{off:?}")); } return; }
            let served = s.cues.iter().find(|c| matches!(c.what, What::Deed(Deed::Serve(_)))).map(|c| c.t);
            for (i, (t, p)) in off.iter().enumerate() {
                if j.has & p.bit() == 0 { say(format!("{p:?} at {t:.2}, and they have none")); }
                if off[..i].iter().any(|q| q.1 == *p) { say(format!("{p:?} twice")); }
                if served.is_some_and(|q| q < *t) { say(format!("{p:?} at {t:.2}, when it has been served")); }
            }
            let (arms, legs): (Vec<Part>, Vec<Part>) = ([Part::ArmL, Part::ArmR].into_iter().filter(|p| j.has & p.bit() != 0).collect(), [Part::LegL, Part::LegR].into_iter().filter(|p| j.has & p.bit() != 0).collect());
            let want: Vec<Part> = match m.options[j.option as usize].id { "back" => vec![Part::Torso], "all" | "show" => [vec![Part::Torso], legs, arms].concat(), "caps" => arms, _ => vec![] };
            for p in &want { if !off.iter().any(|q| q.1 == *p) { say(format!("their {p:?} is still on them")); } }
            for (_, p) in &off { if !want.contains(p) { say(format!("nobody has asked for their {p:?}")); } }
        });
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// Once in every job, and last of all: whatever is cut, wound off, fastened or has split has been so before that.
    #[test]
    fn what_is_served_is_finished() {
        let mut bad = vec![];
        every_job(12, |_, _, _, s, name| {
            let deeds: Vec<(f32, Deed)> = s.cues.iter().filter_map(|c| match c.what { What::Deed(d) => Some((c.t, d)), _ => None }).collect();
            let served: Vec<f32> = deeds.iter().filter(|d| matches!(d.1, Deed::Serve(_))).map(|d| d.0).collect();
            if served.len() != 1 { bad.push(format!("{name}: it is served {} times", served.len())); return; }
            for (t, d) in &deeds { if *t > served[0] && matches!(d, Deed::Peel(_) | Deed::Unwind(_) | Deed::Fit(_) | Deed::Wrong(_) | Deed::Ask | Deed::Off(..)) { bad.push(format!("{name}: {d:?} at {t:.2}, and it has been served at {:.2}", served[0])); } }
        });
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// The parts of a machine are worked out once, in the order they were made: so what a hand carries has to be made after the hand, and what it reaches for before it. Otherwise it hangs a picture behind.
    #[test]
    fn nothing_goes_by_what_is_worked_out_only_after_it() {
        let mut bad = std::collections::BTreeSet::new();
        every_job(3, |m, rig, j, s, _| {
            for i in 0..(s.long * 3.0) as usize {
                let mut p = rig.still();
                s.pose(&mut p, i as f32 / 3.0);
                let on = |q: Spot| match q { Spot::On(b, _) => vec![b], Spot::Thing(i, _) => p.things.get(i as usize).map_or(vec![], |r| [r.from.0, r.to.0].into_iter().filter_map(|q| match q { Spot::On(b, _) => Some(b), _ => None }).collect()), _ => vec![] };
                let way = |w: Way| match w { Way::With(b, _) => vec![b], Way::To(q) => on(q), _ => vec![] };
                let mut say = |who: &str, me: Id, by: Vec<Id>| for b in by { if b > me { bad.insert(format!("{} {}: \"{who}\" goes by \"{}\"", m.id, m.options[j.option as usize].id, rig.bones[b as usize].name)); } };
                for (b, r) in p.rides.iter().filter(|r| p.grow[r.0 as usize].x > 0.1) { say(&rig.bones[*b as usize].name, *b, [on(r.from.0), on(r.to.0)].concat()); }
                for (a, r) in rig.arms.iter().zip(&p.reach) { if let Some(r) = r { say(&a.name, a.foot, [on(r.to), way(r.way.1), if r.mix < 1.0 { on(r.from) } else { vec![] }].concat()); } }
            }
        });
        assert!(bad.is_empty(), "{}", bad.into_iter().collect::<Vec<_>>().join("\n"));
    }
    /// A great house has eight of them side by side.
    #[test]
    fn none_of_them_is_heavier_than_a_house_can_carry() {
        for m in five() {
            for (house, variant) in [(0u8, 0u8), (1, 1), (0, 2)] {
                let r = m.rig(&Spec { long: 6.0, house, variant });
                assert!(r.idx.len() / 3 <= 30_000 && r.bones.len() <= 260 && r.w.max(r.h) <= 1024, "{}: {} triangles, {} parts, painted on {}x{}", m.id, r.idx.len() / 3, r.bones.len(), r.w, r.h);
            }
        }
    }
    /// Whoever sits there talks as they do, and not as anybody would.
    #[test]
    fn people_of_every_temper_have_something_of_their_own_to_say_there() {
        for m in five() {
            let own = |t: Temper| lines(m.id).iter().filter(|l| l.who == Voice::Victim && l.temper == t).count();
            for t in [Temper::Pleads, Temper::Talks, Temper::Proud, Temper::Numb, Temper::Warns, Temper::Fights] { assert!(own(t) >= 5, "{}: {t:?} have {} lines", m.id, own(t)); }
            assert!(lines(m.id).len() >= 100, "{} has {} lines", m.id, lines(m.id).len());
        }
    }
    /// With everybody there might be, in both houses, at every moment: some minutes.
    #[test]
    #[ignore]
    fn nothing_is_wrong_at_any_of_the_five_whoever_sits_there() {
        let bad: Vec<String> = five().iter().flat_map(|m| crate::check::everybody(m, 6).into_iter().map(|b| format!("{}: {b}", m.id)).collect::<Vec<_>>()).collect();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
