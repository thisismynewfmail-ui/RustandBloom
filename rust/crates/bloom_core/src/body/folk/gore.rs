//! What has been done to somebody, as one sees it on them: wounds and scars, the holes they left in what was worn there, blood that has soaked in and dried, linen wound round it, and what
//! is left of an arm or a leg that is gone.
//!
//! Where a wound is goes by a layout of its own (`paint::unwrap`), and is written down in that: it is older than these bodies, and every scar in every world is noted in it. Here it is
//! found again on the sheet somebody is painted on ([`place`]), in the same place on the same limb, whatever that is as wide and as long as now; and in the same place on everything that lay
//! over it ([`Laid`]). How each kind of wound looks is a matter of `build::told`, which is the same for all.
//!
//! A limb ends where it was cut. While that is new one sees what a limb is made of: skin, a rim of fat, muscle in its bundles, and the bone, one in an upper arm or a thigh and two below
//! that. Later it has closed over, drawn together and paler than the rest.

use super::dye::*;
use super::maker::*;
use super::rings::*;
use super::sheet::*;
use super::tailor::{hoop, swatch, BAND, Band};
use crate::body::build::{told, Mark, MarkKind, PART_LIST};
use crate::body::mesh::W;
use crate::body::paint::{rows_of, unwrap, Part};
use crate::body::skeleton::B;
use crate::body::wardrobe::Slot;
use crate::color::{Canvas, Rgb};
use glam::Vec3;

const RAW: Tint = tint(150.0, 26.0, 30.0);
const DEEP: Tint = tint(84.0, 12.0, 18.0);
const FAT: Tint = tint(226.0, 190.0, 122.0);
const BONE: Tint = tint(228.0, 218.0, 196.0);
const DRY: Tint = tint(86.0, 22.0, 20.0);
const LINT: Tint = tint(232.0, 224.0, 206.0);

/// How far down a head that is: these have their eyes low down in it, and those they were counted on had them in the middle. What went into an eye is at an eye, and what hit a chin is at the chin.
fn head_row(y: f32) -> f32 {
    const AT: [(f32, f32); 5] = [(0.0, 0.0), (6.6, 5.2), (8.5, 7.0), (10.0, 7.75), (13.0, 8.0)];
    let i = AT.windows(2).position(|w| y <= w[1].0).unwrap_or(AT.len() - 2);
    let (a, b) = (AT[i], AT[i + 1]);
    a.1 + (b.1 - a.1) * (y - a.0) / (b.0 - a.0)
}
/// One square of the old layout on the body as it is now: which part, which of its four sides, from where to where across that (shares of its width), and from which row to which.
struct Cell { on: On, side: usize, across: [f32; 2], rows: [f32; 2] }
fn place(part: Part, x: i32, y: i32) -> Option<Cell> {
    let u = unwrap(part);
    let (f, s) = (u.front as i32, u.side as i32);
    if part == Part::Skirt { return Some(Cell { on: On::Skirt, side: 0, across: [x as f32 / (2 * (f + s)) as f32, (x + 1) as f32 / (2 * (f + s)) as f32], rows: [y as f32, y as f32 + 1.0] }); }
    // (front, left, back, right, from their right in front all the way round: as they have been counted from the beginning)
    let (side, x, w) = if x < f { (Side::Front, x, f) } else if x < f + s { (Side::Left, x - f, s) } else if x < 2 * f + s { (Side::Back, x - f - s, f) } else { (Side::Right, x - 2 * f - s, s) };
    let i = |s: i8| if s > 0 { 1usize } else { 0 };
    let (y0, y1) = (y as f32, y as f32 + 1.0);
    let (on, rows) = match part {
        Part::Torso => (On::Trunk, [trunk_row(y0), trunk_row(y1)]),
        Part::Leg(s) => (On::Leg(i(s)), [leg_row(y0), leg_row(y1)]),
        Part::Arm(s) => (On::Arm(i(s)), [arm_row(y0), arm_row(y1)]),
        Part::Hand(s) => (On::Arm(i(s)), [WRIST + y0 / 6.0 * (12.0 - WRIST), WRIST + y1 / 6.0 * (12.0 - WRIST)]),
        Part::Foot(s) => (On::Leg(i(s)), [10.8 + y0 * 0.24, 10.8 + y1 * 0.24]),
        Part::Head => (On::Head, [head_row(y0), head_row(y1)]),
        Part::Neck => (On::Head, [8.0 + y0 / 4.0, 8.0 + y1 / 4.0]),
        Part::Skirt => return None,
    };
    Some(Cell { on, side: side.i(), across: [x as f32 / w as f32, (x + 1) as f32 / w as f32], rows })
}

/// Something of that part that is painted on the sheet: its four sides, and which rows of the part that is.
#[derive(Clone, Copy)]
struct Field { on: On, sides: [Option<Rect>; 4], rows: [f32; 2] }
impl Field {
    /// The texels of it that lie in that square.
    fn texels(&self, c: &Cell, mut f: impl FnMut(i32, i32)) {
        if c.on != self.on { return; }
        let (a, b) = (c.rows[0].max(self.rows[0]), c.rows[1].min(self.rows[1]));
        let Some(r) = self.sides[c.side] else { return };
        if b <= a { return; }
        let u = U as f32;
        let per = r[3] / (self.rows[1] - self.rows[0]).max(1e-3);
        let (y0, y1) = (((r[1] + (a - self.rows[0]) * per) * u).round() as i32, ((r[1] + (b - self.rows[0]) * per) * u).round() as i32);
        let mut put = |p: f32, q: f32| {
            let (x0, x1) = ((p * u).round() as i32, (q * u).round() as i32);
            for y in y0..y1.max(y0 + 1) { for x in x0.min(x1)..x1.max(x0).max(x0.min(x1) + 1) { f(x, y) } }
        };
        if self.on == On::Skirt {
            // (that is one strip: it begins in the middle of what is before them, and runs the other way; `tailor::skirt`)
            let x = |v: f32| r[0] + (8.0 / 24.0 - v).rem_euclid(1.0) * r[2];
            let (p, q) = (x(c.across[1]), x(c.across[0]));
            if q > p { put(p, q) } else { put(p, r[0] + r[2]) }
        } else {
            put(r[0] + c.across[0] * r[2], r[0] + c.across[1] * r[2]);
        }
    }
}
fn sides(p: &Plot, over: bool) -> [Option<Rect>; 4] {
    let f = p.faces(over);
    [f[0], f[1], f[2], f[3]]
}
/// The skin of all of them.
fn skin(k: &Maker) -> Vec<Field> {
    let p = &k.s.plots;
    let mut v = vec![Field { on: On::Trunk, sides: sides(&p.body, false), rows: [0.0, 12.0] }, Field { on: On::Head, sides: sides(&p.head, false), rows: [0.0, 8.0] }];
    for s in 0..2 { v.push(Field { on: On::Arm(s), sides: sides(&p.arms[s], false), rows: [0.0, 12.0] }); v.push(Field { on: On::Leg(s), sides: sides(&p.legs[s], false), rows: [0.0, 12.0] }); }
    v.extend(k.s.laid.iter().filter(|l| l.slot == Slot::Neck).map(|l| Field { on: l.on, sides: l.sides, rows: l.rows }));
    v
}
/// And of whatever is worn over it: on that slot, or all of it.
fn worn(k: &Maker, slot: Option<Slot>) -> Vec<Field> {
    k.s.laid.iter().filter(|l| l.slot != Slot::Neck && slot.is_none_or(|s| s == l.slot)).map(|l| Field { on: l.on, sides: l.sides, rows: l.rows }).collect()
}

fn stamp(s: &mut Sheet, on: &[Field], m: &Mark, cloth: bool) {
    let part = PART_LIST[m.part as usize % PART_LIST.len()];
    told(m, cloth, &mut |x, y, what| {
        let Some(c) = place(part, x, y) else { return };
        for f in on {
            f.texels(&c, |x, y| match what { Some((col, a)) => s.tint(x, y, of(col), a), None => s.put(x, y, Tint::ZERO, 0) });
        }
    });
}

/// What has healed, and whatever has been pricked into them: it belongs to the skin, and lies under what is worn next to it.
pub fn scars(k: &mut Maker) {
    let on = skin(k);
    for m in k.look.marks.iter().filter(|m| m.heal >= 1.0) { stamp(&mut k.s, &on, m, false); }
}
/// What has not, over that; and the linen that is wound round it.
pub fn wounds(k: &mut Maker) {
    let on = skin(k);
    for m in k.look.marks.iter().filter(|m| m.heal < 1.0) {
        if m.kind == MarkKind::Bandage { continue; }
        stamp(&mut k.s, &on, m, false);
        run(k, &on, m, 1.0);
    }
    for m in k.look.marks.iter().filter(|m| m.kind == MarkKind::Bandage && m.heal < 1.0) { bind(k, m); }
}
fn bleeds(m: &Mark) -> bool {
    matches!(m.kind, MarkKind::Bullet | MarkKind::Slash | MarkKind::Pellets | MarkKind::Exit | MarkKind::Bite)
}
/// Out of a bad one it runs, a while: down whatever it is on.
fn run(k: &mut Maker, on: &[Field], m: &Mark, much: f32) {
    if !bleeds(m) || m.heal > 0.15 || m.size < 1.5 { return; }
    let part = PART_LIST[m.part as usize % PART_LIST.len()];
    let (w, n) = (unwrap(part).width() as i32, ((m.size - 0.8) * 1.4).clamp(1.0, 4.0) as i32);
    for i in 0..n {
        let q = |j: i32| noise(i, j, m.seed as i32 & 0xFFFF);
        let (mut x, long) = (m.x as i32 + ((q(1) - 0.5) * m.size * 1.6) as i32, (2.0 + q(2) * m.size * 4.5) as i32);
        for y in 0..long {
            if noise(x, y, 5 + i) < 0.12 { x += if q(3) < 0.5 { 1 } else { -1 }; }
            let y = m.y as i32 + m.size as i32 / 2 + y;
            if y >= rows_of(part) { break; }
            let Some(c) = place(part, x.rem_euclid(w), y) else { break };
            let s = &mut k.s;
            // (a runnel is a thread of it, no wider than a texel)
            for f in on { let mut first = true; f.texels(&c, |x, y| { if first { s.tint(x, y, DEEP, 0.78 * much * (1.0 - m.heal * 3.0)); } first = false; }); }
        }
    }
}

/// What all that did to their clothes: holes that stay, what soaked through and what has dried in.
pub fn clothes(k: &mut Maker) {
    let all = worn(k, None);
    // what is still open comes through whatever is over it
    for m in k.look.marks.iter().filter(|m| bleeds(m) && m.heal <= 0.28) {
        let part = PART_LIST[m.part as usize % PART_LIST.len()];
        let r = m.size.max(0.5);
        let far = (r * 1.7 + 1.0) as i32;
        let w = unwrap(part).width() as i32;
        for dy in -far..=far { for dx in -far..=far {
            let (d, n) = (((dx * dx + dy * dy) as f32).sqrt(), noise(dx, dy, m.seed as i32 & 0xFFFF));
            if !(d < r * (0.7 + 0.9 * n) || dy > 0 && dx.abs() <= 1 && d < r * 1.7 && n < 0.6) { continue; }
            let y = m.y as i32 + dy;
            if y < 0 || y >= rows_of(part) { continue; }
            let Some(c) = place(part, (m.x as i32 + dx).rem_euclid(w), y) else { continue };
            let s = &mut k.s;
            for f in &all { f.texels(&c, |x, y| s.tint(x, y, tint(94.0, 15.0, 20.0), 0.66 * (1.0 - m.heal * 3.0).max(0.2))); }
        } }
        run(k, &all, m, 0.8);
    }
    let p = k.look;
    for g in &p.outfit.items {
        let slot = g.slot();
        if p.shown(slot).is_none() || g.blood <= 0.01 && g.torn.is_empty() { continue; }
        let on = worn(k, Some(slot));
        let seed = (g.seed % 9973) as i32;
        if g.blood > 0.01 {
            // in patches, and more of it low down, where it stood
            let s = &mut k.s;
            for f in &on { for r in f.sides.iter().flatten() {
                Sheet::flat(*r, Side::Front, &mut |t: Tx| {
                    let n = patch(t.sx + seed, t.sy, seed + 0xB1, 3, 4) * 0.5 + 0.5;
                    if n < g.blood * (0.7 + 0.2 * t.fy as f32 / t.fh.max(1) as f32) { s.tint(t.x, t.y, if patch(t.sx, t.sy, seed + 9, 2, 2) > 0.2 { DRY } else { ramp(DRY, -0.24) }, 0.72); }
                });
            } }
        }
        // (how much of it has been washed out; the hole stays)
        let wet = (0.30 + g.blood * 3.0).min(1.0);
        for m in &g.torn { stamp(&mut k.s, &on, &Mark { heal: 1.0 - wet, ..*m }, true); }
    }
}

/// Linen, wound round it and round again, and what has come through.
fn bind(k: &mut Maker, m: &Mark) {
    let part = PART_LIST[m.part as usize % PART_LIST.len()];
    let Some(c) = place(part, (m.x as i32).rem_euclid(unwrap(part).width() as i32), (m.y as i32).clamp(0, rows_of(part) - 1)) else { return };
    let (mid, half) = ((c.rows[0] + c.rows[1]) * 0.5, (0.55 + m.size * 0.24).min(1.5));
    let (seed, fresh) = (m.seed as i32 & 0xFFFF, 1.0 - m.heal);
    // where on the strip it is that something comes through: that is an ordinary box's, a part's right side first
    let at = match c.side { 0 => 2, 1 => 8, 2 => 14, _ => 8 } + (c.across[0] * 4.0) as i32;
    let r = m.size * (0.7 + 0.5 * fresh);
    let paint = |t: &Tx| -> Option<Option<Tint>> {
        let turn = (t.fy + (t.fx >> 2)).rem_euclid(3);
        let l = ramp(LINT, if turn == 0 { -0.17 } else { patch(t.fx, t.fy, seed, 2, 1) * 0.05 });
        let d = (((t.fx - at) as f32) * 0.8).hypot((t.fy as f32 - t.fh as f32 * 0.5) * 1.2);
        Some(Some(if d < r * (0.6 + 0.6 * noise(t.fx, t.fy, seed)) { mix(l, tint(146.0, 36.0, 32.0), 0.8 * (0.35 + 0.65 * fresh)) } else { l }))
    };
    let key = format!("bind{}", m.seed);
    let band = Band { lively: 0.0, key: &key, f: Some(&paint), ..BAND };
    match c.on {
        On::Head if mid > 8.0 => super::tailor::neck_ring(k, -0.5, 0.9, 0.1, LINT, 0.0, band),
        On::Head => {
            // round the brow, over the ears; and if it is an eye, or a cheek, once more across that
            let (w, v) = (k.m().head_w, k.head.volume);
            let Some(q) = k.s.rect(16.0, 1.5) else { return };
            k.s.fill(q, |t| paint(&Tx { fx: t.fx / 2, ..*t }).flatten());
            let f: Faces = [Some([q[0], q[1], 4.0, q[3]]), Some([q[0] + 4.0, q[1], 4.0, q[3]]), Some([q[0] + 8.0, q[1], 4.0, q[3]]), Some([q[0] + 12.0, q[1], 4.0, q[3]]), Some([q[0], q[1], 4.0, 0.5]), Some([q[0], q[1], 4.0, 0.5])];
            let ring = |i: f32, y: f32| Ring::new(i, y, w + 0.5 + v * 0.92, -4.3 - v * 1.1, 4.25 + v * 0.95, J::Head.w());
            k.loft(&Loft { top: true, bottom: true, ..Loft::new(J::Head, &[ring(0.0, 6.5), ring(1.0, 5.1)], Skin::Faces(f)) });
            if c.side == Side::Front.i() && mid > 3.0 {
                let s = if c.across[0] < 0.5 { 1.0 } else { -1.0 };
                k.piece(J::Head, Vec3::new(s * w * 0.27, 3.6, -4.2), Vec3::new(w * 0.56, 2.4, 0.34), &[f[1]; 6], Set { rot: [0.0, 0.0, s * -0.5], ..Set::default() });
            }
        }
        On::Skirt => {}
        on => {
            let top = match on { On::Trunk => 12.0, On::Arm(_) => 12.0, _ => 11.2 };
            hoop(k, on, (mid - half).max(0.05), (mid + half).min(top), &|_| 0.1, LINT, band);
        }
    }
}

// ------------------------------------------------------------------------------------------------- what is left
/// The end of every limb that is not there any more.
pub fn stumps(k: &mut Maker) {
    for b in k.look.severed.clone() {
        let s = |l: B| if b == l { 0usize } else { 1 };
        match b {
            B::ClavL | B::ClavR => socket(k, s(B::ClavL)),
            B::UArmL | B::UArmR => socket(k, s(B::UArmL)),
            B::FArmL | B::FArmR => end(k, On::Arm(s(B::FArmL)), 6.0, 1),
            B::HandL | B::HandR => end(k, On::Arm(s(B::HandL)), WRIST, 2),
            B::ThighL | B::ThighR => end(k, On::Leg(s(B::ThighL)), 0.5, 1),
            B::ShinL | B::ShinR => end(k, On::Leg(s(B::ShinL)), 6.0, 1),
            B::FootL | B::FootR => end(k, On::Leg(s(B::FootL)), 11.2, 2),
            B::Neck | B::Head => neck(k, b == B::Neck),
            _ => {}
        }
    }
}
/// And the end of the piece that has come off, looking up at where it was.
pub fn torn(k: &mut Maker, cut: B) {
    let s = matches!(cut, B::ClavR | B::UArmR | B::FArmR | B::HandR | B::ThighR | B::ShinR | B::FootR) as usize;
    let (on, row, bones) = match cut {
        B::ClavL | B::ClavR | B::UArmL | B::UArmR => (On::Arm(s), 0.5, 1),
        B::FArmL | B::FArmR => (On::Arm(s), 6.0, 2),
        B::HandL | B::HandR => (On::Arm(s), WRIST, 2),
        B::ThighL | B::ThighR => (On::Leg(s), 0.5, 1),
        B::ShinL | B::ShinR => (On::Leg(s), 6.0, 2),
        B::FootL | B::FootR => (On::Leg(s), 11.2, 2),
        _ => return,
    };
    let (prof, j) = super::tailor::rings_of(k, on);
    let q = prof.at(row);
    let (at, size, w) = (Vec3::new(q.x, q.y, (q.f + q.b) * 0.5), [q.w, q.b - q.f], W::one(cut));
    let seed = k.seed + row as i32 * 11 + s as i32;
    let f = across(k, bones, seed);
    let set = Set { w: Some(w), ..Set::default() };
    k.piece(j, at + Vec3::Y * 0.08, Vec3::new(size[0] + 0.04, 0.3, size[1] + 0.04), &f, set);
    let (b, raw) = (swatch(k, BONE, 0.3), swatch(k, RAW, 0.5));
    for i in 0..bones {
        let x = if bones == 1 { 0.0 } else { (i as f32 - 0.5) * size[0] * 0.42 };
        let long = 0.3 + noise(i as i32, 1, seed) * 0.7;
        k.piece(j, at + Vec3::new(x, 0.2 + long * 0.5, 0.06), Vec3::new(size[0].min(3.4) * if bones == 1 { 0.2 } else { 0.14 }, long, size[1].min(3.4) * 0.2), &b, Set { taper: [1.6, 1.4], ..set });
    }
    for i in 0..5 {
        let q = |j: i32| noise(i, j, seed + 5);
        let (a, long) = (i as f32 / 5.0 * std::f32::consts::TAU + q(1), 0.4 + q(2) * 0.8);
        k.piece(j, at + Vec3::new(a.sin() * size[0] * 0.42, long * 0.4, -a.cos() * size[1] * 0.42), Vec3::new(0.5 + q(3) * 0.5, long, 0.34), &raw, Set { rot: [q(4) * 0.6 - 0.3, a, q(5) * 0.6 - 0.3], ..set });
    }
    // (what it was cut through is red for a while on this side of it as well)
    let all: Vec<Field> = skin(k).into_iter().chain(worn(k, None)).collect();
    let sh = &mut k.s;
    for f in all.iter().filter(|f| f.on == on) {
        for r in f.sides.iter().flatten() {
            let per = r[3] / (f.rows[1] - f.rows[0]).max(1e-3);
            Sheet::flat(*r, Side::Front, &mut |t: Tx| {
                let far = f.rows[0] + (t.fy as f32 + 0.5) / U as f32 / per - row;
                if (0.0..2.6).contains(&far) && noise(t.x, t.y >> 1, seed) < 1.1 - far * 0.45 { sh.tint(t.x, t.y, if far < 0.7 { DEEP } else { tint(120.0, 18.0, 24.0) }, 0.85); }
            });
        }
    }
}
/// How new it is, 1 just now .. 0 long closed: as new as the newest wound that is written down for it.
fn how_new(k: &Maker, parts: &[Part]) -> f32 {
    k.look.marks.iter().filter(|m| bleeds(m) || matches!(m.kind, MarkKind::Suture | MarkKind::Bandage | MarkKind::Burn | MarkKind::Scorch)).filter(|m| parts.contains(&PART_LIST[m.part as usize % PART_LIST.len()])).map(|m| 1.0 - m.heal).fold(0.0, f32::max)
}
/// A limb cut across: skin, a rim of fat, muscle in bundles round so many bones, and what is in those.
fn across(k: &mut Maker, bones: usize, seed: i32) -> Faces {
    let skin = k.skin;
    let Some(r) = k.s.region(6.0, 0.5, 6.0) else { return swatch(k, RAW, 0.5) };
    k.s.paint(&r.faces, |t| {
        if !t.side.end() { return Some(mix(ramp(skin, -0.1), RAW, if t.fy == 0 { 0.35 } else { 0.8 })); }
        let (x, y) = (t.fx as f32 - 5.5, t.fy as f32 - 5.5);
        let edge = 5.5 - x.abs().max(y.abs());
        let d = (0..bones).map(|i| { let c = if bones == 1 { 0.0 } else { i as f32 * 5.0 - 2.5 }; (x - c).hypot(y - 0.4) * if i == 1 { 1.25 } else { 1.0 } }).fold(9.0, f32::min);
        Some(if edge < 0.6 { mix(skin, RAW, 0.62) } else if d < 0.9 { DEEP } else if d < 2.1 { ramp(BONE, patch(t.fx, t.fy, seed, 1, 1) * 0.1 - 0.04) } else if edge < 1.6 && noise(t.fx, t.fy, seed + 1) < 0.8 { mix(FAT, RAW, 0.28) } else {
            // (each bundle of it in a sheath, a little paler)
            let n = patch(t.fx + 3, t.fy, seed + 2, 3, 3);
            if (t.fx + (seed & 3)) % 4 == 0 || (t.fy + (seed >> 2 & 3)) % 4 == 0 { mix(RAW, tint(206.0, 120.0, 110.0), 0.45) } else { ramp(RAW, n * 0.24 - 0.12) }
        })
    });
    r.faces
}
fn end(k: &mut Maker, on: On, row: f32, bones: usize) {
    let (prof, j) = super::tailor::rings_of(k, on);
    let q = prof.at(row);
    let s = match on { On::Arm(s) | On::Leg(s) => s, _ => 0 };
    let side = if s == 1 { 1 } else { -1 };
    let new = how_new(k, &match on { On::Arm(_) => [Part::Arm(side), Part::Hand(side)], _ => [Part::Leg(side), Part::Foot(side)] });
    // (it hangs on what is left)
    let up = match (on, row) { (On::Arm(_), r) if r > 7.0 => J::Elbow(s), (On::Arm(_), _) => J::Shoulder(s), (_, r) if r > 7.0 => J::Knee(s), (_, r) if r > 1.0 => J::Hip(s), _ => J::Hips };
    let (w, d, mid) = (q.w, q.b - q.f, (q.f + q.b) * 0.5);
    let seed = k.seed + row as i32 * 7 + s as i32;
    cap(k, j, Vec3::new(q.x, q.y, mid), [w, d], up.w(), new, bones, seed);
    if new > 0.35 {
        // what came out of it is on whatever is left there: on the skin, and on what is over that
        let all: Vec<Field> = skin(k).into_iter().chain(worn(k, None)).collect();
        let sh = &mut k.s;
        for f in all.iter().filter(|f| f.on == on) {
            for r in f.sides.iter().flatten() {
                let per = r[3] / (f.rows[1] - f.rows[0]).max(1e-3);
                Sheet::flat(*r, Side::Front, &mut |t: Tx| {
                    let at = f.rows[0] + (t.fy as f32 + 0.5) / U as f32 / per;
                    let far = row - at;
                    if (0.0..3.0).contains(&far) && noise(t.x, t.y >> 1, seed) < (1.1 - far * 0.42) * new { sh.tint(t.x, t.y, if far < 0.7 { DEEP } else { tint(120.0, 18.0, 24.0) }, 0.85); }
                });
            }
        }
    }
}
/// The end itself, facing down from a place on `on`: `size` across and deep.
#[allow(clippy::too_many_arguments)]
fn cap(k: &mut Maker, on: J, at: Vec3, size: [f32; 2], w: W, new: f32, bones: usize, seed: i32) {
    let set = Set { w: Some(w), ..Set::default() };
    if new < 0.3 {
        // closed over: drawn in, paler, a seam across it
        let (skin, pale) = (k.skin, mix(k.skin, tint(240.0, 214.0, 206.0), 0.5));
        let f = super::tailor::tile(k, size[0].min(5.0), 0.9, size[1].min(5.0), skin, 0.05, Some(&|t| Some(Some(if t.side == Side::Bottom { if t.fy == t.fh / 2 { mix(skin, tint(178.0, 96.0, 92.0), 0.6) } else if (t.fx + t.fy) % 3 == 0 { ramp(pale, -0.08) } else { pale } } else { mix(skin, pale, 0.3 + 0.3 * t.fy as f32) }))));
        k.piece(on, at - Vec3::Y * 0.42, Vec3::new(size[0], 0.9, size[1]), &f, Set { taper: [0.66, 0.7], ..set });
        return;
    }
    let f = across(k, bones, seed);
    k.piece(on, at - Vec3::Y * 0.08, Vec3::new(size[0] + 0.06, 0.3, size[1] + 0.06), &f, Set { taper: [0.94; 2], ..set });
    // the bone, splintered, and what still hangs from the edge of it
    let (b, raw, sk) = (swatch(k, BONE, 0.3), swatch(k, RAW, 0.5), k.skin);
    let sk = swatch(k, mix(sk, RAW, 0.3), 0.1);
    for i in 0..bones {
        let x = if bones == 1 { 0.0 } else { (i as f32 - 0.5) * size[0] * 0.42 };
        let long = 0.4 + noise(i as i32, 1, seed) * 0.8;
        k.piece(on, at + Vec3::new(x, -0.2 - long * 0.5, 0.06), Vec3::new(size[0].min(3.4) * if bones == 1 { 0.3 } else { 0.2 }, long, size[1].min(3.4) * 0.26), &b, Set { taper: [0.5, 0.7], shear: [(noise(i as i32, 2, seed) - 0.5) * 0.3, 0.0], ..set });
    }
    for i in 0..6 {
        let q = |j: i32| noise(i, j, seed + 3);
        let (a, long) = (i as f32 / 6.0 * std::f32::consts::TAU + q(1), 0.5 + q(2) * 1.1);
        let (x, z) = ((a.sin() * 1.3).clamp(-1.0, 1.0) * size[0] * 0.44, (-a.cos() * 1.3).clamp(-1.0, 1.0) * size[1] * 0.44);
        k.piece(on, at + Vec3::new(x, -long * 0.5, z), Vec3::new(0.5 + q(3) * 0.5, long, 0.34), if i % 2 == 0 { &sk } else { &raw }, Set { rot: [q(4) * 0.5 - 0.25, a, q(5) * 0.6 - 0.3], taper: [0.4, 0.8], ..set });
    }
}
/// A whole arm: what is left is the place it hung from.
fn socket(k: &mut Maker, s: usize) {
    let m = k.m().clone();
    let side = if s == 1 { 1 } else { -1 };
    let new = how_new(k, &[Part::Arm(side), Part::Hand(side)]);
    // (it lies on whatever is worn there: a sleeve ends where the arm does)
    let (x, y) = (way(s) * (m.chest_w * 0.5 + k.head.stands.min(0.5)), m.chest_h - 1.75);
    if new > 0.35 {
        let all: Vec<Field> = skin(k).into_iter().chain(worn(k, None)).collect();
        let (sh, seed) = (&mut k.s, k.seed + 90);
        for f in all.iter().filter(|f| f.on == On::Trunk) {
            for (i, r) in f.sides.iter().enumerate() {
                let Some(r) = r else { continue };
                let per = r[3] / (f.rows[1] - f.rows[0]).max(1e-3);
                Sheet::flat(*r, Side::Front, &mut |t: Tx| {
                    // (how far from the shoulder it is: all of that side of them is near it, and an edge of what is before and behind)
                    let x = (t.fx as f32 + 0.5) / t.fw as f32;
                    let aside = match (i, s) { (0, 1) | (2, 0) => 0.0, (0, 0) | (2, 1) => 9.0, (1, 1) | (3, 0) => x * 8.0, _ => (1.0 - x) * 8.0 };
                    let down = f.rows[0] + (t.fy as f32 + 0.5) / U as f32 / per;
                    let d = aside + (down - 2.4).max(0.0) * 0.55;
                    if noise(t.x, t.y >> 1, seed) < (1.2 - d * 0.5) * new { sh.tint(t.x, t.y, if d < 1.0 { DEEP } else { tint(120.0, 18.0, 24.0) }, 0.85); }
                });
            }
        }
    }
    let set = Set { rot: [0.0, 0.0, way(s) * std::f32::consts::FRAC_PI_2], ..Set::default() };
    let (high, deep) = (m.arm_w * 0.94, m.arm_d * 0.84);
    let seed = k.seed + 31 + s as i32;
    if new < 0.3 {
        let (skin, pale) = (k.skin, mix(k.skin, tint(240.0, 214.0, 206.0), 0.5));
        let f = super::tailor::tile(k, 3.0, 0.7, 3.0, skin, 0.05, Some(&|t| Some(Some(if t.side == Side::Bottom && t.fy == t.fh / 2 { mix(skin, tint(178.0, 96.0, 92.0), 0.6) } else { pale }))));
        k.piece(J::Chest, Vec3::new(x + way(s) * 0.2, y, 0.0), Vec3::new(high, 0.7, deep), &f, Set { taper: [0.6; 2], ..set });
        return;
    }
    let f = across(k, 1, seed);
    k.piece(J::Chest, Vec3::new(x + way(s) * 0.08, y, 0.0), Vec3::new(high, 0.34, deep), &f, set);
    let (b, raw) = (swatch(k, BONE, 0.3), swatch(k, RAW, 0.5));
    k.piece(J::Chest, Vec3::new(x + way(s) * 0.4, y + 0.1, 0.0), Vec3::new(1.0, 0.6, 1.0), &b, Set { taper: [0.7; 2], ..set });
    for i in 0..5 { let q = |j: i32| noise(i, j, seed); let long = 0.7 + q(2); k.piece(J::Chest, Vec3::new(x + way(s) * 0.24, y + 1.2 - i as f32 * 0.5 - long * 0.4, (q(1) - 0.5) * deep), Vec3::new(0.3, long, 0.6), &raw, Set { taper: [0.8, 0.4], rot: [q(3) * 0.4 - 0.2, 0.0, 0.0], ..Set::default() }); }
}
/// Nobody walks about with that; but there are those who are kept.
fn neck(k: &mut Maker, all: bool) {
    let (m, seed) = (k.m().clone(), k.seed + 57);
    let f = across(k, 1, seed);
    let (on, y) = if all { (J::Chest, m.chest_h + 0.04) } else { (J::Neck, m.neck_h + 0.2) };
    let turn = Set { rot: [std::f32::consts::PI, 0.0, 0.0], ..Set::default() };
    k.piece(on, Vec3::new(0.0, y, 0.0), Vec3::new(m.neck_w * 1.02, 0.34, m.neck_w * 0.88), &f, turn);
    let b = swatch(k, BONE, 0.3);
    k.piece(on, Vec3::new(0.0, y + 0.35, m.neck_w * 0.16), Vec3::new(0.9, 0.6, 0.8), &b, Set { taper: [1.2; 2], ..Set::default() });
}

/// A wound on the front of the head, where the living face is painted.
pub fn on_face(c: &mut Canvas, m: &Mark) {
    if m.kind == MarkKind::Bandage { return; }
    let n = c.w as f32 / unwrap(Part::Head).front;
    told(m, false, &mut |x, y, what| {
        let Some((col, a)) = what.filter(|_| (x as f32) < unwrap(Part::Head).front) else { return };
        let at = |v: i32| (v as f32 * n).round() as i32;
        for py in at(y)..at(y + 1) { for px in at(x)..at(x + 1) { c.over(px, py, col, a); } }
    });
}
/// What blood looks like once it has been there a while.
pub fn dried() -> Rgb {
    rgb(DRY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::build::{build, PersonLook};
    use crate::body::wardrobe::*;
    use crate::genome::{Genome, Pheno, Population, HUMAN};
    use crate::rng::Rng;

    fn anyone(male: bool) -> PersonLook {
        PersonLook::reference(Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(11))))
    }
    fn differ(a: &PersonLook, b: &PersonLook) -> usize {
        let (a, b) = (build(a).atlas, build(b).atlas);
        a.px.iter().zip(&b.px).filter(|(a, b)| a != b).count()
    }
    /// Every square of the layout that wounds are written down in is somewhere on the new body, and no two parts of it are in the same place.
    #[test]
    fn every_old_wound_has_its_place() {
        for part in PART_LIST {
            let (w, h) = (unwrap(part).width() as i32, rows_of(part));
            for y in 0..h { for x in 0..w {
                let c = place(part, x, y).expect("there is a place for it");
                assert!(c.across[0] >= 0.0 && c.across[1] <= 1.0 + 1e-4 && c.rows[0] < c.rows[1], "{part:?} {x} {y}");
                assert!(part == Part::Skirt || c.rows[1] <= 12.01, "{part:?} {y}: {:?}", c.rows);
            } }
        }
    }
    /// A shot is seen on the skin, and through the shirt while it is new; the hole in the shirt is the shirt's, and goes with it.
    #[test]
    fn a_shot_is_seen_where_it_went_in() {
        for male in [true, false] {
            let whole = anyone(male);
            for (part, x, y) in [(0u8, 6i16, 6i16), (1, 3, 8), (4, 2, 4), (8, 1, 2), (10, 20, 5)] {
                let m = Mark { part, x, y, kind: MarkKind::Bullet, size: 2.0, heal: 0.0, seed: 9 };
                let mut shot = whole.clone();
                shot.marks.push(m);
                assert!(differ(&whole, &shot) > 4, "{part}: nobody sees it");
            }
            let m = Mark { part: 0, x: 6, y: 6, kind: MarkKind::Bullet, size: 2.0, heal: 0.0, seed: 9 };
            let mut torn = whole.clone();
            torn.outfit.tear(&m);
            let holes = |l: &PersonLook| build(l).atlas.px.iter().filter(|p| p[3] == 0).count();
            assert!(holes(&torn) > holes(&whole), "it went through the shirt");
            torn.outfit.take(Slot::OuterTop);
            let mut bare = whole.clone();
            bare.outfit.take(Slot::OuterTop);
            assert_eq!(differ(&torn, &bare), 0, "and that was the shirt's hole");
        }
    }
    /// Whoever has lost a limb has an end where it was, and nothing beyond it.
    #[test]
    fn a_limb_that_is_gone_is_gone() {
        let whole = anyone(false);
        let all = build(&whole);
        for b in [B::HandL, B::FArmR, B::UArmL, B::FootR, B::ShinL, B::ThighR] {
            for heal in [0.0, 1.0] {
                let mut l = whole.clone();
                l.severed.push(b);
                l.marks.push(Mark { part: match b { B::HandL => 9, B::FArmR => 3, B::UArmL => 4, B::FootR => 6, B::ShinL => 2, _ => 1 }, x: 3, y: 3, kind: MarkKind::Slash, size: 3.0, heal, seed: 4 });
                let m = build(&l);
                assert!(m.body.idx.len() != all.body.idx.len());
                for (w, bs) in m.body.wgt.iter().zip(&m.body.bone) {
                    let gone: f32 = w.iter().zip(bs).filter(|(_, q)| crate::body::build::descends(B::from_index(**q as usize), b)).map(|(w, _)| w).sum();
                    assert!(gone < 0.9, "{b:?}: something still hangs on it");
                }
            }
        }
    }
    /// And nothing that is done to anybody takes away what everybody has on next to their skin.
    #[test]
    fn the_under_layer_stays() {
        for male in [true, false] {
            let mut l = anyone(male);
            l.outfit = Outfit::default();
            let before = build(&l).atlas;
            for i in 0..14 { l.marks.push(Mark { part: 0, x: i * 3, y: 4 + i, kind: MarkKind::Pellets, size: 3.0, heal: 0.0, seed: i as u32 }); }
            let after = build(&l).atlas;
            assert!(after.px.iter().zip(&before.px).all(|(a, b)| b[3] == 0 || a[3] > 0), "there are holes in cloth and none in this");
        }
    }
}
