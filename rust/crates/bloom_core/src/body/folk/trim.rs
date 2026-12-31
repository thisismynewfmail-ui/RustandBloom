//! What a people's own makers put on what they make: the pieces that tell a blouse of one from a blouse of another.
//!
//! The garment itself is cut by `wear`; this is the thread, the iron, the bone and the glass on it, blocks of their own standing off the cloth, on whatever body is under it. Under all of
//! them lies the same uneasy thing, each people's in its own way: iron nails sewn in against whatever walks at night, a spine of plates down a back, ribs of bone or of steel worn outside, a
//! hose that goes in and does not come out again.

use super::cut::*;
use super::dye::*;
use super::maker::*;
use super::measure::lerp;
use super::rings::*;
use super::sheet::*;
use super::strand::{keep, Hang};
use super::tailor::*;
use crate::body::wardrobe::{Garment, Slot};
use glam::Vec3;
use std::f32::consts::TAU;

const BOTH: [f32; 2] = [1.0, -1.0];
pub const RUST: Tint = tint(142.0, 82.0, 50.0);
const BONES: Tint = tint(222.0, 212.0, 188.0);
pub const CYAN: Tint = tint(70.0, 232.0, 240.0);
pub const PINK: Tint = tint(255.0, 92.0, 180.0);
const SEA: Tint = tint(64.0, 160.0, 170.0);
pub const WINE: Tint = tint(150.0, 40.0, 56.0);
pub const LEAF: Tint = tint(96.0, 140.0, 64.0);
const WOOD: Tint = tint(128.0, 88.0, 52.0);
const DEEP: Tint = tint(120.0, 240.0, 210.0);
const SHELL: Tint = tint(32.0, 92.0, 88.0);
pub const GEMS: [Tint; 5] = [tint(170.0, 40.0, 60.0), tint(64.0, 120.0, 190.0), tint(80.0, 160.0, 110.0), tint(214.0, 160.0, 60.0), tint(140.0, 80.0, 170.0)];

const CROSS: &[&[u8; 6]] = &[b"X...X.", b".X.X..", b"..X...", b".X.X..", b"X...X."];
const KEY: &[&[u8; 6]] = &[b"XXXXX.", b"X...X.", b"X.X.X.", b"X.XXX.", b"X....."];
const RUNES: &[&[u8; 6]] = &[b"X..X.X", b"XX.X.X", b"X.XX..", b"X..X.X"];
const LEAVES: &[&[u8; 6]] = &[b"..X...", b".XXX..", b"XX.XX.", b"..X..."];
const KNOT: &[&[u8; 6]] = &[b".XX...", b"X..X.X", b".XX.X.", b"X.XX.X"];

/// A band of a motif between two lines, `y` down it and `h` high.
fn woven(m: &[&[u8; 6]], a: Tint, b: Tint, x: i32, y: i32, h: i32) -> Option<Tint> {
    if y == 0 || y == h - 1 { return Some(b); }
    let r = m.get((y - ((h - m.len() as i32) >> 1)) as usize)?;
    (r[x.rem_euclid(6) as usize] == b'X').then_some(a)
}
fn pale(cp: &Cloth) -> Tint {
    if lum(cp.base) > 0.6 { ramp(cp.base, -0.25) } else { ramp(cp.base, 0.45) }
}
/// The colour of the thread somebody had in the house.
fn thread(cp: &Cloth, seed: i32) -> Tint {
    if lum(cp.base) > 0.55 { [tint(164.0, 44.0, 48.0), tint(52.0, 74.0, 132.0), tint(70.0, 104.0, 60.0)][seed as usize % 3] } else { IVORY }
}
fn lit(seed: i32) -> Tint {
    if seed % 2 == 1 { CYAN } else { PINK }
}
fn sw(k: &mut Maker, c: Tint, g: f32) -> Faces {
    swatch(k, c, g)
}
fn lie(g: f32) -> Lie {
    Lie { g, ..LIE }
}
fn tilted(g: f32, tilt: f32) -> Lie {
    Lie { g, tilt, ..LIE }
}
fn behind(g: f32) -> Lie {
    Lie { g, back: true, ..LIE }
}
/// A place on the way round the trunk at a row, `a` from straight before them; and how a piece is turned that lies there.
fn round(k: &Maker, r: f32, a: f32, g: f32) -> (Vec3, f32, crate::body::mesh::W) {
    let q = k.r.trunk.at(r.clamp(0.0, 12.0));
    (Vec3::new(a.sin() * (q.w * 0.5 + g), q.y, (q.f + q.b) * 0.5 - a.cos() * ((q.b - q.f) * 0.5 + g)), -a, q.on)
}
/// One of many all the way round.
struct One { size: [f32; 3], f: Faces, dy: f32, rx: f32, rz: f32, taper: [f32; 2] }
fn one(size: [f32; 3], f: Faces) -> One {
    One { size, f, dy: 0.0, rx: 0.0, rz: 0.0, taper: [1.0; 2] }
}
fn ring(k: &mut Maker, r: f32, n: usize, g: f32, skip: f32, mut f: impl FnMut(&mut Maker, usize) -> One) {
    for i in 0..n {
        let a = (i as f32 + 0.5) / n as f32 * TAU - TAU * 0.5;
        if a.abs() < skip { continue; }
        let (p, ry, w) = round(k, r, a, g);
        let e = f(k, i);
        k.piece(J::Hips, p + Vec3::Y * e.dy, Vec3::from(e.size), &e.f, Set { rot: [e.rx, ry, e.rz], w: Some(w), taper: e.taper, ..Set::default() });
    }
}
fn cuffs(k: &mut Maker, w: &Work, h: f32, g: f32, c: Tint, o: Band) {
    if w.arm < 1.0 || w.slot == Slot::OuterBottom { return; }
    let e = w.arm + if w.arm > 8.0 && w.slot == Slot::OuterTop { 0.4 } else { 0.1 };
    for i in 0..2 { hoop(k, On::Arm(i), (e - h).max(0.2), e, &|_| w.g + g, c, o); }
}
fn hemline(k: &mut Maker, w: &Work, h: f32, g: f32, c: Tint, o: Band) {
    if !w.gown && w.slot == Slot::OuterTop && w.len < 11.9 { hoop(k, On::Trunk, w.len - h, w.len, &|_| w.g + g + 0.04, c, o); }
}
/// A stripe down the outside of a limb, in two: it bends where the limb does.
fn seam(k: &mut Maker, p: On, r0: f32, r1: f32, w: f32, t: f32, f: &Faces, g: f32) {
    for (a, b) in [(r0, r1.min(5.9)), (r0.max(6.1), r1)] {
        if b > a + 0.2 { let q = &rings_of(k, p).0; let h = (q.at(a).y - q.at(b).y).abs(); on_limb(k, p, (a + b) * 0.5, w, h, t, f, Stuck { g, ..STUCK }); }
    }
}
/// A gauge that says something, and nobody knows what.
fn dial(k: &mut Maker, x: f32, r: f32, g: f32, s: f32, seed: i32) {
    let f = sw(k, BRASS, 0.6);
    on(k, x, r, 1.5 * s, 1.5 * s, 0.4, &f, lie(g));
    on(k, x, r, 1.45 * s, 1.45 * s, 0.38, &f, tilted(g, 45.0));
    let f = tile(k, 1.0, 1.0, 0.5, IVORY, 0.1, Some(&|t| (t.side == Side::Front && (t.fx == 0 || t.fy == 0) && (t.fx + t.fy) % 2 == 1).then_some(Some(tint(70.0, 60.0, 56.0)))));
    on(k, x, r, 1.05 * s, 1.05 * s, 0.2, &f, lie(g + 0.36));
    let f = sw(k, tint(176.0, 40.0, 36.0), 0.3);
    on(k, x + 0.14 * s, r - 0.12, 0.16 * s, 0.75 * s, 0.14, &f, tilted(g + 0.5, 38.0 + (seed % 5) as f32 * 20.0));
}
/// Vertebrae down the back: plates that narrow to the waist; and what glows between them, if anything does.
fn spine(k: &mut Maker, g: f32, c: Tint, lit: Option<Tint>, r0: f32, r1: f32) {
    let (f, e) = (tile(k, 1.4, 0.7, 0.6, c, 0.16, None), plain(k, 1.0, 0.4, 0.5, ramp(c, -0.24)));
    for i in 0..8 {
        let t = i as f32 / 7.0;
        let (r, s) = (lerp(r0, r1, t), 1.0 - (t - 0.3).abs() * 0.5);
        on(k, 0.0, r, 1.5 * s, 0.66, 0.62, &f, Lie { taper: [0.78, 1.0], ..behind(g) });
        for q in BOTH { on(k, q * 1.05 * s, r + 0.12, s, 0.36, 0.36, &e, Lie { tilt: q * 22.0, ..behind(g) }); }
        if let Some(l) = lit { let f = sw(k, l, 0.95); on(k, 0.0, r + 0.42, 0.42, 0.22, 0.3, &f, behind(g + 0.1)); }
    }
}

/// What is woven or sewn into the lower edge of whatever hangs: the colour of that texel, or nothing where there is a hole.
pub fn hem(x: Hem, t: &Tx, k: Tint, h: i32, cp: &Cloth, seed: i32) -> Option<Tint> {
    let (sx, sy, r) = (t.sx, t.sy, h - 1 - t.sy);
    let band = |m: &[&[u8; 6]], a: Tint, b: Tint, high: i32| if r < high { woven(m, a, b, sx, r, high).unwrap_or(k) } else { k };
    Some(match x {
        Hem::Stitch => { let c = thread(cp, seed); band(CROSS, c, c, 9) }
        Hem::Patchwork => {
            let (x, off) = (sx >> 3, if (sx >> 3) % 2 == 1 { 3 } else { 0 });
            let n = noise(x, (sy + off) >> 3, cp.seed);
            if sx % 8 == 0 || (sy + off) % 8 == 0 { ramp(k, if (sx + sy) % 2 == 1 { 0.5 } else { -0.3 }) } else if n < 0.3 { mix(k, thread(cp, seed), 0.55) } else if n < 0.52 { mix(k, tint(196.0, 160.0, 96.0), 0.5) } else if n > 0.86 { mix(k, tint(70.0, 92.0, 126.0), 0.6) } else { k }
        }
        Hem::Plated => if r < 3 { if r == 1 && sx % 4 == 1 { BRASS } else { ramp(HIDE, if r == 2 { 0.1 } else { -0.1 }) } } else if sx % 12 == 0 { ramp(k, -0.36) } else if sx % 12 == 1 && sy % 6 == 2 { BRASS } else { k },
        Hem::Coins => if r < 2 { BRASS } else if r == 3 && sx % 4 < 2 { ramp(BRASS, 0.3) } else if r == 4 && sx % 4 < 2 { BRASS } else if r == 7 { SEA } else { k },
        Hem::Fur => if r < 5 { ramp(FUR, (noise(sx, sy, cp.seed) - 0.5) * 0.5) } else { k },
        Hem::Rune => band(RUNES, RUNE, tint(52.0, 72.0, 110.0), 8),
        Hem::Leaf => { let n = (sx + if r < 4 { 2 } else { 0 }) % 4; if r < 3 { if n < r + 1 { ramp(LEAF, noise(sx >> 2, 1, cp.seed) * 0.4 - 0.1) } else { return None } } else if r == 6 { ramp(LEAF, 0.2) } else { k } }
        Hem::Key => band(KEY, BRASS, BRASS, 9),
        Hem::Tiers => { let t = (h as f32 / 4.0).round().max(4.0) as i32; let y = sy % t; if y == t - 1 { ramp(k, -0.34) } else if y == 0 && sy > 2 { ramp(k, 0.3) } else if sx % 3 == 0 && y > 0 { ramp(k, -0.1) } else { k } }
        Hem::Sport => { let w = tint(240.0, 240.0, 244.0); if !t.side.flat() { if t.fx == 2 || t.fx == 4 { w } else { k } } else if r == 2 { w } else { k } }
        Hem::Rags => if (h - sy) as f32 >= 2.0 + noise(sx >> 1, 3, cp.seed) * 7.0 { if noise(sx >> 1, sy >> 1, cp.seed) < 0.07 { ramp(RUST, -0.1) } else { k } } else { return None },
        Hem::Knot => band(KNOT, tint(196.0, 150.0, 80.0), tint(90.0, 70.0, 50.0), 8),
        Hem::Circuit => { let (l, n) = (lit(cp.seed), noise(sx >> 2, 5, cp.seed)); let up = 4 + (n * 9.0) as i32; if r == 2 { l } else if r < 2 { INK } else if r < up && sx % 8 == 3 || r == up && (3..6).contains(&(sx % 8)) { l } else { k } }
        Hem::Glow => if r < 2 { BRASS } else if noise(sx >> 1, sy >> 1, cp.seed) < 0.05 + 0.14 * sy as f32 / h as f32 { mix(k, DEEP, 0.85) } else { k },
    })
}

/// Put on it what is on it.
pub fn sew(k: &mut Maker, c: Custom, g: &Garment, w: &Work) {
    for t in trims(c, g.def(), g.seed) { put(k, t, c, w); }
}
fn put(k: &mut Maker, t: Trim, c: Custom, w: &Work) {
    let (cp, g, seed) = (w.cp.clone(), w.g, (w.seed % 9973) as i32);
    let (top, low) = (w.slot == Slot::OuterTop, w.slot == Slot::OuterBottom);
    let m = k.m().clone();
    let set = Set::default();
    let metal = shop(c).metal.map_or(BRASS, hex);
    let fur = shop(c).fur.map_or(FUR, hex);
    match t {
        // ---- the fields and the woods: coloured thread, wool, and iron nails for what comes at night
        Trim::Stitch => {
            let a = thread(&cp, seed);
            let b = ramp(cp.base, if lum(cp.base) > 0.55 { 0.2 } else { -0.12 });
            let f = |t: &Tx| woven(CROSS, a, a, t.fx, t.fy, t.fh).map(Some);
            let o = Band { f: Some(&f), key: ["st0", "st1", "st2"][seed as usize % 3], ..BAND };
            cuffs(k, w, 1.5, 0.12, b, o);
            hemline(k, w, 1.6, 0.04, b, o);
            if top { let f = tile(k, 2.8, 4.4, 0.5, b, 0.04, Some(&|t| (t.side == Side::Front && (t.fx == 0 || t.fx == t.fw - 1 || CROSS[t.fy as usize % 5][t.fx as usize % 6] == b'X')).then_some(Some(a)))); on(k, 0.0, 3.7, 2.8, 4.4, 0.2, &f, lie(g + 0.02)); }
        }
        Trim::Nails => {
            let z = -(m.chest_d * 0.5 + g + 0.42 + m.bust * 0.5);
            let b = k.strand(J::Chest, Vec3::new(0.0, m.chest_h - 1.7, z), &[Vec3::new(0.0, -1.0, 0.0)], Hang { stiff: 0.06, drag: 0.07, weight: 1.2, keep: keep::CHEST, ..Hang::default() });
            let f = sw(k, HIDE, 0.1);
            for q in BOTH { on(k, q * 0.85, 1.1, 0.24, 2.4, 0.18, &f, tilted(g + 0.16, q * -40.0)); }
            let f = sw(k, tint(92.0, 94.0, 100.0), 0.4);
            for x in [-0.55f32, 0.0, 0.55] {
                let d = if x == 0.0 { 0.2 } else { 0.0 };
                k.piece(b[0], Vec3::new(x, -0.75 - d, 0.0), Vec3::new(0.26, 1.4, 0.26), &f, Set { taper: [0.4; 2], ..set });
                k.piece(b[0], Vec3::new(x, -0.05 - d, 0.0), Vec3::new(0.5, 0.2, 0.4), &f, set);
            }
        }
        Trim::Shawl => {
            let (c, g) = (ramp(cp.second, 0.06), g + 0.42);
            let o = Band { lively: 0.14, ..BAND };
            hoop(k, On::Trunk, 0.0, 3.1, &|r| g + r * 0.12, c, o);
            for i in 0..2 { hoop(k, On::Arm(i), 0.0, 2.7, &|_| g + 0.04, c, o); }
            let f = tile(k, 5.4, 3.4, 0.5, c, 0.14, None);
            on(k, 0.0, 4.2, 5.4, 3.4, 0.4, &f, Lie { taper: [0.25, 1.0], ..behind(g + 0.1) });
            let (e, h) = (sw(k, ramp(c, 0.4), 0.05), sw(k, thread(&cp, seed), 0.05));
            ring(k, 3.5, 14, g + 0.42, 0.0, |_, i| one([0.32, 0.9 + (i % 2) as f32 * 0.25, 0.22], if i % 3 != 0 { e } else { h }));
            tie(k, 0.2, 2.9, ramp(c, 0.12), Bow { g: g + 0.35, len: 2.6, k: 0.9, loops: false, ..BOW });
        }
        // ---- the ranks: plate, brass, steam
        Trim::Plates => {
            let g = g + 0.12;
            hoop(k, On::Trunk, 4.0, 8.3, &|_| g, tint(58.0, 44.0, 38.0), BAND);
            let (f, r) = (tile(k, 0.5, 4.0, 0.5, STEEL, 0.12, None), sw(k, metal, 0.6));
            for q in [-0.4f32, -0.2, 0.0, 0.2, 0.4] {
                on(k, q * m.waist_w * 1.02, 6.1, 0.46, 3.9, 0.26, &f, tilted(g, q * -10.0));
                for y in [4.4, 6.1, 7.9] { on(k, q * m.waist_w * 1.02, y, 0.34, 0.34, 0.16, &r, lie(g + 0.24)); }
            }
            for q in BOTH { on(k, q * 0.7, 6.1, 0.36, 4.0, 0.24, &f, behind(g)); }
            let f = sw(k, IVORY, 0.1);
            for i in 0..4 { on(k, 0.0, 4.7 + i as f32 * 0.95, 1.5, 0.22, 0.2, &f, Lie { tilt: if i % 2 == 1 { 22.0 } else { -22.0 }, ..behind(g + 0.2) }); }
        }
        Trim::Rivets => {
            let (r, f) = (sw(k, metal, 0.6), plain(k, 0.7, 5.6, 0.5, ramp(cp.base, -0.2)));
            for q in BOTH { on(k, q * m.chest_w * 0.36, 3.7, 0.7, 5.6, 0.12, &f, lie(g - 0.02)); for i in 0..4 { on(k, q * m.chest_w * 0.36, 1.5 + i as f32 * 1.5, 0.32, 0.32, 0.16, &r, lie(g + 0.04)); } }
        }
        Trim::Gauge => dial(k, if low { -2.2 } else { 1.75 }, if low { 8.9 } else { 2.7 }, g + 0.06, 0.9, seed),
        Trim::Hose => {
            // (it goes in at the back, and does not come out again)
            let q = if seed % 2 == 1 { 1.0 } else { -1.0 };
            let (a, d) = (sw(k, tint(44.0, 42.0, 48.0), 0.25), sw(k, tint(82.0, 80.0, 88.0), 0.35));
            for i in 0..9 {
                let t = i as f32 / 8.0;
                let (p, ry, on_) = round(k, 3.2 + t * 4.7 + (t * TAU * 0.5).sin() * 0.6, (TAU * 0.5 - t * TAU * 0.41) * q, g + 0.36);
                k.piece(J::Hips, p, Vec3::new(0.95, 0.72, 0.95), if i % 2 == 1 { &a } else { &d }, Set { rot: [0.5 - t * 0.5, ry, q * 0.4], w: Some(on_), ..set });
            }
            let f = sw(k, metal, 0.6);
            on(k, q * 0.7, 3.0, 1.2, 1.2, 0.6, &f, behind(g + 0.02));
            on(k, q * 2.0, 8.0, 1.0, 1.0, 0.5, &f, lie(g + 0.04));
        }
        Trim::Gaiters => {
            let c = tint(66.0, 50.0, 40.0);
            let f = sw(k, metal, 0.6);
            for i in 0..2 {
                hoop(k, On::Leg(i), 6.8, 10.6, &|_| 0.42, c, BAND);
                hoop(k, On::Leg(i), 6.7, 7.2, &|_| 0.52, ramp(c, 0.2), BAND);
                for j in 0..4 { on_limb(k, On::Leg(i), 7.5 + j as f32 * 0.85, 0.38, 0.32, 0.14, &f, Stuck { g: 0.44, ..STUCK }); }
            }
        }
        Trim::Greatcape => {
            let (c, g) = (ramp(cp.base, 0.06), g + 0.2);
            let o = Band { lively: 0.08, ..BAND };
            hoop(k, On::Trunk, 0.0, 3.3, &|r| g + r * 0.16, c, o);
            for i in 0..2 { hoop(k, On::Arm(i), 0.0, 3.4, &|_| g + 0.08, c, o); }
            hoop(k, On::Trunk, 3.0, 3.35, &|_| g + 0.6, ramp(cp.base, -0.24), BAND);
            let f = sw(k, metal, 0.6);
            for q in BOTH { on(k, q * 1.5, 0.9, 0.6, 0.6, 0.3, &f, lie(g + 0.3)); }
            on(k, 0.0, 1.0, 2.6, 0.2, 0.18, &f, lie(g + 0.36));
        }
        // ---- the sun: gold, gauze, the sun itself in gears
        Trim::Coins => {
            let (r, g) = (if low { 8.6 } else { 7.6 }, g + 0.24);
            let (f, e) = (sw(k, BRASS, 0.75), sw(k, ramp(BRASS, 0.25), 0.75));
            hoop(k, On::Trunk, r - 0.4, r + 0.25, &|_| g, BRASS, Band { f: Some(&|t| (t.fx % 4 == 0).then_some(Some(SEA))), key: "coins", ..BAND });
            ring(k, r + 0.8, 16, g + 0.16, 0.0, |_, i| One { dy: if i % 2 == 1 { -0.28 } else { 0.0 }, ..one([0.62, 0.66, 0.14], if i % 2 == 1 { f } else { e }) });
        }
        Trim::Disc => {
            let (g, r) = (g + 0.08, 2.6);
            let f = sw(k, BRASS, 0.7);
            for t in [0.0, 45.0] { on(k, 0.0, r, 1.7, 1.7, 0.3, &f, tilted(g, t)); }
            let e = sw(k, SEA, 0.9);
            on(k, 0.0, r, 0.85, 0.85, 0.3, &e, tilted(g + 0.26, 45.0));
            for i in 0..8 { let a = i as f32 / 8.0 * TAU; on(k, a.sin() * 1.55, r + a.cos() * 1.42, 0.32, if i % 2 == 1 { 0.8 } else { 1.15 }, 0.2, &f, tilted(g, -a.to_degrees())); }
            for q in BOTH { on(k, q * 1.5, 1.0, 0.24, 2.2, 0.16, &f, tilted(g - 0.02, q * -42.0)); }
        }
        Trim::Gauze => {
            let c = ramp(if (lum(cp.second) - lum(cp.base)).abs() > 0.15 { cp.second } else { cp.base }, 0.2);
            for q in BOTH { tie(k, q * 2.0, 8.3, c, Bow { g: g + 0.3, len: 6.2, k: 1.1, loops: false, ..BOW }); }
            hoop(k, On::Trunk, 7.1, 8.3, &|_| g + 0.16, c, Band { lively: 0.16, ..BAND });
        }
        Trim::Folds => {
            for i in 0..3 { let f = tile(k, 6.4, 0.7, 0.5, ramp(cp.base, if i % 2 == 1 { 0.16 } else { -0.12 }), 0.12, None); on(k, 0.0, 2.6 + i as f32 * 1.6, m.chest_w * 1.08, 0.7, 0.24, &f, tilted(g + 0.02, -24.0)); }
            let f = sw(k, BRASS, 0.7);
            on(k, -1.6, 1.0, 1.0, 1.0, 0.4, &f, tilted(g + 0.12, 45.0));
        }
        // ---- the snow: fur, bone, cut runes
        Trim::FurTrim => {
            let o = Band { lively: 0.34, ..BAND };
            cuffs(k, w, 1.4, 0.3, fur, o);
            hemline(k, w, 1.3, 0.26, fur, o);
            if low { for i in 0..2 { hoop(k, On::Leg(i), 5.6, 6.8, &|_| g + 0.3, fur, o); } } else { neck_ring(k, -0.8, 1.05, 0.8, fur, 0.16, o); hoop(k, On::Trunk, 0.0, 0.95, &|_| g + 0.3, fur, o); }
        }
        Trim::Toggles => {
            let (b, h) = (plain(k, 1.6, 0.45, 0.5, BONES), sw(k, HIDE, 0.1));
            for i in 0..4 { let r = 2.2 + i as f32 * 1.5; on(k, 0.0, r, 1.7, 0.42, 0.36, &b, lie(g + 0.18)); for q in BOTH { on(k, q * 1.05, r, 0.9, 0.24, 0.2, &h, lie(g + 0.06)); } }
        }
        Trim::Runes => {
            let c = tint(38.0, 54.0, 88.0);
            let f = tile(k, 1.7, 6.6, 0.5, c, 0.05, Some(&|t| if t.side != Side::Front { None } else if t.fx == 0 || t.fx == t.fw - 1 { Some(Some(STEEL)) } else { RUNES.get(t.fy as usize % 5).filter(|r| r[((t.fx - 1 + t.fy / 5) % 6) as usize] == b'X').map(|_| Some(RUNE)) }));
            on(k, 0.0, 4.2, 1.7, 6.4, 0.24, &f, lie(g + 0.04));
            cuffs(k, w, 1.2, 0.12, c, Band { f: Some(&|t| woven(RUNES, RUNE, STEEL, t.fx, t.fy, t.fh).map(Some)), key: "runes", ..BAND });
        }
        // ---- what grows, and does not stop growing
        Trim::Leaves => {
            let l = [-0.22, 0.0, 0.22].map(|v| tile(k, 1.3, 1.6, 0.4, ramp(LEAF, v), 0.1, Some(&|t| (t.side == Side::Front && t.fx == t.fw >> 1).then(|| Some(ramp(LEAF, 0.36))))));
            for (r, e) in if low { &[(8.0, 0.24), (9.0, 0.44)][..] } else { &[(0.9, 0.3)][..] } { ring(k, *r, 13, g + e, 0.0, |_, i| One { rx: 0.42, taper: [0.42, 1.0], rz: ((i % 3) as f32 - 1.0) * 0.16, ..one([1.35, 1.75, 0.22], l[i % 3]) }); }
            if !low { for i in 0..2 { for j in 0..3 { on_limb(k, On::Arm(i), 0.7 + j as f32 * 0.5, 1.2, 1.3, 0.24, &l[j], Stuck { g: g + 0.24, z: j as f32 - 1.0, rot: [0.0, 0.0, way(i) * 0.3], ..STUCK }); } } }
        }
        Trim::Vines => {
            let v = tint(82.0, 100.0, 50.0);
            let (f, cord) = (sw(k, LEAF, 0.1), sw(k, v, 0.08));
            for q in BOTH {
                on(k, q * 0.9, 3.0, 0.4, 5.4, 0.26, &cord, tilted(g + 0.06, q * 34.0));
                on(k, q * -1.2, 5.6, 0.36, 4.4, 0.24, &cord, tilted(g + 0.06, q * 40.0));
                for i in 0..3 { on(k, q * (1.9 - i as f32), 1.5 + i as f32 * 1.7, 0.85, 0.6, 0.18, &f, tilted(g + 0.26, q * (20.0 + i as f32 * 40.0))); }
            }
            if w.arm < 1.0 { for i in 0..2 { for j in 0..4 { let r = 2.4 + j as f32 * 1.7; hoop(k, On::Arm(i), r, r + 0.35, &|_| 0.1, v, BAND); on_limb(k, On::Arm(i), r + 0.2, 0.8, 0.6, 0.16, &f, Stuck { g: 0.14, side: if j % 2 == 1 { 0.0 } else { 1.0 }, rot: [0.0, 0.0, 0.5], ..STUCK }); } } }
        }
        Trim::Feathers => {
            const HUES: [Tint; 4] = [tint(44.0, 96.0, 88.0), tint(196.0, 74.0, 48.0), tint(226.0, 176.0, 70.0), tint(60.0, 110.0, 160.0)];
            let f = HUES.map(|c| tile(k, 1.0, 2.6, 0.5, c, 0.1, Some(&move |t| if t.fx == 0 && t.side == Side::Front { Some(Some(ramp(c, 0.4))) } else if t.fy > t.fh - 3 { Some(Some(ramp(c, -0.36))) } else { None })));
            for i in 0..2 { for j in 0..6usize {
                let (a, b) = ((j % 3) as f32, if j > 2 { 1.0 } else { 0.0 });
                k.piece(J::Shoulder(i), Vec3::new(way(i) * (0.4 + g + a * 0.35), 0.5 - b * 0.7, -1.3 + a * 1.3), Vec3::new(0.95, 2.6, 0.24), &f[(j + seed as usize) % 4], Set { rot: [0.1 * (a - 1.0), 0.0, way(i) * (1.15 - b * 0.35)], taper: [0.35, 1.0], ..set });
            } }
        }
        Trim::Petals => {
            let c = cp.base;
            let f = [-0.04, 0.14].map(|v| tile(k, 2.3, 3.4, 0.4, ramp(c, v), 0.1, Some(&move |t| if t.side == Side::Front && t.fx == t.fw >> 1 { Some(Some(ramp(c, 0.34))) } else if t.fy > t.fh - 3 { Some(Some(ramp(c, -0.2))) } else { None })));
            ring(k, 9.4, 9, g + 0.36, 0.0, |_, i| One { rx: 0.2, taper: [0.5, 1.0], dy: if i % 2 == 1 { -0.3 } else { 0.1 }, ..one([2.5, 3.8, 0.24], f[i % 2]) });
        }
        // ---- the crown: gold thread, clockwork under glass
        Trim::Brocade => {
            let c = ramp(cp.base, -0.1);
            let f = tile(k, 2.9, 6.2, 0.5, c, 0.04, Some(&|t| if t.side != Side::Front { None } else if t.fx == 0 || t.fx == t.fw - 1 { Some(Some(BRASS)) } else { LEAVES.get(t.fy as usize % 5).filter(|r| r[t.fx as usize % 6] == b'X').map(|_| Some(ramp(BRASS, 0.1))) }));
            on(k, 0.0, 4.0, 2.9, 6.2, 0.22, &f, lie(g + 0.03));
            let f = |t: &Tx| woven(KEY, BRASS, BRASS, t.fx, t.fy, t.fh).map(Some);
            cuffs(k, w, 1.6, 0.14, c, Band { f: Some(&f), key: "brocade", ..BAND });
            hemline(k, w, 1.4, 0.06, c, Band { f: Some(&f), key: "brocade2", ..BAND });
        }
        Trim::Epaulettes => {
            let (f, e) = (tile(k, 2.6, 0.6, 3.0, BRASS, 0.12, None), sw(k, ramp(BRASS, 0.2), 0.5));
            for i in 0..2 {
                k.piece(J::Shoulder(i), Vec3::new(way(i) * 0.2, 1.0 + g, 0.0), Vec3::new(m.arm_w + 1.5, 0.55, m.arm_d + 0.9), &f, set);
                for j in 0..6 { on_limb(k, On::Arm(i), 0.85, 0.3, 1.2, 0.2, &e, Stuck { g: g + 0.42, z: -1.4 + j as f32 * 0.56, ..STUCK }); }
            }
            for i in 0..7 { let t = i as f32 / 6.0; on(k, lerp(-2.3, 1.0, t), 1.5 + (t * TAU * 0.5).sin() * 1.7, 0.42, 0.3, 0.2, &e, tilted(g + 0.12, (t - 0.5) * -80.0)); }
        }
        Trim::Clockheart => {
            let (g, r) = (g + 0.06, 3.4);
            let f = sw(k, BRASS, 0.7);
            for i in 0..6 { on(k, 0.0, r, 2.3, 0.42, 0.26, &f, tilted(g, i as f32 * 30.0)); }
            let (a, b) = (sw(k, INK, 0.7), sw(k, tint(196.0, 40.0, 44.0), 0.95));
            on(k, 0.0, r, 1.35, 1.35, 0.3, &a, tilted(g + 0.14, 45.0));
            on(k, 0.0, r, 0.62, 0.62, 0.3, &b, tilted(g + 0.32, 45.0));
            for q in BOTH { for i in 0..3 { let i = i as f32; on(k, q * (1.5 + i * 0.35), 4.9 + i * 0.95, 1.9 - i * 0.3, 0.26, 0.18, &f, tilted(g - 0.02, q * (30.0 - i * 6.0))); } }
        }
        // ---- the city: what one wears to be on time
        Trim::Strings => {
            let c = if lum(cp.base) > 0.5 { tint(60.0, 60.0, 68.0) } else { tint(236.0, 236.0, 240.0) };
            let (f, e) = (sw(k, c, 0.1), sw(k, tint(150.0, 152.0, 160.0), 0.6));
            for q in BOTH {
                let b = k.strand(J::Chest, Vec3::new(q * 0.85, m.chest_h - 0.6, -(m.chest_d * 0.5 + g + 0.35)), &[Vec3::new(0.0, -1.5, 0.0), Vec3::new(0.0, -1.2, 0.0)], Hang { stiff: 0.06, drag: 0.09, weight: 0.7, keep: keep::CHEST, thick: 0.12, ..Hang::default() });
                for (i, j) in b.iter().enumerate() { k.piece(*j, Vec3::new(0.0, if i > 0 { -0.55 } else { -0.75 }, 0.0), Vec3::new(0.24, if i > 0 { 1.1 } else { 1.55 }, 0.24), &f, set); }
                k.piece(b[1], Vec3::new(0.0, -1.15, 0.0), Vec3::new(0.3, 0.45, 0.3), &e, set);
            }
        }
        Trim::Stripes => {
            let c = if lum(cp.base) > 0.7 { tint(44.0, 46.0, 56.0) } else { tint(240.0, 240.0, 244.0) };
            let f = tile(k, 1.5, 8.0, 0.4, cp.base, 0.02, Some(&|t| (!matches!(t.side, Side::Back | Side::Top | Side::Bottom) && t.fx % 2 == 0).then_some(Some(c))));
            for i in 0..2 { if low { seam(k, On::Leg(i), 1.2, 10.2, 1.5, 0.12, &f, g + 0.02); } else if w.arm > 8.0 { seam(k, On::Arm(i), 0.7, 9.4, 1.5, 0.12, &f, g + 0.02); } }
        }
        Trim::Bag => {
            let c = [tint(52.0, 54.0, 64.0), tint(150.0, 60.0, 52.0), tint(86.0, 104.0, 84.0), tint(214.0, 196.0, 160.0)][seed as usize % 4];
            let q = if seed % 2 == 1 { 1.0 } else { -1.0 };
            let (s, p) = (strip(k, 5.0, c, 0.1, "bag", None), tile(k, 2.8, 2.0, 1.2, c, 0.1, Some(&|t| (t.side == Side::Front && t.fy == 1).then_some(Some(tint(200.0, 202.0, 208.0))))));
            for (x, r, l) in [(0.9, 1.9, 3.6), (-0.9, 5.0, 4.4)] { on(k, q * x, r, 0.6, l, 0.24, &s, tilted(g + 0.08, q * -32.0)); }
            on(k, 0.0, 3.6, 0.6, 8.0, 0.24, &s, Lie { tilt: q * 32.0, ..behind(g + 0.08) });
            on(k, q * -2.3, 8.3, 2.7, 2.0, 1.1, &p, lie(g + 0.12));
        }
        Trim::Choker => if m.neck_h > 0.2 {
            neck_ring(k, -0.28, 0.42, 0.12, INK, 0.0, BAND);
            let f = sw(k, tint(212.0, 214.0, 222.0), 0.8);
            k.piece(J::Neck, Vec3::new(0.0, -0.05, -m.neck_w * 0.43 - 0.24), Vec3::new(0.4, 0.4, 0.2), &f, Set { rot: [0.0, 0.0, 0.785], ..set });
        },
        Trim::Reflect => {
            let c = tint(226.0, 232.0, 238.0);
            let o = Band { f: Some(&|t| (t.fy == 0).then_some(Some(tint(255.0, 236.0, 120.0)))), key: "reflect", ..BAND };
            hoop(k, On::Trunk, 5.4, 6.0, &|_| g + 0.06, c, o);
            for i in 0..2 { hoop(k, On::Arm(i), 5.6, 6.2, &|_| g + 0.08, c, o); }
            let f = tile(k, 1.5, 0.9, 0.5, tint(70.0, 200.0, 190.0), 0.1, Some(&|t| (t.side == Side::Front && t.fy == 1).then_some(Some(tint(250.0, 250.0, 252.0)))));
            on(k, 1.7, 2.7, 1.5, 0.9, 0.14, &f, lie(g + 0.04));
        }
        // ---- the tide: what was left, wired together
        Trim::Scrap => {
            let mut p = |k: &mut Maker, w: f32, h: f32, r: bool| { let c = mix(if r { RUST } else { tint(118.0, 114.0, 108.0) }, tint(80.0, 70.0, 62.0), noise((w * 2.0) as i32, (h * 2.0) as i32, seed) * 0.5); tile(k, w, h, 0.5, c, 0.3, Some(&|t| (t.side == Side::Front && (t.fx == 0 || t.fx == t.fw - 1) && (t.fy == 0 || t.fy == t.fh - 1)).then_some(Some(tint(52.0, 46.0, 44.0))))) };
            let q = if seed % 2 == 1 { 1.0 } else { -1.0 };
            let f = p(k, 2.6, 2.7, true); on(k, q * 1.4, 2.9, 2.6, 2.7, 0.4, &f, tilted(g + 0.06, q * 7.0));
            let f = p(k, 2.2, 3.4, false); on(k, q * -1.5, 4.0, 2.2, 3.4, 0.34, &f, tilted(g + 0.03, q * 4.0));
            let f = p(k, 3.4, 1.5, true); on(k, 0.3, 6.7, 3.4, 1.5, 0.36, &f, tilted(g + 0.08, -5.0));
            let i = if q > 0.0 { 1 } else { 0 };
            for j in 0..3 { let v = j as f32; let f = p(k, 2.6, 0.5, j % 2 == 1); k.piece(J::Shoulder(i), Vec3::new(q * (0.35 + v * 0.3), 0.75 - v * 1.05, 0.0), Vec3::new(m.arm_w + 1.1 - v * 0.2, 0.4, m.arm_d + 1.1), &f, Set { rot: [0.0, 0.0, q * -(0.5 + v * 0.16)], ..set }); }
            let f = p(k, 4.4, 4.6, false); on(k, 0.0, 3.4, 4.4, 4.6, 0.36, &f, behind(g + 0.06));
        }
        Trim::Ribs => {
            let f = tile(k, 2.2, 0.5, 0.5, BONES, 0.12, None);
            for i in 0..5 {
                let (r, s) = (1.9 + i as f32 * 1.15, 1.0 - (i as f32 - 1.6).abs() * 0.1);
                hoop(k, On::Trunk, r, r + 0.42, &|_| g + 0.2, BONES, Band { skip: &[Side::Front], lively: 0.12, ..BAND });
                for q in BOTH { on(k, q * m.chest_w * 0.29, r + 0.42, m.chest_w * 0.4 * s, 0.42, 0.36, &f, tilted(g + 0.12, q * 16.0)); }
            }
            let f = tile(k, 0.7, 5.0, 0.5, BONES, 0.16, None);
            on(k, 0.0, 4.0, 0.72, 5.0, 0.42, &f, Lie { taper: [0.6, 1.0], ..lie(g + 0.1) });
            spine(k, g + 0.2, BONES, None, 1.2, 7.4);
        }
        Trim::Chains => {
            let (f, e, r0) = (sw(k, STEEL, 0.5), sw(k, ramp(STEEL, -0.3), 0.4), if top { 7.4 } else { 8.3 });
            for q in BOTH { for j in 0..2 { for i in 0..8 { let (t, j) = (i as f32 / 7.0, j as f32); on(k, q * lerp(0.7, 3.1 + j * 0.2, t), r0 + (t * TAU * 0.5).sin() * (1.2 + j * 0.9), 0.42, 0.28, 0.24, if i % 2 == 1 { &f } else { &e }, tilted(g + 0.2, q * (t - 0.5) * -110.0)); } } }
        }
        Trim::Rags => {
            let c = [cp.base, ramp(cp.base, -0.24), mix(cp.base, RUST, 0.5)].map(|c| tile(k, 1.2, 3.0, 0.5, c, 0.2, Some(&|t| (t.fy > t.fh - 2 && noise(t.fx, 3, 5) < 0.5).then_some(None))));
            ring(k, if top { 9.6 } else { 9.2 }, 12, g + 0.24, 0.0, |_, i| { let h = 2.0 + noise(i as i32, 2, seed) * 3.4; One { dy: 0.9 - h * 0.5, rz: (noise(i as i32, 4, seed) - 0.5) * 0.24, rx: 0.08, ..one([1.2, h, 0.18], c[i % 3]) } });
            for i in 0..2 { hoop(k, On::Arm(i), 6.6, 9.6, &|r| (if w.arm > 6.0 { g + 0.06 } else { 0.14 }) + ((r * 2.0) as i32 % 2) as f32 * 0.08, tint(150.0, 134.0, 108.0), Band { lively: 0.24, ..BAND }); }
        }
        // ---- under the mountain: leather, wedge and gem
        Trim::Gems => {
            let (r, f) = (if low { 7.9 } else { 1.35 }, sw(k, BRASS, 0.5));
            for i in 0..5usize {
                let (x, y) = ((i as f32 - 2.0) * 1.1, r - (i as f32 - 2.0).abs() * 0.12);
                on(k, x, y, 0.8, 0.8, 0.26, &f, tilted(g + 0.06, 45.0));
                let e = sw(k, GEMS[(i * 2 + seed as usize) % 5], 0.95);
                on(k, x, y, 0.5, 0.5, 0.3, &e, tilted(g + 0.22, 45.0));
            }
        }
        Trim::Toolbelt => toolbelt(k, g, tint(88.0, 62.0, 42.0)),
        Trim::Knot => {
            let c = tint(64.0, 50.0, 40.0);
            let f = |t: &Tx| woven(KNOT, tint(200.0, 154.0, 84.0), tint(92.0, 70.0, 50.0), t.fx, t.fy, t.fh).map(Some);
            let o = Band { f: Some(&f), key: "knot", ..BAND };
            cuffs(k, w, 1.4, 0.13, c, o);
            hemline(k, w, 1.4, 0.06, c, o);
            if !low { hoop(k, On::Trunk, 0.7, 1.9, &|_| g + 0.1, c, o); }
        }
        Trim::Scales => {
            let f = [0.0, 0.16].map(|v| plain(k, 1.2, 0.9, 0.5, ramp(tint(116.0, 112.0, 106.0), v)));
            for i in 0..2 { for r in 0..3usize { for z in 0..3usize { on_limb(k, On::Arm(i), 0.6 + r as f32 * 0.95, 1.15, 1.15, 0.26, &f[(r + z + 1) % 2], Stuck { g: g + 0.06 - r as f32 * 0.03, z: (z as f32 - 1.0) * 1.05, rot: [0.0, 0.0, way(i) * 0.14], ..STUCK }); } } }
        }
        // ---- the night city: light under black
        Trim::Circuit => {
            let l = lit(seed);
            let f = glow(k, l);
            cuffs(k, w, 0.26, 0.2, l, BAND);
            hemline(k, w, 0.26, 0.16, l, BAND);
            if low { for i in 0..2 { if k.look.shown(Slot::OuterBottom).is_some_and(|x| x.def().cut.legs > 0.0) { seam(k, On::Leg(i), 1.4, 9.8, 0.26, 0.12, &f, g + 0.04); hoop(k, On::Leg(i), 6.0, 6.22, &|_| g + 0.08, l, BAND); } } return; }
            for (x, r, a, b) in [(1.9, 2.6, 0.22, 3.6), (1.3, 4.4, 1.3, 0.22), (0.75, 5.6, 0.22, 2.4), (1.9, 0.9, 0.55, 0.5), (0.75, 6.9, 0.5, 0.45)] { on(k, x, r, a, b, 0.14, &f, lie(g + 0.04)); }
            if w.arm > 4.0 { for i in 0..2 { seam(k, On::Arm(i), 0.8, if w.arm > 8.0 { 9.2 } else { w.arm - 0.3 }, 0.24, 0.12, &f, g + 0.04); } }
        }
        Trim::Litspine => spine(k, g + 0.04, tint(52.0, 54.0, 64.0), Some(lit(seed)), 0.7, 7.6),
        // ---- those whom nobody has found: shell, light from below, bone that was never theirs
        Trim::Carapace => {
            let f = [-0.1, 0.04, 0.18].map(|v| tile(k, 2.6, 1.2, 0.5, ramp(SHELL, v), 0.08, Some(&|t| if t.fy == t.fh - 1 { Some(Some(BRASS)) } else if t.fy == 0 { Some(Some(ramp(SHELL, 0.44))) } else { None })));
            for i in 0..2 { for j in 0..3usize { let v = j as f32; k.piece(J::Shoulder(i), Vec3::new(way(i) * (0.25 + v * 0.32), 0.9 - v * 0.95, 0.0), Vec3::new(m.arm_w + 1.35 + g - v * 0.12, 1.15, m.arm_d + 1.2 + g - v * 0.1), &f[j], Set { rot: [0.0, 0.0, way(i) * -(0.42 + v * 0.12)], taper: [1.12, 1.06], ..set }); } }
            ring(k, 8.6, 6, g + 0.5, 0.6, |_, i| One { rx: 0.3, taper: [0.7, 1.0], ..one([2.0, 1.9, 0.3], f[i % 3]) });
        }
        Trim::Biolume => if !low {
            let f = glow(k, DEEP);
            for i in 0..12 { let n = |j: i32| noise(i, j, seed); let s = 0.18 + n(3) * 0.26; on(k, (n(1) - 0.5) * m.chest_w * 0.86, 0.9 + n(2) * 6.2, s, s, 0.12, &f, Lie { g: g + 0.02, back: i % 3 == 0, tilt: 45.0, ..LIE }); }
        },
        Trim::Bonespine => spine(k, g + 0.06, BONES, Some(DEEP), 0.7, 7.6),
    }
}
/// Something that shines by itself.
pub fn glow(k: &mut Maker, c: Tint) -> Faces {
    let f = k.s.swatch(Hard { gloss: 0.95, rough: 0.001, ..Hard::new(c) });
    let s = &mut k.s;
    Sheet::each(&f, |t| s.put(t.x, t.y, c, crate::body::paint::GLOW));
    f
}
pub fn toolbelt(k: &mut Maker, g: f32, l: Tint) {
    belt(k, 7.0, 8.0, g + 0.24, l, BRASS);
    let p = tile(k, 1.8, 1.9, 1.0, l, 0.1, Some(&|t| (t.side == Side::Front && t.fy == 1).then(|| Some(ramp(l, -0.4)))));
    on(k, 2.1, 8.6, 1.8, 1.9, 0.9, &p, lie(g + 0.26));
    on(k, -2.0, 8.5, 1.3, 1.6, 0.8, &p, lie(g + 0.26));
    let (at, _, w) = round(k, 8.4, 1.75, g + 0.6);
    let (f, h) = (sw(k, WOOD, 0.1), tile(k, 1.0, 1.0, 2.0, STEEL, 0.16, None));
    k.piece(J::Hips, at - Vec3::Y * 1.4, Vec3::new(0.42, 4.2, 0.42), &f, Set { rot: [0.14, 0.0, 0.0], w: Some(w), ..Set::default() });
    k.piece(J::Hips, at + Vec3::new(0.0, 0.7, -0.2), Vec3::new(0.8, 0.95, 2.2), &h, Set { rot: [0.14, 0.0, 0.0], w: Some(w), ..Set::default() });
}

/// What is on a shoe; `g`: how far that stands off the foot.
pub fn shoe(k: &mut Maker, t: OnShoe, g: f32) {
    let q = k.m().foot();
    let w = q.wide + g * 2.0;
    let set = Set::default();
    let (seed, fur) = (k.seed, FUR);
    for i in 0..2 {
        let (ankle, toe, leg) = (J::Ankle(i), J::Toe(i), On::Leg(i));
        match t {
            OnShoe::Carved => { let f = sw(k, tint(96.0, 62.0, 36.0), 0.1); for j in 0..3 { let v = j as f32 - 1.0; k.piece(toe, Vec3::new(v * w * 0.24, q.low + 0.24, -0.9), Vec3::new(0.3, 0.16, 0.9), &f, Set { rot: [0.0, v * 0.4, 0.0], ..set }); } }
            OnShoe::Steelcap => {
                let l = q.ball - q.toe + g;
                let (f, e) = (tile(k, 3.0, 1.0, 2.0, STEEL, 0.16, None), sw(k, STEEL, 0.4));
                k.piece(toe, Vec3::new(0.0, q.low * 0.5 + 0.12, -l * 0.62), Vec3::new(w + 0.14, q.low + 0.3, l * 0.8), &f, set);
                k.piece(ankle, Vec3::new(0.0, q.high * 0.4, q.heel + 0.04), Vec3::new(w + 0.2, q.high * 0.6, 0.6), &e, set);
            }
            OnShoe::Bells => { let f = sw(k, BRASS, 0.75); for j in 0..5 { on_limb(k, leg, 10.7, 0.42, 0.5, 0.36, &f, Stuck { g: 0.16, z: (j as f32 - 2.0) * 0.6, ..STUCK }); } hoop(k, leg, 10.2, 10.6, &|_| 0.16, BRASS, BAND); }
            OnShoe::FurCuff => { hoop(k, leg, 8.2, 9.5, &|_| 0.62, fur, Band { lively: 0.34, ..BAND }); for r in [9.8, 10.5] { hoop(k, leg, r, r + 0.3, &|_| 0.42, HIDE, BAND); } }
            OnShoe::Vinewrap => { let f = sw(k, LEAF, 0.1); for j in 0..4 { let r = 7.0 + j as f32; hoop(k, leg, r, r + 0.3, &|_| 0.32, tint(96.0, 92.0, 50.0), BAND); on_limb(k, leg, r + 0.2, 0.8, 0.6, 0.16, &f, Stuck { g: 0.36, side: (j % 2) as f32, rot: [0.0, 0.0, 0.5], ..STUCK }); } }
            OnShoe::Buckled => { let (f, e) = (sw(k, BRASS, 0.7), sw(k, WINE, 0.4)); k.piece(toe, Vec3::new(0.0, q.low + 0.34, -0.2), Vec3::new(w * 0.62, 0.42, 1.0), &f, set); k.piece(toe, Vec3::new(0.0, q.low + 0.42, -0.2), Vec3::new(w * 0.34, 0.42, 0.6), &e, set); }
            OnShoe::Glow => { let f = glow(k, lit(seed)); k.piece(ankle, Vec3::new(0.0, 0.5, (q.ball + q.heel) * 0.5), Vec3::new(w + 0.24, 0.2, q.heel - q.ball + 0.3), &f, set); k.piece(toe, Vec3::new(0.0, 0.5, (q.toe - q.ball) * 0.5), Vec3::new(w + 0.24, 0.2, q.ball - q.toe + 0.3), &f, set); }
            OnShoe::Treads => {
                let f = sw(k, tint(40.0, 38.0, 40.0), 0.05);
                for e in BOTH { for j in 0..3 { k.piece(ankle, Vec3::new(e * (w * 0.5 + 0.1), 0.4, q.heel - 0.4 - j as f32 * 0.9), Vec3::new(0.3, 0.8, 0.5), &f, set); } k.piece(toe, Vec3::new(e * (w * 0.5 + 0.1), 0.4, -0.7), Vec3::new(0.3, 0.8, 0.5), &f, set); }
                hoop(k, leg, 9.6, 10.2, &|_| 0.42, RUST, BAND);
            }
            OnShoe::Hobnail => { let (f, e) = (sw(k, STEEL, 0.5), sw(k, HIDE, 0.1)); for e in BOTH { for j in 0..3 { k.piece(ankle, Vec3::new(e * (w * 0.5 + 0.1), 0.34, q.heel - 0.4 - j as f32 * 0.8), Vec3::new(0.18, 0.3, 0.3), &f, set); } } k.piece(toe, Vec3::new(0.0, q.low + 0.26, -0.5), Vec3::new(w * 0.8, 0.3, 0.5), &e, set); }
            OnShoe::Shells => { for j in 0..3 { let v = j as f32; let f = sw(k, ramp(SHELL, v * 0.12), 0.5); k.piece(if j > 0 { ankle } else { toe }, Vec3::new(0.0, if j > 0 { q.high * (0.4 + v * 0.3) } else { q.low + 0.1 }, if j > 0 { q.ball + 0.9 } else { -0.5 }), Vec3::new(w + 0.2 - v * 0.2, 0.5, 1.2), &f, Set { rot: [0.4, 0.0, 0.0], ..set }); } hoop(k, leg, 9.9, 10.3, &|_| 0.4, BRASS, BAND); }
        }
    }
}
