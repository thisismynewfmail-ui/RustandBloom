//! Furniture, goods, machines and litter.
//!
//! Each archetype is a small parametric model plus what it is *for*. The same chair
//! is a milking stool's cousin in Hearthvale and a lacquered seat in Yukimori: the
//! culture and the owner's wealth choose timber, cloth, metal, leg and trim.

use super::block::*;
use super::tex;
use crate::color::Rgb;
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Cultures, in palette order. `HUSK` is the Husbandry.
pub const CULTURES: [&str; 10] = ["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu", "husk"];

/// What a prop lets you do with it. Values feed the needs they satisfy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Use {
    None,
    Sit(f32),
    Sleep(f32),
    /// nourishment
    Eat(f32),
    /// thirst quenched, alertness, alcohol
    Drink(f32, f32, f32),
    Read(f32),
    /// fun
    Play(f32),
    Music(f32),
    /// pleasure of looking
    Admire(f32),
    Wash(f32),
    Relieve,
    Cook(f32),
    Store(u8),
    /// switchable light
    Light,
    Warm(f32),
    Tool,
    Phone,
    Vend,
    Groom(f32),
    Write,
    Hide,
    Dread(f32),
}

/// An object standing in the world.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Prop {
    pub id: u32,
    pub kind: u16,
    /// world position of the bottom centre
    pub pos: [f32; 3],
    pub yaw: f32,
    pub culture: u8,
    /// 0 destitute .. 4 opulent
    pub tier: u8,
    pub seed: u32,
    /// how full a vessel is, or whether a lamp is lit
    pub fill: f32,
    /// person who owns it; 0 is nobody
    pub owner: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub p: [Vec3; 4],
    pub n: Vec3,
    pub uv: [Vec2; 4],
    pub layer: u16,
    pub tint: [u8; 3],
    pub flags: u8,
}
pub const Q_GLOW: u8 = 1;
pub const Q_CUT: u8 = 2;
pub const Q_BLEND: u8 = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Leg { Square, Turned, Metal, Sled, Low, Bone }

/// Materials resolved for one culture and wealth.
#[derive(Clone)]
pub struct Look {
    wood: &'static str,
    wood2: &'static str,
    panel: &'static str,
    metal: &'static str,
    trim: Option<&'static str>,
    cloth: Rgb,
    cloth2: Rgb,
    leg: Leg,
    tier: u8,
    wear: f32,
    seed: u32,
    culture: u8,
}

impl Look {
    pub fn new(culture: u8, tier: u8, seed: u32) -> Look {
        let t = tier.min(4) as usize;
        let h = |k: i64| hash01(seed as u64, &[k]);
        let pick = |v: &[u32], k: i64| Rgb::hex(v[(h(k) * v.len() as f32) as usize % v.len()]);
        type Row = ([&'static str; 5], [&'static str; 5], &'static [u32], &'static [u32], Leg);
        let (woods, metals, cl, cl2, leg): Row = match culture {
            0 => (["grey_planks", "spruce_planks", "oak_planks", "birch_planks", "cherry_planks"], ["rust_plate", "steel_dark", "steel_dark", "copper", "brass"], &[0x9C4A32, 0x4D6240, 0xB98A3E, 0x4A5F78], &[0xE8DCC0, 0xD8C8A0], Leg::Square),
            1 => (["grey_planks", "oak_planks", "teak_planks", "dark_planks", "dark_planks"], ["steel_dark", "steel", "brass", "brass", "gold"], &[0x7A1F33, 0x243C6E, 0x1F5A4A, 0xC79A3A], &[0xEDE4D0, 0xD8B863], Leg::Turned),
            2 => (["crate", "birch_planks", "birch_planks", "teak_planks", "dark_planks"], ["steel", "brushed", "brushed", "steel_dark", "brass"], &[0xE0B030, 0x4A6A92, 0x8C939C, 0xC8503C], &[0xF0EEE8, 0x30343C], Leg::Metal),
            3 => (["corrugated_rust", "steel_dark", "cladding_black", "cladding_black", "cladding_black"], ["rust_plate", "steel_dark", "steel", "brushed", "brushed"], &[0xFF3D81, 0x21C6D1, 0x8A4DFF, 0x24262C], &[0x2E3038, 0xB7F22A], Leg::Metal),
            4 => (["grey_planks", "spruce_planks", "dark_planks", "dark_planks", "dark_planks"], ["rust_plate", "steel_dark", "steel_dark", "steel", "gold"], &[0x5C1F2A, 0x2F3A52, 0x3E4A34, 0x4A3A5A], &[0xB8A888, 0xC8A04A], Leg::Square),
            5 => (["grey_planks", "spruce_planks", "red_lacquer", "dark_planks", "red_lacquer"], ["steel_dark", "steel_dark", "brass", "brass", "gold"], &[0xC23B3B, 0x2F4E77, 0x3D6A5E, 0x6B4E7E], &[0xEDE4D0, 0xE8C8D0], Leg::Low),
            6 => (["grey_planks", "crate", "spruce_planks", "oak_planks", "teak_planks"], ["rust_heavy", "rust_plate", "steel_dark", "copper", "brass"], &[0x6B5138, 0x8A5A2E, 0x4C4A38, 0xB07A2E], &[0xC8B48A, 0x9A8A70], Leg::Square),
            7 => (["grey_planks", "grey_planks", "crate", "oak_planks", "teak_planks"], ["rust_heavy", "rust_heavy", "rust_plate", "steel", "verdigris"], &[0x4E7A80, 0x9A6A4A, 0x5A6A5A, 0xB04A3A], &[0xD8CDB0, 0x8A98A0], Leg::Square),
            8 => (["palm_log", "sandstone", "sandstone_brick", "marble", "black_marble"], ["copper", "copper", "brass", "gold", "gold"], &[0x9C5B3C, 0x3F7C80, 0xD8A83A, 0x6E2A3A], &[0xE6DCC4, 0xC8A04A], Leg::Sled),
            _ => (["rust_heavy", "rust_plate", "bio_plate", "bio_rib", "bio_bone"], ["rust_heavy", "rust_plate", "bio_plate", "steel_dark", "bio_bone"], &[0x7A3438, 0x5A2A2E, 0x8A6A5A, 0x3A3438], &[0xB8A890, 0x6E2A30], Leg::Bone),
        };
        let wood = woods[t];
        Look {
            wood,
            wood2: woods[(t + 1).min(4)],
            panel: match (culture, t) {
                (3, _) => "steel_dark",
                (9, _) => "bio_plate",
                (8, _) => "sandstone_glyph",
                (2, 0..=2) => "panel_white",
                (_, 0..=1) => wood,
                (_, 2) => "panel_oak",
                _ => "panel_dark",
            },
            metal: metals[t],
            trim: (t >= 3).then_some(if t == 4 { metals[4] } else { metals[3] }),
            cloth: pick(cl, 1),
            cloth2: pick(cl2, 2),
            leg,
            tier: t as u8,
            wear: [0.72, 0.86, 0.96, 1.0, 1.0][t],
            seed,
            culture,
        }
    }
    fn h(&self, k: i64) -> f32 {
        hash01(self.seed as u64, &[k, 99])
    }
}

/// Model under construction. Units are texels; origin bottom centre, front is -z.
pub struct M {
    pub q: Vec<Quad>,
    s: Look,
    glow: bool,
}

pub(crate) const W: Rgb = Rgb(255, 255, 255);

impl M {
    pub(crate) fn fresh(culture: u8, tier: u8, seed: u32) -> M {
        M { q: Vec::with_capacity(48), s: Look::new(culture, tier, seed), glow: false }
    }
    #[allow(clippy::too_many_arguments)]
    fn raw(&mut self, c: Vec3, s: Vec3, rot: Quat, tx: [&str; 3], tint: Rgb) {
        let h = s * 0.5;
        let ids = [tex::id(tx[0]), tex::id(tx[1]), tex::id(tx[2])];
        let glass = |n: &str| if n.starts_with("glass") || n == "bio_membrane" || n == "ice" || n == "water" { Q_BLEND } else { 0 };
        let cut = |n: &str| if matches!(n, "bars" | "grate" | "chain" | "fire" | "leaves_oak" | "leaves_palm" | "fern" | "bio_grate" | "vine") { Q_CUT } else { 0 };
        let g = if self.glow { Q_GLOW } else { 0 };
        let tint = if self.s.wear < 1.0 && !self.glow { tint.scale(self.s.wear) } else { tint };
        let off = Vec2::new((self.q.len() as f32 * 5.0) % 11.0, (self.q.len() as f32 * 3.0) % 7.0);
        let mut face = |n: Vec3, r: Vec3, u: Vec3, layer: u16, fl: u8| {
            let (hw, hh) = ((r * h).length(), (u * h).length());
            let o = c + rot * (n * h);
            let (rr, uu) = (rot * (r * h), rot * (u * h));
            // small parts sample from inside the texture, whole faces from its corner
            let base = if hw * 2.0 > 26.0 || hh * 2.0 > 26.0 { Vec2::ZERO } else { off };
            let e = |a: f32, b: f32| base + Vec2::new(a, b);
            self.q.push(Quad {
                p: [o - rr + uu, o - rr - uu, o + rr - uu, o + rr + uu],
                n: rot * n,
                uv: [e(0.0, 0.0), e(0.0, hh * 2.0), e(hw * 2.0, hh * 2.0), e(hw * 2.0, 0.0)].map(|v| v / 32.0),
                layer,
                tint: [tint.0, tint.1, tint.2],
                flags: fl | g,
            });
        };
        let (ft, fs, fb) = (glass(tx[0]) | cut(tx[0]), glass(tx[1]) | cut(tx[1]), glass(tx[2]) | cut(tx[2]));
        face(Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y, ids[1], fs);
        face(Vec3::Z, Vec3::X, Vec3::Y, ids[1], fs);
        face(Vec3::NEG_X, Vec3::Z, Vec3::Y, ids[1], fs);
        face(Vec3::X, Vec3::NEG_Z, Vec3::Y, ids[1], fs);
        face(Vec3::Y, Vec3::NEG_X, Vec3::Z, ids[0], ft);
        face(Vec3::NEG_Y, Vec3::NEG_X, Vec3::NEG_Z, ids[2], fb);
    }
    /// What a wheelwright of this people and purse works in: frame, boards, iron and cloth.
    pub(crate) fn stock(&self) -> (&'static str, &'static str, &'static str, Rgb) {
        (self.s.wood, self.s.wood2, self.s.metal, self.s.cloth)
    }
    /// Box by bottom centre.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn b(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, t: &str) {
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(w, h, d), Quat::IDENTITY, [t; 3], W);
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn t(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, t: &str, c: Rgb) {
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(w, h, d), Quat::IDENTITY, [t; 3], c);
    }
    /// Different top.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn k(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, top: &str, side: &str) {
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(w, h, d), Quat::IDENTITY, [top, side, side], W);
    }
    /// Rotated about its centre, degrees x y z.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn r(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, e: [f32; 3], t: &str, c: Rgb) {
        let q = Quat::from_euler(glam::EulerRot::YXZ, e[1].to_radians(), e[0].to_radians(), e[2].to_radians());
        self.raw(Vec3::new(x, y, z), Vec3::new(w, h, d), q, [t; 3], c);
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn glow(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, t: &str, c: Rgb) {
        self.glow = true;
        self.t(x, y, z, w, h, d, t, c);
        self.glow = false;
    }
    /// Eight-sided drum built from two crossed boxes.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn drum(&mut self, x: f32, y: f32, z: f32, r: f32, h: f32, top: &str, side: &str, c: Rgb) {
        let a = r * 2.0;
        let b = r * 1.42;
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(a, h, a * 0.62), Quat::IDENTITY, [top, side, side], c);
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(a * 0.62, h * 0.996, a), Quat::IDENTITY, [top, side, side], c);
        self.raw(Vec3::new(x, y + h * 0.5, z), Vec3::new(b, h * 0.992, b), Quat::IDENTITY, [top, side, side], c);
    }
    fn legs(&mut self, w: f32, d: f32, h: f32, t: f32) {
        let s = self.s.clone();
        let (x, z) = (w * 0.5 - t * 0.5, d * 0.5 - t * 0.5);
        match s.leg {
            Leg::Sled => {
                for q in [-1.0, 1.0] {
                    self.b(q * (x - 1.0), 0.0, 0.0, t * 1.8, h, d * 0.8, s.wood);
                }
            }
            Leg::Metal => {
                for q in [-1.0, 1.0] {
                    for p in [-1.0, 1.0] {
                        self.r(q * x, h * 0.5, p * z, t * 0.6, h * 1.02, t * 0.6, [p * 5.0, 0.0, q * 5.0], s.metal, W);
                    }
                }
            }
            Leg::Turned => {
                for q in [-1.0, 1.0] {
                    for p in [-1.0, 1.0] {
                        self.b(q * x, 0.0, p * z, t * 0.8, h, t * 0.8, s.wood);
                        self.b(q * x, h * 0.55, p * z, t * 1.35, h * 0.16, t * 1.35, s.wood);
                        self.b(q * x, 0.0, p * z, t * 1.3, h * 0.12, t * 1.3, s.trim.unwrap_or(s.wood));
                    }
                }
            }
            Leg::Bone => {
                for q in [-1.0, 1.0] {
                    for p in [-1.0, 1.0] {
                        self.r(q * x, h * 0.5, p * z, t * 0.8, h * 1.05, t * 0.8, [p * 9.0, 0.0, q * 9.0], "bio_bone", W);
                        self.b(q * (x + 0.4), 0.0, p * (z + 0.4), t * 1.4, 1.6, t * 1.4, "bio_bone");
                    }
                }
            }
            _ => {
                for q in [-1.0, 1.0] {
                    for p in [-1.0, 1.0] {
                        // the poorest furniture has a short leg on a wedge
                        let lame = s.tier == 0 && q > 0.0 && p > 0.0;
                        self.b(q * x, if lame { 1.2 } else { 0.0 }, p * z, t, h - if lame { 1.2 } else { 0.0 }, t, s.wood);
                        if lame {
                            self.b(q * x, 0.0, p * z, t * 1.6, 1.2, t * 1.4, "crate");
                        }
                    }
                }
                if s.tier >= 1 && h > 8.0 {
                    self.b(0.0, h * 0.24, 0.0, w - t * 2.0, 1.2, 1.4, s.wood);
                }
            }
        }
    }
    /// Table or seat top with the trim its owner can afford.
    fn slab(&mut self, y: f32, w: f32, d: f32, h: f32) {
        let s = self.s.clone();
        self.b(0.0, y, 0.0, w, h, d, s.wood2);
        if let Some(t) = s.trim {
            for q in [-1.0, 1.0] {
                self.b(0.0, y + h * 0.25, q * (d * 0.5), w + 0.5, h * 0.4, 0.5, t);
                self.b(q * (w * 0.5), y + h * 0.25, 0.0, 0.5, h * 0.4, d + 0.5, t);
            }
        }
    }
    fn liquid(&mut self, y: f32, r: f32, t: &str) {
        self.b(0.0, y, 0.0, r * 2.0, 0.3, r * 2.0, t);
    }
    fn screen(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32) {
        self.glow(x, y, z, w, h, 0.4, "screen", W);
    }
}

pub struct Def {
    pub name: &'static str,
    pub what: Use,
    /// Fits in a hand and goes in a bag.
    pub carry: bool,
    pub solid: bool,
    /// footprint and height, texels
    pub size: [f32; 3],
    pub value: f32,
    pub beauty: f32,
    /// room and trade tags
    pub tags: &'static [&'static str],
    build: fn(&mut M, f32),
}

macro_rules! props {
    ($($id:ident $n:literal $u:expr, $c:literal $so:literal [$w:literal $h:literal $d:literal] $v:literal $b:literal [$($t:literal)*] |$m:ident, $s:ident, $f:ident| $body:block)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u16)]
        enum Px { $($id),*, COUNT }
        pub mod p { $(pub const $id: u16 = super::Px::$id as u16;)* }
        pub const COUNT_P: usize = Px::COUNT as usize;
        pub static DEFS: [Def; COUNT_P] = [$(Def {
            name: $n, what: $u, carry: $c, solid: $so, size: [$w, $h, $d], value: $v, beauty: $b, tags: &[$($t),*],
            build: |$m: &mut M, $f: f32| { let _ = $f; #[allow(unused_variables)] let $s = $m.s.clone(); $body },
        }),*];
    };
}
use Use::*;

props! {
    // ---- seating -----------------------------------------------------------
    STOOL "stool" Sit(0.35), false true [11.0 15.0 11.0] 4.0 0.0 ["seat" "bar" "work"] |m, s, f| { m.legs(10.0, 10.0, 13.0, 2.0); m.slab(13.0, 11.0, 11.0, 2.0); }
    CHAIR "chair" Sit(0.55), false true [13.0 32.0 13.0] 9.0 0.1 ["seat" "dining" "study"] |m, s, f| {
        let l = s.leg == Leg::Low;
        let h = if l { 4.0 } else { 14.0 };
        m.legs(13.0, 13.0, h, 2.0); m.slab(h, 13.0, 13.0, 2.0);
        if s.tier >= 2 { m.t(0.0, h + 2.0, 0.0, 11.5, 1.4, 11.5, "cloth", s.cloth); }
        let top = 15.0 + s.tier as f32 * 1.2;
        for q in [-1.0, 1.0] { m.b(q * 5.4, h + 2.0, 5.6, 1.8, top, 1.8, s.wood); }
        match s.leg { Leg::Metal => m.t(0.0, h + 7.0, 5.6, 12.0, top - 6.0, 1.4, "plastic", s.cloth), Leg::Turned => { m.t(0.0, h + 5.0, 5.6, 9.0, top - 5.0, 1.2, "cloth", s.cloth); m.b(0.0, h + top + 0.5, 5.6, 13.0, 2.0, 2.2, s.trim.unwrap_or(s.wood)); } _ => for i in 0..3 { m.b(0.0, h + 5.0 + i as f32 * 4.6, 5.6, 10.0, 2.6, 1.0, s.wood2); } } }
    BAR_STOOL "bar stool" Sit(0.4), false true [11.0 26.0 11.0] 12.0 0.1 ["bar"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 5.0, 1.2, s.metal, s.metal, W); m.b(0.0, 1.2, 0.0, 2.0, 21.0, 2.0, s.metal); m.b(0.0, 7.0, -3.0, 7.0, 1.0, 1.0, s.metal); m.drum(0.0, 22.0, 0.0, 5.4, 3.0, "leather", "leather", W); }
    ARMCHAIR "armchair" Sit(0.95), false true [22.0 28.0 20.0] 40.0 0.3 ["seat" "living"] |m, s, f| { m.legs(19.0, 17.0, 4.0, 2.4); m.t(0.0, 4.0, 0.0, 21.0, 7.0, 19.0, "cloth", s.cloth); m.t(0.0, 11.0, -1.5, 14.0, 3.0, 14.0, "cloth", s.cloth.shift(0.05, 1.0, 0.0)); m.t(0.0, 10.0, 7.6, 20.0, 18.0, 4.5, "cloth", s.cloth); for q in [-1.0, 1.0] { m.t(q * 8.8, 10.0, -1.0, 4.0, 7.5, 16.0, "cloth", s.cloth.shift(-0.03, 1.0, 0.0)); if let Some(t) = s.trim { m.b(q * 8.8, 10.5, -9.2, 3.0, 6.0, 0.6, t); } } }
    SOFA "sofa" Sit(1.0), false true [50.0 28.0 20.0] 80.0 0.35 ["living" "cafe"] |m, s, f| { m.legs(46.0, 17.0, 4.0, 2.6); m.t(0.0, 4.0, 0.0, 49.0, 7.0, 19.0, "cloth", s.cloth); for i in 0..3 { m.t((i as f32 - 1.0) * 14.0, 11.0, -1.5, 13.4, 3.0, 14.5, "cloth", s.cloth.shift(0.05, 1.0, 0.0)); m.t((i as f32 - 1.0) * 14.0, 13.5, 5.6, 13.4, 12.0, 3.4, "cloth", s.cloth.shift(0.03, 1.0, 0.0)); } m.t(0.0, 10.0, 8.0, 48.0, 17.0, 3.6, "cloth", s.cloth); for q in [-1.0, 1.0] { m.t(q * 22.8, 10.0, -1.0, 4.0, 7.5, 17.0, "cloth", s.cloth.shift(-0.03, 1.0, 0.0)); } }
    BENCH "bench" Sit(0.5), false true [46.0 26.0 15.0] 16.0 0.1 ["seat" "park" "hall" "temple"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 19.0, 0.0, 0.0, 2.6, 13.0, 12.0, s.metal); m.r(q * 19.0, 19.0, 6.0, 2.4, 14.0, 2.0, [-10.0, 0.0, 0.0], s.metal, W); } for i in 0..3 { m.b(0.0, 13.0, -4.0 + i as f32 * 4.2, 46.0, 1.6, 3.6, s.wood2); } for i in 0..2 { m.r(0.0, 18.5 + i as f32 * 5.0, 5.6 + i as f32 * 0.9, 46.0, 3.6, 1.4, [-10.0, 0.0, 0.0], s.wood2, W); } }
    PEW "pew" Sit(0.3), false true [62.0 30.0 17.0] 24.0 0.2 ["temple"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 30.0, 0.0, 1.0, 2.0, 27.0, 16.0, s.panel); } m.b(0.0, 12.0, -1.0, 60.0, 2.0, 12.0, s.wood); m.b(0.0, 8.0, 7.0, 60.0, 21.0, 1.6, s.panel); m.b(0.0, 29.0, 7.0, 60.0, 1.6, 3.6, s.wood2); }
    THRONE "throne" Sit(0.8), false true [26.0 58.0 24.0] 600.0 0.9 ["noble" "hall"] |m, s, f| { m.b(0.0, 0.0, 0.0, 28.0, 4.0, 26.0, "marble"); m.b(0.0, 4.0, 0.0, 22.0, 11.0, 19.0, s.panel); m.t(0.0, 15.0, -1.0, 17.0, 3.0, 15.0, "cloth", s.cloth); m.b(0.0, 15.0, 8.0, 22.0, 36.0, 3.0, s.panel); m.t(0.0, 19.0, 6.2, 15.0, 26.0, 1.2, "cloth", s.cloth); for q in [-1.0, 1.0] { m.b(q * 9.8, 15.0, 0.0, 3.4, 9.0, 16.0, "gold"); m.b(q * 9.8, 15.0, 8.0, 3.8, 41.0, 4.0, "gold"); m.r(q * 9.8, 58.0, 8.0, 3.0, 3.0, 3.0, [45.0, 45.0, 0.0], "gold", W); } m.r(0.0, 53.0, 8.0, 9.0, 9.0, 3.0, [0.0, 0.0, 45.0], "gold", W); }
    CUSHION "floor cushion" Sit(0.5), true false [17.0 4.0 17.0] 6.0 0.2 ["seat" "tea" "living"] |m, s, f| { m.t(0.0, 0.0, 0.0, 16.0, 3.4, 16.0, "cloth", s.cloth); m.t(0.0, 3.0, 0.0, 3.0, 0.8, 3.0, "cloth", s.cloth2); }
    ROCKER "rocking chair" Sit(0.8), false true [18.0 38.0 24.0] 26.0 0.3 ["living" "porch"] |m, s, f| { for q in [-1.0, 1.0] { m.r(q * 7.4, 1.6, -6.0, 1.6, 1.6, 13.0, [8.0, 0.0, 0.0], s.wood, W); m.r(q * 7.4, 1.6, 6.0, 1.6, 1.6, 13.0, [-8.0, 0.0, 0.0], s.wood, W); m.b(q * 7.4, 1.6, -5.0, 1.6, 18.0, 1.6, s.wood); m.b(q * 7.4, 19.0, 0.0, 2.2, 1.4, 14.0, s.wood2); } m.b(0.0, 12.0, 0.0, 16.0, 1.8, 14.0, s.wood2); for i in 0..5 { m.r(-6.0 + i as f32 * 3.0, 26.0, 7.8, 1.2, 26.0, 1.0, [-9.0, 0.0, 0.0], s.wood, W); } m.r(0.0, 38.0, 9.8, 16.0, 3.0, 1.6, [-9.0, 0.0, 0.0], s.wood2, W); }
    // ---- tables ------------------------------------------------------------
    TABLE "table" Use::None, false true [30.0 25.0 30.0] 16.0 0.1 ["dining" "kitchen" "cafe"] |m, s, f| { let h = if s.leg == Leg::Low { 9.0 } else { 23.0 }; m.legs(28.0, 28.0, h, 3.0); m.slab(h, 30.0, 30.0, 2.4); if s.culture == 2 && s.tier == 2 { m.b(0.0, h + 2.4, 0.0, 31.0, 0.5, 31.0, "gingham"); for q in [-1.0, 1.0] { m.b(q * 15.4, h - 5.0, 0.0, 0.5, 7.6, 31.0, "gingham"); m.b(0.0, h - 5.0, q * 15.4, 31.0, 7.6, 0.5, "gingham"); } } }
    LONG_TABLE "long table" Use::None, false true [62.0 25.0 30.0] 30.0 0.15 ["dining" "hall"] |m, s, f| { let h = if s.leg == Leg::Low { 9.0 } else { 23.0 }; m.legs(58.0, 28.0, h, 3.4); m.slab(h, 62.0, 30.0, 2.6); if s.tier >= 3 { m.t(0.0, h + 2.6, 0.0, 62.4, 0.4, 11.0, "cloth", s.cloth); } }
    LOW_TABLE "low table" Use::None, false true [30.0 13.0 20.0] 14.0 0.2 ["living" "tea"] |m, s, f| { m.legs(28.0, 18.0, 10.0, 2.6); m.slab(10.0, 30.0, 20.0, 2.2); }
    SIDE_TABLE "side table" Store(2), false true [14.0 22.0 14.0] 10.0 0.1 ["bedroom" "living"] |m, s, f| { m.legs(13.0, 13.0, 8.0, 1.8); m.b(0.0, 8.0, 0.0, 13.0, 10.0, 13.0, s.panel); m.slab(18.0, 14.0, 14.0, 1.8); m.b(0.0, 13.0, -6.9, 2.4, 1.0, 0.8, s.metal); }
    DESK "writing desk" Write, false true [44.0 26.0 22.0] 34.0 0.2 ["study" "office"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 16.0, 0.0, 1.0, 11.0, 22.0, 18.0, s.panel); for i in 0..3 { m.b(q * 16.0, 4.0 + i as f32 * 6.4, -8.2, 3.0, 1.0, 0.8, s.metal); } } m.slab(22.0, 44.0, 22.0, 2.4); m.b(0.0, 14.0, 9.0, 22.0, 8.0, 1.4, s.wood); }
    // ---- storage -----------------------------------------------------------
    WARDROBE "wardrobe" Store(12), false true [34.0 60.0 18.0] 46.0 0.2 ["bedroom"] |m, s, f| { m.b(0.0, 0.0, 0.0, 34.0, 3.0, 17.0, s.wood); m.b(0.0, 3.0, 0.6, 33.0, 53.0, 16.0, s.wood); for q in [-1.0, 1.0] { m.b(q * 8.0, 5.0, -7.8, 15.0, 49.0, 1.2, s.panel); m.b(q * 1.4, 28.0, -8.8, 0.9, 4.0, 0.9, s.metal); } m.b(0.0, 56.0, 0.0, 36.0, 3.0, 19.0, s.trim.unwrap_or(s.wood2)); }
    DRESSER "chest of drawers" Store(8), false true [32.0 28.0 16.0] 28.0 0.15 ["bedroom"] |m, s, f| { m.legs(30.0, 14.0, 3.0, 2.4); m.b(0.0, 3.0, 0.0, 31.0, 22.0, 15.0, s.wood); for i in 0..3 { m.b(0.0, 4.4 + i as f32 * 6.9, -7.6, 28.0, 6.0, 0.9, s.wood2); for q in [-1.0, 1.0] { m.b(q * 7.0, 6.8 + i as f32 * 6.9, -8.3, 2.6, 1.0, 0.8, s.metal); } } m.slab(25.0, 32.0, 16.0, 2.0); }
    BOOKCASE "bookcase" Read(0.7), false true [32.0 62.0 11.0] 60.0 0.5 ["study" "library" "living"] |m, s, f| { m.b(0.0, 0.0, 4.6, 31.0, 60.0, 1.4, s.wood); for q in [-1.0, 1.0] { m.b(q * 15.2, 0.0, 0.0, 1.6, 60.0, 10.0, s.wood); } for i in 0..5 { m.b(0.0, i as f32 * 14.6, 0.0, 30.0, 1.4, 10.0, s.wood2); } for i in 0..4 { m.b(0.0, 1.4 + i as f32 * 14.6, 0.6, 28.6, 11.6, 6.6, "books"); } m.b(0.0, 60.0, 0.0, 33.0, 2.0, 11.6, s.trim.unwrap_or(s.wood2)); }
    SHELF "wall shelf" Store(4), false false [30.0 8.0 9.0] 8.0 0.15 ["kitchen" "shop" "wall"] |m, s, f| { m.b(0.0, 6.0, 0.0, 30.0, 1.6, 8.4, s.wood2); for q in [-1.0, 1.0] { m.b(q * 11.0, 0.0, 3.0, 1.4, 6.0, 2.0, s.metal); m.b(q * 11.0, 4.6, 0.0, 1.4, 1.4, 7.0, s.metal); } }
    CABINET "cabinet" Store(8), false true [30.0 56.0 14.0] 40.0 0.25 ["kitchen" "dining" "clinic"] |m, s, f| { m.b(0.0, 0.0, 0.0, 30.0, 24.0, 14.0, s.panel); m.slab(24.0, 31.0, 15.0, 1.6); m.b(0.0, 25.6, 6.0, 29.0, 28.0, 1.2, s.wood); for q in [-1.0, 1.0] { m.b(q * 14.2, 25.6, 2.0, 1.4, 28.0, 9.0, s.wood); m.b(q * 7.0, 27.0, -2.2, 13.0, 25.0, 0.8, "glass_pane"); } m.b(0.0, 39.0, 2.0, 27.0, 1.2, 8.0, s.wood2); for i in 0..5 { m.t(-10.0 + i as f32 * 5.0, 26.0, 2.0, 3.0, 5.0 + (i % 2) as f32 * 2.0, 3.0, "ceramic", [s.cloth, W, s.cloth2][i % 3]); } m.b(0.0, 53.6, 1.0, 31.0, 2.2, 12.0, s.trim.unwrap_or(s.wood)); }
    BARREL "barrel" Store(6), false true [18.0 25.0 18.0] 9.0 0.0 ["tavern" "cellar" "dock" "farm"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 7.8, 24.0, s.wood, "barrel", W); m.drum(0.0, 7.0, 0.0, 8.8, 10.0, s.wood, "barrel", W); }
    CRATE_S "crate" Store(6), false true [18.0 18.0 18.0] 5.0 -0.1 ["shop" "dock" "cellar" "mine"] |m, s, f| { m.b(0.0, 0.0, 0.0, 18.0, 18.0, 18.0, "crate"); }
    SACK "sack of grain" Store(3), true true [13.0 16.0 12.0] 5.0 0.0 ["farm" "mill" "cellar"] |m, s, f| { m.t(0.0, 0.0, 0.0, 13.0, 12.0, 11.0, "cloth_twill", Rgb::hex(0xC8B083)); m.t(0.0, 12.0, 0.0, 8.0, 3.0, 7.0, "cloth_twill", Rgb::hex(0xB89E70)); m.t(0.0, 14.0, 0.0, 10.0, 2.0, 9.0, "cloth_twill", Rgb::hex(0xC8B083)); }
    BASKET "basket" Store(3), true false [13.0 9.0 13.0] 4.0 0.1 ["farm" "kitchen" "market"] |m, s, f| { m.k(0.0, 0.0, 0.0, 11.0, 7.0, 11.0, "coarse_dirt", "hay"); m.b(0.0, 6.6, -5.4, 13.0, 1.8, 1.6, "hay"); m.b(0.0, 6.6, 5.4, 13.0, 1.8, 1.6, "hay"); m.b(-5.6, 6.6, 0.0, 1.6, 1.8, 11.0, "hay"); m.b(5.6, 6.6, 0.0, 1.6, 1.8, 11.0, "hay"); }
    TRUNK "travelling trunk" Store(10), false true [28.0 16.0 16.0] 22.0 0.2 ["bedroom" "inn"] |m, s, f| { m.b(0.0, 0.0, 0.0, 28.0, 10.0, 15.0, "leather"); m.b(0.0, 10.0, 0.0, 28.6, 5.0, 15.6, "leather"); for q in [-1.0, 1.0] { m.b(q * 9.0, 0.0, 0.0, 2.0, 15.4, 16.2, s.metal); } m.b(0.0, 8.0, -8.0, 4.0, 4.0, 0.8, "brass"); }
    COAT_RACK "coat stand" Store(3), false true [14.0 56.0 14.0] 9.0 0.05 ["hall" "office"] |m, s, f| { m.b(0.0, 0.0, 0.0, 13.0, 1.6, 2.4, s.wood); m.b(0.0, 0.0, 0.0, 2.4, 1.6, 13.0, s.wood); m.b(0.0, 1.0, 0.0, 2.0, 54.0, 2.0, s.wood); for i in 0..4 { let a = i as f32 * 90.0; m.r((a.to_radians()).sin() * 3.6, 50.0, (a.to_radians()).cos() * 3.6, 1.2, 1.2, 7.0, [-30.0, a, 0.0], s.wood, W); } m.t(3.4, 28.0, 1.0, 6.0, 21.0, 4.0, "cloth", s.cloth); }
    WEAPON_RACK "weapon rack" Tool, false true [36.0 44.0 9.0] 50.0 0.2 ["guard" "smith" "armory"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 16.0, 0.0, 1.0, 2.6, 42.0, 5.0, s.wood); } for y in [10.0, 32.0] { m.b(0.0, y, 1.0, 32.0, 2.4, 3.0, s.wood); } for i in 0..4 { let x = -11.0 + i as f32 * 7.4; if i % 2 == 0 { m.b(x, 3.0, -1.4, 1.4, 38.0, 1.4, "spruce_planks"); m.r(x, 42.0, -1.4, 3.0, 6.0, 0.9, [0.0, 0.0, 0.0], "brushed", W); } else { m.b(x, 14.0, -1.4, 2.6, 24.0, 0.8, "brushed"); m.b(x, 12.4, -1.4, 7.0, 1.6, 1.6, "brass"); m.b(x, 7.0, -1.4, 1.6, 6.0, 1.6, "leather"); } } }
    LOCKER "locker" Store(6), false true [14.0 58.0 16.0] 18.0 -0.1 ["guard" "mine" "gym" "police"] |m, s, f| { m.t(0.0, 0.0, 0.0, 14.0, 58.0, 15.0, "brushed", Rgb::hex(0x9AB0BC)); for i in 0..3 { m.b(0.0, 48.0 + i as f32 * 2.4, -7.7, 7.0, 1.0, 0.5, "steel_dark"); } m.b(4.6, 28.0, -7.9, 1.2, 4.0, 1.0, "steel_dark"); }
    FILES "filing cabinet" Store(6), false true [16.0 42.0 20.0] 20.0 -0.05 ["office" "police"] |m, s, f| { m.t(0.0, 0.0, 0.0, 16.0, 42.0, 19.0, "brushed", Rgb::hex(0xB4B8B4)); for i in 0..4 { m.t(0.0, 1.4 + i as f32 * 10.2, -9.7, 14.4, 9.2, 0.8, "brushed", Rgb::hex(0xCBCEC8)); m.b(0.0, 6.0 + i as f32 * 10.2, -10.4, 4.0, 1.0, 0.9, "steel_dark"); m.b(0.0, 8.0 + i as f32 * 10.2, -10.2, 4.6, 1.8, 0.3, "paper"); } }
    SAFE "safe" Store(4), false true [20.0 24.0 20.0] 160.0 0.1 ["bank" "office"] |m, s, f| { m.b(0.0, 0.0, 0.0, 20.0, 24.0, 19.0, "steel_dark"); m.b(0.0, 2.0, -9.8, 16.0, 20.0, 1.0, "steel"); m.r(0.0, 12.0, -11.0, 6.0, 1.2, 1.2, [0.0, 0.0, 0.0], "brass", W); m.r(0.0, 12.0, -11.0, 1.2, 6.0, 1.2, [0.0, 0.0, 0.0], "brass", W); }
    WINE_RACK "wine rack" Store(8), false true [30.0 40.0 12.0] 44.0 0.4 ["tavern" "cellar" "dining"] |m, s, f| { m.b(0.0, 0.0, 5.0, 30.0, 40.0, 1.2, s.wood); for i in 0..5 { m.b(0.0, i as f32 * 9.4, 0.0, 30.0, 1.4, 10.0, s.wood2); } for q in [-1.0, 1.0] { m.b(q * 14.4, 0.0, 0.0, 1.4, 40.0, 10.0, s.wood); } for r in 0..4 { for c in 0..4 { m.t(-10.0 + c as f32 * 6.6, 2.4 + r as f32 * 9.4, -1.0, 3.6, 3.6, 9.0, "glass_dark", [Rgb::hex(0x2E5A34), Rgb::hex(0x5A1A24)][(r + c) % 2]); m.b(-10.0 + c as f32 * 6.6, 3.4 + r as f32 * 9.4, -6.2, 1.4, 1.4, 2.0, "wax"); } } }
    // ---- beds --------------------------------------------------------------
    BED "bed" Sleep(0.8), false true [30.0 26.0 62.0] 40.0 0.3 ["bedroom"] |m, s, f| { let low = s.leg == Leg::Low; let y = if low { 1.0 } else { 7.0 }; if !low { m.b(0.0, 3.0, 0.0, 30.0, 6.0, 60.0, s.wood); for q in [-1.0, 1.0] { for p in [-1.0, 1.0] { m.b(q * 13.6, 0.0, p * 29.0, 3.0, 9.0, 3.0, s.wood); } } m.b(0.0, 6.0, 30.0, 31.0, 16.0 + s.tier as f32 * 2.0, 2.4, s.panel); m.b(0.0, 6.0, -30.0, 31.0, 6.0, 2.0, s.panel); } m.t(0.0, y + 2.0, 0.0, 28.0, 5.0, 57.0, "cloth", Rgb::hex(0xEDE8DC)); m.t(0.0, y + 4.0, -8.0, 29.4, 4.2, 42.0, "cloth", s.cloth); m.t(0.0, y + 8.2, 10.0, 29.6, 0.8, 5.0, "cloth", s.cloth2); m.t(0.0, y + 7.0, 21.0, 20.0, 3.6, 11.0, "cloth", Rgb::hex(0xF6F2EA)); }
    DOUBLE_BED "double bed" Sleep(1.0), false true [52.0 30.0 62.0] 90.0 0.45 ["bedroom" "inn"] |m, s, f| { let y = if s.leg == Leg::Low { 1.0 } else { 7.0 }; if y > 1.0 { m.b(0.0, 3.0, 0.0, 52.0, 6.0, 60.0, s.wood); m.b(0.0, 0.0, 30.0, 54.0, 26.0 + s.tier as f32 * 2.0, 2.6, s.panel); m.b(0.0, 0.0, -30.0, 54.0, 12.0, 2.2, s.panel); if s.tier == 4 { for q in [-1.0, 1.0] { for p in [-1.0, 1.0] { m.b(q * 25.6, 0.0, p * 29.6, 2.8, 62.0, 2.8, s.wood); } } m.t(0.0, 60.0, 0.0, 54.0, 2.4, 62.0, "cloth", s.cloth); for q in [-1.0, 1.0] { m.t(q * 26.0, 22.0, 24.0, 1.0, 38.0, 10.0, "cloth", s.cloth); } } } m.t(0.0, y + 2.0, 0.0, 50.0, 5.4, 57.0, "cloth", Rgb::hex(0xEDE8DC)); m.t(0.0, y + 4.4, -8.0, 51.4, 4.4, 42.0, "cloth", s.cloth); m.t(0.0, y + 8.8, 10.0, 51.6, 0.8, 5.0, "cloth", s.cloth2); for q in [-1.0, 1.0] { m.t(q * 12.4, y + 7.4, 21.0, 20.0, 4.0, 11.0, "cloth", Rgb::hex(0xF6F2EA)); } }
    BUNK "bunk bed" Sleep(0.55), false true [30.0 60.0 62.0] 36.0 0.0 ["barracks" "mine" "prison"] |m, s, f| { for q in [-1.0, 1.0] { for p in [-1.0, 1.0] { m.b(q * 14.0, 0.0, p * 29.0, 2.4, 58.0, 2.4, s.metal); } } for y in [8.0, 38.0] { m.b(0.0, y, 0.0, 28.0, 2.0, 58.0, s.wood); m.t(0.0, y + 2.0, 0.0, 26.0, 4.0, 55.0, "cloth_twill", Rgb::hex(0xB8B4A4)); m.t(0.0, y + 5.0, -8.0, 27.0, 2.4, 38.0, "cloth_twill", s.cloth); m.t(0.0, y + 6.0, 21.0, 16.0, 2.6, 9.0, "cloth", Rgb::hex(0xE4E0D4)); } for i in 0..5 { m.b(-15.0, 10.0 + i as f32 * 6.0, 18.0, 1.0, 1.4, 9.0, s.metal); } }
    COT "straw pallet" Sleep(0.35), false false [26.0 5.0 58.0] 3.0 -0.2 ["bedroom" "prison" "camp"] |m, s, f| { m.b(0.0, 0.0, 0.0, 26.0, 4.0, 56.0, "hay"); m.t(0.0, 4.0, -6.0, 24.0, 0.8, 40.0, "cloth_twill", s.cloth.scale(0.8)); }
    CRADLE "cradle" Use::None, false true [18.0 20.0 30.0] 20.0 0.3 ["nursery"] |m, s, f| { m.b(0.0, 6.0, 0.0, 15.0, 2.0, 27.0, s.wood); for q in [-1.0, 1.0] { m.b(q * 8.0, 6.0, 0.0, 1.4, 11.0, 28.0, s.panel); m.b(0.0, 6.0, q * 13.6, 16.0, 12.0, 1.4, s.panel); m.r(0.0, 2.0, q * 9.0, 20.0, 1.8, 2.0, [0.0, 0.0, 0.0], s.wood, W); m.b(0.0, 2.0, q * 9.0, 3.0, 4.6, 2.0, s.wood); } m.t(0.0, 8.0, 0.0, 14.0, 4.0, 26.0, "cloth", s.cloth2); }
    // ---- kitchen -----------------------------------------------------------
    FRIDGE "refrigerator" Store(10), false true [22.0 58.0 22.0] 70.0 0.1 ["kitchen" "modern"] |m, s, f| { m.t(0.0, 1.0, 0.0, 22.0, 57.0, 20.0, "plastic", [Rgb::hex(0xF0F0EC), s.cloth2][(s.h(3) > 0.7) as usize]); m.b(0.0, 37.0, -10.3, 22.0, 0.8, 0.5, "steel_dark"); for y in [22.0, 42.0] { m.b(-8.6, y, -11.0, 1.4, 12.0, 1.4, "brushed"); } m.b(4.0, 46.0, -10.3, 5.0, 6.0, 0.3, "paper"); }
    SINK "sink" Wash(0.5), false true [30.0 40.0 20.0] 30.0 0.1 ["kitchen" "bath"] |m, s, f| { m.b(0.0, 0.0, 0.0, 30.0, 24.0, 19.0, s.panel); m.b(0.0, 24.0, 0.0, 31.0, 2.0, 20.0, "marble"); m.b(0.0, 25.6, -1.0, 20.0, 0.8, 12.0, "steel_dark"); m.b(0.0, 26.0, 7.0, 2.0, 9.0, 2.0, s.metal); m.b(0.0, 33.0, 3.6, 2.0, 2.0, 8.0, s.metal); for q in [-1.0, 1.0] { m.b(q * 4.6, 26.0, 7.4, 2.0, 3.0, 2.0, s.metal); } }
    KITCHEN "kitchen counter" Cook(0.4), false true [32.0 27.0 21.0] 26.0 0.1 ["kitchen"] |m, s, f| { m.b(0.0, 2.0, 0.6, 32.0, 23.0, 19.0, s.panel); m.b(0.0, 25.0, 0.0, 32.0, 2.2, 21.0, if s.tier >= 3 { "marble" } else { s.wood2 }); m.b(-6.0, 17.0, -9.4, 3.0, 1.0, 0.9, s.metal); m.b(6.0, 17.0, -9.4, 3.0, 1.0, 0.9, s.metal); }
    COOKER "range" Cook(0.8), false true [28.0 30.0 22.0] 55.0 0.1 ["kitchen"] |m, s, f| { let old = !matches!(s.culture, 2 | 3); m.b(0.0, 0.0, 0.0, 28.0, 26.0, 21.0, if old { "steel_dark" } else { "brushed" }); m.k(0.0, 26.0, 0.0, 28.4, 1.4, 21.4, "burner", "steel_dark"); m.glow(0.0, 6.0, -10.7, 18.0, 11.0, 0.5, "ember", Rgb::hex(0xFFD0A0)); m.b(0.0, 19.4, -11.0, 20.0, 1.2, 1.4, "brass"); if old { m.b(8.0, 27.0, 6.0, 7.0, 34.0, 7.0, "steel_dark"); } else { m.b(0.0, 21.6, -10.8, 24.0, 3.6, 0.6, "dial"); } }
    KETTLE "kettle" Tool, true false [10.0 11.0 8.0] 8.0 0.1 ["kitchen" "tea"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 3.8, 6.0, s.metal, s.metal, W); m.r(-5.0, 5.0, 0.0, 4.0, 1.4, 1.4, [0.0, 0.0, -38.0], s.metal, W); m.b(0.0, 6.0, 0.0, 2.0, 1.4, 2.0, "steel_dark"); m.b(-2.6, 6.0, 0.0, 0.9, 4.0, 1.0, "steel_dark"); m.b(2.6, 6.0, 0.0, 0.9, 4.0, 1.0, "steel_dark"); m.b(0.0, 9.4, 0.0, 6.2, 1.0, 1.4, "steel_dark"); }
    POT "cooking pot" Cook(0.3), true false [13.0 10.0 13.0] 9.0 0.05 ["kitchen" "camp"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 5.4, 7.0, "tea", s.metal, W); if f > 0.05 { m.liquid(6.8, 3.6, "cooked"); m.b(1.4, 6.9, 0.6, 1.6, 0.8, 1.6, "fruit_orange"); m.b(-1.4, 6.9, -1.0, 1.4, 0.8, 1.4, "fruit_green"); } for q in [-1.0, 1.0] { m.b(q * 6.4, 5.0, 0.0, 2.0, 1.0, 3.0, s.metal); } }
    PAN "frying pan" Tool, true false [18.0 3.0 10.0] 7.0 0.0 ["kitchen"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 4.6, 1.8, "steel_dark", "steel_dark", W); m.b(8.0, 0.8, 0.0, 8.0, 1.0, 1.4, "dark_planks"); }
    BOARD "chopping board" Cook(0.2), true false [14.0 2.0 9.0] 3.0 0.0 ["kitchen"] |m, s, f| { m.b(0.0, 0.0, 0.0, 14.0, 1.2, 9.0, s.wood2); m.b(2.0, 1.2, 1.0, 6.0, 0.3, 1.8, "brushed"); m.b(-3.0, 1.2, 1.0, 4.0, 0.8, 1.4, "dark_planks"); m.b(-3.0, 1.2, -2.0, 2.4, 1.6, 2.4, "fruit_red"); }
    TOASTER "toaster" Cook(0.2), false false [10.0 8.0 6.0] 16.0 0.05 ["kitchen" "modern"] |m, s, f| { m.b(0.0, 0.6, 0.0, 9.6, 6.4, 5.6, "brushed"); m.b(0.0, 6.6, -1.2, 7.0, 0.7, 1.2, "steel_dark"); m.b(0.0, 6.6, 1.2, 7.0, 0.7, 1.2, "steel_dark"); m.b(0.0, 6.0, 1.2, 6.0, 2.4, 0.9, "crumb"); m.b(5.2, 4.0, 0.0, 1.0, 1.0, 2.0, "steel_dark"); }
    COFFEE_MACHINE "coffee machine" Drink(0.5, 0.6, 0.0), false false [14.0 16.0 13.0] 60.0 0.3 ["cafe" "office" "modern"] |m, s, f| { m.b(0.0, 0.0, 3.0, 13.0, 15.0, 6.0, "brushed"); m.b(0.0, 11.0, -1.0, 13.0, 4.0, 9.0, "steel_dark"); m.b(0.0, 0.0, -2.0, 12.0, 1.6, 8.0, "steel_dark"); for q in [-1.0, 1.0] { m.b(q * 3.0, 9.0, -2.4, 1.6, 2.0, 1.6, "brass"); m.t(q * 3.0, 1.6, -2.4, 3.0, 3.0, 3.0, "ceramic", W); m.b(q * 3.0, 4.4, -2.4, 2.2, 0.3, 2.2, "coffee"); } m.glow(0.0, 12.4, -5.7, 5.0, 1.2, 0.3, "screen", W); }
    // ---- tableware and food ------------------------------------------------
    MUG "mug of coffee" Drink(0.35, 0.5, 0.0), true false [5.5 5.0 4.0] 2.0 0.15 ["cafe" "office" "breakfast" "drink"] |m, s, f| { let c = [W, s.cloth, s.cloth2][(s.h(5) * 3.0) as usize % 3]; m.t(0.0, 0.0, 0.0, 3.6, 4.4, 3.6, "ceramic", c); m.t(2.5, 0.9, 0.0, 1.4, 0.8, 0.9, "ceramic", c); m.t(2.5, 2.9, 0.0, 1.4, 0.8, 0.9, "ceramic", c); m.t(3.1, 0.9, 0.0, 0.7, 2.8, 0.9, "ceramic", c); m.b(0.0, 4.25, 0.0, 2.8, 0.25, 2.8, if f > 0.05 { "coffee" } else { "ceramic" }); }
    TEACUP "cup of tea" Drink(0.35, 0.25, 0.0), true false [6.0 4.0 6.0] 3.0 0.2 ["tea" "breakfast" "drink"] |m, s, f| { m.t(0.0, 0.0, 0.0, 6.0, 0.7, 6.0, "ceramic", s.cloth2); m.t(0.0, 0.7, 0.0, 3.4, 2.6, 3.4, "ceramic", W); m.t(0.0, 1.6, 0.0, 3.6, 0.6, 3.6, "ceramic", s.cloth); m.b(0.0, 3.1, 0.0, 2.6, 0.3, 2.6, if f > 0.05 { "tea" } else { "ceramic" }); }
    GLASS_CUP "glass of water" Drink(0.45, 0.0, 0.0), true false [4.0 5.5 4.0] 2.0 0.1 ["dining" "bath" "drink"] |m, s, f| { if f > 0.05 { m.t(0.0, 0.4, 0.0, 2.8, 3.6 * f, 2.8, "ice", Rgb::hex(0xA8D0E8)); } m.b(0.0, 0.0, 0.0, 3.4, 5.4, 3.4, "glass"); }
    TANKARD "tankard of beer" Drink(0.4, -0.1, 0.35), true false [6.5 6.5 5.0] 3.0 0.15 ["tavern" "drink"] |m, s, f| { m.b(0.0, 0.0, 0.0, 4.4, 5.6, 4.4, if s.tier >= 3 { "brass" } else { "barrel" }); m.b(3.2, 1.0, 0.0, 1.8, 0.9, 1.2, s.metal); m.b(3.2, 4.0, 0.0, 1.8, 0.9, 1.2, s.metal); m.b(4.0, 1.0, 0.0, 0.9, 3.8, 1.2, s.metal); m.b(0.0, 5.4, 0.0, 3.6, if f > 0.4 { 1.4 } else { 0.3 }, 3.6, if f > 0.4 { "wool" } else if f > 0.05 { "beer" } else { "dark_planks" }); }
    GOBLET "goblet of wine" Drink(0.3, -0.1, 0.45), true false [4.5 7.5 4.5] 9.0 0.35 ["noble" "dining" "temple" "drink"] |m, s, f| { let t = if s.tier >= 3 { "gold" } else { "brushed" }; m.b(0.0, 0.0, 0.0, 3.8, 0.7, 3.8, t); m.b(0.0, 0.7, 0.0, 1.0, 2.6, 1.0, t); m.b(0.0, 3.2, 0.0, 4.0, 3.8, 4.0, t); m.b(0.0, 6.9, 0.0, 3.2, 0.25, 3.2, if f > 0.05 { "wine" } else { "steel_dark" }); }
    BOTTLE "bottle" Drink(0.3, -0.2, 0.7), true false [4.0 10.0 4.0] 7.0 0.15 ["tavern" "shop" "night" "drink"] |m, s, f| { let c = [Rgb::hex(0x3E7A44), Rgb::hex(0x8A4A22), Rgb::hex(0x4A6A9A), Rgb::hex(0x7A1E2C)][(s.h(6) * 4.0) as usize % 4]; m.t(0.0, 0.0, 0.0, 3.4, 6.0, 3.4, "glass_dark", c); m.t(0.0, 6.0, 0.0, 1.6, 3.0, 1.6, "glass_dark", c); m.b(0.0, 9.0, 0.0, 1.4, 1.0, 1.4, "oak_planks"); m.b(0.0, 1.6, 0.0, 3.6, 2.6, 3.6, "paper"); }
    TEAPOT "teapot" Drink(0.5, 0.2, 0.0), true false [10.0 8.0 7.0] 12.0 0.3 ["tea" "living"] |m, s, f| { m.t(0.0, 0.0, 0.0, 6.0, 5.0, 6.0, "ceramic", s.cloth); m.t(0.0, 5.0, 0.0, 3.6, 1.0, 3.6, "ceramic", s.cloth2); m.b(0.0, 6.0, 0.0, 1.2, 1.2, 1.2, "brass"); m.r(-4.4, 3.4, 0.0, 3.6, 1.2, 1.2, [0.0, 0.0, -36.0], "ceramic", s.cloth); m.t(3.8, 1.0, 0.0, 2.0, 0.9, 1.0, "ceramic", s.cloth); m.t(3.8, 3.6, 0.0, 2.0, 0.9, 1.0, "ceramic", s.cloth); m.t(4.6, 1.0, 0.0, 0.8, 3.4, 1.0, "ceramic", s.cloth); }
    PLATE "plate" Use::None, true false [9.0 1.2 9.0] 1.5 0.05 ["dining" "kitchen"] |m, s, f| { m.t(0.0, 0.0, 0.0, 8.4, 0.6, 8.4, "ceramic", W); m.t(0.0, 0.5, 0.0, 6.0, 0.3, 6.0, "ceramic", s.cloth2); }
    BREAD "loaf of bread" Eat(0.35), true false [10.0 5.0 6.0] 2.0 0.15 ["bakery" "breakfast" "food"] |m, s, f| { m.b(0.0, 0.0, 0.0, 10.0 * f.max(0.3), 4.0, 5.4, "crust"); m.b(0.0, 3.6, 0.0, 9.0 * f.max(0.3), 1.2, 4.2, "crust"); if f < 0.95 { m.b(5.0 * f.max(0.3), 0.3, 0.0, 0.3, 3.8, 4.8, "crumb"); } }
    CAKE "cake" Eat(0.5), true false [11.0 7.0 11.0] 9.0 0.5 ["bakery" "cafe" "food" "party"] |m, s, f| { m.t(0.0, 0.0, 0.0, 12.0, 0.6, 12.0, "ceramic", W); m.drum(0.0, 0.6, 0.0, 4.8, 5.0, "cake", "cake", W); for i in 0..5 { let a = i as f32 * 1.257; m.b(a.sin() * 3.2, 5.6, a.cos() * 3.2, 1.2, 1.2, 1.2, "fruit_red"); } }
    PIE "pie" Eat(0.55), true false [11.0 4.0 11.0] 6.0 0.25 ["bakery" "food" "farm"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 5.0, 2.4, "crust", "crust", W); m.b(0.0, 2.4, 0.0, 7.0, 0.5, 1.0, "crumb"); m.b(0.0, 2.4, 0.0, 1.0, 0.5, 7.0, "crumb"); m.b(0.0, 2.3, 0.0, 6.0, 0.3, 6.0, "wine"); }
    PASTRY "pastry" Eat(0.25), true false [6.0 3.0 5.0] 2.0 0.2 ["bakery" "cafe" "food"] |m, s, f| { m.r(-1.6, 1.4, 0.0, 3.4, 2.4, 3.0, [0.0, 24.0, 0.0], "crust", W); m.r(1.6, 1.4, 0.0, 3.4, 2.4, 3.0, [0.0, -24.0, 0.0], "crust", W); m.b(0.0, 0.2, -0.4, 2.4, 2.9, 3.2, "crust"); }
    CHEESE "wheel of cheese" Eat(0.5), true false [10.0 5.0 10.0] 8.0 0.2 ["dairy" "food" "cellar"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 4.6, 4.0, "cheese", "wax", W); m.r(3.6, 2.0, -3.6, 4.0, 4.2, 4.0, [0.0, 45.0, 0.0], "cheese", W); }
    APPLE "apple" Eat(0.12), true false [3.5 4.0 3.5] 0.6 0.1 ["fruit" "food" "market"] |m, s, f| { m.b(0.0, 0.0, 0.0, 3.0, 3.0, 3.0, ["fruit_red", "fruit_green", "fruit_yellow"][(s.h(7) * 3.0) as usize % 3]); m.b(0.0, 3.0, 0.0, 0.5, 1.0, 0.5, "dark_planks"); }
    FRUIT_BOWL "bowl of fruit" Eat(0.3), false false [13.0 8.0 13.0] 7.0 0.45 ["dining" "kitchen" "food"] |m, s, f| { m.t(0.0, 0.0, 0.0, 6.0, 1.0, 6.0, "ceramic", s.cloth); m.t(0.0, 1.0, 0.0, 11.0, 2.6, 11.0, "ceramic", s.cloth); for (i, (x, z)) in [(-2.6, -2.2), (2.4, -2.0), (0.0, 2.6), (0.0, 0.0)].into_iter().enumerate() { m.b(x, if i == 3 { 4.8 } else { 2.6 }, z, 3.4, 3.4, 3.4, ["fruit_red", "fruit_orange", "fruit_green", "fruit_yellow"][i]); } }
    MEAL "hot meal" Eat(0.7), true false [10.0 4.0 10.0] 6.0 0.3 ["dining" "food" "tavern"] |m, s, f| { m.t(0.0, 0.0, 0.0, 9.4, 0.7, 9.4, "ceramic", W); if f > 0.05 { m.b(-1.6, 0.7, -1.0, 4.4, 1.8, 3.6, "cooked"); m.b(2.4, 0.7, 1.6, 2.8, 1.4, 2.8, "crumb"); m.b(-1.0, 0.7, 2.6, 2.6, 1.0, 1.8, "veg_leaf"); m.b(2.2, 0.7, -2.0, 1.6, 1.0, 1.6, "fruit_orange"); } }
    NOODLES "bowl of noodles" Eat(0.65), true false [9.0 6.0 9.0] 5.0 0.3 ["food" "noodle" "dining"] |m, s, f| { m.t(0.0, 0.0, 0.0, 5.0, 1.0, 5.0, "ceramic", s.cloth); m.t(0.0, 1.0, 0.0, 8.0, 3.4, 8.0, "ceramic", s.cloth); if f > 0.05 { m.b(0.0, 4.2, 0.0, 6.8, 0.4, 6.8, "tea"); m.b(-0.6, 4.4, 0.6, 5.0, 0.8, 4.4, "crumb"); m.b(1.8, 4.6, -1.6, 2.2, 0.6, 2.2, "milk"); m.b(-1.8, 4.6, -1.8, 2.4, 0.5, 1.6, "veg_leaf"); } m.r(2.4, 6.0, 1.0, 0.5, 9.0, 0.5, [20.0, 0.0, -34.0], "red_lacquer", W); m.r(3.0, 6.0, 0.4, 0.5, 9.0, 0.5, [16.0, 0.0, -36.0], "red_lacquer", W); }
    SUSHI "sushi board" Eat(0.5), true false [13.0 4.0 7.0] 11.0 0.5 ["food" "dining" "noodle"] |m, s, f| { m.b(0.0, 1.0, 0.0, 13.0, 0.9, 6.6, "dark_planks"); for q in [-1.0, 1.0] { m.b(q * 4.6, 0.0, 0.0, 1.2, 1.0, 6.0, "dark_planks"); } for i in 0..4 { m.b(-4.6 + i as f32 * 3.0, 1.9, -0.6, 2.2, 1.2, 3.6, "milk"); m.b(-4.6 + i as f32 * 3.0, 3.0, -0.6, 2.3, 0.6, 3.8, ["meat", "fruit_orange", "fish", "fruit_red"][i]); } }
    MEAT "cut of meat" Eat(0.25), true false [9.0 4.0 6.0] 5.0 0.0 ["butcher" "food"] |m, s, f| { m.b(0.0, 0.0, 0.0, 7.6, 2.8, 5.0, "meat"); m.b(4.6, 0.8, 0.0, 3.0, 1.2, 1.2, "bio_bone"); }
    HAM "hanging ham" Eat(0.6), true false [7.0 14.0 7.0] 9.0 0.1 ["butcher" "tavern" "cellar" "hang"] |m, s, f| { m.b(0.0, 0.0, 0.0, 6.0, 8.0, 5.4, "cooked"); m.b(0.0, 8.0, 0.0, 3.0, 3.6, 2.8, "cooked"); m.b(0.0, 11.0, 0.0, 0.8, 6.0, 0.8, "hay"); }
    FISH "fish" Eat(0.3), true false [11.0 3.0 4.0] 4.0 0.0 ["dock" "food" "market"] |m, s, f| { m.b(0.0, 0.0, 0.0, 7.0, 2.2, 2.6, "fish"); m.b(4.6, 0.3, 0.0, 2.4, 1.6, 1.2, "fish"); m.r(6.4, 1.2, 0.0, 1.6, 3.4, 0.6, [0.0, 0.0, 0.0], "fish", W); }
    JAR "preserve jar" Eat(0.2), true false [5.0 6.0 5.0] 3.0 0.15 ["kitchen" "cellar" "shop" "food"] |m, s, f| { let t = ["fruit_red", "fruit_orange", "fruit_purple", "beer"][(s.h(8) * 4.0) as usize % 4]; m.b(0.0, 0.3, 0.0, 3.6, 4.0 * f.max(0.2), 3.6, t); m.b(0.0, 0.0, 0.0, 4.2, 5.0, 4.2, "glass"); m.t(0.0, 5.0, 0.0, 4.4, 1.0, 4.4, "cloth", s.cloth); }
    // ---- washing -----------------------------------------------------------
    TOILET "toilet" Relieve, false true [16.0 28.0 22.0] 30.0 -0.1 ["bath" "modern"] |m, s, f| { m.t(0.0, 0.0, -1.0, 9.0, 9.0, 13.0, "ceramic", W); m.t(0.0, 9.0, -2.0, 14.0, 4.0, 17.0, "ceramic", W); m.b(0.0, 12.9, -3.0, 8.0, 0.4, 10.0, "steel_dark"); m.t(0.0, 13.0, 7.6, 15.0, 13.0, 6.0, "ceramic", W); m.b(4.0, 24.0, 4.2, 3.0, 1.0, 0.8, "brushed"); }
    PRIVY "privy bench" Relieve, false true [26.0 16.0 18.0] 6.0 -0.3 ["bath"] |m, s, f| { m.b(0.0, 0.0, 0.0, 26.0, 14.0, 17.0, s.wood); m.b(0.0, 14.0, 0.0, 27.0, 1.4, 18.0, s.wood2); m.b(0.0, 15.2, -1.0, 9.0, 0.4, 9.0, "steel_dark"); }
    BATH "bathtub" Wash(1.0), false true [28.0 20.0 54.0] 60.0 0.35 ["bath"] |m, s, f| { let t = match s.culture { 5 | 0 | 6 => "barrel", 8 => "marble", 4 => "copper", _ => "ceramic" }; m.b(0.0, 1.0, 0.0, 24.0, 3.0, 50.0, t); for q in [-1.0, 1.0] { m.b(q * 12.6, 3.0, 0.0, 2.6, 15.0, 52.0, t); m.b(0.0, 3.0, q * 25.4, 27.0, 15.0, 2.6, t); } if f > 0.05 { m.t(0.0, 4.0, 0.0, 23.0, 10.0 * f, 48.6, "ice", Rgb::hex(0xA8D8E8)); } m.b(0.0, 18.0, 26.0, 2.0, 7.0, 2.0, s.metal); m.b(0.0, 24.0, 23.4, 2.0, 1.6, 6.0, s.metal); }
    SHOWER "shower" Wash(0.8), false false [28.0 62.0 28.0] 50.0 0.1 ["bath" "modern" "gym"] |m, s, f| { m.t(0.0, 0.0, 0.0, 28.0, 2.0, 28.0, "ceramic", W); m.b(0.0, 1.8, 0.0, 4.0, 0.4, 4.0, "grate"); m.b(0.0, 2.0, 12.6, 1.4, 54.0, 1.4, "brushed"); m.b(0.0, 55.0, 7.0, 1.4, 1.4, 11.0, "brushed"); m.b(0.0, 53.0, 2.0, 6.0, 2.0, 6.0, "brushed"); m.b(-13.6, 2.0, 0.0, 0.8, 54.0, 27.0, "glass"); }
    BASIN "washbasin" Wash(0.4), false true [16.0 30.0 14.0] 14.0 0.1 ["bath" "bedroom" "clinic"] |m, s, f| { m.t(0.0, 0.0, 1.0, 6.0, 20.0, 6.0, "ceramic", W); m.t(0.0, 20.0, 0.0, 16.0, 5.0, 13.0, "ceramic", W); m.t(0.0, 24.7, -0.6, 11.0, 0.5, 8.0, "ice", Rgb::hex(0xB8DCE8)); m.b(0.0, 25.0, 5.0, 1.8, 5.0, 1.8, s.metal); m.b(0.0, 29.0, 2.8, 1.8, 1.4, 5.0, s.metal); }
    MIRROR "mirror" Groom(0.4), false false [18.0 28.0 2.0] 18.0 0.3 ["bath" "bedroom" "wall" "barber"] |m, s, f| { m.b(0.0, 0.0, 0.6, 18.0, 28.0, 1.2, s.trim.unwrap_or(s.wood)); m.t(0.0, 1.8, -0.2, 14.6, 24.4, 0.5, "packed_ice", Rgb::hex(0xE4F0F6)); }
    BUCKET "bucket" Tool, true false [9.0 9.0 9.0] 3.0 0.0 ["farm" "bath" "well" "mine"] |m, s, f| { m.k(0.0, 0.0, 0.0, 7.6, 7.4, 7.6, if f > 0.05 { "packed_ice" } else { "dark_planks" }, "barrel"); m.r(0.0, 9.0, 0.0, 8.0, 0.8, 0.8, [0.0, 0.0, 0.0], s.metal, W); for q in [-1.0, 1.0] { m.b(q * 4.0, 6.6, 0.0, 0.8, 3.0, 0.8, s.metal); } }
    // ---- light and heat ----------------------------------------------------
    LAMP_TABLE "table lamp" Light, false false [10.0 17.0 10.0] 14.0 0.3 ["bedroom" "living" "study" "light"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 3.0, 1.4, s.metal, s.metal, W); m.b(0.0, 1.4, 0.0, 1.8, 7.0, 1.8, s.trim.unwrap_or(s.metal)); if f > 0.5 { m.glow(0.0, 8.0, 0.0, 9.0, 8.0, 9.0, "lamp_warm", W); } m.t(0.0, 7.8, 0.0, 9.6, 1.0, 9.6, "cloth", s.cloth); m.t(0.0, 15.8, 0.0, 9.6, 1.0, 9.6, "cloth", s.cloth); if f <= 0.5 { m.t(0.0, 8.0, 0.0, 9.0, 8.0, 9.0, "cloth", s.cloth2); } }
    LAMP_FLOOR "floor lamp" Light, false false [13.0 54.0 13.0] 22.0 0.3 ["living" "study" "light"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 5.0, 1.4, s.metal, s.metal, W); m.b(0.0, 1.4, 0.0, 1.6, 42.0, 1.6, s.metal); if f > 0.5 { m.glow(0.0, 43.0, 0.0, 11.0, 10.0, 11.0, "lamp_warm", W); } else { m.t(0.0, 43.0, 0.0, 11.0, 10.0, 11.0, "cloth", s.cloth2); } m.t(0.0, 42.6, 0.0, 12.0, 1.2, 12.0, "cloth", s.cloth); }
    CHANDELIER "chandelier" Light, false false [34.0 24.0 34.0] 120.0 0.7 ["hall" "noble" "dining" "hang" "light"] |m, s, f| { m.b(0.0, 10.0, 0.0, 1.6, 16.0, 1.6, s.metal); let t = s.trim.unwrap_or(s.metal); m.b(0.0, 6.0, 0.0, 32.0, 1.8, 1.8, t); m.b(0.0, 6.0, 0.0, 1.8, 1.8, 32.0, t); m.b(0.0, 3.0, 0.0, 5.0, 5.0, 5.0, t); for (x, z) in [(15.0, 0.0), (-15.0, 0.0), (0.0, 15.0), (0.0, -15.0), (8.0, 0.0), (-8.0, 0.0), (0.0, 8.0), (0.0, -8.0)] { m.b(x, 7.8, z, 2.2, 4.0, 2.2, "wax"); m.glow(x, 11.8, z, 1.6, 2.6, 1.6, "lamp_warm", Rgb::hex(0xFFD890)); } }
    PENDANT "pendant light" Light, false false [20.0 16.0 20.0] 16.0 0.3 ["cafe" "office" "kitchen" "hang" "light"] |m, s, f| { m.b(0.0, 8.0, 0.0, 1.0, 10.0, 1.0, "steel_dark"); m.t(0.0, 5.0, 0.0, 9.0, 4.0, 9.0, "plastic", Rgb::hex(0xE4DDB8)); m.t(0.0, 2.0, 0.0, 18.0, 4.0, 18.0, "plastic", Rgb::hex(0xE4DDB8)); m.glow(0.0, 1.4, 0.0, 12.0, 0.8, 12.0, "lamp_white", W); }
    CANDLES "candelabra" Light, true false [12.0 14.0 5.0] 16.0 0.45 ["temple" "dining" "noble" "light"] |m, s, f| { m.b(0.0, 0.0, 0.0, 5.0, 1.0, 5.0, "brass"); m.b(0.0, 1.0, 0.0, 1.2, 7.0, 1.2, "brass"); m.b(0.0, 6.0, 0.0, 11.0, 1.0, 1.2, "brass"); for x in [-5.0, 0.0, 5.0] { m.b(x, 7.0, 0.0, 1.6, 4.0, 1.6, "wax"); m.glow(x, 11.0, 0.0, 1.0, 1.8, 1.0, "lamp_warm", Rgb::hex(0xFFD890)); } }
    BRAZIER "brazier" Warm(1.0), false true [18.0 26.0 18.0] 20.0 0.3 ["temple" "guard" "hall" "camp" "light"] |m, s, f| { m.legs(14.0, 14.0, 14.0, 2.0); m.b(0.0, 14.0, 0.0, 17.0, 6.0, 17.0, s.metal); m.glow(0.0, 19.6, 0.0, 14.0, 1.2, 14.0, "ember", W); m.glow(0.0, 20.6, 0.0, 9.0, 8.0, 0.4, "fire", W); m.glow(0.0, 20.6, 0.0, 0.4, 8.0, 9.0, "fire", W); }
    HEARTH "fireplace" Warm(1.2), false true [40.0 40.0 18.0] 60.0 0.6 ["living" "hall" "tavern" "light"] |m, s, f| { let t = match s.culture { 1 => "marble", 4 => "gothic_brick", 0 | 6 => "field_stone", _ => "red_brick" }; for q in [-1.0, 1.0] { m.b(q * 16.0, 0.0, 0.0, 8.0, 30.0, 17.0, t); } m.b(0.0, 24.0, 0.0, 24.0, 6.0, 17.0, t); m.b(0.0, 0.0, 7.6, 24.0, 24.0, 2.0, "steel_dark"); m.b(0.0, 0.0, 0.0, 24.0, 1.4, 17.0, t); m.b(0.0, 30.0, -1.0, 44.0, 3.0, 20.0, s.wood2); m.r(-3.0, 4.0, 1.0, 14.0, 3.4, 3.4, [0.0, 20.0, 0.0], "oak_log", W); m.r(3.0, 6.0, 1.0, 14.0, 3.4, 3.4, [0.0, -24.0, 0.0], "oak_log", W); m.glow(0.0, 1.4, 1.0, 18.0, 1.4, 9.0, "ember", W); m.glow(0.0, 3.0, 1.0, 14.0, 13.0, 0.4, "fire", W); m.glow(0.0, 3.0, 1.0, 0.4, 11.0, 9.0, "fire", W); }
    CAMPFIRE "campfire" Warm(1.0), false false [18.0 14.0 18.0] 3.0 0.4 ["camp" "light"] |m, s, f| { for i in 0..8 { let a = i as f32 * 0.785; m.r(a.sin() * 8.0, 1.6, a.cos() * 8.0, 4.0, 3.2, 3.4, [0.0, i as f32 * 45.0, 0.0], "cobble", W); } for i in 0..4 { m.r(0.0, 4.0, 0.0, 2.6, 2.6, 13.0, [24.0, i as f32 * 90.0 + 20.0, 0.0], "oak_log", W); } if f > 0.05 { m.glow(0.0, 1.0, 0.0, 9.0, 1.0, 9.0, "ember", W); m.glow(0.0, 4.0, 0.0, 11.0, 12.0, 0.4, "fire", W); m.glow(0.0, 4.0, 0.0, 0.4, 12.0, 11.0, "fire", W); } }
    // ---- decoration --------------------------------------------------------
    PAINTING "painting" Admire(0.5), false false [24.0 24.0 1.6] 30.0 0.5 ["wall" "living" "gallery" "cafe"] |m, s, f| { let t = ["art_land", "art_face", "art_abstract", "art_sea"][(s.h(9) * 4.0) as usize % 4]; let k = 18.0 + s.h(10) * 14.0; m.raw(Vec3::new(0.0, k * 0.5, 0.0), Vec3::new(32.0, 32.0, 1.2) * (k / 32.0), Quat::IDENTITY, ["oak_planks", t, "oak_planks"], W); for q in m.q.iter_mut().take(2) { for v in &mut q.uv { *v = Vec2::new(if v.x > 0.01 { 0.999 } else { 0.0 }, if v.y > 0.01 { 0.999 } else { 0.0 }); } } }
    CLOCK "wall clock" Admire(0.1), false false [14.0 14.0 2.0] 14.0 0.25 ["wall" "office" "station" "cafe"] |m, s, f| { m.raw(Vec3::new(0.0, 7.0, 0.0), Vec3::new(14.0, 14.0, 1.6), Quat::IDENTITY, ["oak_planks", "clock", "oak_planks"], W); for q in m.q.iter_mut().take(2) { for v in &mut q.uv { *v = Vec2::new(if v.x > 0.36 { 0.999 } else { 0.0 }, if v.y > 0.3 { 0.999 } else { 0.0 }); } } }
    LONGCASE "longcase clock" Admire(0.4), false true [16.0 62.0 12.0] 90.0 0.6 ["hall" "noble" "study"] |m, s, f| { m.b(0.0, 0.0, 0.0, 16.0, 10.0, 12.0, s.panel); m.b(0.0, 10.0, 0.0, 11.0, 34.0, 9.0, s.wood); m.b(0.0, 14.0, -4.6, 7.0, 26.0, 0.6, "glass"); m.b(0.0, 18.0, -3.6, 3.0, 3.0, 0.8, "brass"); m.b(0.0, 21.0, -3.4, 0.6, 18.0, 0.5, "brass"); m.b(0.0, 44.0, 0.0, 15.0, 15.0, 11.0, s.wood); m.b(0.0, 46.0, -5.8, 11.0, 11.0, 0.6, "clock"); m.b(0.0, 59.0, 0.0, 17.0, 3.0, 12.6, s.trim.unwrap_or(s.wood2)); }
    VASE "vase of flowers" Admire(0.4), true false [9.0 20.0 9.0] 12.0 0.6 ["living" "dining" "cafe" "bedroom"] |m, s, f| { m.t(0.0, 0.0, 0.0, 5.0, 7.0, 5.0, "ceramic", s.cloth); m.t(0.0, 7.0, 0.0, 3.4, 1.6, 3.4, "ceramic", s.cloth2); let c = ["fruit_red", "fruit_yellow", "fruit_purple", "milk"][(s.h(11) * 4.0) as usize % 4]; for (x, z, h) in [(0.0, 0.0, 9.0), (2.6, 1.0, 7.0), (-2.4, -1.4, 7.6), (0.6, -2.8, 6.0), (-1.0, 2.8, 6.4)] { m.b(x * 0.6, 8.0, z * 0.6, 0.6, h - 1.0, 0.6, "fruit_green"); m.b(x, 7.0 + h, z, 2.8, 2.4, 2.8, c); m.b(x, 9.0 + h, z, 1.2, 0.6, 1.2, "fruit_yellow"); } }
    BLOSSOM "flower" Admire(0.3), false false [8.0 20.0 8.0] 4.0 0.7 ["garden"] |m, s, f| {
        // everything about it is in the number: see life::plant::encode
        let b = |at: u32, n: u32| s.seed >> at & ((1 << n) - 1);
        let ch = |v: u32| (v * 255 / 31) as u8;
        let petal = Rgb(ch(b(0, 5)), ch(b(5, 5)), ch(b(10, 5)));
        let (n, big, tall) = (4 + b(15, 2).min(2), 2.5 + b(18, 2) as f32 * 0.55, 9.0 + b(20, 2) as f32 * 3.2);
        let heart = if b(27, 1) == 1 { Rgb::hex(0x6A3216) } else { Rgb::hex(0xF0C040) };
        let grown = 0.25 + 0.75 * f.clamp(0.0, 1.0);
        let h = tall * grown;
        let green = Rgb::hex(0x5E9A3E);
        m.t(0.0, 0.0, 0.0, 0.7, h, 0.7, "fur", green);
        for i in 0..3 { let a = i as f32 * 120.0 + 20.0; let l = (2.2 + big) * grown; m.r(a.to_radians().sin() * l * 0.5, h * (0.22 + 0.13 * i as f32), a.to_radians().cos() * l * 0.5, 1.7 * grown, 0.4, l, [-24.0, a, 0.0], "fur", green.scale(0.9)); }
        let open = ((f - 0.45) / 0.5).clamp(0.0, 1.0);
        if open <= 0.0 { m.t(0.0, h, 0.0, 1.3, 1.8 * grown, 1.3, "fur", green.scale(1.1)); } else {
            let glow = b(25, 1) == 1;
            for ring in 0..1 + b(17, 1) {
                for i in 0..n {
                    let a = (i as f32 + ring as f32 * 0.5) * 360.0 / n as f32;
                    let l = big * (1.0 - ring as f32 * 0.32) * (0.4 + 0.6 * open);
                    let tilt = 28.0 + ring as f32 * 26.0 + (1.0 - open) * 46.0;
                    let (sx, cx) = a.to_radians().sin_cos();
                    let (y, r) = (h + 0.4 + tilt.to_radians().sin() * l * 0.5, tilt.to_radians().cos() * l * 0.5 + 0.4);
                    let w = l * if b(26, 1) == 1 { 0.62 } else { 0.95 };
                    let tone = petal.scale(if (i + ring) % 2 == 0 { 1.0 } else { 0.92 });
                    if glow { m.glow(sx * r, y - 0.3, cx * r, w * 0.8, 0.6, w * 0.8, "fur", petal); }
                    m.r(sx * r, y, cx * r, w, 0.45, l, [-tilt, a, 0.0], "fur", tone);
                    if b(22, 1) == 1 { let q = tilt.to_radians(); m.r(sx * (r + q.cos() * l * 0.46), y + q.sin() * l * 0.46, cx * (r + q.cos() * l * 0.46), w * 1.03, 0.55, l * 0.18, [-tilt, a, 0.0], "fur", Rgb::hex(0xFAF6EC)); }
                    if b(23, 1) == 1 { m.r(sx * r, y + 0.12, cx * r, w * 0.14, 0.5, l * 0.9, [-tilt, a, 0.0], "fur", petal.scale(0.55)); }
                    if b(24, 1) == 1 { let k = 0.5 * l; m.r(sx * (r + 0.1 * k), y + 0.12, cx * (r + 0.1 * k), w * 0.3, 0.5, l * 0.25, [-tilt, a, 0.0], "fur", petal.scale(0.45)); }
                }
            }
            m.t(0.0, h + 0.2, 0.0, 1.2 + big * 0.18, 0.9, 1.2 + big * 0.18, "fur", heart);
        }
    }
    POT_PLANT "potted plant" Admire(0.3), false true [16.0 34.0 16.0] 12.0 0.5 ["living" "office" "cafe" "shop"] |m, s, f| { m.k(0.0, 0.0, 0.0, 12.0, 10.0, 12.0, "coarse_dirt", "terracotta"); m.b(0.0, 8.6, 0.0, 13.6, 2.6, 13.6, "terracotta"); m.t(0.0, 11.0, 0.0, 1.6, 9.0, 1.6, "dark_planks", W); for i in 0..5 { let a = i as f32 * 72.0; m.r((a.to_radians()).sin() * 5.0, 20.0 + (i % 2) as f32 * 5.0, (a.to_radians()).cos() * 5.0, 5.0, 1.0, 13.0, [-34.0, a, 0.0], "veg_leaf", W); } m.b(0.0, 20.0, 0.0, 7.0, 9.0, 7.0, "veg_leaf"); }
    BONSAI "bonsai" Admire(0.6), true false [15.0 14.0 10.0] 45.0 0.8 ["tea" "living" "shrine"] |m, s, f| { m.k(0.0, 0.0, 0.0, 13.0, 3.0, 8.0, "moss", "red_lacquer"); m.r(-0.6, 6.0, 0.0, 1.8, 7.0, 1.8, [0.0, 0.0, 16.0], "dark_log", W); m.r(1.6, 8.6, 0.0, 1.4, 5.0, 1.4, [0.0, 0.0, -44.0], "dark_log", W); m.t(-2.0, 9.4, 0.0, 7.0, 3.0, 6.0, "veg_leaf", Rgb::hex(0xA8D088)); m.t(4.0, 9.0, 0.6, 5.6, 2.4, 5.0, "veg_leaf", Rgb::hex(0xA8D088)); m.t(-0.6, 12.0, -0.4, 4.6, 2.0, 4.0, "veg_leaf", Rgb::hex(0xC0E0A0)); }
    RUG "rug" Admire(0.2), false false [62.0 0.8 44.0] 24.0 0.45 ["living" "bedroom" "hall"] |m, s, f| { let t = ["carpet_red", "carpet_blue", "carpet_brown"][(s.h(12) * 3.0) as usize % 3]; m.b(0.0, 0.0, 0.0, 62.0, 0.7, 42.0, t); for q in [-1.0, 1.0] { m.t(q * 31.6, 0.0, 0.0, 1.4, 0.5, 42.0, "cloth_rib", s.cloth2); } }
    BANNER "banner" Admire(0.3), false false [18.0 44.0 2.0] 14.0 0.4 ["hall" "guard" "temple" "wall" "noble"] |m, s, f| { m.b(0.0, 42.0, 0.0, 20.0, 1.6, 1.6, s.metal); m.t(0.0, 8.0, 0.0, 17.0, 34.0, 0.7, "cloth", s.cloth); m.r(0.0, 8.0, 0.0, 12.0, 12.0, 0.68, [0.0, 0.0, 45.0], "cloth", s.cloth); m.r(0.0, 26.0, -0.5, 8.0, 8.0, 0.4, [0.0, 0.0, 45.0], "cloth", s.cloth2); m.t(0.0, 20.0, -0.5, 2.0, 12.0, 0.5, "cloth", s.cloth2); }
    STATUE "statue" Admire(0.8), false true [18.0 58.0 18.0] 140.0 0.8 ["plaza" "temple" "noble" "garden"] |m, s, f| { let t = match s.culture { 1 | 8 => "marble", 4 => "gothic_brick", 9 => "bio_bone", _ => "stone" }; m.b(0.0, 0.0, 0.0, 20.0, 5.0, 20.0, "stone_trim"); m.b(0.0, 5.0, 0.0, 15.0, 9.0, 15.0, t); m.b(0.0, 14.0, 0.0, 9.0, 18.0, 7.0, t); m.b(0.0, 32.0, 0.0, 10.0, 12.0, 6.0, t); m.r(-6.4, 39.0, -1.0, 3.0, 13.0, 3.0, [28.0, 0.0, -10.0], t, W); m.r(6.4, 45.0, 0.0, 3.0, 13.0, 3.0, [0.0, 0.0, -150.0], t, W); m.b(0.0, 44.0, 0.0, 6.4, 7.0, 6.4, t); m.b(8.6, 48.0, 0.0, 1.2, 12.0, 1.2, "brass"); }
    BUST "bust" Admire(0.5), false true [11.0 32.0 11.0] 60.0 0.6 ["noble" "library" "study"] |m, s, f| { m.b(0.0, 0.0, 0.0, 10.0, 18.0, 10.0, "column"); m.b(0.0, 18.0, 0.0, 9.0, 5.0, 6.0, "marble"); m.b(0.0, 23.0, 0.0, 6.0, 7.0, 6.0, "marble"); m.b(0.0, 29.0, 0.6, 6.6, 2.4, 6.6, "marble"); }
    GLOBE "globe" Read(0.2), false true [13.0 26.0 13.0] 40.0 0.5 ["study" "library" "school"] |m, s, f| { m.legs(10.0, 10.0, 10.0, 1.6); m.b(0.0, 10.0, 0.0, 2.0, 4.0, 2.0, "brass"); m.b(0.0, 14.0, 0.0, 9.6, 9.6, 9.6, "map"); m.b(0.0, 15.0, 0.0, 10.6, 7.6, 7.6, "map"); m.b(0.0, 15.0, 0.0, 7.6, 7.6, 10.6, "map"); m.b(6.0, 13.0, 0.0, 0.9, 12.0, 0.9, "brass"); }
    BOOK "book" Read(0.6), true false [6.0 2.0 8.0] 6.0 0.15 ["study" "library" "bedroom"] |m, s, f| { let c = [Rgb::hex(0x8E2A2E), Rgb::hex(0x2E4A7A), Rgb::hex(0x3E6A46), Rgb::hex(0x5A3466)][(s.h(13) * 4.0) as usize % 4]; m.t(0.0, 0.0, 0.0, 6.0, 0.4, 8.0, "leather", c); m.b(0.3, 0.4, 0.0, 5.2, 1.2, 7.4, "paper"); m.t(0.0, 1.6, 0.0, 6.0, 0.4, 8.0, "leather", c); m.t(-2.9, 0.0, 0.0, 0.4, 2.0, 8.0, "leather", c); m.b(0.4, 2.0, 1.0, 3.0, 0.1, 1.6, "gold"); }
    BOOK_STACK "stack of books" Read(0.5), false false [8.0 9.0 9.0] 14.0 0.2 ["study" "library" "school"] |m, s, f| { for i in 0..4 { let c = [0x8E2A2E, 0x2E4A7A, 0xC08A34, 0x3E6A46][i]; m.r((i % 2) as f32 * 0.8, 1.1 + i as f32 * 2.2, 0.0, 6.6, 2.0, 8.4, [0.0, s.h(14 + i as i64) * 40.0 - 20.0, 0.0], "leather", Rgb::hex(c)); } }
    LETTER "letter" Read(0.2), true false [6.0 0.4 4.0] 0.5 0.0 ["study" "office" "mail"] |m, s, f| { m.b(0.0, 0.0, 0.0, 6.0, 0.3, 4.0, "paper"); m.b(0.0, 0.3, 0.0, 1.0, 0.2, 1.0, "fruit_red"); }
    NEWSPAPER "newspaper" Read(0.4), true false [9.0 0.8 7.0] 1.0 0.0 ["cafe" "office" "station" "modern"] |m, s, f| { m.b(0.0, 0.0, 0.0, 9.0, 0.7, 7.0, "paper"); }
    TOY "wooden toy" Play(0.4), true false [8.0 7.0 4.0] 4.0 0.3 ["nursery" "toy"] |m, s, f| { m.t(0.0, 2.0, 0.0, 6.0, 2.4, 2.4, "plastic", s.cloth); m.b(-2.2, 4.0, 0.0, 1.8, 2.6, 2.0, s.wood2); for q in [-1.0, 1.0] { for p in [-1.0, 1.0] { m.b(q * 2.0, 0.0, p * 1.2, 1.4, 2.0, 0.8, "dark_planks"); } } }
    CHESS "chess set" Play(0.6), false false [16.0 5.0 16.0] 18.0 0.4 ["living" "study" "tavern" "park"] |m, s, f| { m.b(0.0, 0.0, 0.0, 15.0, 1.4, 15.0, "tile_check"); for i in 0..10 { let (x, z) = (-6.0 + s.h(20 + i) * 12.0, if i % 2 == 0 { -5.4 + s.h(40 + i) * 3.0 } else { 2.4 + s.h(40 + i) * 3.0 }); m.b(x, 1.4, z, 1.2, 1.8 + s.h(60 + i) * 1.8, 1.2, if i % 2 == 0 { "ceramic" } else { "steel_dark" }); } }
    TROPHY "trophy" Admire(0.4), true false [9.0 13.0 5.0] 40.0 0.5 ["gym" "study" "wall" "school"] |m, s, f| { m.b(0.0, 0.0, 0.0, 6.0, 3.0, 5.0, "dark_planks"); m.b(0.0, 3.0, 0.0, 1.6, 3.0, 1.6, "gold"); m.b(0.0, 6.0, 0.0, 5.0, 5.6, 4.6, "gold"); for q in [-1.0, 1.0] { m.b(q * 3.6, 7.0, 0.0, 1.0, 3.6, 1.0, "gold"); } }
    // ---- machines and pastimes ---------------------------------------------
    PIANO "piano" Music(1.0), false true [50.0 42.0 24.0] 260.0 0.7 ["living" "tavern" "stage" "noble" "cafe"] |m, s, f| { m.b(0.0, 0.0, 5.0, 50.0, 40.0, 13.0, s.panel); m.b(0.0, 20.0, -5.0, 50.0, 3.4, 9.0, s.wood); m.b(0.0, 23.4, -5.4, 45.0, 1.0, 6.0, "piano"); for q in [-1.0, 1.0] { m.b(q * 22.6, 0.0, -7.6, 3.0, 20.0, 3.0, s.wood); } m.b(0.0, 40.0, 5.0, 52.0, 1.8, 15.0, s.trim.unwrap_or(s.wood2)); m.r(0.0, 32.0, -2.2, 16.0, 9.0, 0.6, [-12.0, 0.0, 0.0], "paper", W); }
    GUITAR "guitar" Music(0.7), true false [12.0 34.0 5.0] 40.0 0.4 ["living" "tavern" "stage"] |m, s, f| { m.b(0.0, 0.0, 0.0, 11.0, 7.0, 3.4, "teak_planks"); m.b(0.0, 7.0, 0.0, 8.6, 6.0, 3.4, "teak_planks"); m.b(0.0, 5.6, -1.8, 3.6, 3.6, 0.3, "steel_dark"); m.b(0.0, 12.0, -0.4, 2.0, 16.0, 1.4, "dark_planks"); m.b(0.0, 28.0, 0.0, 3.0, 5.0, 1.2, "dark_planks"); m.b(0.0, 3.0, -2.0, 1.2, 26.0, 0.2, "brushed"); }
    DRUM "drum" Music(0.6), false true [20.0 18.0 20.0] 26.0 0.3 ["tavern" "stage" "temple" "shrine"] |m, s, f| { m.drum(0.0, 1.0, 0.0, 8.0, 14.0, "wax", if s.culture == 5 { "red_lacquer" } else { "barrel" }, W); m.drum(0.0, 14.0, 0.0, 8.6, 1.6, "wax", s.metal, W); }
    RADIO "radio" Music(0.4), true false [12.0 9.0 5.0] 24.0 0.2 ["living" "kitchen" "modern" "workshop"] |m, s, f| { m.b(0.0, 0.0, 0.0, 12.0, 8.0, 5.0, "teak_planks"); m.b(-2.6, 1.4, -2.6, 5.0, 5.0, 0.3, "cloth_rib"); m.glow(3.4, 3.4, -2.6, 4.0, 2.6, 0.3, "lamp_warm", W); m.b(5.0, 8.0, 1.0, 0.5, 7.0, 0.5, "brushed"); }
    TV "television" Play(0.8), false true [32.0 22.0 9.0] 90.0 0.2 ["living" "modern" "bar"] |m, s, f| { if s.tier >= 2 { m.b(0.0, 0.0, 0.0, 10.0, 1.4, 6.0, "steel_dark"); m.b(0.0, 1.4, 0.0, 32.0, 19.0, 1.8, "steel_dark"); if f > 0.5 { m.screen(0.0, 2.4, -1.0, 30.0, 17.0); } } else { m.b(0.0, 0.0, 1.0, 22.0, 18.0, 14.0, "teak_planks"); if f > 0.5 { m.screen(-2.0, 2.4, -6.2, 15.0, 13.0); } m.b(8.0, 9.0, -6.2, 3.0, 6.0, 0.6, "dial"); } }
    COMPUTER "computer" Write, false false [20.0 17.0 16.0] 120.0 0.15 ["office" "study" "modern" "school"] |m, s, f| { let old = s.tier <= 1; if old { m.t(0.0, 0.0, 3.0, 15.0, 4.0, 13.0, "plastic", Rgb::hex(0xD8D0B8)); m.t(0.0, 4.0, 3.0, 13.0, 12.0, 11.0, "plastic", Rgb::hex(0xD8D0B8)); m.screen(0.0, 6.0, -2.7, 10.0, 8.0); } else { m.b(0.0, 0.0, 3.0, 7.0, 1.0, 5.0, "brushed"); m.b(0.0, 1.0, 4.0, 1.6, 5.0, 1.2, "brushed"); m.b(0.0, 5.0, 3.0, 20.0, 12.0, 1.2, "steel_dark"); m.screen(0.0, 5.6, 2.2, 19.0, 10.8); } m.k(0.0, 0.0, -5.4, 13.0, 1.0, 4.6, "keys", "steel_dark"); m.b(8.6, 0.0, -5.4, 2.0, 1.0, 3.0, "steel_dark"); }
    PHONE "telephone" Phone, true false [7.0 6.0 6.0] 20.0 0.1 ["office" "living" "modern" "police"] |m, s, f| { if s.culture == 3 || s.tier >= 3 { m.b(0.0, 0.0, 0.0, 3.4, 0.6, 6.4, "steel_dark"); m.glow(0.0, 0.6, 0.0, 3.0, 0.1, 5.6, "screen", W); } else { m.t(0.0, 0.0, 0.0, 6.0, 2.6, 5.4, "plastic", s.cloth); m.b(0.0, 2.6, -0.6, 3.4, 0.6, 3.4, "keys"); m.t(0.0, 3.6, 1.0, 7.6, 1.4, 1.6, "plastic", s.cloth); } }
    SPEAKER "loudspeaker" Music(0.5), false true [14.0 34.0 13.0] 70.0 0.1 ["night" "stage" "modern"] |m, s, f| { m.b(0.0, 0.0, 0.0, 14.0, 34.0, 12.0, "steel_dark"); for (y, r) in [(9.0, 9.0), (23.0, 6.0)] { m.b(0.0, y - r * 0.5, -6.2, r, r, 0.6, "cloth_rib"); m.glow(0.0, y - 1.0, -6.6, 2.0, 2.0, 0.4, "neon_bar_pink", W); } }
    ARCADE "arcade cabinet" Play(1.0), false true [20.0 56.0 24.0] 150.0 0.4 ["night" "arcade" "modern"] |m, s, f| { m.t(0.0, 0.0, 0.0, 20.0, 24.0, 22.0, "plastic", s.cloth); m.t(0.0, 24.0, 4.0, 20.0, 30.0, 14.0, "plastic", s.cloth); m.r(0.0, 38.0, -3.4, 16.0, 14.0, 0.6, [-16.0, 0.0, 0.0], "steel_dark", W); m.glow = true; m.r(0.0, 38.0, -3.9, 14.0, 12.0, 0.4, [-16.0, 0.0, 0.0], "screen", W); m.glow = false; m.glow(0.0, 48.0, -3.4, 19.0, 6.0, 0.8, "neon_yellow", W); m.b(0.0, 24.0, -7.0, 20.0, 2.0, 8.0, "steel_dark"); m.b(-5.0, 26.0, -7.0, 1.2, 3.0, 1.2, "brushed"); m.b(-5.0, 29.0, -7.0, 2.2, 2.0, 2.2, "fruit_red"); for i in 0..3 { m.b(2.0 + i as f32 * 2.6, 26.0, -7.0, 1.8, 0.8, 1.8, ["fruit_yellow", "fruit_green", "fruit_red"][i]); } }
    JUKEBOX "jukebox" Music(0.9), false true [24.0 46.0 18.0] 140.0 0.6 ["tavern" "cafe" "night" "modern"] |m, s, f| { m.b(0.0, 0.0, 0.0, 24.0, 42.0, 16.0, "teak_planks"); m.b(0.0, 42.0, 0.0, 18.0, 4.0, 15.0, "teak_planks"); m.glow(0.0, 24.0, -8.4, 16.0, 14.0, 0.6, "lamp_warm", W); for q in [-1.0, 1.0] { m.glow(q * 10.6, 4.0, -8.4, 1.8, 36.0, 0.8, "neon_bar_pink", W); } m.b(0.0, 6.0, -8.4, 16.0, 14.0, 0.6, "brass"); }
    VENDING "vending machine" Vend, false true [28.0 60.0 24.0] 130.0 0.2 ["street" "station" "modern" "office"] |m, s, f| { m.t(0.0, 0.0, 0.0, 28.0, 60.0, 22.0, "plastic", s.cloth); m.glow(-3.0, 24.0, -11.3, 18.0, 32.0, 0.6, "lamp_white", Rgb::hex(0xE8F4FF)); for r in 0..4 { for c in 0..4 { m.t(-9.4 + c as f32 * 4.2, 25.6 + r as f32 * 7.6, -11.9, 2.4, 5.0, 1.0, "plastic", [Rgb::hex(0xD8342E), Rgb::hex(0x3E8E4A), Rgb::hex(0x3A62C8), Rgb::hex(0xE8B42E)][(r + c) % 4]); } } m.b(10.0, 34.0, -11.4, 4.6, 10.0, 0.6, "keys"); m.b(-3.0, 6.0, -11.4, 16.0, 7.0, 0.8, "steel_dark"); }
    ATM "cash machine" Vend, false true [18.0 48.0 16.0] 180.0 0.0 ["bank" "street" "modern"] |m, s, f| { m.t(0.0, 0.0, 0.0, 18.0, 48.0, 14.0, "plastic", Rgb::hex(0x3E6CB4)); m.screen(0.0, 32.0, -7.2, 11.0, 9.0); m.b(0.0, 26.0, -8.0, 9.0, 1.2, 4.0, "keys"); m.b(0.0, 20.0, -7.3, 10.0, 1.4, 0.5, "steel_dark"); }
    TYPEWRITER "typewriter" Write, false false [13.0 9.0 12.0] 26.0 0.2 ["office" "study" "police"] |m, s, f| { m.b(0.0, 0.0, 0.0, 13.0, 5.0, 11.0, "steel_dark"); m.k(0.0, 4.0, -3.6, 10.0, 1.4, 4.4, "keys", "steel_dark"); m.b(0.0, 5.0, 3.0, 15.0, 2.4, 2.4, "steel_dark"); m.r(0.0, 10.0, 3.6, 8.0, 7.0, 0.3, [-10.0, 0.0, 0.0], "paper", W); }
    EASEL "easel" Tool, false true [22.0 52.0 20.0] 14.0 0.3 ["studio" "gallery"] |m, s, f| { for q in [-1.0, 1.0] { m.r(q * 6.0, 25.0, -2.0, 1.6, 52.0, 1.6, [-7.0, 0.0, q * -7.0], s.wood, W); } m.r(0.0, 25.0, 6.0, 1.6, 50.0, 1.6, [14.0, 0.0, 0.0], s.wood, W); m.b(0.0, 19.0, -5.0, 20.0, 1.6, 3.0, s.wood); m.r(0.0, 32.0, -4.6, 19.0, 23.0, 1.0, [-7.0, 0.0, 0.0], "art_land", W); }
    DUMMY "tailor's dummy" Use::None, false true [14.0 50.0 12.0] 14.0 0.2 ["tailor"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 5.0, 1.4, s.wood, s.wood, W); m.b(0.0, 1.4, 0.0, 1.8, 22.0, 1.8, s.wood); m.t(0.0, 23.0, 0.0, 11.0, 5.0, 7.0, "cloth", s.cloth); m.t(0.0, 28.0, 0.0, 8.6, 5.0, 6.0, "cloth", s.cloth); m.t(0.0, 33.0, 0.0, 12.0, 10.0, 7.0, "cloth", s.cloth); m.b(0.0, 43.0, 0.0, 3.0, 4.0, 3.0, s.wood2); }
    // ---- tools and trade ---------------------------------------------------
    BROOM "broom" Tool, true false [8.0 46.0 4.0] 2.0 -0.05 ["shop" "home" "tool"] |m, s, f| { m.r(0.0, 26.0, 1.6, 1.4, 42.0, 1.4, [6.0, 0.0, 0.0], "birch_planks", W); m.b(0.0, 0.0, -0.4, 8.0, 8.0, 3.0, "hay"); }
    TOOLBOX "toolbox" Tool, true false [15.0 9.0 7.0] 18.0 0.0 ["workshop" "mine" "tool"] |m, s, f| { m.t(0.0, 0.0, 0.0, 15.0, 6.0, 7.0, "plastic", Rgb::hex(0xC03A2C)); m.b(0.0, 6.0, 0.0, 10.0, 0.8, 1.0, "steel_dark"); m.b(0.0, 8.0, 0.0, 10.0, 1.0, 1.4, "steel_dark"); for q in [-1.0, 1.0] { m.b(q * 4.6, 6.0, 0.0, 0.9, 2.4, 1.0, "steel_dark"); } }
    WATERING_CAN "watering can" Tool, true false [15.0 10.0 7.0] 6.0 0.1 ["farm" "garden" "tool"] |m, s, f| { m.b(0.0, 0.0, 0.0, 7.0, 7.0, 6.0, s.metal); m.r(-6.0, 6.0, 0.0, 8.0, 1.2, 1.2, [0.0, 0.0, -40.0], s.metal, W); m.r(-9.0, 9.0, 0.0, 1.4, 3.6, 3.6, [0.0, 0.0, -40.0], s.metal, W); m.b(4.6, 2.0, 0.0, 1.0, 6.0, 1.2, s.metal); m.b(2.6, 8.0, 0.0, 5.0, 1.0, 1.2, s.metal); }
    SCALE "scales" Tool, false false [16.0 13.0 7.0] 20.0 0.2 ["market" "shop" "apothecary" "bank"] |m, s, f| { m.b(0.0, 0.0, 0.0, 6.0, 1.4, 5.0, "brass"); m.b(0.0, 1.4, 0.0, 1.0, 9.0, 1.0, "brass"); m.r(0.0, 10.4, 0.0, 14.0, 0.8, 0.8, [0.0, 0.0, 6.0], "brass", W); for (q, y) in [(-1.0, 4.0), (1.0, 5.4)] { m.b(q * 6.4, y, 0.0, 5.0, 0.8, 5.0, "brass"); m.b(q * 6.4, y + 0.8, 0.0, 0.3, 5.0, 0.3, "brushed"); } }
    FLASKS "glassware" Tool, false false [16.0 12.0 8.0] 30.0 0.3 ["apothecary" "lab" "clinic"] |m, s, f| { for (x, c, h) in [(-5.0, 0x5ED88A, 6.0), (0.0, 0xD85A9A, 9.0), (5.0, 0x5A9AE8, 5.0)] { m.t(x, 0.4, 0.0, 3.4, h * 0.55, 3.4, "ice", Rgb::hex(c)); m.b(x, 0.0, 0.0, 4.2, h * 0.7, 4.2, "glass"); m.b(x, h * 0.7, 0.0, 1.6, h * 0.45, 1.6, "glass"); } }
    MICROSCOPE "microscope" Tool, false false [8.0 13.0 10.0] 80.0 0.2 ["lab" "clinic" "school"] |m, s, f| { m.b(0.0, 0.0, 1.0, 7.0, 1.4, 9.0, "steel_dark"); m.b(0.0, 1.4, 4.0, 2.4, 8.0, 2.0, "steel_dark"); m.r(0.0, 8.0, 0.4, 2.4, 9.0, 2.4, [22.0, 0.0, 0.0], "brushed", W); m.b(0.0, 4.0, -0.6, 5.0, 0.8, 5.0, "steel_dark"); }
    IV_STAND "drip stand" Tool, false false [12.0 54.0 12.0] 24.0 -0.1 ["clinic"] |m, s, f| { m.b(0.0, 0.0, 0.0, 12.0, 1.0, 1.4, "brushed"); m.b(0.0, 0.0, 0.0, 1.4, 1.0, 12.0, "brushed"); m.b(0.0, 1.0, 0.0, 1.0, 51.0, 1.0, "brushed"); m.b(0.0, 51.0, 0.0, 9.0, 0.8, 0.8, "brushed"); m.t(-3.6, 41.0, 0.0, 4.4, 8.0, 1.8, "ice", Rgb::hex(0xC03038)); m.t(3.6, 42.0, 0.0, 4.0, 7.0, 1.8, "ice", Rgb::hex(0xD0E8F0)); }
    STRETCHER "examination bed" Sleep(0.3), false true [28.0 26.0 60.0] 50.0 -0.1 ["clinic"] |m, s, f| { m.legs(26.0, 56.0, 17.0, 2.0); m.b(0.0, 17.0, 0.0, 27.0, 2.4, 58.0, "brushed"); m.t(0.0, 19.4, 0.0, 25.0, 3.0, 57.0, "cloth", Rgb::hex(0xDCECE8)); m.t(0.0, 22.0, 22.0, 15.0, 2.6, 9.0, "cloth", W); }
    TRASH "waste bin" Use::None, false true [13.0 18.0 13.0] 4.0 -0.2 ["street" "office" "kitchen"] |m, s, f| { m.b(0.0, 0.0, 0.0, 12.0, 16.0, 12.0, s.metal); m.b(0.0, 16.0, 0.0, 13.0, 1.8, 13.0, "steel_dark"); }
    MAILBOX "post box" Use::None, false true [12.0 38.0 12.0] 12.0 0.1 ["street" "post"] |m, s, f| { m.b(0.0, 0.0, 0.0, 11.0, 32.0, 11.0, "cladding_red"); m.b(0.0, 32.0, 0.0, 13.0, 3.0, 13.0, "cladding_red"); m.b(0.0, 26.0, -5.8, 7.0, 1.4, 0.6, "steel_dark"); m.b(0.0, 16.0, -5.7, 6.0, 5.0, 0.4, "paper"); }
    BICYCLE "bicycle" Tool, false false [40.0 26.0 8.0] 40.0 0.2 ["street" "garage" "modern"] |m, s, f| { for q in [-1.0, 1.0] { for i in 0..8 { let a = i as f32 * 0.785; m.r(q * 12.0 + a.cos() * 7.0, 7.6 + a.sin() * 7.0, 0.0, 1.2, 6.0, 1.2, [0.0, 0.0, a.to_degrees()], "steel_dark", W); } m.b(q * 12.0, 6.8, 0.0, 1.6, 1.6, 2.4, "brushed"); } m.r(-4.0, 13.0, 0.0, 14.0, 1.4, 1.4, [0.0, 0.0, -30.0], "plastic", s.cloth); m.r(4.0, 13.0, 0.0, 15.0, 1.4, 1.4, [0.0, 0.0, 36.0], "plastic", s.cloth); m.b(0.0, 17.0, 0.0, 16.0, 1.4, 1.4, "plastic"); m.r(10.6, 15.0, 0.0, 1.4, 16.0, 1.4, [0.0, 0.0, 12.0], "plastic", s.cloth); m.b(-8.0, 20.0, 0.0, 6.0, 1.6, 3.6, "leather"); m.b(9.0, 23.0, 0.0, 1.2, 1.2, 12.0, "steel_dark"); }
    CART "handcart" Store(8), false true [32.0 26.0 52.0] 26.0 0.1 ["farm" "market" "mine" "street"] |m, s, f| { m.b(0.0, 12.0, 4.0, 26.0, 2.0, 36.0, s.wood2); for q in [-1.0, 1.0] { m.b(q * 13.0, 14.0, 4.0, 1.6, 8.0, 36.0, s.wood); m.b(q * 9.0, 14.0, -24.0, 2.0, 2.0, 20.0, s.wood); for i in 0..4 { m.r(q * 15.4, 9.0, 6.0, 1.8, 17.0, 5.0, [i as f32 * 45.0, 0.0, 0.0], s.wood, W); } } m.b(0.0, 14.0, 22.0, 26.0, 8.0, 1.6, s.wood); m.b(0.0, 14.0, -13.0, 26.0, 8.0, 1.6, s.wood); if f > 0.05 { m.b(0.0, 14.0, 4.0, 24.0, 8.0 * f, 34.0, "hay"); } }
    CAR "motor car" Hide, false true [56.0 46.0 116.0] 900.0 0.3 ["street" "garage" "modern"] |m, s, f| { let c = s.cloth; m.t(0.0, 10.0, 0.0, 54.0, 16.0, 114.0, "plastic", c); m.t(0.0, 26.0, 6.0, 48.0, 15.0, 58.0, "plastic", c); m.b(0.0, 27.0, -23.4, 44.0, 12.0, 0.8, "glass_dark"); m.b(0.0, 27.0, 35.4, 44.0, 12.0, 0.8, "glass_dark"); for q in [-1.0, 1.0] { m.b(q * 24.4, 28.0, 6.0, 0.8, 10.0, 50.0, "glass_dark"); for p in [-1.0, 1.0] { m.b(q * 24.0, 0.0, p * 36.0, 8.0, 18.0, 18.0, "steel_dark"); m.b(q * 28.2, 5.0, p * 36.0, 0.6, 8.0, 8.0, "brushed"); } m.glow(q * 19.0, 16.0, -57.4, 9.0, 5.0, 0.6, "lamp_white", W); m.glow(q * 20.0, 16.0, 57.4, 8.0, 4.0, 0.6, "ember", Rgb::hex(0xFF6050)); } m.b(0.0, 11.0, -57.6, 26.0, 7.0, 0.8, "grate"); m.b(0.0, 8.0, 0.0, 56.0, 3.0, 116.0, "steel_dark"); }
    HYDRANT "hydrant" Use::None, false true [11.0 24.0 11.0] 10.0 0.0 ["street" "modern"] |m, s, f| { m.b(0.0, 0.0, 0.0, 10.0, 2.0, 10.0, "steel_dark"); m.b(0.0, 2.0, 0.0, 7.0, 16.0, 7.0, "cladding_red"); m.b(0.0, 12.0, 0.0, 13.0, 4.0, 4.0, "cladding_red"); m.b(0.0, 18.0, 0.0, 8.4, 3.0, 8.4, "cladding_red"); m.b(0.0, 21.0, 0.0, 3.0, 2.6, 3.0, "brass"); }
    CONE "traffic cone" Use::None, true false [10.0 16.0 10.0] 2.0 -0.1 ["street" "modern" "works"] |m, s, f| { m.b(0.0, 0.0, 0.0, 10.0, 1.2, 10.0, "steel_dark"); m.b(0.0, 1.2, 0.0, 7.0, 5.0, 7.0, "fruit_orange"); m.b(0.0, 6.0, 0.0, 5.0, 4.0, 5.0, "milk"); m.b(0.0, 10.0, 0.0, 3.0, 5.0, 3.0, "fruit_orange"); }
    SIGNPOST "signpost" Read(0.1), false true [20.0 44.0 4.0] 6.0 0.0 ["road" "street"] |m, s, f| { m.b(0.0, 0.0, 0.0, 2.6, 42.0, 2.6, s.wood); m.b(2.0, 34.0, -1.6, 20.0, 7.0, 1.2, "sign"); m.b(-2.0, 25.0, -1.6, 17.0, 6.0, 1.2, "sign"); }
    TOMBSTONE "gravestone" Read(0.1), false true [16.0 26.0 6.0] 20.0 0.0 ["grave"] |m, s, f| { m.b(0.0, 0.0, 0.0, 18.0, 3.0, 9.0, "stone"); m.b(0.0, 3.0, 0.0, 14.0, 18.0, 4.0, "stone"); m.b(0.0, 21.0, 0.0, 9.0, 4.0, 4.0, "stone"); m.b(0.0, 9.0, -2.1, 9.0, 1.0, 0.3, "steel_dark"); m.b(0.0, 13.0, -2.1, 7.0, 1.0, 0.3, "steel_dark"); if s.h(30) > 0.5 { m.b(3.0, 3.0, -4.0, 2.0, 4.0, 2.0, "flower_box"); } }
    SCARECROW "scarecrow" Dread(0.1), false true [30.0 56.0 8.0] 6.0 0.0 ["farm"] |m, s, f| { m.b(0.0, 0.0, 0.0, 2.6, 50.0, 2.6, "oak_log"); m.b(0.0, 34.0, 0.0, 34.0, 2.2, 2.2, "oak_log"); m.t(0.0, 20.0, 0.0, 13.0, 17.0, 6.0, "cloth_twill", s.cloth); m.b(0.0, 38.0, 0.0, 8.0, 9.0, 8.0, "hay"); m.b(0.0, 46.0, 0.0, 14.0, 1.2, 14.0, "thatch"); m.b(0.0, 47.0, 0.0, 8.0, 4.0, 8.0, "thatch"); for q in [-1.0, 1.0] { m.b(q * 16.0, 30.0, 0.0, 3.0, 6.0, 2.0, "hay"); m.b(q * 1.8, 42.0, -4.1, 1.4, 1.4, 0.4, "steel_dark"); } }
    HAY_PILE "haystack" Hide, false true [40.0 28.0 40.0] 5.0 0.1 ["farm" "stable"] |m, s, f| { m.b(0.0, 0.0, 0.0, 38.0, 12.0, 38.0, "hay"); m.r(0.0, 16.0, 0.0, 29.0, 9.0, 29.0, [0.0, 30.0, 0.0], "hay", W); m.r(0.0, 23.0, 0.0, 17.0, 6.0, 17.0, [0.0, 60.0, 0.0], "hay", W); }
    TENT "tent" Sleep(0.4), false false [52.0 40.0 62.0] 20.0 0.2 ["camp"] |m, s, f| { for q in [-1.0, 1.0] { m.r(q * 12.6, 17.0, 0.0, 1.0, 42.0, 60.0, [0.0, 0.0, q * 37.0], "cloth_twill", s.cloth.mix(Rgb::hex(0xC8B890), 0.4)); } for p in [-1.0, 1.0] { m.b(0.0, 0.0, p * 29.0, 2.0, 35.0, 2.0, "oak_log"); } m.b(0.0, 34.0, 0.0, 2.0, 2.0, 62.0, "oak_log"); }
    BEDROLL "bedroll" Sleep(0.45), true false [22.0 4.0 56.0] 8.0 0.0 ["camp"] |m, s, f| { m.t(0.0, 0.0, 0.0, 20.0, 2.4, 54.0, "cloth_twill", s.cloth); m.t(0.0, 2.4, 21.0, 16.0, 2.4, 9.0, "cloth", s.cloth2); }
    WELL "well" Drink(0.8, 0.0, 0.0), false true [44.0 58.0 44.0] 40.0 0.4 ["plaza" "farm"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 18.0, 0.0, 0.0, 7.0, 20.0, 42.0, "cobble"); m.b(0.0, 0.0, q * 18.0, 30.0, 20.0, 7.0, "cobble"); m.b(q * 18.0, 20.0, 0.0, 3.6, 28.0, 3.6, "oak_log"); m.r(q * 10.6, 51.0, 0.0, 25.0, 2.0, 34.0, [0.0, 0.0, q * -32.0], "roof_wood", W); } m.t(0.0, 6.0, 0.0, 29.0, 1.0, 29.0, "packed_ice", Rgb::hex(0x5080B0)); m.b(0.0, 38.0, 0.0, 34.0, 3.0, 3.0, "oak_log"); m.b(0.0, 24.0, 0.0, 0.8, 15.0, 0.8, "hay"); m.b(0.0, 19.0, 0.0, 6.0, 6.0, 6.0, "barrel"); }
    FOUNTAIN "fountain" Drink(0.6, 0.0, 0.0), false true [84.0 60.0 84.0] 300.0 1.0 ["plaza" "noble"] |m, s, f| { let t = match s.culture { 4 => "gothic_brick", 8 => "sandstone_brick", 2 | 3 => "concrete_white", _ => "marble" }; for q in [-1.0, 1.0] { m.b(q * 38.0, 0.0, 0.0, 8.0, 15.0, 84.0, t); m.b(0.0, 0.0, q * 38.0, 70.0, 15.0, 8.0, t); } m.t(0.0, 9.0, 0.0, 70.0, 1.0, 70.0, "packed_ice", Rgb::hex(0x68A8D0)); m.b(0.0, 0.0, 0.0, 18.0, 28.0, 18.0, "column"); m.drum(0.0, 28.0, 0.0, 19.0, 4.0, t, t, W); m.t(0.0, 32.0, 0.0, 28.0, 0.6, 28.0, "packed_ice", Rgb::hex(0x78B8E0)); m.b(0.0, 32.0, 0.0, 7.0, 16.0, 7.0, "column"); m.drum(0.0, 48.0, 0.0, 8.0, 3.0, t, t, W); for i in 0..4 { let a = i as f32 * 1.571; m.t(a.sin() * 17.0, 10.0, a.cos() * 17.0, 1.6, 19.0, 1.6, "ice", Rgb::hex(0xC8E8F8)); } }
    // ---- shop stock --------------------------------------------------------
    DISPLAY_CASE "display case" Store(6), false true [32.0 34.0 20.0] 45.0 0.3 ["shop" "bakery" "jeweler" "cafe"] |m, s, f| { m.b(0.0, 0.0, 0.0, 32.0, 18.0, 19.0, s.panel); m.b(0.0, 18.0, 0.0, 30.0, 0.8, 17.0, "cloth"); m.b(0.0, 18.0, -9.2, 32.0, 14.0, 0.8, "glass"); m.b(0.0, 32.0, 0.0, 32.0, 0.8, 19.0, "glass"); for q in [-1.0, 1.0] { m.b(q * 15.6, 18.0, 0.0, 0.8, 14.0, 18.0, "glass"); } }
    GOODS "shelf of goods" Store(10), false true [32.0 58.0 13.0] 40.0 0.25 ["shop" "general"] |m, s, f| { m.b(0.0, 0.0, 5.6, 32.0, 56.0, 1.2, s.wood); for q in [-1.0, 1.0] { m.b(q * 15.4, 0.0, 0.0, 1.4, 56.0, 12.0, s.wood); } for i in 0..4 { m.b(0.0, i as f32 * 14.0 + 1.0, 0.0, 30.0, 1.4, 12.0, s.wood2); for c in 0..5 { let h = 4.0 + s.h(70 + i as i64 * 7 + c as i64) * 6.0; let k = (s.h(110 + i as i64 * 5 + c as i64) * 6.0) as usize; m.t(-11.6 + c as f32 * 5.8, i as f32 * 14.0 + 2.4, 0.0, 4.2, h, 5.0, ["ceramic", "paper", "crate", "cloth", "leather", "brass"][k % 6], [s.cloth, W, s.cloth2, Rgb::hex(0xC8603A), Rgb::hex(0x5A8A6A)][(k + c) % 5]); } } }
    CLOTHES_RAIL "clothes rail" Store(8), false true [38.0 48.0 14.0] 30.0 0.3 ["tailor" "shop"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 18.0, 0.0, 0.0, 1.4, 46.0, 1.4, s.metal); m.b(q * 18.0, 0.0, 0.0, 1.6, 1.4, 13.0, s.metal); } m.b(0.0, 45.0, 0.0, 37.0, 1.4, 1.4, s.metal); for i in 0..8 { let c = Rgb::hsv(s.h(120 + i), 0.45, 0.75); m.t(-14.0 + i as f32 * 4.0, 20.0 + s.h(130 + i) * 6.0, 0.0, 2.4, 24.0, 10.0, "cloth", c); } }
    COUNTER_S "service counter" Use::None, false true [32.0 33.0 20.0] 24.0 0.2 ["shop" "bar" "cafe" "bank" "police"] |m, s, f| { m.b(0.0, 0.0, 0.0, 32.0, 30.0, 17.0, s.panel); m.b(0.0, 30.0, 0.0, 32.0, 2.4, 21.0, if s.tier >= 3 { "marble" } else { s.wood2 }); if let Some(t) = s.trim { m.b(0.0, 4.0, -10.0, 32.0, 1.4, 1.4, t); } }
    ROPE_POST "queue post" Use::None, false true [9.0 30.0 9.0] 10.0 0.1 ["bank" "cafe" "station" "gallery"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 4.0, 1.6, "brass", "brass", W); m.b(0.0, 1.6, 0.0, 2.0, 26.0, 2.0, "brass"); m.b(0.0, 27.0, 0.0, 3.6, 3.0, 3.6, "brass"); m.r(8.0, 22.0, 0.0, 14.0, 1.6, 1.6, [0.0, 0.0, -14.0], "cloth", Rgb::hex(0x9A1E2A)); }
    // ---- on and around buildings -------------------------------------------
    TOWER_CLOCK "tower clock" Admire(0.6), false false [96.0 96.0 5.0] 120.0 0.7 ["tower"] |m, s, f| { for (w, h) in [(92.0, 60.0), (60.0, 92.0), (78.0, 78.0)] { m.b(0.0, 48.0 - h * 0.5 - 2.0, 0.0, w + 4.0, h + 4.0, 3.0, s.trim.unwrap_or("brass")); m.t(0.0, 48.0 - h * 0.5, -1.0, w, h, 3.0, "ceramic", Rgb::hex(0xF6EFD8)); } for i in 0..12 { let a = i as f32 * 0.5236; let r = 37.0; m.r(a.sin() * r, 48.0 + a.cos() * r, -2.8, if i % 3 == 0 { 3.4 } else { 2.0 }, 8.0, 0.8, [0.0, 0.0, -a.to_degrees()], "steel_dark", W); } m.r(9.0, 56.0, -3.4, 4.0, 26.0, 0.8, [0.0, 0.0, -48.0], "steel_dark", W); m.r(0.0, 65.0, -3.8, 2.6, 36.0, 0.8, [0.0, 0.0, 0.0], "steel_dark", W); m.b(0.0, 45.5, -4.0, 5.0, 5.0, 1.2, "gold"); }
    BELL "bell" Music(0.3), false false [30.0 34.0 30.0] 80.0 0.5 ["tower" "temple"] |m, s, f| { m.b(0.0, 30.0, 0.0, 34.0, 4.0, 4.0, "dark_planks"); m.b(0.0, 24.0, 0.0, 6.0, 6.0, 6.0, "brass"); m.drum(0.0, 14.0, 0.0, 8.0, 11.0, "brass", "brass", W); m.drum(0.0, 6.0, 0.0, 10.5, 8.0, "brass", "brass", W); m.drum(0.0, 3.0, 0.0, 13.0, 3.0, "brass", "brass", W); m.b(0.0, 0.0, 0.0, 4.0, 5.0, 4.0, "steel_dark"); }
    CLINIC_SIGN "clinic cross" Light, false false [40.0 40.0 5.0] 26.0 0.2 ["clinic" "sign"] |m, s, f| { let c = if matches!(s.culture, 2 | 3) { Rgb::hex(0x5CFF9A) } else { Rgb::hex(0xE03838) }; m.b(0.0, 1.0, 1.0, 38.0, 38.0, 2.0, "plastic"); m.glow(0.0, 7.0, -0.8, 9.0, 26.0, 1.6, "lamp_white", c); m.glow(0.0, 15.5, -0.8, 26.0, 9.0, 1.6, "lamp_white", c); }
    BARBER_POLE "barber's pole" Admire(0.1), false false [8.0 30.0 8.0] 12.0 0.3 ["barber" "sign"] |m, s, f| { m.b(0.0, 0.0, 0.0, 7.0, 3.0, 7.0, "brass"); for i in 0..6 { m.t(0.0, 3.0 + i as f32 * 4.0, 0.0, 5.0, 4.0, 5.0, "plastic", [Rgb::hex(0xD83A3A), W, Rgb::hex(0x3A5AC8)][i % 3]); } m.b(0.0, 27.0, 0.0, 7.0, 3.0, 7.0, "brass"); }
    PARASOL "parasol" Admire(0.2), false false [6.0 84.0 6.0] 16.0 0.4 ["cafe" "garden"] |m, s, f| {
        m.b(0.0, 0.0, 0.0, 13.0, 2.0, 13.0, s.metal);
        m.b(0.0, 2.0, 0.0, 2.2, 84.0, 2.2, s.wood);
        // the canopy steps up to its finial in turns of colour
        for (i, w) in [82.0, 62.0, 42.0, 22.0].into_iter().enumerate() {
            m.t(0.0, 78.0 + i as f32 * 3.0, 0.0, w, 3.2, w, "cloth", if i % 2 == 0 { s.cloth } else { s.cloth2 });
        }
        m.b(0.0, 90.0, 0.0, 3.4, 4.0, 3.4, s.trim.unwrap_or(s.wood));
        // and a scalloped edge
        for i in 0..6 {
            let x = -34.2 + i as f32 * 13.7;
            let (h, c) = if i % 2 == 0 { (8.0, s.cloth) } else { (6.5, s.cloth2) };
            for q in [-1.0, 1.0] {
                m.t(x, 78.4 - h, q * 40.6, 13.7, h, 0.8, "cloth", c);
                m.t(q * 40.6, 78.4 - h, x, 0.8, h, 13.7, "cloth", c);
            }
        }
    }
    FLAG "flag" Admire(0.2), false false [44.0 150.0 6.0] 14.0 0.4 ["civic" "tower"] |m, s, f| { m.b(-20.0, 0.0, 0.0, 2.4, 150.0, 2.4, s.metal); m.b(-20.0, 150.0, 0.0, 4.0, 4.0, 4.0, "gold"); for i in 0..5 { m.t(-15.0 + i as f32 * 8.0, 118.0 - (i % 2) as f32 * 1.6, (i % 2) as f32 * 2.0 - 1.0, 8.2, 26.0, 0.8, "cloth", s.cloth); m.t(-15.0 + i as f32 * 8.0, 127.0 - (i % 2) as f32 * 1.6, (i % 2) as f32 * 2.0 - 1.0, 8.3, 8.0, 1.0, "cloth", s.cloth2); } }
    DISH "satellite dish" Tool, false false [26.0 30.0 22.0] 24.0 -0.1 ["modern" "roof"] |m, s, f| { m.b(0.0, 0.0, 4.0, 3.0, 14.0, 3.0, "steel_dark"); m.r(0.0, 18.0, 0.0, 24.0, 24.0, 2.0, [-34.0, 0.0, 0.0], "ceramic", W); m.r(0.0, 20.0, -7.0, 1.4, 1.4, 14.0, [-34.0, 0.0, 0.0], "steel_dark", W); }
    VANE "weathervane" Admire(0.2), false false [26.0 32.0 4.0] 12.0 0.4 ["roof" "farm"] |m, s, f| { m.b(0.0, 0.0, 0.0, 1.6, 26.0, 1.6, "steel_dark"); m.b(0.0, 12.0, 0.0, 14.0, 1.2, 1.2, "steel_dark"); m.b(0.0, 12.0, 0.0, 1.2, 1.2, 14.0, "steel_dark"); m.b(0.0, 22.0, 0.0, 24.0, 1.4, 1.2, "brass"); m.r(12.0, 22.6, 0.0, 5.0, 5.0, 1.2, [0.0, 0.0, 45.0], "brass", W); m.b(-2.0, 24.0, 0.0, 8.0, 5.0, 1.2, "brass"); m.b(2.0, 28.0, 0.0, 3.4, 3.4, 1.2, "brass"); }
    LAUNDRY "washing line" Tool, false false [92.0 58.0 4.0] 3.0 0.1 ["yard" "home"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 45.0, 0.0, 0.0, 2.4, 56.0, 2.4, s.wood); } m.b(0.0, 53.0, 0.0, 90.0, 0.7, 0.7, "hay"); for i in 0..6 { let h = s.h(700 + i); let w = 8.0 + h * 5.0; m.t(-34.0 + i as f32 * 13.4, 53.0 - 16.0 - h * 8.0, 0.0, w, 16.0 + h * 8.0, 0.7, "cloth", [s.cloth, W, s.cloth2, Rgb::hex(0xD8C8B0)][(i % 4) as usize]); } }
    HANG_SIGN "hanging sign" Read(0.05), false false [20.0 24.0 3.0] 8.0 0.3 ["sign" "shop"] |m, s, f| { m.b(0.0, 21.0, 0.0, 22.0, 1.6, 1.6, "steel_dark"); for q in [-1.0, 1.0] { m.b(q * 7.0, 16.0, 0.0, 0.8, 5.0, 0.8, "chain"); } m.b(0.0, 0.0, 0.0, 19.0, 16.0, 1.8, s.wood2); m.b(0.0, 1.6, 0.0, 16.0, 12.8, 2.2, "sign"); }
    ANCHOR "anchor" Admire(0.2), false true [28.0 40.0 8.0] 20.0 0.2 ["dock"] |m, s, f| { m.b(0.0, 4.0, 0.0, 4.0, 32.0, 4.0, "rust_plate"); m.b(0.0, 28.0, 0.0, 22.0, 3.0, 3.0, "rust_plate"); m.b(0.0, 35.0, 0.0, 8.0, 5.0, 3.0, "rust_plate"); for q in [-1.0, 1.0] { m.r(q * 8.0, 5.0, 0.0, 16.0, 4.0, 4.0, [0.0, 0.0, q * 32.0], "rust_plate", W); m.r(q * 14.0, 12.0, 0.0, 7.0, 7.0, 2.0, [0.0, 0.0, 45.0], "rust_plate", W); } }
    NET "drying net" Tool, false false [60.0 44.0 6.0] 7.0 0.1 ["dock"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 28.0, 0.0, 0.0, 3.0, 44.0, 3.0, "dead_log"); } m.b(0.0, 40.0, 0.0, 58.0, 2.0, 2.0, "dead_log"); m.t(0.0, 8.0, 0.0, 54.0, 32.0, 0.8, "grate", Rgb::hex(0xC8B080)); for i in 0..5 { m.b(-22.0 + i as f32 * 11.0, 6.0, 0.0, 4.0, 4.0, 4.0, "fruit_orange"); } }
    CHURN "milk churn" Drink(0.6, 0.0, 0.0), false true [13.0 24.0 13.0] 9.0 0.1 ["farm" "dairy"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 6.0, 15.0, "brushed", "brushed", W); m.drum(0.0, 15.0, 0.0, 4.2, 5.0, "brushed", "brushed", W); m.drum(0.0, 20.0, 0.0, 5.0, 3.0, "brushed", "brushed", W); }
    BARROW "wheelbarrow" Tool, false true [20.0 18.0 40.0] 9.0 0.0 ["farm" "works" "garden"] |m, s, f| { m.b(0.0, 8.0, 0.0, 17.0, 1.6, 20.0, s.wood2); for q in [-1.0, 1.0] { m.r(q * 9.0, 13.0, 0.0, 1.4, 9.0, 21.0, [0.0, 0.0, q * -12.0], s.wood, W); m.b(q * 7.0, 8.0, 17.0, 1.8, 1.8, 18.0, s.wood); m.b(q * 7.0, 0.0, 9.0, 1.8, 8.0, 1.8, s.wood); } m.b(0.0, 10.0, -10.0, 17.0, 7.0, 1.4, s.wood); m.drum(0.0, 0.0, -14.0, 2.0, 8.0, "steel_dark", "steel_dark", W); if f > 0.05 { m.b(0.0, 9.6, 0.0, 15.0, 5.0, 18.0, "coarse_dirt"); } }
    BLACKBOARD "blackboard" Read(0.3), false false [60.0 34.0 2.0] 16.0 0.1 ["school" "wall"] |m, s, f| { m.b(0.0, 0.0, 0.4, 60.0, 34.0, 1.2, s.wood); m.t(0.0, 2.0, -0.4, 56.0, 30.0, 0.8, "plastic", Rgb::hex(0x3C5A48)); for i in 0..4 { let h = s.h(720 + i); m.b(-16.0 + (i % 2) as f32 * 26.0, 24.0 - i as f32 * 5.0, -0.9, 14.0 + h * 10.0, 1.0, 0.2, "milk"); } m.b(0.0, -1.0, -1.2, 40.0, 1.0, 2.4, s.wood); }
    SCHOOL_DESK "school desk" Write, false true [26.0 26.0 28.0] 9.0 0.0 ["school"] |m, s, f| { m.b(0.0, 20.0, -5.0, 24.0, 2.0, 14.0, s.wood2); for q in [-1.0, 1.0] { m.b(q * 10.0, 0.0, -5.0, 1.8, 20.0, 1.8, s.metal); m.b(q * 6.0, 0.0, 9.0, 1.6, 12.0, 1.6, s.metal); } m.b(0.0, 12.0, 9.0, 16.0, 1.8, 11.0, s.wood2); m.b(0.0, 14.0, 13.6, 16.0, 12.0, 1.4, s.wood2); m.b(-4.0, 22.0, -4.0, 6.0, 0.4, 8.0, "paper"); }
    SLIDE "slide" Play(0.8), false true [22.0 54.0 84.0] 40.0 0.3 ["playground"] |m, s, f| { for q in [-1.0, 1.0] { for z in [22.0, 38.0] { m.b(q * 9.0, 0.0, z, 2.4, 50.0, 2.4, "steel"); } m.r(q * 9.0, 24.0, -8.0, 1.6, 6.0, 74.0, [34.0, 0.0, 0.0], "plastic", s.cloth); } m.b(0.0, 40.0, 30.0, 20.0, 2.0, 18.0, "plastic"); m.r(0.0, 21.0, -8.0, 17.0, 1.6, 74.0, [34.0, 0.0, 0.0], "plastic", s.cloth2); for i in 0..6 { m.b(0.0, 5.0 + i as f32 * 6.4, 39.0, 18.0, 1.6, 2.0, "steel"); } }
    SWING "swings" Play(0.8), false false [78.0 70.0 44.0] 34.0 0.3 ["playground"] |m, s, f| { for q in [-1.0, 1.0] { m.r(q * 36.0, 34.0, 9.0, 3.0, 72.0, 3.0, [-14.0, 0.0, 0.0], s.metal, W); m.r(q * 36.0, 34.0, -9.0, 3.0, 72.0, 3.0, [14.0, 0.0, 0.0], s.metal, W); } m.b(0.0, 67.0, 0.0, 76.0, 3.0, 3.0, s.metal); for x in [-16.0, 16.0] { for q in [-1.0, 1.0] { m.b(x + q * 6.0, 17.0, 0.0, 0.8, 50.0, 0.8, "chain"); } m.t(x, 15.0, 0.0, 14.0, 2.0, 7.0, "plastic", s.cloth); } }
    ARMOUR "suit of armour" Admire(0.5), false true [16.0 60.0 12.0] 90.0 0.5 ["noble" "guard" "hall"] |m, s, f| { m.b(0.0, 0.0, 0.0, 18.0, 3.0, 14.0, s.panel); for q in [-1.0, 1.0] { m.b(q * 3.2, 3.0, 0.0, 4.6, 20.0, 5.4, "brushed"); m.b(q * 8.6, 23.0, 0.0, 4.0, 20.0, 5.0, "brushed"); m.b(q * 8.0, 40.0, 0.0, 6.6, 5.0, 7.0, "steel"); } m.b(0.0, 22.0, 0.0, 12.0, 20.0, 7.0, "brushed"); m.b(0.0, 24.0, -3.6, 8.0, 14.0, 0.8, "steel"); m.b(0.0, 44.0, 0.0, 8.0, 9.0, 8.0, "brushed"); m.b(0.0, 48.0, -4.2, 6.0, 1.4, 0.4, "steel_dark"); m.t(0.0, 53.0, 1.0, 2.0, 6.0, 7.0, "cloth", s.cloth); }
    TARGET "archery target" Tool, false true [34.0 46.0 14.0] 9.0 0.1 ["guard" "yard"] |m, s, f| { for q in [-1.0, 1.0] { m.r(q * 11.0, 22.0, 4.0, 2.0, 46.0, 2.0, [-10.0, 0.0, q * 6.0], s.wood, W); } m.b(0.0, 10.0, 0.0, 30.0, 30.0, 6.0, "hay"); for (i, c) in [0xF4F0E4, 0x2C2C30, 0x3A62C8, 0xD8342E, 0xF0C83A].into_iter().enumerate() { let k = 26.0 - i as f32 * 5.2; m.t(0.0, 25.0 - k * 0.5, -3.0 - i as f32 * 0.25, k, k, 0.6, "plastic", Rgb::hex(c)); } }
    PUNCHBAG "punchbag" Play(0.5), false false [12.0 60.0 12.0] 14.0 0.0 ["gym" "hang"] |m, s, f| { m.b(0.0, 36.0, 0.0, 6.0, 26.0, 0.6, "chain"); m.drum(0.0, 6.0, 0.0, 5.4, 30.0, "leather", "leather", W); m.drum(0.0, 14.0, 0.0, 5.7, 2.0, "steel_dark", "steel_dark", W); m.drum(0.0, 28.0, 0.0, 5.7, 2.0, "steel_dark", "steel_dark", W); }
    WEIGHTS "weight bench" Play(0.6), false true [48.0 34.0 40.0] 30.0 0.0 ["gym"] |m, s, f| { m.t(0.0, 12.0, 4.0, 10.0, 4.0, 36.0, "leather", Rgb::hex(0x4A4A58)); m.b(0.0, 0.0, 18.0, 12.0, 12.0, 2.4, "steel_dark"); m.b(0.0, 0.0, -10.0, 20.0, 12.0, 2.4, "steel_dark"); for q in [-1.0, 1.0] { m.b(q * 9.0, 12.0, -10.0, 2.0, 18.0, 2.0, "steel_dark"); for i in 0..2 { m.b(q * (17.0 + i as f32 * 3.0), 23.0 + i as f32, -11.0, 2.6, 14.0 - i as f32 * 2.0, 14.0 - i as f32 * 2.0, "steel_dark"); } } m.b(0.0, 29.0, -11.0, 46.0, 1.6, 1.6, "brushed"); }
    POOL_TABLE "billiard table" Play(1.0), false true [52.0 27.0 84.0] 90.0 0.4 ["tavern" "night" "club"] |m, s, f| { for q in [-1.0, 1.0] { for p in [-1.0, 1.0] { m.b(q * 20.0, 0.0, p * 34.0, 6.0, 19.0, 6.0, s.panel); } m.b(q * 23.6, 19.0, 0.0, 5.0, 8.0, 84.0, s.panel); m.b(0.0, 19.0, q * 39.6, 44.0, 8.0, 5.0, s.panel); } m.t(0.0, 20.0, 0.0, 44.0, 4.4, 76.0, "cloth", Rgb::hex(0x2E8A52)); for i in 0..9 { let h = |k: i64| s.h(740 + i * 5 + k); m.t((h(0) - 0.5) * 34.0, 24.4, (h(1) - 0.5) * 60.0, 2.0, 2.0, 2.0, "ceramic", [Rgb::hex(0xF0C83A), Rgb::hex(0xD83A3A), W, Rgb::hex(0x2A2A30), Rgb::hex(0x3A5AC8)][(i % 5) as usize]); } m.r(10.0, 25.6, 6.0, 1.0, 1.0, 46.0, [0.0, 30.0, 0.0], "birch_planks", W); }
    SLOTS "slot machine" Play(0.9), false true [22.0 54.0 20.0] 80.0 0.3 ["casino" "night"] |m, s, f| { m.t(0.0, 0.0, 0.0, 22.0, 22.0, 18.0, "plastic", s.cloth); m.t(0.0, 22.0, 2.0, 22.0, 24.0, 14.0, "plastic", s.cloth); m.b(0.0, 28.0, -5.4, 18.0, 11.0, 0.6, "steel_dark"); for i in 0..3 { m.glow(-5.6 + i as f32 * 5.6, 29.0, -5.9, 4.8, 9.0, 0.4, "lamp_white", [Rgb::hex(0xFFD0D0), Rgb::hex(0xFFF0B0), Rgb::hex(0xD0F0FF)][i]); m.b(-5.6 + i as f32 * 5.6, 32.0, -6.2, 2.6, 3.0, 0.3, ["fruit_red", "fruit_yellow", "fruit_purple"][(s.h(760 + i as i64) * 3.0) as usize % 3]); } m.glow(0.0, 46.0, 0.0, 22.0, 7.0, 12.0, "neon_yellow", W); m.b(12.4, 20.0, 0.0, 2.0, 14.0, 2.0, "brushed"); m.b(12.4, 34.0, 0.0, 4.0, 4.0, 4.0, "fruit_red"); }
    CARD_TABLE "card table" Play(0.9), false true [56.0 25.0 36.0] 40.0 0.3 ["casino" "tavern"] |m, s, f| { m.b(0.0, 0.0, 0.0, 14.0, 22.0, 10.0, s.panel); m.b(0.0, 21.0, 0.0, 56.0, 3.0, 34.0, s.panel); m.t(0.0, 23.4, 0.0, 51.0, 1.0, 30.0, "cloth", Rgb::hex(0x24784A)); for i in 0..6 { let h = |k: i64| s.h(780 + i * 4 + k); m.r((h(0) - 0.5) * 40.0, 24.7, (h(1) - 0.5) * 22.0, 3.0, 0.2, 4.4, [0.0, h(2) * 90.0, 0.0], "paper", W); } for i in 0..4 { m.t(-15.0 + i as f32 * 10.0, 24.4, 9.0, 2.6, 2.0 + s.h(800 + i) * 4.0, 2.6, "plastic", [Rgb::hex(0xD83A3A), Rgb::hex(0x3A5AC8), Rgb::hex(0x2A2A30), Rgb::hex(0x3E9A5A)][i as usize]); } }
    DECKS "mixing decks" Music(1.0), false true [58.0 34.0 26.0] 120.0 0.3 ["night" "stage"] |m, s, f| { m.b(0.0, 0.0, 0.0, 56.0, 28.0, 22.0, "cladding_black"); m.glow(0.0, 6.0, -11.4, 50.0, 14.0, 0.6, "neon_bar_violet", W); m.b(0.0, 28.0, 0.0, 58.0, 2.0, 25.0, "steel_dark"); for q in [-1.0, 1.0] { m.drum(q * 18.0, 30.0, 0.0, 8.0, 1.6, "cladding_black", "steel_dark", W); m.b(q * 18.0, 31.6, 0.0, 3.0, 0.4, 3.0, "fruit_orange"); } m.b(0.0, 30.0, 0.0, 14.0, 2.4, 18.0, "keys"); m.glow(0.0, 32.4, 6.0, 10.0, 0.6, 4.0, "screen", W); }
    HARP "harp" Music(0.8), false true [28.0 52.0 12.0] 120.0 0.7 ["noble" "stage" "temple"] |m, s, f| { m.b(0.0, 0.0, 0.0, 26.0, 4.0, 11.0, "gold"); m.b(-11.0, 4.0, 0.0, 3.4, 46.0, 3.4, "gold"); m.r(3.0, 25.0, 0.0, 4.0, 46.0, 8.0, [0.0, 0.0, 26.0], "teak_planks", W); m.r(-2.0, 48.0, 0.0, 22.0, 3.6, 3.6, [0.0, 0.0, -12.0], "gold", W); for i in 0..8 { m.b(-8.0 + i as f32 * 2.2, 8.0 + i as f32 * 4.0, 0.0, 0.3, 38.0 - i as f32 * 4.4, 0.3, "brushed"); } }
    TELESCOPE "telescope" Admire(0.6), false true [30.0 60.0 70.0] 160.0 0.6 ["observatory"] |m, s, f| { m.drum(0.0, 0.0, 0.0, 12.0, 6.0, "steel_dark", "steel_dark", W); m.b(0.0, 6.0, 0.0, 8.0, 24.0, 8.0, "steel"); m.b(0.0, 28.0, 0.0, 18.0, 8.0, 10.0, "brass"); m.r(0.0, 38.0, 0.0, 11.0, 11.0, 62.0, [32.0, 0.0, 0.0], "brass", W); m.r(0.0, 56.0, -29.0, 14.0, 14.0, 7.0, [32.0, 0.0, 0.0], "steel_dark", W); m.r(0.0, 20.0, 28.0, 6.0, 6.0, 10.0, [32.0, 0.0, 0.0], "steel_dark", W); }
    COFFIN "coffin" Dread(0.3), false true [24.0 18.0 62.0] 20.0 -0.3 ["crypt" "grave" "undertaker"] |m, s, f| { m.b(0.0, 0.0, 0.0, 22.0, 13.0, 60.0, s.panel); m.b(0.0, 13.0, 0.0, 24.0, 3.0, 62.0, s.wood); m.b(0.0, 16.0, -8.0, 3.0, 0.8, 26.0, "brass"); m.b(0.0, 16.0, -14.0, 13.0, 0.8, 3.0, "brass"); for q in [-1.0, 1.0] { for z in [-18.0, 18.0] { m.b(q * 11.8, 7.0, z, 1.4, 2.0, 7.0, "brass"); } } }
    GOLD_BARS "stack of bullion" Admire(0.8), false true [22.0 12.0 18.0] 900.0 0.8 ["vault" "bank"] |m, s, f| { for l in 0..3 { for i in 0..(3 - l) { m.b((i as f32 - (2 - l) as f32 * 0.5) * 7.4, l as f32 * 4.0, 0.0, 6.6, 3.8, 15.0, "gold"); } } }
    SPINNING "spinning wheel" Tool, false true [30.0 36.0 16.0] 18.0 0.3 ["weaver" "home"] |m, s, f| { m.b(0.0, 8.0, 0.0, 28.0, 2.0, 8.0, s.wood2); for (x, z) in [(-12.0, -3.0), (-12.0, 3.0), (12.0, 0.0)] { m.b(x, 0.0, z, 1.8, 8.0, 1.8, s.wood); } for i in 0..8 { let a = i as f32 * 0.785; m.r(-6.0 + a.cos() * 10.0, 24.0 + a.sin() * 10.0, 0.0, 1.8, 8.6, 1.8, [0.0, 0.0, a.to_degrees()], s.wood, W); } for i in 0..4 { m.r(-6.0, 24.0, 0.0, 0.8, 20.0, 0.8, [0.0, 0.0, i as f32 * 45.0], s.wood2, W); } m.b(11.0, 10.0, 0.0, 2.0, 12.0, 2.0, s.wood); m.b(11.0, 20.0, 0.0, 4.0, 4.0, 6.0, "wool"); }
    WOOL_BALE "bale of cloth" Store(2), true true [20.0 12.0 12.0] 12.0 0.2 ["weaver" "tailor" "warehouse"] |m, s, f| { m.t(0.0, 0.0, 0.0, 20.0, 11.0, 11.0, "cloth", Rgb::hsv(s.h(820), 0.5, 0.72)); for x in [-6.0, 6.0] { m.b(x, 0.0, 0.0, 1.4, 11.4, 11.4, "hay"); } }
    LOG_PILE "log pile" Store(2), false true [36.0 22.0 26.0] 6.0 0.0 ["sawmill" "yard" "farm"] |m, s, f| { for l in 0..3 { for i in 0..(4 - l) { m.raw(Vec3::new((i as f32 - (3 - l) as f32 * 0.5) * 8.6, 4.0 + l as f32 * 7.2, 0.0), Vec3::new(8.0, 7.4, 25.0), Quat::IDENTITY, ["oak_log", "oak_log", "oak_log"], W); } } }
    ORE_CART "mine cart" Store(8), false true [24.0 24.0 32.0] 26.0 0.0 ["mine"] |m, s, f| { m.b(0.0, 6.0, 0.0, 22.0, 2.0, 30.0, "rust_plate"); for q in [-1.0, 1.0] { m.b(q * 10.6, 8.0, 0.0, 1.6, 13.0, 31.0, "rust_plate"); m.b(0.0, 8.0, q * 15.0, 22.0, 13.0, 1.6, "rust_plate"); for z in [-10.0, 10.0] { m.b(q * 10.0, 0.0, z, 2.4, 7.0, 7.0, "steel_dark"); } } if f > 0.05 { m.b(0.0, 14.0, 0.0, 19.0, 6.0 * f, 28.0, ["ore_coal", "ore_iron", "ore_copper"][(s.h(830) * 3.0) as usize % 3]); } }
    STREET_LAMP "street lamp" Light, false false [14.0 118.0 14.0] 20.0 0.3 ["street" "light"] |m, s, f| { let old = !matches!(s.culture, 2 | 3); m.drum(0.0, 0.0, 0.0, 4.0, 5.0, "steel_dark", "steel_dark", W); m.b(0.0, 5.0, 0.0, 3.0, 90.0, 3.0, "steel_dark"); if old { m.b(0.0, 92.0, 0.0, 9.0, 2.0, 9.0, "steel_dark"); m.glow(0.0, 94.0, 0.0, 8.0, 12.0, 8.0, "lamp_warm", W); m.b(0.0, 106.0, 0.0, 11.0, 2.0, 11.0, "steel_dark"); m.b(0.0, 108.0, 0.0, 6.0, 3.0, 6.0, "steel_dark"); } else { m.b(0.0, 95.0, -12.0, 3.0, 3.0, 26.0, "steel_dark"); m.glow(0.0, 92.0, -20.0, 9.0, 3.0, 14.0, "lamp_white", W); } }
    ROAD_SIGN "road sign" Read(0.05), false false [18.0 72.0 3.0] 6.0 0.0 ["street" "modern"] |m, s, f| { m.b(0.0, 0.0, 0.0, 2.0, 70.0, 2.0, "brushed"); m.t(0.0, 52.0, -1.4, 17.0, 17.0, 0.8, "plastic", [Rgb::hex(0xD83030), Rgb::hex(0x2E62C0), Rgb::hex(0xF0C020)][(s.h(840) * 3.0) as usize % 3]); m.b(0.0, 58.0, -2.0, 11.0, 4.0, 0.6, "plastic"); }
    TRAFFIC_LIGHT "traffic light" Light, false false [10.0 96.0 10.0] 30.0 0.0 ["street" "modern"] |m, s, f| { m.b(0.0, 0.0, 0.0, 3.4, 70.0, 3.4, "steel_dark"); m.b(0.0, 68.0, 0.0, 9.0, 26.0, 7.0, "steel_dark"); for (i, c) in [0x30E070, 0xF0C020, 0xF03030].into_iter().enumerate() { m.glow(0.0, 70.5 + i as f32 * 8.0, -3.8, 5.6, 5.6, 0.8, "lamp_white", Rgb::hex(c)); } }
    BUS_SHELTER "tram shelter" Sit(0.3), false true [92.0 74.0 34.0] 40.0 0.1 ["street" "station"] |m, s, f| { for q in [-1.0, 1.0] { m.b(q * 44.0, 0.0, 14.0, 2.4, 70.0, 2.4, s.metal); m.b(q * 44.0, 0.0, -12.0, 2.4, 70.0, 2.4, s.metal); m.b(q * 44.0, 12.0, 1.0, 0.8, 50.0, 24.0, "glass"); } m.b(0.0, 12.0, 14.0, 86.0, 50.0, 0.8, "glass"); m.b(0.0, 70.0, 0.0, 94.0, 3.0, 36.0, s.metal); m.b(-8.0, 13.0, 9.0, 56.0, 2.0, 9.0, s.wood2); for x in [-30.0, 14.0] { m.b(x, 0.0, 9.0, 2.4, 13.0, 7.0, s.metal); } m.b(34.0, 26.0, 13.0, 16.0, 24.0, 0.6, "map"); }
    BOAT "rowing boat" Tool, false true [40.0 20.0 104.0] 40.0 0.3 ["dock"] |m, s, f| { m.b(0.0, 1.0, 0.0, 24.0, 3.0, 78.0, s.wood); for q in [-1.0, 1.0] { m.r(q * 15.0, 9.0, 0.0, 2.4, 15.0, 80.0, [0.0, 0.0, q * -16.0], s.wood2, W); m.r(q * 8.6, 9.0, -44.0, 2.4, 14.0, 24.0, [0.0, q * 32.0, 0.0], s.wood2, W); m.b(q * 17.0, 16.0, 0.0, 3.0, 2.0, 82.0, s.wood); m.r(q * 6.0, 18.0, 6.0, 1.8, 1.8, 58.0, [2.0, q * 6.0, 0.0], "birch_planks", W); } m.b(0.0, 3.0, 40.0, 30.0, 14.0, 2.4, s.wood2); for z in [-18.0, 12.0] { m.b(0.0, 10.0, z, 30.0, 2.0, 9.0, s.wood); } }
    // ---- the Husbandry -----------------------------------------------------
    HOOK "meat hook" Dread(0.6), false false [6.0 30.0 6.0] 12.0 -0.9 ["husk" "butcher" "hang"] |m, s, f| { m.b(0.0, 13.0, 0.0, 6.0, 20.0, 0.6, "chain"); m.b(0.0, 8.0, 0.0, 1.8, 6.0, 1.8, "steel_dark"); m.b(0.0, 2.0, -2.0, 1.8, 1.8, 6.0, "steel_dark"); m.b(0.0, 2.0, -4.4, 1.6, 5.0, 1.6, "brushed"); m.b(0.0, 2.0, 0.0, 1.8, 7.0, 1.8, "steel_dark"); }
    BONE_PILE "sorted bones" Dread(0.7), false true [28.0 14.0 26.0] 4.0 -0.9 ["husk" "grave"] |m, s, f| { for i in 0..14 { let h = |k: i64| s.h(200 + i * 5 + k); m.r((h(0) - 0.5) * 20.0, 1.6 + h(1) * 8.0, (h(2) - 0.5) * 18.0, 2.0, 2.0, 8.0 + h(3) * 7.0, [h(4) * 60.0 - 30.0, h(0) * 360.0, 0.0], "bio_bone", W); } for i in 0..3 { let h = |k: i64| s.h(300 + i * 5 + k); m.r((h(0) - 0.5) * 14.0, 8.0 + h(1) * 3.0, (h(2) - 0.5) * 12.0, 7.0, 6.6, 7.0, [h(3) * 40.0, h(4) * 360.0, 0.0], "bio_bone", W); } }
    TAG_BIN "bin of ear tags" Dread(0.5), false true [18.0 14.0 18.0] 3.0 -0.8 ["husk"] |m, s, f| { m.b(0.0, 0.0, 0.0, 17.0, 11.0, 17.0, "rust_plate"); for i in 0..12 { let h = |k: i64| s.h(400 + i * 5 + k); m.r((h(0) - 0.5) * 12.0, 11.4, (h(1) - 0.5) * 12.0, 4.0, 0.5, 3.0, [h(2) * 50.0 - 25.0, h(3) * 360.0, 0.0], "bio_tag", W); } }
    SPECIMEN "specimen jar" Dread(0.7), false true [18.0 40.0 18.0] 60.0 -0.8 ["husk" "lab"] |m, s, f| { m.b(0.0, 0.0, 0.0, 18.0, 5.0, 18.0, "bio_plate"); m.glow(0.0, 5.0, 0.0, 14.0, 1.0, 14.0, "bio_sac", W); m.b(-1.0, 12.0, 0.0, 7.0, 14.0, 6.0, "bio_flesh"); m.r(3.0, 21.0, -1.0, 3.0, 10.0, 3.0, [18.0, 0.0, 30.0], "bio_bone", W); m.t(0.0, 5.0, 0.0, 16.0, 28.0, 16.0, "bio_membrane", Rgb::hex(0xFFE0B0)); m.b(0.0, 33.0, 0.0, 18.0, 5.0, 18.0, "bio_rib"); m.b(0.0, 38.0, 0.0, 4.0, 14.0, 4.0, "bio_conduit"); }
    LIMB_CRATE "crate of parts" Dread(0.9), false true [28.0 20.0 20.0] 14.0 -1.0 ["husk"] |m, s, f| { m.b(0.0, 0.0, 0.0, 27.0, 13.0, 19.0, "rust_heavy"); for i in 0..5 { let h = |k: i64| s.h(500 + i * 5 + k); m.r(-9.0 + i as f32 * 4.4, 14.0 + h(1) * 3.0, (h(2) - 0.5) * 8.0, 4.0, 4.0, 15.0, [h(3) * 50.0 - 70.0, h(4) * 60.0 - 30.0, 0.0], "hide", W); m.b(-9.0 + i as f32 * 4.4, 12.0, 0.0, 3.0, 2.0, 3.0, "meat"); } }
    CAGE "holding cage" Dread(0.9), false true [42.0 62.0 42.0] 80.0 -1.0 ["husk" "prison"] |m, s, f| { m.b(0.0, 0.0, 0.0, 42.0, 2.4, 42.0, "rust_heavy"); m.b(0.0, 59.0, 0.0, 42.0, 2.4, 42.0, "rust_heavy"); for q in [-1.0, 1.0] { m.b(q * 20.4, 2.4, 0.0, 0.8, 57.0, 41.0, "bars"); m.b(0.0, 2.4, q * 20.4, 41.0, 57.0, 0.8, "bars"); for p in [-1.0, 1.0] { m.b(q * 20.0, 0.0, p * 20.0, 2.6, 61.0, 2.6, "rust_plate"); } } }
    RESTRAINT "restraint chair" Dread(1.0), false true [24.0 46.0 30.0] 90.0 -1.0 ["husk" "prison"] |m, s, f| { m.b(0.0, 0.0, 0.0, 10.0, 12.0, 10.0, "bio_plate"); m.b(0.0, 12.0, 0.0, 20.0, 3.0, 20.0, "rust_plate"); m.r(0.0, 28.0, 10.0, 20.0, 30.0, 3.0, [-10.0, 0.0, 0.0], "bio_rib", W); m.r(0.0, 45.0, 12.0, 11.0, 6.0, 3.0, [-10.0, 0.0, 0.0], "leather", W); for q in [-1.0, 1.0] { m.b(q * 10.6, 20.0, -1.0, 3.6, 2.4, 19.0, "bio_plate"); m.b(q * 10.6, 22.4, -6.0, 5.0, 2.0, 3.0, "leather"); m.b(q * 5.0, 4.0, -11.0, 5.0, 3.0, 3.0, "leather"); m.r(q * 5.0, 8.0, -11.0, 3.0, 12.0, 3.0, [12.0, 0.0, 0.0], "rust_plate", W); } m.b(7.0, 40.0, 16.0, 2.0, 20.0, 2.0, "bio_conduit"); }
    FEEDER "feeding nozzle" Dread(0.7), false false [10.0 24.0 14.0] 30.0 -0.9 ["husk" "wall"] |m, s, f| { m.b(0.0, 8.0, 5.0, 10.0, 12.0, 4.0, "bio_plate"); m.r(0.0, 12.0, 0.0, 3.6, 3.6, 12.0, [24.0, 0.0, 0.0], "bio_conduit", W); m.b(0.0, 7.4, -6.0, 5.0, 3.0, 4.0, "bio_flesh"); m.t(0.0, 5.0, -6.0, 1.4, 3.0, 1.4, "bio_membrane", Rgb::hex(0xFFE0A0)); m.b(0.0, 20.0, 5.0, 4.0, 4.0, 4.0, "bio_spine"); }
    ALARM "herding bell" Dread(0.6), false true [14.0 52.0 14.0] 40.0 -0.6 ["husk"] |m, s, f| { m.b(0.0, 0.0, 0.0, 10.0, 3.0, 10.0, "bio_plate"); m.b(0.0, 3.0, 0.0, 4.0, 38.0, 4.0, "bio_spine"); m.b(0.0, 38.0, -3.0, 13.0, 11.0, 8.0, "bio_rib"); m.glow(0.0, 41.0, -7.4, 6.0, 5.0, 0.8, "bio_eye", W); }
}

/// Build a prop's quads in texels around its own origin.
pub fn model(kind: u16, culture: u8, tier: u8, seed: u32, fill: f32) -> Vec<Quad> {
    let mut m = M::fresh(culture, tier, seed);
    (DEFS[kind as usize].build)(&mut m, fill);
    m.q
}

/// Workstation models: the block they stand in is their footprint.
pub fn station(b: Id, culture: u8, seed: u32) -> Vec<Quad> {
    let mut m = M { q: Vec::with_capacity(60), s: Look::new(culture, 2, seed), glow: false };
    let s = m.s.clone();
    match b {
        ST_WORKBENCH => { m.legs(30.0, 28.0, 22.0, 4.0); m.b(0.0, 22.0, 0.0, 32.0, 4.0, 30.0, "oak_planks"); m.b(-8.0, 26.0, 4.0, 10.0, 1.4, 3.0, "brushed"); m.b(6.0, 26.0, -4.0, 2.0, 1.6, 11.0, "dark_planks"); m.b(6.0, 26.0, -9.0, 6.0, 3.0, 3.0, "steel_dark"); m.b(12.0, 26.0, 8.0, 5.0, 5.0, 7.0, "steel_dark"); }
        ST_FORGE => { m.b(0.0, 0.0, 0.0, 32.0, 18.0, 30.0, "cobble"); for q in [-1.0, 1.0] { m.b(q * 13.6, 18.0, 0.0, 4.6, 7.0, 30.0, "cobble"); } m.b(0.0, 18.0, 13.0, 24.0, 12.0, 4.0, "cobble"); m.glow(0.0, 18.0, -1.0, 23.0, 3.0, 24.0, "ember", W); m.glow(0.0, 21.0, 2.0, 14.0, 9.0, 0.4, "fire", W); m.b(0.0, 30.0, 10.0, 26.0, 8.0, 12.0, "steel_dark"); m.b(0.0, 38.0, 11.0, 12.0, 26.0, 10.0, "cobble"); }
        ST_ANVIL => { m.b(0.0, 0.0, 0.0, 15.0, 12.0, 15.0, "oak_log"); m.b(0.0, 12.0, 0.0, 12.0, 3.0, 9.0, "steel_dark"); m.b(0.0, 15.0, 0.0, 6.0, 5.0, 6.0, "steel_dark"); m.b(0.0, 20.0, 0.0, 18.0, 6.0, 8.0, "steel_dark"); m.b(-12.0, 21.0, 0.0, 7.0, 4.0, 5.0, "steel_dark"); m.b(4.0, 26.0, 0.0, 2.0, 1.4, 12.0, "dark_planks"); m.b(4.0, 26.0, -5.0, 4.0, 4.0, 4.0, "brushed"); }
        ST_OVEN => { m.b(0.0, 0.0, 0.0, 32.0, 14.0, 31.0, "red_brick"); m.b(0.0, 14.0, 1.0, 30.0, 18.0, 28.0, "red_brick"); m.b(0.0, 32.0, 1.0, 22.0, 6.0, 20.0, "red_brick"); m.b(0.0, 15.0, -13.4, 16.0, 12.0, 0.8, "steel_dark"); m.glow(0.0, 16.0, -13.9, 12.0, 7.0, 0.4, "ember", W); m.b(8.0, 38.0, 6.0, 8.0, 24.0, 8.0, "red_brick"); m.b(-9.0, 14.0, -14.6, 9.0, 4.0, 4.0, "crust"); }
        ST_STOVE => { m.b(0.0, 0.0, 0.0, 31.0, 27.0, 27.0, "brushed"); m.k(0.0, 27.0, 0.0, 31.4, 1.6, 27.4, "burner", "steel_dark"); m.b(0.0, 3.0, -13.7, 25.0, 14.0, 0.6, "glass_dark"); m.b(0.0, 18.6, -14.4, 24.0, 1.4, 1.6, "brushed"); m.b(0.0, 21.0, -13.8, 28.0, 4.6, 0.6, "dial"); m.drum(-7.0, 28.6, 4.0, 5.0, 7.0, "cooked", "copper", W); m.b(0.0, 48.0, 5.0, 30.0, 6.0, 18.0, "brushed"); m.b(0.0, 54.0, 9.0, 10.0, 10.0, 9.0, "brushed"); }
        ST_BUTCHER => { m.legs(28.0, 26.0, 14.0, 5.0); m.k(0.0, 14.0, 0.0, 31.0, 12.0, 29.0, "oak_planks", "oak_log"); m.b(-6.0, 26.0, 2.0, 12.0, 4.0, 9.0, "meat"); m.r(8.0, 30.0, -3.0, 1.0, 7.0, 8.0, [0.0, 20.0, 0.0], "brushed", W); m.r(8.6, 33.0, 3.6, 1.6, 2.4, 6.0, [0.0, 20.0, 0.0], "dark_planks", W); m.b(6.0, 26.0, 8.0, 5.0, 2.0, 5.0, "bio_bone"); }
        ST_COUNTER | ST_REGISTER => { m.b(0.0, 0.0, 1.0, 32.0, 28.0, 26.0, s.panel); m.b(0.0, 28.0, 0.0, 32.0, 2.4, 30.0, s.wood2); if b == ST_REGISTER { m.b(0.0, 30.4, 1.0, 16.0, 7.0, 14.0, s.metal); m.r(0.0, 39.0, -1.0, 14.0, 4.0, 10.0, [30.0, 0.0, 0.0], "keys", W); m.b(0.0, 37.0, 6.0, 16.0, 8.0, 3.0, s.metal); m.glow(0.0, 41.0, 4.3, 11.0, 3.0, 0.4, "lamp_warm", W); } else { m.b(9.0, 30.4, 3.0, 6.0, 5.0, 6.0, "ceramic"); m.b(-8.0, 30.4, 2.0, 10.0, 0.6, 7.0, "paper"); } }
        ST_ESPRESSO => { m.b(0.0, 0.0, 1.0, 32.0, 28.0, 26.0, "panel_dark"); m.b(0.0, 28.0, 0.0, 32.0, 2.4, 30.0, "marble"); m.b(-2.0, 30.4, 4.0, 22.0, 16.0, 13.0, "brushed"); m.b(-2.0, 42.0, -3.0, 22.0, 4.0, 6.0, "steel_dark"); for x in [-8.0, 0.0] { m.b(x, 39.0, -4.0, 3.0, 3.0, 3.0, "brass"); m.b(x, 40.0, -8.0, 1.6, 1.6, 7.0, "dark_planks"); m.t(x, 30.4, -4.0, 4.0, 4.0, 4.0, "ceramic", W); } for i in 0..4 { m.t(-9.0 + i as f32 * 5.0, 46.4, 4.0, 4.0, 3.6, 4.0, "ceramic", [W, s.cloth][i % 2]); } m.b(12.0, 30.4, 4.0, 6.0, 7.0, 6.0, "steel_dark"); m.b(12.0, 37.4, 4.0, 7.0, 6.0, 7.0, "glass"); m.b(12.0, 37.6, 4.0, 5.6, 4.0, 5.6, "coffee"); }
        ST_TAP => { m.b(0.0, 0.0, 1.0, 32.0, 28.0, 26.0, s.panel); m.b(0.0, 28.0, 0.0, 32.0, 2.6, 31.0, s.wood2); m.b(0.0, 30.6, 0.0, 20.0, 1.6, 6.0, "brass"); for x in [-6.0, 0.0, 6.0] { m.b(x, 32.0, 0.0, 2.0, 9.0, 2.0, "brass"); m.b(x, 41.0, 0.0, 2.6, 6.0, 2.6, "dark_planks"); m.b(x, 36.0, -2.6, 1.4, 1.4, 4.0, "brass"); } m.b(11.0, 30.6, 6.0, 4.4, 6.0, 4.4, "barrel"); m.b(0.0, 5.0, -13.6, 32.0, 1.6, 1.6, "brass"); }
        ST_LOOM => { for q in [-1.0, 1.0] { m.b(q * 14.0, 0.0, -8.0, 3.0, 34.0, 3.0, s.wood); m.b(q * 14.0, 0.0, 10.0, 3.0, 46.0, 3.0, s.wood); m.b(q * 14.0, 18.0, 1.0, 3.0, 3.0, 18.0, s.wood); } m.b(0.0, 32.0, -8.0, 30.0, 3.0, 3.0, s.wood); m.b(0.0, 43.0, 10.0, 30.0, 3.0, 3.0, s.wood); m.t(0.0, 20.0, -7.4, 24.0, 12.0, 0.8, "cloth_rib", s.cloth); m.r(0.0, 34.0, 1.0, 24.0, 0.6, 24.0, [-36.0, 0.0, 0.0], "cloth_rib", s.cloth2); m.b(0.0, 16.0, -8.0, 26.0, 4.0, 4.0, "cloth"); }
        ST_SEWING => { m.legs(30.0, 24.0, 23.0, 3.0); m.b(0.0, 23.0, 0.0, 32.0, 2.4, 27.0, s.wood2); m.t(-7.0, 25.4, 2.0, 14.0, 2.0, 16.0, "cloth", s.cloth); m.b(6.0, 25.4, 2.0, 14.0, 2.4, 6.0, "steel_dark"); m.b(11.0, 27.8, 2.0, 4.0, 8.0, 5.0, "steel_dark"); m.b(5.0, 33.8, 2.0, 14.0, 3.6, 4.0, "steel_dark"); m.b(0.0, 28.0, 2.0, 1.4, 6.0, 1.4, "brushed"); m.b(13.6, 30.0, 2.0, 1.0, 7.0, 7.0, "brass"); }
        ST_WHEEL => { m.b(0.0, 0.0, 2.0, 26.0, 18.0, 24.0, s.wood); m.drum(0.0, 18.0, 0.0, 9.0, 3.0, "stone", "stone", W); m.drum(0.0, 21.0, 0.0, 4.6, 6.0, "clay", "terracotta", W); m.drum(0.0, 27.0, 0.0, 3.2, 4.0, "clay", "terracotta", W); m.b(-12.0, 18.0, 10.0, 6.0, 6.0, 6.0, "clay"); }
        ST_KILN => { m.b(0.0, 0.0, 0.0, 30.0, 20.0, 30.0, "terracotta"); m.b(0.0, 20.0, 0.0, 24.0, 12.0, 24.0, "terracotta"); m.b(0.0, 32.0, 0.0, 15.0, 9.0, 15.0, "terracotta"); m.b(0.0, 41.0, 0.0, 8.0, 14.0, 8.0, "terracotta"); m.b(0.0, 3.0, -15.2, 14.0, 13.0, 0.8, "steel_dark"); m.glow(0.0, 4.4, -15.7, 10.0, 8.0, 0.4, "ember", W); }
        ST_SAW => { m.legs(30.0, 26.0, 22.0, 3.4); m.k(0.0, 22.0, 0.0, 32.0, 3.0, 30.0, "steel", s.wood); m.b(0.0, 25.0, -2.0, 0.8, 8.0, 15.0, "brushed"); m.b(0.0, 25.0, -2.0, 0.7, 10.0, 9.0, "brushed"); m.b(8.0, 25.0, 0.0, 7.0, 2.0, 30.0, "oak_planks"); m.b(-9.0, 0.0, 0.0, 10.0, 5.0, 14.0, "hay"); }
        ST_TANNER => { for q in [-1.0, 1.0] { m.r(q * 13.0, 24.0, 0.0, 2.6, 50.0, 2.6, [0.0, 0.0, q * -4.0], "oak_log", W); } for y in [8.0, 43.0] { m.b(0.0, y, 0.0, 30.0, 2.4, 2.4, "oak_log"); } m.b(0.0, 13.0, 0.0, 20.0, 27.0, 0.9, "leather"); for q in [-1.0, 1.0] { for y in [15.0, 26.0, 37.0] { m.b(q * 11.4, y, 0.0, 4.0, 0.6, 0.6, "hay"); } } }
        ST_BREWER => { m.drum(0.0, 4.0, 0.0, 13.0, 24.0, "copper", "copper", W); m.drum(0.0, 28.0, 0.0, 9.0, 6.0, "copper", "copper", W); m.drum(0.0, 34.0, 0.0, 4.6, 5.0, "copper", "copper", W); m.b(0.0, 0.0, 0.0, 28.0, 4.0, 28.0, "red_brick"); m.glow(0.0, 0.6, -14.1, 10.0, 3.0, 0.4, "ember", W); m.r(9.0, 38.0, 0.0, 16.0, 2.4, 2.4, [0.0, 0.0, -30.0], "copper", W); m.b(0.0, 8.0, -14.0, 2.4, 2.4, 5.0, "brass"); }
        ST_CHEESE => { m.legs(26.0, 26.0, 14.0, 3.0); m.b(0.0, 14.0, 0.0, 28.0, 2.4, 28.0, s.wood2); m.drum(0.0, 16.4, 0.0, 8.0, 7.0, "cheese", "barrel", W); for q in [-1.0, 1.0] { m.b(q * 11.0, 16.0, 0.0, 2.6, 28.0, 2.6, s.wood); } m.b(0.0, 42.0, 0.0, 28.0, 3.4, 4.0, s.wood); m.b(0.0, 24.0, 0.0, 2.6, 20.0, 2.6, "steel_dark"); m.b(0.0, 23.0, 0.0, 14.0, 2.0, 14.0, s.wood); m.b(0.0, 46.0, 0.0, 14.0, 1.6, 1.6, "steel_dark"); }
        ST_MILL => { m.drum(0.0, 0.0, 0.0, 14.0, 12.0, "stone", "stone", W); m.drum(0.0, 12.0, 0.0, 12.0, 8.0, "stone", "stone", W); m.b(0.0, 20.0, 0.0, 4.0, 20.0, 4.0, s.wood); m.b(10.0, 24.0, 0.0, 14.0, 2.4, 2.4, s.wood); m.b(0.0, 12.4, -13.0, 9.0, 2.0, 6.0, "milk"); m.b(-3.0, 38.0, 0.0, 13.0, 9.0, 13.0, s.wood); }
        ST_APOTHECARY => { m.b(0.0, 0.0, 1.0, 32.0, 26.0, 25.0, "panel_dark"); m.b(0.0, 26.0, 0.0, 32.0, 2.0, 29.0, s.wood2); m.b(0.0, 28.0, 11.0, 32.0, 24.0, 4.0, "dark_planks"); for r in 0..2 { m.b(0.0, 38.0 + r as f32 * 9.0, 7.0, 30.0, 1.2, 6.0, "dark_planks"); } for i in 0..10 { let c = Rgb::hsv(s.h(i as i64) , 0.6, 0.9); m.t(-13.0 + (i % 5) as f32 * 6.4, 39.2 + (i / 5) as f32 * 9.0, 7.0, 3.4, 5.6, 3.4, "ice", c); } m.drum(-7.0, 28.0, -4.0, 4.0, 4.4, "stone", "marble", W); m.r(-6.0, 34.0, -4.0, 1.4, 8.0, 1.4, [0.0, 0.0, -24.0], "marble", W); m.b(8.0, 28.0, -3.0, 4.6, 7.0, 4.6, "glass"); m.t(8.0, 28.2, -3.0, 3.8, 4.0, 3.8, "ice", Rgb::hex(0x70E0A0)); }
        ST_SURGERY => { m.b(0.0, 0.0, 0.0, 14.0, 20.0, 14.0, "steel"); m.b(0.0, 20.0, 0.0, 30.0, 3.0, 32.0, "brushed"); m.t(0.0, 23.0, 0.0, 26.0, 2.4, 32.0, "cloth", Rgb::hex(0x9AC8C0)); m.b(0.0, 25.4, 10.0, 14.0, 2.0, 8.0, "cloth"); m.b(13.0, 0.0, 13.0, 2.0, 58.0, 2.0, "brushed"); m.b(5.0, 56.0, 6.0, 16.0, 2.0, 2.0, "brushed"); m.glow(0.0, 52.0, 0.0, 13.0, 3.0, 13.0, "lamp_white", W); m.b(-14.0, 25.0, -10.0, 9.0, 0.8, 7.0, "brushed"); m.b(-14.0, 25.8, -10.0, 0.8, 0.6, 5.0, "brushed"); }
        ST_DESK | ST_TERMINAL | ST_GUARD => { for q in [-1.0, 1.0] { m.b(q * 11.0, 0.0, 1.0, 9.0, 23.0, 24.0, if b == ST_TERMINAL { "steel_dark" } else { s.panel }); } m.b(0.0, 23.0, 0.0, 32.0, 2.4, 29.0, if b == ST_TERMINAL { "cladding_white" } else { s.wood2 }); if b == ST_TERMINAL { m.b(0.0, 25.4, 6.0, 7.0, 1.0, 6.0, "steel_dark"); m.b(0.0, 26.0, 8.0, 2.0, 6.0, 1.4, "steel_dark"); m.b(0.0, 31.0, 7.0, 24.0, 14.0, 1.4, "steel_dark"); m.screen(0.0, 31.8, 6.1, 22.6, 12.4); m.k(0.0, 25.4, -5.0, 16.0, 1.2, 6.0, "keys", "steel_dark"); } else if b == ST_GUARD { m.k(-2.0, 25.4, 0.0, 20.0, 0.4, 16.0, "map", "paper"); m.b(11.0, 25.4, 5.0, 4.0, 8.0, 4.0, "police_blue"); m.b(10.0, 25.4, -6.0, 6.0, 1.0, 8.0, "leather"); m.b(-12.0, 25.4, 9.0, 3.0, 3.0, 3.0, "brass"); } else { m.b(-6.0, 25.4, 0.0, 9.0, 1.4, 11.0, "paper"); m.b(6.0, 25.4, 4.0, 9.0, 5.0, 7.0, "books"); m.b(10.0, 25.4, -5.0, 3.0, 3.0, 3.0, "steel_dark"); m.r(10.6, 31.0, -5.0, 0.7, 8.0, 0.7, [0.0, 0.0, -20.0], "milk", W); } }
        ST_LECTERN => { m.b(0.0, 0.0, 0.0, 16.0, 3.0, 16.0, "dark_planks"); m.b(0.0, 3.0, 0.0, 8.0, 26.0, 8.0, "panel_dark"); m.r(0.0, 32.0, 0.0, 22.0, 2.4, 17.0, [22.0, 0.0, 0.0], "dark_planks", W); m.r(0.0, 34.2, 0.0, 17.0, 1.4, 12.0, [22.0, 0.0, 0.0], "paper", W); }
        ST_ALTAR => { let t = match culture { 4 => "gothic_trim", 5 => "red_lacquer", 8 => "sandstone_glyph", _ => "marble" }; m.b(0.0, 0.0, 0.0, 32.0, 4.0, 28.0, t); m.b(0.0, 4.0, 0.0, 26.0, 20.0, 20.0, t); m.b(0.0, 24.0, 0.0, 32.0, 4.0, 26.0, t); m.t(0.0, 28.0, 0.0, 12.0, 0.6, 27.0, "cloth", s.cloth); m.t(0.0, 14.0, -13.3, 12.0, 14.6, 0.6, "cloth", s.cloth); for q in [-1.0, 1.0] { m.b(q * 11.0, 28.0, 3.0, 2.4, 8.0, 2.4, "wax"); m.glow(q * 11.0, 36.0, 3.0, 1.4, 2.6, 1.4, "lamp_warm", Rgb::hex(0xFFD890)); } m.b(0.0, 28.6, 3.0, 5.0, 1.4, 5.0, "gold"); m.b(0.0, 30.0, 3.0, 1.6, 12.0, 1.6, "gold"); m.r(0.0, 44.0, 3.0, 7.0, 7.0, 1.6, [0.0, 0.0, 45.0], "gold", W); }
        ST_VAULT => { m.b(0.0, 0.0, 1.0, 32.0, 48.0, 28.0, "steel_dark"); m.b(0.0, 3.0, -13.6, 26.0, 42.0, 2.4, "steel"); for a in 0..4 { m.r(0.0, 24.0, -15.6, 14.0, 1.6, 1.6, [0.0, 0.0, a as f32 * 45.0], "brass", W); } m.b(0.0, 22.0, -16.6, 4.0, 4.0, 2.0, "brass"); for y in [9.0, 36.0] { m.b(14.0, y, -14.0, 3.0, 5.0, 4.0, "brushed"); } }
        ST_PRESS => { m.legs(28.0, 26.0, 16.0, 4.0); m.b(0.0, 16.0, 0.0, 30.0, 4.0, 28.0, s.wood); m.k(0.0, 20.0, -2.0, 18.0, 1.6, 18.0, "paper", "steel_dark"); for q in [-1.0, 1.0] { m.b(q * 12.0, 20.0, 2.0, 4.0, 28.0, 5.0, "steel_dark"); } m.b(0.0, 46.0, 2.0, 30.0, 5.0, 6.0, "steel_dark"); m.b(0.0, 28.0, 0.0, 16.0, 3.0, 16.0, "steel_dark"); m.b(0.0, 31.0, 2.0, 3.6, 16.0, 3.6, "brushed"); m.b(12.0, 38.0, -4.0, 2.0, 2.0, 16.0, "brass"); }
        ST_JEWELER => { m.b(0.0, 0.0, 1.0, 32.0, 24.0, 25.0, "panel_dark"); m.b(0.0, 24.0, 0.0, 32.0, 2.0, 29.0, "dark_planks"); m.t(0.0, 26.0, -2.0, 18.0, 0.8, 14.0, "cloth", Rgb::hex(0x24305A)); for i in 0..5 { m.r(-6.0 + i as f32 * 3.0, 28.0, -2.0 + (i % 2) as f32 * 3.0, 1.8, 1.8, 1.8, [45.0, 45.0, 0.0], ["fruit_red", "gold", "packed_ice", "fruit_green", "gold"][i], W); } m.b(11.0, 26.0, 6.0, 1.0, 12.0, 1.0, "brass"); m.r(7.0, 38.0, 2.0, 1.0, 1.0, 10.0, [0.0, 40.0, 0.0], "brass", W); m.b(3.0, 36.0, -2.0, 6.0, 0.8, 6.0, "glass"); }
        ST_BARBER => { m.drum(0.0, 0.0, 0.0, 8.0, 2.0, "brushed", "brushed", W); m.b(0.0, 2.0, 0.0, 5.0, 10.0, 5.0, "brushed"); m.t(0.0, 12.0, 0.0, 20.0, 5.0, 20.0, "leather", Rgb::hex(0xE05A50)); m.r(0.0, 28.0, 9.0, 19.0, 24.0, 4.0, [-10.0, 0.0, 0.0], "leather", Rgb::hex(0xE05A50)); m.b(0.0, 41.0, 11.0, 10.0, 6.0, 4.0, "leather"); for q in [-1.0, 1.0] { m.b(q * 10.6, 17.0, 0.0, 3.0, 6.0, 17.0, "brushed"); } m.b(0.0, 5.0, -12.0, 14.0, 1.4, 7.0, "brushed"); }
        ST_STAGE => { for i in 0..3 { m.r((i as f32 * 2.094).sin() * 3.4, 3.4, (i as f32 * 2.094).cos() * 3.4, 1.2, 1.2, 9.0, [38.0, i as f32 * 120.0, 0.0], "steel_dark", W); } m.b(0.0, 5.0, 0.0, 1.4, 27.0, 1.4, "steel_dark"); m.r(0.0, 36.0, 0.0, 19.0, 13.0, 1.0, [-16.0, 0.0, 0.0], "steel_dark", W); m.r(0.0, 36.6, -0.9, 15.0, 11.0, 0.4, [-16.0, 0.0, 0.0], "paper", W); }
        ST_BOARD => { for q in [-1.0, 1.0] { m.b(q * 14.0, 0.0, 2.0, 2.6, 50.0, 2.6, "oak_log"); } m.b(0.0, 18.0, 1.0, 30.0, 26.0, 1.6, "oak_planks"); for i in 0..6 { let h = |k: i64| s.h(i * 7 + k); m.r(-10.0 + (i % 3) as f32 * 10.0 + h(0) * 2.0, 25.0 + (i / 3) as f32 * 12.0 + h(1) * 2.0, 0.0, 7.0, 8.0, 0.4, [0.0, 0.0, h(2) * 14.0 - 7.0], "paper", W); } m.b(0.0, 46.0, 1.0, 34.0, 2.0, 9.0, "roof_wood"); }
        ST_GENERATOR => { m.b(0.0, 0.0, 0.0, 30.0, 4.0, 28.0, "hazard"); m.b(-3.0, 4.0, 0.0, 20.0, 20.0, 24.0, "steel"); m.b(11.0, 4.0, 0.0, 8.0, 14.0, 18.0, "steel_dark"); for i in 0..4 { m.b(-3.0, 24.0, -9.0 + i as f32 * 6.0, 20.0, 3.0, 2.4, "steel_dark"); } m.b(11.0, 18.0, 5.0, 3.0, 22.0, 3.0, "rust_plate"); m.glow(-3.0, 15.0, -12.2, 9.0, 5.0, 0.4, "screen", W); m.b(-9.0, 9.0, -12.4, 5.0, 5.0, 0.6, "dial"); }
        ST_LAB => { m.b(0.0, 0.0, 1.0, 32.0, 26.0, 25.0, "cladding_white"); m.b(0.0, 26.0, 0.0, 32.0, 1.8, 29.0, "brushed"); for (x, c) in [(-11.0, 0x60E090), (-5.0, 0xE060A0), (1.0, 0x60A0F0)] { m.t(x, 28.0, 6.0, 3.6, 5.0, 3.6, "ice", Rgb::hex(c)); m.b(x, 27.8, 6.0, 4.4, 8.0, 4.4, "glass"); } m.b(9.0, 27.8, 4.0, 10.0, 11.0, 10.0, "plastic"); m.screen(9.0, 31.0, -1.2, 8.0, 6.0); m.b(-6.0, 27.8, -6.0, 11.0, 0.8, 8.0, "brushed"); m.b(-6.0, 28.6, -6.0, 5.0, 1.0, 5.0, "bio_flesh"); }
        ST_STALL => { let c = if s.h(4) > 0.5 { "awning_red" } else { "awning_green" }; for q in [-1.0, 1.0] { m.b(q * 14.6, 0.0, 13.0, 2.4, 62.0, 2.4, s.wood); m.b(q * 14.6, 0.0, -13.0, 2.4, 52.0, 2.4, s.wood); } m.b(0.0, 0.0, -4.0, 28.0, 20.0, 18.0, "crate"); m.r(0.0, 25.0, -5.0, 30.0, 2.0, 23.0, [14.0, 0.0, 0.0], s.wood2, W); for i in 0..12 { let t = ["fruit_red", "fruit_green", "fruit_orange", "crust", "fruit_yellow", "fruit_purple"][(i / 4 * 2 + (s.h(5) * 3.0) as usize) % 6]; m.b(-10.5 + (i % 4) as f32 * 7.0, 25.6 - (i / 4) as f32 * 1.4 + 1.4, 1.0 - (i / 4) as f32 * 6.4, 5.0, 4.0, 5.0, t); } m.r(0.0, 57.0, 0.0, 34.0, 1.4, 34.0, [20.0, 0.0, 0.0], c, W); m.b(0.0, 47.0, -16.4, 34.0, 5.0, 0.8, c); }
        ST_BEEHIVE => { m.legs(20.0, 20.0, 8.0, 2.4); for i in 0..3 { m.b(0.0, 8.0 + i as f32 * 9.0, 0.0, 22.0 - (i % 2) as f32, 9.0, 22.0 - (i % 2) as f32, "birch_planks"); } m.b(0.0, 10.0, -11.2, 9.0, 1.6, 0.6, "steel_dark"); m.b(0.0, 9.0, -13.0, 12.0, 0.9, 4.0, "birch_planks"); m.b(0.0, 35.0, 0.0, 26.0, 2.4, 26.0, "corrugated"); m.b(9.0, 25.0, -11.3, 3.0, 4.0, 0.6, "wax"); }
        ST_COOP => { m.legs(28.0, 24.0, 6.0, 2.4); m.b(0.0, 6.0, 0.0, 30.0, 14.0, 26.0, "oak_planks"); for x in [-7.0, 7.0] { m.b(x, 8.0, -13.0, 11.0, 9.0, 1.0, "steel_dark"); m.b(x, 8.0, -13.4, 10.0, 3.0, 2.0, "hay"); m.b(x, 10.6, -13.8, 2.4, 2.6, 2.4, "ceramic"); } m.r(0.0, 24.0, 0.0, 33.0, 2.0, 30.0, [10.0, 0.0, 0.0], "roof_wood", W); }
        ST_TROUGH => { for q in [-1.0, 1.0] { m.b(q * 12.0, 0.0, 0.0, 3.0, 10.0, 16.0, "oak_log"); m.b(0.0, 8.0, q * 8.0, 32.0, 9.0, 2.0, "oak_planks"); m.b(q * 15.0, 8.0, 0.0, 2.0, 9.0, 15.0, "oak_planks"); } m.b(0.0, 8.0, 0.0, 30.0, 6.0, 15.0, "hay"); }
        ST_COMPOST => { for q in [-1.0, 1.0] { m.b(q * 13.0, 0.0, 0.0, 2.0, 22.0, 28.0, "grey_planks"); m.b(0.0, 0.0, q * 13.0, 26.0, 22.0, 2.0, "grey_planks"); } m.b(0.0, 0.0, 0.0, 24.0, 16.0, 24.0, "coarse_dirt"); m.b(3.0, 16.0, 2.0, 9.0, 3.0, 8.0, "veg_leaf"); }
        ST_LEVER => { m.b(0.0, 0.0, 0.0, 14.0, 20.0, 12.0, "steel_dark"); m.b(0.0, 20.0, 0.0, 16.0, 2.0, 14.0, "hazard"); m.r(0.0, 29.0, -3.0, 2.4, 17.0, 2.4, [20.0, 0.0, 0.0], "brushed", W); m.b(0.0, 35.0, -6.6, 4.6, 4.6, 4.6, "fruit_red"); }
        ST_CHEST => { m.b(0.0, 0.0, 0.0, 28.0, 14.0, 20.0, s.wood); m.b(0.0, 14.0, 0.0, 29.0, 7.0, 21.0, s.wood2); for q in [-1.0, 1.0] { m.b(q * 9.0, 0.0, 0.0, 2.6, 21.4, 21.6, s.metal); } m.b(0.0, 11.0, -10.8, 4.6, 6.0, 1.4, "brass"); }
        ST_BED => return model(p::BED, culture, 2, seed, 1.0).into_iter().map(|mut q| { for v in &mut q.p { v.z += 15.0; } q }).collect(),
        ST_HOOKRAIL => { m.b(0.0, 27.0, 0.0, 5.0, 5.0, 32.0, "rust_plate"); m.b(0.0, 25.6, 0.0, 8.0, 1.6, 32.0, "steel_dark"); for z in [-8.0, 8.0] { m.b(0.0, 13.0, z, 5.0, 13.0, 0.6, "chain"); m.b(0.0, 7.0, z, 1.8, 7.0, 1.8, "steel_dark"); m.b(0.0, 4.0, z - 2.0, 1.8, 1.8, 6.0, "steel_dark"); m.b(0.0, 4.0, z - 4.4, 1.6, 5.0, 1.6, "brushed"); } }
        ST_VAT => { m.b(0.0, 0.0, 0.0, 30.0, 9.0, 30.0, "bio_plate"); m.glow(0.0, 9.0, 0.0, 22.0, 1.0, 22.0, "bio_sac", W); // something upright and still inside
            m.b(0.0, 13.0, 1.0, 8.0, 17.0, 6.0, "hide"); m.b(0.0, 30.0, 1.0, 9.0, 13.0, 6.0, "hide"); m.b(0.0, 43.0, 0.4, 7.0, 7.4, 7.0, "hide"); for q in [-1.0, 1.0] { m.r(q * 5.8, 34.0, 0.0, 2.6, 15.0, 2.8, [14.0, 0.0, q * 7.0], "hide", W); m.r(q * 6.0, 54.0, 5.0, 1.8, 14.0, 1.8, [30.0, 0.0, q * -20.0], "bio_conduit", W); m.b(q * 14.0, 0.0, 0.0, 4.0, 62.0, 5.0, "bio_rib"); }
            m.b(0.0, 48.0, 5.0, 3.0, 12.0, 3.0, "bio_spine"); m.t(0.0, 9.0, 0.0, 25.0, 49.0, 25.0, "bio_membrane", Rgb::hex(0xFFD8A0)); m.b(0.0, 58.0, 0.0, 30.0, 6.0, 30.0, "bio_rib"); }
        ST_GRAFTER => { m.b(0.0, 0.0, 2.0, 14.0, 18.0, 14.0, "bio_plate"); m.r(0.0, 22.0, 0.0, 22.0, 4.0, 31.0, [-8.0, 0.0, 0.0], "bio_rib", W); m.r(0.0, 24.6, 0.0, 15.0, 2.0, 30.0, [-8.0, 0.0, 0.0], "leather", W); for q in [-1.0, 1.0] { m.b(q * 14.0, 0.0, 12.0, 3.6, 52.0, 3.6, "bio_spine"); for (i, z) in [2.0, -7.0].into_iter().enumerate() { m.r(q * (10.0 - i as f32 * 2.0), 47.0, z + 3.0, 2.0, 2.0, 17.0, [22.0, q * 20.0, 0.0], "steel_dark", W); m.r(q * 5.6, 38.0, z - 4.0, 1.4, 14.0, 1.4, [-10.0, 0.0, q * 14.0], "brushed", W); } m.b(q * 9.6, 26.0, -8.0, 4.0, 3.0, 3.0, "leather"); m.b(q * 9.6, 27.0, 6.0, 4.0, 3.0, 3.0, "leather"); } m.glow(0.0, 50.0, 8.0, 9.0, 4.0, 9.0, "bio_eye", W); }
        ST_RENDERER => { for q in [-1.0, 1.0] { m.b(q * 14.0, 0.0, 0.0, 4.0, 30.0, 9.0, "bio_rib"); } for i in 0..4 { m.r(0.0, 24.0, 0.0, 24.0, 27.0, 11.0, [i as f32 * 45.0, 0.0, 0.0], "rust_heavy", W); } m.b(0.0, 22.0, 0.0, 34.0, 4.0, 4.0, "steel_dark"); m.glow(0.0, 1.0, 0.0, 20.0, 5.0, 20.0, "ember", Rgb::hex(0xFF9060)); m.b(0.0, 0.0, 0.0, 26.0, 2.0, 26.0, "bio_plate"); m.b(0.0, 42.0, 0.0, 13.0, 12.0, 13.0, "bio_teeth"); m.b(0.0, 6.0, -14.0, 9.0, 7.0, 5.0, "bio_flesh"); }
        _ => { m.b(0.0, 0.0, 0.0, 30.0, 26.0, 30.0, "crate"); }
    }
    m.q
}

/// Height of the seat or mattress, metres: the top of whatever is under the middle.
pub fn rest_height(k: u16, culture: u8, tier: u8) -> f32 {
    type Cache = std::sync::Mutex<rustc_hash::FxHashMap<(u16, u8, u8), f32>>;
    static C: std::sync::OnceLock<Cache> = std::sync::OnceLock::new();
    let c = C.get_or_init(Default::default);
    if let Some(h) = c.lock().expect("never poisoned").get(&(k, culture, tier)) {
        return *h;
    }
    let sleep = matches!(DEFS[k as usize].what, Use::Sleep(_));
    let mut best: Option<f32> = Option::None;
    for q in model(k, culture, tier, 3, 1.0) {
        if q.n.y < 0.8 {
            continue;
        }
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in q.p {
            lo = lo.min(p / 32.0);
            hi = hi.max(p / 32.0);
        }
        let y = hi.y;
        if lo.x < 0.04 && hi.x > -0.04 && lo.z < 0.06 && hi.z > -0.06 && y > 0.04 && y < 0.85 {
            // the lowest bunk, but the top of a cushion
            best = Some(match best { Some(b) if sleep => if y - b > 0.35 { b } else { b.max(y) }, Some(b) => b.max(y), Option::None => y });
        }
    }
    let h = best.unwrap_or(if sleep { 0.5 } else { 0.45 });
    c.lock().expect("never poisoned").insert((k, culture, tier), h);
    h
}

pub fn kind(name: &str) -> Option<u16> {
    DEFS.iter().position(|d| d.name == name).map(|i| i as u16)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seats_are_at_sitting_height() {
        for (k, d) in DEFS.iter().enumerate() {
            let h = |c| rest_height(k as u16, c, 2);
            match d.what {
                Use::Sit(_) => assert!((0.08..0.85).contains(&h(0)), "{} {}", d.name, h(0)),
                Use::Sleep(_) => assert!((0.05..0.75).contains(&h(1)), "{} {}", d.name, h(1)),
                _ => {}
            }
        }
        eprintln!("chair {} sofa {} bed {} double {} bunk {} cot {}", rest_height(p::CHAIR, 0, 2), rest_height(p::SOFA, 0, 2), rest_height(p::BED, 0, 2), rest_height(p::DOUBLE_BED, 1, 3), rest_height(p::BUNK, 4, 1), rest_height(p::COT, 0, 0));
    }
    #[test]
    fn every_culture_and_class_has_its_own_hundred() {
        assert!(COUNT_P >= 100, "{COUNT_P}");
        let mut looks = std::collections::HashSet::new();
        for k in 0..COUNT_P as u16 {
            for c in 0..10u8 {
                for t in 0..5u8 {
                    let q = model(k, c, t, 7, 1.0);
                    assert!(!q.is_empty(), "{}", DEFS[k as usize].name);
                    let mut h = k as u64;
                    for x in &q {
                        assert!(x.p.iter().all(|v| v.is_finite() && v.length() < 200.0));
                        h = crate::rng::splitmix(h ^ x.layer as u64 ^ ((x.tint[0] as u64) << 20) ^ ((x.tint[1] as u64) << 30) ^ (x.p[0].y.to_bits() as u64) << 8);
                    }
                    looks.insert(h);
                }
            }
        }
        eprintln!("{COUNT_P} archetypes, {} distinct looks", looks.len());
        assert!(looks.len() > 3000, "{}", looks.len());
    }
    #[test]
    fn stations_are_modelled() {
        for (i, b) in BLOCKS.iter().enumerate() {
            if b.kind == Kind::Model {
                for c in 0..10 {
                    let q = station(i as u16, c, 3);
                    assert!(q.len() > 6 * 3, "{}", b.name);
                }
            }
        }
    }
}
