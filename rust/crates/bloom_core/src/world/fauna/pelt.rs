//! Hides. A hide is painted texel by texel for one animal in particular: what it inherited, how old it
//! is, which sex and what season, and, when it is dead, how far the others have got with it.
//!
//! The brush knows where on the body each texel will sit, so markings are put down on the animal and
//! not on the sheet: a stripe that starts on the back comes down the leg by itself.

use super::shop::{Cut, Face, Reg};
use super::Form;
use crate::color::Rgb;
use crate::genome::Coat;
use glam::{Quat, Vec2, Vec3};

/// What lies over the ground colour.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pat {
    Plain,
    /// spots: colour, how large, how many of the places for one are taken
    Spots(u32, f32, f32),
    /// rings: rim, middle, how large
    Rings(u32, u32, f32),
    /// bars round the body: colour, how far apart, what share of that they take, how they wander
    Bars(u32, f32, f32, f32),
    /// fields with a net of pale lines between them
    Net(u32, f32),
    /// a few large patches, as large as the genes say
    Patch(u32),
    /// scales, or scutes, of a size, with dark joints
    Scale(f32),
    /// single hairs of another colour
    Fleck(u32, f32),
    /// feathers one over another, each with an edge
    Row(u32, f32),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slit { Round, Flat, Tall }

/// Colours, and where they are.
#[derive(Clone, Copy)]
pub struct Pelt {
    pub back: u32,
    pub side: u32,
    pub belly: u32,
    /// how high up the flank the belly's colour comes, and how gradually
    pub low: f32,
    pub soft: f32,
    pub leg: u32,
    /// how far up the leg that goes, 0..1
    pub sock: f32,
    pub face: u32,
    pub muzzle: u32,
    /// round the eye; nought for none
    pub ring: u32,
    /// inside of the ear, and its tip (nought for none)
    pub ear: u32,
    pub ear_tip: u32,
    pub tail: u32,
    pub tip: u32,
    /// where on the tail the tip begins
    pub tip_at: f32,
    /// round the root of the tail, so many texels
    pub rump: (u32, f32),
    pub mane: u32,
    /// down the middle of the back, so many texels wide
    pub line: (u32, f32),
    pub pat: Pat,
    /// what the young have instead
    pub young: Pat,
    pub winter: Option<(u32, u32)>,
    pub horn: u32,
    pub hoof: u32,
    pub nose: u32,
    pub skin: u32,
    pub eye: u32,
    pub slit: Slit,
    /// how much the hairs differ from one another
    pub grain: f32,
    /// how much of its own colour comes through
    pub vary: f32,
    pub wet: bool,
    /// a ring of teeth where the nose would be
    pub maw: bool,
    /// only a grown male has the mane
    pub his: bool,
    /// the last word, for whatever only this kind has
    pub mark: fn(&At, &Look, Rgb) -> Rgb,
}
pub fn plain(_: &At, _: &Look, c: Rgb) -> Rgb {
    c
}
pub const FUR: Pelt = Pelt {
    back: 0x8A5E38, side: 0xA8703E, belly: 0xE8D8BC, low: 0.22, soft: 0.16, leg: 0x9A6636, sock: 0.7, face: 0x9A6838, muzzle: 0x6A4A30, ring: 0, ear: 0xD8B8A0, ear_tip: 0, tail: 0x9A6636, tip: 0x9A6636, tip_at: 0.7,
    rump: (0, 0.0), mane: 0x6A4A30, line: (0, 0.0), pat: Pat::Plain, young: Pat::Plain, winter: None, horn: 0xC8B48E, hoof: 0x2A211C, nose: 0x1E1618, skin: 0xC89A88, eye: 0x20140E, slit: Slit::Round, grain: 0.20, vary: 0.12, wet: false, maw: false, his: false, mark: plain,
};

/// Which of its kind this one is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Look {
    pub male: bool,
    /// 0 young, 1 grown, 2 old
    pub age: u8,
    pub winter: bool,
    pub seed: u32,
    /// 0 whole .. 4 bones
    pub eaten: u8,
}

/// One texel of it, and where that will be.
pub struct At {
    pub reg: Reg,
    /// texels, on the standing animal
    pub p: Vec3,
    pub n: Vec3,
    /// round the part and along it
    pub u: f32,
    pub v: f32,
    /// 0 at the breastbone .. 1 at the back
    pub hi: f32,
    /// -0.5 at the breast .. 0.5 at the rump
    pub z: f32,
    /// on the head: right, up and forward, in half skulls
    pub f: Vec3,
    /// 0 at the ground .. 1 where the leg leaves the body
    pub leg: f32,
    pub seed: u32,
}

pub struct Skin {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

/// Alpha says more than whether there is anything there. Eyes throw light back at night.
pub const EYE: u8 = 250;
/// Shines by itself.
pub const GLOW: u8 = 240;
/// Wet, or polished.
pub const WET: u8 = 230;
/// Light comes through it.
pub const THIN: u8 = 220;

pub fn hash(x: i32, y: i32, z: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ (z as u32).wrapping_mul(0xC2B2_AE3D) ^ s.wrapping_mul(0x27D4_EB2F);
    h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 13)).wrapping_mul(0xC2B2_AE35);
    ((h ^ (h >> 16)) >> 8) as f32 / 16_777_216.0
}
/// Smooth lumps, 0..1.
pub fn lumps(p: Vec3, s: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let f = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let (x, y, z) = (i.x as i32, i.y as i32, i.z as i32);
    let g = |a: i32, b: i32, c: i32| hash(x + a, y + b, z + c, s);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(l(g(0, 0, 0), g(1, 0, 0), f.x), l(g(0, 1, 0), g(1, 1, 0), f.x), f.y), l(l(g(0, 0, 1), g(1, 0, 1), f.x), l(g(0, 1, 1), g(1, 1, 1), f.x), f.y), f.z)
}
/// Distance to the nearest and the next of a scatter of points, and which the nearest is.
pub fn cells(p: Vec3, s: u32) -> (f32, f32, f32) {
    let i = p.floor();
    let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0);
    for z in -1..=1 {
        for y in -1..=1 {
            for x in -1..=1 {
                let c = i + Vec3::new(x as f32, y as f32, z as f32);
                let (cx, cy, cz) = (c.x as i32, c.y as i32, c.z as i32);
                let q = c + Vec3::new(hash(cx, cy, cz, s), hash(cx, cy, cz, s ^ 0x51), hash(cx, cy, cz, s ^ 0xA2)) * 0.8 + 0.1;
                let d = (q - p).length();
                if d < a {
                    (b, a, id) = (a, d, hash(cx, cy, cz, s ^ 0xF3));
                } else if d < b {
                    b = d;
                }
            }
        }
    }
    (a, b, id)
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn hx(v: u32) -> Rgb {
    Rgb::hex(v)
}

/// What the brush has to know of the body it is painting.
struct Easel {
    belly: f32,
    back: f32,
    long: f32,
    leg: f32,
    head: Vec3,
    droop: Quat,
    skull: Vec3,
    tail: Vec3,
    four: bool,
}

fn easel(c: &Cut, form: &Form, skull: [f32; 3]) -> Easel {
    let mut e = Easel { belly: 0.0, back: 1.0, long: 1.0, leg: 1.0, head: Vec3::ZERO, droop: Quat::IDENTITY, skull: Vec3::from(skull).max(Vec3::splat(0.5)) * 0.5, tail: Vec3::ZERO, four: false };
    match form {
        Form::Four(f) => {
            (e.belly, e.back, e.long, e.leg, e.four) = (f.belly, f.back, f.long, f.belly, true);
            e.head = c.bones[f.head as usize].at;
            e.droop = Quat::from_rotation_x(f.droop.to_radians());
            e.tail = c.bones[f.tail[0] as usize].at;
        }
        Form::Bird(f) => {
            let y = c.bones[f.body as usize].at.y;
            (e.belly, e.back, e.leg) = (y - f.half, y + f.half, f.leg);
            e.head = c.bones[f.head as usize].at;
            e.tail = c.bones[f.tail as usize].at;
            e.long = (e.tail.z * 2.2).max(1.0);
        }
        Form::Fish(f) => (e.back, e.long) = (f.half * 2.0, f.long),
        Form::Snake(f) => (e.back, e.long) = (f.half * 2.0, f.link * 11.0),
        Form::Bug(f) => {
            (e.belly, e.back, e.leg) = (f.ride, f.ride * 2.0 + 4.0, f.ride);
            e.head = c.bones[f.head as usize].at;
        }
        Form::Swarm(f) => (e.back, e.long) = (f.size, f.size),
        Form::Jelly(f) => (e.belly, e.back) = (f.half * 0.6, f.half * 1.2),
        Form::Snail(f) => (e.back, e.long) = (f.half * 2.0, f.half * 8.0),
    }
    e
}

/// Paint the hide of one of them. `skull` is the size of its head, so that a mask sits on the face.
pub fn paint(c: &Cut, form: &Form, skull: [f32; 3], q: &Pelt, coat: &Coat, look: &Look) -> Skin {
    let mut px = vec![0u8; (c.w * c.h * 4) as usize];
    let e = easel(c, form, skull);
    let own = Rgb(coat.base[0], coat.base[1], coat.base[2]);
    let mut taken = vec![false; (c.w * c.h) as usize];
    for f in &c.faces {
        let lo = f.v.iter().fold(Vec2::splat(f32::MAX), |a, v| a.min(v.uv));
        let hi = f.v.iter().fold(Vec2::splat(f32::MIN), |a, v| a.max(v.uv));
        for y in lo.y.floor() as i32..(hi.y - 1e-3).ceil() as i32 {
            for x in lo.x.floor() as i32..(hi.x - 1e-3).ceil() as i32 {
                if !(0..c.w).contains(&x) || !(0..c.h).contains(&y) {
                    continue;
                }
                let t = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let (p, at) = spot(f, t);
                let a = At { reg: f.reg, p, n: f.n, u: at.x, v: at.y, hi: (p.y - e.belly) / (e.back - e.belly).max(0.1), z: p.z / e.long, f: e.droop * (p - e.head) * Vec3::new(1.0, 1.0, -1.0) / e.skull, leg: p.y / e.leg.max(0.1), seed: look.seed };
                let c4 = texel(&a, f, q, coat, own, look, &e, (x, y), (hi - lo).y);
                let i = (y * c.w + x) as usize;
                px[i * 4..i * 4 + 4].copy_from_slice(&c4);
                taken[i] = true;
            }
        }
    }
    // bleed over the edges, so that nothing shows a seam from afar
    for _ in 0..2 {
        let was = taken.clone();
        for y in 0..c.h {
            for x in 0..c.w {
                let i = (y * c.w + x) as usize;
                if was[i] {
                    continue;
                }
                for (dx, dy) in [(-1, 0), (0, -1), (1, 0), (0, 1)] {
                    let (a, b) = (x + dx, y + dy);
                    if (0..c.w).contains(&a) && (0..c.h).contains(&b) && was[(b * c.w + a) as usize] {
                        let j = (b * c.w + a) as usize;
                        let v: [u8; 4] = [px[j * 4], px[j * 4 + 1], px[j * 4 + 2], px[j * 4 + 3]];
                        px[i * 4..i * 4 + 4].copy_from_slice(&v);
                        taken[i] = true;
                        break;
                    }
                }
            }
        }
    }
    Skin { w: c.w, h: c.h, px }
}

/// Where on the body a point of the sheet is. (Faces are rectangles there, or the slices of a lid.)
fn spot(f: &Face, t: Vec2) -> (Vec3, Vec2) {
    let v = &f.v;
    let (o, a, b) = (v[0].uv, v[1].uv - v[0].uv, v[3].uv - v[0].uv);
    let det = a.x * b.y - a.y * b.x;
    if det.abs() < 1e-6 {
        return (v[0].p, f.at[0]);
    }
    let d = t - o;
    let (s, r) = (((d.x * b.y - d.y * b.x) / det).clamp(0.0, 1.0), ((a.x * d.y - a.y * d.x) / det).clamp(0.0, 1.0));
    let mix = |k: [f32; 4]| k[0] * v[0].p + k[1] * v[1].p + k[2] * v[2].p + k[3] * v[3].p;
    let w = [(1.0 - s) * (1.0 - r), s * (1.0 - r), s * r, (1.0 - s) * r];
    (mix(w), f.at[0] * w[0] + f.at[1] * w[1] + f.at[2] * w[2] + f.at[3] * w[3])
}

/// What is missing at the edge of a feather or a lock.
fn frayed(a: &At, f: &Face, xy: (i32, i32), rows: f32) -> bool {
    if f.fray < 0.01 {
        return false;
    }
    let left = (1.0 - a.v) * rows;
    match a.reg {
        Reg::Wing | Reg::Under | Reg::Fan | Reg::Fold => {
            // one quill beside another
            let k = xy.0.rem_euclid(4);
            left < f.fray * match k { 0 => 1.1, 1 => 0.2, 2 => 0.0, _ => 0.6 }
        }
        Reg::Fin => left < f.fray * if xy.0 % 2 == 0 { 1.2 } else { 0.0 },
        Reg::Silk => left < f.fray * 2.0 * (a.u * std::f32::consts::PI * 1.5).sin().abs(),
        _ => {
            let r = hash(xy.0, 3, 0, a.seed) * 0.6 + hash(xy.0 / 3, 5, 0, a.seed) * 0.6;
            left < f.fray * 2.0 * r
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn texel(a: &At, f: &Face, q: &Pelt, coat: &Coat, own: Rgb, l: &Look, e: &Easel, xy: (i32, i32), rows: f32) -> [u8; 4] {
    if frayed(a, f, xy, rows) {
        return [0; 4];
    }
    let s = l.seed;
    let winter = q.winter.filter(|_| l.winter && l.age > 0);
    let (back, side, belly) = match winter { Some((b, w)) => (hx(b), hx(b).lerp(hx(w), 0.4), hx(w)), None => (hx(q.back), hx(q.side), hx(q.belly)) };
    let mine = |c: Rgb| c.lerp(own, q.vary).lerp(hx(0xC8B4A4), 0.04);
    // hairs lie along the body, and in tufts
    let hair = |k: f32| 1.0 + ((hash(xy.0, xy.1 / 3, 1, s) - 0.5) * 0.75 + (hash(xy.0 / 2, xy.1 / 4, 2, s) - 0.5) * 0.55 + (lumps(a.p * 0.22, s ^ 9) - 0.5) * 0.55) * k;
    let fur = |c: Rgb| c.scale(hair(q.grain));
    let solid = |c: Rgb, k: f32| c.scale(1.0 + (hash(xy.0, xy.1, 4, s) - 0.5) * k).a(255);
    let gloss = if q.wet { WET } else { 255 };
    let ground = || {
        let k = smooth(q.low - q.soft, q.low + q.soft, a.hi + (lumps(a.p * 0.35, s) - 0.5) * q.soft * 0.8);
        let up = smooth(0.70, 1.0, a.hi + a.n.y * 0.12);
        belly.lerp(mine(side).lerp(mine(back), up), k)
    };
    let pat = if l.age == 0 && q.young != Pat::Plain { q.young } else { q.pat };
    let laid = |c: Rgb| if a.reg == Reg::Fin { c } else { over(a, c, pat, coat, s, belly) };
    let c = match a.reg {
        Reg::Scale if e.four => laid(belly.lerp(mine(side).lerp(mine(back), smooth(0.2, 0.9, a.n.y)), smooth(-0.8, -0.1, a.n.y))),
        Reg::Coat | Reg::Down | Reg::Scale | Reg::Shell | Reg::Plate => {
            let mut c = laid(ground());
            let (line, w) = q.line;
            if w > 0.0 && a.n.y > 0.3 && a.p.x.abs() < w * 0.5 {
                c = c.lerp(hx(line), 0.85);
            }
            let (rc, rr) = q.rump;
            if rr > 0.0 {
                let d = (a.p - e.tail).length() + (hash(xy.0, xy.1, 6, s) - 0.5) * 1.4;
                if d < rr {
                    c = hx(rc);
                }
            }
            c
        }
        Reg::Neck => laid({
            // the throat is paler than the nape
            let k = smooth(-0.3, 0.5, a.n.y + (hash(xy.0 / 2, xy.1 / 2, 7, s) - 0.5) * 0.3);
            let k = smooth(0.05, 0.55, k + if q.low > 0.3 { 0.0 } else { 0.25 });
            // (and where it runs into the shoulders it is shoulder)
            belly.lerp(mine(side).lerp(mine(back), smooth(0.4, 0.9, a.n.y)), k.max(smooth(0.24, 0.10, a.v)))
        }),
        Reg::Head => {
            let base = match winter { Some((b, _)) => hx(b), None => mine(hx(q.face)) };
            let mut c = base;
            if a.f.y < -0.35 {
                c = c.lerp(belly, 0.65);
            }
            let m = smooth(1.15, 1.75, a.f.z + (hash(xy.0, xy.1, 8, s) - 0.5) * 0.2);
            c = c.lerp(hx(q.muzzle), m);
            if q.ring != 0 {
                let d = Vec2::new(a.f.z - 0.72, a.f.y - 0.14).length();
                if d < 0.42 && a.f.x.abs() > 0.4 {
                    c = hx(q.ring);
                }
            }
            c
        }
        Reg::Leg => {
            let t = smooth(q.sock + 0.18, q.sock - 0.10, a.leg + (hash(xy.0 / 2, xy.1 / 2, 9, s) - 0.5) * 0.12);
            let inner = a.n.x * a.p.x < -0.2;
            let c = if inner { mine(side).lerp(belly, 0.6) } else { mine(side).lerp(mine(back), smooth(1.2, 2.0, a.leg) * 0.5) };
            let c = if a.leg > q.sock - 0.05 { laid(c) } else { c };
            c.lerp(match winter { Some((b, _)) => hx(b), None => hx(q.leg) }, t)
        }
        Reg::Tail => {
            let c = match winter { Some((b, _)) => hx(b), None => mine(hx(q.tail)) };
            let c = if q.tail == q.side { laid(c) } else { c };
            if a.v > q.tip_at + (hash(xy.0, xy.1, 10, s) - 0.5) * 0.08 { hx(q.tip) } else { c }
        }
        Reg::Tuft => hx(q.tip),
        Reg::Mane => hx(q.mane).lerp(own, q.vary * 0.6).scale(1.0 + (hash(xy.0, xy.1 / 6, 11, s) - 0.5) * 0.34).scale(1.08 - 0.22 * a.v),
        Reg::Ear => {
            let inner = a.n.z < -0.2 && a.f.x.abs() < 9.0;
            let c = if inner && a.v > 0.18 && a.v < 0.86 { hx(q.ear) } else { mine(hx(q.face)) };
            if q.ear_tip != 0 && a.v > 0.70 { hx(q.ear_tip) } else { c }
        }
        Reg::Skin => {
            // wrinkles across, and a crack here and there
            let w = lumps(Vec3::new(a.p.x * 0.5, a.v * 60.0, a.u * 14.0), s);
            hx(q.skin).scale(0.90 + 0.22 * w - if hash(xy.0 / 3, xy.1, 12, s) > 0.86 { 0.12 } else { 0.0 })
        }
        Reg::Nose if q.maw => {
            // no nose, no lips: teeth in rings, all the way down
            let d = Vec2::new(a.u - 0.5, a.v - 0.5) * 2.0;
            let (r, t) = (d.length(), d.x.atan2(d.y) / std::f32::consts::TAU);
            let row = (r * 3.2) as i32;
            let tooth = r > 0.30 && (t * (7.0 + 5.0 * row as f32) + row as f32 * 0.5).rem_euclid(1.0) < 0.42 && (r * 3.2).fract() > 0.30;
            return if tooth { hx(0xE8DCC0).a(WET) } else { hx(0x7A1A22).lerp(hx(0x140406), 1.0 - r.min(1.0)).a(WET) };
        }
        Reg::Nose => {
            let (x, y) = ((a.u - 0.5).abs(), a.v);
            let c = hx(q.nose);
            if (0.14..0.34).contains(&x) && (0.30..0.62).contains(&y) { return c.scale(0.35).a(WET) }
            return c.scale(1.12 - 0.35 * y).a(WET);
        }
        Reg::Mouth => return hx(if (a.v * 6.0) as i32 % 2 == 0 { 0x6A2026 } else { 0x4A141A }).a(WET),
        Reg::Eye => return eye(a, f, q),
        Reg::Horn => {
            // rings of growth at the root, worn smooth at the tip
            let r = ((a.v * rows * 0.9).floor() as i32 % 3 == 0) as i32 as f32 * 0.16 * (1.0 - a.v);
            hx(q.horn).scale(0.86 + 0.26 * a.v - r + (hash(xy.0, xy.1 / 2, 13, s) - 0.5) * 0.12)
        }
        Reg::Hoof => hx(q.hoof).scale(0.92 + 0.30 * a.v + (hash(xy.0, 1, 14, s) - 0.5) * 0.12),
        Reg::Paw => {
            let c = match winter { Some((b, _)) => hx(b), None => hx(q.leg) };
            // toes
            let toe = a.n.z < -0.5 && ((a.u * 4.0).fract() < 0.18 || a.v > 0.86);
            if toe { return c.scale(0.45).a(255) }
            c.scale(0.96)
        }
        Reg::Claw => return hx(q.horn).lerp(hx(0x2A221C), 0.55).scale(1.1 - 0.3 * a.v).a(WET),
        Reg::Tooth => return hx(0xEDE4CC).scale(1.0 - 0.22 * (1.0 - a.v) + (hash(xy.0, xy.1, 15, s) - 0.5) * 0.08).a(WET),
        Reg::Wing | Reg::Fold => {
            // coverts in rows at the front, flight feathers behind
            let c = mine(hx(q.back));
            let quill = xy.0.rem_euclid(4);
            if a.v < 0.42 {
                let r = (xy.1 / 3) % 2;
                c.scale(if (xy.0 + r * 2).rem_euclid(4) == 0 || xy.1 % 3 == 2 { 0.84 } else { 1.04 })
            } else {
                c.lerp(hx(q.tip), 0.75).scale(if quill == 0 { 0.78 } else { 1.0 })
            }
        }
        Reg::Under => {
            let c = hx(q.belly).lerp(hx(q.tip), smooth(0.45, 0.8, a.v) * 0.8);
            c.scale(if xy.0.rem_euclid(4) == 0 && a.v > 0.35 { 0.84 } else { 1.0 })
        }
        Reg::Fan => {
            let c = if a.v > q.tip_at { hx(q.tip) } else { mine(hx(q.tail)) };
            c.scale(if xy.0.rem_euclid(4) == 0 { 0.82 } else { 1.0 })
        }
        Reg::Beak => return hx(q.horn).scale(1.10 - 0.30 * a.v).a(WET),
        Reg::Shank => return hx(q.leg).scale(if xy.1 % 2 == 0 { 1.0 } else { 0.86 }).a(255),
        Reg::Comb => return hx(q.skin).scale(0.92 + 0.2 * hash(xy.0, xy.1, 16, s)).a(255),
        Reg::Fin => {
            let c = hx(q.tip);
            return (q.mark)(a, l, c.scale(if xy.0 % 2 == 0 { 1.03 } else { 0.88 })).a(THIN);
        }
        Reg::Limb => laid(mine(hx(q.leg))).scale(0.94 + 0.12 * hash(xy.0, xy.1, 17, s)),
        Reg::Silk => {
            let c = hx(q.skin);
            let vein = (a.u * 5.0).fract() < 0.14;
            return (q.mark)(a, l, c.scale(if vein { 0.62 } else { 0.95 + 0.1 * hash(xy.0, xy.1, 18, s) })).a(THIN);
        }
    };
    let c = (q.mark)(a, l, c);
    if l.eaten > 0 && e.four {
        if let Some(v) = opened(a, l, e, xy) {
            return v;
        }
    }
    match a.reg {
        Reg::Coat | Reg::Neck | Reg::Head | Reg::Leg | Reg::Tail | Reg::Tuft | Reg::Ear | Reg::Paw => {
            // the old go grey about the mouth
            let c = if l.age == 2 && a.reg == Reg::Head && a.f.z > 0.7 { c.lerp(hx(0xC8C0B4), 0.45) } else { c };
            let v = fur(c);
            if q.wet { v.a(WET) } else { v.a(255) }
        }
        Reg::Down | Reg::Wing | Reg::Under | Reg::Fold | Reg::Fan => c.scale(1.0 + (hash(xy.0, xy.1, 19, s) - 0.5) * q.grain * 0.7).a(255),
        Reg::Mane if q.his && (!l.male || l.age == 0) => [0; 4],
        Reg::Mane => c.a(255),
        _ => { let v = solid(c, q.grain * 0.6); [v[0], v[1], v[2], gloss] }
    }
}

fn over(a: &At, c: Rgb, pat: Pat, coat: &Coat, s: u32, belly: Rgb) -> Rgb {
    match pat {
        Pat::Plain => c,
        Pat::Spots(k, size, share) => {
            let (d, _, id) = cells(a.p / size, s);
            if id < share && d < 0.30 + 0.14 * id { hx(k) } else { c }
        }
        Pat::Rings(rim, mid, size) => {
            // closed on the flank, broken into plain spots toward the legs and the head
            let far = a.reg != Reg::Coat;
            let k = if far { size * 0.62 } else { size };
            let (d, _, id) = cells(a.p / k, s);
            let r = 0.40 + 0.10 * id;
            let gap = lumps(a.p / k * 2.6, s ^ 77);
            if far { if d < 0.32 { hx(rim) } else { c } } else if d < r - 0.17 { c.lerp(hx(mid), 0.7) } else if d < r && gap > 0.26 { hx(rim) } else { c }
        }
        Pat::Bars(k, gap, share, wander) => {
            let wob = (lumps(a.p * 0.10, s) - 0.5) * wander + (lumps(a.p * 0.32, s ^ 5) - 0.5) * wander * 0.4;
            // round the trunk they stand up, round a leg or a tail they lie down
            let t = match a.reg { Reg::Leg => a.p.y, Reg::Tail => a.v * 24.0, Reg::Head => a.f.z * 5.0 - a.f.y.abs() * 3.0, _ => a.p.z + a.hi * gap * 0.35 } / gap + wob;
            let k2 = t.rem_euclid(1.0);
            // thinner toward the belly, and gone under it
            let w = share * if a.reg == Reg::Leg { 0.9 } else { smooth(-0.05, 0.45, a.hi) * 0.35 + 0.65 } * if a.reg == Reg::Coat && a.n.y < -0.6 { 0.35 } else { 1.0 };
            if k2 < w { hx(k) } else { c }
        }
        Pat::Net(k, size) => {
            let j = Vec3::new(lumps(a.p * 0.20, s), lumps(a.p * 0.20, s ^ 1), lumps(a.p * 0.20, s ^ 2)) * 0.5;
            let (d, b, id) = cells(a.p / size + j, s);
            if b - d < 0.13 { hx(k) } else { c.scale(0.88 + 0.24 * id) }
        }
        Pat::Patch(k) => {
            let w = coat.white;
            let n = lumps(a.p * 0.11, s) * 0.7 + lumps(a.p * 0.26, s ^ 3) * 0.3;
            if w > 0.10 && n < 0.24 + w * 0.62 { hx(k) } else { c }
        }
        Pat::Scale(size) => {
            let (d, b, id) = cells(a.p / size, s);
            let c = c.scale(0.90 + 0.20 * id);
            if b - d < 0.16 { c.scale(0.62) } else if d < 0.2 { c.lerp(belly, 0.18) } else { c }
        }
        Pat::Fleck(k, share) => if hash((a.p.x * 2.0) as i32, (a.p.y * 2.0) as i32, (a.p.z * 1.2) as i32, s) < share { hx(k) } else { c },
        Pat::Row(k, size) => {
            let z = a.p.z / size + if ((a.p.x + a.p.y) / size).floor() as i32 % 2 == 0 { 0.5 } else { 0.0 };
            let r = ((a.p.x + a.p.y) / size).rem_euclid(1.0) - 0.5;
            let t = z.rem_euclid(1.0) - r * r * 1.4;
            if t > 0.70 { c.lerp(hx(k), 0.8) } else { c }
        }
    }
}

fn eye(a: &At, f: &Face, q: &Pelt) -> [u8; 4] {
    // only the side that looks out has an eye on it
    let (x, y) = (a.u, a.v);
    let out = f.n.x.abs() > 0.5 || f.n.z < -0.5;
    if !out {
        return hx(0x14100E).a(255);
    }
    let c = hx(q.eye);
    if y < 0.30 && (0.10..0.45).contains(&x) {
        return hx(0xF4F0EA).a(EYE);
    }
    let d = Vec2::new(x - 0.5, y - 0.5);
    let pupil = match q.slit { Slit::Round => d.length() < 0.26, Slit::Flat => d.y.abs() < 0.16 && d.x.abs() < 0.40, Slit::Tall => d.x.abs() < 0.13 && d.y.abs() < 0.46 };
    if pupil { hx(0x0C0A0A).a(EYE) } else { c.scale(1.15 - 0.4 * y).a(EYE) }
}

/// Dead, and being eaten: from the belly up, and from the hams.
fn opened(a: &At, l: &Look, e: &Easel, xy: (i32, i32)) -> Option<[u8; 4]> {
    let s = l.seed;
    let k = l.eaten as f32;
    let n = lumps(a.p * 0.30, s ^ 21) * 0.7 + hash(xy.0, xy.1, 22, s) * 0.3;
    let meat = |v: f32| hx(0x8E1C22).lerp(hx(0x4E0C12), v).a(WET);
    let bone = |v: f32| hx(0xE2D6BC).lerp(hx(0xA8906E), v);
    match a.reg {
        Reg::Coat => {
            // how far the hole has spread from the flank
            let d = Vec2::new((a.z - 0.12) * 2.0, (a.hi - 0.30) * 1.1).length() + n * 0.35;
            let open = [0.0, 0.42, 0.78, 1.15, 2.4][l.eaten.min(4) as usize];
            if d > open {
                return (d < open + 0.10).then(|| meat(n));
            }
            // a rib every so often, and a spine
            let r = (a.p.z / (e.long * 0.062)).rem_euclid(1.0);
            let spine = a.hi > 0.86;
            let rib = r < 0.42 && a.z < 0.18;
            if l.eaten >= 2 && (rib || spine) {
                let b = bone(n);
                return Some(if l.eaten < 4 && n > 0.62 { b.lerp(hx(0x7A1A1E), 0.6).a(255) } else { b.a(255) });
            }
            if l.eaten >= 3 {
                return Some(if a.z > 0.30 && l.eaten == 3 { meat(n) } else { [0; 4] });
            }
            // what is inside
            Some(if a.hi < 0.45 && a.z > -0.05 { hx(0xB88078).lerp(hx(0x8A3A3E), ((a.p.z * 1.1 + a.p.y * 1.7).sin() * 0.5 + 0.5) * 0.9).a(WET) } else { meat(n) })
        }
        Reg::Leg if a.leg > 0.35 => {
            if l.eaten == 4 {
                let core = a.u.fract();
                return Some(if (0.10..0.34).contains(&core) || (0.60..0.84).contains(&core) { bone(n).a(255) } else { [0; 4] });
            }
            (n < 0.18 * k - 0.05).then(|| if n < 0.12 { bone(n * 4.0).a(255) } else { meat(n) })
        }
        Reg::Neck | Reg::Head | Reg::Mane if l.eaten >= 3 => {
            if l.eaten == 4 { return if a.reg == Reg::Mane { Some([0; 4]) } else { Some(bone(n * 0.8).a(255)) } }
            (n < 0.42).then(|| if n < 0.22 { bone(n * 3.0).a(255) } else { meat(n) })
        }
        Reg::Leg | Reg::Paw | Reg::Hoof | Reg::Horn | Reg::Tooth | Reg::Claw => None,
        Reg::Eye => (l.eaten >= 2).then(|| hx(0x1A0608).a(255)),
        Reg::Tail | Reg::Tuft | Reg::Ear if l.eaten == 4 => Some([0; 4]),
        _ => (n < 0.12 * k).then(|| meat(n)),
    }
}
