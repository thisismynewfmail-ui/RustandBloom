//! What somebody goes through in one of the machines, from one moment to the next: where they are in it, how it holds them, and how much of it has closed about them. The simulation asks here where they are, and the
//! machine itself is drawn by the same numbers ([`Moment`]), so that whatever has hold of somebody is where they are.
//!
//! In the machine's own room: metres, the middle of its foot at nought, and it looks towards -z. Those that stand in the bays take people off the rail that goes by 8.6 m before them, and as high as a house
//! ([`RAIL`]); when they are done with them they lay them on a cradle at their side ([`CRADLE`]), and from there something carries them off. `t` goes from 0 to 1. Whatever is to be undone goes the same way back,
//! from 1 to 0: there is no machine in a nest that only knows one direction.

use super::forms::Works;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Where the soles are of whoever hangs on the rail before one of the machines in the bays, and how it is for the two under the stair.
pub const RAIL: Vec3 = Vec3::new(0.0, 5.35, -8.6);
pub const RAIL_NEAR: Vec3 = Vec3::new(0.0, 5.35, 2.4);
/// Where whoever is done lies: the middle of them, and they lie with their head away from the machine.
pub const CRADLE: Vec3 = Vec3::new(-3.2, 0.0, -4.2);
/// And where one stands who works it.
pub const HAND: Vec3 = Vec3::new(3.4, 0.0, -4.2);
/// How high above the floor somebody lies on a cradle, or on whatever fetches them.
pub const LIES: f32 = 0.98;

/// How somebody is held at a moment. (`arms` and `ahead` in degrees, as in `bloom_core::anim::fasten`.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub arms: f32,
    pub ahead: f32,
    pub reach: f32,
    pub feet: f32,
    pub lean: f32,
    pub fold: f32,
    pub sits: f32,
    /// how much of what they try comes to anything
    pub fight: f32,
}
impl Pose {
    pub const HANGS: Pose = Pose { arms: 24.0, ahead: 8.0, reach: 0.97, feet: 0.30, lean: 0.0, fold: 0.0, sits: 0.0, fight: 0.8 };
    pub const LIES: Pose = Pose { arms: 14.0, ahead: 6.0, reach: 0.96, feet: 0.2, lean: 0.0, fold: 0.0, sits: 0.0, fight: 0.5 };
    pub fn to(self, o: Pose, k: f32) -> Pose {
        let m = |a: f32, b: f32| a + (b - a) * k;
        Pose { arms: m(self.arms, o.arms), ahead: m(self.ahead, o.ahead), reach: m(self.reach, o.reach), feet: m(self.feet, o.feet), lean: m(self.lean, o.lean), fold: m(self.fold, o.fold), sits: m(self.sits, o.sits), fight: m(self.fight, o.fight) }
    }
}

/// A moment in a machine.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// their soles, if they stood up straight; y is up along them, and they look along -z
    pub at: Affine3A,
    pub pose: Pose,
    /// how much of what they are being made into has closed about them
    pub shut: f32,
    /// the hoist: how far it has come from the rail to over the machine, how far its hook is down, and whether it has them
    pub hoist: (f32, f32, bool),
    /// how high over the floor their soles are where the work is done
    pub low: f32,
    /// how far the work itself has got, 0 .. 1; nought while they are only being brought, and one when they are carried off
    pub work: f32,
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// How far `t` has got between two moments, softly.
pub fn span(t: f32, a: f32, b: f32) -> f32 {
    ease((t - a) / (b - a))
}
fn stand(p: Vec3) -> Affine3A {
    Affine3A::from_translation(p)
}
/// On their back, their middle at `p`, their head towards `yaw`.
pub fn lying(p: Vec3, yaw: f32) -> Affine3A {
    // (y goes along them, and -z upwards)
    Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw + PI), p) * Affine3A::from_quat(Quat::from_rotation_x(FRAC_PI_2)) * Affine3A::from_translation(Vec3::new(0.0, -0.92, 0.0))
}
fn mix(a: Affine3A, b: Affine3A, k: f32) -> Affine3A {
    // about their middle, and not about their soles
    let mid = Vec3::new(0.0, 0.92, 0.0);
    let (_, ra, _) = a.to_scale_rotation_translation();
    let (_, rb, _) = b.to_scale_rotation_translation();
    let r = ra.slerp(rb, k);
    let m = a.transform_point3(mid).lerp(b.transform_point3(mid), k);
    Affine3A::from_rotation_translation(r, m - r * mid)
}
pub fn on_the_cradle() -> Affine3A {
    lying(CRADLE + Vec3::Y * LIES, 0.0)
}

/// How long one run takes, seconds, if everything is as warm and as well aired as it should be.
pub fn lasts(w: Works) -> f32 {
    match w {
        Works::Count => 16.0, Works::Table => 24.0, Works::Comb => 30.0, Works::Square => 76.0, Works::Turn => 80.0, Works::Roll => 84.0, Works::Set => 66.0, Works::Glass => 52.0, Works::Crown => 64.0, Works::Tap => 48.0, Works::Fit => 50.0, Works::Thread => 50.0, Works::Helm => 58.0,
        Works::Vat => 44.0, Works::Undo => 72.0, Works::Hang | Works::Let => 13.0,
    }
}
/// Does it take them off the rail, and give them back to it?
pub fn railed(w: Works) -> bool {
    !matches!(w, Works::Count | Works::Table | Works::Comb | Works::Square | Works::Vat)
}
/// Where on the rail it takes them from.
pub fn hook(w: Works) -> Vec3 {
    if matches!(w, Works::Hang | Works::Let) { RAIL_NEAR } else { RAIL }
}
/// From when to when the work itself goes on.
pub const WORK: (f32, f32) = (0.24, 0.86);

/// Where the work is done at them: how high over the floor their soles are.
fn bed(w: Works) -> Vec3 {
    match w {
        Works::Turn => Vec3::new(0.0, 0.72, 0.0),
        Works::Roll => Vec3::new(0.0, 0.50, -0.10),
        Works::Set => Vec3::new(0.0, 0.62, 0.0),
        Works::Glass => Vec3::new(0.0, 1.05, 0.0),
        Works::Crown => Vec3::new(0.0, 0.62, 0.0),
        Works::Tap => Vec3::new(0.0, 0.66, 0.0),
        Works::Fit => Vec3::new(0.0, 0.62, 0.0),
        Works::Thread => Vec3::new(0.0, 0.58, 0.0),
        Works::Helm => Vec3::new(0.0, 0.46, 0.0),
        Works::Undo => Vec3::new(0.0, 0.80, 0.0),
        Works::Square => Vec3::new(0.0, 0.70, 0.0),
        Works::Vat => Vec3::new(0.0, 0.60, 0.0),
        Works::Count => Vec3::new(0.0, 0.34, 0.0),
        Works::Table => Vec3::new(0.0, 0.18, -0.6),
        Works::Comb => Vec3::new(0.0, 0.0, 0.0),
        Works::Hang | Works::Let => Vec3::ZERO,
    }
}

/// What the machine itself does with them, `u` of the way through it.
fn worked(w: Works, u: f32) -> (Affine3A, Pose, f32) {
    let b = bed(w);
    let h = Pose::HANGS;
    match w {
        // folded up, and turned like something on a lathe while it runs over them and sets
        Works::Turn => {
            let f = span(u, 0.04, 0.26);
            let c = b + Vec3::Y * 0.62;
            let turn = Quat::from_rotation_x(TAU * 2.0 * span(u, 0.24, 0.88));
            (Affine3A::from_translation(c) * Affine3A::from_quat(turn) * Affine3A::from_translation(b - c + Vec3::Y * 0.02 * f), h.to(Pose { arms: 10.0, ahead: 40.0, fold: 1.0, fight: 0.4, ..h }, f), span(u, 0.42, 0.86))
        }
        // laid against a leaf that comes up behind them, their arms out along it
        Works::Roll => {
            let f = span(u, 0.05, 0.28);
            (stand(b + Vec3::new(1.1 * ((u * 3.0).clamp(0.0, 1.0) * TAU).sin() * 0.25, 0.0, 0.16 * f)), h.to(Pose { arms: 68.0, ahead: 0.0, reach: 0.90, feet: 0.55, fight: 0.35, ..h }, f), span(u, 0.34, 0.92))
        }
        // rings, one over another
        Works::Set => (stand(b), h.to(Pose { arms: 9.0, ahead: 3.0, reach: 0.98, feet: 0.12, fight: 0.25, ..h }, span(u, 0.0, 0.2)), span(u, 0.12, 0.90)),
        // under a bell, and the light over their head
        Works::Glass => (stand(b), h.to(Pose { arms: 30.0, ahead: -8.0, reach: 0.93, feet: 0.16, lean: 9.0, fight: 0.35, ..h }, span(u, 0.0, 0.25)), span(u, 0.30, 0.74)),
        // sat down, and a crown let down on them
        Works::Crown => { let f = span(u, 0.02, 0.22); (stand(b - Vec3::Y * 0.34 * f), h.to(Pose { arms: 16.0, ahead: 26.0, reach: 0.90, sits: 1.0, feet: 0.2, fight: 0.4, ..h }, f), span(u, 0.36, 0.84)) }
        // leant back, an arm to either side
        Works::Tap => (stand(b), h.to(Pose { arms: 46.0, ahead: 18.0, reach: 0.94, feet: 0.30, lean: -14.0, fight: 0.4, ..h }, span(u, 0.0, 0.25)), span(u, 0.30, 0.80)),
        // something with ribs about their chest, and something over their mouth
        Works::Fit => (stand(b), h.to(Pose { arms: 20.0, ahead: 12.0, feet: 0.25, lean: -4.0, fight: 0.45, ..h }, span(u, 0.0, 0.2)), span(u, 0.28, 0.82)),
        // sat down at the wheel, and their hands put on it
        Works::Thread => {
            let f = span(u, 0.02, 0.22);
            let k = span(u, 0.55, 0.70);
            let a = u * TAU * 5.0;
            (stand(b - Vec3::Y * 0.30 * f), h.to(Pose { arms: 44.0 + 13.0 * k * a.sin(), ahead: 66.0 + 12.0 * k * a.cos(), reach: 0.80, sits: 1.0, feet: 0.2, fight: 0.35, ..h }, f), span(u, 0.30, 0.60))
        }
        // held by the shoulders, and it comes down over their head; and then their legs are tried
        Works::Helm => (stand(b), h.to(Pose { arms: 12.0, ahead: 4.0, feet: 0.25, fight: 0.9 - 0.8 * span(u, 0.42, 0.56), ..h }, span(u, 0.0, 0.15)), span(u, 0.26, 0.50)),
        // (it is only ever run backwards: whatever they were in comes off them again, leaf by leaf, and the hoist has them when that is done)
        Works::Undo => (stand(b), h.to(Pose { arms: 30.0, ahead: 34.0, reach: 0.88, feet: 0.2, fold: 0.6, fight: 0.2, ..h }, span(u, 0.05, 0.55)), span(u, 0.20, 0.90)),
        // four walls and a lid
        Works::Square => { let f = span(u, 0.04, 0.28); (stand(b), h.to(Pose { arms: 10.0, ahead: 40.0, fold: 1.0, fight: 0.35, ..h }, f), span(u, 0.34, 0.80)) }
        // let down into it, until it is over their head
        Works::Vat => (stand(b), h.to(Pose { arms: 38.0, ahead: 24.0, reach: 0.86, feet: 0.4, fight: 0.15, ..h }, span(u, 0.1, 0.5)), span(u, 0.30, 0.90)),
        Works::Count => (stand(b), Pose { arms: 12.0, ahead: 4.0, feet: 0.4, fight: 0.6, ..h }, 0.0),
        Works::Table => (stand(b), h.to(Pose { arms: 58.0, ahead: 40.0, reach: 0.92, feet: 0.4, fight: 0.7, ..h }, span(u, 0.0, 0.2) - span(u, 0.85, 1.0)), 0.0),
        Works::Comb | Works::Hang | Works::Let => (stand(b), h, 0.0),
    }
}

/// Where somebody is in a machine when so much of its time has gone by.
pub fn moment(w: Works, t: f32) -> Moment {
    let t = t.clamp(0.0, 1.0);
    let cradle = on_the_cradle();
    let none = (0.0, 0.0, false);
    match w {
        // up from the cradle on to the rail, in two arms; and down again
        Works::Hang | Works::Let => {
            let low = lying(Vec3::new(0.0, LIES, -1.6), 0.0);
            let t = if w == Works::Let { 1.0 - t } else { t };
            let (a, b) = (span(t, 0.08, 0.46), span(t, 0.40, 0.92));
            let mid = stand(Vec3::new(0.0, 1.9, -0.9));
            Moment { at: mix(mix(low, mid, a), stand(RAIL_NEAR), b), pose: Pose::LIES.to(Pose::HANGS, a), shut: 0.0, hoist: (b, a, t > 0.06), low: bed(w).y, work: t }
        }
        // on to the plate, looked at, and off again: they do the walking
        Works::Count => {
            let (a, b) = (span(t, 0.0, 0.16), span(t, 0.84, 1.0));
            let p = Vec3::new(0.0, 0.0, -2.6).lerp(bed(w), a).lerp(Vec3::new(0.0, 0.0, -2.6), b);
            Moment { at: stand(p), pose: worked(w, t).1, shut: 0.0, hoist: none, low: bed(w).y, work: ((t - 0.16) / 0.68).clamp(0.0, 1.0) }
        }
        Works::Table => {
            let a = span(t, 0.0, 0.14);
            let (at, pose, _) = worked(w, ((t - 0.14) / 0.68).clamp(0.0, 1.0));
            let b = span(t, 0.82, 1.0);
            let at = mix(mix(stand(Vec3::new(0.0, 0.0, -2.8)), at, a), cradle, b);
            Moment { at, pose: pose.to(Pose::LIES, b), shut: 0.0, hoist: none, low: bed(w).y, work: ((t - 0.14) / 0.68).clamp(0.0, 1.0) }
        }
        // off the cradle into a tray, a pane over it, and up to where the crane can take it
        Works::Comb => {
            let (a, b) = (span(t, 0.06, 0.34), span(t, 0.70, 0.96));
            let tray = lying(Vec3::new(0.0, 1.10, 0.0), 0.0);
            let out = lying(Vec3::new(0.0, 1.10, -4.6), 0.0);
            Moment { at: mix(mix(cradle, tray, a), out, b), pose: Pose::LIES, shut: span(t, 0.40, 0.62), hoist: none, low: bed(w).y, work: ((t - 0.34) / 0.36).clamp(0.0, 1.0) }
        }
        _ => {
            let u = ((t - WORK.0) / (WORK.1 - WORK.0)).clamp(0.0, 1.0);
            let (at, pose, shut) = worked(w, u);
            let b = bed(w);
            if t < WORK.0 {
                if railed(w) {
                    // off the rail, along the beam, and down
                    let (along, down) = (span(t, 0.03, 0.16), span(t, 0.14, WORK.0));
                    let p = Vec3::new(0.0, RAIL.y + (b.y - RAIL.y) * down, RAIL.z + (b.z - RAIL.z) * along);
                    return Moment { at: stand(p), pose: Pose::HANGS.to(pose, span(t, 0.2, WORK.0)), shut, hoist: (along, down, true), low: bed(w).y, work: 0.0 };
                }
                // up off the cradle
                let k = span(t, 0.04, WORK.0 - 0.02);
                return Moment { at: mix(cradle, at, k), pose: Pose::LIES.to(pose, k), shut, hoist: none, low: bed(w).y, work: 0.0 };
            }
            // and what is done with is put down at the side: what has been closed up is carried as it is
            let k = span(t, WORK.1 + 0.01, 0.99);
            let mid = Affine3A::from_translation(Vec3::Y * (0.8 * (k * std::f32::consts::PI).sin()));
            let end = laid_down(w, pose);
            Moment { at: mid * mix(at, end, k), pose: if solid(w) || w == Works::Undo { pose } else { pose.to(Pose::LIES, k) }, shut, hoist: (1.0, 0.0, false), low: bed(w).y, work: u }
        }
    }
}
/// Is what comes out of it one piece, that is carried as it stands?
pub fn solid(w: Works) -> bool {
    matches!(w, Works::Turn | Works::Square | Works::Roll | Works::Set | Works::Glass | Works::Crown)
}
/// How it lies on the cradle, and on whatever carries it off.
fn laid_down(w: Works, _: Pose) -> Affine3A {
    let c = CRADLE + Vec3::Y * LIES;
    match w {
        // (the middle of a ball, or of a block, is where the middle of whoever is in it is: a hand's breadth over the wood)
        Works::Turn | Works::Square => stand(c + Vec3::Y * (0.50 - FOLDED)),
        Works::Crown => stand(c - Vec3::Y * 0.52),
        _ => on_the_cradle(),
    }
}
/// How high above where their soles would be the middle is of somebody who is folded up.
pub const FOLDED: f32 = 0.92;

/// How whoever is in a form lies on a bearer: the same as on the cradle, with the bearer's own middle at nought.
pub fn carried(w: Option<Works>) -> (Affine3A, Pose) {
    let m = w.filter(|w| solid(*w)).map(|w| moment(w, 1.0));
    match m {
        Some(m) => (Affine3A::from_translation(Vec3::new(-CRADLE.x, 0.0, -CRADLE.z)) * m.at, m.pose),
        None => (lying(Vec3::Y * LIES, 0.0), Pose::LIES),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody is anywhere all of a sudden, whatever is done to them, and wherever they are, that is over the floor.
    #[test]
    fn nobody_is_moved_by_leaps() {
        for w in Works::ALL {
            let n = (lasts(w) * 20.0) as usize;
            let mid = |t: f32| moment(w, t).at.transform_point3(Vec3::Y * 0.92);
            let mut was = mid(0.0);
            for i in 1..=n {
                let t = i as f32 / n as f32;
                let p = mid(t);
                assert!(p.is_finite() && p.y > 0.4 && p.y < 7.0, "{w:?} at {t}: {p}");
                assert!((p - was).length() * 20.0 < 4.2, "{w:?} at {t}: {} m/s", (p - was).length() * 20.0);
                was = p;
            }
        }
    }
    /// Whoever lies, lies on their back, with their head to the front.
    #[test]
    fn whoever_lies_looks_up() {
        let m = lying(Vec3::new(0.0, 1.0, 0.0), 0.0);
        assert!((m.transform_vector3(Vec3::NEG_Z) - Vec3::Y).length() < 1e-5 && (m.transform_vector3(Vec3::Y) - Vec3::NEG_Z).length() < 1e-5);
    }
    /// They come off the rail where it goes by, and end on the cradle.
    #[test]
    fn they_come_off_the_rail_and_end_on_the_cradle() {
        for w in Works::ALL {
            let (a, b) = (moment(w, 0.0), moment(w, 1.0));
            if railed(w) && w != Works::Hang { assert!((Vec3::from(a.at.translation) - hook(w)).length() < 0.02, "{w:?}"); }
            if w == Works::Hang { assert!((Vec3::from(b.at.translation) - RAIL_NEAR).length() < 0.02); continue }
            if matches!(w, Works::Count | Works::Comb | Works::Let) { continue }
            let mid = b.at.transform_point3(Vec3::Y * 0.92);
            assert!((mid - (CRADLE + Vec3::Y * LIES)).length() < 0.60, "{w:?}: {mid}");
        }
    }
}
