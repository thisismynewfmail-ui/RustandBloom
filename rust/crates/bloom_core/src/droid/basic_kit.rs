//! What twenty basic humanoids are drawn with, and none of them owns: a place on a body with its own right and up, so that
//! a slot, a number or a row of keys is said in the same few words wherever it goes; castings with their edges broken; a
//! pot of white that can be tinted to any colour; and the living face laid on whatever a head has for one.

use super::book::Badge;
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::Seat;
use crate::body::face::FACE;
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::{self, Layer, Part, Tx};
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::rng::hash01;
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// ---------------------------------------------------------------- where on a body something is

/// A place on something that can be looked at: its middle, what is right and up for whoever looks, what carries it, and
/// how long one unit of the drawing is there. `x` goes to the right of whoever looks, `y` up, `z` toward them.
#[derive(Clone, Copy)]
pub struct Spot {
    pub c: Vec3,
    pub r: Vec3,
    pub u: Vec3,
    pub w: W,
    pub e: f32,
}
/// Of a trunk or a limb: which of its four sides.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Side { Front, Out, Back, In }

/// The cross-section of a part as the body it is on has it.
pub fn sec(k: &Kit, p: Part, r: f32) -> Sec {
    match p { Part::Torso | Part::Skirt => k.s.torso(r), Part::Leg(_) => k.s.leg(k.side(), r), Part::Arm(_) => k.s.arm(k.side(), r), Part::Neck => k.s.neck(r), _ => k.s.head(r) }
}
impl Spot {
    /// The middle of one side of a cross-section.
    pub fn on(q: &Sec, s: Side, side: f32, w: B, e: f32) -> Spot {
        let zm = (q.hb - q.hf) * 0.5 + q.cz;
        let (c, r) = match s {
            Side::Front => (Vec3::new(q.cx, q.y, q.cz - q.hf - q.bu), Vec3::NEG_X),
            Side::Back => (Vec3::new(q.cx, q.y, q.cz + q.hb + q.bu), Vec3::X),
            Side::Out => (Vec3::new(q.cx + side * (q.hw + q.bu), q.y, zm), Vec3::new(0.0, 0.0, -side)),
            Side::In => (Vec3::new(q.cx - side * (q.hw + q.bu), q.y, zm), Vec3::new(0.0, 0.0, side)),
        };
        Spot { c, r, u: Vec3::Y, w: W::one(w), e }
    }
    /// Toward whoever looks.
    pub fn o(&self) -> Vec3 {
        self.r.cross(self.u)
    }
    pub fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.c + (self.r * x + self.u * y + self.o() * z) * self.e
    }
    pub fn q(&self) -> Quat {
        Quat::from_mat3(&Mat3::from_cols(self.r, self.u, self.o()))
    }
    pub fn go(&self, x: f32, y: f32, z: f32) -> Spot {
        Spot { c: self.at(x, y, z), ..*self }
    }
    /// Turned in its own plane, against the clock.
    pub fn turn(&self, deg: f32) -> Spot {
        let q = Quat::from_axis_angle(self.o(), deg.to_radians());
        Spot { r: q * self.r, u: q * self.u, ..*self }
    }
    /// Leant back from whoever looks, by so many degrees: a desk and not a wall.
    pub fn lean(&self, deg: f32) -> Spot {
        let q = Quat::from_axis_angle(self.r, -deg.to_radians());
        Spot { u: q * self.u, ..*self }
    }
    /// Turned away about the upright: a wing of something.
    pub fn yaw(&self, deg: f32) -> Spot {
        let q = Quat::from_axis_angle(self.u, deg.to_radians());
        Spot { r: q * self.r, ..*self }
    }

    // ---- what can be put there. `[x, y, w, h]` is the middle of a thing and how wide and high it is
    /// A single flat piece, no thicker than paint.
    pub fn tile(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], z: f32, d: Dab) {
        self.tint(k, [x, y, w, h], z, d, WHITE);
    }
    /// The same darkened or coloured.
    pub fn tint(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], z: f32, d: Dab, c: [u8; 4]) {
        let uv = k.dab(d);
        let (sx, sy) = ((w * self.e).clamp(0.3, 6.4), (h * self.e).clamp(0.3, 6.4));
        let p = [(-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)].map(|(a, b): (f32, f32)| self.at(x + a * w * 0.5, y + b * h * 0.5, z));
        let t = [(0.0, 0.0), (0.0, sy), (sx, sy), (sx, 0.0)].map(|(a, b)| uv + Vec2::new(0.2 + a, 0.2 + b));
        k.flat(p, t, self.o(), self.w, c);
    }
    /// A flat piece cut from the pot of white, and coloured.
    pub fn tint_pot(&self, k: &mut Kit, r: [f32; 4], z: f32, c: [u8; 4]) {
        let n = k.b.v.len();
        self.tile(k, r, z, Dab::ShellLight);
        paint_over(k, n, Dab::ShellLight, c);
    }
    /// One side of a hood: a board on edge at `x`, from the height `y[0]` where it stands `out` off to `y[1]` where it does not.
    pub fn side_wing(&self, k: &mut Kit, x: f32, y: [f32; 2], thick: f32, out: f32, d: Dab) {
        let s = Spot { c: self.at(x, 0.0, 0.0), r: self.o(), u: self.u, w: self.w, e: self.e };
        s.prism(k, &[[-0.1, y[1]], [0.3, y[1]], [out, y[0] - 0.4], [out, y[0]], [-0.1, y[0]]], -thick * 0.5, thick * 0.5, d);
    }
    /// A plain box from `z0` to `z1` out.
    pub fn slab(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], z0: f32, z1: f32, d: Dab) {
        k.plate(self.at(x, y, (z0 + z1) * 0.5), Vec3::new(w, h, (z1 - z0).abs()) * self.e, self.q(), d, self.w);
    }
    /// A plate that stands `t` off it, its corners cut by `ch` (a share of the smaller half) and its rim broken.
    pub fn pad(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], t: f32, ch: f32, d: Dab) {
        let rim = (t * 0.55).min(0.32).min(w.min(h) * 0.2);
        self.cake(k, [x, y], &[[t, w * 0.5 - rim, h * 0.5 - rim], [t - rim, w * 0.5, h * 0.5], [-0.12, w * 0.5, h * 0.5]], ch, d);
    }
    /// Slices of something that comes toward whoever looks, from the nearest back: how far out, half as wide, half as high.
    /// (The back of it is not drawn: there is always something behind it.)
    pub fn cake(&self, k: &mut Kit, [x, y]: [f32; 2], p: &[[f32; 3]], ch: f32, d: Dab) {
        let uv = k.dab(d) + Vec2::splat(0.25);
        let ring = |q: &[f32; 3]| -> [Vec2; 8] {
            let [_, a, b] = *q;
            let c = a.min(b) * ch;
            [(a - c, -b), (a, -b + c), (a, b - c), (a - c, b), (-a + c, b), (-a, b - c), (-a, -b + c), (-a + c, -b)].map(|(x, y)| Vec2::new(x, y))
        };
        let m = |q: Vec2, z: f32, t: Vec2| V { p: self.at(x + q.x, y + q.y, z), uv: uv + t, w: self.w, c: WHITE };
        // the near face of it, with the whole of the dab laid over it and no more
        let (r, half) = (ring(&p[0]), Vec2::new(p[0][1], p[0][2]).max(Vec2::splat(0.01)));
        let size = (half * 2.0 * self.e).min(Vec2::splat(6.4));
        let f = |i: usize| m(r[i], p[0][0], Vec2::new((r[i].x / half.x * 0.5 + 0.5) * size.x, (0.5 - r[i].y / half.y * 0.5) * size.y));
        for [a, b, c, e] in [[7usize, 0, 1, 6], [6, 1, 2, 5], [5, 2, 3, 4]] {
            k.b.quad(f(a), f(b), f(c), f(e));
        }
        let mut deep = 0.0f32;
        for q in p.windows(2) {
            let (n, g) = (ring(&q[0]), ring(&q[1]));
            let step = ((q[0][0] - q[1][0]).abs().max((q[0][1] - q[1][1]).abs()) * self.e).clamp(0.2, 3.0);
            let (v0, v1) = (deep.min(6.0), (deep + step).min(6.4));
            for i in 0..8 {
                let j = (i + 1) % 8;
                let long = ((g[i] - g[j]).length() * self.e).min(6.4);
                k.b.quad(m(n[i], q[0][0], Vec2::new(0.0, v0)), m(g[i], q[1][0], Vec2::new(0.0, v1)), m(g[j], q[1][0], Vec2::new(long, v1)), m(n[j], q[0][0], Vec2::new(long, v0)));
            }
            deep += step;
        }
    }
    /// A flat piece of a round thing: from one bearing to another, in degrees from straight up and with the clock.
    #[allow(clippy::too_many_arguments)]
    pub fn pie(&self, k: &mut Kit, [x, y]: [f32; 2], [r0, r1]: [f32; 2], [a0, a1]: [f32; 2], z: f32, d: Dab, c: [u8; 4]) {
        let n = (((a1 - a0).abs() / 22.5).ceil() as usize).max(1);
        let uv = k.dab(d);
        let at = |r: f32, i: usize| { let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians(); (self.at(x + a.sin() * r, y + a.cos() * r, z), uv + Vec2::new(3.4 + a.sin() * r / r1 * 2.8, 3.4 - a.cos() * r / r1 * 2.8)) };
        for i in 0..n {
            let v = [at(r1, i + 1), at(r1, i), at(r0, i), at(r0, i + 1)];
            k.flat(v.map(|v| v.0), v.map(|v| v.1), self.o(), self.w, c);
        }
    }
    /// A disc in quarters, two black and two not: what a camera can find in a picture of something going very fast.
    pub fn target(&self, k: &mut Kit, x: f32, y: f32, r: f32, z: f32, d: Dab) {
        for (i, a) in [0.0f32, 90.0, 180.0, 270.0].into_iter().enumerate() {
            self.pie(k, [x, y], [0.0, r], [a, a + 90.0], z, if i % 2 == 0 { Dab::Black } else { d }, WHITE);
        }
        self.pie(k, [x, y], [r, r * 1.13], [0.0, 360.0], z, Dab::Black, WHITE);
    }
    /// Marks to count by, five to a bundle: so many bundles across and so many down.
    pub fn tally(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], (across, down): (usize, usize), d: Dab) {
        let (dx, dy) = (w / across as f32, h / down as f32);
        for j in 0..down {
            for i in 0..across {
                let o = self.go(x - w * 0.5 + dx * (i as f32 + 0.5), y + h * 0.5 - dy * (j as f32 + 0.5), 0.0).turn((k.r.f32() - 0.5) * 9.0);
                if gone(k, 900 + (j * across + i) as i64, 2.0, 0.3) { continue }
                for n in 0..4 {
                    let up = (k.r.f32() - 0.5) * dy * 0.10;
                    o.tile(k, [dx * (-0.30 + 0.17 * n as f32), up, dx * 0.075, dy * 0.66], 0.03, d);
                }
                o.turn(-52.0).tile(k, [0.0, 0.0, dx * 0.08, dy * 0.96], 0.045, d);
            }
        }
    }
    /// A place let into it: a frame `f` wide standing `t` off, and the dark inside.
    pub fn well(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], f: f32, t: f32, rim: Dab, floor: Dab) {
        self.tile(k, [x, y, w, h], 0.03, floor);
        for s in [-1.0f32, 1.0] {
            self.slab(k, [x, y + s * (h + f) * 0.5, w + 2.0 * f, f], -0.06, t, rim);
            self.slab(k, [x + s * (w + f) * 0.5, y, f, h], -0.06, t, rim);
        }
    }
    /// So many slits, one above the other. `share` of the height is slit.
    pub fn slits(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], n: usize, d: Dab) {
        let step = h / n as f32;
        for i in 0..n {
            // (some have been bent to over the years)
            if gone(k, 700 + i as i64 + (x * 7.0) as i64, 2.0, 0.34) { continue }
            self.tile(k, [x, y + h * 0.5 - step * (i as f32 + 0.5), w, step * 0.55], 0.03, d);
        }
    }
    /// The same standing off it, for whoever looks along it.
    pub fn louvres(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], n: usize, back: Dab, d: Dab) {
        self.tile(k, [x, y, w, h], 0.03, back);
        let step = h / n as f32;
        let q = self.q() * rx(24.0);
        for i in 0..n {
            k.plate(self.at(x, y + h * 0.5 - step * (i as f32 + 0.5), 0.10), Vec3::new(w, step * 0.5, 0.16) * self.e, q, d, self.w);
        }
    }
    /// A place where the outside of it has gone, for what has no paper-thin shell to lose: dark, stepped at the edge as rust
    /// is, with a bar and a wire in it. Only old ones have any; `tag` tells one from another.
    pub fn hole(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], tag: i64) {
        if !gone(k, tag, 1.9, 0.44) {
            return;
        }
        const N: [i32; 2] = [6, 5];
        let (a, b) = (w / N[0] as f32, h / N[1] as f32);
        for j in 0..N[1] {
            // (a row at a time, so that it is few pieces)
            let edge = |k: &Kit, s: i64| { let v = crate::rng::hash01(k.l.seed as u64, &[tag, j as i64, s]); if j == 0 || j == N[1] - 1 { 1.0 + 1.6 * v } else { 1.5 * v } };
            let (l, r) = (edge(k, 1).floor(), edge(k, 2).floor());
            let (x0, x1) = (x - w * 0.5 + l * a, x + w * 0.5 - r * a);
            self.tile(k, [(x0 + x1) * 0.5, y - h * 0.5 + (j as f32 + 0.5) * b, x1 - x0, b * 1.01], 0.025, Dab::Black);
        }
        self.slab(k, [x + w * 0.10, y, w * 0.10, h * 0.70], 0.0, 0.05, Dab::Rust);
        self.slab(k, [x, y - h * 0.12, w * 0.66, h * 0.09], 0.0, 0.07, Dab::JointDark);
        let w0 = self.w;
        k.cable(&[self.at(x - w * 0.24, y + h * 0.24, 0.0), self.at(x - w * 0.10, y + h * 0.02, 0.35), self.at(x + w * 0.02, y - h * 0.26, 0.42), self.at(x + w * 0.22, y - h * 0.30, 0.0)], 0.15 * self.e, tag as usize % 4, &|_| w0);
    }
    pub fn text(&self, k: &mut Kit, s: &str, x: f32, y: f32, high: f32, d: Dab) {
        k.stencil(s, self.at(x, y, 0.0), self.r, self.u, high * self.e, d, self.w);
    }
    /// Letters in a colour that is not one of the sixteen.
    pub fn tint_text(&self, k: &mut Kit, s: &str, [x, y]: [f32; 2], high: f32, c: u32) {
        in_colour(k, c, |k| self.text(k, s, x, y, high, Dab::ShellLight));
    }
    pub fn mark(&self, k: &mut Kit, b: Badge, x: f32, y: f32, wide: f32, d: Dab, light: Dab) {
        k.emblem(b, self.at(x, y, 0.0), self.r, self.u, wide * self.e, d, light, self.w);
    }
    /// A drawing in letters: one row after another, and what each letter is laid on in.
    #[allow(clippy::too_many_arguments)]
    pub fn drawn(&self, k: &mut Kit, rows: &[&str], x: f32, y: f32, px: f32, ink: &dyn Fn(u8) -> Option<Dab>) {
        let wide = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
        k.cutout(self.at(x, y, 0.0), self.r, self.u, px * self.e, (wide, rows.len() as i32), &|i, j| rows[j as usize].as_bytes().get(i as usize).and_then(|c| ink(*c)), self.w);
    }
    /// A short round thing that sticks out: a knob, a hub, a button.
    pub fn knob(&self, k: &mut Kit, x: f32, y: f32, r: f32, z0: f32, z1: f32, n: usize, d: Dab, cap: Dab) {
        k.cone(self.at(x, y, z1), self.at(x, y, z0), r * self.e, r * self.e, n, d, cap, self.w);
    }
    /// The same with a different width at its near end.
    #[allow(clippy::too_many_arguments)]
    pub fn cup(&self, k: &mut Kit, x: f32, y: f32, [r0, r1]: [f32; 2], [z0, z1]: [f32; 2], n: usize, d: Dab, cap: Dab) {
        k.cone(self.at(x, y, z1), self.at(x, y, z0), r1 * self.e, r0 * self.e, n, d, cap, self.w);
    }
    pub fn lamp(&self, k: &mut Kit, x: f32, y: f32, r: f32) {
        k.lamp(self.at(x, y, 0.0), self.o(), r * self.e, self.w);
    }
    pub fn bolt(&self, k: &mut Kit, x: f32, y: f32, r: f32, d: Dab) {
        k.bolt(self.at(x, y, 0.0), self.o(), r * self.e, d, self.w);
    }
    /// One in each corner of a rectangle.
    pub fn corners(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], r: f32, d: Dab) {
        for (i, (a, b)) in [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].into_iter().enumerate() {
            if !gone(k, 640 + i as i64 + (y * 3.0) as i64, 1.4, 0.25) {
                self.bolt(k, x + a * w * 0.5, y + b * h * 0.5, r, d);
            }
        }
    }
    /// A strip from one point of it to another, `wide` across, standing from `z0` to `z1`.
    pub fn bar(&self, k: &mut Kit, a: [f32; 2], b: [f32; 2], wide: f32, z0: f32, z1: f32, d: Dab) {
        let (p, q) = (self.at(a[0], a[1], (z0 + z1) * 0.5), self.at(b[0], b[1], (z0 + z1) * 0.5));
        k.plate((p + q) * 0.5, Vec3::new(wide * self.e, (p - q).length(), (z1 - z0) * self.e), facing(p - q, self.o()), d, self.w);
    }
    /// A bar one can take hold of, on two feet: `r` thick, standing `z` off, from one point to another.
    pub fn grab(&self, k: &mut Kit, a: [f32; 2], b: [f32; 2], r: f32, z: f32, d: Dab) {
        let (p, q) = (self.at(a[0], a[1], z), self.at(b[0], b[1], z));
        let r = r * self.e;
        k.rod(self.at(a[0], a[1], -0.1), p, r, d, self.w);
        k.rod(self.at(b[0], b[1], -0.1), q, r, d, self.w);
        let over = (p - q).normalize_or(Vec3::Y) * r * 0.6;
        k.rod(p + over, q - over, r, d, self.w);
    }
    /// A small light of the part's other colour, or what is left of one.
    pub fn light(&self, k: &mut Kit, r: [f32; 4], z: f32) {
        if gone(k, 610 + (r[0] * 5.0 + r[1] * 11.0) as i64, 2.4, 0.4) { self.tile(k, r, z, Dab::Black) } else { self.pic(k, r, [POT, 0, 4, 4], z) }
    }
    /// A flat shape cut out and stood off it from `z0` to `z1`: its corners in turn, against the clock as one looks at them,
    /// and none of them pointing inward.
    pub fn prism(&self, k: &mut Kit, p: &[[f32; 2]], z0: f32, z1: f32, d: Dab) {
        let n = p.len();
        let uv = k.dab(d);
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for q in p {
            (lo, hi) = (lo.min(Vec2::from(*q)), hi.max(Vec2::from(*q)));
        }
        let span = (hi - lo).max(Vec2::splat(0.01));
        let size = (span * self.e).min(Vec2::splat(6.4));
        let flat = |q: Vec2, z: f32| V { p: self.at(q.x, q.y, z), uv: uv + Vec2::new((q.x - lo.x) / span.x * size.x, (hi.y - q.y) / span.y * size.y) + 0.2, w: self.w, c: WHITE };
        let mid = p.iter().map(|q| Vec2::from(*q)).sum::<Vec2>() / n as f32;
        for i in (0..n).step_by(2) {
            let (a, b, c) = (Vec2::from(p[i]), Vec2::from(p[(i + 1) % n]), Vec2::from(p[(i + 2).min(n) % n]));
            k.b.quad(flat(mid, z1), flat(a, z1), flat(b, z1), flat(c, z1));
            k.b.quad(flat(mid, z0), flat(c, z0), flat(b, z0), flat(a, z0));
        }
        let deep = ((z1 - z0) * self.e).clamp(0.3, 6.4);
        for i in 0..n {
            let (a, b) = (Vec2::from(p[i]), Vec2::from(p[(i + 1) % n]));
            let long = ((a - b).length() * self.e).min(6.4);
            let m = |q: Vec2, z: f32, x: f32, y: f32| V { p: self.at(q.x, q.y, z), uv: uv + Vec2::new(0.2 + x, 0.2 + y), w: self.w, c: WHITE };
            k.b.quad(m(a, z1, 0.0, 0.0), m(a, z0, 0.0, deep), m(b, z0, long, deep), m(b, z1, long, 0.0));
        }
    }
    /// What has been painted on the part's own sheet, `[sx, sy, sw, sh]` of its points, laid on here.
    pub fn pic(&self, k: &mut Kit, [x, y, w, h]: [f32; 4], [sx, sy, sw, sh]: [i32; 4], z: f32) {
        let (ox, oy, ..) = sheet(k.seat);
        let f = shell::FINE as f32;
        let t = |a: f32, b: f32| Vec2::new(ox as f32 + (sx as f32 + a) / f, oy as f32 + (sy as f32 + b) / f);
        let (e, sw, sh) = (0.04, sw as f32, sh as f32);
        let p = [(-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)].map(|(a, b): (f32, f32)| self.at(x + a * w * 0.5, y + b * h * 0.5, z));
        k.flat(p, [t(e, e), t(e, sh - e), t(sw - e, sh - e), t(sw - e, e)], self.o(), self.w, WHITE);
    }
}

// ---------------------------------------------------------------- what age has taken

/// Is a small thing no longer there? From `from` on (0 new .. 5 finished), `each` more likely with every grade.
pub fn gone(k: &Kit, tag: i64, from: f32, each: f32) -> bool {
    hash01(k.l.seed as u64 ^ 0x60E5, &[tag, k.l.seat as i64]) < (shell::age(&k.l) - from).max(0.0) * each
}
/// Is there still enough of it for its ends to be closed?
pub fn whole(k: &Kit) -> bool {
    shell::age(&k.l) < 3.3
}

// ---------------------------------------------------------------- castings

/// What a casting is closed with above and below.
pub const ENDS: [Dab; 2] = [Dab::ShellLight, Dab::ShellDark];
pub const ENDS2: [Dab; 2] = [Dab::Second, Dab::SecondDark];
/// Square, with so much off its corners: a share of the smaller half.
pub fn sq(corner: f32) -> impl Fn(Sec, f32) -> Sec {
    move |q, _| Kit::cast(q, corner, 0.0)
}
/// A length of a limb or a trunk in one piece, its ends drawn in by `end` and closed. `cut` gives the cross-section at a
/// row, from the body's own. What is hard does not bend: all of it goes with `w`, unless a shirt has to lie on it.
pub fn casting(k: &mut Kit, p: Part, (r0, r1): (f32, f32), end: f32, w: B, lids: [Dab; 2], cut: &dyn Fn(Sec, f32) -> Sec) {
    let u = k.k;
    let t = |r: f32| if r < r0 + 0.01 || r > r1 - 0.01 { -end * u } else { 0.0 };
    let n = k.b.v.len();
    k.shell_of(p, r0, r1, &t, cut);
    if !(k.clad.chest && matches!(p, Part::Torso)) {
        k.b.v[n..].iter_mut().for_each(|v| v.w = W::one(w));
    }
    if whole(k) {
        k.lid_of(&cut(sec(k, p, r0), r0), -end * u, true, lids[0], W::one(w));
        k.lid_of(&cut(sec(k, p, r1), r1), -end * u, false, lids[1], W::one(w));
    }
}
/// The row of a part that lies at a height.
pub fn row_at(k: &Kit, p: Part, y: f32) -> f32 {
    let top = match p { Part::Torso => 20.0, Part::Leg(_) => 26.0, Part::Arm(_) => 20.0, Part::Neck => 4.0, _ => 13.0 };
    let (mut a, mut b) = (0.0f32, top);
    for _ in 0..18 {
        let m = (a + b) * 0.5;
        if sec(k, p, m).y > y { a = m } else { b = m }
    }
    (a + b) * 0.5
}
/// A line of colour right round something at a cross-section.
pub fn stripe(k: &mut Kit, q: &Sec, t: f32, high: f32, c: [u8; 4], w: B) {
    let n = k.b.v.len();
    k.band(q, t, high, Dab::ShellLight, W::one(w));
    paint_over(k, n, Dab::ShellLight, c);
}

/// White, to be tinted: every part keeps a pot of it in the corner of its own sheet.
pub const POT: i32 = 8;
/// Everything added since `from` that was cut from `d` is cut from the pot instead, and tinted.
pub fn paint_over(k: &mut Kit, from: usize, d: Dab, c: [u8; 4]) {
    let at = k.dab(d);
    let (ox, oy, ..) = sheet(k.seat);
    let pot = Vec2::new(ox as f32 + 0.3, oy as f32 + 0.3);
    for v in &mut k.b.v[from..] {
        let q = v.uv - at;
        if (-0.6..7.4).contains(&q.x) && (-0.6..7.4).contains(&q.y) {
            v.uv = pot + (q + Vec2::splat(0.5)).clamp(Vec2::ZERO, Vec2::splat(7.4)) * 0.44;
            v.c = [(v.c[0] as u16 * c[0] as u16 / 255) as u8, (v.c[1] as u16 * c[1] as u16 / 255) as u8, (v.c[2] as u16 * c[2] as u16 / 255) as u8, 255];
        }
    }
}
/// A colour as a vertex has it.
pub const fn col(v: u32) -> [u8; 4] {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]
}
/// Draw something in a colour that is not one of the sixteen: `f` cuts it from `Dab::ShellLight`.
pub fn in_colour(k: &mut Kit, c: u32, f: impl FnOnce(&mut Kit)) {
    let n = k.b.v.len();
    f(k);
    paint_over(k, n, Dab::ShellLight, col(c));
}
impl Kit<'_> {
    /// A button that stands up on something.
    pub fn knob_up(&mut self, c: Vec3, r: f32, high: f32, d: Dab, w: W) {
        self.cone(c + Vec3::Y * high, c - Vec3::Y * high * 0.2, r * 0.82, r, 8, d, d, w);
    }
}
/// Move everything added since `from`: a drum that was turned upright is laid on its side.
pub fn moved(k: &mut Kit, from: usize, f: impl Fn(Vec3) -> Vec3) {
    k.b.v[from..].iter_mut().for_each(|v| v.p = f(v.p));
}

// ---------------------------------------------------------------- heads

/// A head by its own measure: one unit is a texel of a body fifty-three high, `o` where its chin is.
#[derive(Clone, Copy)]
pub struct Skull {
    pub o: Vec3,
    pub e: f32,
}
pub const HEAD: W = W([(B::Head as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);
impl Skull {
    pub fn of(k: &Kit) -> Skull {
        let e = match k.m.build.mould { Some(m) => k.s.head_h / (m.head[1] * k.m.build.head[1]), None => k.hk() };
        Skull { o: Vec3::new(0.0, k.s.chin, -0.25 * e), e }
    }
    /// The same one, drawn smaller. (Its mould has to say so too, for hats)
    pub fn by(self, f: f32) -> Skull {
        Skull { e: self.e * f, ..self }
    }
    pub fn p(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.o + Vec3::new(x, y, z) * self.e
    }
    /// The front of it, `z` in front of the middle; whoever looks has their own right and up.
    pub fn front(&self, y: f32, z: f32) -> Spot {
        Spot { c: self.p(0.0, y, -z), r: Vec3::NEG_X, u: Vec3::Y, w: HEAD, e: self.e }
    }
    pub fn back(&self, y: f32, z: f32) -> Spot {
        Spot { c: self.p(0.0, y, z), r: Vec3::X, u: Vec3::Y, w: HEAD, e: self.e }
    }
    pub fn side(&self, side: f32, x: f32, y: f32, z: f32) -> Spot {
        Spot { c: self.p(side * x, y, z), r: Vec3::new(0.0, 0.0, -side), u: Vec3::Y, w: HEAD, e: self.e }
    }
    pub fn top(&self, y: f32, z: f32) -> Spot {
        Spot { c: self.p(0.0, y, z), r: Vec3::NEG_X, u: Vec3::Z, w: HEAD, e: self.e }
    }
    /// Its case, in slices from the crown down: how high, half as wide, how deep in front and behind. It carries the picture
    /// of `Part::Head`; `corner` is cut off its edges (a share of the smaller half), `swell` how much its faces bulge.
    /// `hole` leaves a window in the front of it, from one height down to another, for `mask`; and if it is `true` the
    /// window goes round both corners.
    pub fn case(&self, k: &mut Kit, p: &[[f32; 4]], corner: f32, swell: f32, hole: Option<(f32, f32, bool)>) {
        let e = self.e;
        let uv = Layer::Skin.uv(paint::HEAD);
        let (hi, lo) = (p[0][0], p[p.len() - 1][0]);
        let row = |i: usize| (hi - p[i][0]) / (hi - lo).max(0.01) * 12.98;
        let cut = |i: usize, t: f32| {
            let [y, w, f, b] = p[i];
            let m = w.min((f + b) * 0.5);
            Sec { y: self.o.y + (y - t) * e, cx: 0.0, cz: self.o.z, hw: (w - t) * e, hf: (f - t) * e, hb: (b - t) * e, ch: m * corner * e, bu: m * swell * e }
        };
        let at: Vec<f32> = (0..p.len()).map(row).collect();
        let near = |r: f32| (0..p.len()).min_by(|a, b| (row(*a) - r).abs().total_cmp(&(row(*b) - r).abs())).unwrap_or(0);
        let high = move |r: f32| hi - r / 12.98 * (hi - lo);
        let keep = move |i: usize, r: f32| hole.is_none_or(|(a, b, round)| high(r) > a || high(r) < b || !(i < 2 || round && (i == 2 || i == 11)));
        k.b.loft(&at, &|r| cut(near(r), 0.0), &|_| 0.0, &|_, _| HEAD, uv, Some(&keep));
        if shell::open(&k.l) {
            let n = k.b.v.len();
            k.b.loft(&at, &|r| cut(near(r), 0.16), &|_| 0.0, &|_, _| HEAD, uv, Some(&keep));
            k.b.v[n..].iter_mut().for_each(|v| v.c = [36, 33, 32, 255]);
        }
        let v = |q: (i32, i32)| Vec2::new(q.0 as f32, q.1 as f32);
        k.b.cap(&cut(0, 0.0), 0.0, true, HEAD, v(paint::HEAD_TOP), Vec2::splat(13.0));
        k.b.cap(&cut(p.len() - 1, 0.0), 0.0, false, HEAD, v(paint::HEAD_BOT), Vec2::splat(13.0));
    }
    /// The living picture on the front of such a case, where `hole` left room for it: `[px, py, pw, ph]` of its texels over
    /// `wide` units across, seen from straight in front.
    #[allow(clippy::too_many_arguments)]
    pub fn mask(&self, k: &mut Kit, p: &[[f32; 4]], corner: f32, swell: f32, (a, b, round): (f32, f32, bool), wide: f32, [px, py, pw, ph]: [f32; 4]) {
        let e = self.e;
        let ring = |i: usize| {
            let [y, w, f, b] = p[i];
            let m = w.min((f + b) * 0.5);
            Sec { y: self.o.y + y * e, cx: 0.0, cz: self.o.z, hw: w * e, hf: f * e, hb: b * e, ch: m * corner * e, bu: m * swell * e }.ring(0.0)
        };
        let n = FACE as f32 - 0.05;
        let v = |q: Vec3| V { p: q, uv: Vec2::new((px + (0.5 - q.x / e / wide) * pw).clamp(0.05, n), (py + (a - (q.y - self.o.y) / e) / (a - b) * ph).clamp(0.05, n)), w: HEAD, c: WHITE };
        for i in 0..p.len() - 1 {
            if (p[i][0] + p[i + 1][0]) * 0.5 > a || (p[i][0] + p[i + 1][0]) * 0.5 < b {
                continue;
            }
            let (t, l) = (ring(i), ring(i + 1));
            for j in if round { &[11usize, 0, 1, 2][..] } else { &[0usize, 1][..] } {
                let q = (j + 1) % 12;
                k.f.quad(v(t[*j]), v(l[*j]), v(l[q]), v(t[q]));
            }
        }
    }
    /// The collar that goes over a neck: every head has one, or it could not be told from a hat.
    pub fn collar(&self, k: &mut Kit, r: f32, high: f32, d: Dab) {
        let e = self.e;
        let c = Vec3::new(0.0, self.o.y, 0.30 * e);
        k.hull(c, Quat::IDENTITY, &[[high * 0.5 * e, r * 0.90 * e, r * 0.90 * e, 0.0, 0.0], [high * 0.2 * e, r * e, r * e, 0.0, 0.0], [-high * 0.6 * e, r * e, r * e, 0.0, 0.0], [-high * e, r * 0.86 * e, r * 0.86 * e, 0.0, 0.0]], 0.5, d, &|_| HEAD);
        // and under it what it is plugged in by: anybody sees that who has picked one up
        let s = Spot { c: c - Vec3::Y * (high + 0.02) * e, r: Vec3::X, u: Vec3::Z, w: HEAD, e };
        s.pie(k, [0.0, 0.0], [0.0, r * 0.66], [0.0, 360.0], 0.02, Dab::Black, WHITE);
        s.pie(k, [0.0, 0.0], [r * 0.66, r * 0.76], [0.0, 360.0], 0.03, Dab::Joint, WHITE);
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU;
            s.tile(k, [a.sin() * r * 0.42, a.cos() * r * 0.42, r * 0.16, r * 0.16], 0.05, Dab::Trim);
        }
        s.tile(k, [0.0, 0.0, r * 0.22, r * 0.22], 0.05, Dab::Joint);
    }
}

/// A part of the living picture, `[x, y, w, h]` of its texels, on a rectangle that bulges `deep` toward whoever looks.
pub fn tube(k: &mut Kit, s: &Spot, [x, y, w, h]: [f32; 4], deep: f32, n: usize, [px, py, pw, ph]: [f32; 4]) {
    let at = |i: usize, j: usize| {
        let (a, b) = (i as f32 / n as f32 * 2.0 - 1.0, 1.0 - j as f32 / n as f32 * 2.0);
        s.at(x + a * w * 0.5, y + b * h * 0.5, deep * (1.0 - a * a) * (1.0 - b * b).max(0.0).sqrt())
    };
    for i in 0..n {
        for j in 0..n {
            let m = |i: usize, j: usize| V { p: at(i, j), uv: Vec2::new(px + pw * i as f32 / n as f32, py + ph * j as f32 / n as f32), w: s.w, c: WHITE };
            k.f.quad(m(i, j), m(i, j + 1), m(i + 1, j + 1), m(i + 1, j));
        }
    }
}
/// The same on something round, or oval: `r` its half width and half height, `[cx, cy, rx, ry]` the piece of the picture.
/// `n` an even number of sides.
pub fn lens(k: &mut Kit, s: &Spot, [x, y]: [f32; 2], r: [f32; 2], deep: f32, n: usize, [cx, cy, rx, ry]: [f32; 4]) {
    const Q: [f32; 4] = [1.0, 0.72, 0.38, 0.0];
    let m = |i: usize, j: usize| {
        let (q, t) = (Q[i], (j as f32 + 0.5) / n as f32 * TAU);
        let (a, b) = (t.sin() * q, t.cos() * q);
        V { p: s.at(x + a * r[0], y + b * r[1], deep * (1.0 - q * q)), uv: Vec2::new((cx + a * rx).clamp(0.02, FACE as f32 - 0.02), (cy - b * ry).clamp(0.02, FACE as f32 - 0.02)), w: s.w, c: WHITE }
    };
    for i in 0..Q.len() - 1 {
        if i + 2 < Q.len() {
            for j in 0..n {
                k.f.quad(m(i, j + 1), m(i, j), m(i + 1, j), m(i + 1, j + 1));
            }
        } else {
            for j in (0..n).step_by(2) {
                k.f.quad(m(i + 1, j), m(i, j + 2), m(i, j + 1), m(i, j));
            }
        }
    }
}

// ---------------------------------------------------------------- necks, arms, legs that most of them share

/// Pleated rubber between two heights of a trunk, `a` above `b`, bending as it goes.
pub fn stalk(k: &mut Kit, a: f32, b: f32, z: f32, r: f32, deep: f32, n: usize) {
    let (p, c) = (k.rest.at(B::Pelvis).y, k.rest.at(B::Chest).y);
    k.bellows(Vec3::new(0.0, a, z), Vec3::new(0.0, b, z), r * k.k, deep * k.k, n, &move |t| W::mix(B::Pelvis, B::Chest, ((a + (b - a) * t - p) / (c - p).max(0.1)).clamp(0.0, 1.0)));
}
/// How far up a neck has to go to reach whatever head stands on it.
pub fn nape(k: &Kit) -> (f32, f32) {
    (k.s.shoulder - 0.5 * k.k, k.s.chin + 0.35 * k.k)
}
/// What shows where nothing is fitted: neck, arms, legs.
pub fn sockets(k: &mut Kit, neck: f32, arm: f32, leg: f32) {
    let u = k.k;
    if k.bare[0] {
        k.socket(Vec3::new(0.0, k.s.chin + 0.2 * u, 0.30 * u), Vec3::Y, neck * u, W::one(B::Neck));
    }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        if k.bare[1 + i] {
            let y = k.s.arm_at(side).joint;
            let q = k.s.torso(row_at(k, Part::Torso, y));
            k.socket(Vec3::new(side * (q.hw - 0.1 * u), y, 0.0), Vec3::X * side, arm * u, W::one(B::Chest));
        }
        if k.bare[3 + i] {
            let q = k.s.torso(19.2);
            k.socket(Vec3::new(side * k.s.leg_at(side).x, q.y, 0.0), Vec3::NEG_Y, leg * u, W::one(B::Pelvis));
        }
    }
}

/// What a limb turns about.
#[derive(Clone, Copy)]
pub enum Turn {
    /// a black drum across it: how thick, how wide
    Drum(f32, f32),
    /// pleated rubber over whatever there is: how thick, how deep the pleats are, how many
    Sleeve(f32, f32, usize),
    /// a ball
    Ball(f32, Dab),
    /// a narrow drum with a cover on the outside of it: how thick, how wide, how large the cover, and what of
    Disc(f32, f32, f32, Dab),
    Nothing,
}
/// An arm or a leg, but for what is only its own: from which row to which its two lengths go, how they are cut, and what
/// is at the top of it and in the middle.
#[derive(Clone, Copy)]
pub struct Limbs {
    pub up: (f32, f32),
    pub low: (f32, f32),
    pub corner: f32,
    pub swell: f32,
    pub end: f32,
    pub top: Turn,
    pub mid: Turn,
    pub works: Works,
}
impl Limbs {
    pub fn cut(&self, q: Sec) -> Sec {
        Kit::cast(q, self.corner, self.swell)
    }
    /// The place on one side of it at a row.
    pub fn on(&self, k: &Kit, r: f32, s: Side) -> Spot {
        let side = k.side();
        let (p, w) = if k.seat.arm() { (Part::Arm(side as i8), if r < 9.6 { B::arm(side)[1] } else { B::arm(side)[2] }) } else { (Part::Leg(side as i8), if r < 12.5 { B::leg(side)[0] } else { B::leg(side)[1] }) };
        Spot::on(&self.cut(sec(k, p, r)), s, side, w, k.k)
    }
    /// Both lengths of it, and the joints.
    pub fn draw(&self, k: &mut Kit) {
        let (u, side, arm) = (k.k, k.side(), k.seat.arm());
        let p = if arm { Part::Arm(side as i8) } else { Part::Leg(side as i8) };
        if shell::open(&k.l) {
            if arm { k.arm_frame(self.works) } else { k.leg_frame(self.works) }
        }
        let (a, b, top, mid, low) = if arm {
            let l = k.arm();
            (l.upper[1], l.upper[2], l.shoulder, l.elbow, l.wrist)
        } else {
            let l = k.leg();
            let x = |r: f32| k.s.leg(side, r).cx;
            (l.bones[0], l.bones[1], Vec3::new(x(1.0), l.hip.y - 0.15 * u, 0.0), Vec3::new(x(12.5), l.knee.y, 0.0), Vec3::new(x(24.0), l.ankle.y, 0.0))
        };
        // (what is inside, where one length does not quite reach the other)
        let q = sec(k, p, if arm { 9.6 } else { 12.5 });
        let r = q.hw.min(q.hf) * 0.46;
        k.rod(top, mid, r, Dab::JointDark, W::one(a));
        k.rod(mid, low, r, Dab::JointDark, W::one(b));
        for (t, c, w) in [(self.top, top, a), (self.mid, mid, b)] {
            match t {
                Turn::Drum(r, long) => k.knuckle(c, Vec3::X, r * u, long * u, W::one(w)),
                Turn::Ball(r, d) => k.ball(c, Vec3::splat(r * u), d, W::one(w)),
                Turn::Disc(r, long, cover, d) => {
                    k.hub(c, Vec3::X, r * u, long * u, 10, Dab::Rubber, Dab::Black, W::one(w));
                    // (it would wear a hole in a sleeve)
                    if if arm { k.clad.sleeve > 9 } else { k.clad.legs > 11 } { continue }
                    let e = c + Vec3::X * side * long * 0.5 * u;
                    k.cone(e + Vec3::X * side * 0.34 * u, e - Vec3::X * side * 0.10 * u, cover * 0.80 * u, cover * u, 12, d, d, W::one(w));
                    k.hub(e + Vec3::X * side * 0.38 * u, Vec3::X, cover * 0.30 * u, 0.16 * u, 8, Dab::JointDark, Dab::Joint, W::one(w));
                }
                Turn::Sleeve(r, deep, n) => {
                    let (from, to) = if c == top { (sec(k, p, 0.6), sec(k, p, self.up.0 + 0.4)) } else { (sec(k, p, self.up.1 - 0.3), sec(k, p, self.low.0 + 0.3)) };
                    let v = |q: &Sec| Vec3::new(q.cx, q.y, q.cz + (q.hb - q.hf) * 0.5);
                    let bend = move |t: f32| if c == top { W::one(a) } else { W::mix(a, b, (t - 0.34) / 0.32) };
                    k.bellows(v(&from), v(&to), r * u, deep * u, n, &bend);
                }
                Turn::Nothing => {}
            }
        }
        let cut = |q: Sec, _: f32| self.cut(q);
        casting(k, p, self.up, self.end, a, ENDS, &cut);
        casting(k, p, self.low, self.end, b, ENDS, &cut);
    }
}

// ---------------------------------------------------------------- what is in a head

/// What holds a head up from inside, when there is little left of the outside: a post, a bar at each end of it, and wires
/// that nobody has tied up again. From how high to how high, how far back, and how long the bars are.
pub fn core(k: &mut Kit, s: &Skull, [y0, y1]: [f32; 2], z: f32, wide: f32) {
    let e = s.e;
    for i in 0..5 {
        let y = y0 + (y1 - y0) * (i as f32 + 0.5) / 5.0;
        let (r, d) = if i % 2 == 0 { (0.95, Dab::JointDark) } else { (0.55, Dab::Black) };
        k.hub(s.p(0.0, y, z), Vec3::Y, r * e, (y1 - y0) * 0.19 * e, 8, d, Dab::Joint, HEAD);
    }
    k.block(s.p(0.0, y1 - 0.2, z), Vec3::new(wide, 0.55, 1.5) * e, Quat::IDENTITY, 0.14 * e, Dab::Rust, HEAD);
    k.block(s.p(0.0, y0 + 0.2, z), Vec3::new(wide * 0.86, 0.50, 1.9) * e, Quat::IDENTITY, 0.14 * e, Dab::Rust, HEAD);
    for (x, q, c) in [(-1.0f32, 0.7f32, 0usize), (1.0, 0.8, 1), (0.5, -0.9, 3)] {
        k.cable(&[s.p(x * wide * 0.36, y1 - 0.4, z + q), s.p(x * wide * 0.48, y0 + (y1 - y0) * 0.6, z + q * 1.5), s.p(x * wide * 0.22, y0 + (y1 - y0) * 0.25, z + q * 1.7), s.p(x * 0.5, y0, z + q * 0.6)], 0.17 * e, c, &|_| HEAD);
    }
}
/// A picture tube, lying on its back: how high, how wide its glass is, where it begins and how long it is. There is a board
/// under it with what drove it.
pub fn picture_tube(k: &mut Kit, s: &Skull, y: f32, r: f32, [z0, z1]: [f32; 2]) {
    let e = s.e;
    let long = z1 - z0;
    let to = |t: f32| (-(z0 + long * t) * e, 0.0f32).0;
    let p = [(to(0.0), r * e), (to(0.10), r * e), (to(0.50), r * 0.36 * e), (to(0.58), r * 0.20 * e), (to(1.0), r * 0.20 * e)];
    k.lathe(s.p(0.0, y, 0.0), rx(-90.0), &p, 10, Dab::JointDark, HEAD);
    // copper wound about the neck of it, that pulled the dot from side to side
    in_colour(k, 0xA8683C, |k| k.lathe(s.p(0.0, y, 0.0), rx(-90.0), &[(to(0.42), r * 0.52 * e), (to(0.46), r * 0.60 * e), (to(0.60), r * 0.42 * e), (to(0.62), r * 0.22 * e)], 10, Dab::ShellLight, HEAD));
    k.hub(s.p(0.0, y, z1), Vec3::Z, r * 0.30 * e, 0.5 * e, 8, Dab::Black, Dab::Trim, HEAD);
    in_colour(k, 0x3E6A48, |k| k.plate(s.p(0.0, y - r * 0.98, z0 + long * 0.55), Vec3::new(r * 1.7, 0.18, long * 0.72) * e, Quat::IDENTITY, Dab::ShellLight, HEAD));
    for (x, z, h, d) in [(-0.6f32, 0.40f32, 1.1f32, Dab::Black), (0.55, 0.36, 0.7, Dab::Trim), (0.35, 0.70, 1.3, Dab::Joint), (-0.35, 0.74, 0.8, Dab::JointDark), (0.0, 0.62, 0.5, Dab::Rust)] {
        k.hub(s.p(x * r, y - r * 0.98 + h * 0.5, z0 + long * z), Vec3::Y, 0.38 * e, h * e, 6, d, d, HEAD);
    }
    k.cable(&[s.p(0.0, y, z1 + 0.2), s.p(1.0, y - 0.2, z1 + 0.5), s.p(1.5, y - r * 0.6, z0 + long * 0.7), s.p(0.8, y - r * 1.0, z0 + long * 0.5)], 0.17 * e, 0, &|_| HEAD);
}

// ---------------------------------------------------------------- feet

/// A foot as the bench makes them, and an ankle that goes into it however far above it it stands.
pub fn shoe(k: &mut Kit, high: f32, top: Dab) {
    let (l, u) = (k.leg(), k.k);
    k.sole(l.foot, l.wide, high * u, top);
    k.hub(Vec3::new(l.ankle.x, l.sole + (high - 0.05) * u, l.ankle.z), Vec3::Y, 0.80 * u, 1.0 * u, 8, Dab::Rubber, Dab::Black, W::one(l.bones[2]));
}
/// A block of a foot with its top cut flat, on a thin black sole that stands out all round it, as the oldest of them have.
pub fn brick(k: &mut Kit, high: f32, top: Dab) {
    let (l, u) = (k.leg(), k.k);
    let [_, sh, ft, toe] = l.bones;
    let (c, z0) = (Vec3::new(l.ankle.x, l.sole, 0.0), k.rest.at(toe).z);
    let on = |p: Vec3| W::mix(ft, toe, ((z0 - p.z) / (1.2 * u) + 0.5).clamp(0.0, 1.0));
    // from the top down: how high, half as wide, half as long, and where its middle is
    let cut = |y: f32, w: f32, z: [f32; 2]| [y, w * l.wide, (z[0] - z[1]) * 0.5 * l.foot, 0.0, (z[0] + z[1]) * 0.5 * l.foot];
    k.hull(c, Quat::IDENTITY, &[cut(high * u, 0.36, [0.24, -0.28]), cut((high - 0.16) * u, 0.40, [0.27, -0.33]), cut(0.62 * u, 0.48, [0.31, -0.60]), cut(0.26 * u, 0.49, [0.32, -0.63])], 0.20, top, &on);
    k.hull(c, Quat::IDENTITY, &[cut(0.30 * u, 0.55, [0.36, -0.69]), cut(0.0, 0.55, [0.36, -0.69])], 0.16, Dab::Black, &on);
    k.hub(Vec3::new(l.ankle.x, (l.ankle.y + l.sole + high * u) * 0.5, l.ankle.z), Vec3::Y, 0.78 * u, l.ankle.y - l.sole - high * u + 0.7 * u, 8, Dab::Rubber, Dab::Black, W::one(ft));
    k.hub(l.ankle + Vec3::Y * 0.55 * u, Vec3::Y, 0.86 * u, 0.42 * u, 8, Dab::Joint, Dab::JointDark, W::one(ft));
    k.hub(l.ankle + Vec3::Y * 1.0 * u, Vec3::Y, 0.62 * u, 1.0 * u, 8, Dab::Joint, Dab::JointDark, W::one(sh));
}

// ---------------------------------------------------------------- hands

/// A mitten: a palm, four fingers in one piece with lines between them, bent twice, and a thumb. `skin` and what is in the
/// lines.
pub fn mitten(k: &mut Kit, wrist: Vec3, long: f32, skin: Dab, line: Dab) {
    let [_, _, _, ha, fi, th] = B::arm(k.side());
    let (side, fore) = (k.side(), k.side() * k.made());
    let g = long / 4.35;
    k.block(wrist - Vec3::Y * 1.0 * g, Vec3::new(1.25, 1.9, 2.5) * g, Quat::IDENTITY, 0.30 * g, skin, W::one(ha));
    let (mut x, mut y) = (wrist.x, wrist.y - 1.95 * g);
    for (j, l) in [1.05f32, 0.95].into_iter().enumerate() {
        let lean = -side * [0.12, 0.46][j];
        let c = Vec3::new(x + lean * l * 0.5 * g, y - l * 0.5 * g, 0.0);
        let rot = Quat::from_rotation_z(-lean);
        k.block(c, Vec3::new(1.05 - 0.16 * j as f32, l * 1.02, 2.44 - 0.16 * j as f32) * g, rot, 0.24 * g, skin, W::one(fi));
        for z in [-0.60f32, 0.0, 0.60] {
            k.plate(c + rot * Vec3::new(0.0, 0.0, z * g), Vec3::new(1.09 - 0.16 * j as f32, l * 0.90, 0.09) * g, rot, line, W::one(fi));
        }
        x += lean * l * g;
        y -= l * g;
    }
    let b = Vec3::new(wrist.x - side * 0.20 * g, wrist.y - 0.72 * g, -1.22 * g * fore);
    let d = Vec3::new(-side * 0.16, -0.86, -0.46 * fore).normalize();
    for (i, l) in [0.95f32, 0.70].into_iter().enumerate() {
        k.block(b + d * [0.40f32, 1.20][i] * g, Vec3::new(0.70 - 0.08 * i as f32, l, 0.72 - 0.08 * i as f32) * g, along(-d), 0.16 * g, skin, W::one(th));
    }
}
/// Three curved fingers round a hub: for picking up what is hot, or what is not to be got out of again.
pub fn pincer(k: &mut Kit, wrist: Vec3, long: f32, d: Dab, hub: Dab) {
    let [_, _, _, ha, fi, th] = B::arm(k.side());
    let (side, fore) = (k.side(), k.side() * k.made());
    let g = long / 4.35;
    k.hub(wrist - Vec3::Y * 0.55 * g, Vec3::Y, 1.05 * g, 0.9 * g, 10, hub, hub, W::one(ha));
    k.ball(wrist - Vec3::Y * 1.0 * g, Vec3::splat(0.80 * g), hub, W::one(ha));
    for (a, w) in [(-0.62f32, fi), (0.62, fi), (std::f32::consts::PI, th)] {
        let out = Vec3::new(-side * a.sin() * 0.55, 0.0, a.cos() * fore).normalize();
        let o = wrist - Vec3::Y * 1.0 * g;
        let p = [o + out * 0.55 * g, o + (out * 1.45 - Vec3::Y * 0.75) * g, o + (out * 1.30 - Vec3::Y * 1.95) * g, o + (out * 0.42 - Vec3::Y * 2.75) * g];
        for i in 0..3 {
            let m = (p[i] + p[i + 1]) * 0.5;
            k.block(m, Vec3::new(0.72 - 0.10 * i as f32, 0.0, 0.42) * g + Vec3::Y * (p[i] - p[i + 1]).length() * 1.12, facing(p[i] - p[i + 1], out), 0.12 * g, d, W::one(w));
        }
    }
}

// ---------------------------------------------------------------- paint

/// Where the two small lamps are that every head has beside its pot: red, and green.
pub fn lamps(k: &Kit, i: i32) -> Vec2 {
    let (ox, oy, ..) = sheet(k.seat);
    Vec2::new(ox as f32 + (POT + 4 + i * 4) as f32 * 0.5 + 0.25, oy as f32 + 0.25)
}
/// Everything a part has that is not particular to it: its shells (`f` is told the texel, and what would be there), its
/// sixteen dabs, the pot of white, and beside that a lamp of another colour than its own (`Spot::light`).
pub fn coat(c: &mut Canvas, q: &Coat, seat: Seat, stuff: Stuff, own: (u32, Stuff), lamp: u32, f: &dyn Fn(&Tx, Ink) -> Ink) {
    let base = Ink::new(q.t.shell, stuff);
    let ink = |x: &Tx| f(x, base);
    let sd = seat.side() as i8;
    match seat {
        Seat::Head => {
            q.part(c, Part::Head, &ink);
            // (what its lid and its floor are made of is what the middle of its back is)
            let lid = ink(&Tx { part: Part::Head, face: 2, ux: 4, fw: 13, row: 6, gx: 30, sub: [0, 1] });
            q.crown(c, &|_, _, _| Ink { seam: 9.0, ..lid });
        }
        Seat::Torso => {
            q.part(c, Part::Torso, &ink);
            q.part(c, Part::Neck, &ink);
        }
        Seat::ArmL | Seat::ArmR => {
            q.part(c, Part::Arm(sd), &ink);
            q.part(c, Part::Hand(sd), &ink);
        }
        _ => {
            q.part(c, Part::Leg(sd), &ink);
            q.part(c, Part::Foot(sd), &ink);
        }
    }
    q.dabs(c, seat, stuff, Rgb::hex(own.0));
    q.own(c, seat, Rgb::hex(own.0), own.1);
    q.sheet(c, seat, &|x, y| match x / 4 {
        _ if y >= POT => None,
        0 | 1 => Some(Ink::new(Rgb::hex(0xF4F2EE), Stuff::Enamel).lit(0.6)),
        2 => Some(Ink::new(Rgb::hex(lamp), Stuff::Lamp)),
        3 if seat == Seat::Head => Some(Ink::new(Rgb::hex(0xFF4634), Stuff::Lamp)),
        4 if seat == Seat::Head => Some(Ink::new(Rgb::hex(0x4CF08A), Stuff::Lamp)),
        _ => None,
    });
}
/// How many points down a part one is, and how many round it, two to a texel.
pub fn half(x: &Tx) -> i32 {
    x.row * 2 + x.sub[1]
}
/// How far out from the middle of a face, in texels, by halves.
pub fn off(x: &Tx) -> f32 {
    x.ux as f32 + 0.25 + 0.5 * x.sub[0] as f32 - x.fw as f32 * 0.5
}
