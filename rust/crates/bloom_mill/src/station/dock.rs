//! How somebody who hangs on the Line gets into a station and out of it again. The same in every bay that takes whole people, so that whoever builds one can
//! begin with them where they hang.
//!
//! The rail comes in from the gallery at the left hand of whoever stands before the bay (+x), goes along over it, and out again at the right. Its height is
//! [`RAIL`]. They wait at the [`GATE`], looking in, and see what is done to the one before them. When it is their turn they are drawn round the corner and
//! turned about, and hang at the [`DOCK`] with their face to the gallery. There a length of the rail comes down with them on two telescopes ([`DROP`]):
//! now their seat is at [`HUNG`], and hands can get at them.
//!
//! The frame they hang in while they are here belongs to the station (parts called `dock.*`); the one on the Line is not drawn meanwhile. Whoever is
//! taken out of it sends it away empty ([`Dock::sends_off`]).

use super::*;
use crate::body::J;
use crate::kit::{Id, P3};
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease, What};
use crate::stuff as S;
use glam::Quat;

/// How high the rail is over the floor of a bay.
pub const RAIL: f32 = 5.05;
/// Where they hang while something is done to them; where the way out begins.
pub const DOCK: P3 = [0.0, RAIL, -0.75];
/// Where the next one waits.
pub const GATE: P3 = [2.6, RAIL, -2.9];
/// How far they are let down.
pub const DROP: f32 = 1.77;
/// The bottom of their spine once they have been let down (whoever is 1.65 m tall; `hanger` moves it for others), and their wrists and ankles.
pub const HUNG: P3 = [0.0, 1.42, -0.75];
/// The corner of the rail: this wide.
const R: f32 = 1.0;
/// Half as long as the piece of rail that comes down.
pub const PIECE: f32 = 0.7;

/// The way the rail takes through a bay, from the gate to the dock and out on the other side, as points; whoever lays the rails asks here.
pub fn way_in() -> [P3; 3] {
    [GATE, [GATE[0], RAIL, DOCK[2]], DOCK]
}
pub fn way_out() -> [P3; 3] {
    [DOCK, [-GATE[0], RAIL, DOCK[2]], [-GATE[0], RAIL, GATE[2]]]
}

/// Its parts, by number.
#[derive(Clone, Copy, Debug)]
pub struct Dock {
    pub piece: Id,
    pub frame: Id,
    pub swing: Id,
    pub cuffs: [Id; 2],
    pub loops: [Id; 2],
    tubes: [Id; 3],
}

/// Put it into a station. Call it last: its lamp comes after all the others, and so do its parts.
pub fn build(k: &mut Bench, s: &Spec) {
    // ---- what the telescopes come out of
    k.cube([0.0, RAIL + 0.58, DOCK[2]], [1.5, 0.34, 0.46], S::PLATE_DARK).band(crate::kit::F::Sides, 0.0, 0.06, S::HAZARD);
    for x in [-0.5f32, 0.5] { k.tube([x, RAIL + 0.36, DOCK[2]], [x, RAIL + 0.74, DOCK[2]], 0.085, 8, S::IRON); }
    for i in 0..3 {
        let r = 0.070 - 0.013 * i as f32;
        k.part(&format!("dock.t{i}"), [0.0, RAIL + 0.16, DOCK[2]], |k| { for x in [-0.5f32, 0.5] { k.tube([x, 0.0, 0.0], [x, 0.52, 0.0], r, 8, S::ROD); k.tube([x, 0.0, 0.0], [x, 0.03, 0.0], r + 0.012, 8, S::IRON); } });
    }
    let piece = k.part("dock.piece", [0.0, RAIL, DOCK[2]], |k| {
        // (the same girder as the rail of the Line, `line.rs`)
        k.cube([0.0, 0.09, 0.0], [PIECE * 2.0, 0.035, 0.17], S::IRON);
        k.cube([0.0, 0.0, 0.0], [PIECE * 2.0, 0.15, 0.035], S::PLATE_DARK);
        k.cube([0.0, -0.075, 0.0], [PIECE * 2.0, 0.035, 0.17], S::STEEL);
        for x in [-0.5f32, 0.5] { k.tube([x, 0.08, 0.0], [x, 0.62, 0.0], 0.031, 8, S::ROD); }
        k.cube([0.0, 0.17, 0.0], [1.14, 0.10, 0.10], S::HAZARD);
    });
    k.on(piece, |k| {
        let frame = k.bone("dock.frame", [0.0; 3]);
        k.on(frame, |k| super::hanger::frame(k, s, "dock."));
    });
    k.socket("in", GATE, [0.0, 0.0, 1.0]);
    k.socket("out.0", DOCK, [-1.0, 0.0, 0.0]);
    k.socket("dock", HUNG, [0.0, 1.0, 0.0]);
}
/// What it does by itself: call it in the station's habit. With nobody in the station there is no frame.
pub fn habit(rig: &Rig, p: &mut Pose, n: &Now) {
    super::hanger::lives(rig, "dock.", p, n);
    if n.t.is_none() { p.grow[rig.bone("dock.frame") as usize] = Vec3::splat(GONE); }
}

impl Dock {
    pub fn of(rig: &Rig) -> Dock {
        let b = |n: &str| rig.bone(n);
        Dock { piece: b("dock.piece"), frame: b("dock.frame"), swing: b("dock.swing"), cuffs: [b("dock.cuff.l"), b("dock.cuff.r")], loops: [b("dock.loop.l"), b("dock.loop.r")], tubes: [b("dock.t0"), b("dock.t1"), b("dock.t2")] }
    }
    /// Where their seat is in the frame, wherever that is just now.
    pub fn seat(&self, rig: &Rig, j: &Job) -> Spot {
        rig.at("dock.seat").off([0.0, -(j.tall / 1.65 - 1.0) * 0.26, 0.0])
    }
    fn holds(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32, long: f32) {
        s.seat(0, t, long, self.seat(rig, j), Quat::IDENTITY, Ease::Oil);
        for (i, w) in [J::WristL, J::WristR].into_iter().enumerate() { s.pin(0, w, t, long, Spot::On(self.cuffs[i], Vec3::ZERO), 1.0, Ease::Oil); }
        for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { s.pin(0, w, t, long, Spot::On(self.loops[i], Vec3::ZERO), 0.7, Ease::Oil); }
    }
    /// They are drawn from the gate to the dock, looking in, and are turned about on the last of it. Says when they hang still. The first thing in a score.
    pub fn comes(&self, s: &mut Score, rig: &Rig, j: &Job) -> f32 {
        self.comes_after(s, rig, j, 0.0)
    }
    /// The same after so many seconds; until then they hang at the gate and look on: where something has to be made ready for them first.
    pub fn comes_after(&self, s: &mut Score, rig: &Rig, j: &Job, wait: f32) -> f32 {
        self.holds(s, rig, j, 0.0, 0.0);
        s.fight(0, 0.0, 0.1, j.fight);
        let secs = s.dice.range(3.6, 4.8) * (1.0 + 0.25 * j.cruel);
        // (it starts at once, or the chain has to take up its slack first)
        let t0 = wait + if s.dice.chance(0.5) { 0.0 } else { s.dice.range(0.2, 0.7) };
        let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Soft, Ease::Notch(3)]);
        let (a, q, b) = (DOCK[2] - R - GATE[2], R * std::f32::consts::FRAC_PI_2, GATE[0] - R - DOCK[0]);
        let place = |u: f32| {
            let d = u * (a + q + b);
            let (x, z, y) = if d < a { (GATE[0], GATE[2] + d, 180.0) } else if d < a + q { let w = (d - a) / R; (GATE[0] - R + w.cos() * R, DOCK[2] - R + w.sin() * R, 180.0 - w.to_degrees()) } else { let v = d - a - q; (GATE[0] - R - v, DOCK[2], 90.0 - 90.0 * (v / b)) };
            [x - DOCK[0], z - DOCK[2], y]
        };
        let p0 = place(0.0);
        for (d, v) in [(Dof::X, p0[0]), (Dof::Z, p0[1]), (Dof::RY, p0[2])] { s.set(self.frame, d, v); }
        const N: usize = 18;
        for i in 0..N {
            let (u, dt) = (e.at((i + 1) as f32 / N as f32), secs / N as f32);
            let v = place(u);
            for (d, v) in [(Dof::X, v[0]), (Dof::Z, v[1]), (Dof::RY, v[2])] { s.go(self.frame, d, t0 + dt * i as f32, dt, v, Ease::Line); }
        }
        s.hum(t0, secs, "arm.on.mill.rail", Spot::On(self.frame, Vec3::ZERO), 0.45, 1.0);
        s.sound(t0, "arm.mill.switch_rail", Spot::at(GATE), 0.6, 1.0);
        let t = t0 + secs;
        s.sound(t, "arm.mill.carrier_stop", Spot::at(DOCK), 0.7, 1.0);
        self.sways(s, t, 5.0);
        t
    }
    /// It swings after a jerk, less and less.
    pub fn sways(&self, s: &mut Score, t: f32, deg: f32) {
        let d = s.dice.sign() * deg * s.dice.range(0.7, 1.2);
        let mut t = t - 0.1;
        for i in 0..5 { let v = d * [1.0, -0.62, 0.36, -0.18, 0.0][i]; t = s.go(self.swing, Dof::RX, t, if i == 0 { 0.38 } else { 0.72 }, v, Ease::Soft); }
    }
    /// The piece of rail goes down with them, or comes up again, to so many metres below where it was. [`DROP`] is where hands can get at them.
    pub fn lowers(&self, s: &mut Score, t: f32, secs: f32, by: f32) -> f32 {
        let up = by < -s.now(self.piece, Dof::Y, t) - 0.01;
        let e = if up { Ease::Oil } else { *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Notch(2)]) };
        for (i, b) in self.tubes.into_iter().enumerate() { s.go(b, Dof::Y, t, secs, -by * (i + 1) as f32 / 4.0, e); }
        s.hum_to(t, secs, "arm.on.mill.ram", Spot::On(self.piece, Vec3::ZERO), [0.5, 0.4], if up { [0.9, 1.2] } else { [1.1, 0.8] });
        let t = s.go(self.piece, Dof::Y, t, secs, -by, e);
        s.sound(t, if up { "arm.mill.hook_home" } else { "arm.mill.clamp" }, Spot::On(self.piece, Vec3::ZERO), 0.5, 0.8);
        t
    }
    /// The frame lets go of one of their joints (wrists, ankles). Whatever has it now has it alone.
    pub fn lets_go(&self, s: &mut Score, j: J, t: f32) {
        let b = match j { J::WristL => self.cuffs[0], J::WristR => self.cuffs[1], J::AnkleL => self.loops[0], _ => self.loops[1] };
        s.sound(t, "arm.mill.unlatch", Spot::On(b, Vec3::ZERO), 0.5, 1.0);
        s.go(b, Dof::RX, t, 0.25, s.dice.clone().range(20.0, 50.0), Ease::Snap);
        s.go(b, Dof::RX, t + 0.3, 1.2, 0.0, Ease::Soft);
    }
    /// They hang in it again: seat first, then wrists and ankles, each with a clack. Whatever had them has let go by `t`. Says when.
    pub fn takes_back(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32, secs: f32) -> f32 {
        let mut end = s.seat(0, t, secs, self.seat(rig, j), Quat::IDENTITY, Ease::Oil);
        s.sound(end, "arm.mill.hook_home", Spot::On(self.swing, Vec3::ZERO), 0.6, 1.0);
        for w in [J::WristL, J::WristR, J::AnkleL, J::AnkleR] {
            let Some(at) = s.pinned(0, w) else { continue };
            // (free for a moment, on the way from the one to the other)
            s.pin(0, w, t - 0.15, 0.15, at, 0.0, Ease::Out);
            let (b, firm) = match w { J::WristL => (self.cuffs[0], 1.0), J::WristR => (self.cuffs[1], 1.0), J::AnkleL => (self.loops[0], 0.7), _ => (self.loops[1], 0.7) };
            let t0 = t + secs + s.dice.range(0.0, 0.5);
            s.pin(0, w, t0, 0.35, Spot::On(b, Vec3::ZERO), firm, Ease::Snap);
            s.sound(t0 + 0.35, "arm.mill.latch", Spot::On(b, Vec3::ZERO), 0.4, 1.1);
            end = f32::max(end, t0 + 0.35);
        }
        end
    }
    /// Up again if it is down, turned the way the rail goes, and off they go. The last thing in a score. Says when it is over.
    pub fn goes(&self, s: &mut Score, t: f32) -> f32 {
        let t = self.turns_away(s, t);
        s.deed(t, Deed::Pass(0));
        s.end(t + 0.05);
        t + 0.05
    }
    /// Nobody is in it any more: it goes up and away by itself, and makes room.
    pub fn sends_off(&self, s: &mut Score, t: f32) -> f32 {
        self.sends_off_by(s, t, 0)
    }
    /// The same by another way out than the first.
    pub fn sends_off_by(&self, s: &mut Score, t: f32, out: u8) -> f32 {
        let t = self.turns_away(s, t);
        s.deed(t, Deed::Frame(out));
        s.go(self.frame, Dof::Size, t, 0.01, -1.0, Ease::Line);
        t
    }
    /// Up if it is down, and turned the way the rail goes; whoever is in it has not left yet.
    pub fn turns_away(&self, s: &mut Score, t: f32) -> f32 {
        let down = -s.now(self.piece, Dof::Y, t);
        let t = if down > 0.01 { self.lowers(s, t, 1.0 + 0.45 * down, 0.0) } else { t };
        let e = *s.dice.pick(&[Ease::Soft, Ease::Snap, Ease::Oil]);
        let t = s.go(self.frame, Dof::RY, t + 0.1, s.dice.clone().range(0.8, 1.4), 90.0, e);
        s.cue(t, What::Jolt(0.03));
        t + 0.1
    }
}
