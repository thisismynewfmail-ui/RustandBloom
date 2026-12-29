//! What the great machines of a metropolis have in common (`regulator.rs`, `tower.rs`, `two.rs`, `points.rs`, `old.rs`, `hat.rs`, `stand.rs`): the beat on which all of them strike, a frame
//! that comes to them on a rail wherever that runs, and a few shapes that are too large for a bay.
//!
//! **The beat.** What is heavy there strikes on the same beats of the house whether anybody lies under it or not. So whatever a habit does by the beat asks [`beat`], and a score asks
//! [`first`] on which beat it begins and [`next`] when the one comes that it has to wait for: then nobody hears where the one ends and the other begins.

use super::*;
use crate::body::J;
use crate::kit::{Id, P3};
use crate::paint::Stuff;
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease, What, BEAT};
use crate::stuff as S;
use crate::track::Track;
use glam::Quat;

// ------------------------------------------------------------------------------------------------ the beat

/// So many beats until one begins to count anew: all that goes round in a great house goes into it.
const ROUND: u32 = 4096;
/// Which beat it is, to a hair, for a habit: the house says so; and where nobody does, it goes by how long it has run.
pub fn beat(n: &Now) -> f32 {
    (if n.beat > 0.0 { n.beat } else { (n.run / BEAT) as f64 }).rem_euclid(ROUND as f64) as f32
}
/// The beat on which a job begins.
pub fn first(j: &Job) -> f32 {
    (j.beat % ROUND) as f32
}
/// So many beats, in seconds of a score.
pub fn secs(beats: f32) -> f32 {
    beats * BEAT
}
/// The second of a score at which the next beat falls, not before `t`, that comes `off` beats after one that divides by `gear`.
pub fn next(j: &Job, t: f32, gear: f32, off: f32) -> f32 {
    let b = first(j);
    ((((b + (t - 0.02) / BEAT - off) / gear).ceil() * gear + off - b) * BEAT).max(0.0)
}
/// 0 .. 1, gently at both ends.
pub fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Nought, up to one at `at`, and nought again, `wide` to either side.
pub fn hump(x: f32, at: f32, wide: f32) -> f32 {
    ease(1.0 - ((x - at) / wide).abs())
}
/// From a blow on: all at once, and it dies away within so long.
pub fn after(x: f32, long: f32) -> f32 {
    if (0.0..long).contains(&x) { (1.0 - x / long).powi(2) } else { 0.0 }
}

// ------------------------------------------------------------------------------------------------ a frame, wherever the rail runs

/// A length of the Line's rail that belongs to a machine, and the frame that hangs from it: what `dock.rs` is to a bay, for whatever stands somewhere else. Its parts have the names they have there.
#[derive(Clone, Copy, Debug)]
pub struct Berth {
    /// the piece of rail, and the frame on it, that rolls along
    pub piece: Id,
    pub frame: Id,
    pub swing: Id,
    pub cuffs: [Id; 2],
    pub loops: [Id; 2],
    /// its lamp, that says that somebody is in it
    pub lamp: usize,
}
/// Put it into a machine: the middle of that piece of rail is there, and it goes so far along x to either side. (Its lamp and its parts come where this is said.)
pub fn berth(k: &mut Bench, s: &Spec, at: P3, half: f32) -> Id {
    let piece = k.part("dock.piece", at, |k| {
        k.cube([0.0, 0.09, 0.0], [half * 2.0, 0.035, 0.17], S::IRON);
        k.cube([0.0, 0.0, 0.0], [half * 2.0, 0.15, 0.035], S::PLATE_DARK);
        k.cube([0.0, -0.075, 0.0], [half * 2.0, 0.035, 0.17], S::STEEL);
    });
    k.on(piece, |k| {
        let frame = k.bone("dock.frame", [0.0; 3]);
        k.on(frame, |k| super::hanger::frame(k, s, "dock."));
    });
    piece
}
impl Berth {
    pub fn of(rig: &Rig) -> Berth {
        let b = |n: &str| rig.bone(n);
        Berth { piece: b("dock.piece"), frame: b("dock.frame"), swing: b("dock.swing"), cuffs: [b("dock.cuff.l"), b("dock.cuff.r")], loops: [b("dock.loop.l"), b("dock.loop.r")], lamp: lamp_of(rig) }
    }
    /// How long somebody is, against whom the frame was made for: so much lower are their hips when the hooks are under their arms.
    pub fn longer(j: &Job) -> f32 {
        (j.tall / 1.65 - 1.0) * 0.26
    }
    pub fn seat(&self, rig: &Rig, j: &Job) -> Spot {
        rig.at("dock.seat").off([0.0, -Berth::longer(j), 0.0])
    }
    /// They hang in it: hips, wrists, ankles.
    pub fn holds(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32, long: f32) {
        s.seat(0, t, long, self.seat(rig, j), Quat::IDENTITY, Ease::Oil);
        for (i, w) in [J::WristL, J::WristR].into_iter().enumerate() { s.pin(0, w, t, long, Spot::On(self.cuffs[i], Vec3::ZERO), 1.0, Ease::Oil); }
        for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { s.pin(0, w, t, long, Spot::On(self.loops[i], Vec3::ZERO), 0.7, Ease::Oil); }
    }
    /// There is no frame, from the first moment on.
    pub fn none(&self, s: &mut Score) {
        s.set(self.frame, Dof::Size, -1.0);
        s.lamp(self.lamp, 0.0, 0.01, 0.0);
    }
    /// It rolls along these places, measured from the middle of the piece, and is turned meanwhile from the one bearing to the other (0: its front to -z). Says when it stands.
    pub fn rolls(&self, s: &mut Score, t: f32, long: f32, way: &[P3], yaw: [f32; 2], e: Ease) -> f32 {
        const N: usize = 16;
        let track = Track::new(&way.iter().map(|p| Vec3::from(*p)).collect::<Vec<_>>(), 0.7, false);
        let all = track.long();
        let place = |u: f32| { let p = track.at(u * all).0; [p.x, p.y, p.z, yaw[0] + (yaw[1] - yaw[0]) * ease(u)] };
        const D: [Dof; 4] = [Dof::X, Dof::Y, Dof::Z, Dof::RY];
        if t <= 0.0 { for (d, v) in D.into_iter().zip(place(0.0)) { s.set(self.frame, d, v); } }
        for i in 0..N {
            let v = place(e.at((i + 1) as f32 / N as f32));
            for (d, v) in D.into_iter().zip(v) { s.go(self.frame, d, t + long * i as f32 / N as f32, long / N as f32, v, Ease::Line); }
        }
        s.hum(t, long, "arm.on.mill.rail", Spot::On(self.frame, Vec3::ZERO), 0.45, 1.0);
        t + long
    }
    /// They come, hanging, by that way. The first thing in a score.
    pub fn comes(&self, s: &mut Score, rig: &Rig, j: &Job, long: f32, way: &[P3], yaw: [f32; 2], e: Ease) -> f32 {
        self.holds(s, rig, j, 0.0, 0.0);
        s.fight(0, 0.0, 0.1, j.fight);
        let t = self.rolls(s, 0.0, long, way, yaw, e);
        s.sound(t, "arm.mill.carrier_stop", Spot::On(self.piece, Vec3::ZERO), 0.7, 1.0);
        t
    }
    /// It swings after a jerk, less and less.
    pub fn sways(&self, s: &mut Score, t: f32, deg: f32) {
        let d = s.dice.sign() * deg * s.dice.range(0.7, 1.2);
        let mut t = t - 0.1;
        for i in 0..5 { t = s.go(self.swing, Dof::RX, t, if i == 0 { 0.38 } else { 0.72 }, d * [1.0, -0.62, 0.36, -0.18, 0.0][i], Ease::Soft); }
    }
    /// The frame lets go of one of their joints, and whoever has it now has it alone.
    pub fn lets_go(&self, s: &mut Score, who: u8, j: J, t: f32) {
        let b = match j { J::WristL => self.cuffs[0], J::WristR => self.cuffs[1], J::AnkleL => self.loops[0], _ => self.loops[1] };
        s.sound(t, "arm.mill.unlatch", Spot::On(b, Vec3::ZERO), 0.45, 1.0);
        s.pin(who, j, t, 0.16, Spot::On(b, Vec3::ZERO), 0.0, Ease::Out);
        let deg = s.dice.range(20.0, 50.0);
        s.go(b, Dof::RX, t, 0.25, deg, Ease::Snap);
        s.go(b, Dof::RX, t + 0.3, 1.2, 0.0, Ease::Soft);
    }
    /// Nobody is in it any more, and it has gone the way the rail goes: from here on it is the house's.
    pub fn is_sent_off(&self, s: &mut Score, t: f32) {
        s.deed(t, Deed::Frame(0));
        s.go(self.frame, Dof::Size, t, 0.01, -1.0, Ease::Line);
        s.lamp(self.lamp, t, 0.01, 0.0);
    }
    /// They go, hanging as they came; and are the house's from then on. Whatever the machine does after that it does without them: they stay where they were last, and the frame is not there any more.
    pub fn takes_away(&self, s: &mut Score, rig: &Rig, t: f32) {
        let mut p = rig.still();
        s.pose(&mut p, t);
        let f = rig.solve(&p, &[]);
        let x = f.bones[self.swing as usize];
        let hips = match rig.at("dock.seat") { Spot::On(_, at) => at, _ => Vec3::ZERO };
        s.seat(0, t, 0.01, Spot::At(x.transform_point3(hips)), x.to_scale_rotation_translation().1, Ease::Line);
        for (w, b) in [(J::WristL, self.cuffs[0]), (J::WristR, self.cuffs[1]), (J::AnkleL, self.loops[0]), (J::AnkleR, self.loops[1])] { s.pin(0, w, t, 0.01, Spot::At(f.bones[b as usize].translation.into()), 0.0, Ease::Line); }
        s.deed(t, Deed::Pass(0));
        s.go(self.frame, Dof::Size, t + 0.01, 0.01, -1.0, Ease::Line);
        s.lamp(self.lamp, t, 0.01, 0.0);
        s.cue(t, What::Jolt(0.03));
        s.end(t + 0.05);
    }
}
/// What a frame does by itself; and with nobody in the machine there is none.
pub fn berth_lives(rig: &Rig, p: &mut Pose, n: &Now) {
    super::hanger::lives(rig, "dock.", p, n);
    if n.t.is_none() {
        p.grow[rig.bone("dock.frame") as usize] = Vec3::splat(GONE);
        p.lamp[lamp_of(rig)] = 0.0;
    }
}
fn lamp_of(rig: &Rig) -> usize {
    super::foundry::lamp_on(rig, "dock.swing")
}

// ------------------------------------------------------------------------------------------------ shapes

/// Something grown, through places as one writes them down: where, and how thick there.
pub fn grown(k: &mut Bench, path: &[(P3, f32)], sides: usize, m: Stuff) {
    k.gut(&path.iter().map(|p| (Vec3::from(p.0), p.1)).collect::<Vec<_>>(), sides, m);
}
/// The same with softer bends: so many pieces between each two places.
pub fn grown_soft(k: &mut Bench, path: &[(P3, f32)], pieces: usize, sides: usize, m: Stuff) {
    let c = crate::shapes::curve(&path.iter().map(|p| Vec3::from(p.0)).collect::<Vec<_>>(), pieces);
    let n = path.len() - 1;
    let v: Vec<(Vec3, f32)> = c.into_iter().enumerate().map(|(i, q)| { let u = i as f32 / pieces as f32; let a = (u as usize).min(n - 1); let u = ease(u - a as f32); (q, path[a].1 + (path[a + 1].1 - path[a].1) * u) }).collect();
    k.gut(&v, sides, m);
}
/// How far a thigh leans that has a shin of the same length under it, when its two ends are so far from one another, in degrees.
pub fn knee(one: f32, far: f32) -> f32 {
    (far / (2.0 * one)).clamp(0.0, 1.0).acos().to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever a job is told of when it begins, its blows fall on the beats on which they fall when nobody is there.
    #[test]
    fn a_blow_falls_when_it_would_have_fallen_anyway() {
        for from in [0u32, 1, 5, 8, 130, 4095, 5000] {
            let j = Job { beat: from, ..Default::default() };
            for i in 0..60 {
                let t = i as f32 * 0.73;
                for (gear, off) in [(1.0f32, 0.0f32), (8.0, 0.0), (8.0, 4.0), (16.0, 12.0)] {
                    let q = next(&j, t, gear, off);
                    let b = first(&j) + q / BEAT;
                    assert!(q >= t - 0.03 && q < t + gear * BEAT + 0.03, "{from} {t} {gear}: {q}");
                    assert!(((b - off) / gear - ((b - off) / gear).round()).abs() < 2e-3, "{from} {t} {gear} {off}: beat {b}");
                }
            }
        }
        assert_eq!(beat(&Now { beat: 4096.0 * 3.0 + 2.5, ..Default::default() }), 2.5);
        assert!((beat(&Now { run: 11.0, ..Default::default() }) - 10.0).abs() < 1e-4);
    }

    /// Eight of them, one after the other: one is thrown back and one is not, one is struck twice and one three times, one hand slips. Whoever stands there and looks on does not see the same thing twice.
    #[test]
    fn no_two_of_them_go_through_it_in_the_same_way() {
        for (m, long, option) in [(&super::super::regulator::MAKE, 1.0f32, "on"), (&super::super::regulator::MAKE, 1.0, "off"), (&super::super::tower::MAKE, 1.0, "brick"), (&super::super::tower::MAKE, 2.0, "bar"), (&super::super::two::MAKE, 1.0, "hold"), (&super::super::points::MAKE, 1.0, "call"), (&super::super::old::MAKE, 1.0, "slot"), (&super::super::hat::MAKE, 1.0, "lid"), (&super::super::stand::MAKE, 1.0, "roll"), (&super::super::stand::MAKE, 4.0, "roll")] {
            let spec = Spec { long, ..Default::default() };
            let rig = m.bones(&spec);
            let mut ways: Vec<Vec<&str>> = (1..=8).map(|seed| {
                let tall = if m.id == "stand" { 1.0 } else { 1.68 };
                let s = (m.score)(&rig, &spec, &Job { option: m.option(option).expect(option), seed, has: 63, tall, awake: true, much: 0.6, cruel: 0.5, fight: 0.5, ..Default::default() });
                let mut v: Vec<(f32, &str)> = s.cues.iter().filter_map(|c| match c.what { What::Sound(n, ..) => Some((c.t, n)), _ => None }).collect();
                v.sort_by(|a, b| a.0.total_cmp(&b.0));
                v.into_iter().map(|q| q.1).collect()
            }).collect();
            ways.sort();
            ways.dedup();
            assert!(ways.len() >= 3, "{}.{option}: {} ways among eight", m.id, ways.len());
        }
    }
}
