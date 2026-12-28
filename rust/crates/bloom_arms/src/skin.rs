//! What is laid over a whole weapon: stripes, tiger and tartan, a dip in another colour, gold in the corners, a row of
//! chrysanthemums. It is measured on the weapon and not on the part, so that a stripe that begins on the frame goes on
//! over the barrel; and it is laid *under* the light, so that a red stripe is as light at the top and as dark at the foot
//! as the black it crosses.
//!
//! A [`Skin`] is a drawing, the one or two materials it is drawn in, and what it may go over. A drawing is a function that is
//! asked about one square ([`Spot`]) and says what comes there ([`Ink`]). Those below are for everybody; whoever wants
//! one of their own writes it beside their materials (`coats/`), or draws it in letters ([`motif`], [`frieze`], [`script`]).

use crate::dice::{at, Dice};
use crate::kit::Bench;
use crate::paint::{Facing, Mat, Role, HOLE};
use crate::parts::Slot;
use glam::Vec3;

/// A square, and all that a drawing may want to know of it.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// squares along the weapon, from the back toward the muzzle; they run on from one part to the next
    pub s: i32,
    /// squares upward; over the top of a thing they go on counting to the middle of it, from both sides
    pub t: i32,
    /// where on the whole of it: 0 its back end .. 1 the muzzle, or the tip
    pub along: f32,
    /// 0 its lowest place .. 1 its highest
    pub up: f32,
    /// and on its own face: from the back, from the top, and how large that is
    pub u: i32,
    pub v: i32,
    pub w: i32,
    pub h: i32,
    pub way: Facing,
    /// 1 on its right flank, -1 on its left, 0 on neither
    pub side: i32,
    pub slot: Slot,
    /// what it is made of there: metal, wood ..
    pub role: Role,
    /// how light it is there, 0 .. 5
    pub step: i32,
    /// For blades, which are made of many faces and are one thing all the same: how many squares there are below it and above
    /// it, and how far along the blade it is, 0 at the hilt .. 1 at the point. (Elsewhere: on its face, and on the weapon)
    pub edge: i32,
    pub back: i32,
    pub far: f32,
    /// is this where it is ground thin?
    pub thin: bool,
    /// Magazines and grips stand, and are painted lying down: `u` runs up them. This is `u`, `v`, `w`, `h`, `s` and `t` as
    /// somebody sees them who looks at the weapon from the side ([`Spot::upright`]).
    pub stood: Option<[i32; 6]>,
    pub seed: u64,
}
impl Spot {
    /// The same square with its face set upright: what is written on it can be read, and what runs down runs down.
    pub fn upright(&self) -> Spot {
        match self.stood {
            Some([u, v, w, h, s, t]) => Spot { u, v, w, h, s, t, stood: None, ..*self },
            None => *self,
        }
    }
    /// Is all of a drawing of so many squares by so many on this face, whose square (x, y) this is? Half a rose is a stain.
    fn whole(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        self.u >= x && self.u - x + w <= self.w && self.v >= y && self.v - y + h <= self.h
    }
    /// Rows from the top, for whatever is a drawing and not a ring: over the top of a thing they go on to the other side.
    fn row(&self) -> i32 {
        if matches!(self.way, Facing::Top | Facing::Under) { self.v } else { -self.t }
    }
    /// Chance that is the same for all squares of one number.
    pub fn luck(&self, a: i32, b: i32) -> f32 {
        at(a, b, self.seed)
    }
}

/// What comes on a square: 0 what is there already, 1 the first of the skin's materials, 2 the second; and how many steps
/// lighter than the light makes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink(pub u8, pub i32);
pub const LEAVE: Ink = Ink(0, 0);
pub const ONE: Ink = Ink(1, 0);
pub const TWO: Ink = Ink(2, 0);
/// The first one where it is true, and nothing where it is not.
pub fn one(b: bool) -> Ink {
    if b { ONE } else { LEAVE }
}

pub type Drawing = fn(&Skin, &Spot) -> Ink;

#[derive(Clone, Copy)]
pub struct Skin {
    pub draw: Drawing,
    pub mats: [Mat; 2],
    /// which materials it goes over: `Role::bit`s
    pub on: u16,
    /// which parts of the weapon: a bit for each `Slot`
    pub slots: u16,
    /// what the drawing makes of these is said beside each
    pub size: f32,
    pub gap: f32,
    pub lean: f32,
    pub at: f32,
    /// for whatever is drawn in letters
    pub rows: &'static [&'static str],
}
impl std::fmt::Debug for Skin {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Skin({} {} {} {})", self.size, self.gap, self.lean, self.at)
    }
}
/// Every part of a weapon.
pub const ALL: u16 = 0x1FF;
pub const fn slot(s: Slot) -> u16 {
    1 << s as u16
}
/// What a maker blacks, blues or paints; and what he lets alone unless somebody asks for it.
pub const METAL: u16 = Role::Metal.bit();
pub const DARK: u16 = Role::Dark.bit();
pub const TRIM: u16 = Role::Trim.bit();
pub const WOOD: u16 = Role::Wood.bit();
pub const WRAP: u16 = Role::Wrap.bit();
pub const BLADE: u16 = Role::Blade.bit();
pub const ACCENT: u16 = Role::Accent.bit();

impl Skin {
    pub const fn new(draw: Drawing, a: Mat, b: Mat) -> Skin {
        Skin { draw, mats: [a, b], on: METAL | WOOD, slots: ALL, size: 3.0, gap: 3.0, lean: 0.0, at: 0.5, rows: &[] }
    }
    pub const fn none() -> Skin {
        Skin::new(nothing, NO, NO)
    }
    pub const fn over(self, roles: u16) -> Skin {
        Skin { on: roles, ..self }
    }
    pub const fn only(self, slots: u16) -> Skin {
        Skin { slots, ..self }
    }
    pub const fn size(self, v: f32) -> Skin {
        Skin { size: v, ..self }
    }
    pub const fn gap(self, v: f32) -> Skin {
        Skin { gap: v, ..self }
    }
    pub const fn lean(self, v: f32) -> Skin {
        Skin { lean: v, ..self }
    }
    pub const fn at(self, v: f32) -> Skin {
        Skin { at: v, ..self }
    }
    pub const fn rows(self, rows: &'static [&'static str]) -> Skin {
        Skin { rows, ..self }
    }
    pub fn is_none(&self) -> bool {
        self.on == 0 || self.mats[0].ramp == NO.ramp
    }
}
const NO: Mat = Mat::new([0; 6]);

// ------------------------------------------------------------- drawings for everybody

pub fn nothing(_: &Skin, _: &Spot) -> Ink {
    LEAVE
}
/// Stripes, `size` wide and `gap` apart; `lean` squares further along for every square up. 0 are rings, 1 is what is
/// painted on whatever one had better not touch.
pub fn stripes(k: &Skin, q: &Spot) -> Ink {
    let q = if k.lean != 0.0 { q.upright() } else { *q };
    // (what leans is two squares wide at the least, or it is a chessboard)
    let (size, gap) = if k.lean != 0.0 { (k.size.max(2.0), k.gap.max(2.0)) } else { (k.size, k.gap) };
    let x = (q.s as f32 + k.lean * q.t as f32 + (k.at * 16.0).floor()).rem_euclid(size + gap);
    one(x < size)
}
/// A broad stripe with a narrow one of the second colour on either side of it.
pub fn regimental(k: &Skin, q: &Spot) -> Ink {
    let q = if k.lean != 0.0 { q.upright() } else { *q };
    let x = (q.s as f32 + k.lean * q.t as f32 + (k.at * 16.0).floor()).rem_euclid(k.size + k.gap);
    if x < 1.0 || (k.size - 1.0..k.size).contains(&x) { TWO } else { one(x < k.size) }
}
/// Arrows, all pointing to the muzzle (`lean` 1) or away from it (-1).
pub fn chevrons(k: &Skin, q: &Spot) -> Ink {
    let mid = (q.h - 1) as f32 * 0.5;
    let x = (q.s as f32 + k.lean * (q.v as f32 - mid).abs().round() + (k.at * 16.0).floor()).rem_euclid(k.size + k.gap);
    one(x < k.size)
}
/// Stripes that begin at the top or at the foot and come to a point before they get to the other side.
pub fn tiger(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let wide = (k.size + k.gap).max(2.0);
    let n = (q.s as f32 / wide).floor() as i32;
    let (long, from_top) = (0.45 + 0.75 * q.luck(n, 3), (n & 1 == 0) ^ (q.luck(n, 5) < 0.2));
    let down = (q.v as f32 + 0.5) / q.h as f32;
    let down = if matches!(q.way, Facing::Top | Facing::Under) { 0.0 } else if from_top { down } else { 1.0 - down };
    let x = (q.s as f32 + (down * 2.0).round() * if q.luck(n, 7) < 0.5 { 1.0 } else { -1.0 }).rem_euclid(wide);
    one(x < (k.size * (1.0 - down / long) + 0.35).max(0.0) && down < long)
}
/// Patches, squared off as if somebody had cut them with a ruler; `size` is how long they are. `gap` is how much of what
/// was there is left, 0 .. 1.
pub fn camo(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let (a, b) = (k.size.max(2.0) as i32, (k.size * 0.6).max(1.0).round() as i32);
    let row = q.t.div_euclid(b);
    // (every row slips a little, and the rim of a patch is a step)
    let x = q.s + (q.luck(row, 1) * a as f32 * 2.0) as i32 + q.t.rem_euclid(b);
    let big = q.luck(x.div_euclid(a), row) * 0.65 + q.luck(x.div_euclid(a * 2), row.div_euclid(2) + 900) * 0.35;
    let (keep, rest) = (0.18 + k.gap * 0.6, 1.0 - (0.18 + k.gap * 0.6));
    if big < keep { LEAVE } else if big < keep + rest * 0.42 { ONE } else { TWO }
}
/// The same, coming apart into single squares where one patch meets the next.
pub fn digital(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let (du, dv) = ((q.luck(q.s.div_euclid(2), q.t + 31) * 3.0) as i32 - 1, (q.luck(q.s + 57, q.t.div_euclid(2)) * 3.0) as i32 - 1);
    camo(k, &Spot { s: q.s + du, t: q.t + dv, ..q })
}
/// From `at` of the way on it is the first colour; before that, over `size` squares, it comes in fingers. `lean` -1: from
/// the back end.
pub fn fade(k: &Skin, q: &Spot) -> Ink {
    let x = if k.lean < 0.0 { 1.0 - q.along } else { q.along };
    // (as long as one square of the whole length, whatever that is)
    let finger = (q.luck(q.t, 11) * k.size).floor() * 0.022 + if q.t & 1 == 0 { 0.022 } else { 0.0 };
    one(x + finger > k.at)
}
/// Dipped: everything below `at` of its height (`lean` -1: everything above), with a line of the second colour where it stops.
pub fn dip(k: &Skin, q: &Spot) -> Ink {
    let x = if k.lean < 0.0 { 1.0 - q.up } else { q.up };
    if x < k.at - 0.045 { ONE } else if x < k.at { TWO } else { LEAVE }
}
/// Two halves, one behind the other, that meet on a slant; the second colour is the seam.
pub fn halves(k: &Skin, q: &Spot) -> Ink {
    let x = q.along + (q.up - 0.5) * k.lean * 0.4;
    if x > k.at + 0.03 { ONE } else if x > k.at { TWO } else { LEAVE }
}
/// Lines along the piece: the first is `size` thick, `at` of the way down each face; a second one runs under it.
pub fn line(k: &Skin, q: &Spot) -> Ink {
    // (on something short it would be a cross with whatever stands beside it)
    if q.h < 3 || q.w < 6 || matches!(q.way, Facing::End) {
        return LEAVE;
    }
    let from = ((q.h as f32 - k.size) * k.at).round() as i32;
    let x = q.v - from;
    if (0..k.size as i32).contains(&x) { ONE } else if k.gap >= 1.0 && x == k.size as i32 - 1 + k.gap as i32 && q.h > 4 { TWO } else { LEAVE }
}
/// Squares, `size` to a side. `gap` 0: all over; else only over so much of the length, from `at` on.
pub fn chequers(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    if k.gap > 0.0 && !(k.at..k.at + k.gap).contains(&q.along) {
        return LEAVE;
    }
    let n = k.size.max(1.0) as i32;
    if (q.s.div_euclid(n) + q.t.div_euclid(n)) & 1 == 0 { ONE } else if k.gap > 0.0 { TWO } else { LEAVE }
}
/// Fire that begins at the muzzle (`lean` -1: at the back end) and licks along it, with an edge of the second colour.
pub fn flames(k: &Skin, q: &Spot) -> Ink {
    let x = if k.lean < 0.0 { q.along } else { 1.0 - q.along };
    let n = q.t.div_euclid(2);
    let tongue = k.at * (0.35 + 0.65 * q.luck(n, 13)) - if q.t & 1 == 0 { 0.0 } else { 0.03 };
    if x < tongue - 0.045 { ONE } else if x < tongue { TWO } else { LEAVE }
}
/// Paint that has run down from the upper edge of every face, `size` squares at the most.
pub fn drips(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let long = match q.way {
        Facing::Top => q.h,
        Facing::Side | Facing::Upper | Facing::End => 1 + (q.luck(q.s, 17).powi(2) * k.size) as i32,
        _ => 0,
    };
    if q.v < long - 1 || q.v < long && q.v == 0 { ONE } else if q.v < long { Ink(1, 1) } else { LEAVE }
}
/// Cracks, and what has been poured into them; the second colour is where they meet. `size` is how far apart they are.
pub fn cracks(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    // (on a small thing one cannot see that it is a crack)
    if q.w * q.h < 14 {
        return LEAVE;
    }
    let n = k.size.max(3.0);
    let (x, y) = (q.s as f32, q.t as f32);
    let (cx, cy) = ((x / n).floor() as i32, (y / n).floor() as i32);
    let mut near = [f32::MAX; 3];
    for i in cx - 1..=cx + 1 {
        for j in cy - 1..=cy + 1 {
            let p = ((i as f32 + q.luck(i, j)) * n, (j as f32 + q.luck(i + 77, j)) * n);
            let d = ((p.0 - x).powi(2) + (p.1 - y).powi(2)).sqrt();
            if d < near[0] { near = [d, near[0], near[1]] } else if d < near[1] { near = [near[0], d, near[1]] } else if d < near[2] { near[2] = d }
        }
    }
    if near[2] - near[0] < 0.9 { TWO } else { one(near[1] - near[0] < 0.75) }
}
/// Dots in rows, `size` squares apart, every other row between those of the last.
pub fn dots(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let n = k.size.max(2.0) as i32;
    let row = q.t.div_euclid(2);
    one(q.t & 1 == 0 && (q.s + (row & 1) * (n / 2)).rem_euclid(n) == 0)
}
/// Tartan: broad bands both ways, a thin line of the second colour between them, darker where they cross.
pub fn tartan(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let n = (k.size + k.gap).max(4.0) as i32;
    let (x, y) = (q.s.rem_euclid(n), q.t.rem_euclid(n));
    let (a, b) = (x < k.size as i32, y < k.size as i32);
    let line = k.size as i32 + (k.gap * 0.5) as i32;
    if x == line || y == line { TWO } else if a && b { Ink(1, 0) } else if a || b { Ink(1, 1) } else { LEAVE }
}
/// The rim of every face that is large enough to have one; the corners in the second colour.
pub fn piping(_: &Skin, q: &Spot) -> Ink {
    if q.w < 5 || q.h < 4 {
        return LEAVE;
    }
    let (a, b) = (q.u == 0 || q.u == q.w - 1, q.v == 0 || q.v == q.h - 1);
    if a && b { TWO } else { one(a || b) }
}
/// Only the corners of it, `size` squares each way.
pub fn corners(k: &Skin, q: &Spot) -> Ink {
    if q.w < 6 || q.h < 4 {
        return LEAVE;
    }
    let (x, y) = (q.u.min(q.w - 1 - q.u), q.v.min(q.h - 1 - q.v));
    let n = (k.size as i32).min(q.w / 3).min((q.h + 1) / 2);
    if x == 0 && y == 0 { TWO } else { one(x == 0 && y < n || y == 0 && x < n) }
}
/// A line that winds from one end to the other, `size` squares up and down, once in every `gap`; a second one crosses it
/// if `lean` is anything.
pub fn serpent(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::End | Facing::Under) || q.h < 3 {
        return LEAVE;
    }
    let mid = (q.h - 1) as f32 * 0.5;
    let y = |phase: f32| (mid + (q.s as f32 / k.gap.max(2.0) * std::f32::consts::TAU + phase).sin() * k.size.min(mid)).round() as i32;
    if q.v == y(0.0) { ONE } else if k.lean != 0.0 && q.v == y(std::f32::consts::PI) { TWO } else { LEAVE }
}
/// Rime: down from every upper edge, uneven, pale at its rim.
pub fn frost(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let deep = match q.way { Facing::Top => 99, Facing::Under | Facing::Lower => 0, _ => 1 + (q.luck(q.s.div_euclid(2), 23) * k.size) as i32 };
    if q.v < deep - 1 { Ink(1, 1) } else { one(q.v < deep) }
}

fn letter(rows: &[&str], x: i32, y: i32) -> Ink {
    match rows.get(y as usize).and_then(|r| r.as_bytes().get(x as usize)) {
        Some(b'1') => ONE,
        Some(b'2') => TWO,
        Some(b'3') => Ink(1, 1),
        Some(b'4') => Ink(2, 1),
        Some(b'+') => Ink(0, 1),
        Some(b'-') => Ink(0, -1),
        _ => LEAVE,
    }
}
fn wide(rows: &[&str]) -> i32 {
    rows.iter().map(|r| r.len()).max().unwrap_or(1) as i32
}
/// A drawing in letters, over and over like wallpaper: `1` and `2` the two materials, `3` and `4` the same a step lighter,
/// `+` and `-` what is there a step lighter and darker, a full stop leaves it. `gap` squares are left between one
/// and the next, and every row of them begins `lean` squares further on. With a gap between them there are only whole ones.
pub fn motif(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let (w, h) = (wide(k.rows) + k.gap as i32, (k.rows.len() as i32 + k.gap as i32).max(1));
    let row = q.row().div_euclid(h);
    let (x, y) = ((q.s + row * k.lean as i32).rem_euclid(w), q.row().rem_euclid(h));
    if k.gap >= 1.0 && !q.whole(x, y, wide(k.rows), k.rows.len() as i32) { LEAVE } else { letter(k.rows, x, y) }
}
/// The same in one row along the middle of every face that is high enough for it, as many as go on it whole.
pub fn frieze(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let (w, h) = (wide(k.rows), k.rows.len() as i32);
    let step = w + k.gap as i32;
    let n = (q.w + k.gap as i32 - 2) / step.max(1);
    if n < 1 || q.h < h + 1 || matches!(q.way, Facing::End | Facing::Under) {
        return LEAVE;
    }
    let x = q.u - (q.w - (n * step - k.gap as i32)) / 2;
    let y = q.v - (q.h - h) / 2;
    if x < 0 || x >= n * step - k.gap as i32 || y < 0 || y >= h || x % step >= w { LEAVE } else { letter(k.rows, x % step, y) }
}
/// Writing: a row like a frieze, but every sign is another one. `rows` has them one below the other, each `size` rows high.
pub fn script(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let (w, h) = (wide(k.rows), (k.size as i32).max(1));
    let (all, step) = (k.rows.len() as i32 / h, w + (k.gap as i32).max(1));
    let n = (q.w + (k.gap as i32).max(1) - 2) / step;
    if n < 1 || all < 1 || q.h < h + 1 || matches!(q.way, Facing::End | Facing::Under) {
        return LEAVE;
    }
    let x = q.u - (q.w - (n * step - (k.gap as i32).max(1))) / 2;
    let y = q.v - (q.h - h) / 2;
    if x < 0 || y < 0 || y >= h || x / step >= n || x % step >= w {
        return LEAVE;
    }
    // (on the left flank one reads from the muzzle back)
    let col = if q.side < 0 { w - 1 - x % step } else { x % step };
    let sign = (q.luck(x / step + q.w * 7, q.h + 3) * all as f32) as i32 % all;
    letter(&k.rows[(sign * h) as usize..], col, y)
}
/// One of the drawings in `rows`, each `size` rows high, on some of the squares of a wide net and not on others: spots,
/// roses, fallen leaves. `gap` is how far apart they are, `at` how many of the places are taken.
pub fn strewn(k: &Skin, q: &Spot) -> Ink {
    let q = q.upright();
    let (w, h) = (wide(k.rows), (k.size as i32).max(1));
    let all = (k.rows.len() as i32 / h).max(1);
    let (a, b) = (w + k.gap as i32, h + (k.gap * 0.5).ceil() as i32);
    let row = q.row().div_euclid(b);
    let s = q.s + (q.luck(row, 61) * a as f32) as i32;
    let (col, x, y) = (s.div_euclid(a), s.rem_euclid(a), q.row().rem_euclid(b));
    if q.luck(col, row + 400) > k.at || x >= w || y >= h || !q.whole(x, y, w, h) {
        return LEAVE;
    }
    letter(&k.rows[((q.luck(col + 9, row) * all as f32) as i32 % all * h) as usize..], x, y)
}

// ------------------------------------------------------------- laying it on

/// Where the squares of a painting come to lie on the weapon: `at + along * u + down * v`.
pub(crate) struct Lie {
    pub at: Vec3,
    pub along: Vec3,
    pub down: Vec3,
    pub n: Vec3,
    pub slot: Slot,
    /// it is cut out of sheet, and seen from both sides
    pub thin: bool,
}
/// One for every painting; those that no face wears have none, and what is cut out of sheet only if it is a blade.
pub(crate) fn lies(b: &Bench) -> Vec<Option<Lie>> {
    let mut out: Vec<Option<Lie>> = b.tiles.iter().map(|_| None).collect();
    for f in b.faces.iter().filter(|f| !f.two || b.tiles[f.tile as usize].mat.role == Role::Blade) {
        let to = &mut out[f.tile as usize];
        if to.is_some() {
            continue;
        }
        // from three corners that are not in a row
        let (a, u, v) = (f.uv[0], f.uv[2] - f.uv[0], f.uv[1] - f.uv[0]);
        let det = u.x * v.y - u.y * v.x;
        let (u, v, p, q) = if det.abs() > 0.01 { (u, v, f.p[2] - f.p[0], f.p[1] - f.p[0]) } else { (f.uv[2] - a, f.uv[3] - a, f.p[2] - f.p[0], f.p[3] - f.p[0]) };
        let det = u.x * v.y - u.y * v.x;
        if det.abs() < 0.01 {
            continue;
        }
        let along = (p * v.y - q * u.y) / det;
        let down = (q * u.x - p * v.x) / det;
        *to = Some(Lie { at: f.p[0] - along * a.x - down * a.y, along, down, n: f.n, slot: f.slot, thin: f.two });
    }
    out
}

/// Lay a skin over everything it may go over.
pub fn lay(b: &mut Bench, k: &Skin, d: &mut Dice) {
    lay_round(b, k, d, false);
}
/// The same; `heed`: but not over what somebody has drawn, in whatever colours that is. (What was copied off a picture square by
/// square is to look like the picture.)
pub fn lay_round(b: &mut Bench, k: &Skin, d: &mut Dice, heed: bool) {
    let seed = d.next();
    if k.is_none() {
        return;
    }
    let (lo, hi) = b.faces.iter().flat_map(|f| f.p).fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(p), b.1.max(p)));
    // How long it is, and how high, is said of the thing itself: a bayonet does not make it longer, and what hangs under it
    // or stands on it does not make it higher.
    let span = |on: u16, axis: usize| {
        let v = b.faces.iter().filter(|f| slot(f.slot) & on != 0).flat_map(|f| f.p).fold((f32::MAX, f32::MIN), |r, p| (r.0.min(p[axis]), r.1.max(p[axis])));
        if v.0 < v.1 - 1.0 { v } else { (lo[axis], hi[axis].max(lo[axis] + 1.0)) }
    };
    let (long, high) = (span(ALL & !(slot(Slot::Under) | slot(Slot::Sight) | slot(Slot::Charm)), 2), span(slot(Slot::Frame) | slot(Slot::Barrel) | slot(Slot::Stock) | slot(Slot::Muzzle), 1));
    let lies = lies(b);
    // whole squares, counted from an edge that the next face has as well
    let along = |l: &Lie| (hi.z - l.at.z).round() as i32;
    // how low and how high the blade reaches, for every square of its length
    let mut blade: std::collections::BTreeMap<i32, (i32, i32)> = Default::default();
    if k.on & BLADE != 0 {
        for (t, l) in b.tiles.iter().zip(&lies) {
            let Some(l) = l.as_ref().filter(|l| t.mat.role == Role::Blade && slot(l.slot) & k.slots != 0 && t.way == Facing::Side && l.n.x.abs() > 0.7) else { continue };
            for i in (0..t.w * t.h).filter(|i| t.px[*i as usize] != HOLE) {
                let (s, up) = (along(l) + i % t.w, l.at.y.round() as i32 - 1 - i / t.w);
                let q = blade.entry(s).or_insert((up, up));
                *q = (q.0.min(up), q.1.max(up));
            }
        }
    }
    let ends = (blade.keys().next().copied().unwrap_or(0), blade.keys().last().copied().unwrap_or(1));
    for (t, l) in b.tiles.iter_mut().zip(&lies) {
        let Some(l) = l else { continue };
        if t.mat.role.bit() & k.on == 0 || slot(l.slot) & k.slots == 0 || t.mat.glow > 0.0 {
            continue;
        }
        let foot = l.at + l.down * t.h as f32;
        let (first, second) = (k.mats[0], k.mats[1]);
        let steel = t.mat.role == Role::Blade;
        // (which way up it is: from the back and from the top, whatever way it was painted)
        let stands = l.along.y.abs() > 0.8 && matches!(t.way, Facing::Side | Facing::End);
        let far = l.at + l.along * t.w as f32 + l.down * t.h as f32;
        let (top, back) = (l.at.y.max(far.y).round() as i32, (hi.z - l.at.z.max(far.z)).round() as i32);
        for v in 0..t.h {
            for u in 0..t.w {
                let Some(step) = t.step(u, v).filter(|_| !heed || t.by[(v * t.w + u) as usize] != 1) else { continue };
                let p = l.at + l.along * (u as f32 + 0.5) + l.down * (v as f32 + 0.5);
                let up = match t.way {
                    Facing::Side | Facing::End => l.at.y.round() as i32 - 1 - v,
                    Facing::Upper => foot.y.round() as i32 + t.h - 1 - v,
                    Facing::Lower => l.at.y.round() as i32 - 1 - v,
                    Facing::Top => l.at.y.round() as i32 + v.min(t.h - 1 - v),
                    Facing::Under => l.at.y.round() as i32 - 1 - v.min(t.h - 1 - v),
                };
                let s = along(l) + u;
                let stood = stands.then(|| {
                    let (x, y) = (if l.down.z < 0.0 { v } else { t.h - 1 - v }, if l.along.y > 0.0 { t.w - 1 - u } else { u });
                    [x, y, t.h, t.w, back + x, top - 1 - y]
                });
                let (low, upper) = blade.get(&s).filter(|_| steel).copied().unwrap_or((up - (t.h - 1 - v), up + v));
                let q = Spot {
                    edge: (up - low).max(0), back: (upper - up).max(0), thin: l.thin, stood,
                    far: if steel { (s - ends.0) as f32 / (ends.1 - ends.0).max(1) as f32 } else { (long.1 - p.z) / (long.1 - long.0) },
                    s, t: up, along: (long.1 - p.z) / (long.1 - long.0), up: (p.y - high.0) / (high.1 - high.0),
                    u, v, w: t.w, h: t.h, way: t.way, side: if l.n.x > 0.3 { 1 } else if l.n.x < -0.3 { -1 } else { 0 }, slot: l.slot, role: t.mat.role, step, seed,
                };
                let Ink(which, by) = (k.draw)(k, &q);
                let i = (v * t.w + u) as usize;
                if t.px[i] == HOLE || which == 0 && by == 0 {
                    continue;
                }
                let m = match which { 1 => &first, 2 => &second, _ => &t.mat };
                let step = (step + by).clamp(0, 5);
                t.px[i] = m.at(step);
                t.step[i] = step as i8;
                if which > 0 {
                    t.by[i] = 1 + which;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::{BARE, BONE, GOLD};
    use crate::paint::DRAWN;

    fn slab() -> Bench {
        let mut b = Bench::new(BARE.sorted(), Dice::new(3));
        let m = b.look.metal;
        b.cube([0.0; 3], [4.0, 8.0, 30.0], m).print(crate::kit::F::Sides, 4, 2, &["##"]);
        b
    }

    /// A stripe is as light at the top and as dark at the foot as what it goes over, and leaves alone what somebody has drawn.
    #[test]
    fn a_skin_lies_under_the_light() {
        let (was, mut b) = (slab(), slab());
        lay(&mut b, &Skin::new(stripes, GOLD, BONE).size(2.0).gap(3.0), &mut Dice::new(1));
        let mut gold = 0;
        for (a, b) in was.tiles.iter().zip(&b.tiles) {
            for i in 0..a.px.len() {
                assert_eq!(a.step[i], b.step[i], "the light has moved");
                if a.step[i] == DRAWN {
                    assert_eq!(a.px[i], b.px[i], "somebody's drawing has been painted over");
                } else if a.px[i] != b.px[i] {
                    assert_eq!(b.px[i], GOLD.at(a.step[i] as i32));
                    gold += 1;
                }
            }
        }
        let all: usize = was.tiles.iter().map(|t| t.px.len()).sum();
        assert!(gold * 4 > all && gold * 2 < all, "two of five squares: {gold} of {all}");
    }

    /// And it goes on where the next part begins: what is on one flank is on the other, and rings are rings all the way round.
    #[test]
    fn a_ring_goes_all_the_way_round() {
        let mut b = slab();
        lay(&mut b, &Skin::new(stripes, GOLD, BONE).size(1.0).gap(4.0), &mut Dice::new(1));
        let at = |t: usize| (0..30).filter(|u| (0..b.tiles[t].h).any(|v| { let p = b.tiles[t].get(*u, v); (0..6).any(|k| GOLD.at(k) == p) })).collect::<Vec<i32>>();
        // (right, left, top, underneath)
        assert_eq!(at(0).len(), 6);
        assert!([1, 2, 3].iter().all(|t| at(*t) == at(0)), "{:?} {:?} {:?} {:?}", at(0), at(1), at(2), at(3));
    }
}
