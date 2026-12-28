//! What a way is made of (`track.rs`): the rail that frames hang from, chutes that parts slide down, the guides of a chain of cups, pipes. They go wherever the
//! house wants them to, so they are not in the table of makes: a way, and out comes something that can be drawn like any machine. Their origin is the
//! house's own.

use crate::kit::{Bench, F};
use crate::rig::Rig;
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
    /// steam, oil, whatever a house needs: so thick, in centimetres
    Pipe(u8),
    /// a hose as thick as a man, in ribs
    Gullet(u8),
}

/// The directions at a place of it: x to the right of whoever goes along, y up as far as it goes, -z ahead.
fn frame(t: &Track, s: f32) -> Affine3A {
    let (p, d) = t.at(s);
    let r = d.cross(Vec3::Y).normalize_or(Vec3::X);
    Affine3A::from_mat3_translation(Mat3::from_cols(r, r.cross(d), -d), p)
}
/// So many pieces, each so long, that come out even.
fn pieces(t: &Track, l: f32) -> (usize, f32) {
    let n = (t.long() / l).round().max(1.0) as usize;
    (n, t.long() / n as f32)
}

/// Make one. `house`: 0 the municipal one, 1 the black one.
pub fn build(t: &Track, w: Way, house: u8) -> Rig {
    let mut k = Bench::new(t.long().to_bits() as u64 ^ 0x11E);
    let bone = if house == 1 { S::BLACK_IRON } else { S::BONE };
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
                k.tube([0.0, 0.58, 0.0], [0.0, 0.95, 0.0], 0.030, 6, S::STEEL);
                k.bolt([0.08, 0.155, 0.04], [0.0, 1.0, 0.0], 0.022, S::STEEL);
                k.bolt([-0.08, 0.155, -0.04], [0.0, 1.0, 0.0], 0.022, S::STEEL);
            });
            let (m, q) = pieces(t, 3.2);
            for i in 0..m { let f = frame(t, (i as f32 + 0.5) * q); let p = Vec3::from(f.translation); let z = f.transform_vector3(Vec3::Z); let z = Vec3::new(z.x, 0.0, z.z).normalize_or(Vec3::Z); k.put(&yoke, Affine3A::from_mat3_translation(Mat3::from_cols(Vec3::Y.cross(z), Vec3::Y, z), p)); }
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
            for i in 0..n { k.put(&one[(i % 2 == 0) as usize], frame(t, (i as f32 + 0.5) * l)); }
        }
        Way::Cups => {
            let (n, l) = pieces(t, 0.6);
            let one = [0u8, 1].map(|i| k.cast(|k| {
                let e = l * 1.04;
                for x in [-1.0f32, 1.0] { k.cube([x * 0.13, -0.02, 0.0], [0.035, 0.08, e], S::IRON); k.tube([x * 0.07, -0.03, e * 0.5], [x * 0.07, -0.03, -e * 0.5], 0.017, 5, S::STEEL); }
                if i == 1 { k.gut(&[(Vec3::new(-0.16, -0.04, 0.0), 0.022), (Vec3::new(0.0, -0.13, 0.0), 0.034), (Vec3::new(0.16, -0.04, 0.0), 0.022)], 6, bone); }
            }));
            for i in 0..n { k.put(&one[i % 2], frame(t, (i as f32 + 0.5) * l)); }
        }
        Way::Pipe(cm) | Way::Gullet(cm) => {
            let r = cm as f32 * 0.005;
            let ribbed = matches!(w, Way::Gullet(_));
            let sides = if r > 0.25 { 12 } else { 8 };
            let (n, l) = pieces(t, if ribbed { r * 0.7 } else { (r * 3.0).max(0.5) });
            // rings of corners along it, a painting to every few metres
            let mut from = 0;
            while from < n {
                let to = (from + if ribbed { 24 } else { 8 }).min(n);
                let line: Vec<(Vec3, f32)> = (from..=to).map(|i| (t.at(i as f32 * l).0, if ribbed && i % 2 == 1 { r * 0.80 } else { r })).collect();
                k.gut(&line, sides, if ribbed { if house == 1 { S::HOSE } else { S::GULLET } } else if house == 1 { S::PLATE_DARK } else { S::TANK });
                from = to;
            }
            if !ribbed { let (m, q) = pieces(t, 3.0); for i in 0..=m { let s = (i as f32 * q).clamp(0.05, t.long() - 0.05); let (p, d) = t.at(s); k.flange(p.into(), d.into(), r, if r > 0.3 { 10 } else { 6 }, S::IRON); } }
        }
    }
    Rig::of(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rail has as much girder as it is long, and goes where the way goes.
    #[test]
    fn a_rail_goes_where_the_way_goes() {
        let t = Track::new(&[Vec3::ZERO, Vec3::new(9.0, 0.0, 0.0), Vec3::new(9.0, -5.0, 12.0)], 1.5, false);
        for w in [Way::Rail, Way::Chute, Way::Cups, Way::Pipe(60), Way::Gullet(40)] {
            let r = build(&t, w, 0);
            assert!(r.triangles() > 200, "{w:?}");
            for v in &r.verts { assert!(t.near(v.p).1 < 1.3, "{w:?}: {}", v.p); }
        }
    }
}
