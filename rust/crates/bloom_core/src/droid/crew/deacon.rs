//! Deacon, the foreman: he reads them their particulars.
//!
//! He was a lamp once, over the desk, and somebody gave it a body so that it could turn the pages. What one takes for his face is only what a face has left on the glass, from
//! within; behind that there is one flame. He is very tall, very black, and correct. What rustles when he comes is pipes.
//!
//! Whatever is grown and not built is up here as well, for the others of this shift (`ditto`, `forty`, `lamprey`): bones, thorns, a back, a finger.

use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::Part;
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::droid::book::Mould;
use crate::droid::kit::*;
use crate::droid::misc::nape;
use crate::droid::shell::{self, Coat, Ink, Stuff};
use crate::droid::visage::{self, Mask};
use crate::droid::yard::*;
use crate::droid::Seat;
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// ---------------------------------------------------------------- what is grown

/// How a thing that has grown is made: how many sides it has, in how many pieces each stretch of it is laid, how much flatter it is than round, how much of the light
/// is left on the side of it that looks in, and what it is cut from. Its ends are open, because they are in something as a rule; `shut` closes them.
#[derive(Clone, Copy)]
pub struct Grown { pub n: usize, pub cut: usize, pub flat: f32, pub inn: f32, pub d: Dab, pub lids: bool }
pub const fn grown(n: usize, cut: usize, flat: f32, inn: f32, d: Dab) -> Grown {
    Grown { n, cut, flat, inn, d, lids: false }
}
impl Grown {
    pub const fn shut(self) -> Grown {
        Grown { lids: true, ..self }
    }
}
/// A bone, a rib, a root: through some places, and so thick at each of them. `out` says at every place of it which way its back looks: that side is broad, and has
/// the light. What looks in is dark, as things are that lie under others.
pub fn grow(k: &mut Kit, p: &[(Vec3, f32)], out: &dyn Fn(Vec3) -> Vec3, g: Grown, w: &dyn Fn(f32) -> W) {
    let m = (p.len() - 1) * g.cut;
    let at = |t: f32| -> (Vec3, f32) {
        let x = t.clamp(0.0, 1.0) * (p.len() - 1) as f32;
        let i = (x as usize).min(p.len() - 2);
        let f = x - i as f32;
        let (a, b, c, e) = (p[i.saturating_sub(1)].0, p[i].0, p[i + 1].0, p[(i + 2).min(p.len() - 1)].0);
        ((b * 2.0 + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - e) * f * f + (b * 3.0 - a - c * 3.0 + e) * f * f * f) * 0.5, p[i].1 + (p[i + 1].1 - p[i].1) * f)
    };
    let mut o = Vec3::X;
    let rings: Vec<(Vec3, Vec<(Vec3, u8)>)> = (0..=m).map(|i| {
        let t = i as f32 / m as f32;
        let (c, r) = at(t);
        let dir = (at(t + 0.03).0 - at(t - 0.03).0).normalize_or(Vec3::Y);
        let side = |v: Vec3| v - dir * v.dot(dir);
        // (where it looks along itself it goes on as it did)
        let want = side(out(c).normalize_or(Vec3::X));
        o = if want.length() > 0.12 { want } else { side(o) }.normalize_or(side(Vec3::Z).normalize_or(Vec3::X));
        let s = dir.cross(o);
        let ring = (0..g.n).map(|j| { let a = (j as f32 + 0.5) / g.n as f32 * TAU; (c + (o * a.cos() * g.flat + s * a.sin()) * r, ((g.inn + (1.0 - g.inn) * (0.5 + 0.5 * a.cos())) * 255.0) as u8) }).collect();
        (c, ring)
    }).collect();
    let uv = k.dab(g.d);
    let fold = |v: f32| { let v = v.rem_euclid(13.0); if v > 6.5 { 13.0 - v } else { v } };
    let v = |q: (Vec3, u8), j: usize, i: usize| V { p: q.0, uv: uv + Vec2::new(0.3 + fold(j as f32 / g.n as f32 * 13.0) * 0.95, 0.2 + fold(i as f32 * 1.9)), w: w(i as f32 / m as f32), c: [q.1, q.1, q.1, 255] };
    for i in 0..m {
        let (a, b) = (&rings[i].1, &rings[i + 1].1);
        for j in 0..g.n {
            let e = (j + 1) % g.n;
            k.b.quad(v(a[e], j + 1, i), v(b[e], j + 1, i + 1), v(b[j], j, i + 1), v(a[j], j, i));
        }
    }
    for i in if g.lids { &[0usize, 1][..] } else { &[] } {
        let i = i * m;
        let (c, ring) = &rings[i];
        let q = |j: usize| v(ring[j.min(g.n) % g.n], j, i);
        let c = V { p: *c, ..q(0) };
        for j in (0..g.n).step_by(2) {
            if i == 0 { k.b.quad(c, q(j + 2), q(j + 1), q(j)) } else { k.b.quad(c, q(j), q(j + 1), q(j + 2)) }
        }
    }
}
/// A tooth, a claw, the spur of a bone: four sides, and a point.
pub fn thorn(k: &mut Kit, root: Vec3, tip: Vec3, r: f32, d: Dab, w: W) {
    grow(k, &[(root, r), (tip, r * 0.06)], &|_| Vec3::Y, grown(4, 1, 1.0, 0.72, d), &|_| w);
}
/// Whatever has been added since `from` has something of this colour in it.
pub fn stained(k: &mut Kit, from: usize, c: [u8; 3]) {
    for v in &mut k.b.v[from..] {
        for i in 0..3 { v.c[i] = (v.c[i] as u16 * c[i] as u16 / 255) as u8 }
    }
}
/// One bone of a back, that lies along the upright of `s`: a waisted drum, a spur behind that hangs down over the next one, and a shorter one to either side. `r` is half
/// as wide as the drum is, `long` how high it is, `spur` how far the one behind sticks out.
pub fn vertebra(k: &mut Kit, s: &At, r: f32, long: f32, spur: f32, d: Dab) {
    let u = s.u;
    let (back, side) = (s.d([0.0, 0.0, -1.0]), s.d([1.0, 0.0, 0.0]));
    grow(k, &[(s.p([0.0, long * 0.5, 0.0]), r * u), (s.p([0.0; 3]), r * 0.66 * u), (s.p([0.0, -long * 0.5, 0.0]), r * 1.06 * u)], &|_| back, grown(6, 1, 0.9, 0.55, d).shut(), &|_| s.w);
    grow(k, &[(s.p([0.0, 0.0, r * 0.4]), r * 0.62 * u), (s.p([0.0, -long * 0.25, r * 0.4 + spur * 0.62]), r * 0.40 * u), (s.p([0.0, -long * 0.62, r * 0.4 + spur]), r * 0.16 * u)], &|_| side, grown(4, 1, 0.46, 0.8, d), &|_| s.w);
    for m in [-1.0f32, 1.0] {
        thorn(k, s.p([r * 0.5 * m, 0.0, r * 0.35]), s.p([r * 1.75 * m, long * 0.16, r * 0.95]), r * 0.40 * u, d, s.w);
    }
}
/// A finger, bone by bone: where it comes out of a hand, how thick it is there, and of each bone in turn how long it is and by how many degrees it is bent inwards
/// against the last. What comes back is where it ends.
pub fn finger(k: &mut Kit, root: At, r: f32, bones: &[(f32, f32)], d: Dab) -> At {
    let mut at = root;
    for (i, (long, bend)) in bones.iter().enumerate() {
        at = at.turn(0.0, 0.0, -bend);
        let (r, w) = (r * (1.0 - 0.11 * i as f32) * at.u, at.w);
        let out = at.d([1.0, 0.0, 0.0]);
        // (thick where it meets the next, and nothing much between)
        grow(k, &[(at.p([0.0, 0.10 * long, 0.0]), r), (at.p([0.0, -0.5 * long, 0.0]), r * 0.62), (at.p([0.0, -long, 0.0]), r * 0.90)], &|_| out, grown(5, 1, 1.0, 0.62, d), &|_| w);
        at = at.to([0.0, -long * 0.97, 0.0]);
    }
    at
}

// ---------------------------------------------------------------- him

pub static MOULD: Mould = Mould {
    torso: &[
        [0.0, 2.90, 2.00, 2.40], [1.4, 4.00, 2.80, 3.00], [4.0, 4.20, 3.30, 3.20], [7.0, 3.70, 3.10, 2.60], [10.0, 2.90, 2.70, 1.60], [12.4, 2.70, 2.60, 1.50], [15.0, 3.30, 2.70, 2.60], [18.0, 3.10, 2.40, 2.60], [20.0, 2.60, 2.00, 2.20],
    ],
    arm: &[[0.0, 1.05, 1.20], [3.0, 1.05, 1.20], [8.6, 0.95, 1.10], [9.5, 0.95, 1.05], [11.0, 1.05, 1.20], [14.0, 1.05, 1.20], [19.2, 0.90, 1.00], [20.0, 0.80, 0.90]],
    leg: &[
        [0.0, 1.30, 1.40, 1.40, 1.95], [2.0, 1.30, 1.40, 1.40, 1.95], [11.5, 1.05, 1.15, 1.15, 1.95], [12.5, 1.05, 1.10, 1.10, 1.95],
        [14.2, 1.20, 1.30, 1.40, 1.95], [18.0, 1.10, 1.20, 1.35, 1.95], [23.6, 0.85, 0.95, 1.00, 1.95], [24.6, 0.80, 0.80, 0.80, 1.95], [26.0, 0.80, 0.80, 0.80, 1.95],
    ],
    head: [6.5, 8.3, 6.5], shoulder: 40.0, hip: 26.4, crotch: 24.6, knee: 14.0, ankle: 2.6, joint: 1.70, elbow: 12.6, wrist: 23.2, hand: 5.8, reach: 5.50, foot: [8.6, 3.2], neck: 1.40,
};

pub fn part(k: &mut Kit) {
    match k.seat {
        Seat::Head => lamp(k),
        Seat::Torso => trunk(k),
        Seat::ArmL | Seat::ArmR => arm(k),
        Seat::LegL | Seat::LegR => leg(k),
    }
}

/// How far out the glass goes at every height of it, in thirteenths of the head.
const GLASS: [(f32, f32); 6] = [(10.9, 2.5), (9.8, 3.3), (7.8, 3.9), (5.6, 4.0), (3.6, 3.3), (2.4, 2.5)];
/// What of his picture is the face; what is left of it under that is light: on the inside of the shade, and through the back of the glass.
const PLATE: f32 = 46.0;

fn lamp(k: &mut Kit) {
    let h = head_at(k);
    let (w, o) = (h.w, h.o);
    let round = move |g: f32, r: f32, y: f32| h.p([g.sin() * r, y, -g.cos() * r]);
    let out = move |q: Vec3| Vec3::new(q.x - o.x, 0.0, q.z - o.z);
    neck_end(k, 2.1);
    // the burner, in brass, with a crown of teeth to hold the glass
    square(k, 0, |k| {
        h.lathe(k, [0.0; 3], &[(2.6, 2.4), (2.1, 3.0), (1.4, 2.1), (0.7, 2.7), (-0.3, 1.9)], 10, Dab::Own);
        for i in 0..9 {
            let g = i as f32 / 9.0 * TAU + 0.2;
            // (the ones before his chin have been filed down, so that he can be understood)
            let long = if !(0.6..TAU - 0.6).contains(&g) { 3.3 } else { 4.0 + 1.7 * hash01(77, &[i, 1]) };
            grow(k, &[(round(g, 2.6, 1.7), 0.48 * h.u), (round(g, 3.5, 2.9), 0.42 * h.u), (round(g, 4.0, long), 0.04 * h.u)], &out, grown(4, 1, 0.7, 0.6, Dab::Own), &|_| w);
        }
        // what one turns him up by, and it has been bent by somebody in a hurry
        let s = h.flip(-1.0);
        s.rod(k, [2.0, 1.2, 0.6], [4.6, 0.8, 0.9], 0.20, Dab::Own);
        s.to([4.7, 0.8, 0.9]).turn(0.0, 14.0, -12.0).hub(k, [0.0; 3], [1.0, 0.0, 0.0], 1.1, 0.30, 8, Dab::Own, Dab::Own);
    });
    // the glass: the face on the front of it, and behind only that something is burning
    let n = FACE as f32;
    let on = |k: &mut Kit, p: [(Vec3, f32, f32); 4]| { let q = p.map(|(p, a, b)| V { p, uv: Vec2::new(a.clamp(0.05, n - 0.05), b.clamp(0.05, n - 0.05)), w, c: WHITE }); k.f.quad(q[0], q[1], q[2], q[3]) };
    let (top, low) = (GLASS[0].0, GLASS[5].0);
    for r in GLASS.windows(2) {
        for j in 0..12 {
            // (a hundred degrees to either side)
            let g = |j: usize| (j as f32 / 12.0 * 2.0 - 1.0) * 1.75;
            let p = |j: usize, (y, r): (f32, f32)| (round(g(j), r, y), 26.0 - g(j).clamp(-1.57, 1.57).sin() * r / 4.0 * 26.0, (top - y) / (top - low) * PLATE);
            on(k, [p(j, r[0]), p(j, r[1]), p(j + 1, r[1]), p(j + 1, r[0])]);
        }
        for j in 0..5 {
            let g = |j: usize| 1.75 + j as f32 / 5.0 * (TAU - 3.5);
            let p = |j: usize, (y, r): (f32, f32)| (round(g(j), r, y), 27.0 + j as f32 * 4.9, PLATE + 0.3 + (top - y) / (top - low) * 5.4);
            on(k, [p(j, r[0]), p(j, r[1]), p(j + 1, r[1]), p(j + 1, r[0])]);
        }
    }
    // the shade, off the ceiling of some hall: black without, white within, and as flat as a parson's hat. Something has fallen on it
    let (from, lit) = (k.b.v.len(), k.f.v.len());
    let s = h.to([0.0, 10.5, 0.0]);
    for (d, p) in [(Dab::Shell, &[(3.9f32, 1.5f32), (3.0, 1.5), (2.7, 2.7), (1.5, 3.6), (0.8, 3.9), (0.1, 7.5)][..]), (Dab::JointDark, &[(0.1, 7.5), (-0.3, 7.7), (-0.42, 7.1)])] {
        // (open below, or there would be no light from it)
        let (uv, p) = (k.dab(d), p.iter().map(|q| (q.0 * s.u, q.1 * s.u)).collect::<Vec<_>>());
        k.turned(s.o, Quat::IDENTITY, &p, 16, (uv.x, uv.y), 6.8, 6.8, 1.0, w);
    }
    for j in 0..16 {
        let g = |j: usize| (j as f32 + 0.5) / 16.0 * TAU;
        for r in [[(1.7f32, 2.5f32), (0.5, 3.8)], [(0.5, 3.8), (-0.36, 7.2)]] {
            let p = |j: usize, i: usize| (s.p([g(j).sin() * r[i].1, r[i].0, -g(j).cos() * r[i].1]), 0.5 + (j % 8) as f32 * 3.2, PLATE + 0.4 + (r[i].1 - 2.5) / 4.7 * 5.2);
            on(k, [p(j, 0), p(j + 1, 0), p(j + 1, 1), p(j, 1)]);
        }
    }
    // (it sits a little to one side, and where it was hit the rim of it comes down)
    let tilt = rz(-6.0) * rx(-5.0);
    let bent = |p: Vec3| {
        let q = (p - s.o) / s.u;
        let (r, g) = (q.x.hypot(q.z), q.x.atan2(-q.z));
        let hit = (1.0 - ((g - 1.5) / 0.75).powi(2)).max(0.0) * ((r - 3.8) / 3.8).clamp(0.0, 1.0);
        s.o + tilt * Vec3::new(q.x * (1.0 - 0.13 * hit), q.y - 1.9 * hit * hit, q.z * (1.0 - 0.13 * hit)) * s.u
    };
    for v in k.b.v[from..].iter_mut().chain(k.f.v[lit..].iter_mut()) { v.p = bent(v.p) }
    // the hose he was fed by comes out of the top of it, and has been cut; it hangs down his back, and he will not have it shortened
    let tail = [B::Tail1, B::Tail2, B::Tail3];
    let bend = move |t: f32| {
        // (from the place where it falls free, one length of it to every bone)
        let t = (t - 0.52) / 0.16;
        if t < 0.0 { W::one(B::Head) } else if t < 1.0 { W::mix(B::Head, tail[0], t) } else if t < 2.0 { W::mix(tail[0], tail[1], t - 1.0) } else { W::mix(tail[1], tail[2], t - 2.0) }
    };
    let line = [[0.0f32, 13.6, 0.0], [-0.7, 16.0, 0.4], [-4.6, 17.0, 1.8], [-8.3, 13.6, 4.2], [-7.4, 8.0, 7.0], [-2.2, 3.2, 7.2], [-0.2, -2.0, 6.3], [0.1, -6.4, 7.0], [0.3, -10.6, 7.4]].map(|p| (h.p(p), 0.66 * h.u));
    grow(k, &line, &|_| Vec3::X, grown(6, 2, 1.0, 0.7, Dab::Rubber), &bend);
    s.hub(k, [0.0, 3.85, 0.0], [0.0, 1.0, 0.0], 1.56, 0.3, 10, Dab::ShellDark, Dab::ShellDark);
    s.hub(k, [0.0, 4.1, 0.0], [0.0, 1.0, 0.0], 1.05, 0.7, 8, Dab::JointDark, Dab::JointDark);
    square(k, 0, |k| h.to([0.3, -10.4, 7.4]).on(B::Tail3).lathe(k, [0.0; 3], &[(0.6, 0.74), (0.4, 1.05), (-0.3, 1.05), (-0.5, 0.80), (-1.7, 0.72)], 8, Dab::Own));
    // the cage: ribs, from the burner up into the shade. One of them, before his left eye, has been bent away: he wished to see better
    for i in 0..9 {
        let g = [0.70f32, 1.25, 1.80, 2.38, 2.96, 3.54, 4.12, 4.68, 5.44][i];
        let r = 0.46 * h.u;
        let p = if i == 8 { vec![(round(g, 2.8, 1.0), r), (round(g - 0.10, 5.0, 2.2), r), (round(g - 0.30, 6.9, 3.2), r * 0.8), (round(g - 0.44, 7.9, 2.6), r * 0.15)] } else if !kept(k, 10 + i as i64) { continue } else { vec![(round(g, 2.6, 0.9), r * 0.9), (round(g, 4.6, 2.8), r * 1.1), (round(g, 5.2, 5.8), r), (round(g, 4.6, 8.8), r), (round(g, 3.4, 11.3), r * 0.8)] };
        grow(k, &p, &out, grown(4, 1, 0.62, 0.45, Dab::Bone), &|_| w);
    }
    // and by the side of his face the chain one puts out a lamp with. What one takes hold of is the end of a finger
    let (l1, l2) = (B::LockR1, B::LockR2);
    if kept(k, 30) {
        let hung = |y: f32| if y > 5.2 { W::mix(B::Head, l1, (8.6 - y) / 3.4) } else if y > 2.6 { W::one(l1) } else { W::mix(l1, l2, (2.6 - y) / 2.4) };
        let c = |y: f32| h.p([6.2, y, -2.2]);
        for i in 0..10 {
            let y = 8.4 - 0.88 * i as f32;
            k.plate(c(y), Vec3::new(0.40, 0.52, 0.40) * h.u, ry(45.0), Dab::Joint, hung(y));
        }
        grow(k, &[(c(8.8), 0.10 * h.u), (c(5.6), 0.10 * h.u), (c(2.8), 0.10 * h.u), (c(0.0), 0.10 * h.u)], &|_| Vec3::X, grown(3, 1, 1.0, 1.0, Dab::JointDark), &|t| hung(8.8 - 8.8 * t));
        square(k, 1, |k| tip(k, &h.to([6.2, 0.1, -2.2]).on(l2).turn(180.0, 0.0, 0.0), 1.15));
    }
}
/// The end of somebody's finger, standing on its cut end: porcelain, with the nail still on it.
fn tip(k: &mut Kit, s: &At, g: f32) {
    let (r, w) = (0.52 * g * s.u, s.w);
    let out = s.d([0.0, 0.0, -1.0]);
    grow(k, &[(s.p([0.0; 3]), r), (s.p([0.0, 0.8 * g, 0.0]), r * 0.96), (s.p([0.0, 1.5 * g, 0.03 * g]), r * 0.72), (s.p([0.0, 1.86 * g, 0.10 * g]), r * 0.16)], &|_| out, grown(5, 1, 0.92, 0.6, Dab::Own), &|_| w);
    let n = |x: f32, y: f32, z: f32| s.p([x * g, y * g, z * g]);
    let uv = k.dab(Dab::Own);
    k.flat([n(-0.22, 1.62, -0.40), n(-0.27, 0.98, -0.53), n(0.27, 0.98, -0.53), n(0.22, 1.62, -0.40)], [uv + Vec2::new(1.0, 1.0), uv + Vec2::new(1.0, 3.0), uv + Vec2::new(2.0, 3.0), uv + Vec2::new(2.0, 1.0)], out, w, [178, 148, 132, 255]);
}

/// So many places along a line, one `step` after another, and which way it goes there.
fn along_it(p: &[Vec3], step: f32) -> Vec<(Vec3, Vec3)> {
    let (mut v, mut left) = (vec![], 0.0f32);
    for q in p.windows(2) {
        let (d, long) = ((q[1] - q[0]).normalize_or(Vec3::NEG_Y), q[0].distance(q[1]));
        while left < long { v.push((q[0] + d * left, d)); left += step }
        left -= long;
    }
    v
}
/// One of the pipes he is hung with. They spoke once, all together, on Sundays: the length that makes the note, a mouth, and a foot.
fn pipe(k: &mut Kit, s: &At, long: f32, r: f32, [d, lip]: [Dab; 2]) {
    let (u, out) = (s.u, s.d([0.0, 0.0, -1.0]));
    grow(k, &[(s.p([0.0; 3]), r * u), (s.p([0.0, 2.2 * r - long, 0.0]), r * u), (s.p([0.0, -long, 0.0]), r * 0.36 * u)], &|_| out, grown(6, 1, 1.0, 0.62, d), &|_| s.w);
    let y = 4.6 * r - long;
    s.slab(k, [0.0, y, -r * 0.74], [r * 1.05, r * 1.0, r * 0.38], Dab::Black);
    s.wedge(k, [0.0, y + r * 1.75, -r * 0.72], [r * 0.7, r * 2.6, r * 0.44], [1.75, 1.8], lip);
}

fn trunk(k: &mut Kit) {
    let u = k.k;
    let [c, _] = trunk_at(k, 12.0);
    let p = At { w: W::one(B::Pelvis), ..c };
    let by = |k: &Kit, y: f32| k.w_torso(c.p([0.0, y, 0.0]));
    // ---- a back, from the hips to under the lamp. There is a good deal of it, and one can count it from behind
    const BACK: [[f32; 5]; 9] = [[-0.6, 1.9, 16.0, 0.70, 1.6], [-2.0, 2.5, 10.0, 0.76, 1.9], [-3.4, 2.8, 4.0, 0.80, 2.1], [-4.8, 2.9, -4.0, 0.84, 2.1], [-6.2, 2.6, -12.0, 0.88, 1.8], [-7.6, 2.1, -18.0, 0.92, 1.5], [-9.0, 1.6, -14.0, 0.96, 1.2], [-10.3, 1.3, -4.0, 1.0, 1.0], [-12.6, 1.6, 10.0, 1.0, 0.8]];
    for [y, z, lean, r, spur] in BACK {
        let s = At { w: by(k, y), ..c.to([0.0, y, z]).turn(lean, 0.0, 0.0) };
        vertebra(k, &s, r, 1.12, spur, Dab::Bone);
    }
    let (low, top) = (c.p([0.0, 0.3, 1.3]), Vec3::new(0.0, k.s.chin - 0.5 * u, 0.4 * u));
    let on = nape(B::Chest, low.y, top.y);
    let n = ((top.y - low.y) / (0.80 * u)).round().max(1.0) as usize;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let q = low.lerp(top, t) + Vec3::Z * 0.55 * u * (t * 3.1).sin();
        vertebra(k, &At { o: q, w: on(q.y), ..c }.turn(14.0 - 34.0 * t, 0.0, 0.0), 0.68 - 0.10 * t, 0.66, 1.1 - 0.45 * t, Dab::Bone);
    }
    for (x, r, d) in [(0.95f32, 0.30f32, Dab::Rubber), (-1.0, 0.22, Dab::Bone), (-0.7, 0.18, Dab::Rubber)] {
        let v = [c.p([x * 2.0, -1.6, 0.6]), c.p([x * 1.3, 0.6, 0.6]), low.lerp(top, 0.6) + Vec3::new(x, 0.0, -0.5 * x.abs()) * u, top + Vec3::new(x * 0.5, 0.1, 0.0) * u];
        grow(k, &v.map(|q| (q, r * u)), &|_| Vec3::NEG_Z, grown(4, 2, 1.0, 0.6, d), &|t| if t < 0.3 { W::one(B::Chest) } else { on(low.y + (top.y - low.y) * (t - 0.3) / 0.7) });
    }
    if k.bare[0] {
        k.socket(top, Vec3::Y, 0.95 * u, W::one(B::Neck));
    }
    // ---- a clergyman's collar. It is white, and it is whole, and there are fourteen of them
    square(k, 0, |k| for i in 0..14 {
        if !kept(k, 100 + i) { continue }
        let g = i as f32 / 14.0 * TAU;
        let s = c.to([g.sin() * 1.62, 0.15 + 0.12 * hash01(5, &[i, 3]), 1.0 - g.cos() * 1.5]);
        tip(k, &At { q: Quat::from_rotation_y(-g) * rx(-4.0), ..s }, 0.86 + 0.12 * hash01(5, &[i, 4]));
    });
    // ---- ribs, and between them what keeps the flame going: two bellows, and they are not in time
    let out = |q: Vec3| Vec3::new(q.x, 0.0, q.z - 0.4);
    const RIB: [[f32; 4]; 6] = [[-1.2, 2.9, -2.3, 0.9], [-2.4, 3.6, -2.9, 1.2], [-3.6, 3.8, -3.2, 1.5], [-4.8, 3.7, -3.2, 1.7], [-6.0, 3.3, -2.8, 1.8], [-7.1, 2.7, -1.6, 1.6]];
    for (i, [y, x, z, drop]) in RIB.into_iter().enumerate() {
        for m in [-1.0f32, 1.0] {
            // (one is gone on the right, and there is a pipe in its place)
            let own = m < 0.0 || i != 3;
            if !kept(k, 20 + i as i64 * 2 + (m > 0.0) as i64) { continue }
            let s = c.flip(m);
            let r = if own { 0.46 } else { 0.26 } * u;
            let q = |a: f32, b: f32, e: f32| s.p([a, y + b, e]);
            let mut v = vec![(q(0.5, 0.3, 2.5), r * 0.8), (q(x * 0.80, 0.35, 2.0), r), (q(x, -0.3, 0.1), r), (q(x * 0.74, -0.75 * drop, z * 0.80), r * 0.95), (q(0.55, -drop, z), r * 0.7)];
            // (and the last of them do not go all the way round)
            if i == 5 { v.truncate(4); v[3].1 = r * 0.2 }
            let w = by(k, y);
            grow(k, &v, &out, if own { grown(4, 1, 0.55, 0.3, Dab::Bone) } else { grown(5, 2, 1.0, 0.4, Dab::Trim) }, &|_| w);
        }
    }
    square(k, 1, |k| for (m, y0, y1, n) in [(1.0f32, -1.7f32, -6.6f32, 5usize), (-1.0, -2.2, -7.4, 4)] {
        let from = k.b.v.len();
        let (a, b) = (by(k, y0), by(k, y1));
        k.bellows(c.p([1.6 * m, y0, 0.0]), c.p([1.5 * m, y1, 0.1]), 1.5 * u, 0.42 * u, n, &|t| if t < 0.5 { a } else { b });
        swap(k, from, Dab::Rubber, Dab::Own);
        // (and on down into what stands on his hips)
        grow(k, &[(c.p([1.5 * m, y1 + 0.3, 0.1]), 0.6 * u), (c.p([1.3 * m, y1 - 1.6, 0.5]), 0.46 * u), (c.p([1.2 * m, -10.8, 0.2]), 0.6 * u)], &|_| Vec3::X * m, grown(6, 2, 1.0, 0.4, Dab::Rubber), &|t| blend(b, p.w, t));
    });
    // ---- a breastbone, with what he speaks through let into it
    let keel = c.to([0.0, -3.9, -3.2]).turn(-6.0, 0.0, 0.0);
    keel.hull(k, [0.0; 3], &[[3.2, 0.60, 0.30, 0.0, 0.5], [2.4, 1.55, 0.36, 0.0, 0.1], [-1.6, 1.30, 0.32, 0.0, 0.1], [-3.4, 0.24, 0.16, 0.0, 0.3]], 0.42, Dab::Shell);
    square(k, 2, |k| for (i, (x, long)) in [(-1.24f32, 2.4f32), (-0.62, 3.6), (0.0, 4.4), (0.62, 3.9), (1.24, 2.0)].into_iter().enumerate() {
        if kept(k, 60 + i as i64) { pipe(k, &keel.to([x, 2.1, -0.70 + 0.12 * x.abs()]), long, 0.30, [Dab::Own; 2]) }
    });
    // ---- the shoulders: a bone in front, a cup for the arm, and over them what has been the shutters of a swell-box. They hang on him like wings that have
    // been put away, and open a little when he turns
    for (i, m) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (s, a) = (c.flip(m), k.s.arm_at(m));
        let (x, y) = (a.x / u, (a.joint - c.o.y) / u);
        grow(k, &[(s.p([0.4, -0.9, -2.8]), 0.42 * u), (s.p([2.0, -0.4, -2.9]), 0.36 * u), (s.p([3.4, 0.0, -1.7]), 0.34 * u), (s.p([x - 0.7, y + 0.8, -0.2]), 0.50 * u)], &|_| Vec3::Y, grown(5, 1, 0.8, 0.45, Dab::Bone), &|_| c.w);
        k.hub(s.p([x - 0.8, y, 0.0]), Vec3::X, 0.95 * u, 1.5 * u, 8, Dab::Rubber, Dab::Black, c.w);
        if k.bare[1 + i] {
            k.socket(s.p([x - 0.1, y, 0.0]), Vec3::X * m, 0.80 * u, c.w);
        }
        for (j, (g, long, over)) in [(50.0f32, 3.6f32, 1.02f32), (70.0, 2.7, 1.22), (96.0, 2.5, 1.30), (124.0, 6.6, 1.08), (148.0, 9.6, 0.96)].into_iter().enumerate() {
            if !kept(k, 70 + (i * 5 + j) as i64) { continue }
            let (g, long) = (g.to_radians(), long * [1.0f32, 1.14][(i + j) % 2]);
            let q = |r: f32, y: f32| s.p([g.sin() * 4.4 * r, y, 0.4 - g.cos() * 3.5 * r]);
            grow(k, &[(q(0.42, 0.75), 0.42 * u), (q(over, -0.2 - 0.05 * long), 0.95 * u), (q(over * 1.10, -0.62 * long), 1.05 * u), (q(over * 1.06, -long), 0.08 * u)], &out, grown(4, if long > 4.0 { 2 } else { 1 }, 0.17, 0.42, if j % 2 == 0 { Dab::Shell } else { Dab::ShellDark }), &|_| c.w);
        }
    }
    // ---- on his hips the chest the wind goes into, with the stops drawn; and everything under it hangs from there
    p.hull(k, [0.0, -11.1, 0.15], &[[0.75, 2.6, 2.3, 0.0, 0.0], [0.5, 3.3, 3.0, 0.0, 0.0], [-0.5, 3.4, 3.1, 0.0, 0.0], [-0.75, 2.9, 2.6, 0.0, 0.0]], 0.5, Dab::Shell);
    square(k, 0, |k| for (i, x) in [-1.5f32, -0.75, 0.0, 0.75, 1.5].into_iter().enumerate() {
        let z = [-3.5f32, -3.95, -3.4, -3.4, -4.1][i];
        grow(k, &[(p.p([x, -11.1, z]), 0.30 * u), (p.p([x, -11.1, z + 0.3]), 0.26 * u)], &|_| Vec3::Y, grown(6, 1, 1.0, 0.8, Dab::Own).shut(), &|_| p.w);
        p.rod(k, [x, -11.1, z + 0.2], [x, -11.1, -2.9], 0.10, Dab::JointDark);
    });
    for (i, m) in [-1.0f32, 1.0].into_iter().enumerate() {
        let l = k.s.leg_at(m);
        let j = Vec3::new(m * l.x, l.hip, 0.0);
        grow(k, &[(p.p([1.1 * m, -11.6, 0.3]), 0.9 * u), (j - Vec3::X * m * 0.9 * u, 0.75 * u)], &|_| Vec3::NEG_Z, grown(6, 1, 1.0, 0.6, Dab::Bone).shut(), &|_| p.w);
        k.hub(j - Vec3::X * m * 0.8 * u, Vec3::X, 0.95 * u, 1.2 * u, 8, Dab::Rubber, Dab::Black, p.w);
        if k.bare[3 + i] {
            k.socket(j, Vec3::X * m, 0.90 * u, p.w);
        }
    }
    // his skirts. Each of them hangs by itself, and those in front give way before a knee
    let half = |b: B| W::mix(B::Pelvis, b, 0.5);
    let on = [half(B::FlapF), half(B::ThighR), half(B::FlapB), half(B::ThighL), half(B::Sash1)];
    const PIPES: [(f32, f32, f32, usize); 16] = [
        (8.0, 20.6, 0.62, 0), (29.0, 15.4, 0.50, 0), (50.0, 18.6, 0.60, 1), (72.0, 21.4, 0.66, 1), (95.0, 17.0, 0.54, 1), (117.0, 20.8, 0.64, 1),
        (138.0, 18.0, 0.52, 2), (158.0, 22.6, 0.68, 2), (-158.0, 23.4, 0.70, 2), (-137.0, 19.6, 0.56, 2), (-116.0, 16.2, 0.52, 3), (-94.0, 22.6, 0.68, 3), (-71.0, 18.8, 0.58, 3), (-50.0, 14.6, 0.48, 3), (-31.0, 21.4, 0.64, 4), (-12.0, 16.0, 0.50, 4),
    ];
    for (i, (g, long, r, of)) in PIPES.into_iter().enumerate() {
        if !kept(k, 80 + i as i64) { continue }
        let a = g.to_radians();
        let s = At { w: on[of], ..p }.to([a.sin() * 2.85, -11.5, 0.15 - a.cos() * 2.6]);
        // (each with its mouth to the outside, and splayed as much as it takes to keep off the next. What hangs behind is pushed out by whatever is under it)
        let s = At { q: Quat::from_rotation_y(-a) * rx(if of == 2 { -5.0 } else { 3.0 } + 2.4 * hash01(9, &[i as i64, 1])), ..s };
        pipe(k, &s, long, r, if i % 3 == 1 { [Dab::JointDark, Dab::Bone] } else { [Dab::Shell, Dab::Bone] });
    }
    // ---- a stole, of the numbers of whoever he has read to. On the left it goes down to his knee by now
    let ends: [&[P]; 2] = [
        &[[1.1, 1.3, 1.6], [2.0, 1.0, 0.0], [2.2, 0.2, -2.3], [2.0, -1.6, -3.7], [1.9, -4.4, -4.1], [1.8, -7.4, -3.8], [1.8, -9.0, -3.6]],
        &[[1.1, 1.3, 1.6], [2.0, 1.0, 0.0], [2.2, 0.2, -2.3], [2.0, -1.6, -3.7], [1.9, -4.4, -4.1], [1.8, -7.4, -3.8], [1.9, -10.0, -4.0], [1.9, -14.0, -4.2], [1.8, -18.6, -4.3]],
    ];
    let hung = [B::Sash1, B::Sash2].map(|b| W::mix(B::Pelvis, b, 0.7));
    for (e, m) in [(0usize, 1.0f32), (1, -1.0)] {
        let s = c.flip(m);
        let line: Vec<Vec3> = ends[e].iter().map(|q| s.p(*q)).collect();
        for (i, (q, d)) in along_it(&line, 1.50 * u).into_iter().enumerate() {
            if !kept(k, 120 + (e * 30 + i) as i64) { continue }
            let y = (q.y - c.o.y) / u;
            let w = if y > -8.4 || e == 0 { by(k, y) } else { hung[(y < -12.6) as usize] };
            let h = |j: i64| hash01(41 + e as u64, &[i as i64, j]) - 0.5;
            let a = At { o: q, u, m: 1.0, q: facing(-d, if y > 0.0 { Vec3::Y } else { Vec3::NEG_Z }) * rz(6.0 * h(1)) * rx(-5.0), w };
            a.slab(k, [0.0; 3], [1.62, 2.0, 0.13], if h(2) > 0.30 { Dab::Bone } else { Dab::JointDark });
            a.decal(k, [0.0, 0.0, -0.08], On::Front, 1.52, [((i * 5 + e * 3) % 4) as i32 * 10, 0, 10, 12]);
        }
    }
    // ---- and on his back the roll it is all written on. It comes out of there a line at a time, and goes on down to the ground
    let r = c.to([0.0, -4.6, 5.9]);
    square(k, 3, |k| r.hub(k, [0.0; 3], [1.0, 0.0, 0.0], 1.3, 2.5, 10, Dab::Own, Dab::Own));
    r.hub(k, [0.0; 3], [1.0, 0.0, 0.0], 0.40, 3.7, 6, Dab::Joint, Dab::Joint);
    for m in [-1.0f32, 1.0] {
        let s = r.flip(m);
        s.hub(k, [1.42, 0.0, 0.0], [1.0, 0.0, 0.0], 1.6, 0.22, 10, Dab::ShellDark, Dab::ShellDark);
        grow(k, &[(s.p([1.68, 0.0, 0.0]), 0.32 * u), (s.p([1.8, 1.2, -0.9]), 0.28 * u), (s.p([1.0, 2.4, -2.8]), 0.36 * u)], &|_| s.d([1.0, 0.0, 0.0]), grown(4, 1, 0.8, 0.6, Dab::JointDark), &|_| c.w);
    }
    r.rod(k, [1.9, 0.0, 0.0], [1.9, -1.4, 0.3], 0.16, Dab::Joint);
    r.rod(k, [1.8, -1.4, 0.3], [2.8, -1.4, 0.3], 0.26, Dab::Joint);
    let list = [[0.0f32, -4.8, 7.2], [0.05, -7.6, 6.3], [0.0, -11.2, 4.9], [-0.1, -14.8, 4.4], [0.0, -18.4, 4.2], [0.1, -22.0, 3.7], [0.0, -24.4, 4.6]];
    let (x, y, ..) = sheet(k.seat);
    for (i, q) in list.windows(2).enumerate() {
        let w = |y: f32| if y > -9.0 { W::one(B::Chest) } else { half(B::FlapB) };
        // (two columns of names, turn and turn about, and the last ends in a line with nothing on it)
        let (x0, y0, tall) = (x as f32 + [20.0, 32.0][i % 2], y as f32, if i == 5 { 12.0 } else { 21.0 });
        let v = [(0usize, -1.0f32), (1, -1.0), (1, 1.0), (0, 1.0)].map(|(j, m)| V { p: c.p([q[j][0] + m * 1.15, q[j][1], q[j][2]]), uv: Vec2::new(x0 + 6.0 + m * 5.95, y0 + 0.03 + if i == 5 { 21.0 - tall } else { 0.0 } + j as f32 * (tall - 0.06)), w: w(q[j][1]), c: WHITE });
        k.b.quad(v[0], v[1], v[2], v[3]);
        let back = v.map(|q| V { p: q.p - Vec3::Z * 0.06 * u, c: [150, 146, 140, 255], ..q });
        k.b.quad(back[3], back[2], back[1], back[0]);
    }
}

fn arm(k: &mut Kit) {
    let u = k.k;
    let [sh, el, wr, ha] = arm_at(k);
    let right = k.made() > 0.0;
    let fore = k.side() * k.made();
    let [.., fi, th] = k.arm().upper;
    let (a, b) = ((sh.o.y - el.o.y) / u, (el.o.y - wr.o.y) / u);
    let out = |_: Vec3| sh.d([1.0, 0.0, -0.3]);
    // ---- from the shoulder to the elbow: a black sleeve that is thinner than any arm, and what pulls it
    k.hub(sh.o, Vec3::X, 1.0 * u, 1.5 * u, 8, Dab::Rubber, Dab::Black, sh.w);
    grow(k, &[(sh.p([0.1, 0.9, 0.0]), 0.35 * u), (sh.p([0.25, -0.2, 0.0]), 1.10 * u), (sh.p([0.15, -2.4, 0.0]), 0.95 * u), (sh.p([0.05, -0.6 * a, 0.0]), 0.66 * u), (sh.p([0.0, 1.0 - a, 0.0]), 0.62 * u)], &out, grown(6, 1, 0.95, 0.5, Dab::Shell).shut(), &|_| sh.w);
    for y in [0.40f32, 0.47] { sh.hub(k, [0.12, -y * a, 0.0], [0.0, 1.0, 0.0], 0.90, 0.30, 8, Dab::JointDark, Dab::JointDark) }
    ram(k, sh.p([-0.45, -1.6, 1.15]), el.p([-0.3, 0.2, 0.95]), 0.34 * u, Dab::JointDark, sh.w, el.w);
    let (w0, w1) = (sh.w, el.w);
    let cord = [sh.p([0.6, -0.8, -1.0]), sh.p([0.8, -0.5 * a, -0.8]), el.p([0.6, 0.9, -1.0]), el.p([0.5, -1.4, -0.75]), el.p([0.3, -0.6 * b, -0.5])].map(|q| (q, 0.22 * u));
    grow(k, &cord, &out, grown(4, 1, 1.0, 0.7, Dab::Rubber), &move |t| blend(w0, w1, ((t - 0.45) * 5.0).clamp(0.0, 1.0)));
    drum(k, el.o, 0.92 * u, 2.2 * u, el.w);
    // ---- two bones to the wrist, and one can see between them
    for (z, x, r) in [(-0.62f32, 0.25f32, 0.42f32), (0.62, -0.05, 0.48)] {
        grow(k, &[(el.p([x, -0.3, z * 0.9]), r * 1.3 * u), (el.p([x * 1.3, -0.3 * b, z * 1.25]), r * 0.86 * u), (el.p([x, -0.72 * b, z]), r * 0.80 * u), (el.p([0.0, 0.5 - b, z * 0.55]), r * 1.2 * u)], &out, grown(5, 1, 0.92, 0.45, Dab::Bone), &|_| el.w);
    }
    el.hub(k, [0.0, 0.25 - b, 0.0], [0.0, 1.0, 0.0], 0.88, 0.5, 8, Dab::Shell, Dab::Black);
    k.hub(wr.o, Vec3::Y, 0.56 * u, 1.0 * u, 8, Dab::Joint, Dab::JointDark, ha.w);
    if right { inkwell(k, &el, b) } else { book(k, &el, b) }
    // ---- white hands. No two bones in them are off one person, and there is a joint too many to every finger
    let h = ha.to([0.0, -0.4, 0.0]);
    h.hull(k, [0.0, -0.5, 0.0], &[[0.55, 0.42, 0.62, 0.0, 0.0], [0.0, 0.54, 0.92, 0.0, 0.0], [-0.8, 0.36, 1.05, 0.0, 0.0]], 0.46, Dab::Own);
    let f = h.on(fi);
    for i in 0..4 {
        let n = i as f32 - 1.5;
        let z = n * fore;
        grow(k, &[(h.p([0.05, -0.8, 0.46 * z]), 0.30 * u), (h.p([0.26, -1.6, 0.58 * z]), 0.22 * u), (h.p([0.12, -2.50, 0.72 * z]), 0.38 * u)], &|_| h.d([1.0, 0.0, 0.0]), grown(4, 1, 1.0, 0.6, Dab::Own), &|_| h.w);
        let g = [1.0f32, 1.10, 1.02, 0.84][i];
        let bend = 2.5 * i as f32;
        let root = f.to([0.10, -2.42, 0.74 * z]).turn(-6.0 * z, 0.0, 0.0);
        let from = k.b.v.len();
        let e = finger(k, root, 0.36, &[(1.55 * g, 4.0 + bend), (1.30 * g, 10.0 + bend), (1.10 * g, 12.0 + bend), (0.95 * g, 12.0 + bend)], Dab::Own);
        if i > 0 { nail(k, &e, 0.24); continue }
        // the first of the right hand is for writing, and the first of the left is for putting out
        if right {
            // (it is black to the second joint, and that has never washed off)
            for v in &mut k.b.v[from + 40..] { v.c = v.c.map(|q| (q as f32 * 0.30) as u8); v.c[3] = 255 }
            square(k, 0, |k| grow(k, &[(e.p([0.0, 0.4, 0.0]), 0.34 * u), (e.p([0.0, -0.3, 0.0]), 0.42 * u), (e.p([0.0, -1.1, 0.0]), 0.62 * u), (e.p([0.0, -3.1, 0.0]), 0.03 * u)], &|_| e.d([1.0, 0.0, 0.0]), grown(6, 1, 0.45, 0.7, Dab::Own), &|_| e.w));
            e.slab(k, [0.0, -2.0, 0.0], [0.44, 1.7, 0.07], Dab::Black);
            e.hub(k, [0.0, -1.15, 0.0], [1.0, 0.0, 0.0], 0.16, 0.62, 6, Dab::Black, Dab::Black);
            thorn(k, e.p([0.0, -2.6, 0.0]), e.p([0.0, -3.25, 0.0]), 0.15 * u, Dab::Black, e.w);
        } else {
            // a cup, that goes over a flame, or over whatever somebody looks out of
            square(k, 0, |k| {
                e.lathe(k, [0.0; 3], &[(0.4, 0.34), (-0.3, 0.46), (-1.0, 0.84), (-2.3, 1.16)], 8, Dab::Own);
                e.arc(k, [0.95, -0.8, 0.0], [0.0, 0.0, 1.0], 0.55, 0.19, 6, 0.0, 1.0, Dab::Own);
            });
            e.hub(k, [0.0, -2.27, 0.0], [0.0, 1.0, 0.0], 1.0, 0.12, 8, Dab::Black, Dab::Black);
        }
    }
    let t = h.on(th).to([-0.15, -0.55, -0.85 * fore]).turn(40.0 * fore, 0.0, -6.0);
    let e = finger(k, t, 0.42, &[(1.55, 4.0), (1.25, 10.0), (0.95, 14.0)], Dab::Own);
    nail(k, &e, 0.28);
}
/// What is on the end of a finger, and has been let grow.
fn nail(k: &mut Kit, e: &At, r: f32) {
    let from = k.b.v.len();
    let out = e.d([1.0, 0.0, 0.0]);
    grow(k, &[(e.p([0.0, 0.25, 0.0]), r * 1.1 * e.u), (e.p([0.0, -0.25, 0.0]), r * 0.95 * e.u), (e.p([-0.06, -0.95, 0.0]), r * 0.10 * e.u)], &|_| out, grown(4, 1, 0.7, 0.6, Dab::Own), &|_| e.w);
    stained(k, from, [170, 140, 118]);
}
/// Along the right forearm there is ink, in a glass, and a pipe goes from that to the end of the finger.
fn inkwell(k: &mut Kit, el: &At, b: f32) {
    let u = k.k;
    let f = el.slack(k, 2);
    case(k, Part::Arm(k.side() as i8), [11.6, 16.4], cut(0.40, [0.4, 0.3], [0.8, 0.5]), &|q: Sec, _| Sec { hw: q.hw * 1.12, ..q }, el.w, [Dab::ShellDark; 2]);
    if !kept(k, 2) { return }
    let y = -0.46 * b;
    f.hub(k, [1.45, y + 0.9, 0.1], [0.0, 1.0, 0.0], 0.78, 1.1, 8, Dab::Glass, Dab::Glass);
    f.hub(k, [1.45, y - 0.5, 0.1], [0.0, 1.0, 0.0], 0.81, 1.9, 8, Dab::Black, Dab::Black);
    for e in [1.55f32, -1.55] { f.hub(k, [1.45, y + e, 0.1], [0.0, 1.0, 0.0], 0.94, 0.34, 8, Dab::JointDark, Dab::JointDark) }
    square(k, 0, |k| f.hub(k, [1.45, y + 2.0, 0.1], [0.0, 1.0, 0.0], 0.46, 0.7, 6, Dab::Own, Dab::Own));
    let l = k.arm();
    let (fi, w) = (W::one(l.upper[4]), el.w);
    let fore = k.side() * k.made();
    let ha = At::new(l.wrist, u, k.side(), l.upper[3]);
    let line = [f.p([1.45, y - 1.8, 0.1]), f.p([1.35, 0.6 - b, -0.5 * fore]), ha.p([0.85, -1.7, -fore]), ha.p([0.75, -3.2, -1.20 * fore]), ha.p([0.35, -5.0, -1.38 * fore])].map(|q| (q, 0.13 * u));
    grow(k, &line, &|_| Vec3::X, grown(3, 1, 1.0, 1.0, Dab::Black), &move |t| if t < 0.35 { w } else if t < 0.55 { ha.w } else { fi });
}
/// And along the left the register. It is always with him, and it is shut with somebody's mouth.
fn book(k: &mut Kit, el: &At, b: f32) {
    if !kept(k, 2) { return }
    let s = el.to([1.75, -0.50 * b, 0.15]).turn(0.0, 0.0, 2.0).slack(k, 2);
    // two boards and what is between them, that has swollen
    for x in [-0.62f32, 0.62] { s.block(k, [x, 0.0, 0.0], [0.26, 8.0, 5.8], 0.10, Dab::Shell) }
    s.wedge(k, [0.0, 0.0, -0.15], [1.02, 7.5, 5.2], [1.0, 1.06], Dab::ShellLight);
    square(k, 0, |k| {
        s.wedge(k, [0.0, 0.0, -0.18], [0.98, 7.56, 5.26], [1.0, 1.06], Dab::Trim);
        for (y, z) in [(3.65f32, -2.55f32), (-3.65, -2.55)] { s.slab(k, [0.0, y, z], [1.60, 0.85, 0.85], Dab::Own) }
        for y in [-2.4f32, 0.0, 2.4] { s.hub(k, [0.0, y, 2.85], [0.0, 1.0, 0.0], 0.52, 1.1, 6, Dab::Own, Dab::Own) }
    });
    for (i, (y, z, size)) in [(4.0f32, -1.6f32, [0.10f32, 1.4, 0.8]), (2.0, -3.0, [0.10, 0.7, 0.8]), (-0.9, -3.0, [0.10, 0.7, 1.0]), (-4.1, 1.0, [0.10, 1.7, 0.8]), (-4.0, -0.6, [0.10, 1.1, 0.8])].into_iter().enumerate() {
        s.slab(k, [0.25 - 0.12 * i as f32, y, z], size, if i % 2 == 0 { Dab::Bone } else { Dab::Second });
    }
    for y in [2.6f32, -2.5] { el.slab(k, [0.55, y - 0.50 * b, 0.1], [1.3, 0.9, 2.3], Dab::JointDark) }
    // the strap goes round it, and in at the one corner of the mouth and out at the other
    for m in [-1.0f32, 1.0] { s.strap(k, &[[0.92, 0.2, 1.2 * m], [0.90, 0.2, 2.75 * m], [0.0, 0.2, 3.2 * m], [-0.80, 0.2, 2.8 * m]], [0.0, 1.0, 0.0], 0.75, Dab::Rubber) }
    lips(k, &At { q: s.q * ry(-90.0 * s.m), m: 1.0, o: s.p([0.80, 0.1, 0.0]), ..s });
}
/// The lower part of a face, off somebody who had good porcelain; one can see what it broke along. It looks along `-z` of `s`, and it is holding on to something.
fn lips(k: &mut Kit, s: &At) {
    let out = s.d([0.0, 0.0, -1.0]);
    // from the one cheek to the other, and down to the chin. On the one side it goes up as far as the cheekbone
    const ROWS: [[f32; 3]; 5] = [[1.5, 2.15, 0.16], [0.6, 2.05, 0.48], [-0.4, 1.80, 0.74], [-1.5, 1.15, 0.84], [-2.3, 0.40, 0.36]];
    const EDGE: [f32; 7] = [1.70, 1.52, 0.95, 0.62, 0.36, -0.22, -0.55];
    let at = |i: usize, j: usize| { let [y, w, z] = ROWS[i]; let x = j as f32 / 3.0 - 1.0; s.p([x * w, y + if i == 0 { EDGE[j] } else { 0.0 }, -z * (1.0 - x * x * 0.8) - 0.05]) };
    let uv = k.dab(Dab::Own);
    let t = |i: usize, j: usize| uv + Vec2::new(0.5 + j as f32, 1.0 + i as f32 * 1.4);
    for (i, j) in (0..4).flat_map(|i| (0..6).map(move |j| (i, j))) {
        k.flat([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], [t(i, j), t(i + 1, j), t(i + 1, j + 1), t(i, j + 1)], out, s.w, if j == 5 { [214, 208, 204, 255] } else { WHITE });
    }
    // (it is as thick as a cup, and one sees that where it broke)
    for j in 0..6 {
        let q = [at(0, j), at(0, j + 1), at(0, j + 1) - out * 0.30 * s.u, at(0, j) - out * 0.30 * s.u];
        k.flat(q, [t(0, j), t(0, j + 1), t(1, j + 1), t(1, j)], s.d([0.0, 1.0, 0.0]), s.w, [186, 176, 166, 255]);
    }
    // and it has not done with breaking
    for v in [[[-0.75f32, 1.75, -0.45], [-0.95, 0.9, -0.62], [-0.80, 0.55, -0.70]], [[-0.95, 0.9, -0.60], [-1.4, 0.45, -0.52], [-1.55, -0.3, -0.42]], [[1.1, 0.3, -0.48], [0.95, -0.7, -0.68], [1.05, -1.2, -0.50]]] {
        grow(k, &v.map(|q| (s.p([q[0], q[1], q[2] - 0.03]), 0.028 * s.u)), &|_| out, grown(3, 1, 0.5, 1.0, Dab::Black), &|_| s.w);
    }
    let n = |a: P, r: f32| (s.p(a), r * s.u);
    let from = k.b.v.len();
    grow(k, &[n([-1.15, 0.02, -0.44], 0.05), n([-0.5, 0.26, -0.80], 0.21), n([0.0, 0.17, -0.86], 0.18), n([0.5, 0.24, -0.80], 0.20), n([1.12, 0.10, -0.44], 0.05)], &|_| out, grown(5, 1, 0.9, 0.5, Dab::Own), &|_| s.w);
    grow(k, &[n([-1.10, -0.04, -0.44], 0.05), n([-0.5, -0.17, -0.82], 0.23), n([0.0, -0.24, -0.90], 0.28), n([0.5, -0.17, -0.82], 0.24), n([1.08, 0.04, -0.44], 0.05)], &|_| out, grown(5, 1, 0.9, 0.5, Dab::Own), &|_| s.w);
    stained(k, from, [184, 134, 122]);
}

fn leg(k: &mut Kit) {
    let u = k.k;
    let [hi, kn, an, ft] = leg_at(k);
    let right = k.made() > 0.0;
    let (a, b) = ((hi.o.y - kn.o.y) / u, (kn.o.y - an.o.y) / u);
    let out = |_: Vec3| hi.d([0.4, 0.0, -1.0]);
    k.hub(hi.o, Vec3::X, 1.0 * u, 1.6 * u, 8, Dab::Rubber, Dab::Black, hi.w);
    grow(k, &[(hi.p([0.0; 3]), 0.95 * u), (hi.p([0.15, -2.2, -0.1]), 0.66 * u), (hi.p([0.1, -0.55 * a, -0.2]), 0.54 * u), (hi.p([0.0, 1.4 - a, 0.0]), 0.74 * u), (hi.p([0.0, 0.2 - a, 0.0]), 1.0 * u)], &out, grown(6, 1, 0.92, 0.5, Dab::Bone), &|_| hi.w);
    ram(k, hi.p([0.0, -1.2, 1.3]), kn.p([0.0, 0.3, 1.2]), 0.40 * u, Dab::JointDark, hi.w, kn.w);
    drum(k, kn.o, 0.95 * u, 2.3 * u, kn.w);
    if kept(k, 1) { kn.slack(k, 1).hull(k, [0.0, 0.0, -1.1], &[[1.5, 0.35, 0.22, 0.0, 0.2], [0.7, 0.85, 0.42, 0.0, 0.0], [-0.7, 0.80, 0.42, 0.0, 0.0], [-1.9, 0.20, 0.2, 0.0, 0.2]], 0.42, Dab::ShellLight) }
    // the shin: a blade in front, written on, and behind it what works the foot
    case(k, Part::Leg(k.side() as i8), [14.6, 23.4], cut(0.46, [0.8, 0.5], [1.4, 0.45]), &|q: Sec, _| Sec { cz: q.cz - 0.25 * u, ..q }, kn.w, [Dab::ShellDark; 2]);
    grow(k, &[(kn.p([0.0, -1.0, 0.8]), 0.44 * u), (kn.p([0.0, -0.4 * b, 1.7]), 0.52 * u), (kn.p([0.0, -0.8 * b, 1.2]), 0.32 * u), (an.p([0.0, 0.2, 0.6]), 0.36 * u)], &|_| Vec3::Z, grown(5, 1, 0.92, 0.5, Dab::Bone), &|_| kn.w);
    k.cone(kn.p([0.0, 1.3 - b, 0.0]), an.o, 0.55 * u, 0.62 * u, 8, Dab::Joint, Dab::JointDark, kn.w);
    if right {
        // a black shoe, long and narrow, and polished
        foot(k, 9.0, 2.9, 1.35, [2.0, 1.5, 2.5], Dab::Shell);
        return;
    }
    // the other is off the desk they read from in a church: a claw, in brass, and it holds on to whatever it stands on
    let toe = ft.on(k.leg().bones[3]);
    square(k, 0, |k| {
        ft.hull(k, [0.0, 2.0, 0.1], &[[1.1, 0.6, 0.7, 0.0, 0.0], [0.3, 1.0, 1.15, 0.0, 0.0], [-0.8, 1.15, 1.35, 0.0, -0.1], [-1.6, 0.7, 0.8, 0.0, -0.2]], 0.46, Dab::Own);
        for (x, z) in [(-1.25f32, -3.6f32), (0.05, -4.5), (1.35, -3.7)] {
            grow(k, &[(ft.p([x * 0.35, 1.7, -0.6]), 0.62 * u), (ft.p([x * 0.75, 1.95, z * 0.46]), 0.60 * u), (ft.p([x, 1.15, z * 0.80]), 0.52 * u), (ft.p([x * 1.05, 0.55, z]), 0.36 * u)], &|_| Vec3::Y, grown(5, 1, 0.95, 0.45, Dab::Own), &|t| if t < 0.6 { ft.w } else { toe.w });
        }
        grow(k, &[(ft.p([0.0, 1.6, 0.7]), 0.58 * u), (ft.p([0.0, 1.5, 1.9]), 0.46 * u), (ft.p([0.1, 0.6, 2.6]), 0.34 * u)], &|_| Vec3::Y, grown(5, 1, 0.95, 0.45, Dab::Own), &|_| ft.w);
    });
    for (x, z) in [(-1.31f32, -3.6f32), (0.05, -4.5), (1.42, -3.7)] { thorn(k, toe.p([x, 0.62, z + 0.1]), toe.p([x * 1.05, 0.02, z - 1.0]), 0.34 * u, Dab::Black, toe.w) }
    thorn(k, ft.p([0.1, 0.62, 2.5]), ft.p([0.1, 0.02, 3.3]), 0.30 * u, Dab::Black, ft.w);
}

/// He writes small, and he has used himself when there was no paper. How dark the ink is at a point, if there is any: lines, words in them, and here and there a
/// word that has been gone over.
fn written_small(seed: u64, x: i32, y: i32) -> Option<f32> {
    let (line, r) = (y.div_euclid(3), y.rem_euclid(3));
    let word = (x + (hash01(seed, &[line as i64, 3]) * 9.0) as i32).div_euclid(5);
    let h = |k: i64| hash01(seed ^ 0x3121, &[line as i64, word as i64, k]);
    let i = (x + (hash01(seed, &[line as i64, 3]) * 9.0) as i32).rem_euclid(5);
    if r != 1 && !(r == 2 && h(2) < 0.10) || i >= 2 + (h(1) * 2.99) as i32 { return None }
    Some(0.55 + 0.45 * hash01(seed, &[x as i64, line as i64, 7]))
}
/// Those he has read to lately. He draws a line through them himself.
const NAMES: [[&str; 7]; 2] = [["TOBIN", "ADA 9", "MARIE", "K 07", "NAN 4", "OTTO", "RUE"], ["IVY 2", "HALB", "SEVEN", "DOLL", "M 311", "LOTTE", ""]];

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let pale = t.shell.mix(Rgb::hex(0xB8A888), 0.46);
    let body = |part: Part, p: Pt| -> Ink {
        let i = enamel(t.shell);
        match part {
            Part::Arm(_) | Part::Leg(_) => written_small(q.seed, p.g, p.y).map_or(i, |d| Ink { c: t.shell.mix(pale, d), ..i }),
            _ => i,
        }
    };
    let tin = |x: u32| ink(x, Stuff::Metal);
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat != Seat::Torso { return None }
        if y < 12 && x < 40 {
            // tin, with a hole in it, and a number
            let (n, x) = (x / 10, x % 10);
            if x == 0 || x == 9 || y == 0 || y == 11 { return Some(tin(0x34312F)) }
            if (4..6).contains(&x) && (2..4).contains(&y) { return Some(tin(0x121114)) }
            if shell::written(["07", "4K", "31", "92"][n as usize], x - 2, y - 5) { return Some(tin(0x1C1A1C)) }
            return Some(tin([0x625E57u32, 0x57544F, 0x6A5529, 0x6C6860][n as usize]));
        }
        if (40..88).contains(&x) {
            let (n, x) = ((x - 40) / 24, (x - 40) % 24);
            let (line, r) = (y / 6, y % 6);
            let paper = |c: u32| Some(ink(c, Stuff::Cloth));
            let name = NAMES[n as usize][line.min(6) as usize];
            if r == 5 { return paper(0xA2977F) }
            if shell::written(name, x - 2, r) { return paper(0x2A2622) }
            if r == 2 && !name.is_empty() && (1..3 + shell::long(name)).contains(&x) { return paper(0x8A2A22) }
            return paper(if !(1..=22).contains(&x) { 0xA89C80 } else { 0xC9BEA4 });
        }
        None
    };
    let cloth = |n: usize, x: i32, y: i32| Some(match (seat, n) {
        (Seat::Head, 1) | (Seat::Torso, 0) => ink(0xD6CBBE, Stuff::Porcelain),
        (Seat::Torso, 1) => ink(0x5A2A22, Stuff::Cloth),
        (Seat::Torso, 3) => ink(0xC4B99E, Stuff::Cloth).lit(if x % 3 == 0 { -0.6 } else { 0.0 }),
        _ => tin(0x80642F).lit(1.2 - y as f32 * 0.16 + if (x * 3 + y) % 7 == 0 { 0.4 } else { 0.0 }),
    });
    coat(c, q, seat, Stuff::Enamel, (0xD6CBBE, Stuff::Porcelain), &body, &pics, &cloth);
}
/// Somebody has pressed their face to the glass from within, and where it touched there is no soot: a forehead with its lines, the bones of the cheeks, two lips. In
/// the sockets, where it did not touch, stands the one flame he has, twice.
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    // (eyes may be wide for two reasons, and it is the brows that say which. When it is only that there is something new, he wipes himself a clean place to see it through)
    let woe = l.slant[0] + l.slant[1] < -0.4 || l.smile < -0.08;
    let keen = if woe { 0.0 } else { (((l.lid[0] + l.lid[1]) * 0.5 - 1.04) * 9.0).clamp(0.0, 1.0) * (1.0 - l.smile.max(0.0)) };
    let l = Look { fear: if woe { l.fear } else { 0.0 }, ..l };
    let soot = Rgb::hex(0x12100F);
    let mut c = dark(m, 0x0E0B0A);
    let n = |x: f32, y: f32, k: u64| tile_value(m.seed ^ k, x, y, 64);
    let (glad, sorry, ire) = (l.smile.max(0.0), (-l.smile).max(0.0), ((l.slant[0] + l.slant[1]) * 0.5).max(0.0));
    let up = (st.brow[0] + st.brow[1]) * 0.5;
    // what it burns like: amber as a rule; white when he is crossed; and low and blue when he is afraid
    let hue = |k: f32| -> Rgb {
        let v = [0x1E0A05u32, 0x5A1E08, 0xAA4A10, 0xE88C24, 0xFFCC6A, 0xFFF6DA].map(Rgb::hex);
        let (k, q) = (k.clamp(0.0, 1.0), k.clamp(0.0, 1.0) * 4.99);
        let warm = v[q as usize].lerp(v[(q as usize + 1).min(5)], q.fract());
        warm.lerp(Rgb::hex(0x060A1E).lerp(Rgb::hex(0x8ABCFF), k), l.fear * 0.85).lerp(Rgb::hex(0xFFF0E0).scale(k), ire * 0.35)
    };
    let beat = 1.0 + 0.09 * (l.clock * 7.3).sin() * (l.clock * 3.1).sin() + 0.05 * (l.clock * 17.0).sin();
    let high = ((0.74 + 0.22 * glad + 0.26 * ire - 0.34 * l.fear - 0.20 * sorry * (1.0 - ire)) * beat * (0.6 + 0.4 * l.lid[0].max(l.lid[1]).min(1.0))).clamp(0.2, 1.2);
    let blob = |x: f32, y: f32, rx: f32, ry: f32| (1.0 - (x / rx).powi(2) - (y / ry).powi(2)).max(0.0).sqrt();
    let half = 9.5 + 3.5 * l.wide + 5.5 * glad + 2.0 * sorry - 3.0 * l.fear;
    let gape = 5.6 * l.open + 2.2 * l.teeth + 3.0 * (glad - 0.45).max(0.0);
    for (x, y) in (0..PLATE as i32).flat_map(|y| (0..FACE).map(move |x| (x, y))) {
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        let grime = n(fx / 5.0, fy / 7.0, 0x5007);
        let rag = n(fx / 1.7, fy / 2.3, 0x5008) - 0.5;
        let (a, i) = ((fx - 26.0).abs(), (fx > 26.0) as usize);
        // ---- what touched: a forehead, brows, a nose, cheeks, a chin. Skin gives, so that all of it is soft but the bones
        let brow = 13.2 - 2.2 * up + 0.030 * (a - 9.0).powi(2) + l.slant[i] * 3.6 * (1.0 - a / 9.5) - glad * 0.6;
        let (bx, by) = (a - 13.2, fy - 27.4 + 2.6 * glad - 0.8 * ire);
        let line = |d: f32| if d.rem_euclid(3.4) < 1.0 { 0.55 } else { 1.0 };
        let k = (0.50 * blob(fx - 26.0, fy - 6.5, 15.0, 7.0) * line(fy + 0.05 * (a - 6.0).powi(2) - 0.8 * up + 40.0))
            .max(0.86 * (1.0 - ((fy - brow) / 2.1).abs()).max(0.0) * (1.0 - ((a - 9.0) / 7.8).powi(4)).max(0.0))
            .max(0.46 * blob(fx - 26.0, fy - 20.0, 2.4, 10.0))
            .max(0.96 * blob(fx - 26.0, fy - 27.4, 4.0, 2.6))
            .max(0.66 * blob(bx * 0.86 - by * 0.5, bx * 0.5 + by * 0.86, 7.2, 4.0))
            .max(0.34 * blob(a - 12.0, fy - 36.0, 5.0, 6.0))
            .max(0.78 * blob(fx - 26.0, fy - 43.4 - 1.4 * l.open, 6.0, 2.8));
        // (two folds, from the wings of the nose down past the corners of the mouth: that is where the years are, and the smile)
        let fold = 4.6 + (fy - 28.0) * (0.62 + 0.55 * glad);
        let k = if !(28.0..36.5 - 4.0 * glad).contains(&fy) { k } else if (a - fold).abs() < 0.8 { k * 0.2 } else if (a - fold - 1.5).abs() < 0.8 { k.max(0.26 + 0.24 * glad) } else { k };
        let k = if (a - 2.0).abs() < 1.0 && (28.0..30.0).contains(&fy) { 0.0 } else { k };
        // (it was greasy in one place and dry in another; and the glow of it comes through the rest, thinnest in the middle)
        let mut k = (k * (0.40 + 1.15 * grime) + 0.30 * rag * (k > 0.05) as i32 as f32).clamp(0.0, 0.62).max(0.12 * (1.0 - ((fx - 26.0) / 20.0).hypot((fy - 25.0) / 22.0)).max(0.0) * (0.6 + 0.8 * grime));
        // ---- the sockets
        let (dx, dy) = (fx - if i == 0 { 16.2 } else { 35.8 }, fy - 20.4);
        if i == 1 && keen > 0.05 {
            // (with the side of a hand, twice round, and what he took off is lying along the edge of it)
            let e = (dx / 10.6).hypot((dy + 0.4) / 9.4) + 0.10 * rag;
            if e < keen { k = 0.40 + 0.26 * (1.0 - e) + if ((e * 5.0 + dy.atan2(dx) * 0.32).rem_euclid(1.0) - 0.5).abs() < 0.10 { -0.16 } else { 0.0 } } else if e < keen + 0.13 { k = 0.02 }
        }
        let size = if i == 1 { 1.0 + 0.55 * keen } else { 1.0 - 0.12 * keen };
        let (dx, dy) = (dx / size, dy / size);
        let hole = (dx / 7.4).hypot(dy / 5.6) + if i == 1 { 0.45 * keen } else { 0.0 };
        if hole < 1.0 {
            k *= (hole * 1.4 - 0.5).clamp(0.0, 1.0);
            if l.gone(m) != i as i32 {
                match slit(&l, i, dx / 6.6, dy / 5.0, 2.0) {
                    Some(d) => {
                        let (px, py) = (dx - l.gaze[0] * 2.8 + (l.clock * 5.0 + fy * 0.6).sin() * 0.35, dy + l.gaze[1] * 2.2);
                        let t = (4.4 - py) / (9.4 * (0.45 + 0.6 * high));
                        let wide = if !(0.0..=1.0).contains(&t) { 0.0 } else if t < 0.3 { 1.0 + 4.6 * t } else { 2.4 * (1.0 - ((t - 0.3) / 0.7).powf(1.5)) };
                        k = k.max(if px.abs() < wide * 0.6 { 1.0 } else if px.abs() < wide { 0.82 } else { 0.10 + 0.34 * (1.0 - (px / 5.4).hypot(py / 5.4)).max(0.0) + 0.6 * d.min(0.08) });
                    }
                    // (a lid that is down touches the glass as well)
                    None if l.lid[i] < 0.75 && dy > -4.6 && dy < 3.6 => k = k.max((0.26 + 0.30 * grime) * (1.0 - hole * 0.6) + if (dy - 1.8 + 0.05 * dx * dx).abs() < 0.8 { 0.26 } else { 0.0 }),
                    None => {}
                }
            }
        }
        // ---- the mouth: two lips, and what there is between them
        let u = (fx - 26.0) / half;
        if u.abs() < 1.06 {
            let line = 36.0 + bend(&l, u) * 6.4 + 1.3 * u * (1.0 - glad) - glad * 0.8;
            let gap = gape * (1.0 - u.abs().powf(2.4)).max(0.0);
            let (top, low) = (fy - (line - gap * 0.42), fy - (line + gap * 0.58));
            let thick = 1.75 * (1.0 - 0.6 * u.abs().powi(3)) * if gape > 2.0 { 0.72 } else { 1.0 };
            if top > 0.35 && low < -0.35 {
                // teeth, pressed flat
                let tooth = (x + 2).rem_euclid(4) != 0 && gape > 1.4 && (gape < 4.6 || top < 2.7 || low > -2.0);
                k = if tooth { (0.86 - 0.42 * u.abs()) * (0.7 + 0.5 * grime) } else { 0.03 };
            } else if (-thick..=0.35).contains(&top) || (-0.35..thick * 1.15).contains(&low) {
                k = k.max((0.68 - 0.24 * u.abs() + 0.3 * rag) * (0.7 + 0.5 * grime));
                if gape < 0.8 && top.abs() < 0.55 { k = 0.05 }
            }
        }
        let k = k * (0.74 + 0.26 * high);
        if l.on { light(&mut c, x, y, hue(k), soot, if k < 0.02 { 0.0 } else { l.power.max(0.30) }) } else { c.set(x, y, soot.lerp(Rgb::hex(0x4A453F), k * 0.8)) }
    }
    // when he weeps it runs through the soot, and there is light in every track of it
    if l.tears > 0.05 && l.on {
        for (i, x) in [12i32, 18, 34, 39].into_iter().enumerate() {
            let q = (l.clock * 0.3 + i as f32 * 0.37).fract();
            for j in 0..(5.0 + 14.0 * l.tears * (0.5 + 0.5 * q)) as i32 { light(&mut c, x + (m.h(i as i64, j as i64 / 4) * 1.6) as i32, 25 + j, hue(0.66), soot, l.power) }
        }
    }
    // the inside of the shade, and the back of the glass
    for (x, y) in (PLATE as i32..FACE).flat_map(|y| (0..FACE).map(move |x| (x, y))) {
        let v = (y as f32 + 0.5 - PLATE) / 6.0;
        let k = if x < 26 { (0.80 - 0.62 * v) * (0.86 + 0.2 * m.h(x as i64 / 3, y as i64)) } else { 0.03 + 0.42 * (n(x as f32 / 2.0, y as f32 / 1.6, 0x33) - 0.5).max(0.0) };
        light(&mut c, x, y, hue(k * high.min(1.1)), if x < 26 { Rgb::hex(0x55514C) } else { soot }, if l.on { l.power.max(0.35) } else { 0.0 });
    }
    visage::wear(&mut c, m, st, true);
    c
}
