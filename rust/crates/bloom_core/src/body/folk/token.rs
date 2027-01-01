//! What a people puts on itself that is not a garment: earrings, beads, rings, bracelets, flowers in the hair, paint; and the marks of a trade.
//!
//! Each has its own few. How much of it anybody wears goes by their means, and is theirs for life (it is out of the number they were born with), and nothing here is a thing that can be
//! taken off them: it is how a face from the desert is known from one out of the snow. What is painted on a face is painted into it (`mien::Visage`), so it lies in the shade of their
//! hair and moves with their brows.

use super::cut::Custom;
use super::dye::*;
use super::maker::*;
use super::mien::Features;
use super::rings::*;
use super::strand::{keep, Hang};
use super::tailor::*;
use super::trim::{glow, CYAN, PINK};
use crate::body::build::PersonLook;
use crate::body::wardrobe::*;
use glam::Vec3;
use std::f32::consts::TAU;

const BOTH: [f32; 2] = [1.0, -1.0];
const SEA: Tint = tint(64.0, 160.0, 170.0);
const GREEN: Tint = tint(96.0, 140.0, 64.0);

/// A number of theirs, 0..1: the same for as long as they live.
fn roll(p: &PersonLook, k: i32) -> f32 {
    noise((p.seed % 99_991) as i32 + 7, k, 17)
}
fn put(k: &mut Maker, at: [f32; 3], size: [f32; 3], f: &crate::body::folk::sheet::Faces, rot: [f32; 3]) {
    k.piece(J::Head, Vec3::from(at), Vec3::from(size), f, Set { rot, ..Set::default() });
}

/// Whoever wears them: what they have on besides decides what of it is seen.
pub fn adorn(k: &mut Maker) {
    let p = k.look;
    if k.m().grow < 0.62 { return; }
    let (hat, face) = (p.outfit.get(Slot::Hat), p.outfit.get(Slot::Face));
    let top = p.shown(Slot::OuterTop);
    let covered = p.shown(Slot::Jacket).is_some_and(|g| g.def().cut.sleeve > 0.0);
    let high = covered || top.is_some_and(|g| matches!(g.def().cut.neck, Neckline::Turtle | Neckline::High | Neckline::Collar | Neckline::Wrap | Neckline::Cowl)) || p.outfit.get(Slot::Neck).is_some();
    let sleeves = covered || top.is_some_and(|g| g.def().cut.sleeve > 8.0) || p.outfit.get(Slot::Hands).is_some();
    let hooded = k.head.cover > 5.0 || super::hats::masked(p);
    let (f, w, t) = (!k.m().male, k.m().head_w * 0.5, p.outfit.means);
    let r = |i: i32| roll(p, i);
    // (an ear is where the hair lets it be: a drop hangs beside the jaw, from under it)
    let drop = |k: &mut Maker, a: Tint, b: Tint, long: usize| {
        if hooded { return; }
        let (a, b) = (swatch(k, a, 0.7), swatch(k, b, 0.7));
        for q in BOTH {
            let e = k.strand(J::Head, Vec3::new(q * (w + 0.42), 1.75, -1.0), &[Vec3::new(0.0, -0.8, 0.0); 2][..long], Hang { stiff: 0.05, drag: 0.08, keep: keep::ARMS, thick: 0.12, ..Hang::default() });
            for (i, j) in e.into_iter().enumerate() { k.piece(j, Vec3::new(0.0, -0.4, 0.0), Vec3::new(0.42, if i > 0 { 0.8 } else { 0.7 }, 0.42), if i > 0 { &b } else { &a }, Set::default()); }
        }
    };
    let beads = |k: &mut Maker, n: usize, y: f32, w: f32, a: Tint, b: Tint| {
        if high { return; }
        let (a, b, g) = (swatch(k, a, 0.6), swatch(k, b, 0.6), k.head.stands.min(0.3));
        for i in 0..n { let u = (i as f32 / (n - 1) as f32 - 0.5) * 2.0; on(k, u * w, 0.55 + (1.0 - u * u) * y, 0.55, 0.55, 0.35, if i % 2 == 1 { &a } else { &b }, Lie { g, ..LIE }); }
    };
    let bangle = |k: &mut Maker, s: usize, r: f32, c: Tint, g: f32, w: f32| if !sleeves { hoop(k, super::sheet::On::Arm(s), r, r + w, &|_| g, c, BAND); };
    let bald = k.head.volume <= 0.05;
    match Custom::of(p.outfit.custom) {
        Custom::Hearth => {
            if f && r(1) < 0.4 && hat.is_none() && !bald { flower(k, [tint(232.0, 120.0, 130.0), tint(246.0, 238.0, 226.0), tint(238.0, 196.0, 84.0), tint(132.0, 150.0, 220.0)][(p.seed % 4) as usize]); }
            if r(2) < 0.3 { beads(k, 5, 1.1, 1.6, HIDE, tint(170.0, 120.0, 70.0)); }
            if !f && r(3) < 0.4 { bangle(k, 0, 8.6, HIDE, 0.1, 0.9); }
        }
        Custom::Grau => {
            if r(1) < 0.18 && hat.is_none() && face.is_none() { goggles(k); }
            if r(2) < 0.5 { bangle(k, 1, 8.4, HIDE, 0.14, 1.1); }
            if t > 1 && r(3) < 0.4 { let (a, b) = (swatch(k, STEEL, 0.7), swatch(k, STEEL, 0.55)); let g = k.head.stands + 0.1; on(k, 2.0, 7.4, 0.9, 0.9, 0.3, &a, Lie { g, ..LIE }); on(k, 1.2, 7.9, 1.5, 0.2, 0.18, &b, Lie { g: g + 0.04, tilt: 16.0, ..LIE }); }
        }
        Custom::Ossu => {
            drop(k, BRASS, SEA, if f { 2 } else { 1 });
            if f || t > 2 { beads(k, 7, 1.7, 2.1, BRASS, SEA); }
            for s in 0..2 { bangle(k, s, 2.8, BRASS, 0.1, 0.5); if f || t > 1 { bangle(k, s, 8.7, BRASS, 0.12, 0.4); bangle(k, s, 9.4, BRASS, 0.12, 0.4); } }
            if f && r(1) < 0.5 && hat.is_none() { let m = swatch(k, BRASS, 0.8); put(k, [0.0, 5.5, -4.9], [0.6, 0.9, 0.2], &m, [0.0; 3]); put(k, [0.0, 6.3, -4.95], [0.2, 0.9, 0.2], &m, [0.0; 3]); }
        }
        Custom::Yuki => {
            if r(1) < 0.4 { beads(k, 5, 1.3, 1.7, tint(226.0, 218.0, 200.0), STEEL); }
            if !f && r(2) < 0.5 { bangle(k, 1, 8.3, HIDE, 0.12, 1.3); }
            if f && r(4) < 0.4 && hat.is_none() && !bald { hairpin(k, [tint(242.0, 168.0, 192.0), tint(214.0, 60.0, 70.0), tint(244.0, 240.0, 236.0)][(p.seed % 3) as usize]); }
        }
        Custom::Wild => {
            if r(1) < 0.65 && hat.is_none() && !bald { leaves(k); }
            for s in 0..2 { if r(2 + s as i32) < 0.6 { bangle(k, s, 3.0, tint(126.0, 98.0, 60.0), 0.08, 0.4); bangle(k, s, 8.8, GREEN, 0.1, 0.4); } }
            if r(6) < 0.6 { beads(k, 7, 1.4, 1.9, tint(150.0, 60.0, 46.0), tint(226.0, 214.0, 186.0)); }
        }
        Custom::Crown => {
            if t > 0 && f { drop(k, BRASS, tint(168.0, 40.0, 60.0), if t > 2 { 2 } else { 1 }); }
            if f && t > 1 { beads(k, 7, 1.6, 2.0, BRASS, tint(236.0, 232.0, 224.0)); }
            if t > 2 && hat.is_none() && r(1) < 0.3 { laurel(k); }
            if t > 1 && f { for s in 0..2 { bangle(k, s, 9.2, BRASS, 0.1, 0.5); } }
        }
        Custom::Metro => {
            let s = tint(214.0, 216.0, 224.0);
            if f && r(1) < 0.6 { drop(k, s, s, 1); }
            if r(2) < 0.6 { bangle(k, 0, 9.1, INK, 0.08, 0.5); if !sleeves { let e = swatch(k, tint(34.0, 36.0, 46.0), 0.9); on_limb(k, super::sheet::On::Arm(0), 9.35, 0.9, 0.8, 0.22, &e, Stuck { g: 0.1, ..STUCK }); } }
            if f && r(3) < 0.35 { beads(k, 3, 1.2, 0.8, s, BRASS); }
        }
        Custom::Salt => {
            bangle(k, 0, 7.6, tint(92.0, 80.0, 64.0), 0.12, 1.6);
            if r(3) < 0.5 { bangle(k, 1, 8.6, tint(120.0, 108.0, 92.0), 0.14, 0.6); }
            if r(4) < 0.4 { beads(k, 5, 1.2, 1.7, tint(226.0, 216.0, 196.0), tint(110.0, 74.0, 52.0)); }
            if r(5) < 0.4 { let c = tint(150.0, 140.0, 126.0); drop(k, c, c, 1); }
            if r(6) < 0.14 && !covered { spike(k); }
        }
        Custom::Deep => {
            for s in 0..2 { if r(1) < if s == 1 { 0.5 } else { 0.4 } { bangle(k, s, 8.0, tint(96.0, 84.0, 68.0), 0.14, 1.5); } }
            if r(2) < 0.4 { beads(k, 3, 1.2, 0.9, tint(120.0, 130.0, 140.0), tint(178.0, 120.0, 70.0)); }
            if r(3) < 0.24 && hat.is_none() && face.is_none() { lamp(k); } else if r(5) < 0.3 && hat.is_none() && face.is_none() { goggles(k); }
        }
        Custom::Kuro => {
            let l = if p.seed % 2 == 1 { CYAN } else { PINK };
            if r(1) < 0.4 && !hooded {
                let (a, e) = (swatch(k, tint(36.0, 36.0, 46.0), 0.55), glow(k, l));
                for q in BOTH { put(k, [q * (w + 0.42), 2.6, 0.1], [0.5, 1.3, 1.1], &a, [0.2, 0.0, 0.0]); }
                put(k, [-(w + 0.7), 2.6, 0.1], [0.14, 0.6, 0.5], &e, [0.0; 3]);
            }
            if r(3) < 0.4 { bangle(k, 0, 9.0, l, 0.08, 0.4); }
        }
        Custom::Elder => {
            drop(k, BRASS, tint(64.0, 170.0, 128.0), 2);
            if f || t > 1 { beads(k, 5, 1.5, 1.8, tint(64.0, 170.0, 128.0), BRASS); }
            for s in 0..2 { bangle(k, s, 9.1, BRASS, 0.1, 0.5); }
        }
        _ => {}
    }
}
fn flower(k: &mut Maker, c: Tint) {
    let x = if k.seed % 2 == 1 { 1.0 } else { -1.0 } * (k.m().head_w * 0.5 + 0.35 + k.head.volume * 0.5);
    let (a, b, m, l) = (swatch(k, c, 0.1), swatch(k, ramp(c, 0.25), 0.1), swatch(k, tint(244.0, 206.0, 92.0), 0.3), swatch(k, tint(96.0, 140.0, 72.0), 0.1));
    for i in 0..5 { let t = i as f32 / 5.0 * TAU; put(k, [x, 5.6 + t.sin() * 0.62, -3.4 + t.cos() * 0.62], [0.4, 0.8, 0.8], if i % 2 == 1 { &a } else { &b }, [t, 0.0, 0.0]); }
    put(k, [x + x.signum() * 0.18, 5.6, -3.4], [0.4, 0.5, 0.5], &m, [0.0; 3]);
    put(k, [x, 4.8, -2.5], [0.3, 0.7, 1.2], &l, [0.5, 0.0, 0.0]);
}
/// A flower on a pin, and a chain of small brass things that swings from it.
fn hairpin(k: &mut Maker, c: Tint) {
    let (y, x) = (7.0, -(k.m().head_w * 0.5 + 0.42 + k.head.volume * 0.46));
    let (a, b, m, p) = (swatch(k, c, 0.2), swatch(k, ramp(c, 0.3), 0.2), swatch(k, tint(250.0, 222.0, 110.0), 0.5), swatch(k, BRASS, 0.6));
    for i in 0..5 { let t = i as f32 / 5.0 * TAU; put(k, [x, y + t.sin() * 0.75, -2.0 + t.cos() * 0.75], [0.5, 0.95, 0.95], if i % 2 == 1 { &a } else { &b }, [t, 0.0, 0.0]); }
    put(k, [x - 0.2, y, -2.0], [0.5, 0.6, 0.6], &m, [0.0; 3]);
    put(k, [x + 0.9, y + 0.7, 0.2], [0.3, 0.3, 4.6], &p, [0.3, 0.3, 0.0]);
    let e = k.strand(J::Head, Vec3::new(x - 0.15, y - 0.7, -2.0), &[Vec3::new(0.0, -0.9, 0.0), Vec3::new(0.0, -0.9, 0.0), Vec3::new(0.0, -0.8, 0.0)], Hang { stiff: 0.04, drag: 0.08, keep: keep::HEAD | keep::ARMS, thick: 0.12, ..Hang::default() });
    for (i, j) in e.into_iter().enumerate() { k.piece(j, Vec3::new(0.0, -0.45, 0.0), Vec3::new(0.28, 0.75, 0.28), if i == 1 { &a } else { &p }, Set::default()); }
}
fn leaves(k: &mut Maker) {
    let (g, w) = (k.head.volume * 0.62, k.m().head_w * 0.5 + 0.5 + k.head.volume * 0.4);
    let (a, b, m) = (swatch(k, tint(104.0, 150.0, 72.0), 0.1), swatch(k, tint(140.0, 176.0, 84.0), 0.1), swatch(k, tint(236.0, 214.0, 120.0), 0.2));
    for i in 0..7 { let t = -1.2 + i as f32 * 0.4; put(k, [t.sin() * w, 7.3 + g * 0.4 + (i % 2) as f32 * 0.35, -t.cos() * (4.6 + g * 0.6)], [1.5, 0.75, 0.28], if i % 3 != 0 { &a } else { &b }, [0.3, -t, if i % 2 == 1 { 0.5 } else { -0.4 }]); }
    put(k, [1.2, 7.7 + g * 0.4, -4.75 - g * 0.6], [0.8, 0.8, 0.35], &m, [0.0, 0.0, 0.78]);
}
fn laurel(k: &mut Maker) {
    let w = k.m().head_w * 0.5 + 0.5 + k.head.volume * 0.4;
    let (a, b) = (swatch(k, BRASS, 0.6), swatch(k, ramp(BRASS, 0.25), 0.6));
    for i in 0..6 { for q in BOTH { let t = 0.45 + i as f32 * 0.36; put(k, [t.sin() * w * q, 6.7 + i as f32 * 0.08, -t.cos() * (4.7 + k.head.volume * 0.4)], [1.25, 0.6, 0.24], if i % 2 == 1 { &a } else { &b }, [0.0, -t * q, q * if i % 2 == 1 { 0.55 } else { 0.15 }]); } }
}
fn strapped(k: &mut Maker, y: f32, h: f32) {
    let (w, v, s) = (k.m().head_w, k.head.volume, swatch(k, HIDE, 0.1));
    for q in BOTH { put(k, [q * (w * 0.5 + 0.3 + v * 0.4), y, 0.0], [0.24, h, 9.2 + v], &s, [0.0; 3]); }
    put(k, [0.0, y, -4.75 - v * 0.3], [w + 0.6 + v * 0.8, h, 0.3], &s, [0.0; 3]);
    put(k, [0.0, y, 4.75 + v * 0.5], [w + 0.6 + v * 0.8, h, 0.3], &s, [0.0; 3]);
}
fn goggles(k: &mut Maker) {
    let (y, z) = (6.0, -5.1 - k.head.volume * 0.4);
    let (a, l) = (swatch(k, BRASS, 0.6), swatch(k, tint(118.0, 164.0, 150.0), 0.9));
    for q in BOTH { put(k, [q * 1.6, y, z], [2.3, 1.9, 0.7], &a, [0.0; 3]); put(k, [q * 1.6, y, z - 0.35], [1.5, 1.15, 0.2], &l, [0.0; 3]); }
    put(k, [0.0, y, z], [1.0, 0.6, 0.4], &a, [0.0; 3]);
    strapped(k, y, 0.85);
}
fn lamp(k: &mut Maker) {
    let (y, z) = (6.2, -5.0 - k.head.volume * 0.4);
    let (a, l) = (swatch(k, STEEL, 0.4), glow(k, tint(255.0, 236.0, 170.0)));
    put(k, [0.0, y, z], [1.7, 1.6, 0.9], &a, [0.0; 3]);
    put(k, [0.0, y, z - 0.5], [1.0, 1.0, 0.2], &l, [0.0; 3]);
    strapped(k, y, 0.7);
}
fn spike(k: &mut Maker) {
    let (a, g) = (swatch(k, tint(130.0, 122.0, 110.0), 0.4), k.head.stands.min(0.4));
    for i in 0..3 { let m = i == 1; k.piece(J::Shoulder(0), Vec3::new(-0.3 + i as f32 * 0.1, 1.3 + g + if m { 0.3 } else { 0.0 }, (i as f32 - 1.0) * 1.0), Vec3::new(0.6, 1.2 + if m { 0.5 } else { 0.0 }, 0.6), &a, Set { taper: [2.4; 2], rot: [0.0, 0.0, 0.3], ..Set::default() }); }
    hoop(k, super::sheet::On::Arm(0), 0.0, 1.7, &|_| g + 0.1, tint(92.0, 84.0, 74.0), BAND);
}

// ------------------------------------------------------------------------------------------------- what is painted on a face
/// What is laid on somebody's face, under the hair: war paint, a clan's marks, kohl, soot, what is bought in a jar.
pub fn paints(p: &PersonLook) -> Vec<(super::mien::Paint, Tint)> {
    let mut out: Vec<(super::mien::Paint, Tint)> = vec![];
    if p.cond.age < 14.0 { return out; }
    let r = |i: i32| roll(p, i);
    let g = p.outfit.get(Slot::Face).filter(|g| g.def().form == Form::Makeup);
    let odd = p.seed % 2 == 1;
    let c = Custom::of(p.outfit.custom);
    match c {
        Custom::Grau => if r(4) < 0.2 && p.outfit.means < 2 { out.push((soot, tint(52.0, 44.0, 44.0))) },
        Custom::Deep => if r(4) < 0.3 && p.outfit.means < 3 { out.push((soot, tint(52.0, 44.0, 44.0))) },
        Custom::Ossu => if r(2) < 0.6 || g.is_some() { out.push((kohl, tint(44.0, 30.0, 34.0))) },
        Custom::Yuki => if r(3) < 0.22 { out.push((clan, tint(58.0, 92.0, 140.0))) },
        Custom::Wild => if r(5) < 0.55 { out.push((dots, tint(226.0, 214.0, 176.0))) },
        Custom::Salt => if r(1) < 0.3 { out.push((if r(2) < 0.5 { band } else { streak }, tint(44.0, 38.0, 40.0))) },
        Custom::Kuro => if r(2) < 0.35 { out.push((circuit, if odd { CYAN } else { PINK })) },
        Custom::Elder => if r(1) < 0.7 { out.push((rune, if odd { RUNE } else { tint(90.0, 200.0, 160.0) })) },
        _ => {}
    }
    // (and what somebody bought in a jar, laid on the lids and the cheeks: in its own colour)
    if let Some(g) = g.filter(|_| c != Custom::Ossu) { out.push((jar, of(g.a))); }
    out
}
type Lay<'a> = &'a mut dyn FnMut(f32, f32, Tint, f32);
fn clan(l: Lay, _: &Features, c: Tint) {
    for q in [-1.0f32, 1.0] { for i in 0..2 { for v in 0..8 { for y in 0..2 { l(32.0 + q * (18 + v) as f32 - if q < 0.0 { 1.0 } else { 0.0 }, (57 + i * 3 + y - (v >> 2)) as f32, c, 0.6); } } } }
}
fn dots(l: Lay, f: &Features, c: Tint) {
    for q in [-1.0f32, 1.0] { for i in 0..4 { let (x, y) = (32.0 + q * (10 + i * 5) as f32, (f.top - 8.0 - (i as f32 - 1.5).abs() * 1.4).round()); for a in 0..2 { for b in 0..2 { l(x + a as f32, y + b as f32, c, 0.9); } } } }
}
fn band(l: Lay, f: &Features, c: Tint) {
    let y0 = (f.top - 3.0).round() as i32;
    for y in y0..y0 + 15 { for x in 0..64 { if noise(x >> 1, y >> 1, 77) < 0.9 { l(x as f32, y as f32, c, 0.5 - if y > y0 + 10 { 0.2 } else { 0.0 }); } } }
}
fn streak(l: Lay, f: &Features, c: Tint) {
    let y0 = (f.foot - 1.0).round() as i32;
    for q in [-1.0f32, 1.0] { for i in 0..3 { for y in y0..(y0 + 8 - i).min(63) { let x = 32.0 + q * (13 + i * 4) as f32; l(x, y as f32, c, 0.7); l(x + 1.0, y as f32, c, 0.7); } } }
}
fn circuit(l: Lay, f: &Features, c: Tint) {
    let x = |v: i32| (32 + v) as f32;
    let top = (f.top - 6.0).round() as i32;
    for y in top..60 { l(x(27), y as f32, c, 0.9); }
    for v in 21..27 { l(x(v), 58.0, c, 0.9); l(x(v), (top + 2) as f32, c, 0.9); }
    for (a, b) in [(20, 57), (21, 57), (20, 58), (20, top + 1), (21, top + 1), (20, top + 2)] { l(x(a), b as f32, c, 1.0); }
}
fn rune(l: Lay, f: &Features, c: Tint) {
    const R: [&[u8; 6]; 6] = [b"..XX..", b".X..X.", b"X.XX.X", b".X..X.", b"..XX..", b"..XX.."];
    let up = (f.top - 15.0).max(16.0).round();
    for (y, r) in R.iter().enumerate() { for (x, q) in r.iter().enumerate() { if *q == b'X' { l(29.0 + x as f32, up + y as f32, c, 0.95); } } }
    for q in [-1.0f32, 1.0] { for i in 0..5 { l(32.0 + q * 24.0, (54 + i) as f32, c, 0.8); l(32.0 + q * (22 - (i >> 1)) as f32, (55 + i) as f32, c, 0.5); } }
}
fn kohl(l: Lay, f: &Features, c: Tint) {
    let (x0, y0) = (f.gap + f.w as f32 - 2.0, f.foot - 1.0);
    for q in [-1.0f32, 1.0] { for i in 0..9 { let (x, y) = (32.0 + q * (x0 + i as f32) - if q < 0.0 { 1.0 } else { 0.0 }, (y0 - (i >> 1) as f32).round()); l(x, y, c, 0.7); l(x, y + 1.0, c, 0.4); } }
}
fn soot(l: Lay, f: &Features, c: Tint) {
    let (x0, y0) = (if f.w % 2 == 1 { 6 } else { 44 }, (f.foot - 9.0) as i32);
    for y in 0..10 { for x in 0..15 { if noise(x >> 1, y >> 1, f.w * 3 + 5) < 0.62 && ((x as f32 - 7.0) / 7.0).hypot((y as f32 - 5.0) / 5.0) < 1.0 { l((x0 + x) as f32, (y0 + y) as f32, c, 0.3); } } }
}
fn jar(l: Lay, f: &Features, c: Tint) {
    // on the lids, and blown out past them; a little of it high on the cheeks
    for q in [-1.0f32, 1.0] {
        let (a, w) = (f.gap, f.w as f32);
        for y in 0..5 { for x in 0..(w as i32 + 5) { let (x, y) = (x as f32, y as f32); if x > w + 4.0 - y { continue; } l((32.0 + q * (a + x) - if q < 0.0 { 1.0 } else { 0.0 }).round(), (f.top - f.bar - 1.0 + y - x * 0.1).round(), c, 0.42 - y * 0.05); } }
        for y in 0..3 { for x in 0..7 { l((32.0 + q * (a + w * 0.5 + x as f32) - if q < 0.0 { 1.0 } else { 0.0 }).round(), (f.foot + 1.0 + y as f32).round(), c, 0.16); } }
    }
}
