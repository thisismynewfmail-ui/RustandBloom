//! Arms, legs, bodies and heads with nobody using them: on heaps, on hooks, sticking out of bins.
//!
//! What can be taken down and fitted to somebody is not here. That hangs on a peg (`world/berths.rs`), and is drawn
//! there part by part by whoever draws androids. These are the ones at the back, that nobody has asked for: nothing in
//! any of them is on, and all of them can be told, at a glance and from across a hall, from something that was alive.
//!
//! A part is put together about its own first joint, hanging down, and then turned as it lies (`Bit`).

use super::*;

/// What tyres, soles, hoses and mats are the colour of.
pub(super) const RUB: Rgb = Rgb(44, 45, 51);

/// A place and a way round, for what is put together out of several boxes and then thrown on a heap.
#[derive(Clone, Copy)]
pub(super) struct Bit {
    pub o: Vec3,
    pub q: Quat,
}
impl Bit {
    /// Degrees, about x, y and z, as for a box (`M::r`).
    pub fn at(o: [f32; 3], e: [f32; 3]) -> Bit {
        Bit { o: o.into(), q: Quat::from_euler(glam::EulerRot::YXZ, e[1].to_radians(), e[0].to_radians(), e[2].to_radians()) }
    }
    /// A joint further on: so far along it, and turned by so much more.
    pub fn on(&self, by: [f32; 3], e: [f32; 3]) -> Bit {
        let n = Bit::at([0.0; 3], e);
        Bit { o: self.o + self.q * Vec3::from(by), q: self.q * n.q }
    }
    pub fn p(&self, c: [f32; 3]) -> [f32; 3] {
        (self.o + self.q * Vec3::from(c)).into()
    }
    /// A box about its own middle.
    pub fn b(&self, m: &mut M, c: [f32; 3], s: [f32; 3], t: &str, col: Rgb) {
        m.raw(self.o + self.q * Vec3::from(c), s.into(), self.q, [t; 3], col);
    }
}

/// Whose works a part came out of, and what has become of it: 0 an ordinary humanoid's, 1 a fembot's, 2 a nandroid's,
/// 3 a labour robot's, 4 whatever else goes about.
#[derive(Clone, Copy)]
pub(super) struct Make {
    pub kind: u8,
    pub shell: &'static str,
    pub tint: Rgb,
    pub trim: Rgb,
    pub joint: &'static str,
    /// how likely any plate of it is to be gone, 0..1
    pub bare: f32,
    die: i64,
    seed: u32,
}
impl Make {
    /// One off the same shelves as everybody else's: how many there are of each make is how many of them go about.
    pub fn of(s: &Look, k: i64) -> Make {
        let h = |n: i64| s.h(7000 + k * 16 + n);
        let x = h(0);
        Make::kind(s, k, if x < 0.40 { 0 } else if x < 0.62 { 1 } else if x < 0.75 { 2 } else if x < 0.89 { 3 } else { 4 })
    }
    pub fn kind(s: &Look, k: i64, kind: u8) -> Make {
        let h = |n: i64| s.h(7000 + k * 16 + n);
        let one = |n: i64, v: &[u32]| hx(v[(h(n) * v.len() as f32) as usize % v.len()]);
        let (shell, tint, trim, joint) = match kind {
            0 => ("cladding_white", one(1, &[0xE8E8E2, 0xC2CAD0, 0x74808C, 0xD8B84C, 0x98B4BE]), one(2, &[0x3A424C, 0xC8503C, 0x4A6A92]), "steel_dark"),
            1 => ("plastic", one(1, &[0xE2C4B4, 0xD4D8E2, 0xCC98A8, 0x34343C, 0xC8B49C]), one(2, &[0xB87888, 0x8A93A0, 0x24262C]), "brushed"),
            2 => ("porcelain", one(1, &[0xF6F2EC, 0xF6F2EC, 0xEFE6DC, 0xC89A78]), one(2, &[0x8EB0C8, 0x9CC0A0, 0xD0A0B0, 0xD8C070]), "brushed"),
            3 => ("plastic", one(1, &[0xDCA42C, 0xD0662C, 0x6E7450, 0x8C949C]), one(2, &[0x2A2C30, 0x8A2E22]), "steel_dark"),
            _ => (["rust_plate", "brushed", "copper", "steel"][(h(3) * 4.0) as usize % 4], W, one(2, &[0x5A5E66, 0x7A5030]), "steel_dark"),
        };
        Make { kind, shell, tint, trim, joint, bare: [0.52, 0.36, 0.20, 0.09, 0.03][s.tier.min(4) as usize], die: k, seed: s.seed }
    }
    fn h(&self, n: i64) -> f32 {
        crate::rng::hash01(self.seed as u64, &[7100 + self.die * 32 + n, 99])
    }
    /// The same with every plate on it, as it leaves the works.
    pub fn whole(self) -> Make {
        Make { bare: 0.0, ..self }
    }
    /// And with a coat of paint over it that it did not come with.
    pub fn sprayed(self, tint: Rgb) -> Make {
        Make { tint, shell: "plastic", ..self }
    }
    /// How much stouter it is than an ordinary one.
    pub fn stout(&self) -> f32 {
        if self.kind == 3 { 1.42 } else { 1.0 }
    }
    /// A length of it with its plates on, or, if they are gone, what was under them.
    fn plate(&self, m: &mut M, at: &Bit, c: [f32; 3], s: [f32; 3], n: i64) {
        if self.h(n) >= self.bare {
            at.b(m, c, s, self.shell, self.tint);
            if self.h(n + 1) < self.bare + 0.12 {
                // rust, or a scorch, on whichever side was down
                let x = if self.h(n + 2) < 0.5 { 0.5 } else { -0.5 };
                at.b(m, [c[0] + x * s[0] * 0.55, c[1] + s[1] * (self.h(n + 3) - 0.5) * 0.4, c[2]], [s[0] * 0.5, s[1] * 0.45, s[2] * 1.04], if self.h(n + 4) < 0.6 { "rust_plate" } else { "steel_dark" }, W);
            }
            return;
        }
        // two rods, a ram, and a wire that comes out of nowhere
        for q in LR {
            at.b(m, [c[0] + q * s[0] * 0.24, c[1], c[2]], [s[0] * 0.22, s[1] * 1.06, s[2] * 0.26], "steel_dark", W);
        }
        at.b(m, [c[0], c[1] + s[1] * 0.08, c[2] - s[2] * 0.18], [s[0] * 0.30, s[1] * 0.7, s[2] * 0.30], "brushed", W);
        at.b(m, [c[0] + s[0] * 0.3, c[1] - s[1] * 0.1, c[2] + s[2] * 0.2], [0.5, s[1] * 0.8, 0.5], "copper", if self.h(n + 1) < 0.5 { W } else { hx(0xE05040) });
    }
}

/// An arm hanging from its shoulder, bent by so many degrees at the elbow, the hand shut by `grip` (0 open .. 1).
/// Some 24 texels from the ball to the finger ends.
pub(super) fn arm(m: &mut M, at: Bit, k: &Make, bend: f32, grip: f32) {
    let w = k.stout();
    at.b(m, [0.0; 3], [3.8 * w, 3.8 * w, 3.8 * w], k.joint, W);
    k.plate(m, &at, [0.0, -5.2, 0.0], [3.2 * w, 7.4, 3.4 * w], 1);
    if k.kind == 0 || k.kind == 3 {
        at.b(m, [0.0, -2.6, 0.0], [3.7 * w, 1.5, 3.9 * w], "plastic", k.trim);
    }
    let e = at.on([0.0, -9.6, 0.0], [bend, 0.0, 0.0]);
    e.b(m, [0.0; 3], [2.9 * w, 2.7, 2.9 * w], k.joint, W);
    k.plate(m, &e, [0.0, -4.7, 0.0], [2.8 * w, 6.9, 3.1 * w], 7);
    e.b(m, [0.0, -8.5, 0.0], [2.3 * w, 1.1, 2.4 * w], if k.kind == 2 { "plastic" } else { k.joint }, if k.kind == 2 { k.trim } else { W });
    hand(m, e.on([0.0, -9.0, 0.0], [0.0; 3]), k, grip);
}
/// A hand from its wrist: the palm across x, the fingers down.
pub(super) fn hand(m: &mut M, at: Bit, k: &Make, grip: f32) {
    let w = k.stout();
    let (t, c) = if k.kind == 3 || k.kind == 4 { ("steel_dark", W) } else { (k.shell, k.tint) };
    at.b(m, [0.0, -1.5, 0.0], [1.5 * w, 2.8 * w, 2.9 * w], t, c);
    if k.kind >= 3 {
        // three claws, and nothing that was ever meant to pass for a hand
        for (z, a) in [(-1.3, 14.0), (1.3, -14.0)] {
            at.on([0.3, -2.6 * w, z * w], [a, 0.0, grip * 40.0]).b(m, [0.0, -1.5 * w, 0.0], [0.9 * w, 3.2 * w, 0.9 * w], "steel", W);
        }
        return at.on([-0.5, -2.6 * w, 0.0], [0.0, 0.0, -grip * 46.0]).b(m, [0.0, -1.3 * w, 0.0], [0.9 * w, 2.8 * w, 1.0 * w], "steel", W);
    }
    for i in 0..3 {
        at.on([0.0, -2.7, -0.95 + i as f32 * 0.95], [0.0, 0.0, 8.0 + grip * 72.0 + i as f32 * 5.0]).b(m, [0.0, -1.2, 0.0], [0.8, 2.7, 0.78], t, c.scale(0.94 + 0.03 * i as f32));
    }
    at.on([0.3, -1.0, -1.5], [-34.0, 0.0, grip * 24.0]).b(m, [0.0, -1.1, 0.0], [0.8, 2.4, 0.8], t, c);
}
/// A leg hanging from its hip, bent back by so many degrees at the knee. Some 30 texels to the sole.
pub(super) fn leg(m: &mut M, at: Bit, k: &Make, bend: f32) {
    let w = if k.kind == 3 { 1.34 } else { 1.0 };
    at.b(m, [0.0; 3], [4.4 * w, 4.4 * w, 4.4 * w], k.joint, W);
    k.plate(m, &at, [0.0, -7.2, 0.0], [5.0 * w, 10.6, 5.4 * w], 1);
    let e = at.on([0.0, -13.8, 0.0], [-bend, 0.0, 0.0]);
    e.b(m, [0.0; 3], [3.9 * w, 3.8, 4.1 * w], k.joint, W);
    if k.kind != 4 {
        e.b(m, [0.0, 0.1, -2.1 * w], [2.7 * w, 2.7, 0.7], if k.kind == 2 { "porcelain" } else { "plastic" }, k.trim);
    }
    k.plate(m, &e, [0.0, -6.8, 0.3], [4.0 * w, 10.2, 4.5 * w], 7);
    e.b(m, [0.0, -12.6, 0.0], [2.2 * w, 1.8, 2.3 * w], k.joint, W);
    let f = e.on([0.0, -13.4, 0.0], [bend * 0.3, 0.0, 0.0]);
    f.b(m, [0.0, -1.4, -1.5 * w], [3.8 * w, 2.7, 7.2 * w], if k.kind == 2 { "plastic" } else { k.shell }, if k.kind == 2 { k.trim } else { k.tint });
    f.b(m, [0.0, -2.9, -1.5 * w], [4.0 * w, 0.8, 7.5 * w], "rubber", RUB);
}
/// A body from the ring its head was on, down: some 20 texels. The shoulders and hips of it are sockets with nothing in them.
pub(super) fn trunk(m: &mut M, at: Bit, k: &Make) {
    let w = if k.kind == 3 { 1.36 } else { 1.0 };
    at.b(m, [0.0, 0.0, 0.0], [4.4 * w, 1.6, 4.4 * w], k.joint, W);
    at.b(m, [0.0, 0.7, 0.0], [2.8 * w, 0.9, 2.8 * w], "steel_dark", W);
    k.plate(m, &at, [0.0, -5.2, 0.0], [10.4 * w, 8.8, 6.8 * w], 1);
    // the bodice, or the breastplate: cast with it, and it does not come off
    if k.h(1) >= k.bare {
        let (t, c) = if k.kind == 3 { ("hazard", W) } else { ("plastic", k.trim) };
        at.b(m, [0.0, -6.6, -3.5 * w], [8.8 * w, 5.0, 0.7], t, c);
        at.b(m, [0.0, -3.0, -3.6 * w], [2.0, 1.2, 0.6], "steel_dark", W);
    } else {
        for i in 0..4 {
            at.b(m, [0.0, -2.0 - i as f32 * 2.0, -0.3], [9.4 * w, 0.7, 6.0 * w], "steel_dark", W);
        }
        at.b(m, [0.0, -5.0, 0.3], [2.2, 9.6, 2.2], "steel_dark", W);
        at.b(m, [0.0, -3.4, 0.0], [11.0 * w, 1.4, 1.4], "brushed", W);
        at.b(m, [1.2, -5.0, 0.0], [3.4, 5.0, 3.0], "circuit", hx(0x889088));
    }
    for q in LR {
        at.b(m, [q * 5.5 * w, -3.4, 0.0], [1.0, 3.9, 3.9], k.joint, W);
        at.b(m, [q * 6.0 * w, -3.4, 0.0], [0.6, 2.3, 2.3], "rubber", RUB);
    }
    for i in 0..3 {
        at.b(m, [0.0, -10.4 - i as f32 * 1.35, 0.0], [(6.8 - (i % 2) as f32) * w, 1.2, (5.0 - (i % 2) as f32 * 0.7) * w], "rubber", RUB);
    }
    k.plate(m, &at, [0.0, -16.2, 0.0], [9.6 * w, 5.2, 7.0 * w], 7);
    for q in LR {
        at.b(m, [q * 2.7 * w, -19.0, 0.0], [3.6 * w, 1.1, 3.6 * w], k.joint, W);
    }
}
/// A head, standing on the end of its neck and looking to -z. There is nobody in it, and it shows. About as large as a
/// real one: 12 texels by 13 by 12, and its hair.
pub(super) fn head(m: &mut M, at: Bit, k: &Make) {
    let h = |n: i64| k.h(12 + n);
    let dark = "glass_dark";
    at.b(m, [0.0, 0.5, 0.0], [3.6, 1.6, 3.6], k.joint, W);
    // what it was plugged in by
    at.b(m, [0.9, -0.5, 0.5], [0.6, 1.6, 0.6], "copper", W);
    at.b(m, [-0.8, -0.3, -0.4], [0.6, 1.3, 0.6], "plastic", hx(0xC03A30));
    let broken = h(0) < k.bare * 1.2;
    match k.kind {
        3 => {
            at.b(m, [0.0, 6.4, 0.0], [12.4, 10.0, 11.6], k.shell, k.tint);
            at.b(m, [0.0, 11.6, 0.4], [10.0, 1.2, 9.6], "steel_dark", W);
            at.b(m, [0.0, 7.8, -5.8], [10.4, 3.2, 0.8], "steel_dark", W);
            for q in LR {
                at.b(m, [q * 2.8, 7.8, -6.2], [2.4, 2.2, 0.6], dark, W);
                at.b(m, [q * 6.5, 6.4, 0.0], [1.0, 4.4, 4.4], "steel_dark", W);
            }
            at.b(m, [0.0, 3.4, -5.9], [6.0, 2.2, 0.6], "grate", W);
        }
        4 => {
            at.b(m, [0.0, 5.4, 0.0], [9.6, 8.2, 9.6], k.shell, k.tint);
            at.b(m, [0.0, 10.2, 0.0], [6.8, 1.8, 6.8], k.shell, k.tint);
            at.b(m, [0.0, 6.2, -5.0], [5.0, 5.0, 1.0], "steel_dark", W);
            at.b(m, [0.0, 6.2, -5.6], [3.2, 3.2, 0.7], dark, W);
            at.b(m, [3.6, 12.6, 1.4], [0.5, 4.6, 0.5], "steel_dark", W);
        }
        0 => {
            at.b(m, [0.0, 6.5, 0.0], [10.4, 11.0, 10.2], k.shell, k.tint);
            at.b(m, [0.0, 6.5, -5.2], [8.8, 9.2, 0.8], if broken { "steel_dark" } else { "cladding_white" }, W);
            if broken {
                at.b(m, [-1.6, 7.0, -5.5], [2.6, 2.6, 1.4], "brushed", W);
                at.b(m, [1.9, 5.0, -5.4], [3.4, 0.7, 0.8], "copper", W);
            } else {
                at.b(m, [0.0, 7.6, -5.6], [8.2, 2.5, 0.6], dark, W);
            }
            at.b(m, [0.0, 12.0, 0.6], [1.2, 0.8, 8.0], "plastic", k.trim);
            for q in LR {
                at.b(m, [q * 5.4, 6.8, 0.6], [1.0, 3.4, 3.4], k.joint, W);
            }
        }
        _ => {
            at.b(m, [0.0, 6.4, 0.2], [10.0, 10.6, 9.8], if k.kind == 2 { "porcelain" } else { k.shell }, k.tint);
            if broken {
                // half the face has come away
                at.b(m, [-2.5, 6.2, -5.0], [4.6, 9.4, 0.8], if k.kind == 2 { "porcelain" } else { k.shell }, k.tint);
                at.b(m, [2.4, 6.2, -4.8], [4.8, 9.2, 0.5], "steel_dark", W);
                at.b(m, [2.4, 7.4, -5.2], [2.6, 2.6, 1.2], "milk", W);
                at.b(m, [2.4, 7.4, -5.8], [1.0, 1.0, 0.4], dark, W);
            } else {
                at.b(m, [0.0, 6.2, -5.0], [9.4, 9.4, 0.8], if k.kind == 2 { "porcelain" } else { k.shell }, k.tint.scale(1.04));
                at.b(m, [2.3, 7.2, -5.5], [2.6, 3.4, 0.5], dark, W);
                at.b(m, [3.2, 4.6, -5.5], [1.9, 1.1, 0.3], "plastic", hx(0xDC9A98));
            }
            at.b(m, [-2.3, 7.2, -5.5], [2.6, 3.4, 0.5], dark, W);
            at.b(m, [-3.2, 4.6, -5.5], [1.9, 1.1, 0.3], "plastic", hx(0xDC9A98));
            at.b(m, [-0.3, 3.2, -5.5], [1.9, 0.5, 0.3], "leather", hx(0x8A3A40));
            // a wig, or what is left of one
            if h(1) > k.bare * 0.9 {
                let c = hx([0xC86A2C, 0xD8B848, 0x6E3A26, 0x26242A, 0xB8BCC4, 0x8A6AA0, 0xE6D8B0, 0x8E3228][(h(2) * 8.0) as usize % 8]);
                at.b(m, [0.0, 12.0, 0.4], [11.2, 2.6, 11.0], "hair", c);
                at.b(m, [0.0, 10.4, -5.4], [10.8, 2.2, 1.4], "hair", c.scale(1.08));
                at.b(m, [0.0, 6.6, 5.6], [10.8, 9.6, 1.9], "hair", c.scale(0.92));
                for q in LR {
                    let l = 5.0 + h(3) * 5.0;
                    at.b(m, [q * 5.5, 11.6 - l * 0.5, -0.2], [1.5, l, 9.6], "hair", c.scale(0.98));
                }
            }
        }
    }
}

// ---------------------------------------------------------------- what lies in heaps

/// How high a mound of these measures is over a spot of the ground.
fn mound(x: f32, z: f32, a: f32, b: f32, high: f32) -> f32 {
    high * (1.0 - (x / a).powi(2) - (z / b).powi(2)).max(0.0).powf(0.8)
}

/// What a heap lies on: others, that have been there so long that they have grown together. Lower towards the edge, and
/// without a corner to it.
fn bed(m: &mut M, s: &Look, a: f32, b: f32, high: f32, k: i64) {
    m.r(0.0, high * 0.33 + 1.6, 0.0, a * 0.96, high * 0.66, b * 0.92, [2.0, s.h(k) * 40.0, -3.0], "greeble_rust", W);
    for i in 0..9 {
        let h = |n: i64| s.h(k + 3 + i * 5 + n);
        let (z, x) = ((i as f32 + h(0) * 0.7) / 9.0 * std::f32::consts::TAU).sin_cos();
        let out = (-x).atan2(-z).to_degrees();
        let (wide, thick, deep, tilt) = (14.0 + h(1) * 8.0, high * 0.30, 12.0 + h(2) * 5.0, 14.0 + h(3) * 7.0);
        // (its outer edge on the ground, and no lower)
        let y = (tilt.to_radians().sin() * deep + tilt.to_radians().cos() * thick) * 0.5;
        m.r(x * a * 0.60, y, z * b * 0.56, wide, thick, deep, [-tilt, out, 0.0], ["rust_heavy", "rust_plate", "greeble_rust"][i as usize % 3], W);
    }
}

/// Arms and legs as they were tipped out. Whoever wants one of a pair has to dig.
pub fn part_heap(m: &mut M, s: &Look, f: f32) {
    let (a, b, high) = (36.0, 30.0, if f < 0.5 { 13.0 } else { 17.0 });
    bed(m, s, a, b, high, 380);
    m.r(2.0, high * 0.68, 0.0, 22.0, high * 0.5, 18.0, [-4.0, 24.0, 3.0], "rust_heavy", W);
    for i in 0..27 {
        let h = |n: i64| s.h(400 + i * 9 + n);
        let k = Make::of(s, 20 + i);
        // thinly at the edge, and one on top of another towards the middle
        let (r, t) = ((i as f32 + 0.6) / 27.0, i as f32 * 2.39996 + h(0) * 0.7);
        let (x, z) = (t.cos() * a * 0.74 * r.sqrt(), t.sin() * b * 0.70 * r.sqrt());
        let y = mound(x, z, a, b, high) + 1.9 + h(1) * 1.2;
        let up = if i % 6 == 2 { 118.0 + h(2) * 40.0 } else { 78.0 + h(2) * 26.0 };
        // round the heap rather than out of it, or nobody could get by
        let yaw = (-t).to_degrees() + if i % 6 == 2 { h(3) * 360.0 } else { (h(3) - 0.5) * 110.0 };
        // (it lies by its middle, and not by its shoulder)
        let arms = i % 5 < 3;
        let (half, first, bend) = if arms { (11.0, 9.6, 14.0 + h(5) * 70.0) } else { (14.0, 13.8, -10.0 - h(5) * 50.0) };
        let q = Bit::at([x, y, z], [up, yaw, (h(4) - 0.5) * 30.0]);
        let q = Bit { o: q.o + q.q * Vec3::Y * half, q: q.q };
        // (nothing of it goes through the ground: not the joint at the top, not the one in the middle, and not the end)
        let mid = q.on([0.0, -first, 0.0], [bend, 0.0, 0.0]);
        let end = mid.on([0.0, -first - 3.0, 0.0], [0.0; 3]);
        let lift = [q.o.y, mid.o.y, end.o.y].into_iter().map(|y| 3.4 - y).fold(0.0, f32::max);
        let q = Bit { o: q.o + Vec3::Y * lift, q: q.q };
        if arms { arm(m, q, &k, bend, h(6)) } else { leg(m, q, &k, -bend) }
    }
}

/// Nobody closes the eyes of these: they were made without lids, most of them.
pub fn head_heap(m: &mut M, s: &Look, f: f32) {
    let (a, b) = (30.0, 26.0);
    bed(m, s, a, b, 16.0, 660);
    let n = if f < 0.5 { 13 } else { 16 };
    for i in 0..n {
        let h = |n: i64| s.h(700 + i * 9 + n);
        // round the foot, round the shoulder, and one up there by itself
        let (ring, of, at) = if i < 9 { (1.0, 9.0, i as f32) } else if i < 15 { (0.52, 6.0, (i - 9) as f32 + 0.5) } else { (0.06, 1.0, 0.0) };
        let t = (at + (h(0) - 0.5) * 0.2) / of * std::f32::consts::TAU + 0.35;
        let (x, z) = (t.cos() * a * 0.78 * ring, t.sin() * b * 0.76 * ring);
        let y = if ring > 0.9 { 6.4 } else if ring > 0.3 { 13.8 } else { 21.0 };
        // (whoever is still switched on lies among them: `HEAP`)
        if super::heads::HEAP.iter().any(|q| { let c = Bit::at(q.at, q.turn).p([0.0, 6.0, 0.0]); Vec3::new(x - c[0], y - c[1], z - c[2]).length() < 9.0 }) {
            continue;
        }
        // most of them look out of it, and a little up: a heap is made from outside
        let away = if h(1) < 0.74 { 0.0 } else { 140.0 };
        let (oz, ox) = (t + (h(2) - 0.5) * 1.1 + f32::to_radians(away)).sin_cos();
        let e = (4.0 + h(3) * 44.0).to_radians();
        let face = Vec3::new(ox * e.cos(), e.sin(), oz * e.cos());
        // on a cheek, on its crown, or as it was meant to be
        let roll = if h(4) < 0.66 { (62.0 + h(5) * 60.0) * if h(6) < 0.5 { 1.0 } else { -1.0 } } else if h(4) < 0.86 { 180.0 + (h(5) - 0.5) * 60.0 } else { (h(5) - 0.5) * 40.0 };
        let q = Quat::from_rotation_arc(Vec3::NEG_Z, face) * Quat::from_rotation_z(roll.to_radians());
        // (it lies on the ground and not in it)
        let y = y.max((q * Vec3::X).y.abs() * 6.4 + (q * Vec3::Y).y.abs() * 7.2 + (q * Vec3::Z).y.abs() * 6.6);
        head(m, Bit { o: Vec3::new(x, y, z) - q * Vec3::Y * 6.4, q }, &Make::of(s, 60 + i));
    }
}

/// A bin on castors with one sort of thing in it, all the same way up.
pub fn part_bin(m: &mut M, s: &Look, f: f32) {
    let metal = if s.tier <= 1 { "rust_plate" } else { "steel" };
    let c = if s.tier <= 1 { W } else { s.one(2, &[hx(0x8AA0B0), hx(0xD0B060), hx(0x9AB09A)]) };
    m.b(0.0, 3.4, 0.0, 33.0, 1.6, 23.0, "steel_dark");
    for q in LR {
        m.t(q * 16.6, 3.4, 0.0, 1.2, 18.0, 24.0, metal, c);
        m.t(0.0, 3.4, q * 11.8, 33.2, 18.0, 1.2, metal, c);
        m.b(0.0, 21.0, q * 12.0, 35.4, 1.4, 1.8, "steel_dark");
        m.b(q * 16.8, 21.1, 0.0, 1.8, 1.2, 24.0, "steel_dark");
        for z in LR {
            m.t(q * 13.6, 0.0, z * 9.0, 1.8, 3.6, 3.4, "rubber", RUB);
        }
    }
    // which it is, and of which side, for those who cannot tell
    let legs = s.h(1) < 0.42;
    let left = s.h(3) < 0.5;
    m.b(0.0, 8.0, -12.7, 11.0, 9.0, 0.6, "paper");
    m.t(-2.2, 9.6, -13.1, 1.6, 6.0, 0.3, "plastic", if left { hx(0x2E5AA8) } else { hx(0xB83A30) });
    m.t(0.2, 9.6, -13.1, 4.0, 1.6, 0.3, "plastic", if left { hx(0x2E5AA8) } else { hx(0xB83A30) });
    if !left {
        m.t(0.4, 14.0, -13.1, 3.6, 1.6, 0.3, "plastic", hx(0xB83A30));
    }
    m.b(0.0, 4.8, 0.0, 31.6, if f < 0.5 { 5.0 } else { 9.0 }, 22.0, "greeble_dark");
    let n = if f < 0.5 { 5 } else { 9 };
    for i in 0..n {
        let h = |n: i64| s.h(200 + i * 7 + n);
        let (x, z) = (-11.6 + (i % 5) as f32 * 5.8, if i < 5 { -4.6 } else { 5.0 } + (h(0) - 0.5) * 3.0);
        let k = Make::of(s, 90 + i);
        let lean = [(h(1) - 0.5) * 26.0, h(2) * 360.0, (h(3) - 0.5) * 24.0];
        if legs {
            // feet up
            let q = Bit::at([x, 6.0 + h(4) * 3.0, z], [180.0 + lean[0], lean[1], lean[2]]);
            leg(m, q, &k, 6.0 + h(5) * 16.0);
        } else {
            let q = Bit::at([x, 11.0 + h(4) * 4.0, z], [180.0 + lean[0], lean[1], lean[2]]);
            arm(m, q, &k, h(5) * 40.0, h(6) * 0.9);
        }
    }
}

/// What the press lets out at the bottom, tied with wire. It used to be some forty people's arms.
pub fn scrap_bale(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 26.0, 21.0, 21.0, "greeble_rust");
    for i in 0..15 {
        let h = |n: i64| s.h(300 + i * 8 + n);
        let k = Make::of(s, 130 + i);
        // flat, in one plane, whatever it was
        let (u, v) = ((h(0) - 0.5) * 21.0, 2.6 + h(1) * 16.0);
        let (w, t) = (4.0 + h(2) * 6.0, 3.0 + h(3) * 4.0);
        let z = (h(5) - 0.5) * 16.0;
        match i % 3 {
            0 => m.r(u, v, -10.6 - (i as f32) * 0.03, w, t, 0.7, [0.0, 0.0, (h(4) - 0.5) * 60.0], k.shell, k.tint),
            1 => m.r(if h(6) < 0.5 { 13.2 } else { -13.2 }, v, z, 0.7, t, w, [(h(4) - 0.5) * 60.0, 0.0, 0.0], k.shell, k.tint),
            _ => m.r(u, 21.2 + (i as f32) * 0.03, z, w, 0.7, t, [0.0, (h(4) - 0.5) * 90.0, 0.0], k.shell, k.tint),
        }
    }
    // one of the hands is still a hand
    hand(m, Bit::at([5.0, 14.6, -9.6], [-68.0, 0.0, 12.0]), &Make::kind(s, 150, 2), 0.35);
    for x in [-7.6, 1.0, 8.8] {
        m.b(x, 0.0, 0.0, 0.7, 21.6, 22.4, "steel_dark");
    }
}

/// A cloth on the pavement, a few things on it, and somebody who will say that they found them.
pub fn part_blanket(m: &mut M, s: &Look, f: f32) {
    let c = s.cloth.scale(0.7);
    m.r(0.0, 0.4, 0.0, 54.0, 0.6, 37.0, [0.0, 2.0, 0.0], "patchwork", c);
    let k = |i: i64| Make::of(s, 170 + i);
    // (each on its side, so that the elbow lies on the cloth as well)
    arm(m, Bit::at([-20.0, 2.6, 13.0], [89.0, 6.0, 0.0]).on([0.0; 3], [0.0, 90.0, 0.0]), &k(0), 22.0, 0.4);
    if f > 0.5 {
        arm(m, Bit::at([-12.0, 2.6, -10.0], [89.0, 174.0, 0.0]).on([0.0; 3], [0.0, 90.0, 0.0]), &k(1), 16.0, 0.7);
    }
    // hands by themselves, in order of size
    for i in 0..3 {
        let k = Make::kind(s, 180 + i, [2, 1, 0][i as usize]);
        hand(m, Bit::at([-2.0 + i as f32 * 5.4, 1.6, 4.0], [-90.0, 0.0, 0.0]), &k, 0.1 + 0.2 * i as f32);
    }
    // eyes, in a tin that had pastilles in it
    m.b(18.0, 0.7, -8.0, 9.0, 1.6, 6.6, "tin");
    for i in 0..6 {
        let (x, z) = (15.2 + (i % 3) as f32 * 2.8, -9.4 + (i / 3) as f32 * 2.8);
        m.b(x, 2.2, z, 1.8, 1.5, 1.8, "milk");
        m.t(x + 0.2, 3.6, z - 0.1, 0.9, 0.4, 0.9, "glass_dark", [hx(0x8090F0), hx(0x70C090), hx(0xE0A040)][(s.h(9 + i) * 3.0) as usize % 3]);
    }
    for i in 0..4 {
        m.r(9.0 + (i % 2) as f32 * 8.0, 0.95, 9.0 + (i / 2) as f32 * 5.0, 5.4, 0.5, 3.6, [0.0, (s.h(30 + i) - 0.5) * 40.0, 0.0], "circuit", hx(0x90A890));
    }
    m.r(-22.0, 1.1, -13.0, 8.0, 0.4, 5.0, [0.0, 14.0, 0.0], "crate", hx(0xD0B890));
    m.r(-22.0, 1.4, -13.0, 5.6, 0.2, 0.7, [0.0, 14.0, 0.0], "steel_dark", W);
}

// ---------------------------------------------------------------- what hangs

/// A body on a hook, that somebody has put a sheet of plastic over against the dust; or has not.
pub fn hung_trunk(m: &mut M, s: &Look, _: f32) {
    let k = Make::of(s, 200);
    m.b(0.0, 38.0, 0.0, 5.0, 1.6, 5.0, "steel_dark");
    m.quick(Motion::Swing { axis: Vec3::Z, by: 2.4, every: 4.6 + s.h(5) }, [0.0, 38.4, 0.0], |m| {
        m.links(0.0, 28.0, 0.0, 10.4);
        m.b(0.0, 25.2, 0.0, 1.3, 3.2, 1.3, "steel_dark");
        // (the hook goes through the ring that a head would sit on)
        m.b(0.0, 23.6, 0.0, 7.6, 1.5, 1.5, "brushed");
        trunk(m, Bit::at([0.0, 22.4, 0.0], [0.0, (s.h(6) - 0.5) * 30.0, 0.0]), &k);
        if s.tier >= 2 && s.h(7) < 0.6 {
            m.t(0.0, 1.6, 0.0, 14.4, 22.6, 9.4, "ice", hx(0xE4ECF2));
            m.t(0.0, 24.1, 0.0, 6.0, 1.3, 4.4, "ice", hx(0xE4ECF2));
        }
        if s.h(8) < 0.4 {
            arm(m, Bit::at([8.0 * if k.kind == 3 { 1.3 } else { 1.0 }, 19.0, 0.0], [0.0, 0.0, 6.0]), &k, 12.0, 0.3);
        }
    });
}
/// Arms and legs by the wrist and by the ankle on a bar, as they come off the line, turning a little.
pub fn hung_limbs(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 40.0, 0.0, 47.0, 1.8, 2.4, "steel_dark");
    for q in LR {
        m.links(q * 17.0, 41.6, 0.0, 6.4);
    }
    for i in 0..5 {
        let x = -18.4 + i as f32 * 9.2;
        let h = |n: i64| s.h(500 + i * 6 + n);
        let k = Make::of(s, 210 + i);
        m.b(x, 37.4, 0.0, 1.0, 3.0, 1.0, "brushed");
        m.b(x, 36.0, 0.0, 2.6, 1.6, 2.6, "steel_dark");
        m.quick(Motion::Swing { axis: Vec3::Y, by: 12.0, every: 5.0 + h(1) * 3.0 }, [x, 36.0, 0.0], |m| {
            let q = Bit::at([x, 35.0, 0.0], [0.0, h(2) * 90.0 - 45.0, 0.0]);
            if h(3) < 0.55 { arm(m, q, &k, 5.0 + h(4) * 14.0, h(5) * 0.5) } else { leg(m, q, &k, 4.0 + h(4) * 10.0) }
        });
    }
}

/// An arm on a stand under a lamp, going round, so that one can see it is beautiful.
pub fn limb_stand(m: &mut M, s: &Look, f: f32) {
    let on = f > 0.5;
    let rich = s.tier >= 3;
    m.drum(0.0, 0.0, 0.0, 8.4, 2.0, "steel_dark", "steel_dark", W);
    m.b(0.0, 2.0, 0.0, 11.0, 23.0, 11.0, if s.culture == 3 { "cladding_black" } else if rich { "marble" } else { "cladding_white" });
    m.b(0.0, 25.0, 0.0, 13.0, 1.4, 13.0, if rich { "brass" } else { "brushed" });
    m.drum(0.0, 26.4, 0.0, 5.4, 0.8, "steel_dark", "brushed", W);
    if on {
        m.glow(0.0, 24.2, 0.0, 11.6, 0.6, 11.6, if s.culture == 3 { "neon_bar_cyan" } else { "lamp_white" }, W);
    }
    let k = Make::kind(s, 230, if s.h(3) < 0.4 { 2 } else if s.h(3) < 0.75 { 1 } else { 0 });
    let k = k.whole();
    m.moves(on, Motion::Spin { axis: Vec3::Y, rate: 0.06 }, [0.0, 27.0, 0.0], |m| {
        m.b(0.0, 27.2, 0.0, 1.6, 3.4, 1.6, "brushed");
        // it is holding up something that is not there
        arm(m, Bit::at([0.0, 31.4, 0.0], [180.0, 0.0, 0.0]), &k, 34.0, 0.16);
    });
    m.b(0.0, 14.0, -5.8, 7.0, 4.0, 0.5, "paper");
    m.b(0.0, 16.0, -6.1, 5.0, 0.6, 0.2, "steel_dark");
    m.b(-0.6, 14.8, -6.1, 3.8, 0.5, 0.2, "steel_dark");
}

// ---------------------------------------------------------------- for the top of a bench

/// A hand somebody has taken the back off, and has gone to lunch.
pub fn open_hand(m: &mut M, s: &Look, f: f32) {
    m.t(0.0, 0.0, 0.0, 14.0, 0.7, 9.0, "rubber", RUB);
    let k = Make::kind(s, 240, if s.h(1) < 0.5 { 2 } else { 0 }).whole();
    let q = Bit::at([-4.6, 2.0, 0.0], [0.0, 0.0, 90.0]);
    q.b(m, [0.0, 0.4, 0.0], [2.3, 1.6, 2.3], "steel_dark", W);
    m.moves(f < 0.5, Motion::Swing { axis: Vec3::Y, by: 9.0, every: 0.9 }, [-4.0, 2.0, 0.0], |m| hand(m, q, &k, 0.3));
    // tendons, laid out in order
    for i in 0..4 {
        m.r(-1.0 + i as f32 * 1.5, 0.9, 3.4, 0.4, 0.3, 2.6, [0.0, 4.0, 0.0], if i % 2 == 0 { "copper" } else { "brushed" }, W);
    }
    m.r(4.8, 1.1, 2.6, 5.4, 0.7, 0.7, [0.0, 24.0, 0.0], "fruit_yellow", W);
    m.r(2.4, 1.1, 3.7, 2.8, 0.4, 0.4, [0.0, 24.0, 0.0], "brushed", W);
    m.b(5.0, 0.7, -2.8, 3.0, 1.5, 3.0, "tin");
}
/// Two by two, in a box with a felt lining, from the palest to the darkest.
pub fn eye_tray(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 15.0, 2.0, 10.0, if s.tier >= 3 { "dark_planks" } else { "plastic" });
    m.t(0.0, 1.9, 0.0, 13.6, 0.4, 8.6, "velvet", hx(0x2A3050));
    const IRIS: [u32; 8] = [0xB8D8F0, 0x6E90E8, 0x68C08C, 0x9A7AD8, 0xE8A83C, 0xB06030, 0x5A3A26, 0x24242C];
    for i in 0..8usize {
        // (somebody was short of a green one)
        if f < 0.5 && i == 2 {
            continue;
        }
        for q in LR {
            let (x, z) = (-5.2 + (i % 4) as f32 * 3.5 + q * 0.72, -2.2 + (i / 4) as f32 * 4.2);
            m.b(x, 2.2, z, 1.35, 1.2, 1.5, "milk");
            m.t(x, 3.3, z - 0.1, 0.9, 0.3, 1.0, "glass", hx(IRIS[i]));
        }
    }
}
/// A cold joint is why somebody's left hand shakes.
pub fn solder_iron(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 9.0, 4.4, 7.0, if s.tier >= 3 { "cladding_black" } else { "steel_dark" });
    m.b(-2.0, 1.2, -3.7, 3.4, 2.2, 0.4, "dial");
    m.glow(2.6, 1.8, -3.7, 0.9, 0.9, 0.4, "lamp_white", if f < 0.5 { hx(0xFF5030) } else { hx(0x60FF80) });
    // the iron, point down in a spring
    m.vessel(1.6, 4.4, 1.0, 1.9, 1.6, "brushed", W, "steel_dark", 0.4);
    m.bar([1.4, 4.6, 1.1], [2.9, 7.4, 0.1], 0.55, "brushed", W);
    m.bar([2.8, 7.2, 0.2], [3.2, 8.0, -0.1], 1.5, "steel_dark", W);
    m.bar([3.1, 7.8, 0.0], [5.2, 11.6, -1.4], 1.15, "plastic", hx(0xD0702C));
    m.swag([5.2, 11.4, -1.4], [-4.0, 3.4, 3.2], 3.0, 0.5, "rubber", RUB);
    if f < 0.5 {
        m.steam(1.6, 6.4, 1.0, 0.7);
    }
}

// ---------------------------------------------------------------- on the wall

/// Hands to choose from. They have been put up with their palms out, so that one can hold one's own against them.
pub fn hand_board(m: &mut M, s: &Look, _: f32) {
    let c = if s.culture == 3 { "cladding_black" } else { "panel_white" };
    m.b(0.0, 0.0, 0.6, 46.0, 34.0, 1.6, c);
    for (y, h) in [(0.0, 1.2), (32.8, 1.2)] {
        m.b(0.0, y, -0.4, 47.0, h, 1.0, if s.tier >= 3 { "brass" } else { "brushed" });
    }
    for i in 0..12i64 {
        let (x, y) = (-18.9 + (i % 6) as f32 * 7.6, 25.8 - (i / 6) as f32 * 15.0);
        m.b(x, y - 6.8, -0.5, 5.4, 1.4, 0.4, "paper");
        // (one is out on approval)
        if s.h(610) * 12.0 >= i as f32 && s.h(610) * 12.0 < i as f32 + 1.0 {
            m.t(x, y - 4.4, -0.42, 3.4, 5.6, 0.3, "plastic", hx(0x4A5058));
            continue;
        }
        let k = Make::kind(s, 611 + i, [0, 2, 1, 2, 1, 3][(i % 6) as usize]).whole();
        m.b(x, y - 0.2, -1.0, 2.2, 1.6, 1.8, "brushed");
        hand(m, Bit::at([x, y, -1.7], [0.0, -90.0, 0.0]), &k, 0.02);
    }
}
/// Faces to choose from. There is nothing behind them yet, and they have all been told to smile.
pub fn face_board(m: &mut M, s: &Look, f: f32) {
    let kuro = s.culture == 3;
    m.b(0.0, 0.0, 0.6, 58.0, 34.0, 1.6, if kuro { "cladding_black" } else { "steel_dark" });
    if f > 0.5 {
        for y in [0.4, 33.0] {
            m.glow(0.0, y, -0.6, 55.0, 0.6, 0.6, if kuro { "neon_bar_pink" } else { "lamp_white" }, W);
        }
    }
    let gone = (s.h(630) * 10.0) as i64;
    for i in 0..10i64 {
        let h = |n: i64| s.h(640 + i * 7 + n);
        let (x, y) = (-22.0 + (i % 5) as f32 * 11.0, 24.6 - (i / 5) as f32 * 15.4);
        m.b(x, y - 7.4, -0.5, 7.0, 1.4, 0.4, "paper");
        if i == gone {
            m.t(x, y - 4.9, -0.42, 8.6, 9.8, 0.3, "plastic", hx(0x24262A));
            for q in LR {
                m.b(x + q * 2.0, y + 0.6, -0.7, 0.8, 0.8, 0.5, "brushed");
            }
            continue;
        }
        let k = Make::kind(s, 650 + i, if h(0) < 0.5 { 2 } else if h(0) < 0.8 { 1 } else { 0 }).whole();
        let t = if k.kind == 2 { "porcelain" } else { k.shell };
        m.t(x, y - 4.8, -1.0, 9.2, 9.6, 1.6, t, k.tint);
        m.t(x, y - 5.4, -0.9, 6.6, 0.8, 1.4, t, k.tint);
        let iris = hx([0x6E90E8, 0x68C08C, 0xE8A83C, 0x9A7AD8, 0x5A3A26, 0xB8D8F0][(h(1) * 6.0) as usize % 6]);
        if k.kind == 0 {
            m.b(x, y - 0.6, -1.95, 7.4, 2.4, 0.3, "glass_dark");
            for q in LR {
                m.t(x + q * 1.9, y + 0.1, -2.1, 1.2, 1.2, 0.2, "plastic", iris);
            }
        } else {
            // eyes, and a light in them; a cheek; and a mouth, each a little differently
            let wide = 1.9 + h(2) * 0.5;
            for q in LR {
                m.b(x + q * 2.2, y - 0.9, -1.95, wide, 3.2, 0.3, "glass_dark");
                m.t(x + q * 2.2, y - 0.8, -2.1, wide * 0.76, 1.7, 0.2, "plastic", iris);
                m.b(x + q * 2.2 - 0.5, y + 1.2, -2.15, 0.7, 0.7, 0.2, "milk");
                m.t(x + q * 3.1, y - 2.4, -1.9, 1.7, 0.9, 0.2, "plastic", hx(0xE0A09C));
                m.r(x + q * 2.2, y + 3.1, -1.95, 2.2, 0.5, 0.3, [0.0, 0.0, q * (h(3) - 0.5) * 30.0], "leather", hx(0x6A4A3C));
            }
        }
        let c = hx([0x9A3A40, 0xB85A60, 0x7A2C34, 0xC87A70][(h(4) * 4.0) as usize % 4]);
        m.t(x, y - 3.9, -1.95, 1.8, 0.5, 0.3, "plastic", c);
        for q in LR {
            m.t(x + q * 1.2, y - 3.6, -1.95, 0.7, 0.5, 0.3, "plastic", c);
        }
    }
}
/// What there is in one, in four colours, with a line to every part and a word at the end of the line.
pub fn wall_chart(m: &mut M, s: &Look, _: f32) {
    let old = s.tier <= 1;
    m.t(0.0, 1.4, 0.4, 30.0, 41.0, 0.5, "paper", if old { hx(0xD8C8A0) } else { hx(0xF0F0EA) });
    for y in [0.0, 42.0] {
        m.b(0.0, y, 0.2, 32.0, 1.6, 1.4, if old { "dark_planks" } else { "steel_dark" });
    }
    m.b(0.0, 38.4, 0.0, 20.0, 1.6, 0.3, "steel_dark");
    let (red, blue, grey, dark) = (hx(0xB8463C), hx(0x3A62A8), hx(0x9AA2AA), hx(0x3A4048));
    // the outline of it, and what is inside
    for (x, y, w, h) in [(0.0, 28.4, 6.6, 7.0), (0.0, 26.8, 2.0, 1.8), (0.0, 17.0, 8.0, 10.0), (0.0, 13.6, 6.8, 3.6), (-5.6, 16.4, 2.4, 10.0), (5.6, 16.4, 2.4, 10.0), (-5.6, 9.4, 2.0, 7.4), (5.6, 9.4, 2.0, 7.4), (-2.0, 4.4, 2.8, 9.6), (2.0, 4.4, 2.8, 9.6)] {
        m.t(x, y, 0.05, w, h, 0.3, "plastic", grey);
    }
    for (x, y, w, h, c) in [(0.0f32, 31.0f32, 4.6f32, 3.0f32, blue), (-1.6, 32.0, 1.2, 1.2, dark), (1.6, 32.0, 1.2, 1.2, dark), (0.0, 20.6, 4.0, 4.4, red), (0.0, 17.6, 0.8, 3.0, dark), (-5.6, 21.0, 0.6, 5.0, blue), (5.6, 21.0, 0.6, 5.0, blue), (-2.0, 9.0, 0.6, 4.6, red), (2.0, 9.0, 0.6, 4.6, red), (0.0, 14.4, 4.6, 1.2, blue)] {
        m.t(x, y, -0.2, w, h, 0.3, "plastic", c);
    }
    for (i, (x, y, to)) in [(3.0f32, 32.4f32, 9.0f32), (-2.4, 22.6, -9.0), (6.6, 18.0, 9.0), (-2.6, 10.0, -9.0), (3.0, 6.0, 9.0), (-3.0, 30.0, -9.0)].into_iter().enumerate() {
        m.t((x + to) * 0.5, y, -0.35, (to - x).abs(), 0.3, 0.2, "plastic", dark);
        m.t(to + to.signum() * 2.2, y - 0.4, -0.35, 4.2, 1.1, 0.2, "plastic", if i % 2 == 0 { dark } else { red });
        m.t(to + to.signum() * 1.8, y - 1.8, 0.0, 3.0, 0.6, 0.3, "plastic", grey);
    }
    if old {
        // somebody has crossed out the heart
        m.r(0.0, 22.8, -0.55, 7.0, 0.7, 0.2, [0.0, 0.0, 40.0], "asphalt", W);
        m.r(0.0, 22.8, -0.6, 7.0, 0.7, 0.2, [0.0, 0.0, -38.0], "asphalt", W);
    }
}
