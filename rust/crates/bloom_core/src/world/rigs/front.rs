//! What there is in the hall besides the scales: the marks they wait on, and the mouth in the wall.
//!
//! It is the one room of the house that anybody may come into, and so it has been thought about longer than the others. It is swept. There is daylight. Whoever is handed over with their legs on them stands on
//! a mark until it is their turn. Nobody holds them there. It is only that there are two soles in the floor, worn bright, and that they fit; and when one stands in them the number lights up.
//!
//! And for whoever has no legs any more there is a mouth, at the height of a counter. Somebody has put a step before it, for children. One lays it on the tongue. It is tasted, for a mistake would be a pity;
//! and whoever lies beside it is turned away meanwhile, so that they need not look. It has been asked for a receipt so often that it gives one now without being asked.

use super::shapes::Skin;
use crate::color::Rgb;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub use mouth::hatch;
pub use soles::mark;

pub static RIGS: [Rig; 2] = [soles::RIG, mouth::RIG];

/// A sheet of so many squares each way through wherever `f` says, both of them 0..1: from the left to the right of whoever looks at the outside of it, and from
/// below upwards. The picture on it goes on from one square to the next.
fn sheet(m: &mut M, [nu, nv]: [usize; 2], big: [f32; 2], t: &str, c: Rgb, f: impl Fn(f32, f32) -> Vec3) {
    let at = |i: usize, j: usize| f(i as f32 / nu as f32, j as f32 / nv as f32);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let (mut v, mut uv) = (vec![], vec![]);
    for j in 0..nv {
        for i in 0..nu {
            let p = [at(i, j + 1), at(i, j), at(i + 1, j), at(i + 1, j + 1)];
            if ((p[1] - p[0]).cross(p[2] - p[1]) + (p[2] - p[1]).cross(p[3] - p[2])).length_squared() < 1e-6 {
                continue;
            }
            for q in p {
                (lo, hi) = (lo.min(q), hi.max(q));
            }
            let (a, b) = ([i as f32, i as f32 + 1.0].map(|k| k / nu as f32 * big[0] / 32.0), [(nv - j - 1) as f32, (nv - j) as f32].map(|k| k / nv as f32 * big[1] / 32.0));
            uv.push([[a[0], b[0]], [a[0], b[1]], [a[1], b[1]], [a[1], b[0]]].map(Vec2::from));
            v.push((p, 0.0));
        }
    }
    let from = m.q.len();
    m.faces((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(0.2)), Quat::IDENTITY, t, c, v);
    for (q, uv) in m.q[from..].iter_mut().zip(uv) {
        q.uv = uv;
    }
}
/// A pipe as `M::horn` makes one, but open at both ends, for whatever ends in something else.
fn pipe(m: &mut M, pts: &[[f32; 3]], r: &[f32], n: usize, t: &str, c: Rgb) {
    let p: Vec<Vec3> = pts.iter().map(|p| Vec3::from(*p)).collect();
    let way = |i: usize| (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y);
    let mut x = if way(0).y.abs() > 0.7 { Vec3::X } else { Vec3::Y };
    let mut rings: Vec<Vec<Vec3>> = vec![];
    for (i, at) in p.iter().enumerate() {
        let w = way(i);
        x = (x - w * x.dot(w)).normalize_or(w.any_orthonormal_vector());
        let (z, r) = (x.cross(w), r[i.min(r.len() - 1)]);
        rings.push((0..n).map(|k| { let (s, c) = ((k as f32 + 0.5) / n as f32 * TAU).sin_cos(); *at + (x * c + z * s) * r }).collect());
    }
    let mut from = 0.0;
    for i in 0..p.len() - 1 {
        let (a, b, l, mid) = (&rings[i], &rings[i + 1], (p[i + 1] - p[i]).length(), (p[i] + p[i + 1]) * 0.5);
        let v = (0..n).map(|k| {
            let j = (k + 1) % n;
            let q = [b[k], a[k], a[j], b[j]];
            let out = (q[1] - q[0]).cross(q[2] - q[1]) + (q[2] - q[1]).cross(q[3] - q[2]);
            (if out.dot((q[0] + q[2]) * 0.5 - mid) < 0.0 { [q[3], q[2], q[1], q[0]] } else { q }, from)
        });
        let most = r[i.min(r.len() - 1)].max(r[(i + 1).min(r.len() - 1)]);
        m.faces(mid, Vec3::new(most, l * 0.5, most) * 0.96, Quat::from_rotation_arc(Vec3::Y, (p[i + 1] - p[i]).normalize_or(Vec3::Y)), t, c, v);
        from += l;
    }
}

// ======================================================================================== one stands there

/// The mark. There are four or five of them in a row, and one moves up from one to the next.
pub mod soles {
    use super::*;

    // ---- the joints
    const SOLES: u8 = 1;
    const LIT: u8 = 2;
    const HORN: [u8; 2] = [3, 4];
    const BRUSH: u8 = 5;
    const LID: u8 = 6;

    /// How high the iron is, and how high the soles are in it as long as nobody stands there. They go down by so much.
    const TOP: f32 = 1.7;
    const WORN: f32 = 1.0;
    const SINKS: f32 = 0.8;
    /// Where the horns are fixed, behind the heels.
    const ROOT: Vec3 = Vec3::new(5.6, 2.2, 7.6);
    /// The right one of the two soles, from the tip of it round by the outside; and what is round it as far as the next thing.
    const SOLE: [[f32; 2]; 12] = [[3.5, -8.4], [5.3, -7.4], [6.2, -4.6], [5.9, -1.2], [5.3, 1.4], [5.5, 3.6], [4.0, 5.2], [2.2, 4.6], [1.5, 2.6], [1.7, -0.6], [1.0, -4.2], [1.6, -7.4]];
    const ROUND: [[f32; 2]; 12] = [[3.5, -9.2], [10.0, -9.2], [10.0, -4.6], [10.0, -1.2], [10.0, 1.4], [10.0, 6.2], [4.0, 6.2], [0.0, 6.2], [0.0, 2.6], [0.0, -0.6], [0.0, -4.2], [0.0, -9.2]];

    /// Flat, at that height: four corners each, against the clock for whoever looks down on it, with the front of it up.
    fn flat(m: &mut M, y: f32, t: &str, c: Rgb, v: impl IntoIterator<Item = [[f32; 2]; 4]>) {
        let v: Vec<_> = v.into_iter().map(|q| q.map(|[x, z]| Vec3::new(x, y, z))).collect();
        let from = m.q.len();
        m.faces(Vec3::Y * y, Vec3::new(12.0, 0.2, 15.0), Quat::IDENTITY, t, c, v.iter().map(|q| (*q, 0.0)));
        for (q, at) in m.q[from..].iter_mut().zip(&v) {
            q.uv = at.map(|p| Vec2::new(p.x + 12.0, p.z + 15.0) / 32.0);
        }
    }
    /// A figure as somebody cuts it out of enamel who has a small saw: three wide and five high.
    fn figure(m: &mut M, n: usize, [x, y, z]: [f32; 3], big: f32, t: &str, c: Rgb) {
        const F: [[u8; 5]; 10] = [[7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [7, 1, 7, 4, 7], [7, 1, 7, 1, 7], [5, 5, 7, 1, 1], [7, 4, 7, 1, 7], [7, 4, 7, 5, 7], [7, 1, 1, 2, 2], [7, 5, 7, 5, 7], [7, 5, 7, 1, 7]];
        let f = F[n % 10];
        let mut left = f;
        for r in 0..5 {
            while left[r] != 0 {
                // as far across as it goes, and then as far down
                let a = (0..3).find(|i| left[r] & (4 >> i) != 0).unwrap_or(0);
                let b = (a..3).take_while(|i| left[r] & (4 >> i) != 0).last().unwrap_or(a);
                let bits = (a..=b).fold(0u8, |v, i| v | 4 >> i);
                let d = (r..5).take_while(|q| left[*q] & bits == bits && (*q == r || a != b || left[*q] == bits)).last().unwrap_or(r);
                (r..=d).for_each(|q| left[q] &= !bits);
                let (x0, x1, z0, z1) = (x + a as f32 * big, x + (b + 1) as f32 * big, z + r as f32 * big, z + (d + 1) as f32 * big);
                flat(m, y, t, c, [[[x0, z0], [x0, z1], [x1, z1], [x1, z0]]]);
            }
        }
    }

    pub fn mark(m: &mut M, s: &Look, f: f32) {
        let k = Skin::of(s);
        let on = f > 0.5;
        let (iron, ic) = match (k.tier, k.kuro) { (0, _) => ("rust_heavy", W), (_, true) => ("cladding_black", W), (4, _) => ("cast_black", hx(0xE8E0D8)), _ => ("cast_iron", hx(0xE0DCD8)) };
        let (brass, bc) = match (k.tier, k.kuro) { (0, _) => ("rust_plate", W), (_, true) => ("brushed", W), (1, _) => ("brushed", hx(0xC0B8A8)), (4, _) => ("gilt", W), _ => ("brushed", hx(0xE0B460)) };
        let floor = if k.kuro { ("lacquer_black", W) } else if k.tier == 0 { ("rust_plate", hx(0x9A9088)) } else { ("cast_black", hx(0xC8C0C0)) };
        // ---- the iron: what one sees of the side of it, a border, and what is before the soles and behind them
        let rim = |y: f32, by: f32| [[10.5 - by, -15.0 + by], [12.0 - by, -13.5 + by], [12.0 - by, 13.5 - by], [10.5 - by, 15.0 - by], [-10.5 + by, 15.0 - by], [-12.0 + by, 13.5 - by], [-12.0 + by, -13.5 + by], [-10.5 + by, -15.0 + by]].map(|[x, z]| Vec3::new(x, y, z));
        let (low, high) = (rim(0.0, 0.0), rim(TOP, 0.7));
        m.faces(Vec3::Y * 0.8, Vec3::new(12.0, 0.8, 15.0), Quat::IDENTITY, iron, ic.scale(0.8), (0..8).map(|i| { let j = (i + 1) % 8; ([high[j], low[j], low[i], high[i]], 0.0) }));
        let within = [[10.0, -13.2], [10.0, -13.2], [10.0, 13.2], [10.0, 13.2], [-10.0, 13.2], [-10.0, 13.2], [-10.0, -13.2], [-10.0, -13.2]];
        flat(m, TOP, brass, bc.scale(0.72), (0..8).map(|i| { let j = (i + 1) % 8; [[high[i].x, high[i].z], within[i], within[j], [high[j].x, high[j].z]] }));
        flat(m, TOP, floor.0, floor.1, [[[-10.0, 6.2], [-10.0, 13.2], [10.0, 13.2], [10.0, 6.2]], [[-10.0, -13.2], [-10.0, -9.2], [10.0, -9.2], [10.0, -13.2]]]);
        // ---- the soles are let into it
        for q in LR {
            let side = |v: [[f32; 2]; 4]| if q > 0.0 { v } else { [v[3], v[2], v[1], v[0]].map(|[x, z]| [-x, z]) };
            flat(m, TOP, floor.0, floor.1, (0..12).map(|i| { let j = (i + 1) % 12; side([ROUND[i], SOLE[i], SOLE[j], ROUND[j]]) }));
            let wall = |i: usize, y: f32| Vec3::new(SOLE[i % 12][0] * q, y, SOLE[i % 12][1]);
            m.faces(Vec3::new(3.6 * q, 0.8, -1.6), Vec3::new(3.0, 0.9, 7.0), Quat::IDENTITY, "cast_black", W, (0..12).map(|i| { let v = [wall(i, TOP), wall(i, 0.02), wall(i + 1, 0.02), wall(i + 1, TOP)]; (if q > 0.0 { v } else { [v[3], v[2], v[1], v[0]] }, 0.0) }));
        }
        m.joint(SOLES, [0.0, WORN, 0.0], |m| {
            for q in LR {
                let at = |i: usize| [SOLE[i % 12][0] * q, SOLE[i % 12][1]];
                flat(m, WORN, brass, bc.scale(1.12), (0..6).map(|i| { let v = [at(12 - i), at(11 - i), at(i + 1), at(i)]; if q > 0.0 { v } else { [v[3], v[2], v[1], v[0]] } }));
                // (where the heel has been, and the ball of the foot, there is nothing left of the pattern)
                flat(m, WORN + 0.1, "cast_black", hx(0x605850), [-6.9f32, -1.5, 0.1].into_iter().map(|z| { let (a, b) = if z < -5.0 { (2.3, 4.7) } else { (2.4, 4.9) }; let (a, b) = if q > 0.0 { (a, b) } else { (-b, -a) }; [[a, z], [a, z + 0.6], [b, z + 0.6], [b, z]] }));
            }
        });
        // ---- the number, in enamel, before one's toes. It is there twice: the one that is lit lies under the other, and comes up
        let (white, black) = if k.kuro { (("plastic", hx(0x24262E)), hx(0x50545E)) } else { (("ceramic", if k.tier == 0 { hx(0xB8AC98) } else { hx(0xF0ECE4) }), hx(0x302C34)) };
        m.t(0.0, TOP, -11.3, 10.8, 0.5, 3.8, brass, bc);
        flat(m, TOP + 0.62, white.0, white.1, [[[-4.9, -12.8], [-4.9, -9.8], [4.9, -9.8], [4.9, -12.8]]]);
        let n = 11 + (s.h(31) * 88.0) as usize;
        let figures = |m: &mut M, y: f32, t: &str, c: Rgb| {
            figure(m, n / 10, [-2.0, y, -12.6], 0.54, t, c);
            figure(m, n % 10, [0.4, y, -12.6], 0.54, t, c);
        };
        figures(m, TOP + 0.74, "cast_black", black);
        m.joint(LIT, [0.0, TOP, -11.3], |m| {
            m.glow = on;
            figures(m, TOP + 0.5, "lamp_white", if k.kuro { hx(0x50F0FF) } else { hx(0xFF8A30) });
            m.glow = false;
        });
        // ---- two horns, that lie flat behind the heels and wait
        for (q, id) in LR.into_iter().zip(HORN) {
            let at = |x: f32, y: f32, z: f32| [ROOT.x * q + x * q, ROOT.y + y, ROOT.z + z];
            m.joint(id, at(0.0, 0.0, 0.0), |m| pipe(m, &[at(-0.4, 0.0, -0.9), at(1.3, 0.1, 1.2), at(1.5, 0.1, 3.4), at(0.2, 0.0, 5.0), at(-2.4, -0.1, 5.7)], &[1.05, 1.0, 0.8, 0.5, 0.08], 5, if k.kuro { "bio_plate" } else { "bio_bone" }, if k.kuro { hx(0xC8C8D8) } else { hx(0xF0E6D0) }));
            m.t(ROOT.x * q, TOP, ROOT.z - 0.4, 2.6, 0.9, 2.0, brass, bc);
        }
        // ---- a brush, that comes out when nobody is there; and what it runs on
        for q in LR {
            m.t(10.5 * q, TOP, -1.0, 0.7, 0.5, 25.0, brass, bc);
        }
        m.joint(BRUSH, [0.0, TOP, -14.0], |m| {
            m.t(0.0, TOP + 0.8, -13.9, 20.6, 0.7, 1.3, if k.kuro { "steel_dark" } else { "panel_oak" }, if k.kuro { W } else { hx(0xB08060) });
            sheet(m, [6, 1], [40.0, 6.0], "hair", hx(0x4A3A30), |u, v| Vec3::new(9.9 - 19.8 * u, TOP + 0.06 + 0.9 * v, -14.5 - 0.3 * (1.0 - v)));
            sheet(m, [6, 1], [40.0, 6.0], "hair", hx(0x3E3028), |u, v| Vec3::new(-9.9 + 19.8 * u, TOP + 0.06 + 0.9 * v, -13.3 + 0.3 * (1.0 - v)));
        });
        // ---- between the soles there is something it looks up through; and a lid on that
        m.lathe([0.0, TOP, -1.6], [0.0, 1.0, 0.0], &[[0.95, 0.1], [0.95, 0.35], [0.7, 0.35], [0.7, 0.12]], 6, brass, bc);
        m.mat(0.0, TOP + 0.05, -1.6, 1.3, 1.3, 0.0, "lens", W);
        m.joint(LID, [0.0, TOP + 0.4, -0.7], |m| flat(m, TOP + 0.42, brass, bc.scale(0.9), [[[-0.5, -2.45], [-0.95, -1.6], [0.95, -1.6], [0.5, -2.45]], [[-0.95, -1.6], [-0.5, -0.75], [0.5, -0.75], [0.95, -1.6]]]));
        // ---- somebody has lost a button there, and a pin
        m.lathe([-8.3, TOP, 3.4], [0.05, 1.0, 0.0], &[[0.0, 0.3], [0.9, 0.3], [0.9, 0.0]], 6, "plastic", s.one(5, &[hx(0xB03A3A), hx(0x3A5A8A), hx(0xE0D8C0)]));
        m.film([[7.6, TOP + 0.1, 4.8], [8.0, TOP + 0.1, 4.8], [9.4, TOP + 0.1, 1.7], [9.0, TOP + 0.1, 1.7]], "steel_dark", W);
    }

    // ------------------------------------------------------------------------------------ how it stands

    /// Whether anybody stands on it: 0..1, for one steps onto it, and does not appear there. (Whoever is asked to wait there is in nobody's hands. It has to go by who is right over it.)
    fn there(c: &Cue) -> f32 {
        let over = c.eye.map_or(0.0, |e| if (14.0..130.0).contains(&e.y) { 1.0 - ease(((e.x.hypot(e.z) - 7.0) / 7.0).clamp(0.0, 1.0)) } else { 0.0 });
        if c.load.is_some() || c.seats[0].here { 1.0 } else { over }
    }
    /// And how near somebody is who does not.
    fn near(c: &Cue) -> f32 {
        c.eye.map_or(0.0, |e| 1.0 - ease(((e.x.hypot(e.z) - 30.0) / 70.0).clamp(0.0, 1.0)))
    }
    /// How far the horns are up. When it is soon their turn they come up altogether; and before that by how much afraid somebody is, for whoever is afraid may think of going.
    fn up(c: &Cue) -> f32 {
        let fear = c.load.map_or(0.0, |l| if l.awake { l.fear } else { 0.0 }).max(c.seats[0].fear).clamp(0.0, 1.0);
        there(c) * (0.24 + 0.36 * fear).max(ease(c.full.clamp(0.0, 1.0)))
    }

    fn pose(c: &Cue, j: &mut Joints) {
        let (on, by) = (there(c), near(c));
        // ---- it gives a little, and one feels that. With nobody on it, it comes up to whoever is near
        let breath = c.sway(0.21, 0.0);
        j.slide(SOLES, Vec3::NEG_Y * (SINKS * on + 0.05 * breath) + Vec3::Y * 0.30 * by * (1.0 - on));
        // ---- the number: it is lit for whoever stands there; and it blinks at whoever might
        let k = (c.t * 0.5).fract();
        let wink = by * (1.0 - on) * if k < 0.10 || (0.2..0.3).contains(&k) { 1.0 } else { 0.0 };
        j.slide(LIT, Vec3::Y * 0.36 * on.max(wink).min(1.0));
        // ---- the horns
        let up = up(c);
        for (q, id) in LR.into_iter().zip(HORN) {
            let late = if q > 0.0 { 0.0 } else { 0.35 };
            let tight = 3.0 * up * c.sway(0.55, late);
            j.turn(id, Vec3::X, -3.0 - 2.0 * c.sway(0.13, late) - 97.0 * up - tight).turn(id, Vec3::Z, q * 9.0 * up);
        }
        // ---- it looks up through that, as long as there is anything to be seen
        j.turn(LID, Vec3::X, 128.0 * on.max(0.12 * by));
        // ---- and nobody is there: it is wiped, there and back, and once more where somebody has stood for long
        let k = (c.t / 15.0).fract() * 15.0;
        let far = if k < 1.5 { 0.0 } else if k < 3.2 { ease((k - 1.5) / 1.7) } else if k < 4.0 { 1.0 - 0.45 * ease((k - 3.2) / 0.8) } else if k < 4.8 { 0.55 + 0.45 * ease((k - 4.0) / 0.8) } else { 1.0 - ease(((k - 4.8) / 2.1).min(1.0)) };
        let far = far * (1.0 - on);
        // (over the number it is lifted)
        let z = 19.6 * far;
        let high = 1.0 * (1.0 - ((z - 2.8) / 2.6).abs().powi(2)).max(0.0);
        let rub = if far > 0.02 && far < 0.98 { 0.35 * (c.t * 23.0).sin() } else { 0.0 };
        j.slide(BRUSH, Vec3::new(rub, high, z)).turn(BRUSH, Vec3::X, 5.0 * rub);
    }
    /// Upright, with the soles in the two that are cast into it. They go down with it.
    fn stands(c: &Cue, j: &Joints, _: u8) -> Option<Grip> {
        let high = c.load.map_or(52.0, |l| l.drop());
        Some(Grip::new(place(j.point(SOLES, [0.0, WORN, 0.0]) + Vec3::Y * high, Quat::IDENTITY)))
    }
    fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
        let on = there(c);
        if on > 0.4 {
            out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, TOP + 2.0, -11.3), way: Vec3::X * 9.0, much: 0.26 * on, hue: 0xE8D8C8 });
        }
        let k = (c.t / 15.0).fract() * 15.0;
        if on < 0.1 && (1.8..6.4).contains(&k) {
            out.push(Fx { what: Stuff::Dust, at: j.point(BRUSH, [0.0, TOP + 0.4, -13.0]), way: Vec3::new(0.0, 3.0, if k < 3.2 { 9.0 } else { -7.0 }), much: 0.16, hue: 0x9C948C });
        }
    }

    pub(super) const RIG: Rig = Rig {
        kind: p::WAIT_MARK,
        draw: mark,
        calls: "the mark",
        says: "Two soles, cast into the floor. One stands in them until it is one's turn.",
        ways: &[],
        pose,
        hold: stands,
        fx,
        feels: unfelt,
        heard: unheard,
        hum: None,
        places: 1,
        ports: &[],
        solid: &[],
    };
}

// ======================================================================================== and one is swallowed

/// The hatch. It is as wide as a counter, and polite.
pub mod mouth {
    use super::*;

    // ---- the beats
    const PART: u8 = 1;
    const LOOKS: u8 = 2;
    const TASTE: u8 = 3;
    const TAP: u8 = 4;
    const ROOM: u8 = 5;
    const SWALLOW: u8 = 6;
    const GULP: u8 = 7;
    const LICK: u8 = 8;

    // ---- the joints
    /// The tongue goes apart in the middle: these are the two halves, with what lies on them; and what comes out between them, from the root of it.
    const LOBE: [u8; 2] = [1, 2];
    const TONGUE: [u8; 5] = [3, 4, 5, 6, 7];
    /// The shutter: the half of it that comes down first, and the half with the teeth.
    const SHUTTER: [u8; 2] = [8, 9];
    const LAME: [u8; 5] = [10, 11, 12, 13, 14];
    const COIL: [u8; 9] = [15, 16, 17, 18, 19, 20, 21, 22, 23];
    /// Whoever it is that sits in there: from the seat upwards; and their neck.
    const BACK: [u8; 5] = [24, 25, 26, 27, 28];
    const TICKET: u8 = 29;

    /// Where one is taken, and where one goes down; the ends of the necks of whoever waits, on the tongue.
    const PORTS: &[Port] = &[Port { at: [0.0, 40.0, -20.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, 30.0, 4.0], way: [0.0, -1.0, 0.0] }];
    fn waits(i: usize) -> Vec3 {
        Vec3::new(i as f32 * 12.0 - 18.0, 38.0, -17.0)
    }
    /// What the halves turn about, on the left of whoever stands there; how far they are drawn aside, and how far they turn.
    const HINGE: Vec3 = Vec3::new(25.4, 37.0, -9.2);
    const APART: f32 = 10.4;
    const ASIDE: f32 = 19.0;
    /// How thick the tongue is, and how long a piece of the middle of it is as it is drawn: straight out, from the root to the tip.
    const FLESH: f32 = 1.7;
    const PIECE: f32 = 5.5;
    const DRAWN: f32 = 6.9;
    const ROOT: Vec3 = Vec3::new(0.0, 32.2, 11.4);
    /// Where the lower edge of the shutter is when it is shut, and how far up it goes.
    const SHUT: f32 = 38.9;
    const OPENS: f32 = 21.0;
    /// The middle of the ornament.
    const FERN: Vec3 = Vec3::new(0.0, 71.0, -15.4);
    /// Where they sit who sit in there.
    const SEAT: Vec3 = Vec3::new(0.0, 31.4, 14.0);

    struct Stuffs {
        coat: (&'static str, Rgb),
        line: (&'static str, Rgb),
        brass: (&'static str, Rgb),
        flesh: (&'static str, Rgb),
        iron: (&'static str, Rgb),
        /// what is behind the ornament, and behind the two signs
        field: Rgb,
    }
    fn stuffs(k: &Skin) -> Stuffs {
        let coat = match (k.tier, k.kuro) {
            (0, _) => ("crackle", hx(0xA49680)),
            (1, true) => ("steel_dark", W),
            (_, true) => ("plastic", hx(0x282A34)),
            (1, _) => ("ceramic", hx(0xC4C0AC)),
            (2, _) => ("ceramic", hx(0xE6E0CE)),
            _ => ("ceramic", hx(0xF4EEE0)),
        };
        let line = match (k.tier, k.kuro) { (0, _) => ("rust_plate", W), (_, true) => ("plastic", hx(0x8A1826)), (4, _) => ("gilt", W), _ => ("plastic", hx(0x2C6650)) };
        let brass = match (k.tier, k.kuro) { (0, _) => ("rust_plate", hx(0xD0C0B0)), (_, true) => ("brushed", W), (1, _) => ("brushed", hx(0xC8BCA0)), (2, _) => ("brushed", hx(0xE0B460)), _ => ("gilt", W) };
        Stuffs { coat, line, brass, flesh: ("leather", if k.kuro { hx(0x5A2A3A) } else if k.tier == 0 { hx(0x7A5A50) } else { hx(0xA0584E) }), iron: if k.tier == 0 { ("rust_heavy", W) } else { ("cast_black", W) }, field: if k.kuro { hx(0x74121E) } else if k.tier == 0 { hx(0x4C4A3C) } else { hx(0x265C48) } }
    }

    /// The edge of the mouth, from the left of whoever stands before it, over the top, to the right; and the edge of the whole of it.
    fn lip(u: f32) -> Vec3 {
        let v = [[24.8, 36.6, -9.0], [25.0, 47.6, -9.4], [22.4, 56.6, -10.2], [13.0, 61.4, -11.0], [0.0, 62.6, -11.4], [-13.0, 61.4, -11.0], [-22.4, 56.6, -10.2], [-25.0, 47.6, -9.4], [-24.8, 36.6, -9.0]];
        Vec3::from(v[(u * 8.0).round() as usize])
    }
    fn hood(u: f32) -> Vec3 {
        let v = [[29.4, 36.6, -7.0], [29.4, 52.0, -7.4], [28.4, 69.0, -7.6], [18.0, 78.4, -7.8], [0.0, 81.0, -8.0], [-18.0, 78.4, -7.8], [-28.4, 69.0, -7.6], [-29.4, 52.0, -7.4], [-29.4, 36.6, -7.0]];
        Vec3::from(v[(u * 8.0).round() as usize])
    }
    /// The joints of the ornament, from where it is fixed to the end of it. It is wound up, like a fern.
    fn wound(i: usize) -> Vec3 {
        let k = i as f32 / 9.0;
        let (s, c) = (-1.70 + 7.6 * k.powf(0.86)).sin_cos();
        FERN + Vec3::new(-c, s, 0.0) * (6.4 * (1.0 - k).powf(0.8) + 0.35)
    }
    /// How wide the front of it is under the mouth, at that height: it gets narrower, as a throat does.
    fn throat(y: f32) -> f32 {
        9.6 + 6.4 * ease((y / 33.0).clamp(0.0, 1.0))
    }

    pub fn hatch(m: &mut M, s: &Look, f: f32) {
        let k = Skin::of(s);
        let t = stuffs(&k);
        let on = f > 0.5;
        front(m, &t, on && k.kuro && k.tier > 1);
        within(m, &k, &t);
        tongue(m, &t);
        shutter(m, &k, &t);
        fern(m, &k, &t);
        whoever(m, &k);
        beside(m, s, &t);
        // ---- a lamp on top of it, that says that it is open
        m.lathe([0.0, 80.4, -3.4], [0.0, 1.0, 0.0], &[[2.0, 0.0], [1.7, 1.2], [1.2, 1.6]], 6, t.brass.0, t.brass.1);
        m.glow = on;
        m.lathe([0.0, 82.0, -3.4], [0.0, 1.0, 0.0], &[[1.2, 0.0], [2.5, 1.7], [2.2, 3.4], [0.0, 4.5]], 6, "lamp_white", if on { if k.kuro { hx(0x60E8FF) } else { hx(0xFFF0D0) } } else { hx(0xB0B0A8) });
        m.glow = false;
    }

    /// Enamel, from the step to the lamp.
    fn front(m: &mut M, t: &Stuffs, neon: bool) {
        // ---- over the mouth: it comes forward, like a bonnet
        sheet(m, [8, 1], [120.0, 14.0], t.coat.0, t.coat.1, |u, v| if v < 0.5 { lip(u) } else { lip(u).lerp(hood(u), 0.52) + Vec3::NEG_Z * (1.6 + 1.6 * (u * PI).sin()) });
        sheet(m, [8, 1], [120.0, 14.0], t.coat.0, t.coat.1.scale(1.03), |u, v| if v > 0.5 { hood(u) } else { lip(u).lerp(hood(u), 0.52) + Vec3::NEG_Z * (1.6 + 1.6 * (u * PI).sin()) });
        // the sides of it, and the top
        sheet(m, [8, 1], [120.0, 26.0], t.coat.0, t.coat.1.scale(0.92), |u, v| { let p = hood(u); if v < 0.5 { p } else { Vec3::new(p.x, p.y, 18.6) } });
        for q in LR {
            let at = |z: f32, y: f32| Vec3::new(29.4 * q, y, z);
            sheet(m, [1, 1], [26.0, 37.0], t.coat.0, t.coat.1.scale(0.92), |u, v| at(if q > 0.0 { 18.6 - 25.6 * u } else { -7.0 + 25.6 * u }, 36.6 * v));
        }
        // a line round it, as it is done
        let line: Vec<[f32; 3]> = (0..=8).map(|i| { let u = i as f32 / 8.0; (lip(u).lerp(hood(u), 0.80) + Vec3::NEG_Z * 1.9).into() }).collect();
        m.glow = neon;
        m.horn(&line, &[0.42], 3, if neon { "lamp_white" } else { t.line.0 }, if neon { hx(0xFF3A50) } else { t.line.1 });
        m.glow = false;
        // ---- the lip, of brass, that has been polished every day
        let roll: Vec<[f32; 3]> = (0..=8).map(|i| (lip(i as f32 / 8.0) + Vec3::NEG_Z * 0.5).into()).collect();
        pipe(m, &roll, &[1.5], 5, t.brass.0, t.brass.1);
        pipe(m, &[[25.6, 35.4, -8.6], [18.6, 34.6, -12.4], [9.4, 34.2, -14.6], [0.0, 34.1, -15.2], [-9.4, 34.2, -14.6], [-18.6, 34.6, -12.4], [-25.6, 35.4, -8.6]], &[1.7], 5, t.brass.0, t.brass.1);
        // ---- under it: five plates one over another, as on the neck of a lobster. One sees them go
        for (n, id) in LAME.into_iter().enumerate() {
            let y = 28.0 - 5.7 * n as f32;
            let at = |u: f32, y: f32, out: f32| {
                let x = 1.0 - 2.0 * u;
                Vec3::new(x * throat(y), y, -8.6 - (5.4 - 0.5 * n as f32 + out) * (1.0 - x.abs().powf(2.6)))
            };
            m.joint(id, [0.0, y + 6.0, -9.0], |m| {
                sheet(m, [6, 2], [34.0, 6.0], t.coat.0, t.coat.1, |u, v| at(u, y + 6.6 * v, [1.2, 0.7, -0.6][(v * 2.0).round() as usize]));
                sheet(m, [6, 1], [34.0, 1.0], t.line.0, t.line.1, |u, v| at(u, y - 0.7 * (1.0 - v), 1.26));
            });
        }
        m.faces(Vec3::new(0.0, 17.0, -8.2), Vec3::new(17.0, 17.0, 0.2), Quat::IDENTITY, "cast_black", hx(0x383034), [([Vec3::new(17.0, 34.6, -8.2), Vec3::new(17.0, 0.0, -8.2), Vec3::new(-17.0, 0.0, -8.2), Vec3::new(-17.0, 34.6, -8.2)], 0.0)]);
        // ---- to the left and right of that, and what it stands on
        for q in LR {
            let x = |u: f32| [throat(20.0) + 1.0, 17.4, 27.4, 29.4][(u * 3.0).round() as usize];
            sheet(m, [3, 1], [18.0, 32.0], t.coat.0, t.coat.1, |u, v| { let u = if q > 0.0 { 1.0 - u } else { u }; let i = (u * 3.0).round() as usize; Vec3::new(q * x(u), 3.4 + [30.8, 31.0, 33.6, 33.6][i] * v, [-8.4, -9.8, -9.8, -7.0][i]) });
            let edge = |x: f32, y: f32| [x * q, y, -9.95];
            for (a, b) in [([18.4, 5.0], [26.4, 5.0]), ([26.4, 5.0], [26.4, 33.0]), ([26.4, 33.0], [18.4, 33.0]), ([18.4, 33.0], [18.4, 5.0])] {
                m.horn(&[edge(a[0], a[1]), edge(b[0], b[1])], &[0.32], 3, t.line.0, t.line.1);
            }
        }
        m.t(0.0, 0.0, 4.6, 57.0, 3.4, 27.8, t.iron.0, t.iron.1);
    }

    /// What there is behind the teeth: it is lined, and there is a hole in the floor of it.
    fn within(m: &mut M, k: &Skin, t: &Stuffs) {
        let skin = if k.kuro { hx(0x5A3448) } else { hx(0x7A4440) };
        let round = |u: f32, z: f32| { let p = lip(u); let k = 1.0 - 0.10 * ((z + 7.0) / 24.0); Vec3::new(p.x * 0.985 * k, 31.0 + (p.y - 30.4) * k, z) };
        sheet(m, [10, 2], [112.0, 24.0], "bio_sinew", skin, |u, v| {
            let (i, z) = ((u * 10.0).round() as i32, -6.6 + 24.0 * v);
            let p = round(1.0 - (i - 1).clamp(0, 8) as f32 / 8.0, z);
            if i % 10 == 0 { Vec3::new(p.x, 30.6, z) } else { p }
        });
        sheet(m, [2, 1], [48.0, 32.0], "bio_sinew", skin.scale(0.5), |u, v| Vec3::new(22.0 - 44.0 * u, 30.0 + 33.0 * v, 17.4));
        // two bows, so that it stays open
        for z in [-1.0, 7.6] {
            let v: Vec<[f32; 3]> = (0..=8).map(|i| (round(i as f32 / 8.0, z) * Vec3::new(0.985, 1.0, 1.0) - Vec3::Y * 0.5).into()).collect();
            pipe(m, &v, &[0.9], 4, k.bone, k.tint);
        }
        // the floor of it, and the hole
        let edge = |i: usize| { let (s, c) = ((i % 8) as f32 / 8.0 * TAU).sin_cos(); (s, c) };
        let rim = [[0.0, 17.4], [-22.0, 17.4], [-22.0, 4.0], [-22.0, -7.0], [0.0, -7.0], [22.0, -7.0], [22.0, 4.0], [22.0, 17.4]];
        m.faces(Vec3::new(0.0, 31.0, 5.0), Vec3::new(22.0, 0.3, 12.0), Quat::IDENTITY, "bio_flesh", skin, (0..8).map(|i| {
            let j = (i + 1) % 8;
            let hole = |i: usize| { let (s, c) = edge(i); Vec3::new(-7.0 * s, 30.4, 4.0 + 7.0 * c) };
            ([Vec3::new(rim[i][0], 31.2, rim[i][1]), hole(i), hole(j), Vec3::new(rim[j][0], 31.2, rim[j][1])], 0.0)
        }));
        m.lathe([0.0, 30.4, 4.0], [0.0, -1.0, 0.0], &[[7.0, 0.0], [5.6, 4.0], [4.6, 12.0]], 8, "bio_sinew", skin.scale(0.6));
        // (the gum of the lower jaw: it has none of its own teeth any more)
        sheet(m, [6, 1], [48.0, 4.0], t.flesh.0, t.flesh.1.scale(0.7), |u, v| { let x = 1.0 - 2.0 * u; Vec3::new(x * 24.0, 31.0 + 3.6 * v, -8.4 + 0.8 * v - 3.0 * (1.0 - x * x) * v) });
    }

    /// Two halves, with room for two on each; and what comes out between them.
    fn tongue(m: &mut M, t: &Stuffs) {
        // from the outside inwards, and from the front to the back: how far out, how far forward, and how high
        const X: [f32; 6] = [25.4, 23.0, 18.0, 12.0, 6.0, 3.5];
        const Z: [f32; 6] = [-12.6, -17.2, -20.0, -20.3, -20.1, -19.0];
        const Y: [f32; 6] = [38.6, 37.9, 37.2, 37.5, 37.1, 37.3];
        for (n, id) in LOBE.into_iter().enumerate() {
            let q = LR[n];
            m.joint(id, (HINGE * Vec3::new(q, 1.0, 1.0)).into(), |m| {
                // (as whoever stands there sees it, from the left to the right)
                let i = |u: f32| { let i = (u * 5.0).round() as usize; if q > 0.0 { i } else { 5 - i } };
                let top = |i: usize, v: f32| Vec3::new(X[i] * q, Y[i] + 0.5 * (1.0 - v) * (1.0 - v) + 0.2 * v, Z[i] + (-9.4 - Z[i]) * v);
                sheet(m, [5, 2], [22.0, 12.0], t.flesh.0, t.flesh.1, |u, v| top(i(u), v));
                sheet(m, [5, 1], [22.0, 1.4], t.flesh.0, t.flesh.1.scale(1.12), |u, v| top(i(u), 0.0) + if v < 0.5 { Vec3::new(0.0, -1.0, -0.6) } else { Vec3::ZERO });
                sheet(m, [5, 1], [22.0, 1.4], t.brass.0, t.brass.1, |u, v| top(i(u), 0.0) + if v < 0.5 { Vec3::new(0.0, -2.0, 0.5) } else { Vec3::new(0.0, -1.0, -0.6) });
                sheet(m, [5, 1], [22.0, 12.0], t.iron.0, t.iron.1, |u, v| { let p = top(i(u), 1.0 - v); Vec3::new(p.x, p.y - 2.0, p.z + 0.5 * v) });
                sheet(m, [2, 1], [11.0, 2.0], t.flesh.0, t.flesh.1.scale(0.8), |u, v| top(5, if q > 0.0 { 1.0 - u } else { u }) - Vec3::Y * 2.0 * (1.0 - v));
                // (so that nothing falls in that has not been tasted)
                sheet(m, [5, 1], [22.0, 3.6], t.brass.0, t.brass.1.scale(0.92), |u, v| { let p = top(i(u), 1.0); Vec3::new(p.x, p.y + 3.2 * v, p.z - 0.5 * v) });
                sheet(m, [1, 1], [3.4, 2.4], t.brass.0, t.brass.1.scale(0.92), |u, v| { let u = if q > 0.0 { u } else { 1.0 - u }; Vec3::new((3.5 - 3.42 * u) * q, 37.0 + 3.7 * v, -9.5 - 0.4 * v) });
                for w in [18.0, 6.0] {
                    m.lathe([w * q, 37.2, -17.0], [0.0, 1.0, 0.0], &[[3.3, 0.0], [3.0, 0.7], [2.5, 0.7], [2.2, 0.1]], 7, t.brass.0, t.brass.1);
                }
                // what an arm leans on, that has nobody to it
                pipe(m, &[[23.8 * q, 37.6, -10.2], [23.8 * q, 51.6, -10.4]], &[0.6], 4, t.brass.0, t.brass.1);
                pipe(m, &[[5.4 * q, 37.4, -10.2], [5.4 * q, 51.6, -10.4]], &[0.6], 4, t.brass.0, t.brass.1);
                pipe(m, &[[24.6 * q, 51.6, -10.6], [4.6 * q, 51.6, -10.6]], &[0.65], 5, t.brass.0, t.brass.1.scale(1.05));
            });
        }
        for (n, id) in TONGUE.into_iter().enumerate() {
            let (z0, z1) = (DRAWN - PIECE * n as f32, DRAWN - PIECE * (n + 1) as f32);
            let (a, b) = (4.6 - 0.24 * n as f32, 4.6 - 0.24 * (n + 1) as f32);
            m.joint(id, [0.0, 37.3, z0], |m| {
                let end = n == 4;
                // (with a furrow along it)
                let top = |u: f32, v: f32| { let (w, z) = if v < 0.5 { (if end { b * 0.72 } else { b }, z1) } else { (a, z0) }; let x = 1.0 - 2.0 * u; Vec3::new(x * w, 37.3 - if x.abs() < 0.1 { 0.5 } else { 0.0 }, z) };
                sheet(m, [2, 1], [9.0, 5.5], "bio_flesh", t.flesh.1.scale(1.15), top);
                for (u, q) in [(0.0, 1.0), (1.0, -1.0)] {
                    sheet(m, [1, 1], [5.5, 2.0], "bio_flesh", t.flesh.1.scale(0.95), |w, v| { let p = top(u, if q > 0.0 { w } else { 1.0 - w }); Vec3::new(p.x * if v < 0.5 { 0.7 } else { 1.0 }, p.y - FLESH * (1.0 - v), p.z) });
                }
                sheet(m, [1, 1], [9.0, 5.5], "bio_flesh", t.flesh.1.scale(0.7), |u, v| { let p = top(u, 1.0 - v); Vec3::new(p.x * 0.7, p.y - FLESH, p.z) });
                if end {
                    sheet(m, [2, 1], [6.0, 2.0], "bio_flesh", t.flesh.1.scale(1.2), |u, v| { let p = top(u, 0.0); if v > 0.5 { p } else { Vec3::new(p.x * 0.7, 37.3 - FLESH, p.z + 0.4) } });
                }
            });
        }
    }

    /// It comes down over that. There are teeth on it, and they have been looked after.
    fn shutter(m: &mut M, k: &Skin, t: &Stuffs) {
        let slats = |m: &mut M, from: f32, wide: &[f32], back: f32| for i in 0..wide.len() - 1 {
            let (y, a, b) = (from + 3.5 * i as f32, wide[i], wide[i + 1]);
            sheet(m, [1, 1], [47.0, 3.0], t.line.0, t.line.1.scale(1.08), |u, v| Vec3::new((a + (b - a) * v) * (1.0 - 2.0 * u), y + 2.9 * v, back - 0.8 + 0.3 * v));
            // (and where one of them goes into the next)
            sheet(m, [1, 1], [47.0, 1.0], t.line.0, t.line.1.scale(0.42), |u, v| Vec3::new(b * (1.0 - 2.0 * u), y + 2.9 + 0.6 * v, back - 0.5 * (1.0 - v)));
        };
        m.joint(SHUTTER[0], [0.0, 51.0, -6.4], |m| slats(m, 51.0, &[24.4, 23.8, 22.4, 20.4, 17.0], -5.6));
        m.joint(SHUTTER[1], [0.0, SHUT, -7.2], |m| {
            slats(m, 41.6, &[24.6, 24.6, 24.6, 23.2], -6.8);
            m.t(0.0, SHUT + 1.7, -7.0, 48.8, 1.2, 1.7, t.brass.0, t.brass.1);
            // ---- a bill on it: what may be put in
            m.decal([[4.6, 51.0, -8.0], [4.6, 42.4, -8.0], [-4.6, 42.4, -8.0], [-4.6, 51.0, -8.0]], "bill_order", W);
            // ---- the gum, and ten teeth: the two in the middle are the largest. One of them is of gold
            let wide = [5.0f32, 4.4, 4.5, 4.0, 3.9];
            let mut x = 0.0;
            for (i, w) in wide.into_iter().enumerate() {
                let a = x;
                x += w;
                for q in LR {
                    let gold = i == 2 && q > 0.0;
                    let (tx, c) = if gold { ("gilt", W) } else { ("ceramic", if k.tier == 0 { hx(0xB8A888) } else { hx(0xEEE4CC).scale(1.0 - 0.02 * ((i * 3) % 4) as f32) }) };
                    let (x0, x1) = (a + 0.15, a + w - 0.15);
                    let long = [5.6, 5.0, 6.2, 5.0, 4.6][i];
                    // (they stand in a bow, as they do)
                    let z = |x: f32| -7.9 + 1.4 * (x / 22.0).powi(2);
                    let at = |u: f32, v: f32| {
                        let u = if q > 0.0 { 1.0 - u } else { u };
                        let x = x0 + (x1 - x0) * u;
                        let mid = (x0 + x1) * 0.5;
                        let r = (v * 2.0).round() as usize;
                        let narrow = [[0.98, 0.94, 0.32, 0.74, 0.78][i], 1.0, 0.80][r];
                        Vec3::new(q * (mid + (x - mid) * narrow), SHUT - long * [1.0, 0.62, 0.0][r] + if r == 0 && i != 2 { 0.5 * (u - 0.5).abs() } else { 0.0 }, z(x) + [0.5, -0.35, 0.0][r] - 0.4 * (1.0 - (2.0 * u - 1.0).powi(2)))
                    };
                    sheet(m, [2, 2], [w, long], tx, c, at);
                    m.faces(Vec3::new(q * (x0 + x1) * 0.5, SHUT - long * 0.5, -6.6), Vec3::new(w * 0.5, long * 0.5, 0.8), Quat::IDENTITY, tx, c.scale(0.7), [([at(1.0, 0.0), at(0.0, 0.0), at(0.0, 0.0) + Vec3::Z * 0.8, at(1.0, 0.0) + Vec3::Z * 0.8], 0.0)]);
                }
            }
            sheet(m, [10, 1], [44.0, 3.0], t.flesh.0, t.flesh.1.scale(0.85), |u, v| {
                let n = (u * 10.0).round() as i32 - 5;
                let x = -n.signum() as f32 * (0..n.unsigned_abs() as usize).map(|i| wide[i.min(4)]).sum::<f32>();
                Vec3::new(x, if v > 0.5 { SHUT + 1.9 } else { SHUT - 0.9 }, -8.1 + 1.4 * (x / 22.0).powi(2) - 0.2 * v)
            });
        });
    }

    /// One takes it for an ornament.
    fn fern(m: &mut M, k: &Skin, t: &Stuffs) {
        let o = FERN + Vec3::Z * 0.9;
        m.lathe(o.into(), [0.0, 0.0, -1.0], &[[9.4, -1.4], [9.0, 0.6], [8.0, 0.9], [7.7, -0.3]], 10, t.brass.0, t.brass.1);
        m.lathe(o.into(), [0.0, 0.0, -1.0], &[[7.8, -0.2], [0.0, -0.9]], 10, "velvet", if k.kuro { hx(0x30303C) } else { t.field });
        fern_piece(m, 0, k, t);
        // ---- what it is for, for whoever cannot read: a head, and an arm and a leg
        for q in LR {
            let o = Vec3::new(18.2 * q, 66.8, -12.6);
            // (it leans back as the front of it does)
            let lean = Quat::from_rotation_y(-0.16 * q) * Quat::from_rotation_x(-0.20);
            let p = |x: f32, y: f32, z: f32| o + lean * Vec3::new(x, y, z);
            m.lathe(p(0.0, 0.0, 0.0).into(), (lean * Vec3::NEG_Z).into(), &[[4.8, -0.6], [4.6, 0.5], [4.0, 0.5]], 8, t.brass.0, t.brass.1);
            m.lathe(p(0.0, 0.0, 0.0).into(), (lean * Vec3::NEG_Z).into(), &[[4.1, 0.35], [0.0, 0.3]], 8, "plastic", t.field);
            let white = if k.kuro { hx(0xC8D8E8) } else { hx(0xF4F0E4) };
            let v: &[[[f32; 2]; 4]] = if q > 0.0 {
                &[[[1.2, 3.1], [2.3, 1.7], [-2.3, 1.7], [-1.2, 3.1]], [[2.3, 1.7], [1.9, -0.6], [-1.9, -0.6], [-2.3, 1.7]], [[1.9, -0.6], [0.9, -1.8], [-0.9, -1.8], [-1.9, -0.6]], [[0.8, -1.8], [1.6, -3.2], [-1.6, -3.2], [-0.8, -1.8]]]
            } else {
                // (an arm, with the hand up; and a leg, down to the foot)
                &[[[2.5, 0.1], [2.3, -3.1], [1.1, -3.1], [0.9, 0.1]], [[2.8, 1.5], [2.5, 0.1], [0.9, 0.1], [0.7, 1.5]], [[2.8, 3.0], [2.8, 1.5], [2.2, 1.5], [2.3, 3.0]], [[2.0, 3.3], [2.0, 1.5], [1.4, 1.5], [1.5, 3.3]], [[1.2, 3.0], [1.3, 1.5], [0.7, 1.5], [0.7, 3.0]], [[0.7, 1.2], [0.9, 0.3], [0.0, 1.1], [0.0, 1.7]], [[-0.8, 3.1], [-1.0, -2.0], [-2.3, -2.0], [-2.7, 3.1]], [[0.4, -2.2], [0.5, -3.1], [-2.4, -3.1], [-2.3, -2.0]]]
            };
            m.faces(p(0.0, 0.0, -0.5), Vec3::new(4.0, 4.0, 0.3), lean, "ceramic", white, v.iter().map(|v| (v.map(|[x, y]| p(x, y, -0.62)), 0.0)));
        }
    }
    /// Each of them hangs on the one before.
    fn fern_piece(m: &mut M, i: usize, k: &Skin, t: &Stuffs) {
        let (a, b) = (wound(i), wound(i + 1));
        let r = |i: usize| 1.25 - 0.085 * i as f32;
        m.joint(COIL[i], a.into(), |m| {
            pipe(m, &[a.into(), b.into()], &[r(i), r(i + 1)], 5, if k.tier == 0 { "rust_plate" } else { "windpipe" }, if k.kuro { hx(0xC8D0E0) } else { t.brass.1.lerp(hx(0xE8C070), 0.6) });
            if i + 1 < COIL.len() {
                fern_piece(m, i + 1, k, t);
            } else {
                // (the end of it is quite soft)
                let w = (b - a).normalize_or(Vec3::X);
                m.lathe(b.into(), w.into(), &[[0.5, -0.3], [1.15, 0.4], [0.9, 1.3], [0.0, 1.6]], 6, t.flesh.0, t.flesh.1.scale(1.1));
            }
        });
    }

    /// There is somebody in there, and one only ever sees their back.
    fn whoever(m: &mut M, k: &Skin) {
        let (plate, pc) = if k.kuro { ("bio_plate", hx(0xE0E0F0)) } else if k.tier == 0 { ("rust_plate", hx(0x9A8C80)) } else { ("cast_black", hx(0xD8D0D8)) };
        for (n, id) in BACK.into_iter().enumerate() {
            let y = SEAT.y + 4.7 * n as f32;
            if n < 4 {
                m.joint(id, [0.0, y, SEAT.z], |m| {
                    let w = [13.6, 14.4, 14.0, 11.4][n];
                    let at = |u: f32, y: f32, out: f32| { let x = 1.0 - 2.0 * u; Vec3::new(x * w, y - 1.4 * x * x, SEAT.z + 1.0 - (6.6 + out) * (1.0 - x * x).max(0.0).sqrt()) };
                    sheet(m, [6, 2], [34.0, 9.0], plate, pc.scale(1.0 - 0.06 * (n % 2) as f32), |u, v| at(u, y + 6.2 * v, [1.3, 1.0, -0.9][(v * 2.0).round() as usize]));
                    sheet(m, [6, 1], [34.0, 1.0], k.bone, k.tint, |u, v| at(u, y - 0.8 * (1.0 - v), 1.36));
                    // the ridge of it
                    let o = at(0.5, y + 2.6, 1.1);
                    m.taper((o + Vec3::Y * 1.9).into(), (o + Vec3::new(0.0, -1.2, -1.2)).into(), [2.2, 1.0], [0.9, 0.7], 0.0, k.bone, k.tint);
                });
            } else {
                // ---- a clean collar, and the nape of a neck. The hair has been cut for it
                m.joint(id, [0.0, y, SEAT.z], |m| {
                    let ring = |u: f32, r: f32, y: f32| { let (s, c) = ((u - 0.5) * PI * 1.24).sin_cos(); Vec3::new(-s * r, y, SEAT.z - 0.4 - c * r * 0.92) };
                    sheet(m, [6, 1], [24.0, 4.0], "cloth", hx(0xF4F2EC), |u, v| ring(u, 5.9 + 0.7 * (1.0 - v), y - 0.6 + 3.6 * v));
                    sheet(m, [6, 1], [20.0, 5.0], "wax", if k.kuro { hx(0xB8B0B8) } else { hx(0xC0A890) }, |u, v| ring(u, 5.0, y + 1.6 + 4.6 * v));
                    sheet(m, [6, 1], [20.0, 8.0], "hair", hx(0x8E8C88), |u, v| ring(u, 5.3 + 1.2 * v, y + 5.0 + 6.0 * v - if v < 0.5 { 0.9 * (1.0 - (2.0 * u - 1.0).abs()) } else { 0.0 }));
                    for q in LR {
                        m.t(5.7 * q, y + 5.4, SEAT.z - 0.6, 0.9, 3.0, 1.8, "wax", if k.kuro { hx(0xB8B0B8) } else { hx(0xC0A890) });
                    }
                });
            }
        }
    }

    /// A step, for children; a bill; where the receipt comes out; and what somebody has forgotten.
    fn beside(m: &mut M, s: &Look, t: &Stuffs) {
        let wood = if s.culture == 3 { ("panel_dark", W) } else { ("panel_oak", hx(0xD8B898)) };
        m.t(-22.4, 4.6, -15.0, 11.4, 1.0, 9.0, wood.0, wood.1);
        for x in [-27.0, -17.8] {
            m.t(x, 0.0, -14.8, 1.0, 4.6, 7.6, wood.0, wood.1.scale(0.85));
        }
        // ---- the bill, in a frame
        m.t(-22.4, 11.0, -10.1, 7.2, 13.0, 0.5, t.brass.0, t.brass.1);
        m.decal([[-19.4, 23.4, -10.4], [-19.4, 11.6, -10.4], [-25.4, 11.6, -10.4], [-25.4, 23.4, -10.4]], "bill_text", W);
        // ---- the receipt
        let o = Vec3::new(22.4, 27.0, -10.2);
        m.t(o.x, o.y - 1.0, o.z, 6.4, 2.4, 0.6, t.brass.0, t.brass.1);
        m.t(o.x, o.y - 0.1, o.z - 0.12, 4.8, 0.6, 0.6, "cast_black", hx(0x201C20));
        m.joint(TICKET, o.into(), |m| sheet(m, [1, 3], [4.2, 6.0], "bill_text", W, |u, v| o + Vec3::new(2.1 - 4.2 * u, 0.2 - 5.2 * (1.0 - v), -0.5 - [2.0, 1.9, 1.2, 0.0][(v * 3.0).round() as usize])));
        // ---- one mitten, on the hook where one hangs an umbrella. It has been there since the winter
        let o = Vec3::new(22.6, 18.0, -10.0);
        m.horn(&[(o + Vec3::Y * 2.0).into(), (o + Vec3::new(0.0, 1.8, -1.6)).into(), (o + Vec3::new(0.0, 0.8, -1.9)).into(), (o + Vec3::new(0.0, 0.8, -2.6)).into(), (o + Vec3::new(0.0, 1.8, -2.8)).into()], &[0.36], 4, t.brass.0, t.brass.1);
        let c = s.one(7, &[hx(0xB23A3A), hx(0x3E6A8E), hx(0xC88A2E)]);
        let p = |x: f32, y: f32, z: f32| [o.x + x, o.y + y, o.z - 1.7 + z];
        m.horn(&[p(0.0, 1.4, 0.0), p(0.0, 0.0, 0.0)], &[0.95, 1.05], 5, "cloth_rib", c.scale(1.2));
        m.horn(&[p(0.0, 0.1, 0.0), p(0.1, -1.4, 0.0), p(0.2, -3.0, 0.1), p(0.2, -4.2, 0.1)], &[1.1, 1.5, 1.35, 0.4], 5, "knit", c);
        m.horn(&[p(-0.9, -0.8, 0.0), p(-2.1, -1.9, 0.0), p(-2.3, -2.6, 0.0)], &[0.7, 0.62, 0.3], 4, "knit", c);
    }

    // ------------------------------------------------------------------------------------ how it goes about it

    /// How far the two halves are apart; how far it is open; and how far whoever is in there has made room.
    fn apart(c: &Cue) -> f32 {
        match c.beat.what { PART => c.from(0.0, 0.62), LOOKS | TASTE | TAP | ROOM | SWALLOW | LICK => 1.0, GULP => 1.0 - c.from(0.10, 0.62), _ => 0.0 }
    }
    fn gapes(c: &Cue) -> f32 {
        match c.beat.what {
            // (it goes up with a jerk, and then thinks about it)
            PART => 0.30 * thud(c.from(0.10, 0.42)).min(1.05) + 0.70 * c.from(0.46, 1.0),
            LOOKS | TASTE | TAP | ROOM => 1.0,
            SWALLOW => 1.0 - 0.52 * c.from(0.66, 0.98),
            GULP => 0.48 * (1.0 - thud(slam((c.k / 0.14).min(1.0)))),
            LICK => 0.48 + 0.05 * hump(c.k),
            // ---- somebody is near: it opens so far as one opens a door that has a chain on it
            _ => 0.085 * peeps(c),
        }
    }
    fn room(c: &Cue) -> f32 {
        match c.beat.what {
            PART => 0.12 * c.from(0.5, 1.0),
            LOOKS | TASTE | TAP => 0.12,
            ROOM => 0.12 + 0.88 * c.from(0.10, 0.94),
            SWALLOW => if c.was.what == ROOM { 1.0 } else { 0.12 + 0.88 * c.from(0.0, 0.40) },
            LICK => 1.0,
            GULP => 1.0 - c.from(0.30, 1.0),
            _ => 0.0,
        }
    }
    /// How far whoever it is has got: 0 before it .. 1 over the hole.
    fn far(c: &Cue) -> f32 {
        match c.beat.what { SWALLOW => c.from(0.10, 0.90), GULP | LICK => 1.0, _ => 0.0 }
    }
    /// Now and then, for whoever is near and does not come nearer: 0..1.
    fn peeps(c: &Cue) -> f32 {
        let Some(e) = c.eye else { return 0.0 };
        let d = (e - Vec3::new(0.0, 48.0, -10.0)).length();
        let near = ease(((d - 26.0) / 12.0).clamp(0.0, 1.0)) * (1.0 - ease(((d - 130.0) / 40.0).clamp(0.0, 1.0)));
        let k = (c.t / 9.0).fract();
        near * ease((k / 0.10).min(1.0)) * (1.0 - ease(((k - 0.62) / 0.05).clamp(0.0, 1.0)))
    }

    /// What it is that lies there: how high the middle of it is over what it lies on, and whether it is long.
    fn size(c: &Cue) -> (f32, bool) {
        match c.load.map(|l| (l.sort, l.half.y)) {
            None | Some((Sort::Head | Sort::Body, _)) => (0.0, false),
            Some((_, h)) => (h, h > 7.0),
        }
    }
    /// The end of a neck, on its way in; or the lower end of anything else. It comes over the lip, under the teeth, and goes down.
    fn way(c: &Cue, k: f32) -> Vec3 {
        let h = size(c).0;
        let v = [Vec3::new(0.0, 39.6, -20.0), Vec3::new(0.0, 40.4, -14.0), Vec3::new(0.0, 39.0, -5.0), Vec3::new(0.0, 38.2, 2.6), Vec3::new(0.0, 30.0 - h, 4.0)];
        let x = k.clamp(0.0, 1.0) * 4.0;
        let i = (x as usize).min(3);
        let (a, b, k) = (v[i], v[i + 1], x - i as f32);
        // (round the corners)
        let (p, q) = (v[i.saturating_sub(1)], v[(i + 2).min(4)]);
        let (k2, k3) = (k * k, k * k * k);
        a * (2.0 * k3 - 3.0 * k2 + 1.0) + (b - p) * 0.5 * (k3 - 2.0 * k2 + k) + b * (3.0 * k2 - 2.0 * k3) + (q - a) * 0.5 * (k3 - k2)
    }
    /// Where whoever is taken is: the end of a neck, or the middle of what has none.
    fn taken(c: &Cue) -> (Vec3, Quat) {
        let (h, long) = size(c);
        let k = far(c);
        let low = way(c, k) - Vec3::Y * if c.is(PART) { 1.6 * (1.0 - c.from(0.0, 0.5)) } else { 0.0 };
        if long {
            // ---- an arm goes in by the shoulder, and the hand goes last. It stands on that, and leans back; then it falls forward over the lip
            let leans = if c.is(PART) { 20.0 - 13.0 * c.from(0.0, 0.5) } else { 7.0 };
            let tip = leans * (1.0 - ease((k / 0.20).min(1.0))) - 74.0 * ease(((k - 0.14) / 0.36).clamp(0.0, 1.0)) * (1.0 - ease(((k - 0.62) / 0.34).clamp(0.0, 1.0)));
            let q = turned(tip, 0.0, 0.0);
            return (low + q * Vec3::Y * h, q * stands(c));
        }
        if h > 0.0 {
            return (low + Vec3::Y * h, turned(8.0 * hump(k), 0.0, 0.0));
        }
        // ---- somebody: they are turned a little to whoever tastes them; and they look out at one as long as there is anything to be seen of them
        let side = if c.beat.arg & 1 == 0 { 1.0 } else { -1.0 };
        let turn = match c.beat.what { TASTE => -13.0 * side * c.over(0.16, 0.42, 0.66, 0.94), _ => 0.0 };
        (low, turned(13.0 * hump(k / 0.8) + 5.0 * hump(((k - 0.7) / 0.3).clamp(0.0, 1.0)), turn, 0.0))
    }
    /// An arm stands on what it was fixed by, with the hand up; and a leg on its foot.
    fn stands(c: &Cue) -> Quat {
        if c.load.is_some_and(|l| l.half.z < 3.6 && l.half.y < 13.0) { Quat::from_rotation_z(PI) } else { Quat::IDENTITY }
    }

    /// Six points along the upper side of the tongue, from the root to the tip.
    fn along(c: &Cue) -> [Vec3; 6] {
        let v = |v: [[f32; 2]; 6]| v.map(|[y, z]| Vec3::new(0.0, y, z));
        let breath = 0.25 * c.sway(0.16, 0.2);
        let rest = v([[32.2, 11.4], [32.0, 2.4], [32.2, -6.0], [36.7, -10.4], [37.2, -15.4], [37.0 + breath, -20.4]]);
        let k = far(c);
        // ---- under whoever it is that is taken
        let h = way(c, k);
        let dips = 34.0 * ease(((k - 0.62) / 0.38).clamp(0.0, 1.0));
        let q = turned(if k < 0.62 { 6.0 * hump(k / 0.62) } else { -dips }, 0.0, 0.0);
        let (tip, neck) = (h + q * Vec3::new(0.0, -0.7, -2.4), h + q * Vec3::new(0.0, -0.7, 3.0));
        let up = 2.6 * (1.0 - k);
        let mid = |i: f32| ROOT.lerp(neck, i) + Vec3::Y * (up * (i * PI).sin() + 1.4 * k * (i * PI).sin()) - Vec3::Y * 2.6 * (1.0 - k) * (1.0 - ((i - 0.62) / 0.3).abs()).max(0.0);
        let held = [ROOT, mid(0.25), mid(0.5), mid(0.75), neck, tip];
        let (from, to, k) = match c.beat.what {
            PART => (rest, held, c.from(0.0, 0.5)),
            LOOKS | TASTE | TAP | ROOM | SWALLOW => (rest, held, 1.0),
            GULP => (held, rest, c.from(0.30, 0.95)),
            LICK => {
                // along the lip, from the one side to the other, and it takes its time about it
                let side = if c.beat.arg & 1 == 0 { 1.0 } else { -1.0 };
                let x = side * (1.0 - 2.0 * c.from(0.24, 0.76)) * 11.5;
                (held, [ROOT, Vec3::new(x * 0.10, 33.4, 3.4), Vec3::new(x * 0.30, 35.6, -4.4), Vec3::new(x * 0.56, 38.0, -10.8), Vec3::new(x * 0.84, 38.3, -14.8 + 0.010 * x * x), Vec3::new(x, 36.0, -17.8 + 0.018 * x * x)], c.over(0.0, 0.24, 0.76, 1.0))
            }
            _ => (rest, rest, 0.0),
        };
        std::array::from_fn(|i| from[i].lerp(to[i], k))
    }

    /// It unrolls, from where it is fixed, until the end of it is there. `s`: how far it has got with that, 0..1.
    fn unrolls(j: &mut Joints, to: Vec3, s: f32) {
        if s <= 0.0 {
            return;
        }
        let n = COIL.len();
        let p: Vec<Vec3> = (0..=n).map(wound).collect();
        let long: Vec<f32> = (0..n).map(|i| (p[i + 1] - p[i]).length() + if i + 1 == n { 1.5 } else { 0.0 }).collect();
        let way: Vec<f32> = (0..n).map(|i| { let d = p[i + 1] - p[i]; d.y.atan2(d.x) }).collect();
        let bend = |i: usize| (way[i] - way[i - 1] + PI).rem_euclid(TAU) - PI;
        // (it begins where it is fixed, and the end of it comes last)
        let much = |u: f32, i: usize| (u * 1.5 - 0.5 * i as f32 / n as f32).clamp(0.0, 1.0);
        let end = |u: f32| {
            let (mut a, mut e) = (way[0], Vec3::ZERO);
            for i in 0..n {
                if i > 0 { a += bend(i) * (1.0 - much(u, i)) }
                e += Vec3::new(a.cos(), a.sin(), 0.0) * long[i];
            }
            e
        };
        let d = to - p[0];
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..14 {
            let u = (lo + hi) * 0.5;
            if end(u).length() < d.length() { lo = u } else { hi = u }
        }
        // (it turns that way before it unrolls, and rolls up before it turns back)
        let u = hi * ease(((s - 0.12) / 0.88).clamp(0.0, 1.0));
        for i in 1..n {
            j.turn(COIL[i], Vec3::Z, (-bend(i) * much(u, i)).to_degrees());
        }
        // it hangs in a bow, that is open to the front
        let q = both(end(u), Vec3::Z, d, Vec3::X);
        j.face(COIL[0], Quat::IDENTITY.slerp(q, ease((s * 1.5).min(1.0))), 1.0);
    }

    fn pose(c: &Cue, j: &mut Joints) {
        // ---- the two halves, with whoever waits on them. They are turned aside, so that they need not look
        let a = apart(c);
        for (n, id) in LOBE.into_iter().enumerate() {
            let q = LR[n];
            j.slide(id, Vec3::new(q * APART * a, 0.0, -1.4 * hump(a * 0.5))).turn(id, Vec3::Y, -q * ASIDE * a);
            j.turn(id, Vec3::Z, q * (0.9 * c.sway(0.14, 0.3 * n as f32) - 1.6 * hump(a)) - q * 0.8 * hump(far(c)));
        }
        // ---- what comes out between them
        let v = along(c);
        for (n, id) in TONGUE.into_iter().enumerate() {
            let d = v[n + 1] - v[n];
            let drawn = Vec3::new(0.0, 37.3, DRAWN - PIECE * n as f32);
            let l = d.length().max(0.3) / PIECE;
            j.slide(id, v[n] - drawn).face(id, both(Vec3::NEG_Z, Vec3::X, d, Vec3::X), 1.0).size(id, Vec3::new((1.0 / l.sqrt()).clamp(0.8, 1.18), (1.0 / l.sqrt()).clamp(0.8, 1.5), l));
        }
        // ---- the shutter
        let g = gapes(c);
        j.slide(SHUTTER[1], Vec3::Y * OPENS * g).slide(SHUTTER[0], Vec3::Y * (OPENS * g - 10.4).max(0.0));
        // ---- it goes down there, behind the enamel; and even when there is nothing in it, it goes a little
        for (n, id) in LAME.into_iter().enumerate() {
            let k = n as f32;
            let own = 0.16 * (0.5 + 0.5 * ((c.t * 0.9 - k * 0.9).sin())).powi(3);
            let big = match c.beat.what {
                SWALLOW => if n == 0 { 0.8 * c.from(0.80, 1.0) } else { 0.0 },
                LICK => if n == 0 { 0.8 } else { 0.0 },
                GULP => if n == 0 { 0.8 * (1.0 - c.from(0.06, 0.24)) + 0.4 * hump(c.k / 0.24) } else { hump(((c.k - 0.13 * k) / 0.30).clamp(0.0, 1.0)) },
                _ => 0.0,
            };
            j.slide(id, Vec3::new(0.0, -0.7 * big, -3.0 * big - own)).turn(id, Vec3::X, 9.0 * big);
        }
        // ---- the ornament
        let side = if c.beat.arg & 1 == 0 { 1.0 } else { -1.0 };
        let half = c.load.map_or(Vec3::new(6.0, 6.5, 6.0), |l| l.half);
        let (at, turn) = taken(c);
        let (h, long) = size(c);
        let up = if h > 0.0 { 0.0 } else { half.y + 1.2 };
        let before = at + turn * Vec3::new(0.0, if long { -h * 0.30 } else { up + 1.6 }, -half.z - 7.5);
        let cheek = |y: f32| at + turn * Vec3::new(side * (half.x + 0.9), if long { y - h * 0.36 } else { up - 2.4 + y }, -half.z * 0.62);
        let (to, s) = match c.beat.what {
            // it hangs before their eyes, and looks, as far as one can say that of something that has none
            LOOKS => (before + Vec3::new(1.5 * (c.since() * 2.1).sin(), 0.8 * (c.since() * 3.3).sin(), 0.0), c.from(0.0, 0.72)),
            TASTE => {
                let k = c.from(0.0, 0.22);
                let along = 3.4 * (1.0 - 2.0 * c.from(0.24, 0.60));
                (before.lerp(cheek(along), k) + Vec3::new(side * 3.0 * hump(k), 0.0, 0.0), if c.was.what == LOOKS { 1.0 } else { c.from(0.0, 0.22) } * (1.0 - c.from(0.60, 1.0)))
            }
            TAP => (before.lerp(cheek(0.0), 0.5) + turn * Vec3::Z * (2.2 * (hump((c.k - 0.34) / 0.16).powi(2) + hump((c.k - 0.50) / 0.16).powi(2))), c.over(0.0, 0.34, 0.64, 1.0)),
            _ => (FERN, 0.0),
        };
        if s > 0.0 {
            unrolls(j, to, s);
        } else {
            // (even so it is not quite still)
            let near = peeps(c);
            for (i, id) in COIL.into_iter().enumerate().skip(1) {
                j.turn(id, Vec3::Z, (0.8 * c.sway(0.12, 0.08 * i as f32) + 0.8) * (0.6 + 0.10 * i as f32) + 2.4 * near * (1.0 + (c.t * 2.0 + i as f32 * 0.7).sin()));
            }
        }
        // ---- and whoever sits in there: they breathe; they make room, from the seat upwards, and nod, as one does
        let r = room(c);
        for (n, id) in BACK.into_iter().enumerate() {
            let k = n as f32;
            let late = ease((r * 1.5 - 0.12 * k).clamp(0.0, 1.0));
            let breath = 0.35 * c.sway(0.13, 0.05 * k);
            let bow = if n == 4 { 16.0 * hump(((r - 0.35) / 0.6).clamp(0.0, 1.0)) } else { 0.0 };
            j.slide(id, Vec3::new(-12.0 * late, 0.5 * hump(late) + 0.2 * breath, 2.4 * late - breath));
            j.turn(id, Vec3::Y, 26.0 * late + 2.0 * c.sway(0.05, 0.1 * k)).turn(id, Vec3::X, bow - 1.6 * breath);
        }
        // ---- the receipt: it comes out by jerks, and then it falls
        let k = if c.is(GULP) { [0.0, 0.35, 0.35, 0.7, 0.7, 1.0][((c.from(0.46, 0.72) * 5.0).round() as usize).min(5)] } else { 0.0 };
        let gone = if c.is(GULP) { c.from(0.88, 1.0) } else { 0.0 };
        j.size(TICKET, Vec3::new(1.0 - 0.9 * gone, (k * (1.0 - gone)).max(0.01), (0.3 + 0.7 * k) * (1.0 - gone).max(0.01))).slide(TICKET, Vec3::NEG_Y * 9.0 * gone * gone);
    }

    /// In the first hand there is whoever is being taken. Everything else lies on the tongue, and goes where that goes.
    fn lies(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
        if hand == 0 && c.beat.what != IDLE {
            let (at, turn) = taken(c);
            return Some(Grip::new(place(at, turn)));
        }
        let i = hand.min(3) as usize;
        let id = LOBE[usize::from(waits(i).x > 0.0)];
        let round = Quat::from_mat3a(&j.at(id).matrix3).normalize();
        let at = j.point(id, waits(i).into());
        let (h, long) = size(c);
        Some(Grip::new(if long {
            // (it leans on the rail behind it)
            let q = round * turned(20.0, 0.0, 0.0);
            place(at + round * Vec3::new(0.0, -0.4, 0.4) + q * Vec3::Y * h, q * stands(c))
        } else {
            place(at + round * Vec3::Y * if h > 0.0 { h - 0.2 } else { 0.0 }, round)
        }))
    }

    // ------------------------------------------------------------------------------------ what happens

    fn swallow(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
        // (whoever still has a body goes in by the front, on their own feet)
        if l.sort == Sort::Body {
            return vec![];
        }
        let up = l.sort == Sort::Head && l.awake;
        let side = r.below(2) as u8;
        let mut v = vec![Beat::of(PART, r.below(2) as u8, r.range(0.75, 0.95))];
        if up {
            v.push(Beat::of(LOOKS, side, r.range(0.65, 0.9)));
            v.push(Beat::of(TASTE, side, r.range(1.1, 1.35)));
        } else {
            v.push(Beat::of(TAP, side, r.range(0.85, 1.1)));
        }
        // (and once more, if it is in doubt; or there is somebody in the way, who has to get up first; or it has liked it)
        let then = r.range(0.0, 1.0);
        if then < 0.28 {
            v.push(if up { Beat::of(TASTE, side ^ 1, r.range(1.1, 1.3)) } else { Beat::of(TAP, side ^ 1, r.range(0.85, 1.0)) })
        } else if then < 0.62 {
            v.push(Beat::of(ROOM, r.below(2) as u8, r.range(0.65, 0.9)))
        }
        v.push(Beat::of(SWALLOW, side, if up { r.range(1.35, 1.65) } else { r.range(1.05, 1.35) }).does(Does::Gives(0, 1)).at(0.94));
        if then > 0.80 {
            v.push(Beat::of(LICK, r.below(2) as u8, r.range(1.1, 1.3)))
        }
        v.push(Beat::of(GULP, r.below(2) as u8, r.range(1.0, 1.15)));
        v
    }
    fn feels(b: &Beat) -> Touch {
        match b.what {
            PART => Touch::Taken,
            LOOKS => Touch::Looked,
            TASTE | TAP => Touch::Judged,
            ROOM => Touch::Waits,
            SWALLOW => Touch::Carried,
            _ => Touch::Nothing,
        }
    }
    fn fx(c: &Cue, _: &Joints, out: &mut Vec<Fx>) {
        let g = gapes(c);
        if g > 0.05 {
            out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 56.0, -1.0), way: Vec3::X * 34.0, much: 0.42 * g.min(1.0), hue: 0xFFB070 });
        }
        match c.beat.what {
            PART if c.k > 0.45 => out.push(Fx { what: Stuff::Steam, at: Vec3::new(0.0, 46.0, -4.0), way: Vec3::new(0.0, 6.0, -20.0), much: 0.30 * hump((c.k - 0.45) / 0.55), hue: 0xC8C0B8 }),
            SWALLOW if c.k > 0.93 => out.push(Fx { what: Stuff::Steam, at: Vec3::new(0.0, 38.0, 2.0), way: Vec3::new(0.0, 12.0, -14.0), much: 0.25, hue: 0xC8C0B8 }),
            LICK if (0.3..0.8).contains(&c.k) => out.push(Fx { what: Stuff::Drip, at: along(c)[5] - Vec3::Y * 1.6, way: Vec3::NEG_Y * 20.0, much: 0.22, hue: 0xD8C0B0 }),
            _ => {}
        }
    }
    fn heard(b: &Beat) -> &'static [Heard] {
        match b.what {
            PART => &[Heard(0.04, "tongue", 0.26), Heard(0.12, "shutter", 0.40), Heard(0.60, "old_breath", 0.22)],
            LOOKS => &[Heard(0.02, "uncoil", 0.24)],
            TASTE => &[Heard(0.26, "wipe", 0.14), Heard(0.64, "uncoil", 0.14)],
            TAP => &[Heard(0.02, "uncoil", 0.20), Heard(0.42, "tock", 0.16), Heard(0.58, "tock", 0.14)],
            ROOM => &[Heard(0.08, "bone_fan", 0.24), Heard(0.60, "creak_brass", 0.12)],
            SWALLOW => &[Heard(0.10, "tongue", 0.30), Heard(0.92, "drop_in", 0.26)],
            GULP => &[Heard(0.13, "teeth_meet", 0.46), Heard(0.20, "gulp", 0.40), Heard(0.48, "tape", 0.14)],
            LICK => &[Heard(0.16, "tongue", 0.22)],
            _ => &[],
        }
    }

    pub(super) const RIG: Rig = Rig {
        kind: p::HATCH,
        draw: hatch,
        calls: "the hatch",
        says: "Heads, arms, legs. One at a time.",
        ways: &[Way { calls: "swallow", says: "It tastes it, and takes it off the lip, and shuts.", plan: swallow }],
        pose,
        hold: lies,
        fx,
        feels,
        heard,
        hum: None,
        places: 4,
        ports: PORTS,
        solid: &[[-29.4, 0.0, -10.0, 29.4, 80.0, 18.6], [-25.4, 0.0, -20.0, 25.4, 38.0, -10.0]],
    };
}
