//! How a head gets into a station and out of it again: a round table with three places. One comes, one is worked on, one goes; a third of a turn between them.
//! The chain sets a cup down at the back on the left (+x), the head comes round to the front with its cup, and goes back to the chain on the other side.
//!
//! The cup belongs to the station while the head is here (parts called `robin.*`); the one on the chain is not drawn meanwhile.

use super::*;
use crate::kit::{F, Id, P3};
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease};
use crate::stuff as S;
use glam::Quat;

/// How far from its middle the places are.
pub const R: f32 = 0.50;
/// How high a neck ends over the table's own height.
pub const NECK: f32 = super::cup::NECK + 0.04;

/// Put one into a station, its middle at the height of the table there. Its front place looks to -z and is called `robin.place`: that is where the neck of
/// whoever is worked on ends. Call it last: the cup's lamp comes after all the others.
pub fn build(k: &mut Bench, s: &Spec, at: P3) {
    k.stand([at[0], 0.0, at[2]], [0.52, 0.10, 0.52], S::PLATE_DARK);
    k.lathe([at[0], 0.08, at[2]], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.09, 0.12], [0.075, at[1] * 0.5], [0.11, at[1] - 0.18], [0.15, at[1] - 0.12]], 9, if s.house == 1 { S::BLACK_IRON } else { S::GULLET });
    let table = k.part("robin", at, |k| {
        k.lathe([0.0, -0.05, 0.0], [0.0, 1.0, 0.0], &[[0.0, 0.0], [0.62, 0.0], [0.66, 0.02], [0.66, 0.045], [0.0, 0.06]], 18, S::PLATE_DARK).clad(F::Top, S::TREAD);
        k.gear([0.0, -0.085, 0.0], [0.0, 1.0, 0.0], 0.50, 26, 0.045, 0.05, S::IRON);
        for i in 0..3 {
            let a = (i as f32 * 120.0f32).to_radians();
            k.lathe([a.sin() * R, 0.005, -a.cos() * R], [0.0, 1.0, 0.0], &[[0.15, 0.0], [0.15, 0.03], [0.12, 0.035]], 10, S::BRASS);
        }
        k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.11, 0.0], [0.09, 0.08], [0.045, 0.14], [0.0, 0.16]], 8, S::BRASS);
    });
    k.on(table, |k| {
        let cup = k.bone("robin.cup", [0.0, 0.04, -R]);
        k.on(cup, |k| super::cup::cup(k, s, "robin."));
    });
    let place = |deg: f32| { let a = deg.to_radians(); [at[0] + a.sin() * R, at[1] + 0.04, at[2] - a.cos() * R] };
    k.socket("in", place(120.0), [0.0, 0.0, 1.0]);
    k.socket("out.0", place(-120.0), [0.0, 0.0, 1.0]);
    k.socket("robin.place", [at[0], at[1] + NECK, at[2] - R], [0.0, 1.0, 0.0]);
}
/// Call it in the station's habit. With nobody in the station there is no cup.
pub fn habit(rig: &Rig, p: &mut Pose, n: &Now) {
    super::cup::lives(rig, "robin.", p, n);
    if n.t.is_none() { p.grow[rig.bone("robin.cup") as usize] = Vec3::splat(GONE); }
}

#[derive(Clone, Copy, Debug)]
pub struct Robin {
    pub table: Id,
    pub cup: Id,
    pub fingers: [Id; 3],
}
impl Robin {
    pub fn of(rig: &Rig) -> Robin {
        let b = |n: &str| rig.bone(n);
        Robin { table: b("robin"), cup: b("robin.cup"), fingers: [b("robin.f0"), b("robin.f1"), b("robin.f2")] }
    }
    /// A third of a turn, and the head stands in front. The first thing in a score. Says when it stands still. They look out to the gallery there.
    pub fn comes(&self, s: &mut Score, rig: &Rig, j: &Job) -> f32 {
        s.set(self.table, Dof::RY, -120.0);
        s.perch(0, 0.0, 0.0, rig.at("robin.neck"), Quat::IDENTITY, Ease::Line);
        s.fight(0, 0.0, 0.1, j.fight);
        let t0 = s.dice.range(0.0, 0.5);
        self.turns(s, t0, 0.0)
    }
    /// On to the back again, and away on the chain. The last thing in a score.
    pub fn goes(&self, s: &mut Score, t: f32) -> f32 {
        let t = self.turns(s, t, 120.0);
        s.deed(t, Deed::Pass(0));
        s.end(t + 0.05);
        t + 0.05
    }
    fn turns(&self, s: &mut Score, t: f32, to: f32) -> f32 {
        let secs = s.dice.range(0.9, 1.7);
        let e = *s.dice.pick(&[Ease::Snap, Ease::Oil, Ease::Notch(3), Ease::Hit]);
        let t1 = s.go(self.table, Dof::RY, t, secs, to, e);
        s.hum(t, secs, "arm.on.mill.belt", Spot::On(self.table, Vec3::ZERO), 0.3, 1.3);
        s.sound(t1, "arm.mill.latch", Spot::On(self.table, Vec3::ZERO), 0.5, 1.1);
        t1 + 0.1
    }
    /// The three fingers of the cup let go of the head (somebody else has it now), or take hold again.
    pub fn opens(&self, s: &mut Score, t: f32, open: bool) -> f32 {
        let mut order = [0usize, 1, 2];
        s.dice.shuffle(&mut order);
        for (i, f) in order.into_iter().enumerate() { s.go(self.fingers[f], Dof::RX, t + i as f32 * 0.09, 0.22, if open { 34.0 } else { 0.0 }, Ease::Snap); }
        s.sound(t, if open { "arm.mill.unlatch" } else { "arm.mill.latch" }, Spot::On(self.cup, Vec3::Y * 0.2), 0.5, 1.2);
        t + 0.45
    }
}

