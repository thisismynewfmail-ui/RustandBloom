//! The sheet somebody is painted on, and where on it everything has its place.
//!
//! It is a hundred and twenty-eight squares each way, two texels to a square. The upper left quarter is an ordinary player skin's: the head, the trunk, two arms and two legs, unfolded, and
//! each of them a second time for what is worn over it; so a skin somebody has drawn is worn as it is. What is left of it is given away by the shelf: a hat, a buckle, the hair.
//!
//! Where a garment lies on the body is written down as it is cut ([`Laid`]): whatever happens to somebody there happens to it as well, in the same place.

use super::dye::{hex, rgb, Hard, Side, Tint, Tx};
use crate::body::wardrobe::Slot;
use crate::color::Canvas;
use rustc_hash::FxHashMap;

/// Texels to a square.
pub const U: i32 = 2;
/// How large the sheet is, in squares and in texels.
pub const SQUARES: f32 = 128.0;
pub const SHEET: i32 = 256;

/// Where on the sheet: from the left, from above, how wide, how high, in squares. (A width below nought is a picture seen in a mirror.)
pub type Rect = [f32; 4];
/// The six sides of something, as `Side` counts them.
pub type Faces = [Option<Rect>; 6];

/// A box unfolded, as player skins have it: right, front, left and back in a row, and above that its top and its bottom.
pub fn unfold(at: [f32; 2], w: f32, h: f32, d: f32) -> Faces {
    let [u, v] = at;
    [Some([u, v + d, d, h]), Some([u + d, v + d, w, h]), Some([u + d + w, v + d, d, h]), Some([u + 2.0 * d + w, v + d, w, h]), Some([u + d, v, w, d]), Some([u + d + w, v, w, d])]
}
/// The same picture on every side.
pub fn all(r: Rect) -> Faces {
    [Some(r); 6]
}

/// A part of the body on the sheet, and what lies over it.
#[derive(Clone, Copy, Debug)]
pub struct Plot {
    pub base: [f32; 2],
    pub over: [f32; 2],
    pub w: f32,
    pub h: f32,
    pub d: f32,
}
impl Plot {
    pub fn faces(&self, over: bool) -> Faces {
        unfold(if over { self.over } else { self.base }, self.w, self.h, self.d)
    }
}
/// The parts of a player skin. Limbs: their left, their right.
#[derive(Clone, Copy, Debug)]
pub struct Plots {
    pub head: Plot,
    pub body: Plot,
    pub arms: [Plot; 2],
    pub legs: [Plot; 2],
}
impl Plots {
    /// `slim`: arms three squares wide.
    pub fn new(slim: bool) -> Plots {
        let p = |base: [f32; 2], over: [f32; 2], w: f32, h: f32, d: f32| Plot { base, over, w, h, d };
        let a = if slim { 3.0 } else { 4.0 };
        Plots {
            head: p([0.0, 0.0], [32.0, 0.0], 8.0, 8.0, 8.0),
            body: p([16.0, 16.0], [16.0, 32.0], 8.0, 12.0, 4.0),
            arms: [p([32.0, 48.0], [48.0, 48.0], a, 12.0, 4.0), p([40.0, 16.0], [40.0, 32.0], a, 12.0, 4.0)],
            legs: [p([16.0, 48.0], [0.0, 48.0], 4.0, 12.0, 4.0), p([0.0, 16.0], [0.0, 32.0], 4.0, 12.0, 4.0)],
        }
    }
}

/// A piece of the sheet that has been given to something.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub faces: Faces,
    pub w: f32,
    pub h: f32,
    pub d: f32,
}

struct Board { x: f32, y: f32, w: f32, h: f32, cx: f32, cy: f32, row: f32 }

/// Which part of the body something lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On { Trunk, Arm(usize), Leg(usize), Head, Skirt }
/// Where a piece of a garment is painted, and what it covers: which side of the part, from which of its rows to which.
#[derive(Clone, Copy, Debug)]
pub struct Laid {
    pub slot: Slot,
    pub on: On,
    pub sides: [Option<Rect>; 4],
    pub rows: [f32; 2],
}

pub struct Sheet {
    pub px: Canvas,
    pub plots: Plots,
    pub laid: Vec<Laid>,
    boards: [Board; 2],
    swatches: FxHashMap<(u32, u32, u32), Faces>,
    /// how often there was no room left
    pub full: u32,
}

impl Sheet {
    pub fn new(slim: bool) -> Sheet {
        let b = |x: f32, y: f32, w: f32, h: f32| Board { x, y, w, h, cx: x, cy: y, row: 0.0 };
        Sheet { px: Canvas::new(SHEET, SHEET), plots: Plots::new(slim), laid: vec![], boards: [b(64.0, 0.0, 64.0, 64.0), b(0.0, 64.0, 128.0, 64.0)], swatches: FxHashMap::default(), full: 0 }
    }
    fn room(&mut self, w: f32, h: f32) -> Option<[f32; 2]> {
        let u = U as f32;
        let (w, h) = ((w * u).ceil() / u, (h * u).ceil() / u);
        for a in &mut self.boards {
            let (mut cx, mut cy, mut row) = (a.cx, a.cy, a.row);
            if cx + w > a.x + a.w { (cx, cy, row) = (a.x, cy + row, 0.0); }
            if cy + h > a.y + a.h || cx + w > a.x + a.w { continue; }
            (a.cx, a.cy, a.row) = (cx + w, cy, row.max(h));
            return Some([cx, cy]);
        }
        self.full += 1;
        None
    }
    /// Room for the six sides of a box.
    pub fn region(&mut self, w: f32, h: f32, d: f32) -> Option<Region> {
        let q = |v: f32| ((v * U as f32).round() / U as f32).max(0.5);
        let (w, h, d) = (q(w), q(h), q(d));
        let o = self.room(2.0 * (w + d), d + h)?;
        Some(Region { faces: unfold(o, w, h, d), w, h, d })
    }
    /// Room for one flat piece.
    pub fn rect(&mut self, w: f32, h: f32) -> Option<Rect> {
        let q = |v: f32| ((v * U as f32).round() / U as f32).max(0.5);
        let (w, h) = (q(w), q(h));
        let o = self.room(w, h)?;
        Some([o[0], o[1], w, h])
    }
    pub fn set(&mut self, x: i32, y: i32, c: Tint) {
        self.px.put(x, y, rgb(c).a(255));
    }
    pub fn put(&mut self, x: i32, y: i32, c: Tint, a: u8) {
        self.px.put(x, y, rgb(c).a(a));
    }
    pub fn get(&self, x: i32, y: i32) -> Option<Tint> {
        let p = self.px.get(x, y);
        (p[3] > 0).then(|| Tint::new(p[0] as f32, p[1] as f32, p[2] as f32))
    }
    /// A colour laid thinly over what is there.
    pub fn tint(&mut self, x: i32, y: i32, c: Tint, t: f32) {
        if t > 0.0 {
            if let Some(q) = self.get(x, y) {
                let a = self.px.get(x, y)[3];
                self.put(x, y, super::dye::mix(q, c, t.min(1.0)), a);
            }
        }
    }
    /// Light or shadow over what is there.
    pub fn lit(&mut self, x: i32, y: i32, k: f32) {
        if k != 0.0 {
            if let Some(q) = self.get(x, y) {
                let a = self.px.get(x, y)[3];
                self.put(x, y, super::dye::ramp(q, k), a);
            }
        }
    }

    /// Every texel of a box's sides.
    pub fn each(faces: &Faces, mut f: impl FnMut(Tx)) {
        for side in Side::ALL {
            let Some(r) = faces[side.i()] else { continue };
            Sheet::flat(r, side, &mut f);
        }
    }
    /// Every texel of one flat piece.
    pub fn flat(r: Rect, side: Side, f: &mut impl FnMut(Tx)) {
        let u = U as f32;
        let (fw, fh, x0, y0) = ((r[2].abs() * u).round() as i32, (r[3] * u).round() as i32, (r[0] * u).round() as i32, (r[1] * u).round() as i32);
        for y in 0..fh { for x in 0..fw { f(Tx { x: x0 + x, y: y0 + y, sx: x, sy: y, side, fx: x, fy: y, fw, fh }); } }
    }
    /// A part's sides as one strip, right, front, left, back, from one row to another (squares from its top).
    pub fn band(p: &Plot, over: bool, r0: f32, r1: f32, mut f: impl FnMut(Tx)) {
        let u = U as f32;
        let [px, py] = if over { p.over } else { p.base };
        let row = |r: f32| ((py + p.d + r.clamp(0.0, p.h)) * u).round() as i32;
        let (y0, y1, top) = (row(r0), row(r1), ((py + p.d) * u) as i32);
        let (dw, ww) = ((p.d * u) as i32, (p.w * u) as i32);
        for y in y0..y1 {
            for s in 0..2 * (dw + ww) {
                let (side, fx, fw) = if s < dw { (Side::Right, s, dw) } else if s < dw + ww { (Side::Front, s - dw, ww) } else if s < 2 * dw + ww { (Side::Left, s - dw - ww, dw) } else { (Side::Back, s - 2 * dw - ww, ww) };
                f(Tx { x: (px * u) as i32 + s, y, sx: s, sy: y - top, side, fx, fy: y - top, fw, fh: (p.h * u) as i32 });
            }
        }
    }
    /// One side of a part, or some rows of it.
    pub fn side(p: &Plot, over: bool, side: Side, rows: Option<[f32; 2]>, mut f: impl FnMut(Tx)) {
        let r = p.faces(over)[side.i()].expect("a plot has six sides");
        let u = U as f32;
        let (fw, fh, x0, y0) = ((r[2] * u) as i32, (r[3] * u) as i32, (r[0] * u) as i32, (r[1] * u) as i32);
        let (a, b) = rows.map_or((0, fh), |q| ((q[0] * u).round() as i32, (q[1] * u).round() as i32));
        for y in a.max(0)..b.min(fh) { for x in 0..fw { f(Tx { x: x0 + x, y: y0 + y, sx: x, sy: y, side, fx: x, fy: y, fw, fh }); } }
    }
    /// Paint a box. Where there is no colour nothing is touched.
    pub fn paint(&mut self, faces: &Faces, mut f: impl FnMut(&Tx) -> Option<Tint>) {
        let px = &mut self.px;
        Sheet::each(faces, |t| if let Some(c) = f(&t) { px.put(t.x, t.y, rgb(c).a(255)); });
    }
    /// Paint a flat piece.
    pub fn fill(&mut self, r: Rect, mut f: impl FnMut(&Tx) -> Option<Tint>) {
        let px = &mut self.px;
        Sheet::flat(r, Side::Front, &mut |t: Tx| if let Some(c) = f(&t) { px.put(t.x, t.y, rgb(c).a(255)); });
    }
    /// The sides of any small hard thing of one colour: shared by all that are alike. (When the sheet is full it is something of another colour: nothing is ever drawn with nothing on it.)
    pub fn swatch(&mut self, h: Hard) -> Faces {
        let c = rgb(h.c);
        let key = ((c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32, (h.gloss * 1000.0) as i32 as u32, (h.rough * 1000.0) as u32);
        if let Some(f) = self.swatches.get(&key) { return *f; }
        let Some(g) = self.region(1.0, 1.0, 1.0) else { return self.swatches.values().next().copied().unwrap_or_else(|| self.plots.body.faces(false)); };
        self.paint(&g.faces, |t| Some(h.at(t)));
        self.swatches.insert(key, g.faces);
        g.faces
    }
    pub fn dab(&mut self, c: u32) -> Faces {
        self.swatch(Hard { rough: 0.1, ..Hard::new(hex(c)) })
    }
}
