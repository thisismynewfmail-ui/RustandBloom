//! What furniture is put together from: legs, tops, doors, cushions, curtains, candles.
//!
//! The pieces themselves are in the files beside this one, a function to a piece. `plain.rs` has
//! what is in every house, in a form for each class, and `works.rs` those of them that open, run,
//! burn or are used up; `gear.rs` has tools, machines and what stands in the street, `paper.rs` what is written on, `husk.rs`
//! what the Husbandry keeps in its sheds; `purse.rs` and `small.rs` what the poor, the middling and the rich have
//! for the same need; the nine after them what only one people has; `odd.rs` what nobody
//! remembers buying, and `found.rs` what stands where nobody lives. `limbs.rs` has the parts of androids that nobody is using,
//! `heads.rs` whatever has a place in it for one of their heads, and `fitter.rs` what there is in the works where they are made;
//! `mill.rs` what stands about in the works where they are taken apart, and `nest.rs` what comes out of a nest.
//! What each of them is for, and who has it, stands in the table in `world/props.rs`.
//!
//! Lengths are texels, 32 to the metre. A piece stands on y = 0 about its own middle and looks
//! towards -z; behind it, at +z, is the wall. No two faces may lie in one plane, and nothing may
//! hang in the air: the tests at the foot of `world/props.rs` look.

use super::props::{Leg, Look, Motion, Quad, Q_GLOW};
use super::tex;
use crate::color::Rgb;
use glam::{Quat, Vec2, Vec3};

pub(crate) use super::props::{sheer, M, W};

pub mod crown;
pub mod deep;
pub mod fitter;
pub mod found;
pub mod gear;
pub mod grau;
pub mod heads;
pub mod hearth;
pub mod husk;
pub mod kuro;
pub mod limbs;
pub mod metro;
pub mod mill;
pub mod nest;
pub mod odd;
pub mod ossu;
pub mod paper;
pub mod plain;
pub mod purse;
pub mod salt;
pub mod slips;
pub mod small;
pub mod works;
pub mod yuki;

/// Left and right, or front and back.
pub(crate) const LR: [f32; 2] = [-1.0, 1.0];

pub(crate) fn hx(v: u32) -> Rgb {
    Rgb::hex(v)
}

#[allow(clippy::too_many_arguments)]
impl M {
    // ---------------------------------------------------------------- laying it out

    /// A square bar from one point to another.
    pub(crate) fn bar(&mut self, a: [f32; 3], b: [f32; 3], w: f32, t: &str, c: Rgb) {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let l = (b - a).length().max(0.05);
        self.raw((a + b) * 0.5, Vec3::new(w, l, w), Quat::from_rotation_arc(Vec3::Y, (b - a) / l), [t; 3], c);
    }
    /// A round one: a pipe, a log, a barrel on its side.
    pub(crate) fn tube(&mut self, a: [f32; 3], b: [f32; 3], r: f32, end: &str, t: &str, c: Rgb) {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let l = (b - a).length().max(0.05);
        let q = Quat::from_rotation_arc(Vec3::Y, (b - a) / l);
        for (i, (w, d)) in [(2.0, 1.24), (1.24, 2.0), (1.68, 1.68)].into_iter().enumerate() {
            self.raw((a + b) * 0.5, Vec3::new(r * w, l - i as f32 * 0.16, r * d), q, [end, t, t], c);
        }
    }
    /// The same thing at all four corners.
    pub(crate) fn four(&mut self, x: f32, z: f32, mut f: impl FnMut(&mut M, f32, f32)) {
        for q in LR {
            for p in LR {
                f(self, q * x, p * z);
            }
        }
    }
    /// So many things in a ring: where each is, and which way out is, in degrees.
    pub(crate) fn ring(&mut self, n: usize, r: f32, mut f: impl FnMut(&mut M, f32, f32, f32)) {
        for i in 0..n {
            let a = i as f32 / n as f32 * 360.0;
            let (s, c) = a.to_radians().sin_cos();
            f(self, s * r, c * r, a);
        }
    }
    /// So many things side by side across a width: which, and where its middle is.
    pub(crate) fn across(&mut self, n: usize, w: f32, mut f: impl FnMut(&mut M, usize, f32)) {
        for i in 0..n {
            f(self, i, ((i as f32 + 0.5) / n as f32 - 0.5) * w);
        }
    }

    // ---------------------------------------------------------------- flat pictures

    fn card(&mut self, o: Vec3, n: Vec3, r: Vec3, u: Vec3, t: &str, c: Rgb, lit: bool) {
        const E: f32 = 0.999;
        let g = if lit { Q_GLOW } else { 0 };
        self.q.push(Quad { p: [o - r + u, o - r - u, o + r - u, o + r + u], n, uv: [Vec2::ZERO, Vec2::new(0.0, E), Vec2::new(E, E), Vec2::new(E, 0.0)], layer: tex::id(t), tint: [c.0, c.1, c.2], flags: sheer(t) | g });
    }
    /// A whole texture, upright and facing the front. `e` turns it about its middle.
    pub(crate) fn pic(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, e: [f32; 3], t: &str, c: Rgb) {
        let q = Quat::from_euler(glam::EulerRot::YXZ, e[1].to_radians(), e[0].to_radians(), e[2].to_radians());
        self.card(Vec3::new(x, y + h * 0.5, z), q * Vec3::NEG_Z, q * (Vec3::NEG_X * w * 0.5), q * (Vec3::Y * h * 0.5), t, c, false);
    }
    /// One that shines by itself.
    pub(crate) fn lit(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, e: [f32; 3], t: &str, c: Rgb) {
        self.pic(x, y, z, w, h, e, t, c);
        if let Some(q) = self.q.last_mut() {
            q.flags |= Q_GLOW;
        }
    }
    /// A whole texture lying face up.
    pub(crate) fn mat(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32, turn: f32, t: &str, c: Rgb) {
        let q = Quat::from_rotation_y(turn.to_radians());
        self.card(Vec3::new(x, y, z), Vec3::Y, q * (Vec3::NEG_X * w * 0.5), q * (Vec3::Z * d * 0.5), t, c, false);
    }
    /// A picture in its frame, its foot at `y`, its back against `z`.
    pub(crate) fn framed(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, rim: f32, t: &str, frame: &str) {
        for q in LR {
            self.b(x + q * (w * 0.5 - rim * 0.5), y, z - 0.8, rim, h, 1.6, frame);
            self.b(x, y + if q > 0.0 { h - rim } else { 0.0 }, z - 0.7, w - rim * 2.0, rim, 1.4, frame);
        }
        self.b(x, y + rim * 0.5, z - 0.3, w - rim, h - rim, 0.5, "dark_planks");
        self.pic(x, y + rim, z - 0.62, w - rim * 2.0, h - rim * 2.0, [0.0; 3], t, W);
    }

    // ---------------------------------------------------------------- legs and tops

    /// Four legs as these people would have them, and as they can afford them.
    pub(crate) fn legs(&mut self, w: f32, d: f32, h: f32, t: f32) {
        let s = self.s.clone();
        let (x, z) = (w * 0.5 - t * 0.5, d * 0.5 - t * 0.5);
        if s.leg == Leg::Bone {
            return self.four(x, z, |m, x, z| {
                m.r(x, h * 0.5, z, t * 0.8, h * 1.05, t * 0.8, [z.signum() * 9.0, 0.0, x.signum() * 9.0], "bio_bone", W);
                m.b(x + x.signum() * 0.4, 0.0, z + z.signum() * 0.4, t * 1.4, 1.6, t * 1.4, "bio_bone");
            });
        }
        if h < 7.0 {
            return self.feet(x, z, h, t);
        }
        let wood = s.wood;
        match (s.leg, s.tier) {
            // ---- odd sticks, tied, and one of them short
            (Leg::Square | Leg::Turned, 0) => {
                let mut k = 0;
                self.four(x, z, |m, x, z| {
                    k += 1;
                    let lame = x > 0.0 && z > 0.0;
                    let y = if lame { 1.3 } else { 0.0 };
                    let out = |i: i64| (m.s.h(900 + k * 3 + i) - 0.2) * 1.5;
                    let (a, b) = (out(0), out(1));
                    m.bar([x + x.signum() * a, y, z + z.signum() * b], [x, h, z], t * (0.75 + 0.25 * m.s.h(920 + k)), if k % 2 == 0 { "dead_log" } else { wood }, W);
                    if lame {
                        m.b(x + 0.6, 0.0, z + 0.4, t * 1.7, 1.4, t * 1.5, "crate");
                    }
                });
                self.bar([-x, h * 0.46, -z], [x, h * 0.40, -z], 0.8, "rope", W);
                self.b(-x, h * 0.42, -z, t * 1.25, 1.6, t * 1.25, "rope");
            }
            (Leg::Metal, 0) => {
                // whatever was lying behind the shops
                let block = if s.culture == 2 { "concrete" } else { "rust_heavy" };
                for q in LR {
                    self.b(q * (x - 1.4), 0.0, q * 0.7, t * 2.2, h * 0.5 - 0.15, d * 0.72, block);
                    self.b(q * (x - 1.0), h * 0.5, -q * 0.6, t * 2.2, h * 0.5, d * 0.78, block);
                    self.b(q * (x - 1.4), h * 0.12, q * 0.7, t * 2.26, h * 0.24, d * 0.26, "steel_dark");
                }
            }
            (Leg::Low, 0) => {
                for q in LR {
                    self.b(q * x, 0.0, 0.0, t * 0.8, h, d * 0.86, wood);
                }
            }
            (Leg::Sled, 0) => {
                for q in LR {
                    let n = (h / 6.0).round().max(1.0);
                    for i in 0..n as i32 {
                        let k = s.h(930 + i as i64) - 0.5;
                        self.b(q * (x - 1.4) + k, i as f32 * h / n, k * 1.4, t * 2.4, h / n - 0.25, d * 0.74, "clay");
                    }
                }
            }
            // ---- plain and square
            (Leg::Square, 1) => {
                self.four(x, z, |m, x, z| m.b(x, 0.0, z, t, h, t, wood));
                for q in LR {
                    self.b(q * x, h * 0.22, 0.0, t * 0.5, 1.6, d - t * 2.0, wood);
                }
                self.b(0.0, h * 0.22 + 0.1, 0.0, w - t * 1.5, 1.4, 1.6, wood);
            }
            (Leg::Turned, 1) => {
                self.four(x, z, |m, x, z| {
                    m.b(x, h * 0.62, z, t, h * 0.38, t, wood);
                    m.b(x, 0.0, z, t * 0.7, h * 0.62, t * 0.7, wood);
                });
                self.b(0.0, h * 0.74, -z, w - t * 2.0, h * 0.18, t * 0.4, wood);
            }
            (Leg::Metal, 1) => {
                // it folds away
                for q in LR {
                    self.bar([q * x, 0.4, -z], [q * x, h - 0.2, z], t * 0.5, s.metal, W);
                    self.bar([q * (x - 0.9), 0.4, z], [q * (x - 0.9), h - 0.2, -z], t * 0.5, s.metal, W);
                    self.four(x, z, |m, x, z| m.b(x, 0.0, z, t * 0.9, 0.9, t * 0.9, "steel_dark"));
                }
                self.b(0.0, h * 0.5 - 0.5, 0.0, w - t, 1.0, 1.0, s.metal);
            }
            (Leg::Low, 1) => {
                self.four(x, z, |m, x, z| m.b(x, 0.0, z, t * 0.9, h, t * 0.9, wood));
                for q in LR {
                    self.b(q * x, 0.0, 0.0, t * 0.6, 1.2, d - t * 2.0, wood);
                }
            }
            (Leg::Sled, 1) => {
                for q in LR {
                    self.b(q * (x - 1.0), 0.0, 0.0, t * 1.7, h, d * 0.8, wood);
                    self.b(q * (x - 1.0), 0.0, 0.0, t * 2.3, 1.8, d * 0.88, wood);
                }
            }
            // ---- made by somebody who served his time
            (Leg::Square, 2) => {
                self.four(x, z, |m, x, z| {
                    m.b(x, 1.0, z, t * 0.72, h - 1.0, t * 0.72, wood);
                    m.b(x, 0.0, z, t * 1.12, 2.2, t * 1.12, wood);
                    m.b(x, h - 4.4, z, t * 1.06, 4.4, t * 1.06, wood);
                    m.b(x, h * 0.42, z, t * 1.02, 1.4, t * 1.02, wood);
                });
                for q in LR {
                    self.b(q * x, 2.6, 0.0, 1.3, 1.3, d - t * 1.6, wood);
                    self.b(0.0, h - 3.4, q * (z + 0.1), w - t * 2.0, 3.4, 1.0, wood);
                }
                self.b(0.0, 2.7, 0.0, w - t * 1.4, 1.1, 1.3, wood);
            }
            (Leg::Turned, 2) => {
                self.four(x, z, |m, x, z| {
                    m.b(x, 0.0, z, t * 0.72, h, t * 0.72, wood);
                    m.b(x, h * 0.56, z, t * 1.3, h * 0.12, t * 1.3, wood);
                    m.b(x, h * 0.72, z, t * 1.05, h * 0.05, t * 1.05, s.wood2);
                    m.b(x, 0.0, z, t * 1.25, h * 0.10, t * 1.25, wood);
                    m.b(x, h - 3.0, z, t * 1.1, 3.0, t * 1.1, wood);
                });
                for q in LR {
                    self.b(0.0, h - 2.6, q * z, w - t * 2.0, 2.6, 1.0, wood);
                }
            }
            (Leg::Metal, 2) => {
                self.four(x, z, |m, x, z| {
                    m.b(x, 0.5, z, t * 0.5, h - 0.5, t * 0.5, s.metal);
                    m.b(x, 0.0, z, t * 0.8, 0.7, t * 0.8, "steel_dark");
                });
                for q in LR {
                    self.b(q * x, h - 1.4, 0.0, t * 0.4, 1.2, d - t, s.metal);
                    self.b(0.0, h - 1.5, q * z, w - t, 1.2, t * 0.4, s.metal);
                }
            }
            (Leg::Low, 2) => {
                self.four(x, z, |m, x, z| {
                    m.b(x, 0.0, z, t * 0.9, h, t * 0.9, wood);
                    m.b(x - x.signum() * t * 0.4, 0.0, z, t * 1.3, 1.2, t * 1.1, wood);
                });
                for q in LR {
                    self.b(0.0, h - 1.8, q * z, w - t * 1.6, 1.8, 0.8, wood);
                }
            }
            (Leg::Sled, 2) => {
                for q in LR {
                    self.b(q * (x - 0.8), 1.6, 0.0, t * 1.4, h - 3.2, d * 0.74, wood);
                    self.b(q * (x - 0.8), 0.0, 0.0, t * 2.2, 1.6, d * 0.9, s.wood2);
                    self.b(q * (x - 0.8), h - 1.6, 0.0, t * 2.0, 1.6, d * 0.86, s.wood2);
                    self.b(q * (x - 0.8 + t * 0.7), h * 0.28, 0.0, 0.5, h * 0.4, d * 0.3, s.metal);
                }
            }
            // ---- each people's own best, and its best gilded
            _ => self.fine_legs(x, z, h, t),
        }
    }

    fn fine_legs(&mut self, x: f32, z: f32, h: f32, t: f32) {
        let s = self.s.clone();
        let rich = s.tier >= 4;
        let (wood, trim) = (s.wood, s.trim.unwrap_or(s.metal));
        match s.culture {
            1 => self.four(x, z, |m, x, z| {
                // a goat's leg: out at the knee, in at the shin, out at the foot
                let (a, b) = (x.signum(), z.signum());
                m.b(x, h * 0.70, z, t * 1.35, h * 0.30, t * 1.35, wood);
                m.bar([x, h * 0.74, z], [x - a * 1.2, h * 0.30, z - b * 1.2], t * 0.9, wood, W);
                m.bar([x - a * 1.2, h * 0.33, z - b * 1.2], [x + a * 0.4, 0.9, z + b * 0.4], t * 0.68, wood, W);
                m.b(x + a * 0.5, 0.0, z + b * 0.5, t * 1.15, 1.7, t * 1.15, trim);
                m.b(x + a * 0.3, h * 0.80, z + b * 0.3, t * 1.35, h * 0.10, t * 1.35, trim);
                if rich {
                    m.r(x + a * t * 0.62, h * 0.74, z + b * t * 0.62, t * 0.8, t * 0.8, t * 0.8, [45.0, 45.0, 0.0], "gold", W);
                }
            }),
            2 if rich => {
                for q in LR {
                    self.b(q * x, 0.0, 0.0, t, h, z * 2.0 + t, "marble");
                }
                self.b(0.0, h * 0.5, 0.0, x * 2.0 - t, h * 0.16, 1.2, "brass");
            }
            2 => self.four(x, z, |m, x, z| {
                m.bar([x + x.signum() * 0.7, 2.6, z + z.signum() * 0.7], [x - x.signum() * 1.4, h, z - z.signum() * 1.4], t * 0.72, "teak_planks", W);
                m.bar([x + x.signum() * 1.0, 0.0, z + z.signum() * 1.0], [x + x.signum() * 0.7, 2.8, z + z.signum() * 0.7], t * 0.60, "brass", W);
            }),
            3 if rich => {
                // stands on light
                self.b(0.0, 1.4, 0.0, x * 0.9, h - 1.4, z * 0.7, "cladding_black");
                self.glow(0.0, 0.5, 0.0, x * 1.25, 1.0, z * 1.05, "neon_bar_cyan", W);
                self.b(0.0, 0.0, 0.0, x * 1.4, 0.6, z * 1.2, "steel_dark");
                self.glow(0.0, h * 0.6, 0.0, x * 0.93, 0.8, z * 0.74, "neon_bar_pink", W);
            }
            3 => {
                for q in LR {
                    self.r(q * (x - 0.6), h * 0.5, 0.0, t * 0.7, h * 1.02, z * 1.8, [0.0, 0.0, q * 9.0], "cladding_black", W);
                    self.b(q * (x + 1.0), 0.0, 0.0, t * 1.5, 1.2, z * 2.0, "steel_dark");
                }
                self.glow(0.0, h - 1.2, -z * 0.86, x * 1.5, 0.7, 0.7, "neon_bar_cyan", W);
            }
            4 => {
                self.four(x, z, |m, x, z| {
                    m.b(x, 0.0, z, t * 0.95, h, t * 0.95, wood);
                    m.b(x, 0.0, z, t * 1.35, 2.6, t * 1.35, "steel_dark");
                    m.b(x, h * 0.55, z, t * 1.25, 1.4, t * 1.25, if rich { "gold" } else { "steel_dark" });
                });
                // a pointed arch between them
                for p in LR {
                    for q in LR {
                        self.bar([q * (x - t * 0.3), h * 0.52, p * z], [q * 0.3, h - 0.6, p * z], t * 0.55, wood, W);
                    }
                    if rich {
                        self.r(0.0, h - 3.4, p * z, 2.6, 2.6, t * 0.7, [0.0, 0.0, 45.0], "gold", W);
                    }
                }
            }
            5 => self.four(x, z, |m, x, z| {
                let (a, b) = (x.signum(), z.signum());
                m.bar([x - a * 0.8, h, z - b * 0.8], [x + a * 0.5, h * 0.42, z + b * 0.5], t * 0.9, wood, W);
                m.bar([x + a * 0.5, h * 0.5, z + b * 0.5], [x - a * 0.4, 0.6, z - b * 0.4], t * 0.78, wood, W);
                m.b(x - a * 0.5, 0.0, z - b * 0.5, t * 1.3, 1.0, t * 1.3, trim);
                m.b(x - a * 0.6, h - 1.9, z - b * 0.6, t * 1.5, 1.7, t * 1.5, trim);
            }),
            6 => {
                self.four(x, z, |m, x, z| {
                    m.tube([x, 0.6, z], [x, h, z], t * 0.42, trim, trim, W);
                    m.b(x, 0.0, z, t * 1.4, 1.2, t * 1.4, "steel_dark");
                    m.b(x, h - 1.6, z, t * 1.3, 1.6, t * 1.3, "steel_dark");
                    m.b(x, h * 0.42, z, t * 1.15, 1.8, t * 1.15, "steel_dark");
                });
                self.tube([-x, h * 0.45, -z], [x, h * 0.45, -z], t * 0.26, "copper", "copper", W);
                self.wheel([0.0, h * 0.45, -z - 1.2], if rich { 3.0 } else { 2.2 }, 8, 0.8, 0.8, 4, "fruit_red");
            }
            7 => self.four(x, z, |m, x, z| {
                m.b(x, 0.0, z, t * 0.95, h, t * 0.95, wood);
                for i in 0..3 {
                    m.b(x, h * 0.40 + i as f32 * 1.4, z, t * 1.18, 1.2, t * 1.18, "rope");
                }
                m.b(x, 0.0, z, t * 1.25, 2.0, t * 1.25, trim);
                if rich {
                    m.b(x, h - 2.0, z, t * 1.35, 2.0, t * 1.35, trim);
                }
            }),
            8 => self.four(x, z, |m, x, z| {
                // a lion's leg on a drum
                let b = z.signum();
                m.b(x, 0.0, z, t * 1.3, 1.6, t * 1.3, trim);
                m.b(x, 1.6, z - b * 0.2, t * 1.15, 1.6, t * 1.5, trim);
                m.bar([x, 2.6, z], [x, h * 0.55, z - b * 0.9], t * 0.62, wood, W);
                m.bar([x, h * 0.50, z - b * 0.9], [x, h, z], t * 0.92, wood, W);
                m.b(x, h * 0.80, z, t * 1.3, 1.3, t * 1.3, if rich { "zellige" } else { trim });
            }),
            _ => {
                self.four(x, z, |m, x, z| {
                    m.b(x, h * 0.72, z, t, h * 0.28, t, wood);
                    m.b(x, 2.0, z, t * 0.55, h * 0.74, t * 0.55, wood);
                    m.b(x, h * 0.38, z, t * 1.15, h * 0.22, t * 1.15, wood);
                    m.b(x, h * 0.44, z, t * 1.35, h * 0.09, t * 1.35, if rich { "fruit_green" } else { wood });
                    m.b(x, 0.0, z, t * 1.05, 2.4, t * 1.05, wood);
                    m.b(x, h * 0.18, z, t * 0.95, 1.4, t * 0.95, trim);
                });
                for q in LR {
                    self.b(q * x, 2.8, 0.0, 1.4, 1.4, z * 2.0 - t, wood);
                }
                self.b(0.0, 2.9, 0.0, x * 2.0 - t * 0.4, 1.2, 1.6, wood);
                if rich {
                    self.b(0.0, 4.1, 0.0, 2.6, 2.2, 2.6, trim);
                }
            }
        }
    }

    /// What a cupboard or a settee stands on.
    pub(crate) fn feet(&mut self, x: f32, z: f32, h: f32, t: f32) {
        let s = self.s.clone();
        let trim = s.trim.unwrap_or(s.metal);
        match (s.tier, s.culture) {
            (0, _) => {
                let mut k = 0;
                self.four(x, z, |m, x, z| {
                    k += 1;
                    let brick = m.s.h(940 + k) > 0.45;
                    m.b(x, 0.0, z, t * 1.5, h, t * if brick { 1.1 } else { 1.5 }, if brick { "red_brick" } else { "crate" });
                });
            }
            (_, 5) => {
                for q in LR {
                    self.b(q * x, 0.0, 0.0, t, h, z * 2.0 + t, s.wood);
                }
            }
            (1, _) => self.four(x, z, |m, x, z| m.b(x, 0.0, z, t, h, t, s.wood)),
            (_, 2) => self.four(x, z, |m, x, z| m.b(x, 0.0, z, t * 0.7, h, t * 0.7, if s.tier > 2 { "brass" } else { "steel_dark" })),
            (_, 3) => {
                self.b(0.0, 0.0, 0.0, x * 1.7, h, z * 1.6, "steel_dark");
                self.glow(0.0, h * 0.35, 0.0, x * 1.76, h * 0.3, z * 1.68, "neon_bar_cyan", W);
            }
            (2, _) => self.four(x, z, |m, x, z| {
                m.b(x, 0.0, z, t * 1.2, h * 0.5, t * 1.2, s.wood);
                m.b(x, h * 0.5, z, t * 1.8, h * 0.5, t * 1.8, s.wood);
            }),
            (3, _) => self.four(x, z, |m, x, z| {
                m.drum(x, 0.0, z, t * 0.8, h * 0.72, s.wood, s.wood, W);
                m.b(x, h * 0.72, z, t * 1.1, h * 0.28, t * 1.1, trim);
            }),
            _ => self.four(x, z, |m, x, z| {
                let (a, b) = (x.signum(), z.signum());
                m.b(x, h * 0.3, z, t * 1.2, h * 0.7, t * 1.2, trim);
                m.b(x + a * 0.5, 0.0, z + b * 0.5, t * 1.7, h * 0.42, t * 1.7, trim);
            }),
        }
    }

    /// Table or seat top with the finish its owner can afford.
    pub(crate) fn slab(&mut self, y: f32, w: f32, d: f32, h: f32) {
        let s = self.s.clone();
        match s.tier {
            0 => {
                // boards that were something else before
                let n = if d > 20.0 { 4 } else { 3 };
                for i in 0..n {
                    let k = s.h(950 + i as i64);
                    let z = ((i as f32 + 0.5) / n as f32 - 0.5) * d;
                    self.b((k - 0.5) * 1.4, y + (k * 3.0).fract() * 0.35, z, w - k * 2.4, h * 0.8, d / n as f32 - 0.5, if k > 0.66 { "crate" } else { s.wood2 });
                }
                for q in LR {
                    self.b(q * w * 0.34, y - 0.7, 0.0, 2.0, 1.2, d * 0.92, s.wood);
                }
                if w > 18.0 {
                    self.r(w * 0.18, y + h * 0.8 + 0.55, -d * 0.12, w * 0.24, 0.5, d * 0.30, [0.0, 9.0, 0.0], "crate", W);
                }
            }
            1 => {
                self.b(0.0, y, 0.0, w, h, d, s.wood2);
                for q in LR {
                    self.b(q * w * 0.36, y - 0.6, 0.0, 2.2, 1.0, d * 0.88, s.wood);
                }
            }
            2 => {
                self.b(0.0, y + h * 0.4, 0.0, w, h * 0.6, d, s.wood2);
                self.b(0.0, y, 0.0, w - 1.6, h * 0.5, d - 1.6, s.wood);
            }
            _ => {
                let t = s.trim.unwrap_or(s.metal);
                self.b(0.0, y, 0.0, w - 1.2, h * 0.5, d - 1.2, s.wood);
                self.b(0.0, y + h * 0.4, 0.0, w - 0.6, h * 0.6, d - 0.6, s.wood2);
                for q in LR {
                    self.b(0.0, y + h * 0.5, q * (d * 0.5 - 0.1), w + 0.3, h * 0.34, 0.8, t);
                    self.b(q * (w * 0.5 - 0.1), y + h * 0.52, 0.0, 0.8, h * 0.30, d + 0.2, t);
                }
                if s.tier >= 4 && w > 12.0 && d > 12.0 {
                    let inset = match s.culture { 1 => "marble", 3 => "cladding_black", 5 => "lacquer_gold", 8 => "zellige", 2 => "marble", _ => "inlay" };
                    self.b(0.0, y + h * 0.9, 0.0, w - 4.0, h * 0.1 + 0.2, d - 4.0, inset);
                }
            }
        }
    }

    // ---------------------------------------------------------------- fronts

    /// A door: a frame, a panel sunk in it, and a pull at `pull` from its middle.
    pub(crate) fn door(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, pull: f32) {
        let s = self.s.clone();
        let r = (w * 0.16).clamp(1.2, 2.4);
        for q in LR {
            self.b(x + q * (w - r) * 0.5, y, z - 0.5, r, h, 1.0, s.wood2);
            self.b(x, y + if q > 0.0 { h - r } else { 0.0 }, z - 0.45, w - r * 2.0, r, 0.9, s.wood2);
        }
        self.b(x, y + r * 0.8, z - 0.15, w - r * 1.6, h - r * 1.6, 0.5, s.panel);
        if s.tier >= 3 {
            self.b(x, y + h * 0.28, z - 0.40, w - r * 4.0, h * 0.44, 0.4, s.wood);
        }
        self.pull(x + pull, y + h * 0.5, z - 1.0);
    }
    /// A drawer front.
    pub(crate) fn drawer(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32) {
        let s = self.s.clone();
        self.b(x, y, z - 0.45, w, h, 0.9, s.wood2);
        if s.tier >= 2 {
            self.b(x, y + h * 0.18, z - 0.95, w * 0.88, h * 0.64, 0.3, s.panel);
        }
        let z = z - if s.tier >= 2 { 1.1 } else { 0.9 };
        if w > 13.0 {
            for q in LR {
                self.pull(x + q * w * 0.27, y + h * 0.5, z);
            }
        } else {
            self.pull(x, y + h * 0.5, z);
        }
    }
    /// What one takes hold of: a loop of string, a peg, a knob, a ring on a plate.
    pub(crate) fn pull(&mut self, x: f32, y: f32, z: f32) {
        let s = self.s.clone();
        match s.tier {
            0 => {
                self.b(x, y - 2.0, z - 0.25, 0.6, 2.4, 0.5, "rope");
            }
            1 => self.b(x, y - 0.6, z - 0.6, 1.2, 1.2, 1.2, s.wood),
            2 => {
                self.b(x, y - 0.4, z - 0.4, 0.8, 0.8, 0.8, s.metal);
                self.b(x, y - 0.8, z - 1.0, 1.6, 1.6, 0.7, s.metal);
            }
            _ => {
                let t = s.trim.unwrap_or(s.metal);
                self.b(x, y - 1.3, z - 0.15, 2.6, 2.6, 0.3, t);
                self.b(x, y - 0.5, z - 0.6, 0.9, 0.9, 0.7, t);
                self.b(x, y - 2.0, z - 1.0, 2.2, 0.6, 0.6, t);
                for q in LR {
                    self.b(x + q * 1.0, y - 1.7, z - 1.0, 0.5, 1.9, 0.5, t);
                }
            }
        }
    }
    /// Straps and nails: what holds poor furniture together.
    pub(crate) fn patch(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, lean: f32) {
        self.r(x, y + h * 0.5, z - 0.3, w, h, 0.6, [0.0, 0.0, lean], "crate", hx(0xD8C8A8));
        let (s, c) = lean.to_radians().sin_cos();
        for q in LR {
            let k = q * (w * 0.5 - 0.9);
            self.b(x + k * c, y + h * 0.5 + k * s - 0.3, z - 0.75, 0.6, 0.6, 0.3, "steel_dark");
        }
    }

    // ---------------------------------------------------------------- ornament

    /// What stands on top of a post.
    pub(crate) fn finial(&mut self, x: f32, y: f32, z: f32, s: f32) {
        let l = self.s.clone();
        let t = l.trim.unwrap_or(l.metal);
        match l.culture {
            _ if l.tier < 2 => self.b(x, y, z, s * 1.1, s * 0.6, s * 1.1, l.wood),
            1 => {
                self.b(x, y, z, s * 1.2, s * 0.35, s * 1.2, t);
                self.r(x, y + s * 0.95, z, s, s, s, [45.0, 45.0, 0.0], t, W);
                self.b(x, y + s * 1.5, z, s * 0.4, s * 0.8, s * 0.4, t);
            }
            2 => self.b(x, y, z, s * 1.1, s * 0.4, s * 1.1, t),
            3 => {
                self.b(x, y, z, s, s * 0.4, s, "steel_dark");
                self.glow(x, y + s * 0.4, z, s * 0.6, s * 0.8, s * 0.6, "neon_bar_pink", W);
            }
            4 => {
                self.b(x, y, z, s * 1.2, s * 0.4, s * 1.2, l.wood);
                self.b(x, y + s * 0.4, z, s * 0.7, s * 1.5, s * 0.7, l.wood);
                self.r(x, y + s * 1.2, z, s * 1.4, s * 0.4, s * 0.4, [0.0, 0.0, 0.0], t, W);
                self.b(x, y + s * 1.9, z, s * 0.35, s * 1.1, s * 0.35, t);
            }
            5 => {
                self.drum(x, y, z, s * 0.42, s * 0.5, t, t, W);
                self.drum(x, y + s * 0.5, z, s * 0.62, s * 0.8, t, t, W);
                self.b(x, y + s * 1.3, z, s * 0.4, s * 0.6, s * 0.4, t);
            }
            6 => {
                self.drum(x, y, z, s * 0.6, s * 0.5, "brass", "brass", W);
                self.r(x, y + s * 0.8, z, s * 0.8, s * 0.6, s * 0.8, [0.0, 30.0, 0.0], "steel_dark", W);
            }
            7 => {
                self.drum(x, y, z, s * 0.6, s * 0.9, "rope", "rope", W);
                self.b(x, y + s * 0.9, z, s * 0.6, s * 0.4, s * 0.6, t);
            }
            8 => {
                self.b(x, y, z, s * 0.7, s * 0.4, s * 0.7, t);
                for i in 0..4 {
                    let a = i as f32 * 90.0;
                    let (q, c) = a.to_radians().sin_cos();
                    self.r(x + q * s * 0.45, y + s * 0.85, z + c * s * 0.45, s * 0.7, s * 0.95, s * 0.25, [20.0, a, 0.0], "zellige", W);
                }
                self.b(x, y + s * 0.4, z, s * 0.5, s * 0.7, s * 0.5, t);
            }
            9 => {
                self.b(x, y, z, s * 1.3, s * 0.6, s * 1.3, "bio_bone");
                self.b(x, y + s * 0.6, z, s * 0.8, s * 0.7, s * 0.8, "bio_spine");
            }
            _ => {
                self.drum(x, y, z, s * 0.5, s * 0.35, l.wood, l.wood, W);
                self.drum(x, y + s * 0.35, z, s * 0.68, s * 0.9, l.wood2, l.wood2, W);
            }
        }
    }
    /// What crowns a bedhead, a cupboard, a glass: `w` across, facing the front.
    pub(crate) fn crest(&mut self, x: f32, y: f32, z: f32, w: f32) {
        let s = self.s.clone();
        let t = s.trim.unwrap_or(s.metal);
        let h = (w * 0.22).clamp(3.0, 9.0);
        if s.tier < 2 {
            return self.b(x, y, z, w * 0.5, h * 0.4, 1.2, s.wood);
        }
        match s.culture {
            1 => {
                self.b(x, y, z, w * 0.7, h * 0.3, 1.6, s.panel);
                self.b(x, y + h * 0.3, z, w * 0.36, h * 0.34, 1.5, s.panel);
                for (i, a) in [-54.0f32, -27.0, 0.0, 27.0, 54.0].into_iter().enumerate() {
                    // a shell
                    let (q, c) = a.to_radians().sin_cos();
                    self.r(x + q * h * 0.42, y + h * 0.46 + c * h * 0.42, z - 0.6 - (i % 2) as f32 * 0.12, h * 0.26, h * 0.85, 1.0, [0.0, 0.0, -a], t, W);
                }
                for q in LR {
                    self.r(x + q * w * 0.32, y + h * 0.34, z - 0.4, w * 0.24, h * 0.2, 1.2, [0.0, 0.0, q * -20.0], t, W);
                    self.b(x + q * w * 0.43, y, z - 0.4, h * 0.36, h * 0.36, 1.4, t);
                }
            }
            2 => self.b(x, y, z, w * 0.96, 1.0, 1.4, t),
            3 => {
                self.b(x, y, z, w * 0.5, h * 0.8, 1.2, "cladding_black");
                self.pic(x, y + 0.4, z - 0.68, w * 0.46, h * 0.8 - 0.8, [0.0; 3], ["neon_pink", "neon_cyan", "neon_yellow"][s.seed as usize % 3], W);
            }
            4 => {
                for q in LR {
                    self.bar([x + q * w * 0.30, y, z], [x, y + h, z], 1.7, s.wood, W);
                    self.b(x + q * w * 0.30, y, z, 1.8, h * 0.9, 1.9, s.wood);
                    self.b(x + q * w * 0.30, y + h * 0.9, z, 0.9, h * 0.4, 0.9, t);
                }
                self.b(x, y, z, 1.1, h * 0.96, 1.0, s.wood);
                self.r(x, y + h * 0.36, z, h * 0.36, h * 0.36, 1.3, [0.0, 0.0, 45.0], t, W);
                self.b(x, y + h * 0.94, z, 1.0, h * 0.5, 1.1, t);
            }
            5 => {
                self.b(x, y, z, w * 0.8, h * 0.26, 1.6, s.wood);
                for q in LR {
                    self.r(x + q * w * 0.42, y + h * 0.26, z, w * 0.16, h * 0.24, 1.8, [0.0, 0.0, q * 22.0], s.wood, W);
                    self.b(x + q * w * 0.22, y + h * 0.05, z - 0.3, 1.6, h * 0.3, 1.8, t);
                }
                self.b(x, y + h * 0.05, z - 0.4, 2.2, h * 0.36, 1.8, t);
            }
            6 => {
                self.wheel([x, y + h * 0.1, z], h * 0.85, 12, 1.2, 1.4, 6, t);
                self.b(x, y - 0.1, z, w * 0.5, h * 0.24, 1.8, "steel_dark");
            }
            7 => {
                self.wheel([x, y + h * 0.5, z], h * 0.62, 8, 1.0, 1.3, 8, s.wood2);
                self.b(x, y - 0.1, z, w * 0.44, h * 0.2, 1.7, "rope");
            }
            8 => {
                self.drum(x, y, z, 0.6, 0.4, t, t, W);
                self.b(x, y + h * 0.1, z, h * 0.62, h * 0.62, 1.4, "gold");
                self.r(x, y + h * 0.41, z, h * 0.60, h * 0.60, 1.2, [0.0, 0.0, 45.0], "gold", W);
                for q in LR {
                    for i in 0..3 {
                        let k = i as f32;
                        self.r(x + q * (w * 0.16 + h * 0.2), y + h * (0.22 + k * 0.17), z + 0.1 * k, w * (0.34 - 0.06 * k), h * 0.15, 0.9, [0.0, 0.0, q * (6.0 + 6.0 * k)], ["fruit_red", "zellige", "gold"][i], W);
                    }
                }
            }
            9 => {
                for i in 0..5 {
                    let a = (i as f32 - 2.0) * 26.0;
                    let (q, c) = a.to_radians().sin_cos();
                    self.r(x + q * h * 0.7, y + c * h * 0.5, z, 1.2, h, 1.0, [0.0, 0.0, -a], "bio_bone", W);
                }
            }
            _ => {
                // a heart, and a tulip either side
                self.b(x, y, z, w * 0.62, h * 0.34, 1.6, s.panel);
                self.b(x, y + h * 0.34, z, w * 0.36, h * 0.36, 1.5, s.panel);
                self.r(x, y + h * 0.34, z - 0.7, h * 0.24, h * 0.24, 0.7, [0.0, 0.0, 45.0], "fruit_red", W);
                for q in LR {
                    self.r(x + q * h * 0.10, y + h * 0.44, z - 0.62, h * 0.21, h * 0.21, 0.7, [0.0, 0.0, 45.0], "fruit_red", W);
                    self.b(x + q * w * 0.2, y + h * 0.06, z - 0.7, 0.6, h * 0.24, 0.5, "fruit_green");
                    self.b(x + q * w * 0.2, y + h * 0.30, z - 0.75, 1.5, 1.4, 0.6, "fruit_yellow");
                }
            }
        }
    }

    /// A rim, spokes and a hub, standing up and facing the front: a wheel, a cog. Without spokes it
    /// is a rim alone, for glass or a face to go in.
    pub(crate) fn wheel(&mut self, at: [f32; 3], r: f32, n: usize, thick: f32, wide: f32, spokes: usize, t: &str) {
        let [x, y, z] = at;
        let side = 2.0 * r * (std::f32::consts::PI / n as f32).tan() + thick * 0.35;
        for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * 360.0;
            let (s, c) = a.to_radians().sin_cos();
            self.r(x + s * r, y + c * r, z + (i % 2) as f32 * 0.03, side, thick, wide, [0.0, 0.0, -a], t, W);
        }
        for i in 0..spokes {
            let a = i as f32 / spokes as f32 * 360.0;
            let (s, c) = a.to_radians().sin_cos();
            self.r(x + s * r * 0.5, y + c * r * 0.5, z, thick * 0.7, r, wide * 0.6, [0.0, 0.0, -a], t, W);
        }
        if spokes > 0 {
            self.b(x, y - thick, z, thick * 2.0, thick * 2.0, wide * 1.25, t);
        }
    }

    // ---------------------------------------------------------------- cloth

    /// A stuffed cushion with a welt round it and, if it is a good one, a button.
    pub(crate) fn pad(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, t: &str, c: Rgb) {
        self.t(x, y, z, w, h, d, t, c);
        self.t(x, y + h * 0.42, z, w + 0.5, h * 0.2, d + 0.5, t, c.scale(0.72));
        self.t(x, y + h - 0.05, z, w - 1.8, 0.5, d - 1.8, t, c.shift(0.04, 1.0, 0.0));
        if self.s.tier >= 3 {
            self.t(x, y + h + 0.3, z, 1.2, 0.35, 1.2, t, c.scale(0.6));
        }
    }
    /// Curtain or cloth hanging in folds across a width, its hem at `y`.
    pub(crate) fn drape(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, n: usize, t: &str, c: Rgb) {
        self.across(n, w, |m, i, k| {
            let out = i % 2 == 0;
            let j = m.s.h(960 + i as i64);
            m.t(x + k, y - j * 0.6, z + if out { -0.5 } else { 0.35 }, w / n as f32 + 0.1, h + j * 0.6, 0.9, t, if out { c } else { c.scale(0.80) });
        });
    }
    /// The same along the side of something.
    pub(crate) fn drape_side(&mut self, x: f32, y: f32, z: f32, d: f32, h: f32, n: usize, t: &str, c: Rgb) {
        self.across(n, d, |m, i, k| {
            let out = i % 2 == 0;
            let j = m.s.h(970 + i as i64);
            m.t(x + if out { -0.5 } else { 0.35 } * x.signum(), y - j * 0.6, z + k, 0.9, h + j * 0.6, d / n as f32 + 0.1, t, if out { c } else { c.scale(0.80) });
        });
    }
    /// A pillow, not quite straight.
    pub(crate) fn pillow(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32, t: &str, c: Rgb) {
        let a = (self.s.h(980 + x as i64) - 0.5) * 9.0;
        self.r(x, y + 1.5, z, w, 3.0, d, [0.0, a, 0.0], t, c);
        self.r(x, y + 1.7, z, w - 1.8, 3.7, d - 1.8, [0.0, a, 0.0], t, c.shift(0.03, 1.0, 0.0));
    }

    // ---------------------------------------------------------------- fire and light

    /// A flame, if it is lit.
    pub(crate) fn flame(&mut self, x: f32, y: f32, z: f32, s: f32, on: bool) {
        if on {
            self.glow(x, y, z, s, s * 1.6, s, "lamp_warm", hx(0xFFC060));
            self.glow(x, y + s * 0.9, z, s * 0.55, s * 1.4, s * 0.55, "lamp_warm", hx(0xFFF0B0));
        } else {
            self.b(x, y, z, s * 0.25, s * 0.7, s * 0.25, "steel_dark");
        }
    }
    /// A candle that has been burning a while.
    pub(crate) fn candle(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, on: bool) {
        self.b(x, y, z, w, h, w, "wax");
        self.b(x + w * 0.42, y + h * 0.35, z - w * 0.2, w * 0.34, h * 0.6, w * 0.4, "wax");
        self.flame(x, y + h, z, w * 0.62, on);
    }
    /// Three little clouds, one after the other, off something hot.
    pub(crate) fn steam(&mut self, x: f32, y: f32, z: f32, s: f32) {
        for i in 0..3 {
            let k = i as f32;
            let (a, b) = ((k - 1.0) * s * 0.5, ((k * 1.7).fract() - 0.4) * s * 0.6);
            self.quick(Motion::Rise { by: s * 5.0, every: 2.6 + 0.3 * k, at: k / 3.0 }, [x + a, y + s * 0.4, z + b], |m| m.t(x + a, y, z + b, s * 0.8, s * 0.8, s * 0.8, "steam", W));
        }
    }

    // ---------------------------------------------------------------- what stands on shelves

    /// Books, each its own height and colour, filling a width.
    pub(crate) fn books(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, salt: i64) {
        let mut at = 0.0;
        let mut i = 0;
        let s = self.s.clone();
        while at < w - 1.0 {
            let k = |n: i64| s.h(1000 + salt * 40 + i * 4 + n);
            let b = (1.3 + k(0) * 1.5).min(w - at);
            let tall = h * (0.66 + 0.34 * k(1));
            let c = hx([0x8E2A2E, 0x2E4A7A, 0x3E6A46, 0xB07A30, 0x5A3466, 0x3A3A44, 0x8A4A2C, 0x2E6E74, 0xC8B890][(k(2) * 9.0) as usize % 9]);
            let (cx, deep, lean) = (x - w * 0.5 + at + b * 0.5, d * (0.80 + 0.2 * k(3)), k(3) > 0.93 && at + b * 2.4 < w);
            if lean {
                self.r(cx + 0.7, y + tall * 0.48, z, b, tall, deep, [0.0, 0.0, -11.0], "leather", c);
                at += 1.6;
            } else {
                self.t(cx, y, z, b - 0.08, tall, deep, "leather", c);
                if k(2) > 0.4 {
                    self.t(cx, y + tall * 0.72, z - 0.05, b - 0.02, tall * 0.09, deep, "gold", W);
                }
            }
            at += b;
            i += 1;
        }
    }
    /// A bottle so tall, its shoulders, neck, cork and label.
    pub(crate) fn bottle(&mut self, x: f32, y: f32, z: f32, h: f32, c: Rgb, label: bool) {
        let w = h * 0.32;
        self.t(x, y, z, w, h * 0.58, w, "glass_dark", c);
        self.t(x, y + h * 0.58, z, w * 0.72, h * 0.10, w * 0.72, "glass_dark", c);
        self.t(x, y + h * 0.68, z, w * 0.40, h * 0.24, w * 0.40, "glass_dark", c);
        self.b(x, y + h * 0.92, z, w * 0.34, h * 0.08, w * 0.34, "cork");
        if label {
            self.b(x, y + h * 0.16, z, w * 1.05, h * 0.26, w * 1.05, "paper");
        }
    }
    /// A glass jar with something in it, and its lid tied down.
    pub(crate) fn jar(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, t: &str, c: Rgb, lid: &str) {
        self.t(x, y + 0.25, z, w * 0.82, h * 0.72, w * 0.82, t, c);
        self.b(x, y, z, w, h * 0.86, w, "glass");
        self.b(x, y + h * 0.86, z, w * 1.04, h * 0.14, w * 1.04, lid);
    }
    /// A round vessel with walls: a cup, a mug, a bowl. What is in it stands at `f` of its depth.
    pub(crate) fn vessel(&mut self, x: f32, y: f32, z: f32, r: f32, h: f32, t: &str, c: Rgb, what: &str, f: f32) {
        let wall = (r * 0.24).clamp(0.4, 1.4);
        self.drum(x, y, z, r * 0.94, h * 0.22, t, t, c);
        // eight staves
        let side = 2.0 * r * 0.4142;
        self.ring(4, r - wall * 0.5, |m, a, b, d| m.r(x + a, y + h * 0.5, z + b, side + wall * 0.3, h, wall, [0.0, d, 0.0], t, c));
        self.ring(4, r - wall * 0.5, |m, a, b, d| {
            // (turned half a turn of the octagon)
            let q = Quat::from_rotation_y(std::f32::consts::FRAC_PI_4) * Vec3::new(a, 0.0, b);
            m.r(x + q.x, y + h * 0.5, z + q.z, side + wall * 0.3, h - 0.06, wall, [0.0, d + 45.0, 0.0], t, c.scale(0.96));
        });
        if f > 0.04 {
            self.drum(x, y + h * 0.2, z, r - wall * 0.9, h * 0.68 * f.min(1.0), what, what, W);
        } else if f == 0.0 && what != "steel_dark" {
            // the dregs, until somebody washes it
            self.drum(x, y + h * 0.2, z, r - wall * 1.4, h * 0.05, what, what, Rgb(150, 140, 130));
        }
    }
    /// A handle on the right of something round.
    pub(crate) fn ear(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, t: &str, c: Rgb) {
        self.t(x + w * 0.4, y, z, w, w * 0.45, w * 0.5, t, c);
        self.t(x + w * 0.4, y + h - w * 0.45, z, w, w * 0.45, w * 0.5, t, c);
        self.t(x + w * 0.8, y + 0.02, z, w * 0.45, h - 0.04, w * 0.52, t, c);
    }
    /// A plate or a saucer.
    pub(crate) fn plate(&mut self, x: f32, y: f32, z: f32, r: f32, t: &str, c: Rgb, rim: Rgb) {
        self.drum(x, y, z, r * 0.7, 0.4, t, t, c);
        self.drum(x, y + 0.35, z, r, 0.5, t, t, rim);
        self.drum(x, y + 0.72, z, r * 0.72, 0.28, t, t, c);
    }
}

/// The colour of what is in a coloured bottle.
pub(crate) fn spirit(s: &Look, k: i64) -> Rgb {
    s.one(k, &[hx(0x3E7A44), hx(0x8A4A22), hx(0x4A6A9A), hx(0x7A1E2C), hx(0x5A7A3A)])
}

#[allow(clippy::too_many_arguments)]
impl M {
    /// A cupboard door on its hinge: shut, or swung out towards whoever opened it. `way` is the
    /// side it reaches to from the hinge.
    pub(crate) fn leaf(&mut self, hinge: f32, y: f32, z: f32, w: f32, h: f32, way: f32, open: bool) {
        if !open {
            return self.door(hinge + way * w * 0.5, y, z, w - 0.3, h, way * w * 0.32);
        }
        let s = self.s.clone();
        // the dark inside, and the leaf edge on
        self.b(hinge + way * w * 0.5, y + 0.6, z + 0.3, w - 1.0, h - 1.2, 0.5, "steel_dark");
        self.b(hinge - way * 0.1, y, z - w * 0.5 + 0.15, 1.0, h, w - 0.2, s.wood2);
        self.b(hinge + way * 0.5, y + 1.8, z - w * 0.5 + 0.15, 0.5, h - 3.6, w - 4.2, s.panel);
        self.b(hinge - way * 0.8, y + h * 0.5, z - w + 2.0, 0.8, 1.4, 0.9, s.metal);
    }
    /// A drawer: shut, or drawn out so far with things in it.
    pub(crate) fn chest_drawer(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, out: f32) {
        if out > 0.5 {
            let s = self.s.clone();
            for q in LR {
                self.b(x + q * (w * 0.5 - 1.2), y + 0.4, z - out * 0.5, 0.8, h - 1.4, out, s.wood);
            }
            self.b(x, y + 0.3, z - out * 0.5, w - 2.2, h * 0.34, out, s.wood);
            self.t(x - w * 0.18, y + h * 0.3, z - out * 0.5, w * 0.34, h * 0.42, out - 1.0, "cloth", s.cloth);
            self.t(x + w * 0.16, y + h * 0.3, z - out * 0.45, w * 0.26, h * 0.30, out - 1.6, "cloth", s.cloth2);
        }
        self.drawer(x, y, z - out, w, h);
    }
    /// A fire, crossed sheets of it on a bed of embers, with tongues that come and go.
    pub(crate) fn fire(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, on: bool) {
        if !on {
            return self.b(x, y - 0.9, z, w * 0.8, h * 0.08 + 0.9, w * 0.6, "asphalt");
        }
        self.glow(x, y, z, w, 1.2, w * 0.66, "ember", W);
        self.quick(Motion::Breathe { by: 0.10, every: 0.62 }, [x, y + 1.0, z], |m| {
            m.glow(x, y + 0.9, z, w * 0.86, h, 0.3, "fire", W);
            m.glow(x, y + 0.9, z, 0.3, h * 0.86, w * 0.62, "fire", W);
        });
        for (i, k) in [-0.26, 0.24].into_iter().enumerate() {
            self.quick(Motion::Flicker { on: 0.62 - 0.2 * i as f32 }, [x + w * k, y + 1.0, z], |m| m.glow(x + w * k, y + 1.0, z - 0.8 + i as f32, w * 0.34, h * 1.15, 0.3, "fire", W));
        }
    }
    /// Water, if it is running: from a spout down to a basin.
    pub(crate) fn runs(&mut self, x: f32, top: f32, bottom: f32, z: f32, w: f32, on: bool) {
        if !on {
            return;
        }
        self.t(x, bottom, z, w, top - bottom, w, "ice", hx(0xC4E4F4));
        for i in 0..2 {
            self.quick(Motion::Fall { by: top - bottom, every: 0.34, at: i as f32 * 0.5 }, [x, top, z], |m| m.t(x, top - 1.6, z, w * 1.3, 1.6, w * 1.3, "ice", W));
        }
        self.t(x, bottom, z, w * 3.4, 0.4, w * 3.4, "ice", W);
    }
    /// A length of chain, upright.
    pub(crate) fn links(&mut self, x: f32, y: f32, z: f32, h: f32) {
        self.b(x, y, z, 0.55, h, 0.55, "steel_dark");
        let n = (h / 2.2).ceil() as i32;
        for i in 0..n {
            let k = y + (i as f32 + 0.5) * h / n as f32;
            self.b(x, k - 0.6, z, if i % 2 == 0 { 1.4 } else { 0.7 }, 1.2, if i % 2 == 0 { 0.7 } else { 1.4 }, "brushed");
        }
    }
    /// Garland or chain slung between two points, sagging.
    pub(crate) fn swag(&mut self, a: [f32; 3], b: [f32; 3], sag: f32, w: f32, t: &str, c: Rgb) {
        let n = 5;
        let at = |i: usize| {
            let k = i as f32 / n as f32;
            let dip = sag * 4.0 * k * (1.0 - k);
            [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k - dip, a[2] + (b[2] - a[2]) * k]
        };
        for i in 0..n {
            self.bar(at(i), at(i + 1), w, t, c);
        }
    }
    /// A spring that has come through the upholstery.
    pub(crate) fn coil(&mut self, x: f32, y: f32, z: f32, r: f32, h: f32) {
        let n = 9;
        let at = |i: usize| {
            let a = i as f32 * 1.9;
            [x + a.sin() * r * (1.0 - 0.3 * i as f32 / n as f32), y + h * i as f32 / n as f32, z + a.cos() * r * (1.0 - 0.3 * i as f32 / n as f32)]
        };
        for i in 0..n {
            self.bar(at(i), at(i + 1), 0.45, "brushed", W);
        }
    }
    /// Bedclothes over a mattress `w` wide: sheet, cover, what is turned down, and pillows. The
    /// head is at +z; `y` is where the mattress lies.
    pub(crate) fn bedding(&mut self, y: f32, w: f32, l: f32, z: f32, t: &str, c: Rgb, pillows: usize) {
        let s = self.s.clone();
        let linen = if s.tier >= 3 { hx(0xF8F4EA) } else if s.tier == 0 { hx(0xC8BCA0) } else { hx(0xEDE6D4) };
        self.t(0.0, y, z, w, 5.0, l, "cloth", linen);
        self.t(0.0, y + 1.0, z - l * 0.13, w + 1.4, 4.9, l * 0.70, t, c);
        self.t(0.0, y + 1.4, z - l * 0.13, w + 1.0, 5.2, l * 0.66, t, c.shift(0.03, 1.0, 0.0));
        self.t(0.0, y + 1.6, z + l * 0.235, w + 1.7, 5.4, l * 0.085, "cloth", linen);
        let n = pillows.max(1);
        self.across(n, w, |m, i, x| m.pillow(x, y + 4.6 + 0.1 * i as f32, z + l * 0.39, (w / n as f32 - 2.0).min(24.0), l * 0.17, "cloth", linen));
    }
}
