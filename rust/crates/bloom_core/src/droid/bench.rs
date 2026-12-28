//! More of the bench: what the working classes have in common. A nandroid hides how she is put together; these do not:
//! black drums across every joint, pleated rubber where a body has to bend, letters put on with a stencil, slots to
//! breathe through, square hands and flat feet.
//!
//! Whoever draws one of them takes these first and makes something of his own only where the model is different from
//! all others: that is what makes an arm of one works look right on the shoulder of another's.

use super::book::Badge;
use super::kit::*;
use super::shell;
use crate::body::mesh::*;
use crate::body::skeleton::B;
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

impl Kit<'_> {
    /// Four corners in turn, looking along `out` whichever way round they were said.
    pub fn flat(&mut self, p: [Vec3; 4], uv: [Vec2; 4], out: Vec3, w: W, c: [u8; 4]) {
        let v = [0, 1, 2, 3].map(|i| V { p: p[i], uv: uv[i], w, c });
        if (p[2] - p[0]).cross(p[3] - p[1]).dot(out) >= 0.0 { self.b.quad(v[0], v[1], v[2], v[3]) } else { self.b.quad(v[3], v[2], v[1], v[0]) }
    }

    /// A joint one can see working: a black drum across the limb, a bright plate on either end of it, and the pin that goes
    /// through. For elbows, knees, hips, shoulders and necks: `axis` is what it turns about, `long` how wide it is all told.
    pub fn knuckle(&mut self, c: Vec3, axis: Vec3, r: f32, long: f32, w: W) {
        let (a, k) = (axis.normalize_or(Vec3::X), self.k);
        self.hub(c, a, r, long * 0.86, 10, Dab::Rubber, Dab::Black, w);
        for s in [1.0f32, -1.0] {
            let e = a * s * long;
            self.cone(c + e * 0.50, c + e * 0.43, r * 0.82, r * 0.98, 10, Dab::JointDark, Dab::JointDark, w);
            self.hub(c + e * 0.50 + a * s * 0.04 * k, a, r * 0.30, 0.16 * k, 6, Dab::Joint, Dab::Joint, w);
        }
    }

    /// Pleated rubber from `a` to `b` with so many pleats to it: a waist, a neck, the sleeve over a ram. `w` says what
    /// carries it at each height, 0 at `a` .. 1 at `b`.
    pub fn bellows(&mut self, a: Vec3, b: Vec3, r: f32, deep: f32, pleats: usize, w: &dyn Fn(f32) -> W) {
        const N: usize = 10;
        let q = along(a - b);
        let uv = self.dab(Dab::Rubber);
        let m = pleats * 2;
        let ring = |i: usize| -> [Vec3; N] {
            let t = i as f32 / m as f32;
            let r = if i % 2 == 1 { r } else { r - deep };
            std::array::from_fn(|j| { let g = (j as f32 + 0.5) / N as f32 * TAU; a.lerp(b, t) + q * Vec3::new(g.sin() * r, 0.0, -g.cos() * r) })
        };
        for i in 0..m {
            let (p, o) = (ring(i), ring(i + 1));
            let (ta, tb) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
            // (the upper side of a pleat has the light, the under side has none)
            let c = if i % 2 == 0 { [255; 4] } else { [150, 150, 154, 255] };
            for j in 0..N {
                let e = (j + 1) % N;
                let v = |p: Vec3, x: f32, y: f32, t: f32| V { p, uv: uv + Vec2::new(x, y), w: w(t), c };
                let (x, y) = ((j % 5) as f32 * 1.3, (i % 3) as f32 * 2.0);
                self.b.quad(v(p[e], x + 1.3, y, ta), v(o[e], x + 1.3, y + 1.6, tb), v(o[j], x, y + 1.6, tb), v(p[j], x, y, ta));
            }
        }
    }

    /// What is drawn in squares on a flat place: the middle of it at `c`, `right` and `up` as whoever reads it has them,
    /// `px` the side of a square. `ink` says what is there, nothing or a dab. It is cut out and laid on, so that it stays
    /// sharp however near one comes; and an old one has lost some of itself.
    #[allow(clippy::too_many_arguments)]
    pub fn cutout(&mut self, c: Vec3, right: Vec3, up: Vec3, px: f32, (wide, high): (i32, i32), ink: &dyn Fn(i32, i32) -> Option<Dab>, w: W) {
        let (r, u) = (right.normalize_or(Vec3::X), up.normalize_or(Vec3::Y));
        let out = r.cross(u);
        let gone = (shell::age(&self.l) - 0.8).max(0.0) * 0.075;
        let mut there = vec![None; (wide * high) as usize];
        for y in 0..high {
            for x in 0..wide {
                there[(y * wide + x) as usize] = ink(x, y).filter(|_| self.r.f32() >= gone);
            }
        }
        for y in 0..high {
            let mut x = 0;
            while x < wide {
                let d = there[(y * wide + x) as usize];
                let from = x;
                while x < wide && there[(y * wide + x) as usize] == d {
                    x += 1;
                }
                let Some(d) = d else { continue };
                let at = |x: i32, y: i32| c + r * ((x as f32 - wide as f32 * 0.5) * px) + u * ((high as f32 * 0.5 - y as f32) * px) + out * 0.03 * self.k;
                let uv = self.dab(d);
                let s = |a: f32, b: f32| uv + Vec2::new(1.0 + a * 0.7, 1.0 + (y % 5) as f32 + b * 0.7);
                self.flat([at(from, y), at(from, y + 1), at(x, y + 1), at(x, y)], [s(0.0, 0.0), s(0.0, 1.0), s(1.0, 1.0), s(1.0, 0.0)], out, w, WHITE);
            }
        }
    }
    /// Letters and figures, put on with a stencil: `high` is the height of a letter.
    #[allow(clippy::too_many_arguments)]
    pub fn stencil(&mut self, s: &str, c: Vec3, right: Vec3, up: Vec3, high: f32, d: Dab, w: W) {
        self.cutout(c, right, up, high / 5.0, (shell::long(s), 5), &|x, y| shell::written(s, x, y).then_some(d), w);
    }
    /// A number of its own, `digits` long: every casting has one, and not two are the same.
    pub fn serial(&self, digits: u32) -> String {
        format!("{:0w$}", crate::rng::splitmix(self.l.seed as u64 ^ 0x5E71) % 10u64.pow(digits), w = digits as usize)
    }
    /// A badge, `wide` across: a star, a bolt, a cup, whatever `shell::badge` knows how to draw.
    #[allow(clippy::too_many_arguments)]
    pub fn emblem(&mut self, b: Badge, c: Vec3, right: Vec3, up: Vec3, wide: f32, d: Dab, light: Dab, w: W) {
        let seed = self.l.seed;
        self.cutout(c, right, up, wide / 7.0, (7, 7), &|x, y| match shell::badge(b, seed, x, y) { 0 => None, 1 => Some(d), _ => Some(light) }, w);
    }
    /// So many slots one above the other, to breathe through: `right` and `up` as for a stencil.
    #[allow(clippy::too_many_arguments)]
    pub fn slots(&mut self, c: Vec3, right: Vec3, up: Vec3, wide: f32, high: f32, n: usize, d: Dab, w: W) {
        let (r, u) = (right.normalize_or(Vec3::X), up.normalize_or(Vec3::Y));
        let q = Quat::from_mat3(&Mat3::from_cols(r, u, r.cross(u)));
        let step = high / n as f32;
        for i in 0..n {
            self.plate(c + u * (high * 0.5 - step * (i as f32 + 0.5)), Vec3::new(wide, step * 0.52, 0.10 * self.k), q, d, w);
        }
    }

    /// A square hand, for whoever has to hold a shovel: a block, four fingers of three more, and a thumb. `back`: a plate
    /// over the knuckles, of another colour. The palm faces the body, as an arm hangs.
    pub fn grip(&mut self, wrist: Vec3, long: f32, skin: Dab, back: Option<Dab>) {
        let [_, _, _, ha, fi, th] = B::arm(self.side());
        // (a left hand on the right has its thumb behind)
        let (side, fore) = (self.side(), self.side() * self.made());
        let g = long / 4.35;
        let c = wrist - Vec3::Y * 1.10 * g;
        self.block(c, Vec3::new(1.30, 1.90, 2.55) * g, Quat::IDENTITY, 0.26 * g, skin, W::one(ha));
        if let Some(d) = back {
            self.block(c + Vec3::new(side * 0.66, 0.12, 0.0) * g, Vec3::new(0.30, 1.42, 2.10) * g, Quat::IDENTITY, 0.12 * g, d, W::one(ha));
        }
        for i in 0..4 {
            let z = (-0.93 + 0.62 * i as f32) * g * fore;
            let (mut y, mut x) = (wrist.y - 2.06 * g, wrist.x);
            for (j, l) in [0.86f32, 0.76, 0.60].into_iter().enumerate() {
                let l = l * g * if i == 3 { 0.86 } else { 1.0 };
                let lean = -side * [0.06, 0.24, 0.44][j];
                self.block(Vec3::new(x + lean * l * 0.5, y - l * 0.5, z), Vec3::new(0.62 - 0.05 * j as f32, l * 0.90 / g, 0.55) * g, Quat::from_rotation_z(-lean), 0.10 * g, skin, W::one(fi));
                x += lean * l;
                y -= l;
            }
        }
        let b = Vec3::new(wrist.x - side * 0.30 * g, wrist.y - 0.86 * g, -1.26 * g * fore);
        let d = Vec3::new(-side * 0.22, -0.84, -0.50 * fore).normalize();
        for (i, l) in [0.96f32, 0.74].into_iter().enumerate() {
            let at = b + d * [0.40f32, 1.26][i] * g;
            self.block(at, Vec3::new(0.62, l, 0.62) * g, along(-d), 0.11 * g, skin, W::one(th));
        }
    }

    /// A flat foot on a black sole, with the ankle standing on it. `long` and `wide` are the whole of it, `high` the back of
    /// it, and it slopes down to the toe.
    pub fn sole(&mut self, long: f32, wide: f32, high: f32, top: Dab) {
        let l = self.leg();
        let k = self.k;
        let [_, sh, ft, toe] = l.bones;
        let c = Vec3::new(l.ankle.x, l.sole, 0.0);
        let z0 = self.rest.at(toe).z;
        let on = |p: Vec3| W::mix(ft, toe, ((z0 - p.z) / (1.2 * k) + 0.5).clamp(0.0, 1.0));
        let lie = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        // slices from the heel to the toe: how far back, half as wide, the top of it and the bottom
        let cut = |z: f32, w: f32, top: f32, low: f32| [z * long, w * wide * 0.5, (top - low) * 0.5, 0.0, -(top + low) * 0.5];
        self.hull(c, lie, &[cut(0.30, 0.86, high * 0.92, 0.34 * k), cut(0.22, 0.94, high, 0.34 * k), cut(-0.12, 0.96, high * 0.86, 0.34 * k), cut(-0.46, 1.0, high * 0.42, 0.34 * k), cut(-0.66, 0.84, high * 0.26, 0.34 * k)], 0.30, top, &on);
        self.hull(c, lie, &[cut(0.33, 0.94, 0.40 * k, 0.0), cut(-0.50, 1.10, 0.40 * k, 0.0), cut(-0.70, 0.92, 0.40 * k, 0.0)], 0.40, Dab::Black, &on);
        self.hub(l.ankle, Vec3::Y, 0.80 * k, 1.5 * k, 8, Dab::Rubber, Dab::Black, W::one(ft));
        self.hub(l.ankle + Vec3::Y * 0.7 * k, Vec3::Y, 0.62 * k, 1.2 * k, 8, Dab::Joint, Dab::JointDark, W::one(sh));
    }

    /// A lamp in a bright ring, let into something and looking along `out`.
    pub fn lamp(&mut self, c: Vec3, out: Vec3, r: f32, w: W) {
        let o = out.normalize_or(Vec3::NEG_Z);
        let k = self.k;
        self.hub(c + o * 0.10 * k, o, r, 0.34 * k, 10, Dab::JointDark, Dab::JointDark, w);
        self.hub(c + o * 0.26 * k, o, r * 0.74, 0.16 * k, 8, Dab::Glow, Dab::Glow, w);
    }
    /// A row of bolts from one place to another.
    pub fn bolts(&mut self, a: Vec3, b: Vec3, n: usize, out: Vec3, r: f32, d: Dab, w: W) {
        for i in 0..n {
            self.bolt(a.lerp(b, if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 }), out, r, d, w);
        }
    }
    /// A box section: square, with so little off the corners that it could cut one (a share of the smaller half).
    pub fn boxy(&self, q: crate::body::shape::Sec, corner: f32) -> crate::body::shape::Sec {
        Kit::cast(q, corner, 0.0)
    }
}
