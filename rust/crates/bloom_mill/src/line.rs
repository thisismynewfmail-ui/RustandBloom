//! What a way is made of (`track.rs`): the rail that frames hang from, chutes that parts slide down, belts, the guides of a chain of cups, the ropes of a hoist, a washing line, pipes. They go wherever the
//! house wants them to, so they are not in the table of makes: a way, and out comes something that can be drawn like any machine. Their origin is the
//! house's own.
//!
//! What a way hangs on or stands on is said with it ([`Hold`]): so far along it, that place of the building. [`runs`] moves whatever moves in it by itself.

use crate::kit::{Bench, F};
use crate::rig::{Pose, Rig};
use crate::station::Spec;
use crate::stuff as S;
use crate::track::Track;
use glam::{Affine3A, Mat3, Vec3};

/// What sort of way it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    /// frames hang from it on trolleys: a girder with a chain in it
    Rail,
    /// parts slide down it
    Chute,
    /// cups ride on it: two guides and what drives them
    Cups,
    /// slats between two cheeks like jaws; things lie on it
    Belt,
    /// two rails and a rope: a tray goes along it, up and down through the floors
    Lift,
    /// a wire: baskets run on it
    Wire,
    /// a rope with pegs on it, over black wheels: what has been washed hangs from it by the wrist
    Pegs,
    /// steam, oil, whatever a house needs: so thick, in centimetres
    Pipe(u8),
    /// a slot in the floor with a chain in it: round plates run there
    Slot,
}
impl From<crate::flow::Kind> for Way {
    fn from(k: crate::flow::Kind) -> Way {
        use crate::flow::Kind as K;
        match k { K::Rail => Way::Rail, K::Belt => Way::Belt, K::Cups => Way::Cups, K::Chute => Way::Chute, K::Lift => Way::Lift, K::Wire => Way::Wire, K::Line => Way::Pegs, K::Plate => Way::Slot, K::Drop => Way::Rail, K::Pipe => Way::Pipe(16) }
    }
}
/// Where a way is held: so many metres along it, and by what place of the building; and by way of which other, if it does not go straight there (else that is the same as one of the two).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    pub s: f32,
    pub at: Vec3,
    pub bend: Vec3,
}

/// How far apart the slats of a belt are, the links of a chain, the pegs of a line: whatever has moved by so much looks as it did.
pub const PITCH: f32 = 0.25;
/// How high over the line of its course the bed of a belt is, that things lie on.
pub const BED: f32 = 0.03;

/// The directions at a place of it: x to the right of whoever goes along, y up as far as it goes, -z ahead.
fn frame(t: &Track, s: f32) -> Affine3A {
    let (p, d) = t.at(s);
    // (upright it has no right of its own: it keeps the one it came with)
    let r = if d.x.hypot(d.z) > 0.12 { d.cross(Vec3::Y).normalize_or(Vec3::X) } else { aside(t, s) };
    Affine3A::from_mat3_translation(Mat3::from_cols(r, r.cross(d), -d), p)
}
/// For whatever goes straight up or down: the right hand it had before that, or will have after.
fn aside(t: &Track, s: f32) -> Vec3 {
    let mut q = 0.25;
    while q < t.long() {
        for s in [s - q, s + q] {
            if s < 0.0 || s > t.long() { continue; }
            let d = t.at(s).1;
            if d.x.hypot(d.z) > 0.3 { return d.cross(Vec3::Y).normalize_or(Vec3::X); }
        }
        q += 0.5;
    }
    Vec3::X
}
/// So many pieces, each so long, that come out even.
fn pieces(t: &Track, l: f32) -> (usize, f32) {
    let n = (t.long() / l).round().max(1.0) as usize;
    (n, t.long() / n as f32)
}

/// Make one. `house`: 0 the municipal one, 1 the black one.
pub fn build(t: &Track, w: Way, house: u8) -> Rig {
    build_on(t, w, house, &[])
}
/// Make one that is held here and there.
pub fn build_on(t: &Track, w: Way, house: u8, holds: &[Hold]) -> Rig {
    let mut k = Bench::new(t.long().to_bits() as u64 ^ 0x11E);
    let bone = if house == 1 { S::BLACK_IRON } else { S::BONE };
    let spec = Spec { house, ..Default::default() };
    match w {
        Way::Rail => {
            let (n, l) = pieces(t, 0.8);
            let two = [0u8, 1, 2].map(|i| k.cast(|k| {
                let e = l * 1.03;
                k.cube([0.0, 0.09, 0.0], [0.17, 0.035, e], S::IRON);
                k.cube([0.0, 0.0, 0.0], [0.035, 0.15, e], S::PLATE_DARK);
                k.cube([0.0, -0.075, 0.0], [0.17, 0.035, e], if i == 1 { S::STEEL } else { S::IRON });
                k.tube([0.115, 0.045, e * 0.5], [0.115, 0.045, -e * 0.5], 0.018, 5, S::HOSE);
                if i == 2 { k.cube([-0.10, 0.02, 0.0], [0.04, 0.10, 0.16], S::HAZARD); }
            }));
            for i in 0..n { k.put(&two[if i % 9 == 4 { 2 } else { i % 2 }], frame(t, (i as f32 + 0.5) * l)); }
            // what it hangs on: a yoke like a wishbone every so often
            let yoke = k.cast(|k| {
                k.cube([0.0, 0.13, 0.0], [0.24, 0.05, 0.14], S::IRON);
                for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(x * 0.10, 0.13, 0.0), 0.034), (Vec3::new(x * 0.17, 0.30, 0.0), 0.026), (Vec3::new(x * 0.09, 0.52, 0.0), 0.030), (Vec3::new(0.0, 0.62, 0.0), 0.034)], 6, bone); }
                k.bolt([0.08, 0.155, 0.04], [0.0, 1.0, 0.0], 0.022, S::STEEL);
                k.bolt([-0.08, 0.155, -0.04], [0.0, 1.0, 0.0], 0.022, S::STEEL);
            });
            let list: Vec<Hold> = if holds.is_empty() { let (m, q) = pieces(t, 3.2); (0..m).map(|i| { let s = (i as f32 + 0.5) * q; let at = t.at(s).0 + Vec3::Y * 0.95; Hold { s, at, bend: at } }).collect() } else { holds.to_vec() };
            for h in &list {
                let f = frame(t, h.s);
                let p = Vec3::from(f.translation);
                let z = f.transform_vector3(Vec3::Z);
                let z = Vec3::new(z.x, 0.0, z.z).normalize_or(Vec3::Z);
                k.put(&yoke, Affine3A::from_mat3_translation(Mat3::from_cols(Vec3::Y.cross(z), Vec3::Y, z), p));
                hung(&mut k, p + Vec3::Y * 0.58, h, bone);
            }
        }
        Way::Chute => {
            let (n, l) = pieces(t, 0.7);
            let one = [0u8, 1].map(|i| k.cast(|k| {
                let e = l * 1.05;
                // a trough: three plates, bright where things slide
                k.cube([0.0, -0.02, 0.0], [0.62, 0.04, e], S::STEEL.lit(0.85)).clad(F::Under, S::PLATE_DARK);
                for x in [-1.0f32, 1.0] { k.cube_r([x * 0.40, 0.17, 0.0], [0.04, 0.42, e], [0.0, 0.0, x * -24.0], S::PLATE_RUST).clad(if x > 0.0 { F::L } else { F::R }, S::STEEL.lit(0.7)); }
                if i == 1 { for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(0.0, -0.13, 0.0), 0.05), (Vec3::new(x * 0.36, -0.08, 0.0), 0.045), (Vec3::new(x * 0.53, 0.16, 0.0), 0.036), (Vec3::new(x * 0.60, 0.42, 0.0), 0.014)], 6, bone); } }
            }));
            // where it falls it is shut in, or they would miss it: a throat of rings
            let ring = k.cast(|k| { k.vessel([0.0, 0.08, 0.0], &[[0.42, -l * 0.52], [0.46, -l * 0.3], [0.40, 0.0], [0.46, l * 0.3], [0.42, l * 0.52]], 0.05, 10, if house == 1 { S::BLACK_IRON } else { S::GULLET }, S::PLATE_DARK); });
            for i in 0..n {
                let s = (i as f32 + 0.5) * l;
                let f = frame(t, s);
                let fall = t.at(s).1.y < -0.86;
                // (the rings are made upright; a trough lies)
                if fall { k.put(&ring, f * Affine3A::from_rotation_x(-std::f32::consts::FRAC_PI_2)); } else { k.put(&one[(i % 2 == 0) as usize], f); }
            }
            for h in holds { struts(&mut k, t, h, 0.34, bone); }
        }
        Way::Belt => {
            let (n, l) = pieces(t, 0.9);
            let w = 0.42;
            let body = [0u8, 1].map(|i| k.cast(|k| {
                let e = l * 1.04;
                for x in [-1.0f32, 1.0] {
                    k.cube([x * (w + 0.05), -0.03, 0.0], [0.05, 0.20, e], S::PLATE_DARK).band(F::Sides, 0.0, 0.03, S::STEEL);
                    // a rib that stands up beside the bed, so that nobody rolls off
                    if i == 1 { k.gut(&[(Vec3::new(x * (w + 0.06), 0.02, 0.0), 0.030), (Vec3::new(x * (w + 0.13), 0.17, 0.0), 0.023), (Vec3::new(x * (w + 0.08), 0.32, 0.0), 0.009)], 5, bone); }
                }
                k.cube([0.0, -0.075, 0.0], [w * 2.0, 0.03, e], S::BLACK_IRON);
                if i == 1 { k.gut(&[(Vec3::new(-w - 0.04, -0.14, 0.0), 0.028), (Vec3::new(0.0, -0.24, 0.0), 0.034), (Vec3::new(w + 0.04, -0.14, 0.0), 0.028)], 6, bone); k.roller([-w, -0.13, 0.1], [w, -0.13, 0.1], 0.045, S::STEEL); }
            }));
            let slat = k.cast(|k| {
                k.cube([0.0, 0.0, 0.0], [w * 2.0 - 0.02, 0.026, PITCH - 0.020], S::BELT);
                k.cube([0.0, 0.020, -PITCH * 0.30], [w * 2.0 - 0.14, 0.020, 0.028], S::STEEL.into(crate::paint::DARK_RUST, 0.35, 5.0));
            });
            // (where it is steep, every other slat has fingers)
            let claw = k.cast(|k| for j in 0..5 {
                let x = (j as f32 - 2.0) * 0.17;
                k.gut(&[(Vec3::new(x, 0.01, 0.0), 0.022), (Vec3::new(x, 0.12, 0.03), 0.019), (Vec3::new(x, 0.22, -0.02), 0.013), (Vec3::new(x, 0.27, -0.09), 0.006)], 5, bone);
            });
            for i in 0..n {
                let f = frame(t, (i as f32 + 0.5) * l);
                let steep = t.at((i as f32 + 0.5) * l).1.y.abs() > 0.55;
                k.put(&body[(i % 2 == 1) as usize], f);
                // (every piece slides its slats a slat's breadth, and there they are again)
                let q = (l / PITCH).round().max(1.0) as i32;
                let b = k.bone(&format!("lane.{i}"), [0.0; 3]);
                k.bones[b as usize].rest = f;
                k.on(b, |k| for j in 0..q { let at = [0.0, BED - 0.015, (j as f32 - (q - 1) as f32 * 0.5) * l / q as f32]; k.put_at(&slat, at, [0.0; 3]); if steep { k.put_at(&claw, at, [0.0; 3]); } });
            }
            // a drum at either end, and what turns it at the nearer
            for (s, e) in [(0.0, 1.0f32), (t.long(), -1.0)] {
                let f = frame(t, s);
                k.within(f, |k| {
                    k.roller([-w, -0.09, 0.02 * e], [w, -0.09, 0.02 * e], 0.115, S::IRON);
                    for x in [-1.0f32, 1.0] { k.lathe([x * (w + 0.02), -0.09, 0.0], [x, 0.0, 0.0], &[[0.10, 0.0], [0.12, 0.03], [0.06, 0.07]], 8, S::IRON); }
                    if e > 0.0 { k.cube([w + 0.26, -0.14, 0.0], [0.30, 0.26, 0.34], S::PLATE_RUST); }
                });
            }
            for h in holds { struts(&mut k, t, h, w + 0.05, bone); }
        }
        Way::Cups | Way::Lift => {
            let heavy = w == Way::Lift;
            let (n, l) = pieces(t, 0.6);
            let x0 = if heavy { 0.36 } else { 0.13 };
            let one = [0u8, 1].map(|i| k.cast(|k| {
                let e = l * 1.04;
                for x in [-1.0f32, 1.0] { k.cube([x * x0, -0.02, 0.0], [if heavy { 0.05 } else { 0.035 }, 0.08, e], S::IRON); k.tube([x * (x0 - 0.06), -0.03, e * 0.5], [x * (x0 - 0.06), -0.03, -e * 0.5], 0.017, 5, S::STEEL); }
                if i == 1 { k.gut(&[(Vec3::new(-x0 - 0.03, -0.04, 0.0), 0.022), (Vec3::new(0.0, if heavy { -0.10 } else { -0.13 }, 0.0), 0.034), (Vec3::new(x0 + 0.03, -0.04, 0.0), 0.022)], 6, bone); }
            }));
            for i in 0..n { k.put(&one[i % 2], frame(t, (i as f32 + 0.5) * l)); }
            for h in holds { struts(&mut k, t, h, x0, bone); }
        }
        Way::Wire => {
            for w in t.points().windows(2) { k.tube(w[0].into(), w[1].into(), 0.010, 4, S::STEEL); }
            for (i, p) in t.points().iter().enumerate() {
                let d = t.at(t.near(*p).0).1;
                let r = d.cross(Vec3::Y).normalize_or(Vec3::X);
                k.lathe((*p - r * 0.03).into(), r.into(), &[[0.03, 0.0], [0.10, 0.0], [0.07, 0.03], [0.10, 0.06], [0.03, 0.06]], 10, if i % 2 == 0 { S::BRASS } else { S::IRON });
            }
            for h in holds { hung(&mut k, t.at(h.s).0, h, S::STEEL); }
        }
        Way::Pegs => {
            for w in t.points().windows(2) { for x in [-0.05f32, 0.05] { let r = (w[1] - w[0]).cross(Vec3::Y).normalize_or(Vec3::X) * x; k.tube((w[0] + r).into(), (w[1] + r).into(), 0.013, 4, S::ROD); } }
            // a black wheel wherever it turns a corner
            let p = t.points();
            for i in 1..p.len().max(2) - 1 {
                let (a, b) = ((p[i] - p[i - 1]).normalize_or_zero(), (p[i + 1] - p[i]).normalize_or_zero());
                if a.dot(b) > 0.97 || i > 1 && (p[i] - p[i - 1]).length() < 0.2 { continue; }
                let r = a.cross(b).normalize_or(Vec3::X);
                let c = p[i] + (b - a).normalize_or_zero() * 0.24;
                k.lathe((c - r * 0.06).into(), r.into(), &[[0.05, 0.0], [0.26, 0.0], [0.21, 0.04], [0.21, 0.08], [0.26, 0.12], [0.05, 0.12]], 12, S::BLACK_IRON);
            }
            for h in holds { hung(&mut k, t.at(h.s).0, h, bone); }
        }
        Way::Slot => {
            let (n, l) = pieces(t, 0.8);
            let one = k.cast(|k| { let e = l * 1.02; for x in [-0.215f32, 0.215] { k.cube([x, -0.1225, 0.0], [0.29, 0.035, e], S::PLATE_DARK).clad(F::Top, S::TREAD); k.cube([x * 0.36, -0.110, 0.0], [0.030, 0.030, e], S::STEEL); } });
            for i in 0..n { k.put(&one, frame(t, (i as f32 + 0.5) * l)); }
        }
        Way::Pipe(cm) => {
            let r = cm as f32 * 0.005;
            let sides = if r > 0.25 { 12 } else { 8 };
            let (n, l) = pieces(t, (r * 3.0).max(0.5));
            // rings of corners along it, a painting to every few metres
            let mut from = 0;
            while from < n {
                let to = (from + 8).min(n);
                let line: Vec<(Vec3, f32)> = (from..=to).map(|i| (t.at(i as f32 * l).0, r)).collect();
                k.gut(&line, sides, if house == 1 { S::PLATE_DARK } else { S::TANK });
                from = to;
            }
            let (m, q) = pieces(t, 3.0);
            for i in 0..=m { let s = (i as f32 * q).clamp(0.05, t.long() - 0.05); let (p, d) = t.at(s); k.flange(p.into(), d.into(), r, if r > 0.3 { 10 } else { 6 }, S::IRON); }
            for h in holds { struts(&mut k, t, h, r, bone); }
        }
    }
    let _ = spec;
    Rig::of(k)
}
/// From above: a rod, with a shackle at either end; and if it has to go round somebody, a rib first, that carries the rod.
fn hung(k: &mut Bench, a: Vec3, h: &Hold, bone: crate::paint::Stuff) {
    let flat = |v: Vec3| v.x.hypot(v.z);
    let a = if h.bend.distance(h.at) > 0.1 && flat(h.bend - a) > 0.3 {
        // out like a rib, thick where it grips
        let e = h.bend;
        let m = a.lerp(e, 0.5) + Vec3::Y * 0.10;
        k.gut(&[(a - Vec3::Y * 0.02, 0.040), (a.lerp(m, 0.6) + Vec3::Y * 0.05, 0.050), (m + Vec3::Y * 0.04, 0.044), (m.lerp(e, 0.7), 0.036), (e + Vec3::Y * 0.10 * (h.at.y - e.y).signum(), 0.030)], 6, bone);
        e
    } else { a };
    let b = h.at;
    let long = a.distance(b);
    if long < 0.12 { return; }
    let d = (b - a) / long;
    k.tube(a.into(), b.into(), 0.022, 5, S::STEEL);
    k.lathe(a.into(), d.into(), &[[0.045, -0.02], [0.05, 0.05], [0.02, 0.09]], 7, bone);
    k.lathe(b.into(), (-d).into(), &[[0.075, 0.0], [0.07, 0.035], [0.03, 0.08]], 7, S::IRON);
}
/// From below, or from a wall beside it: two legs like shins, a brace between them; from above, two rods.
fn struts(k: &mut Bench, t: &Track, h: &Hold, half: f32, bone: crate::paint::Stuff) {
    let f = frame(t, h.s);
    let (p, r) = (Vec3::from(f.translation), Vec3::from(f.matrix3.x_axis));
    let d = h.at - p;
    let far = d.x.hypot(d.z);
    if d.y.abs() > 0.35 && far > 0.9 {
        // (to one side first)
        k.beam((p - Vec3::Y * 0.10).into(), (h.bend - Vec3::Y * 0.06).into(), 0.08, 0.10, S::IRON);
        k.gut(&[(h.bend, 0.05), (h.bend.lerp(h.at, 0.12), 0.035), (h.bend.lerp(h.at, 0.88), 0.035), (h.at, 0.07)], 6, bone);
    } else if d.y < -0.35 {
        for x in [-1.0f32, 1.0] {
            let (a, b) = (p + r * x * half - Vec3::Y * 0.12, h.at + r * x * (half + 0.10));
            let l = a.y - b.y;
            k.gut(&[(b + Vec3::Y * 0.02, 0.075), (b + Vec3::Y * 0.16, 0.042), (b.lerp(a, 0.5), 0.036), (a - Vec3::Y * 0.1f32.min(l * 0.2), 0.060), (a, 0.05)], 6, bone);
            k.cube([b.x, b.y + 0.02, b.z], [0.20, 0.04, 0.20], S::IRON);
        }
        if d.y < -1.2 { let y = h.at.y + (p.y - h.at.y) * 0.35; k.tube((Vec3::new(h.at.x, y, h.at.z) - r * half).into(), (Vec3::new(h.at.x, y + 0.3, h.at.z) + r * half).into(), 0.022, 5, S::IRON); }
    } else if d.y > 0.35 {
        for x in [-1.0f32, 1.0] { let (a, b) = (p + r * x * half, h.at + r * x * half * 0.9); hung(k, a, &Hold { s: h.s, at: b, bend: b }, bone); }
    } else if d.length() > 0.1 {
        // a bracket out of the wall
        let e = d.normalize();
        k.beam((p - Vec3::Y * 0.08).into(), (h.at - Vec3::Y * 0.02).into(), 0.09, 0.10, S::IRON);
        k.gut(&[(p - Vec3::Y * 0.10, 0.03), (p + e * (d.length() * 0.6) - Vec3::Y * 0.22, 0.034), (h.at - Vec3::Y * 0.42, 0.05)], 6, bone);
    }
}

/// What moves in it by itself: the slats of a belt, that have gone so many metres.
pub fn runs(rig: &Rig, p: &mut Pose, run: f32) {
    let by = run.rem_euclid(PITCH);
    let mut i = 0;
    while let Some(b) = rig.has(&format!("lane.{i}")) {
        p.slide(b, Vec3::new(0.0, 0.0, -by));
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rail has as much girder as it is long, and goes where the way goes.
    #[test]
    fn a_rail_goes_where_the_way_goes() {
        let t = Track::new(&[Vec3::ZERO, Vec3::new(9.0, 0.0, 0.0), Vec3::new(9.0, -5.0, 12.0), Vec3::new(9.0, -11.0, 12.0)], 1.5, false);
        for w in [Way::Rail, Way::Chute, Way::Cups, Way::Belt, Way::Lift, Way::Wire, Way::Pegs, Way::Pipe(60), Way::Slot] {
            let r = build(&t, w, 0);
            assert!(r.triangles() > 60, "{w:?}");
            let f = r.solve(&r.still(), &[]);
            for v in &r.verts { let p = f.bones[v.bone as usize].transform_point3(v.p); assert!(t.near(p).1 < 1.3, "{w:?}: {p}"); }
        }
    }
    /// Whatever holds it reaches from the one to the other.
    #[test]
    fn what_holds_it_reaches() {
        let t = Track::new(&[Vec3::ZERO, Vec3::new(9.0, 0.0, 0.0)], 0.5, false);
        for w in [Way::Rail, Way::Belt, Way::Chute, Way::Cups] {
            for at in [Vec3::new(4.0, 2.5, 0.0), Vec3::new(4.0, -2.0, 0.0)] {
                if w == Way::Rail && at.y < 0.0 { continue; }
                let r = build_on(&t, w, 0, &[Hold { s: 4.0, at, bend: at }]);
                let f = r.solve(&r.still(), &[]);
                let near = r.verts.iter().map(|v| f.bones[v.bone as usize].transform_point3(v.p)).map(|p| (p.y - at.y).abs() + (p.x - at.x).abs()).fold(9.0, f32::min);
                assert!(near < 0.35, "{w:?} at {at}: {near}");
            }
        }
    }
    /// A belt that has gone as far as its slats are apart looks as it did.
    #[test]
    fn a_belt_goes_on_and_on() {
        let t = Track::new(&[Vec3::ZERO, Vec3::new(6.0, 0.0, 0.0), Vec3::new(6.0, 1.0, 4.0)], 0.7, false);
        let r = build(&t, Way::Belt, 1);
        let at = |run: f32| { let mut p = r.still(); runs(&r, &mut p, run); r.solve(&p, &[]).bones[r.bone("lane.2") as usize].translation };
        assert!(at(0.1).distance(at(0.1 + PITCH * 8.0)) < 1e-3 && at(0.1).distance(at(0.2)) > 0.05);
    }
}
