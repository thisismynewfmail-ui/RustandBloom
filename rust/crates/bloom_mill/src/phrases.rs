//! What arms do over and over, never twice the same way: come near, make sure, take hold, undo bolts, cut, pull, carry, look somebody over, hand
//! on, wait. A station says what is to be done; how it is done is thrown here, out of the score's own dice, by how it is worked (`Hands`).

use crate::body::{Part, J};
use crate::kit::{across, Id};
use crate::rig::{Rig, Spot, Way};
use crate::score::{Deed, Ease, Fx, Hand, Score, What};
use glam::{Quat, Vec3};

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
        let _ = from;
        self.to(h, before(at, d, 0.18), m.secs(0.4), Ease::Out);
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
