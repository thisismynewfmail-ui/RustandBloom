//! What has grown in the house by itself, as far as it is no wall and no machine: the backbones that carry the floors, ribs under every ceiling, claws over the edge of the shaft, spines that have come through
//! the plaster, cords, and pipe in bandages. It does nothing; it is only there, and there is more of it on every floor one goes down.
//!
//! Where all that is says the house (`bloom_core`, `civ/own/mill/growth.rs`), which knows what goes by where; here is what it looks like. One storey of a house is one thing to draw ([`storey`]), in the
//! house's own room, and it never moves.

use crate::dice::Dice;
use crate::kit::Bench;
use crate::rig::Rig;
use crate::shapes::curve;
use crate::stuff as S;
use glam::{Affine3A, Mat3, Vec3};

/// One of the backbones, as far as it goes through a storey.
#[derive(Clone, Debug)]
pub struct Column {
    /// its middle, where it begins and where it ends
    pub at: [f32; 2],
    pub from: f32,
    pub to: f32,
    /// how far from its middle nobody goes by
    pub room: f32,
    /// into the shaft: its spurs point there
    pub back: Vec3,
    /// which ways it spreads under the floor over it ([`arm`])
    pub arms: Vec<Vec3>,
    /// 0 at the top of the house, 1 at the bottom
    pub deep: f32,
}
/// What a backbone puts out under the floor over it, to hold that up: from where to where, and how thick it is there. `long`: how far, where there is room for all of it.
pub fn arm(at: Vec3, w: Vec3, long: f32) -> Vec<(Vec3, f32)> {
    let r = long;
    soft(&[(0.30, -1.90, 0.15), (0.58, -1.15, 0.14), (0.40 * r, -0.64, 0.12), (0.64 * r, -0.32, 0.10), (0.84 * r, -0.14, 0.07), (r, -0.10, 0.035)].map(|(a, y, q)| (at + w * a + Vec3::Y * y, q)), 2)
}
/// A rib that lies under a ceiling.
#[derive(Clone, Copy, Debug)]
pub struct Rib {
    /// right under the ceiling: over the edge of the shaft, and where it comes to the wall
    pub edge: Vec3,
    pub wall: Vec3,
    /// how far its two ends hang down
    pub claw: f32,
    pub down: f32,
    pub deep: f32,
}
/// A spine on a wall: its foot, how high it goes, which way the wall looks.
#[derive(Clone, Copy, Debug)]
pub struct Spine {
    pub foot: Vec3,
    pub high: f32,
    pub out: Vec3,
    pub deep: f32,
}
/// A great bone that goes through some points, so thick at each: a rib that has come through a roof, the leg on which it stands, a horn.
#[derive(Clone, Debug)]
pub struct Bow {
    pub path: Vec<(Vec3, f32)>,
    /// of iron, whatever the rest of the house is made of
    pub iron: bool,
}
/// A row of great bones along a ridge, spurs up: so wide at its two ends.
#[derive(Clone, Debug)]
pub struct Ridge {
    pub path: Vec<Vec3>,
    pub back: Vec3,
    pub from: f32,
    pub to: f32,
}
/// A hook on a chain: where that is made fast, how long it is, how large the hook.
#[derive(Clone, Copy, Debug)]
pub struct Hook {
    pub at: Vec3,
    pub long: f32,
    pub size: f32,
}
/// All of it on one floor.
#[derive(Clone, Debug, Default)]
pub struct Storey {
    pub bows: Vec<Bow>,
    pub ridges: Vec<Ridge>,
    pub hooks: Vec<Hook>,
    pub columns: Vec<Column>,
    pub ribs: Vec<Rib>,
    pub spines: Vec<Spine>,
    /// pipe through some points, half as thick, in bandages or bare
    pub pipes: Vec<(Vec<Vec3>, f32, bool)>,
    /// cords and wires between two places, that have been too long for it
    pub cords: Vec<(Vec3, Vec3, f32)>,
}

/// So many different ones of a sort: nobody sees that they come round again.
const SORTS: usize = 4;

/// How it stands from there: y along it, z to its back; so wide, so high, so deep.
fn upright(at: Vec3, up: Vec3, back: Vec3, [wide, high, deep]: [f32; 3]) -> Affine3A {
    let z = (back - up * back.dot(up)).normalize_or(Vec3::Z);
    Affine3A::from_mat3_translation(Mat3::from_cols(up.cross(z) * wide, up * high, z * deep), at)
}

/// One of the bones of a great backbone, one high and about one wide: a body with a waist, a shelf above and below it, a spur to the back, a wing to either side and the arch between them, with a hole through it.
fn bone(k: &mut Bench, m: crate::paint::Stuff, worn: f32, d: &mut Dice) {
    let w = |d: &mut Dice, a: f32| a * (1.0 + (d.f() - 0.5) * 0.10);
    k.loft(&[([0.0, -0.46, 0.0], [0.90, 0.84], 2.5), ([0.0, -0.36, 0.0], [w(d, 0.93), 0.86], 2.4), ([0.0, -0.18, 0.0], [w(d, 0.70), 0.66], 2.2), ([0.0, 0.06, 0.0], [w(d, 0.64), 0.60], 2.2), ([0.0, 0.26, 0.0], [w(d, 0.76), 0.72], 2.4), ([0.0, 0.40, 0.0], [w(d, 0.92), 0.86], 2.5), ([0.0, 0.46, 0.0], [0.86, 0.80], 2.5)], [0.0, 1.0, 0.0], 8, m);
    // the arch behind it, and the spur
    for s in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(s * 0.26, 0.16, 0.24), 0.12), (Vec3::new(s * 0.30, 0.17, 0.46), 0.10), (Vec3::new(s * 0.12, 0.10, 0.62), 0.11), (Vec3::new(0.0, 0.04, 0.66), 0.10)], 5, m); }
    let droop = 0.16 + d.f() * 0.12;
    k.gut(&[(Vec3::new(0.0, 0.06, 0.60), 0.13), (Vec3::new(0.0, -0.06, 0.86), 0.105), (Vec3::new(0.0, -0.06 - droop, 1.12 - worn * 0.10), 0.075), (Vec3::new(0.0, -0.10 - droop * 1.6, 1.20 - worn * 0.16), 0.03)], 5, m);
    // the wings: one of them has been broken off, now and then
    let lost = d.f();
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let long = if lost < 0.22 * worn && i == 0 { 0.62 } else { 1.0 };
        k.gut(&[(Vec3::new(s * 0.30, 0.10, 0.12), 0.15), (Vec3::new(s * 0.56, 0.15, 0.24), 0.115), (Vec3::new(s * (0.62 + 0.30 * long), 0.13, 0.34), 0.085), (Vec3::new(s * (0.62 + 0.46 * long), 0.05, 0.38), 0.05)], 5, m);
        // where the next one rests on it
        k.gut(&[(Vec3::new(s * 0.20, 0.20, 0.40), 0.09), (Vec3::new(s * 0.22, 0.44, 0.42), 0.075), (Vec3::new(s * 0.20, 0.58, 0.40), 0.04)], 4, m);
    }
}

/// Everything there is of it on one floor, as one thing to draw.
pub fn storey(s: &Storey, house: u8, seed: u64) -> Rig {
    let mut k = Bench::new(seed ^ 0x6120);
    let mut d = Dice::new(seed ^ 0x77);
    let mut d_ = Dice::new(seed ^ 0x78);
    let black = house == 1;
    let deep = s.columns.first().map_or(0.5, |c| c.deep);
    // (farther down it has had more smoke, and it is wet)
    let m = if black { S::BLACK_IRON } else if deep < 0.35 { S::BONE.soot(0.10) } else { S::BONE.soot(0.24 + 0.22 * deep) };
    let (disc, cord) = (if deep > 0.6 && !black { S::SINEW_DARK.dyed(0x5A1E16, 0.45) } else { S::SINEW_DARK }, S::SINEW_DARK);
    // ---- the backbones
    let bones: Vec<_> = (0..SORTS).map(|_| k.cast(|k| bone(k, m, deep, &mut d))).collect();
    let between = k.cast(|k| { k.loft(&[([0.0, -0.10, 0.0], [0.80, 0.74], 2.3), ([0.0, 0.0, 0.0], [0.90, 0.84], 2.3), ([0.0, 0.10, 0.0], [0.80, 0.74], 2.3)], [0.0, 1.0, 0.0], 8, disc); });
    let hoop = k.cast(|k| {
        k.lathe([0.0, -0.09, 0.0], [0.0, 1.0, 0.0], &[[0.50, 0.0], [0.56, 0.02], [0.56, 0.16], [0.50, 0.18]], 12, S::RUSTED);
        for i in 0..6 { let a = i as f32 / 6.0 * std::f32::consts::TAU; k.bolt([a.cos() * 0.555, 0.0, a.sin() * 0.555], [a.cos(), 0.0, a.sin()], 0.045, S::IRON); }
    });
    for c in &s.columns {
        // (wider farther down; and flatter, where the frames go by close to its spurs)
        let wide = 1.06 + 0.32 * c.deep;
        let flat = (c.room / 1.2).clamp(0.86, wide);
        let long = c.to - c.from;
        let n = (long / (wide * 1.02)).round().max(1.0);
        let step = long / n;
        for i in 0..n as i32 {
            let y = c.from + (i as f32 + 0.5) * step;
            // it has never been quite straight
            let lean = Vec3::new((y * 0.9 + c.at[0]).sin() * 0.035, 1.0, (y * 0.7 + c.at[1]).cos() * 0.035).normalize();
            let at = Vec3::new(c.at[0] + (y * 0.61).sin() * 0.03, y, c.at[1] + (y * 0.53).cos() * 0.03);
            k.put(&bones[(d.next() % SORTS as u64) as usize], upright(at, lean, c.back, [wide, step * 1.02, flat]));
            k.put(&between, upright(at - Vec3::Y * step * 0.5, Vec3::Y, c.back, [wide, 1.0, flat]));
        }
        // ---- up there iron holds it together
        if c.deep < 0.45 { for i in 0..2 { let y = c.from + long * (0.24 + 0.5 * i as f32); k.put(&hoop, upright(Vec3::new(c.at[0], y, c.at[1]), Vec3::Y, c.back, [wide * 1.02, 1.0, flat * 1.02])); } }
        // ---- cords along it, that are drawn tight; farther down there are more
        let side = Vec3::Y.cross(c.back).normalize_or(Vec3::X);
        for i in 0..2 + (c.deep * 4.0) as i32 {
            let (a, o) = ((i as f32 * 1.7 + c.at[0]).sin(), 0.50 + 0.05 * (i % 3) as f32);
            let path: Vec<[f32; 3]> = (0..=8).map(|j| { let t = j as f32 / 8.0; let u = a * 0.9 + (t * 5.0 + i as f32).sin() * (0.16 + 0.55 * c.deep); (Vec3::new(c.at[0], c.from + long * t, c.at[1]) + (side * u.sin() - c.back * u.cos() * 0.9) * o * wide).to_array() }).collect();
            k.pipe(&path, 0.022 + 0.012 * (i % 3) as f32, 5, cord);
        }
        // ---- and what holds up the floor over it: ribs that spring from it to its sides
        for w in &c.arms { k.gut(&arm(Vec3::new(c.at[0], c.to, c.at[1]), *w, w.length() * (2.2 + 1.0 * c.deep)), 6, m); }
    }
    // ---- great bones: the front of the house stands on them
    for b in &s.bows {
        let thick = b.path.iter().map(|p| p.1).fold(0.0, f32::max);
        k.gut(&soft(&b.path, if b.path.len() < 5 { 4 } else { 3 }), if thick > 0.3 { 8 } else { 6 }, if b.iron { S::BLACK_IRON } else { m });
    }
    for r in &s.ridges {
        let long: f32 = r.path.windows(2).map(|w| w[0].distance(w[1])).sum();
        let mut t = 0.0;
        while t < long {
            let w = r.from + (r.to - r.from) * t / long;
            let (c, d) = crate::shapes::along(&r.path, t + w * 0.5);
            k.put(&bones[(d_.next() % SORTS as u64) as usize], upright(c, d, r.back, [w, w * 1.02, w]));
            t += w * 0.98;
        }
    }
    // ---- hooks on chains
    if !s.hooks.is_empty() {
        let link = k.cast(|k| { k.cube([0.0, 0.0, 0.0], [0.070, 0.155, 0.018], S::IRON); k.cube([0.0, -0.11, 0.0], [0.018, 0.155, 0.070], S::RUSTED); });
        for q in &s.hooks {
            let n = (q.long / 0.22).round().max(1.0) as i32;
            for i in 0..n { k.put(&link, Affine3A::from_translation(q.at - Vec3::Y * (0.08 + 0.22 * i as f32))); }
            k.hook((q.at - Vec3::Y * (0.22 * n as f32 - 0.02)).to_array(), q.size, S::STEEL);
        }
    }
    // ---- ribs under the ceiling
    for q in &s.ribs {
        let (a, b) = (q.edge, q.wall);
        let way = (b - a).with_y(0.0).normalize_or(Vec3::X);
        let long = a.distance(b);
        let thick = (0.10 + 0.05 * q.deep) * (0.85 + 0.3 * d.f());
        let bow = 0.10 + 0.14 * d.f() * q.deep;
        let mut path: Vec<(Vec3, f32)> = vec![];
        // the claw over the edge
        if q.claw > 0.05 { path.extend([(a - way * 0.02 - Vec3::Y * (q.claw + 0.16), 0.015), (a - way * 0.13 - Vec3::Y * (q.claw * 0.62 + 0.16), thick * 0.55), (a - way * 0.07 - Vec3::Y * (q.claw * 0.25 + 0.16), thick * 0.85)]); }
        for t in [0.03f32, 0.16, 0.34, 0.52, 0.70, 0.86] { path.push((a + way * (long - 0.45) * t + way * 0.10 * (1.0 - t) - Vec3::Y * (thick + 0.02 + bow * (t * std::f32::consts::PI).sin()), thick * (1.0 - 0.18 * (t - 0.4).abs()))); }
        // into the ceiling again, where something is in its way; or round the corner, and down the wall
        if q.down < 0.05 { path.extend([(b - way * 0.20 - Vec3::Y * thick * 0.6, thick * 0.8), (b + way * 0.06 + Vec3::Y * 0.22, thick * 0.5)]); k.gut(&path, 6, m); continue; }
        path.push((b - way * 0.42 - Vec3::Y * (thick + 0.16), thick * 0.92));
        path.push((b - way * 0.16 - Vec3::Y * 0.52, thick * 0.86));
        if q.down > 0.8 { path.push((b - way * 0.12 - Vec3::Y * (q.down * 0.55 + 0.2), thick * 0.72)); }
        path.push((b - way * 0.11 - Vec3::Y * (q.down + 0.2), thick * 0.34));
        k.gut(&path, 6, m);
    }
    // ---- spines on the walls
    if !s.spines.is_empty() {
        // (small ones: nobody has the time to count their corners)
        let small = k.cast(|k| {
            k.loft(&[([0.0, -0.42, 0.0], [0.86, 0.72], 2.4), ([0.0, 0.0, 0.0], [0.60, 0.52], 2.2), ([0.0, 0.42, 0.0], [0.86, 0.72], 2.4)], [0.0, 1.0, 0.0], 6, m);
            k.gut(&[(Vec3::new(0.0, 0.08, 0.22), 0.17), (Vec3::new(0.0, -0.08, 0.62), 0.11), (Vec3::new(0.0, -0.34, 0.92), 0.04)], 4, m);
            for s in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(s * 0.24, 0.05, 0.05), 0.14), (Vec3::new(s * 0.60, 0.10, 0.14), 0.10), (Vec3::new(s * 0.86, -0.04, 0.20), 0.05)], 4, m); }
        });
        for q in &s.spines {
            let w = 0.34 + 0.16 * q.deep;
            let n = (q.high / (w * 0.92)).round().max(2.0) as i32;
            let step = q.high / n as f32;
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let sway = Vec3::Y.cross(q.out) * (t * 6.0 + q.foot.x + q.foot.z).sin() * 0.07;
                let e = 0.72 + 0.28 * (t * std::f32::consts::PI).sin();
                k.put(&small, upright(q.foot + Vec3::Y * step * (i as f32 + 0.5) + q.out * 0.10 + sway, Vec3::Y, q.out, [w * e, step * 1.18, w * e]));
            }
            // a pair of short ribs here and there, that go into the plaster
            for i in 0..(2.0 + 3.0 * q.deep) as i32 {
                let y = q.high * (0.30 + 0.62 * (i as f32 + 0.5) / (2.0 + 3.0 * q.deep));
                for e in [-1.0f32, 1.0] {
                    let side = Vec3::Y.cross(q.out) * e;
                    let o = q.foot + Vec3::Y * y + q.out * 0.10;
                    k.gut(&[(o, 0.05), (o + side * 0.30 + q.out * 0.07 + Vec3::Y * 0.05, 0.05), (o + side * 0.62 + q.out * 0.02 - Vec3::Y * 0.10, 0.042), (o + side * 0.86 - q.out * 0.10 - Vec3::Y * 0.30, 0.025)], 4, m);
                }
            }
        }
    }
    // ---- pipe
    for (p, r, bandaged) in &s.pipes {
        let pts: Vec<[f32; 3]> = p.iter().map(|p| p.to_array()).collect();
        if *bandaged {
            // (rags, wound round it, and tied: it is nowhere quite as thick as beside that)
            let fine = curve(p, 4);
            let long: f32 = fine.windows(2).map(|w| w[0].distance(w[1])).sum();
            let n = ((long / 0.42) as usize).clamp(3, 40);
            let path: Vec<(Vec3, f32)> = (0..=n).map(|i| (crate::shapes::along(&fine, long * i as f32 / n as f32).0, r * match i % 5 { 0 => 0.92, 3 => 1.24, _ => 1.08 + 0.05 * (i % 2) as f32 })).collect();
            k.gut(&path, 6, S::HIDE.soot(0.18));
            for i in (2..n).step_by(5) { let (c, w) = crate::shapes::along(&fine, long * i as f32 / n as f32); k.lathe((c - w * 0.012).to_array(), w.to_array(), &[[r * 1.02, 0.0], [r * 1.26, 0.006], [r * 1.26, 0.018], [r * 1.02, 0.024]], 6, S::IRON); }
        } else { k.main_pipe(&pts, *r, if black { S::BLACK_IRON } else { S::RUSTED }); }
    }
    for (a, b, sag) in &s.cords {
        let path: Vec<[f32; 3]> = (0..=6).map(|i| { let t = i as f32 / 6.0; (a.lerp(*b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t)).to_array() }).collect();
        k.pipe(&path, 0.018, 4, S::RUBBER);
    }
    Rig::of(k)
}
/// The corners taken off a row of points, and how thick it is there.
fn soft(p: &[(Vec3, f32)], n: usize) -> Vec<(Vec3, f32)> {
    let pts: Vec<Vec3> = p.iter().map(|q| q.0).collect();
    let line = curve(&pts, n);
    let m = line.len() - 1;
    line.into_iter().enumerate().map(|(i, q)| { let t = i as f32 / m as f32 * (p.len() - 1) as f32; let j = (t as usize).min(p.len() - 2); (q, p[j].1 + (p[j + 1].1 - p[j].1) * (t - j as f32)) }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A storey is made in a moment, is not larger than the painter has paper for, and is all where it was said to be.
    #[test]
    fn a_storey_grows_in_a_moment_and_stays_where_it_is() {
        let at = |x: f32, z: f32| Column { at: [x, z], from: 0.0, to: 7.0, room: 1.0, back: Vec3::new((5.0 - x).signum(), 0.0, (5.0 - z).signum()).normalize(), arms: vec![Vec3::X, Vec3::NEG_Z], deep: 0.7 };
        let s = Storey {
            columns: vec![at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0)],
            ribs: (0..36).map(|i| Rib { edge: Vec3::new(0.0, 7.0, i as f32 * 0.28), wall: Vec3::new(-8.0, 7.0, i as f32 * 0.28), claw: 0.8, down: 1.6, deep: 0.7 }).collect(),
            spines: vec![Spine { foot: Vec3::new(-8.0, 0.0, 3.0), high: 6.0, out: Vec3::X, deep: 0.7 }],
            pipes: vec![(vec![Vec3::new(-8.0, 5.0, 0.0), Vec3::new(-8.0, 5.0, 9.0)], 0.12, true)],
            cords: vec![(Vec3::new(0.0, 6.9, 0.0), Vec3::new(0.0, 6.9, 5.0), 0.7)],
            ..Default::default()
        };
        for house in 0..2 {
            let r = storey(&s, house, 5);
            assert!(r.w <= 2048 && r.h <= 2048 && r.idx.len() / 3 < 40_000, "{} by {}, {} triangles", r.w, r.h, r.idx.len() / 3);
            let (lo, hi) = r.bounds();
            assert!(lo.x > -9.0 && hi.x < 13.0 && lo.y > -1.0 && hi.y < 8.0, "{lo} {hi}");
        }
    }
}
