//! What comes off somebody whole: the shell of a back, the front of a shin, the outside of a forearm, the cap of a shoulder. A plate keeps its paint, its dents and its holes; and what was under it is
//! bare from then on ([`crate::score::Deed::Peel`]).
//!
//! Where it is cut is said here once, for every model there is. Whoever has a body made of corners takes that part of it by itself, as it stands, with nothing on; keeps what lies in a band of its
//! height ([`Plate::band`]), and of that the outer half ([`Plate::half`]). What is left over of the part is what one sees afterwards, with a frame in it ([`under`]). The numbers are those by which such
//! a plate is worn afterwards (`droid/wrought.rs` in the core).
//!
//! In a space of its own a plate has its middle at nought, stands upright, and its outside looks to -z, to whoever is before one ([`Plate::turn`]).

use crate::body::{Part, J};
use crate::kit::{Bench, Hers, Id};
use crate::stuff as S;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

/// A plate of somebody. `L` is their own left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Plate { Back, CapL, CapR, ForeL, ForeR, ShinL, ShinR }
impl Plate {
    pub const ALL: [Plate; 7] = [Plate::Back, Plate::CapL, Plate::CapR, Plate::ForeL, Plate::ForeR, Plate::ShinL, Plate::ShinR];
    /// The part it is peeled off.
    pub const fn of(self) -> Part {
        match self { Plate::Back => Part::Torso, Plate::CapL | Plate::ForeL => Part::ArmL, Plate::CapR | Plate::ForeR => Part::ArmR, Plate::ShinL => Part::LegL, Plate::ShinR => Part::LegR }
    }
    /// The joint of theirs that its place is measured from.
    pub const fn joint(self) -> J {
        match self { Plate::Back => J::Chest, Plate::CapL => J::ShoulderL, Plate::CapR => J::ShoulderR, Plate::ForeL => J::ElbowL, Plate::ForeR => J::ElbowR, Plate::ShinL => J::KneeL, Plate::ShinR => J::KneeR }
    }
    /// Which way its outside looks while it is on them.
    pub fn out(self) -> Vec3 {
        match self { Plate::Back => Vec3::Z, Plate::ShinL | Plate::ShinR => Vec3::NEG_Z, p => Vec3::X * p.of().side() }
    }
    /// How its own space stands on them: about their upright axis.
    pub fn turn(self) -> Quat {
        match self { Plate::Back => Quat::from_rotation_y(PI), Plate::ShinL | Plate::ShinR => Quat::IDENTITY, p => Quat::from_rotation_y(-p.of().side() * FRAC_PI_2) }
    }
    /// From how high to how high it goes, of a part that by itself, as it hangs, reaches from `lo` to `hi`.
    pub fn band(self, lo: f32, hi: f32) -> [f32; 2] {
        let (a, b) = match self { Plate::Back => (0.49, 0.93), Plate::CapL | Plate::CapR => (0.73, 1.0), Plate::ForeL | Plate::ForeR => (0.27, 0.53), Plate::ShinL | Plate::ShinR => (0.17, 0.45) };
        [lo + (hi - lo) * a, lo + (hi - lo) * b]
    }
    /// Of what lies in that band, and has such a box round it, the outer half: whatever is on that side of such a plane.
    pub fn half(self, lo: Vec3, hi: Vec3) -> (Vec3, Vec3) {
        let (out, mid) = (self.out(), (lo + hi) * 0.5);
        match self { Plate::Back => (Vec3::Z * hi.z * 0.10, out), _ => (mid + out * ((hi - lo) * 0.5).dot(out.abs()) * 0.16, out) }
    }
    /// Where the middle of it is on somebody ordinary who is so tall, measured from [`Plate::joint`]; and how large it is, in its own space.
    pub fn on(self, tall: f32) -> (Vec3, Vec3) {
        let s = self.of().side();
        let (at, size) = match self {
            Plate::Back => (Vec3::new(0.0, 0.012, 0.068), Vec3::new(0.36, 0.235, 0.11)),
            Plate::CapL | Plate::CapR => (Vec3::new(s * 0.050, -0.030, 0.0), Vec3::new(0.15, 0.155, 0.075)),
            Plate::ForeL | Plate::ForeR => (Vec3::new(s * 0.026, -0.090, 0.0), Vec3::new(0.085, 0.155, 0.040)),
            Plate::ShinL | Plate::ShinR => (Vec3::new(0.0, -0.120, -0.036), Vec3::new(0.110, 0.195, 0.050)),
        };
        (at * tall / 1.65, size * tall / 1.65)
    }
    /// How it is in its own space, seen from that joint.
    pub fn stands(self, tall: f32) -> Affine3A {
        Affine3A::from_rotation_translation(self.turn(), self.on(tall).0)
    }
}

/// What one sees where a back has been: ribs of iron, the column they are on, and what runs down along it. For a trunk like that of somebody who is 1.65 m; about their chest, as they stand.
pub fn under(k: &mut Bench) {
    let iron = S::BLACK_IRON.rust(0.10, 4.0);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    for (i, y) in [-0.055f32, -0.012, 0.030, 0.072, 0.112].into_iter().enumerate() {
        let w = [0.120f32, 0.140, 0.150, 0.146, 0.124][i];
        // (one has been straightened, and one is missing on the left)
        for s in [-1.0f32, 1.0] { if i == 3 && s < 0.0 { continue; } k.gut(&[(v(s * 0.012, y, 0.030), 0.008), (v(s * w * 0.62, y - 0.004, 0.034), 0.008), (v(s * w, y - 0.012, 0.004), 0.007), (v(s * w * 0.96, y - 0.022, -0.040), 0.005)], 5, iron); }
    }
    k.gut(&[(v(0.0, -0.110, 0.020), 0.016), (v(0.0, 0.0, 0.034), 0.018), (v(0.0, 0.140, 0.018), 0.015)], 6, S::STEEL);
    for (i, m) in [S::SINEW, S::COPPER_PIPE, S::HOSE].into_iter().enumerate() { let x = [-0.030f32, 0.026, 0.050][i]; k.gut(&[(v(x, -0.105, 0.010), 0.006), (v(x * 1.5, -0.01, 0.040), 0.007), (v(x, 0.135, 0.012), 0.006)], 5, m); }
    k.cube([-0.062, 0.010, 0.010], [0.052, 0.070, 0.036], S::PLATE_DARK);
}

/// Bones out of somebody's back, by themselves, so that they can be drawn out one after another: `n` links along +y, each `long` metres, in their own colour ([`Hers::Shell`]). Says which parts they are.
pub fn bones(k: &mut Bench, name: &str, n: usize, long: f32) -> Vec<Id> {
    let m = S::SHELL.rust(0.04, 4.0).polish(0.3);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * long;
    let one = k.cast(|k| {
        k.loft(&[([0.0, -0.36 * long, 0.0], [0.62 * long, 0.58 * long], 2.6), ([0.0, 0.0, 0.0], [0.48 * long, 0.44 * long], 2.4), ([0.0, 0.36 * long, 0.0], [0.62 * long, 0.58 * long], 2.6)], [0.0, 1.0, 0.0], 7, m);
        k.gut(&[(v(0.0, 0.05, 0.20), 0.13 * long), (v(0.0, -0.10, 0.62), 0.045 * long)], 5, m);
        for s in [-1.0f32, 1.0] { k.gut(&[(v(s * 0.22, 0.05, 0.05), 0.12 * long), (v(s * 0.66, -0.02, 0.16), 0.04 * long)], 5, m); }
    });
    // (what they are strung on is dark, and stays that whatever colour is laid over it)
    let cord = k.cast(|k| { k.tube([0.0, -0.62 * long, 0.0], [0.0, 0.62 * long, 0.0], 0.10 * long, 5, S::SINEW_DARK); });
    (0..n).map(|i| {
        let q = k.free_bone(format!("{name}.{i}"));
        k.on(q, |k| { k.put(&cord, Affine3A::IDENTITY); k.put(&one, Affine3A::from_scale(Vec3::splat(1.0 - 0.012 * i as f32))); });
        k.hers(q, Hers::Shell);
        q
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Build;

    /// Every plate is on the outside of the part it is of, no two that come off one after another are in each other's way, and in its own space the outside of each looks to whoever is before one.
    #[test]
    fn a_plate_is_on_the_outside_and_nowhere_else() {
        let b = Build::of(1.65);
        for p in Plate::ALL {
            assert!((p.turn() * Vec3::NEG_Z).dot(p.out()) > 0.999, "{p:?} looks to {:?}", p.turn() * Vec3::NEG_Z);
            let (at, size) = p.on(1.65);
            assert!(at.dot(p.out()) > 0.0, "{p:?} is within them");
            for q in Plate::ALL.into_iter().filter(|q| *q != p) {
                let (a, c) = (b.pos(p.joint()) + at, b.pos(q.joint()) + q.on(1.65).0);
                let (s, t) = ((p.turn() * size).abs() * 0.5, (q.turn() * q.on(1.65).1).abs() * 0.5);
                let far = (a - c).abs() - s - t;
                assert!(far.max_element() > -0.045, "{p:?} and {q:?} are {:.3} into one another", far.max_element());
            }
            let [lo, hi] = p.band(0.0, 1.0);
            assert!(lo < hi && hi <= 1.0);
        }
    }
}
