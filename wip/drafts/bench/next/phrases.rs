//! What arms do over and over, never twice the same way: come near, make sure, take hold, undo bolts, cut, pull, carry, look somebody over, hand
//! on, wait. A station says what is to be done; how it is done is thrown here, out of the score's own dice, by how it is worked (`Hands`).

use crate::body::{Part, J};
use crate::kit::{across, Id};
use crate::rig::{Rig, Spot, Way};
use crate::score::{Deed, Ease, Fx, Hand, Score, What};
use glam::{Affine3A, Mat3, Quat, Vec3};

/// How whoever works these arms goes about it.
#[derive(Clone, Copy, Debug)]
pub struct Hands {
    /// 1 as fast as they are built for; .6 slowly
    pub tempo: f32,
    /// 0 gets it over with .. 1 takes its time where it hurts
    pub cruel: f32,
    /// 0 new .. 1 worn out: it misses, slips, has to do it again
    pub worn: f32,
}
impl Default for Hands {
    fn default() -> Hands {
        Hands { tempo: 1.0, cruel: 0.4, worn: 0.3 }
    }
}
impl Hands {
    pub fn new(cruel: f32, worn: f32, tempo: f32) -> Hands {
        Hands { tempo, cruel, worn }
    }
    fn secs(&self, s: f32) -> f32 {
        s / self.tempo.clamp(0.3, 2.5)
    }
    /// So many seconds, as quickly as these hands work.
    pub fn secsish(&self, s: f32) -> f32 {
        self.secs(s)
    }
}

/// How far some place is before a joint, in the joint's own directions: for coming near.
fn before(at: Spot, way: Vec3, far: f32) -> Spot {
    at.off((way.normalize_or(Vec3::NEG_Z) * far).into())
}

/// How somebody keeps time who does the same thing again and again: by how much of a step each of every four comes later than evenly, or sooner; the first always when it ought to. Thrown once for a whole piece
/// of work, so that one hears by it who is at it, and that it is not the same as yesterday.
pub fn rhythm(d: &mut crate::dice::Dice) -> [f32; 4] {
    const KEEPS: [[f32; 4]; 8] = [[0.0; 4], [0.0, 0.34, 0.0, 0.34], [0.0, -0.34, 0.0, -0.34], [0.0, 0.0, 0.0, 0.5], [0.0, 0.5, 0.0, 0.0], [0.0, -0.34, 0.0, 0.34], [0.0, 0.25, 0.5, 0.25], [0.0, 0.0, -0.4, 0.0]];
    KEEPS[d.below(8)]
}

impl Score {
    /// It comes near something from `way` (in the directions of whatever it is on) and stops `far` before it. Straight, or round about, or in two goes,
    /// or it creeps.
    pub fn comes_near(&mut self, h: &mut Hand, m: &Hands, at: Spot, way: Vec3, far: f32) {
        let spot = before(at, way, far);
        let long = m.secs(self.dice.range(0.65, 1.15));
        match self.dice.weighted(&[1.0 - 0.6 * m.cruel, 0.9, 0.5 + m.cruel, 0.6, 0.5]) {
            0 => self.to(h, spot, long, Ease::Snap),
            1 => { let a = [self.dice.range(-0.35, 0.35), self.dice.range(0.1, 0.4), self.dice.range(-0.2, 0.2)]; self.over(h, spot, long * 1.1, Ease::Soft, a) }
            2 => self.to(h, spot, long * 1.7, Ease::Stalk),
            3 => { let d = self.dice.range(0.10, 0.22); self.to(h, spot.off([0.0, d, 0.0]), long * 0.75, Ease::Soft); let w = m.secs(self.dice.range(0.05, 0.3)); self.wait(h, w); self.to(h, spot, long * 0.45, Ease::Out); }
            _ => { let d = far * 0.8; self.to(h, before(at, way, far + d), long * 0.8, Ease::Oil); self.to(h, spot, long * 0.5, Ease::Notch(3)); }
        }
    }
    /// It makes sure where it is: taps, feels round, or only holds still over it a moment too long.
    pub fn makes_sure(&mut self, h: &mut Hand, m: &Hands, at: Spot, way: Vec3) {
        self.to(h, before(at, way, 0.07), m.secs(self.dice.clone().range(0.30, 0.5)), Ease::Soft);
        match self.dice.weighted(&[1.0, 0.8, 0.3 + m.cruel * 1.4]) {
            0 => for _ in 0..self.dice.int(1, 3) {
                let q = m.secs(self.dice.range(0.10, 0.17));
                self.to(h, before(at, way, 0.012), q, Ease::Hit);
                self.sound(h.t, "arm.mill.tap", at, 0.35, 1.0 + self.dice.clone().range(-0.15, 0.15));
                self.to(h, before(at, way, 0.06), q * 1.2, Ease::Out);
            },
            1 => {
                let (x, y, _) = across(way);
                let (r, a0) = (self.dice.range(0.03, 0.06), self.dice.range(0.0, 6.0));
                for i in 0..4 { let a = a0 + i as f32 * 1.6; let o = (x * a.cos() + y * a.sin()) * r; self.to(h, before(at, way, 0.03).off(o.into()), m.secs(0.15), Ease::Soft); }
            }
            _ => { self.to(h, before(at, way, 0.045), m.secs(0.3), Ease::Stalk); let w = m.secs(0.25 + m.cruel * self.dice.range(0.3, 1.4)); self.shake(h, w, 0.004, 7.0); self.wait(h, w); self.cue(h.t - w * 0.5, What::Dread(0.10 + 0.15 * m.cruel)); }
        }
    }
    /// It takes hold: opens wide, goes home, shuts; and sometimes it slips off first.
    pub fn grips(&mut self, h: &mut Hand, m: &Hands, at: Spot) {
        self.open(h, 1.0, m.secs(0.22), Ease::Out);
        self.wait(h, m.secs(0.12));
        if self.dice.chance(0.10 + 0.25 * m.worn) {
            self.to(h, at, m.secs(0.22), Ease::In);
            self.open(h, 0.25, m.secs(0.12), Ease::Hit);
            self.sound(h.t + 0.08, "arm.mill.slip", at, 0.5, 1.0);
            self.wait(h, m.secs(0.14));
            self.open(h, 1.0, m.secs(0.16), Ease::Out);
            self.to(h, at.off([0.0, 0.05, 0.0]), m.secs(0.2), Ease::Out);
        }
        self.to(h, at, m.secs(0.26), Ease::Oil);
        let e = *self.dice.pick(&[Ease::Hit, Ease::Snap, Ease::Notch(3), Ease::Oil]);
        let q = m.secs(self.dice.range(0.14, 0.30));
        self.open(h, 0.06, q, e);
        self.wait(h, q);
        self.sound(h.t - 0.04, "arm.mill.clamp", at, 0.6, self.dice.clone().range(0.9, 1.15));
    }
    /// It lets go, and draws back `far` the way it came.
    pub fn lets_go(&mut self, h: &mut Hand, m: &Hands, at: Spot, way: Vec3, far: f32) {
        let e = *self.dice.pick(&[Ease::Out, Ease::Snap, Ease::Notch(2)]);
        self.open(h, 0.9, m.secs(0.2), e);
        self.wait(h, m.secs(self.dice.clone().range(0.10, 0.35)));
        self.to(h, before(at, way, far), m.secs(0.45), Ease::Soft);
    }
    /// It takes out the bolts of a joint, one after another, with a tool that turns (`<arm>.turns`). `r` is how far from the middle they sit.
    #[allow(clippy::too_many_arguments)]
    pub fn undoes(&mut self, rig: &Rig, h: &mut Hand, m: &Hands, at: Spot, way: Vec3, bolts: usize, r: f32) {
        let turns = rig.has(&format!("{}.turns", rig.arms[h.arm].name));
        let (x, y, d) = across(way);
        let a0 = self.dice.range(0.0, 6.28);
        let mut order: Vec<usize> = (0..bolts).collect();
        // (crosswise, as one ought to; or round, as one does)
        if self.dice.chance(0.5) { order = (0..bolts).map(|i| i * (bolts / 2).max(1) % bolts.max(1) + i / 2 % 2).collect(); order.sort(); order.dedup(); }
        if self.dice.chance(0.5) { order.reverse(); }
        self.point(h, match at { Spot::Limb(j, _) => Way::Body(j, -d), Spot::On(b, _) => Way::With(b, -d), _ => Way::Dir(-d) }, 0.4);
        for i in order {
            let a = a0 + i as f32 / bolts as f32 * std::f32::consts::TAU;
            let q = at.off(((x * a.cos() + y * a.sin()) * r).into());
            self.to(h, before(q, d, 0.05), m.secs(self.dice.clone().range(0.22, 0.36)), Ease::Soft);
            self.to(h, q, m.secs(0.10), Ease::Hit);
            let stuck = self.dice.chance(0.10 + 0.22 * m.worn);
            let secs = m.secs(self.dice.range(0.28, 0.55)) * if stuck { 2.2 } else { 1.0 };
            if let Some(b) = turns {
                if stuck { for _ in 0..2 { let e = self.spin(b, Vec3::Y, h.t, 0.08, -2.0); self.spin(b, Vec3::Y, e, 0.06, 0.0); self.wait(h, 0.22); self.sound(h.t, "arm.mill.groan", q, 0.5, 1.2); } }
                let e = self.spin(b, Vec3::Y, h.t, 0.12, -9.0);
                self.spin(b, Vec3::Y, e + secs, 0.15, 0.0);
            }
            self.hum(h.t, secs, "arm.on.mill.key", q, 0.5, if stuck { 0.75 } else { 1.0 });
            self.shake(h, secs, 0.004, 26.0);
            self.wait(h, secs);
            self.to(h, before(q, d, 0.06), m.secs(0.12), Ease::Out);
            self.fx(h.t, 0.10, Fx::Shards, q, (d + Vec3::NEG_Y * 0.4).into(), 0.35);
            self.sound(h.t + 0.35, "arm.mill.bolt", q, 0.25, 1.0);
        }
    }
    /// It cuts through something with a blade that turns (`<arm>.turns`), so many seconds long, from one side to the other.
    #[allow(clippy::too_many_arguments)]
    pub fn cuts(&mut self, rig: &Rig, h: &mut Hand, m: &Hands, at: Spot, way: Vec3, deep: f32, secs: f32) {
        let turns = rig.has(&format!("{}.turns", rig.arms[h.arm].name));
        let d = way.normalize_or(Vec3::NEG_Z);
        if let Some(b) = turns { self.spin(b, Vec3::X, h.t, 0.7, 11.0); }
        self.hum_to(h.t, 0.7, "arm.on.mill.saw", at, [0.1, 0.5], [0.4, 1.0]);
        let run = m.secs(0.5 + m.cruel * 0.7);
        self.to(h, before(at, d, 0.05), run, Ease::Stalk);
        self.cue(h.t, What::Dread(0.25));
        // in two or three goes; between them it draws back and looks at what it has done
        let goes = self.dice.int(1, 3);
        let from = h.t;
        for g in 0..goes {
            let k = (g + 1) as f32 / goes as f32;
            let s = secs / goes as f32 * self.dice.range(0.8, 1.25);
            self.shake(h, s, 0.006, 31.0);
            self.fx(h.t + 0.05, s - 0.05, Fx::Sparks, at.off((d * (0.05 - deep * k)).into()), (d + Vec3::Y * 0.5).into(), 1.0);
            self.hum(h.t, s, "arm.on.mill.bite", at, 0.9, self.dice.clone().range(0.85, 1.1));
            self.cue(h.t + 0.1, What::Hurt(0.5 / goes as f32));
            self.to(h, at.off((-d * deep * k).into()), s, Ease::Oil);
            if g + 1 < goes {
                self.to(h, before(at, d, 0.10), m.secs(0.25), Ease::Out);
                let w = m.secs(0.15 + m.cruel * self.dice.range(0.2, 0.9));
                self.wait(h, w);
            }
        }
        self.fx(h.t - 0.2, 0.6, Fx::Oil, at, [0.0, -1.0, 0.0], 1.0);
        self.to(h, before(at, d, 0.18), m.secs(0.4), Ease::Out);
        // (the blade is heard for as long as it turns, whether there is anything in it or not)
        let up = from - run + 0.6;
        self.hum(up, (h.t - 0.2 - up).max(0.1), "arm.on.mill.saw", at, 0.4, 1.0);
        if let Some(b) = turns { self.spin(b, Vec3::X, h.t - 0.3, 1.4, 0.0); }
        self.hum_to(h.t - 0.3, 1.4, "arm.on.mill.saw", at, [0.5, 0.05], [1.0, 0.3]);
    }
    /// It has somebody by a limb (`thing` is what that limb is going to be) and pulls: once, twice, and it comes away, with whatever still hangs on it. `way`
    /// is where it pulls, in the directions of the joint.
    #[allow(clippy::too_many_arguments)]
    pub fn tears(&mut self, rig: &Rig, h: &mut Hand, m: &Hands, part: Part, thing: u8, way: Vec3) {
        let root = part.root();
        let at = Spot::Thing(thing, Vec3::ZERO);
        let hold = Spot::limb(part.mid(), [0.0; 3]);
        let d = way.normalize_or(Vec3::NEG_Y);
        for _ in 0..self.dice.int(1, 2 + (m.worn * 2.0) as i32) {
            self.to(h, hold.off((d * self.dice.clone().range(0.02, 0.05)).into()), m.secs(0.14), Ease::Hit);
            self.sound(h.t, "arm.mill.strain", hold, 0.6, self.dice.clone().range(0.85, 1.1));
            self.cue(h.t, What::Hurt(0.25));
            self.to(h, hold, m.secs(0.18 + 0.3 * m.cruel), Ease::Out);
        }
        // the seams give, and it is a thing
        let j = Spot::limb(root, [0.0; 3]);
        self.deed(h.t, Deed::Off(part, thing));
        self.fx(h.t, 0.5, Fx::Gush, j, (d * 0.6 + Vec3::NEG_Y).into(), 0.8);
        self.fx(h.t, 0.35, Fx::Crackle, j, [0.0, 1.0, 0.0], 1.0);
        self.fx(h.t + 0.4, 5.0, Fx::Oil, j, [0.0, -1.0, 0.0], 0.5);
        self.sound(h.t, "arm.mill.tear", j, 1.0, self.dice.clone().range(0.9, 1.1));
        self.cue(h.t, What::Hurt(1.0));
        self.cue(h.t, What::Jolt(0.15));
        self.take(rig, h, thing, Quat::IDENTITY);
        self.to(h, hold.off((d * 0.28).into()), m.secs(0.24), Ease::Out);
        let _ = at;
    }
    /// It carries what it has somewhere and sets it down: over a hump, with a swing, and a pat at the end, or it lets it fall the last hand's breadth.
    #[allow(clippy::too_many_arguments)]
    pub fn sets_down(&mut self, h: &mut Hand, m: &Hands, thing: u8, to: Spot, turn: Quat, hump: f32) {
        let long = m.secs(self.dice.range(0.9, 1.6));
        let a = [self.dice.range(-0.12, 0.12), hump * self.dice.range(0.8, 1.3), 0.0];
        self.over(h, to.off([0.0, 0.14, 0.0]), long, *self.dice.clone().pick(&[Ease::Soft, Ease::Oil, Ease::Snap]), a);
        if self.dice.chance(0.25 + 0.3 * m.worn) {
            self.open(h, 1.0, 0.12, Ease::Snap);
            let t = self.drop(thing, h.t, to, turn, 0.14);
            self.sound(h.t + 0.17, "arm.mill.drop", to, 0.7, 1.0);
            h.t = t.max(h.t) + 0.05;
        } else {
            self.to(h, to, m.secs(0.32), Ease::Soft);
            self.sound(h.t, "arm.mill.tap", to, 0.4, 0.8);
            self.open(h, 0.9, m.secs(0.2), Ease::Out);
            self.give(h, thing, to, turn);
            if self.dice.chance(0.4) { self.to(h, to.off([0.0, 0.07, 0.0]), m.secs(0.16), Ease::Out); self.to(h, to.off([0.0, 0.015, 0.0]), m.secs(0.10), Ease::Hit); self.sound(h.t, "arm.mill.tap", to, 0.3, 1.2); }
        }
        self.to(h, to.off([0.0, 0.30, 0.0]), m.secs(0.4), Ease::Soft);
    }
    /// It looks somebody over: from place to place, a moment at each, longer where it likes what it sees.
    pub fn looks_over(&mut self, h: &mut Hand, m: &Hands, at: &[J], far: f32) {
        let mut v: Vec<J> = at.to_vec();
        if self.dice.chance(0.6) { self.dice.shuffle(&mut v); }
        for j in v {
            let o = Vec3::new(self.dice.range(-0.3, 0.3), self.dice.range(-0.15, 0.25), -1.0).normalize() * far;
            self.point(h, Way::To(Spot::Limb(j, Vec3::ZERO)), m.secs(0.3));
            let e = *self.dice.pick(&[Ease::Snap, Ease::Soft, Ease::Stalk]);
            self.to(h, Spot::Limb(j, o), m.secs(self.dice.clone().range(0.35, 0.8)), e);
            let w = m.secs(self.dice.range(0.15, 0.6) * (0.6 + m.cruel));
            self.open(h, self.dice.clone().range(0.2, 1.0), 0.2, Ease::Snap);
            self.wait(h, w);
        }
    }
    /// It passes the time until then: shifts, opens and shuts its fingers, turns its tool.
    pub fn waits_about(&mut self, h: &mut Hand, near: Spot, until: f32) {
        while h.t + 0.9 < until {
            match self.dice.below(4) {
                0 => { let o = [self.dice.range(-0.10, 0.10), self.dice.range(-0.06, 0.10), self.dice.range(-0.10, 0.10)]; self.to(h, near.off(o), self.dice.clone().range(0.5, 0.9), Ease::Soft); }
                1 => { self.open(h, 0.9, 0.18, Ease::Snap); h.t += 0.25; self.open(h, 0.1, 0.18, Ease::Hit); h.t += 0.3; }
                2 => { let d = self.dice.range(-70.0, 70.0); self.roll(h, d, 0.4, Ease::Snap); h.t += 0.5; }
                _ => h.t += self.dice.range(0.3, 0.9),
            }
        }
        h.t = h.t.max(until);
    }
    /// One arm gives what it has to another: they meet at a place, the second takes hold, the first lets go.
    #[allow(clippy::too_many_arguments)]
    pub fn hands_on(&mut self, rig: &Rig, from: &mut Hand, to: &mut Hand, m: &Hands, thing: u8, at: Spot) {
        self.to(from, at, m.secs(0.8), Ease::Soft);
        self.open(to, 1.0, 0.3, Ease::Out);
        self.to(to, at.off([0.0, 0.25, 0.0]), m.secs(0.8), Ease::Snap);
        self.meet(&mut [from, to]);
        self.to(to, at, m.secs(0.3), Ease::Oil);
        self.open(to, 0.06, 0.2, Ease::Hit);
        self.wait(to, 0.22);
        self.sound(to.t, "arm.mill.clamp", at, 0.5, 1.1);
        from.t = to.t;
        self.open(from, 1.0, 0.2, Ease::Out);
        self.take(rig, to, thing, Quat::IDENTITY);
        self.to(from, at.off([0.0, -0.3, 0.0]), m.secs(0.4), Ease::Soft);
    }
}

/// For whoever only wants a part by name and may not find it.
pub fn turns(rig: &Rig, arm: usize) -> Option<Id> {
    rig.has(&format!("{}.turns", rig.arms[arm].name))
}

// ---- and what they do beside the work: this is where one sees that there is somebody in it

impl Score {
    /// The tool stops a hand's breadth before the face and does not go on until it has been looked at. Whoever keeps their eyes shut gets a tap on the cheek.
    pub fn waits_to_be_seen(&mut self, h: &mut Hand, m: &Hands, awake: bool) {
        let face = Spot::limb(J::Face, [0.0; 3]);
        self.point(h, Way::To(face), m.secs(0.4));
        self.to(h, face.off([self.dice.clone().range(-0.10, 0.10), self.dice.clone().range(-0.04, 0.10), -0.35]), m.secs(0.7), Ease::Stalk);
        let long = m.secs(0.5 + self.dice.range(0.2, 0.9) * (0.5 + m.cruel));
        // (measured from the neck: from the face it would run after itself, and turn the head right over)
        self.sees(0, h.t + long * 0.4, Some(Spot::limb(J::Neck, [0.0, 0.24, -0.55])));
        self.wait(h, long);
        if awake && self.dice.chance(0.15 + 0.25 * m.cruel) {
            // (eyes shut: it is asked, politely)
            self.to(h, face.off([0.07, -0.03, -0.045]), m.secs(0.2), Ease::Soft);
            for _ in 0..self.dice.int(1, 2) { self.to(h, face.off([0.07, -0.03, -0.012]), 0.09, Ease::Hit); self.sound(h.t, "arm.mill.tap", face, 0.25, 1.4); self.to(h, face.off([0.07, -0.03, -0.05]), 0.12, Ease::Out); }
            self.to(h, face.off([0.0, 0.02, -0.33]), m.secs(0.3), Ease::Out);
            self.wait(h, m.secs(0.5));
        }
        self.cue(h.t - 0.2, What::Dread(0.12 + 0.12 * m.cruel));
    }
    /// Shut fingers are laid on a limb, three times, a palm further each time, the last one longer: is there anything in it? From `way`, in the joint's directions.
    pub fn feels_first(&mut self, h: &mut Hand, m: &Hands, a: J, b: J, way: Vec3) {
        self.open(h, 0.1, 0.2, Ease::Soft);
        let n = 3;
        for i in 0..n {
            // (along the limb: half way from the one joint to the other, by the lengths limbs have)
            let at = if i * 2 < n { Spot::limb(a, [0.0, -0.06 - 0.07 * i as f32, 0.0]) } else { Spot::limb(b, [0.0, 0.04, 0.0]) };
            self.to(h, before(at, way, 0.10), m.secs(if i == 0 { 0.5 } else { 0.22 }), Ease::Soft);
            self.to(h, before(at, way, 0.035), m.secs(0.18), Ease::Soft);
            self.wait(h, m.secs(if i + 1 == n { 0.5 + 0.7 * m.cruel } else { 0.28 }));
            self.sound(h.t - 0.1, "arm.mill.tap", at, 0.15, 0.7 - 0.08 * i as f32);
        }
        self.to(h, before(Spot::limb(b, [0.0; 3]), way, 0.12), m.secs(0.25), Ease::Out);
    }
    /// Weight is put on something in steps: some, more, all of it. Between them it sinks a little and the rod sweats. `b` goes along `d` from where it is to `to`.
    /// Says when it is there.
    #[allow(clippy::too_many_arguments)]
    pub fn leans(&mut self, m: &Hands, b: Id, d: crate::score::Dof, t: f32, secs: f32, to: f32, at: Spot) -> f32 {
        let from = self.now(b, d, t);
        let steps = self.dice.int(2, 4);
        let twice = self.dice.int(0, steps - 1);
        let (mut t, one) = (t, secs / (steps as f32 + 0.6));
        for i in 0..steps {
            let k = ((i + 1) as f32 / steps as f32).powf(0.75);
            let v = from + (to - from) * if i + 1 == steps { 1.0 } else { k };
            t = self.go(b, d, t, one * 0.55, v, Ease::Oil);
            self.sound(t, "arm.mill.strain", at, 0.45 + 0.15 * i as f32, 1.1 - 0.08 * i as f32);
            self.cue(t, What::Hurt(0.12 + 0.10 * i as f32));
            if i + 1 < steps {
                let sink = v + (to - from) * 0.02;
                t = self.go(b, d, t, one * 0.45, sink, Ease::Soft);
                if i == twice { t = self.go(b, d, t, 0.18, v - (to - from) * 0.05, Ease::Out); t = self.go(b, d, t, 0.16, sink, Ease::Hit); self.cue(t, What::Hurt(0.2)); }
                t += m.cruel * self.dice.range(0.0, 0.6);
            }
        }
        t
    }
    /// Fingers, ribs or petals shut one after another, each when the one before has touched. `parts`: which part, about which of its axes, and to how many
    /// degrees. From below, from above, or from the middle; the last one looks for its place. Says when all have shut.
    pub fn closes_like_ribs(&mut self, parts: &[(Id, crate::score::Dof, f32)], t: f32, one: f32) -> f32 {
        let n = parts.len();
        let mut order: Vec<usize> = (0..n).collect();
        match self.dice.below(4) { 0 => {} 1 => order.reverse(), 2 => order.sort_by_key(|i| (*i as i32 - n as i32 / 2).abs()), _ => self.dice.shuffle(&mut order) }
        let mut t = t;
        for (k, i) in order.into_iter().enumerate() {
            let (b, d, v) = parts[i];
            if k + 1 == n && n > 2 {
                let was = self.now(b, d, t);
                let q = self.go(b, d, t, one * 0.9, was + (v - was) * 0.7, Ease::Soft);
                let q = self.go(b, d, q, one * 0.5, was + (v - was) * 0.55, Ease::Soft);
                t = self.go(b, d, q + 0.1, one * 0.6, v, Ease::Hit);
            } else {
                let e = self.go(b, d, t, one, v, *self.dice.clone().pick(&[Ease::Snap, Ease::Hit, Ease::Oil]));
                self.sound(e, "arm.mill.clamp", Spot::On(b, Vec3::ZERO), 0.35, 1.0 + 0.05 * k as f32);
                t += one * self.dice.range(0.28, 0.6);
            }
        }
        self.sound(t, "arm.mill.clamp", Spot::On(parts.last().map_or(0, |p| p.0), Vec3::ZERO), 0.5, 0.9);
        t + one * 0.5
    }
    /// Something goes down through a row of rings: each swells as it passes and is narrower behind it, and at the end there is a gulp. Says when it is through.
    pub fn swallows(&mut self, rings: &[Id], t: f32, secs: f32, deep: f32) -> f32 {
        let n = rings.len().max(1) as f32;
        let one = secs / (n + 1.5);
        for (i, b) in rings.iter().enumerate() {
            let t0 = t + i as f32 * one;
            let e = self.go(*b, crate::score::Dof::Size, t0, one * 1.1, deep, Ease::Soft);
            let e = self.go(*b, crate::score::Dof::Size, e, one * 0.9, -deep * 0.45, Ease::Soft);
            self.go(*b, crate::score::Dof::Size, e, one * 1.3, 0.0, Ease::Soft);
        }
        if let Some(b) = rings.last() { self.sound(t + secs * 0.8, "arm.mill.swallow", Spot::On(*b, Vec3::ZERO), 0.7, self.dice.clone().range(0.85, 1.1)); }
        t + secs
    }
    /// Something long is drawn out of them, hand over hand or in pulls: every third sticks, trembles, and comes with a jerk. `at` is where it comes out, `way` where
    /// to; `thing`, if there is one, comes along on the last pull.
    #[allow(clippy::too_many_arguments)]
    pub fn draws_out(&mut self, h: &mut Hand, m: &Hands, at: Spot, way: Vec3, pulls: i32, far: f32) {
        self.point(h, Way::To(at), 0.3);
        let stuck = self.dice.int(1, 3);
        for i in 0..pulls.max(1) {
            self.to(h, before(at, way, 0.03), m.secs(self.dice.clone().range(0.18, 0.28)), Ease::Soft);
            self.open(h, 0.08, 0.1, Ease::Hit);
            self.wait(h, 0.1);
            if i % 3 == stuck % 3 {
                self.to(h, before(at, way, far * 0.35), m.secs(0.3), Ease::Oil);
                let w = m.secs(0.25 + 0.4 * m.cruel);
                self.shake(h, w, 0.007, 17.0);
                self.wait(h, w);
                self.sound(h.t, "arm.mill.strain", at, 0.5, 1.3);
                self.cue(h.t, What::Hurt(0.25));
                self.to(h, before(at, way, far * 1.15), m.secs(0.12), Ease::Hit);
            } else {
                self.to(h, before(at, way, far), m.secs(self.dice.clone().range(0.28, 0.4)), Ease::Oil);
                self.cue(h.t, What::Hurt(0.08));
            }
            self.fx(h.t - 0.1, 0.2, Fx::Oil, at, way.into(), 0.4);
            self.open(h, 0.6, 0.1, Ease::Out);
            self.wait(h, 0.08);
        }
    }
    /// What the hand has is held before their eyes, turned half round, and taken away over their head. It was theirs.
    pub fn shows_them(&mut self, h: &mut Hand, m: &Hands) {
        let face = Spot::limb(J::Face, [0.0; 3]);
        self.point(h, Way::DOWN, m.secs(0.5));
        self.to(h, face.off([0.0, 0.05, -0.46]), m.secs(0.8), Ease::Soft);
        self.sees(0, h.t - 0.3, Some(Spot::limb(J::Neck, [0.0, 0.22, -0.60])));
        let d = self.dice.sign() * self.dice.range(120.0, 190.0);
        self.roll(h, d, m.secs(0.8), Ease::Soft);
        self.wait(h, m.secs(0.8 + 0.9 * m.cruel));
        self.cue(h.t - 0.3, What::Dread(0.2));
        self.over(h, face.off([self.dice.clone().range(-0.3, 0.3), 0.75, -0.1]), m.secs(0.7), Ease::Soft, [0.0, 0.1, -0.15]);
        self.roll(h, 0.0, 0.4, Ease::Soft);
    }
    /// It counts what is still to be done: a tap for each; the last one it only points at.
    pub fn counts_off(&mut self, h: &mut Hand, m: &Hands, at: &[J], way: Vec3) {
        for (i, j) in at.iter().enumerate() {
            let q = Spot::limb(*j, [0.0; 3]);
            self.point(h, Way::To(q), 0.2);
            self.to(h, before(q, way, 0.13), m.secs(self.dice.clone().range(0.25, 0.45)), Ease::Snap);
            if i + 1 < at.len() {
                self.to(h, before(q, way, 0.045), 0.10, Ease::Hit);
                self.sound(h.t, "arm.mill.tap", q, 0.3, 1.0 + 0.1 * i as f32);
                self.to(h, before(q, way, 0.12), 0.14, Ease::Out);
            } else {
                self.wait(h, m.secs(0.35 + 0.6 * m.cruel));
            }
        }
    }
    /// It sets out for a place, stops on the way, goes back a little, looks at whoever stands there or at the face, and goes again, faster.
    pub fn thinks_better(&mut self, h: &mut Hand, m: &Hands, from: Spot, to: Spot, long: f32) {
        // (between two places one can only go by way of a third: a hand's breadth over the second)
        self.to(h, to.off([0.0, 0.30, -0.12]), m.secs(long * 0.55), Ease::Soft);
        self.wait(h, m.secs(0.2));
        self.to(h, from.off([0.0, 0.12, 0.0]), m.secs(long * 0.35), Ease::Soft);
        let there = if self.dice.chance(0.5) { Way::To(Spot::limb(J::Face, [0.0; 3])) } else { Way::Dir(Vec3::new(0.0, 0.1, -1.0).normalize()) };
        self.point(h, there, 0.25);
        self.wait(h, m.secs(0.3 + 0.7 * m.cruel));
        self.point(h, Way::To(to), 0.2);
        self.to(h, to, m.secs(long * 0.35), Ease::Snap);
    }
    /// After a blow: back a finger's breadth, down again in two, and the air let out. `b` along `d`; it stays where it is.
    pub fn settles(&mut self, b: Id, d: crate::score::Dof, t: f32, back: f32) -> f32 {
        let v = self.now(b, d, t);
        let q = self.go(b, d, t, 0.10, v + back, Ease::Out);
        let q = self.go(b, d, q, 0.16, v + back * 0.35, Ease::Soft);
        let q = self.go(b, d, q + 0.05, 0.20, v, Ease::Soft);
        self.fx(q, 0.4, Fx::Steam, Spot::On(b, Vec3::ZERO), [0.0, 0.3, -1.0], 0.5);
        self.sound(q, "arm.mill.vent", Spot::On(b, Vec3::ZERO), 0.4, 1.2);
        q
    }
    /// Two or three strokes over a place, and a lock of hair or a hem is laid straight: nobody had asked for it.
    pub fn wipes_up(&mut self, h: &mut Hand, m: &Hands, at: Spot, way: Vec3) {
        let (x, y, _) = across(way);
        let d = if self.dice.chance(0.5) { x } else { y };
        self.open(h, 0.35, 0.2, Ease::Soft);
        for i in 0..self.dice.int(2, 3) {
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            self.to(h, before(at, way, 0.03).off((d * -0.09 * s).into()), m.secs(0.22), Ease::Soft);
            self.to(h, before(at, way, 0.02).off((d * 0.09 * s).into()), m.secs(self.dice.clone().range(0.3, 0.5)), Ease::Soft);
        }
        self.to(h, before(at, way, 0.22), m.secs(0.35), Ease::Out);
    }
    /// Every free hand stops where it is and turns to whoever stands at the gallery, one after another; and then they go on. `eyes` is where that one looks from.
    pub fn turns_to_you(&mut self, hands: &mut [&mut Hand], eyes: Vec3) -> f32 {
        let mut end = 0.0f32;
        for (i, h) in hands.iter_mut().enumerate() {
            h.t += i as f32 * 0.15;
            self.point(h, Way::To(Spot::At(eyes)), 0.22);
            self.open(h, 0.9, 0.2, Ease::Snap);
            h.t += 0.8;
            end = end.max(h.t);
        }
        self.end(end);
        end
    }
}

// ---- and what they do themselves, as long as they can

/// Where the ankle of one of their feet is while they stand there, looking so many degrees round (0 along -z, 90 along -x).
fn ankle(at: Spot, deg: f32, tall: f32, left: bool) -> Spot {
    at.off((Quat::from_rotation_y(deg.to_radians()) * Vec3::new(if left { -0.106 } else { 0.106 }, 0.081, 0.0) * (tall / 1.65)).into())
}
impl Score {
    /// They stand there on both feet: `at` is the ground between their soles, `deg` which way they look (0 along -z, 90 along -x). `stoop` lets them down a little in the knees.
    #[allow(clippy::too_many_arguments)]
    pub fn stands(&mut self, who: u8, t: f32, secs: f32, tall: f32, at: Spot, deg: f32, stoop: f32, e: Ease) -> f32 {
        let q = Quat::from_rotation_y(deg.to_radians());
        let end = self.seat(who, t, secs, at.off([0.0, (0.766 - stoop) * tall / 1.65, 0.0]), q, e);
        self.floor(who, t, Some(at));
        for left in [true, false] { self.pin(who, if left { J::AnkleL } else { J::AnkleR }, t, secs, ankle(at, deg, tall, left), 1.0, e); }
        end
    }
    /// They go on their own feet, step by step: `way` is the ground between their soles after each step and which way they look there; the first of it is where they stand already. One foot goes
    /// on by turns, and at the end the other comes up beside it. `secs` to a step. Says when they stand still.
    pub fn walks(&mut self, who: u8, t: f32, tall: f32, way: &[(Spot, f32)], secs: f32) -> f32 {
        let k = tall / 1.65;
        let turn = |deg: f32| Quat::from_rotation_y(deg.to_radians());
        let foot = |left: bool| if left { J::AnkleL } else { J::AnkleR };
        let first = self.dice.chance(0.5);
        let mut t = t;
        for i in 1..way.len() {
            let ((was, _), (at, deg)) = (way[i - 1], way[i]);
            let left = (i % 2 == 0) == first;
            let long = match (was, at) { (Spot::At(a), Spot::At(b)) => (b - a).with_y(0.0).length(), (Spot::On(a, p), Spot::On(b, q)) if a == b => (q - p).with_y(0.0).length(), _ => 0.34 * k };
            // (up a slope or a step the rest of them comes later than the foot; down one, it stays up a little longer)
            let rise = match (was, at) { (Spot::At(a), Spot::At(b)) => b.y - a.y, (Spot::On(a, p), Spot::On(b, q)) if a == b => q.y - p.y, _ => 0.0 };
            let back = turn(deg) * Vec3::Z;
            let to = ankle(at, deg, tall, left);
            let one = secs * self.dice.range(0.92, 1.08);
            // up, over, and down on it
            self.floor(who, t, Some(at));
            self.pin(who, foot(left), t, one * 0.50, to.off((back * long * 0.35 + Vec3::Y * 0.085 * k).into()), 1.0, Ease::Soft);
            self.pin(who, foot(left), t + one * 0.50, one * 0.26, to, 1.0, Ease::In);
            // and the rest of them comes after, between the one foot and the other
            let up = |low: f32| Vec3::Y * (0.766 - low) * k;
            let drop = long * long / (k * k) * 0.24 + 0.016;
            self.seat(who, t, one * 0.5, at.off((back * long * 0.90 + up(drop * 0.45) - Vec3::Y * rise * 0.75).into()), turn(deg), Ease::Line);
            self.seat(who, t + one * 0.5, one * 0.5, at.off((back * long * 0.47 + up(drop) - Vec3::Y * rise.max(0.0) * 0.62).into()), turn(deg), Ease::Line);
            t += one;
        }
        let Some(&(at, deg)) = way.last() else { return t };
        let left = ((way.len() - 1) % 2 == 0) == first;
        let to = ankle(at, deg, tall, !left);
        self.pin(who, foot(!left), t, secs * 0.42, to.off([0.0, 0.05 * k, 0.0]), 1.0, Ease::Soft);
        self.pin(who, foot(!left), t + secs * 0.42, secs * 0.28, to, 1.0, Ease::In);
        self.seat(who, t, secs * 0.7, at.off([0.0, 0.766 * k, 0.0]), turn(deg), Ease::Soft)
    }
}

// ---- how something lies in a hand

/// Where the foot of an arm is as long as nothing has moved.
fn foot_of(rig: &Rig, arm: usize) -> Affine3A {
    let mut b = rig.arms[arm].foot;
    let mut x = Affine3A::IDENTITY;
    while b != crate::kit::BASE { x = rig.bones[b as usize].rest * x; b = rig.bones[b as usize].on; }
    x
}
/// How the tool of an arm stands in the room when its business end is at `tip` and it points along `way`, turned about that by `roll` degrees: for whoever has to know
/// beforehand how a limb will lie in it. (The arm's foot has to be where it was made.)
pub fn tool_at(rig: &Rig, arm: usize, tip: Vec3, way: Vec3, roll: f32) -> Affine3A {
    let a = &rig.arms[arm];
    let (d, foot) = (way.normalize_or(Vec3::NEG_Y), foot_of(rig, arm));
    let w = tip - d * a.l3;
    if rig.sideways.contains(&arm) {
        if a.free { return crate::rig::sideways(w, d, foot.transform_vector3(Vec3::X), roll); }
        let l = foot.inverse().transform_point3(w);
        return crate::rig::sideways(w, d, (foot * Affine3A::from_rotation_y((-l.x).atan2(-l.z))).transform_vector3(Vec3::X), roll);
    }
    let front = if a.free { (w - Vec3::from(foot.translation)).normalize_or(Vec3::NEG_Z) } else {
        let l = foot.inverse().transform_point3(w);
        (foot * Affine3A::from_rotation_y((-l.x).atan2(-l.z))).transform_vector3(Vec3::NEG_Z)
    };
    let y = -d;
    let z = -(front - d * front.dot(d)).normalize_or(across(d).1);
    Affine3A::from_mat3_translation(Mat3::from_axis_angle(d, roll.to_radians()) * Mat3::from_cols(y.cross(z), y, z), w)
}
/// How far a hand ([`crate::arm::Tool::Hand`], tongs) has to be turned about the way it points, so that whatever runs along `along` lies across its palm. Of the two ways there are
/// it says the one in which the fingers come round from `fingers`; the shorter, if that says nothing.
pub fn across_palm(rig: &Rig, arm: usize, tip: Vec3, way: Vec3, along: Vec3, fingers: Vec3) -> f32 {
    let x = tool_at(rig, arm, tip, way, 0.0);
    let d = way.normalize_or(Vec3::NEG_Y);
    let (a, b) = (x.transform_vector3(Vec3::X), (along - d * along.dot(d)).normalize_or(x.transform_vector3(Vec3::X)));
    let deg = a.cross(b).dot(d).atan2(a.dot(b)).to_degrees();
    let other = if deg > 0.0 { deg - 180.0 } else { deg + 180.0 };
    let round = |deg: f32| -tool_at(rig, arm, tip, way, deg).transform_vector3(Vec3::Z).dot(fingers);
    if (round(deg) - round(other)).abs() > 0.02 { if round(deg) > round(other) { deg } else { other } } else if deg.abs() > 90.0 { other } else { deg }
}
/// How a tool has to stand for a thing that lies in it like that (`lies`, measured from the tool) to come to be at `at`: where its business end goes, which way it points, how far it
/// is turned. The thing may be turned about its own length (y): it is, until the hand comes as nearly as it can from `from`. Says how the thing will be, too.
pub fn hand_for(rig: &Rig, arm: usize, lies: Affine3A, at: Affine3A, from: Vec3) -> (Vec3, Vec3, f32, Affine3A) {
    let a = &rig.arms[arm];
    let (mut best, mut out) = (f32::MIN, None);
    for i in 0..36 {
        let thing = at * Affine3A::from_rotation_y(i as f32 / 36.0 * std::f32::consts::TAU);
        let tool = thing * lies.inverse();
        let d = tool.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y);
        let k = -d.dot(from.normalize_or(Vec3::Y));
        if k > best { best = k; out = Some((tool, d, thing)); }
    }
    let (tool, d, thing) = out.expect("there are always thirty-six ways");
    let tip = Vec3::from(tool.translation) + d * a.l3;
    let x = tool_at(rig, arm, tip, d, 0.0);
    let (p, q) = (x.transform_vector3(Vec3::X), tool.transform_vector3(Vec3::X));
    (tip, d, p.cross(q).dot(d).atan2(p.dot(q)).to_degrees(), thing)
}

// ------------------------------------------------------------------------------------------------ what is a part of the machine, and is handled

/// Where a part is in the room while nothing has moved.
pub fn made_at(rig: &Rig, b: Id) -> Affine3A {
    let mut x = rig.bones[b as usize].rest;
    let mut on = rig.bones[b as usize].on;
    while on != crate::kit::BASE { x = rig.bones[on as usize].rest * x; on = rig.bones[on as usize].on; }
    x
}
/// How a tool stands while something that lies in it like that (`lies`, measured from the tool) is in such a place: where its business end is, which way it points, and how far it is turned
/// about that. (The arm's foot has to be where it was made.)
pub fn tool_for(rig: &Rig, arm: usize, lies: Affine3A, at: Affine3A) -> (Vec3, Vec3, f32) {
    let tool = at * lies.inverse();
    let d = tool.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y);
    let tip = Vec3::from(tool.translation) + d * rig.arms[arm].l3;
    let (p, q) = (tool_at(rig, arm, tip, d, 0.0).transform_vector3(Vec3::X), tool.transform_vector3(Vec3::X));
    (tip, d, p.cross(q).dot(d).atan2(p.dot(q)).to_degrees())
}
/// How a thing lies in a tool that has it by such a place (`at`, measured as the thing is), the tool pointing along `way`; `x`: which way of the thing's is then the tool's own x (for a hand: what
/// runs across its palm). `long`: from the wrist to the business end.
pub fn lies_in(long: f32, at: Vec3, way: Vec3, x: Vec3) -> Affine3A {
    let d = way.normalize_or(Vec3::NEG_Y);
    stood(at - d * long, -d, x).inverse()
}
/// A directed place: `y` runs up along it, `x` as nearly as it can like that.
pub fn stood(at: Vec3, y: Vec3, x: Vec3) -> Affine3A {
    let y = y.normalize_or(Vec3::Y);
    let x = (x - y * x.dot(y)).normalize_or(across(y).0);
    Affine3A::from_mat3_translation(Mat3::from_cols(x, y, x.cross(y)), at)
}
impl Score {
    /// An arm is somewhere at a given second: it sets out `long` before that, or as soon as it has done its last.
    pub fn by(&mut self, h: &mut Hand, t: f32, long: f32, at: Spot, e: Ease, arc: [f32; 3]) {
        h.t = h.t.max(t - long);
        let long = (t - h.t).max(0.06);
        self.over(h, at, long, e, arc);
    }
    /// What an arm has in its hand is at `at` at a given second: `lies` is how it lies there, measured from the tool.
    #[allow(clippy::too_many_arguments)]
    pub fn carries(&mut self, rig: &Rig, h: &mut Hand, lies: Affine3A, at: Affine3A, t: f32, long: f32, e: Ease, arc: [f32; 3]) {
        let (tip, way, roll) = tool_for(rig, h.arm, lies, at);
        h.t = h.t.max(t - long);
        let long = (t - h.t).max(0.06);
        self.point(h, Way::Dir(way), long * 0.92);
        // (round by the shorter way)
        let was = self.rolled_to(h.arm);
        let roll = was + (roll - was + 180.0).rem_euclid(360.0) - 180.0;
        self.roll(h, roll, long * 0.92, Ease::Soft);
        self.over(h, Spot::At(tip), long, e, arc);
    }
    /// It goes to a part of the machine that stands where it was made, or where it was put last (`from`), and has it in its hand at that second: from then on the part goes with the tool.
    #[allow(clippy::too_many_arguments)]
    pub fn fetches(&mut self, rig: &Rig, h: &mut Hand, b: Id, lies: Affine3A, from: Affine3A, t: f32, long: f32, sound: &'static str) {
        let (tip, way, _) = tool_for(rig, h.arm, lies, from);
        let near = Affine3A::from_translation(-way * 0.16) * from;
        self.open(h, 0.9, 0.3, Ease::Out);
        self.carries(rig, h, lies, near, t - 0.42, long - 0.42, Ease::Soft, [0.0, 0.06, 0.0]);
        self.carries(rig, h, lies, from, t - 0.12, 0.30, Ease::Oil, [0.0; 3]);
        self.open(h, 0.12, 0.14, Ease::Hit);
        self.sound(t, sound, Spot::At(tip), 0.45, 1.0);
        self.holds(rig, h.arm, b, lies, t);
        h.t = h.t.max(t + 0.04);
    }
    /// From that second on a part is in the hand of an arm.
    pub fn holds(&mut self, rig: &Rig, arm: usize, b: Id, lies: Affine3A, t: f32) {
        let (_, q, at) = lies.to_scale_rotation_translation();
        self.rides(rig, b, t, 0.08, Spot::On(rig.arms[arm].tool, at), q, Ease::Soft, [0.0; 3]);
    }
    /// It puts what it has down in such a place, and lets go of it at that second; and draws back a little.
    #[allow(clippy::too_many_arguments)]
    pub fn puts_back(&mut self, rig: &Rig, h: &mut Hand, b: Id, lies: Affine3A, to: Affine3A, t: f32, long: f32, sound: &'static str) {
        let (tip, way, _) = tool_for(rig, h.arm, lies, to);
        self.carries(rig, h, lies, Affine3A::from_translation(-way * 0.10) * to, t - 0.25, long - 0.25, Ease::Soft, [0.0, 0.05, 0.0]);
        self.carries(rig, h, lies, to, t, 0.24, Ease::Oil, [0.0; 3]);
        let (_, q, at) = to.to_scale_rotation_translation();
        self.rides(rig, b, t, 0.06, Spot::At(at), q, Ease::Soft, [0.0; 3]);
        self.sound(t, sound, Spot::At(tip), 0.4, 0.95);
        self.open(h, 0.9, 0.16, Ease::Out);
        h.t = h.t.max(t + 0.10);
        self.to(h, Spot::At(tip - way * 0.20), 0.3, Ease::Out);
    }
}
