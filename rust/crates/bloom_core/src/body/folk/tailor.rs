//! The few words clothes are said in.
//!
//! Every garment is a shell over the very rings the body under it is made of, so it goes in at the waist and out at the hip with whoever wears it, fat or thin, child or old; and what makes
//! it the garment it is, a collar's flaps, cuffs, a belt with its buckle, a sash and its knot, lapels, pockets, buttons, is a piece of its own that stands off it.
//!
//! [`shell`] is a garment's cloth over a part of the body, from one row to another. [`hoop`] is a band right round a part: a belt, a cuff. [`on`] is a piece lying on the trunk, before or
//! behind, along its slope, and [`on_limb`] one on an arm or a leg. [`tie`] is what is knotted, with ends that swing; [`neck_ring`] what goes round the neck; [`skirt`] what hangs from the
//! hips, tied to the net that moves it (`body::drape`, `anim::cloth`); and [`tail`] a piece that hangs before or behind by itself.

use super::dye::*;
use super::maker::*;
use super::measure::lerp;
use super::rings::*;
use super::sheet::*;
use super::strand::{keep, Hang};
use crate::body::drape::Drape;
use crate::body::mesh::{V, W};
use crate::body::shape::Shape;
use crate::body::skeleton::B;
use crate::body::wardrobe::Slot;
use glam::{Vec2, Vec3};
use std::rc::Rc;

pub const INK: Tint = tint(33.0, 31.0, 37.0);
pub const IVORY: Tint = tint(238.0, 232.0, 218.0);
pub const HIDE: Tint = tint(84.0, 56.0, 38.0);
pub const BRASS: Tint = tint(208.0, 164.0, 76.0);
pub const STEEL: Tint = tint(168.0, 174.0, 184.0);
pub const GEM: Tint = tint(64.0, 170.0, 128.0);
pub const RUNE: Tint = tint(150.0, 220.0, 244.0);
pub const FUR: Tint = tint(216.0, 204.0, 182.0);

/// A part of the body that something lies over: which rings those are, and what they hang on.
pub fn rings_of(k: &Maker, p: On) -> (Profile, J) {
    match p { On::Trunk | On::Skirt => (k.r.trunk.clone(), J::Hips), On::Arm(s) => (k.r.arms[s].clone(), J::Shoulder(s)), On::Leg(s) => (k.r.legs[s].clone(), J::Hip(s)), On::Head => (k.r.head.clone(), J::Head) }
}

/// Cloth on the sheet, cut for a part: which piece of the sheet, whether it is the layer over the skin, and which row of the part it begins with.
#[derive(Clone, Copy, Debug)]
pub struct Bolt { pub p: Plot, pub over: bool, pub r0: f32 }
impl Bolt {
    /// What lies over the skin in the same place.
    pub fn over(p: Plot) -> Bolt {
        Bolt { p, over: true, r0: 0.0 }
    }
    /// A piece of its own.
    pub fn new(k: &mut Maker, w: f32, h: f32, d: f32, r0: f32) -> Option<Bolt> {
        let o = k.s.region(w, h, d)?;
        let f = o.faces[Side::Right.i()]?;
        Some(Bolt { p: Plot { base: [f[0], f[1] - o.d], over: [f[0], f[1] - o.d], w: o.w, h: o.h, d: o.d }, over: false, r0 })
    }
    /// Paint its sides from one row to another: told the texel, and which row of the part it is, in texels.
    pub fn lay(&self, k: &mut Maker, r0: f32, r1: f32, mut f: impl FnMut(&Tx, i32) -> Option<Tint>) {
        let s = &mut k.s;
        let first = (self.r0 * U as f32) as i32;
        Sheet::band(&self.p, self.over, r0 - self.r0, r1 - self.r0, |t| if let Some(c) = f(&t, t.sy + first) { s.set(t.x, t.y, c) });
    }
    /// And its lid, or its floor.
    pub fn lid(&self, k: &mut Maker, side: Side, mut f: impl FnMut(&Tx) -> Option<Tint>) {
        let s = &mut k.s;
        Sheet::side(&self.p, self.over, side, None, |t| if let Some(c) = f(&t) { s.set(t.x, t.y, c) });
    }
}

/// How a shell or a hoop is made.
#[derive(Clone, Copy)]
pub struct Around<'a> { pub top: bool, pub bottom: bool, pub skip: &'a [Side], pub sh: f32, pub ao: Option<&'a dyn Fn(Side, f32) -> f32> }
pub const AROUND: Around = Around { top: false, bottom: false, skip: &[], sh: 1.0, ao: None };

/// The cloth of a garment over a part, from one row to another; `grow`: how far out it lies at a row, sideways, before, behind, and up.
pub fn shell(k: &mut Maker, slot: Slot, p: On, b: &Bolt, r0: f32, r1: f32, grow: &dyn Fn(f32) -> [f32; 4], o: Around) {
    if r1 <= r0 { return; }
    let (prof, j) = rings_of(k, p);
    let at = b.r0;
    let rings: Vec<Ring> = prof.span(r0, r1).into_iter().map(|q| Ring { r: q.r - at, ..q }).collect();
    let ao = o.ao.map(|f| move |s: Side, q: &Ring| f(s, q.r + at));
    k.loft(&Loft { top: o.top, bottom: o.bottom, skip: o.skip, sh: o.sh, grow: Some(&|q, t| { let g = grow(q.r + at); [g[0], g[1], g[2], g[3] + if o.top && t <= 0.0 { g[0].max(0.0) * 0.6 } else if o.bottom && t >= 1.0 { g[0].max(0.0) * -0.4 } else { 0.0 }] }), ao: ao.as_ref().map(|f| f as &dyn Fn(Side, &Ring) -> f32), ..Loft::new(j, &rings, Skin::Plot(b.p, b.over)) });
    let f = b.p.faces(b.over);
    let side = |s: Side| f[s.i()].filter(|_| !o.skip.contains(&s)).map(|q| [q[0], q[1] + r0 - at, q[2], r1 - r0]);
    k.s.laid.push(Laid { slot, on: p, sides: [side(Side::Right), side(Side::Front), side(Side::Left), side(Side::Back)], rows: [r0, r1] });
}

/// How a strip or a tile is painted, where it is not simply of its colour: told the texel; `Some(None)` leaves it out.
pub type Dye<'a> = Option<&'a dyn Fn(&Tx) -> Option<Option<Tint>>>;

/// A strip of cloth or leather for things that go round: one to a colour and a height, unless it is painted in a way of its own (`key`).
pub fn strip(k: &mut Maker, h: f32, c: Tint, lively: f32, key: &str, f: Dye) -> Faces {
    let h = ((h * U as f32).round() / U as f32).max(0.5);
    let seed = k.seed + 71;
    let name = (rgb(c), (h * 2.0) as i32, crate::rng::hash_str(if f.is_some() { 1 } else { 0 }, key), (lively * 100.0) as i32);
    if let Some(q) = k.strips.get(&name) { return *q; }
    let Some(r) = k.s.rect(8.0, h) else { return k.s.swatch(Hard::new(c)) };
    k.s.fill(r, |t| match f.and_then(|f| f(t)) { Some(q) => q, None => Some(ramp(c, patch(t.fx, t.fy, seed, 2, 2) * lively + if t.fy == 0 { 0.1 } else if t.fy == t.fh - 1 { -0.16 } else { 0.0 })) });
    let q: Faces = [Some([r[0], r[1], 4.0, r[3]]), Some(r), Some([r[0] + 4.0, r[1], 4.0, r[3]]), Some(r), Some([r[0], r[1], 8.0, 0.5]), Some([r[0], r[1] + r[3] - 0.5, 8.0, 0.5])];
    k.strips.insert(name, q);
    q
}

/// What a hoop is like besides its colour.
#[derive(Clone, Copy)]
pub struct Band<'a> { pub lively: f32, pub key: &'a str, pub f: Dye<'a>, pub top: bool, pub bottom: bool, pub skip: &'a [Side], pub sh: f32 }
pub const BAND: Band = Band { lively: 0.1, key: "", f: None, top: true, bottom: true, skip: &[], sh: 1.0 };

/// A band right round a part.
pub fn hoop(k: &mut Maker, p: On, r0: f32, r1: f32, g: &dyn Fn(f32) -> f32, c: Tint, o: Band) {
    let (prof, j) = rings_of(k, p);
    let rings = prof.span(r0, r1);
    let f = strip(k, (rings[0].y - rings[rings.len() - 1].y).abs(), c, o.lively, o.key, o.f);
    k.loft(&Loft { top: o.top, bottom: o.bottom, skip: o.skip, sh: o.sh, grow: Some(&|q, _| { let g = g(q.r); [g, g, g, 0.0] }), ..Loft::new(j, &rings, Skin::Faces(f)) });
}

/// The six sides of a flat piece, painted in one colour's patches, or in a way of its own.
pub fn tile(k: &mut Maker, w: f32, h: f32, t: f32, c: Tint, lively: f32, f: Dye) -> Faces {
    let Some(r) = k.s.region(w, h, t) else { return k.s.swatch(Hard::new(c)) };
    k.tiles += 1;
    let s = k.tiles * 17 + k.seed;
    k.s.paint(&r.faces, |t| match f.and_then(|f| f(t)) {
        Some(q) => q,
        None => Some(ramp(c, patch(t.fx, t.fy, s, 2, 2) * lively + match t.side { Side::Top => 0.12, Side::Bottom => -0.34, _ => if t.fy == 0 { 0.08 } else if t.fy == t.fh - 1 { -0.14 } else { 0.0 } } - if matches!(t.side, Side::Left | Side::Right) { 0.08 } else { 0.0 })),
    });
    r.faces
}
pub fn plain(k: &mut Maker, w: f32, h: f32, t: f32, c: Tint) -> Faces {
    tile(k, w, h, t, c, 0.1, None)
}
/// The same, cut from a garment's own cloth: so much lighter.
pub fn cut_from(k: &mut Maker, cp: &Cloth, w: f32, h: f32, t: f32, light: f32, f: Dye) -> Faces {
    k.tiles += 3;
    let s = k.tiles * 5;
    let cp = cp.clone();
    tile(k, w, h, t, cp.base, 0.1, Some(&|t: &Tx| match f.and_then(|f| f(t)) {
        Some(q) => Some(q),
        None => Some(cp.at(&Tx { sx: t.fx + s, sy: t.fy + 4, ..*t }).map(|c| ramp(c, light + if t.side == Side::Top { 0.0 } else if t.fy == 0 { 0.08 } else if t.fy == t.fh - 1 { -0.14 } else { 0.0 }))),
    }))
}
pub fn swatch(k: &mut Maker, c: Tint, gloss: f32) -> Faces {
    k.s.swatch(Hard { gloss, ..Hard::new(c) })
}

/// How a piece lies on the trunk.
#[derive(Clone, Copy)]
pub struct Lie { pub g: f32, pub back: bool, pub tilt: f32, pub dy: f32, pub taper: [f32; 2], pub sh: f32 }
pub const LIE: Lie = Lie { g: 0.0, back: false, tilt: 0.0, dy: 0.0, taper: [1.0; 2], sh: 1.0 };
/// A piece on the trunk: across to their right, the row of its middle, its size; `g`: how far off the body. It lies along the slope there.
#[allow(clippy::too_many_arguments)]
pub fn on(k: &mut Maker, x: f32, r: f32, w: f32, h: f32, t: f32, f: &Faces, o: Lie) {
    let p = &k.r.trunk;
    let q = |v: f32| p.at(v.clamp(0.0, 12.0));
    let per = (q(r - 0.5).y - q(r + 0.5).y).max(0.3);
    let d = h / per * 0.42;
    let (a, b, m) = (q(r - d), q(r + d), q(r));
    let z = |e: &Ring| if o.back { e.b } else { e.f };
    let turn = (z(&a) - z(&b)).atan2((a.y - b.y).max(0.05)).clamp(-0.8, 0.8);
    let n = if o.back { 1.0 } else { -1.0 };
    let out = o.g + t * 0.5;
    k.piece(J::Hips, Vec3::new(x, (a.y + b.y) * 0.5 - n * turn.sin() * out + o.dy, (z(&a) + z(&b)) * 0.5 + n * turn.cos() * out), Vec3::new(w, h, t), f, Set { rot: [turn, 0.0, o.tilt.to_radians()], w: Some(m.on), sh: o.sh, taper: o.taper, ..Set::default() });
}
/// How a piece lies on a limb: on its outer side (1), its inner (-1), or before it (0), or behind.
#[derive(Clone, Copy)]
pub struct Stuck { pub g: f32, pub side: f32, pub x: f32, pub z: f32, pub back: bool, pub rot: [f32; 3] }
pub const STUCK: Stuck = Stuck { g: 0.0, side: 1.0, x: 0.0, z: 0.0, back: false, rot: [0.0; 3] };
#[allow(clippy::too_many_arguments)]
pub fn on_limb(k: &mut Maker, p: On, r: f32, w: f32, h: f32, t: f32, f: &Faces, o: Stuck) {
    let (prof, j) = rings_of(k, p);
    let s = match p { On::Arm(s) | On::Leg(s) => way(s), _ => 1.0 };
    let (q, g) = (prof.at(r), o.g + t * 0.5);
    let set = Set { w: Some(q.on), rot: o.rot, ..Set::default() };
    if o.side != 0.0 {
        k.piece(j, Vec3::new(q.x + s * o.side * (q.w * 0.5 + g), q.y, (q.f + q.b) * 0.5 + o.z), Vec3::new(t, h, w), f, set);
    } else {
        k.piece(j, Vec3::new(q.x + o.x * s, q.y, if o.back { q.b + g } else { q.f - g }), Vec3::new(w, h, t), f, set);
    }
}
/// What goes round the neck: so high over where that begins, how tall, how far off it; `flare`: how much wider above.
pub fn neck_ring(k: &mut Maker, y: f32, h: f32, g: f32, c: Tint, flare: f32, o: Band) {
    let (nw, f) = (k.m().neck_w, strip(k, h, c, o.lively, o.key, o.f));
    let (w, d) = (nw + g * 2.0, nw * 0.43 + g);
    let rings = [Ring::new(0.0, y + h, w + flare * 2.0, -d - flare, d + flare, of_two(J::Neck, 0.75, J::Head, 0.25)), Ring::new(1.0, y, w, -d, d, of_two(J::Chest, 0.8, J::Neck, 0.2))];
    k.loft(&Loft { skip: o.skip, ..Loft::new(J::Neck, &rings, Skin::Faces(f)) });
}

/// How something is tied: how large, how far off the body, how long its ends are, whether it has loops.
#[derive(Clone, Copy)]
pub struct Bow { pub k: f32, pub g: f32, pub back: bool, pub len: f32, pub loops: bool }
pub const BOW: Bow = Bow { k: 1.0, g: 0.5, back: false, len: 3.0, loops: true };
/// Knotted at a place on the trunk: the knot, two loops, and ends that swing.
pub fn tie(k: &mut Maker, x: f32, r: f32, c: Tint, o: Bow) {
    let q = o.k;
    let f = plain(k, 1.2 * q, 1.3 * q, 0.7, c);
    let m = k.r.trunk.at(r);
    let (n, s) = (if o.back { 1.0 } else { -1.0 }, if x < 0.0 { -1.0 } else { 1.0 });
    let z = if o.back { m.b + o.g } else { m.f - o.g };
    let lie = Lie { g: o.g, back: o.back, ..LIE };
    on(k, x, r, 1.15 * q, 1.25 * q, 0.75, &f, Lie { tilt: s * 14.0, ..lie });
    if o.loops {
        let l = plain(k, 1.9 * q, 1.05 * q, 0.45, ramp(c, 0.05));
        on(k, x + s * 1.25 * q, r + 0.28, 1.9 * q, 0.95 * q, 0.45, &l, Lie { g: o.g + 0.12, tilt: s * 30.0, ..lie });
        on(k, x - s * 1.1 * q, r + 0.35, 1.3 * q, 0.8 * q, 0.45, &l, Lie { g: o.g + 0.06, tilt: s * -24.0, ..lie });
    }
    let (len, from) = (o.len * q, if r < 6.0 { J::Chest } else { J::Hips });
    let y = m.y + k.at(J::Hips).y - k.at(from).y;
    let e = plain(k, 0.85 * q, 1.6, 0.25, ramp(c, -0.03));
    for (i, dx, sp) in [(0, 0.02, 0.12), (1, 0.62, 0.42)] {
        let dir = Vec3::new(s * sp * 0.6, -1.0, n * 0.05).normalize();
        let l = [len * 0.5, len * (0.5 - i as f32 * 0.06)];
        let b = k.strand(from, Vec3::new(x + s * dx * q, y - 0.35, z + n * 0.35), &[dir * l[0], dir * l[1]], Hang { stiff: 0.09, drag: 0.09, weight: 0.8, keep: if o.back { keep::BACK | keep::LEGS } else { keep::LEGS }, thick: 0.22, flat: true, back: o.back, ..Hang::default() });
        for (j, l) in b.iter().zip(l) { k.piece(*j, Vec3::new(s * sp * 0.3 * l, -l * 0.5 + 0.1, 0.0), Vec3::new(0.8 * q, l + 0.25, 0.24), &e, Set { rot: [0.0, 0.0, s * sp * 0.55], ..Set::default() }); }
    }
}
/// A belt with its buckle, and the end of it.
pub fn belt(k: &mut Maker, r0: f32, r1: f32, g: f32, c: Tint, metal: Tint) {
    hoop(k, On::Trunk, r0, r1, &|_| g, c, BAND);
    let f = tile(k, 1.3, 1.1, 0.5, metal, 0.1, Some(&|t| Some(Some(if t.side == Side::Front && t.fx > 0 && t.fx < t.fw - 1 && t.fy > 0 && t.fy < t.fh - 1 { ramp(c, -0.3) } else { ramp(metal, if t.side == Side::Top { 0.5 } else if t.fx == 0 { 0.3 } else { -0.05 }) }))));
    let r = (r0 + r1) * 0.5;
    on(k, 0.0, r, 1.3, 1.1, 0.36, &f, Lie { g: g - 0.02, ..LIE });
    let f = swatch(k, ramp(c, -0.2), 0.25);
    on(k, -1.7, r, 0.45, 0.95, 0.25, &f, Lie { g: g + 0.02, ..LIE });
}

/// What hangs from the hips all the way round, or all but a gap before.
pub struct Skirt<'a> {
    pub slot: Slot,
    pub cut: Drape,
    /// how many rows of it there are, as it is cut (`wardrobe::Cut::skirt`): in those a tear in it is written down
    pub rows: f32,
    /// how far off the body it begins, squares
    pub g: f32,
    pub folds: usize,
    pub deep: f32,
    /// half as wide as the gap before it, in shares of the way round
    pub open: f32,
    /// what it is painted with: told the texel, and how high the picture is
    pub paint: &'a dyn Fn(&Tx, i32) -> Option<Tint>,
}
/// Cloth that hangs round the legs, in folds: tied to the net that everything of theirs hangs in (`Shape::drape`), corner for corner, so that what is worn over something stays over it.
pub fn skirt(k: &mut Maker, s: &Shape, o: &Skirt) {
    let Some(net) = s.drape else { return };
    let (k0, cut) = (k.st.k, &o.cut);
    let long = cut.len * crate::body::drape::row(s) / k0;
    let high = (long.round()).clamp(2.0, 18.0);
    let Some(r) = k.s.rect(24.0, high) else { return };
    // (its sides are parts of one strip, as those of a body are: right, front, left, back)
    let h = (high * U as f32) as i32;
    k.s.fill(r, |t| {
        let x = t.fx;
        let (side, fx, fw) = if x < 8 { (Side::Right, x, 8) } else if x < 24 { (Side::Front, x - 8, 16) } else if x < 32 { (Side::Left, x - 24, 8) } else { (Side::Back, x - 32, 16) };
        (o.paint)(&Tx { sx: x, sy: t.fy, side, fx, fw, fh: h, ..*t }, h)
    });
    k.s.laid.push(Laid { slot: o.slot, on: On::Skirt, sides: [Some(r), None, None, None], rows: [0.0, o.rows] });
    let n = if o.folds > 0 { (o.folds * 2).clamp(12, 24) } else { 16 };
    let m = (long / 2.2).ceil().clamp(2.0, 6.0) as usize;
    let u = U as f32;
    let t = o.g * k0;
    let ring = |i: usize| cut.ring(s, cut.len * i as f32 / m as f32, t);
    let share = |c: usize| (c % n) as f32 / n as f32;
    // (so far down it is that they end)
    let hips = ((s.torso(cut.from).y - s.torso(20.0).y) / (cut.len * crate::body::drape::row(s)).max(0.1)).clamp(0.0, 0.7);
    let corner = |q: &crate::body::drape::Ring, i: usize, c: usize| {
        let (f, v) = (share(c), i as f32 / m as f32);
        // (every other column stands in, and more of that the further down it is; but where it lies on the hips none of them does, or they would be through it)
        let free = ((v - hips) / 0.22).clamp(0.0, 1.0);
        let fold = 1.0 + if o.folds > 0 { (if c % 2 == 1 { -free } else { 1.25 - 0.25 * free }) * o.deep * (0.25 + 0.75 * v) } else { 0.0 };
        let p = Drape::at(q, f);
        let p = Vec3::new(p.x * fold, p.y, p.z * fold);
        let (seam, mut w) = net.carry(s, f, p.y);
        if seam > 0.0 { w[0] = (B::Pelvis, seam); w[1].1 = 0.0; }
        (p, W::four(w))
    };
    // how far along the strip a place on the way round is: before is the middle of its front, and from there it runs the other way
    let along = |c: usize, end: bool| { let x = (8.0 - 24.0 * c as f32 / n as f32).rem_euclid(24.0); if end && x < 0.01 { 24.0 } else { x } };
    for i in 0..m {
        let (a, b) = (ring(i), ring(i + 1));
        let (v0, v1) = ((r[1] + r[3] * i as f32 / m as f32 + 0.02) * u, (r[1] + r[3] * (i + 1) as f32 / m as f32 - 0.02) * u);
        for c in 0..n {
            let mid = (c as f32 + 0.5) / n as f32;
            if o.open > 0.0 && mid.min(1.0 - mid) < o.open { continue; }
            // (from outside the next column clockwise is on one's left)
            let (u0, u1) = ((r[0] + along(c + 1, false) + 0.02) * u, (r[0] + along(c, true) - 0.02) * u);
            let shade = |c: usize, i: usize| { let q = (if i == 0 { 0.92 } else { 1.0 }) * if o.folds > 0 { if c % 2 == 1 { 0.89 } else { 0.99 } } else { 1.0 }; [(q * 255.0) as u8, (q * 255.0) as u8, (q * 255.0) as u8, 255] };
            let put = |q: &crate::body::drape::Ring, i: usize, c: usize, uv: Vec2| { let (p, w) = corner(q, i, c); V { p, uv, w, c: shade(c, i) } };
            let (tl, tr, br, bl) = (put(&a, i, c + 1, Vec2::new(u0, v0)), put(&a, i, c, Vec2::new(u1, v0)), put(&b, i + 1, c, Vec2::new(u1, v1)), put(&b, i + 1, c + 1, Vec2::new(u0, v1)));
            k.b.quad(tl, bl, br, tr);
        }
    }
}

/// A piece that hangs by itself, before or behind: an apron, a tabard, a shirt's tail. `r` where it is sewn on, `w` how wide above and below, `len` how long; `paint` its picture.
#[derive(Clone, Copy)]
pub struct Tail { pub r: f32, pub w: [f32; 2], pub len: f32, pub g: f32, pub back: bool, pub links: usize }
pub fn tail(k: &mut Maker, o: Tail, paint: &dyn Fn(&Tx) -> Option<Tint>) {
    let wide = o.w[0].max(o.w[1]).min(9.0);
    let Some(r) = k.s.rect(wide, o.len.min(14.0)) else { return };
    k.s.fill(r, |t| paint(t));
    let m = k.r.trunk.at(o.r);
    let n = if o.back { 1.0 } else { -1.0 };
    let z = if o.back { m.b + o.g } else { m.f - o.g };
    let l = o.len / o.links as f32;
    let b = k.strand(J::Hips, Vec3::new(0.0, m.y, z), &vec![Vec3::new(0.0, -l, 0.0); o.links], Hang { stiff: 0.06, drag: 0.08, keep: keep::LEGS | if o.back { keep::BACK } else { 0 }, thick: 0.3, flat: true, back: o.back, ..Hang::default() });
    for (i, j) in b.iter().enumerate() {
        let (a, e) = (lerp(o.w[0], o.w[1], i as f32 / o.links as f32), lerp(o.w[0], o.w[1], (i + 1) as f32 / o.links as f32));
        let (y0, h) = (r[1] + r[3] * i as f32 / o.links as f32, r[3] / o.links as f32);
        let edge = Some([r[0], y0, 0.5, h]);
        k.piece(*j, Vec3::new(0.0, -l * 0.5 + 0.1, n * 0.14), Vec3::new(a, l + 0.2, 0.28), &[edge, Some([r[0], y0, r[2], h]), edge, Some([r[0], y0, r[2], h]), Some([r[0], y0, r[2], 0.5]), Some([r[0], y0 + h - 0.5, r[2], 0.5])], Set { taper: [e / a.max(0.1), 1.0], ..Set::default() });
    }
}

/// What one garment is made with, while it is made.
pub struct Work { pub cp: Rc<Cloth>, pub g: f32, pub slot: Slot, pub gown: bool, pub len: f32, pub arm: f32, pub seed: u32 }
