//! What carries somebody on from the dock: a carriage over the piece of rail there, that takes it (and the frame, and whoever hangs in it) further into the station than
//! the Line goes, over whatever stands open behind it. Jaws, shafts and rolls stand behind the rail, and nobody falls into them by accident.
//!
//! Its parts are called `over.*`; the piece of rail, its tubes and the frame are the dock's (`dock.rs`), and the carriage only takes them along.

use super::*;
use crate::kit::{F, Id};
use crate::rig::Spot;
use crate::score::{Dof, Ease, What};
use crate::stuff as S;

/// How high the carriage runs.
const Y: f32 = dock::RAIL + 0.58;
/// How far its two girders are from the middle.
pub const SIDE: f32 = 0.98;

#[derive(Clone, Copy, Debug)]
pub struct Over {
    cart: Id,
    axles: [Id; 2],
    piece: Id,
    tubes: [Id; 3],
}

/// Two girders from the dock so far back, and the carriage on them. Whatever stands round it has to hold the girders. Call it before `dock::build`.
pub fn build(k: &mut Bench, far: f32) {
    let z = dock::DOCK[2];
    k.both(|k| {
        k.ibeam([SIDE, Y, z - 0.40], [SIDE, Y, z + far + 0.44], 0.13, 0.22, S::PLATE_DARK);
        for z in [z - 0.42, z + far + 0.46] { k.cube([SIDE, Y + 0.02, z], [0.20, 0.30, 0.08], S::HAZARD); }
    });
    k.part("over.cart", [0.0, Y, z], |k| {
        k.cube([0.0, 0.0, 0.0], [1.64, 0.40, 0.54], S::BLACK_IRON).panel(F::Sides, 0.06).stencil(F::Front, [0.30, 0.10], "5T", 1, 0xC9A227);
        k.cube([0.0, 0.24, 0.02], [0.52, 0.10, 0.34], S::IRON);
        k.both(|k| { k.cube([0.84, -0.02, 0.0], [0.05, 0.20, 0.46], S::STEEL); k.bolt([0.45, 0.20, 0.0], [0.0, 1.0, 0.0], 0.05, S::STEEL); });
        for (i, z) in [-0.16f32, 0.16].into_iter().enumerate() {
            k.part(["over.a0", "over.a1"][i], [0.0, -0.02, z], |k| {
                k.both(|k| { k.tube([0.80, 0.0, 0.0], [0.90, 0.0, 0.0], 0.030, 6, S::STEEL); k.tube([0.885, 0.0, 0.0], [0.935, 0.0, 0.0], 0.075, 8, S::STEEL); });
            });
        }
    });
}

impl Over {
    pub fn of(rig: &Rig) -> Over {
        let b = |n: &str| rig.bone(n);
        Over { cart: b("over.cart"), axles: [b("over.a0"), b("over.a1")], piece: b("dock.piece"), tubes: [b("dock.t0"), b("dock.t1"), b("dock.t2")] }
    }
    /// It goes to so far behind the dock (0: back to it), with the piece of rail and all that hangs on it. Says when it stands.
    pub fn carries(&self, s: &mut Score, t: f32, secs: f32, to: f32, e: Ease) -> f32 {
        for b in [self.cart, self.piece].into_iter().chain(self.tubes) { s.go(b, Dof::Z, t, secs, to, e); }
        for a in self.axles { s.go(a, Dof::RX, t, secs, (to / 0.075).to_degrees(), e); }
        s.hum(t, secs, "arm.on.mill.rail", Spot::On(self.cart, Vec3::ZERO), 0.5, 0.8);
        s.sound(t, "arm.mill.switch_rail", Spot::On(self.cart, Vec3::ZERO), 0.5, 0.8);
        s.sound(t + secs, "arm.mill.carrier_stop", Spot::On(self.cart, Vec3::ZERO), 0.7, 0.9);
        s.cue(t + secs, What::Jolt(0.06));
        t + secs
    }
}

// ---- the belt below, that takes away what falls through: the same under the jaws and under the shafts

/// How fast it goes, metres a second.
pub const BELT: f32 = 0.30;
const CLEAT: [&str; 6] = ["cleat0", "cleat1", "cleat2", "cleat3", "cleat4", "cleat5"];
/// It lies on the floor under the middle of the machine and goes to the back, where the house takes it on (`out.1`). It glows a little: what lies on it is warm.
pub fn belt(k: &mut Bench) {
    k.cube([0.0, 0.09, 1.15], [0.66, 0.08, 2.9], S::BELT);
    k.both(|k| { k.beam([0.36, 0.17, -0.28], [0.36, 0.17, 2.6], 0.06, 0.12, S::IRON); });
    for z in [-0.26f32, 2.56] { k.roller([-0.32, 0.09, z], [0.32, 0.09, z], 0.075, S::STEEL); }
    for c in CLEAT { k.part(c, [0.0, 0.145, 0.0], |k| { k.cube([0.0, 0.0, 0.0], [0.58, 0.035, 0.06], S::IRON); }); }
    k.cube([0.0, 0.10, 0.5], [0.30, 0.10, 0.5], S::EMBER);
    k.socket("out.1", [0.0, 0.17, 2.6], [0.0, 0.0, 1.0]);
}
/// All day. `c` is a clock that stands when the machine does.
pub fn belt_runs(rig: &Rig, p: &mut Pose, c: f32) {
    for (i, b) in CLEAT.into_iter().enumerate() { p.slide(rig.bone(b), Vec3::Z * (-0.18 + (c * BELT + i as f32 * 0.45).rem_euclid(2.70))); }
}

