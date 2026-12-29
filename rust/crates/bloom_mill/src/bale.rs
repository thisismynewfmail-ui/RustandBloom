//! When the walls have shut: somebody as one hard block, or as a plate, light enough to stand in a stack of a hundred, and still with a face.
//!
//! What has been pressed is looked at from outside ([`Sight`]), and what is seen there is what it is made of from now on: a few squares to a side,
//! pushed in as deep as they lay, with a painting of its own. Over that goes what a press leaves behind ([`Veil`]): plates that have broken along sharp
//! folds, have slid and lie over one another, seams that have torn, cables in them, oil that has run. The face is not painted. Where it is seen there
//! is a hole in the painting, and behind that is the face itself, wherever it has been pressed to; so it goes on living.
//!
//! The card draws the same while the walls are still coming: it lays the veil over whoever is in there (`godot/shaders/pressed.gdshaderinc`).

use crate::dice::{at as lot, mix, soft, Dice};
use crate::paint::Tile;
use crate::squash::{Press, REACH};
use glam::{IVec3, Vec2, Vec3};
use rustc_hash::FxHashMap;
use std::f32::consts::{PI, TAU};

/// Something painted: corners, what is painted on them, and three of them to each face (clockwise from outside, as the engine takes them).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Skin {
    pub pos: Vec<Vec3>,
    pub uv: Vec<Vec2>,
    pub tint: Vec<[u8; 4]>,
    pub idx: Vec<u32>,
    pub w: i32,
    pub h: i32,
    pub px: Vec<[u8; 4]>,
}
impl Skin {
    pub fn texel(&self, uv: Vec2) -> [u8; 4] {
        let (x, y) = (((uv.x * self.w as f32) as i32).clamp(0, self.w - 1), ((uv.y * self.h as f32) as i32).clamp(0, self.h - 1));
        self.px[(y * self.w + x) as usize]
    }
    /// The same cut into smaller pieces: no edge longer than so many metres. What is to be bent needs somewhere to bend. Says which two corners each
    /// new one lies between, in the order in which they come.
    pub fn finer(&self, long: f32) -> (Skin, Vec<[u32; 2]>) {
        let mut s = self.clone();
        let mut from = vec![];
        let mut had: FxHashMap<(u32, u32), u32> = FxHashMap::default();
        let mut todo: Vec<[u32; 3]> = s.idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
        let mut done = Vec::with_capacity(s.idx.len() * 2);
        while let Some(t) = todo.pop() {
            let e = [0, 1, 2].map(|i| (s.pos[t[i] as usize] - s.pos[t[(i + 1) % 3] as usize]).length());
            let k = (0..3).max_by(|a, b| e[*a].total_cmp(&e[*b])).unwrap_or(0);
            if e[k] <= long { done.extend(t); continue; }
            let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
            let m = *had.entry((a.min(b), a.max(b))).or_insert_with(|| {
                let (i, j) = (a as usize, b as usize);
                s.pos.push((s.pos[i] + s.pos[j]) * 0.5);
                s.uv.push((s.uv[i] + s.uv[j]) * 0.5);
                s.tint.push(s.tint[i]);
                from.push([a, b]);
                s.pos.len() as u32 - 1
            });
            todo.push([a, m, c]);
            todo.push([m, b, c]);
        }
        s.idx = done;
        (s, from)
    }
}

pub fn lin(c: u8) -> f32 {
    let v = c as f32 / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
pub fn srgb(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    ((if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0 + 0.5) as u8
}

/// A side of a block as one sees it from outside: which way it looks, and which way is right and up in its picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side {
    pub n: Vec3,
    pub right: Vec3,
    pub up: Vec3,
}
/// Front, back, their left, their right, above, below. (The picture of what is above has the front at its foot, that of what is below at its head.)
pub const SIDES: [Side; 6] = [
    Side { n: Vec3::NEG_Z, right: Vec3::NEG_X, up: Vec3::Y },
    Side { n: Vec3::Z, right: Vec3::X, up: Vec3::Y },
    Side { n: Vec3::NEG_X, right: Vec3::Z, up: Vec3::Y },
    Side { n: Vec3::X, right: Vec3::NEG_Z, up: Vec3::Y },
    Side { n: Vec3::Y, right: Vec3::NEG_X, up: Vec3::Z },
    Side { n: Vec3::NEG_Y, right: Vec3::NEG_X, up: Vec3::NEG_Z },
];
/// Which of them something looks out of, from where it is in shares of the half sizes.
pub fn side_of(s: Vec3) -> usize {
    let a = s.abs();
    if a.z >= a.x && a.z >= a.y { (s.z > 0.0) as usize } else if a.x >= a.y { 2 + (s.x > 0.0) as usize } else { 4 + (s.y < 0.0) as usize }
}

/// What came out of it: a block with six sides, or a plate with two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form { Block, Plate }

/// What is seen of it from one side: at each point what is outermost there.
#[derive(Clone, Debug, Default)]
pub struct Sight {
    pub w: i32,
    pub h: i32,
    /// the colour it has, 0 for nothing at all
    pub px: Vec<[u8; 4]>,
    /// how much of the way to the wall it is, 0..1; less than nought where there is nothing
    pub m: Vec<f32>,
    /// how far under the wall it lay before anything was pressed, metres
    pub was: Vec<f32>,
    /// whose it is: 0 nobody's, 1 the body's, 2 the face's; and 3 what has run out of it at the edge
    pub whose: Vec<u8>,
    /// where it was before anything was pressed, and of which of the things that went in: two that were not beside one another then have an edge between them
    pub place: Vec<(Vec3, u16)>,
}
/// So many points to a metre of it.
pub const FINE: f32 = 128.0;
/// How large a picture there is of a side.
fn dots(room: Vec3, s: &Side, fine: f32) -> (i32, i32) {
    ((room.dot(s.right.abs()) * 2.0 * fine).round().max(1.0) as i32, (room.dot(s.up.abs()) * 2.0 * fine).round().max(1.0) as i32)
}

/// What a press leaves on somebody, by the seed: how large the plates are that they break into, and what is between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grain {
    /// 1 as large as usual
    pub plate: f32,
    /// of all the folds, how many have broken, and how many of those have come apart
    pub seams: f32,
    pub torn: f32,
    /// of the plates, how many have gone to pieces
    pub shards: f32,
    pub oil: f32,
    pub soot: f32,
    /// how far the plates stand up over one another, metres; and how far they have slid
    pub proud: f32,
    pub slid: f32,
    /// so many wires round it, and a tag of zinc with a number on it
    pub wires: u8,
    pub number: Option<u32>,
}
impl Grain {
    pub fn of(seed: u64, form: Form) -> Grain {
        let mut d = Dice::new(seed ^ 0x6_7A1);
        let flat = form == Form::Plate;
        Grain {
            plate: d.range(0.85, 1.35), seams: d.range(0.35, 0.65), torn: d.range(0.15, 0.50), shards: d.range(0.10, 0.45), oil: d.range(0.15, 1.0), soot: d.range(0.0, 0.8),
            proud: if flat { 0.0025 } else { d.range(0.005, 0.009) }, slid: if flat { d.range(0.004, 0.012) } else { d.range(0.006, 0.020) }, wires: 0, number: None,
        }
    }
}

/// One side of it under what the press has done.
#[derive(Clone, Debug, Default)]
pub struct Veil {
    pub w: i32,
    pub h: i32,
    /// what is laid over whatever is there: a colour, and how thickly
    pub px: Vec<[u8; 4]>,
    /// at which part of the last of the stroke it has come there, 0..255
    pub when: Vec<u8>,
    /// how far the surface is under the wall, metres
    pub deep: Vec<f32>,
    /// from which point of what was seen each has slid here: which side in the upper eight bits, and which of its points
    pub from: Vec<u32>,
}

/// It, ready to be hung up: a mesh with a sheet of its own, and the face where it has got to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bale {
    pub body: Skin,
    /// the face, to be painted by whoever paints faces: it has no picture here
    pub face: Skin,
    /// what the press has left on it, laid out as the sheet is; and when each point of that came there
    pub veil: Vec<[u8; 4]>,
    pub when: Vec<u8>,
    /// where the picture of each side is on the sheet: from the left, from above, across, down
    pub at: [[i32; 4]; 6],
    /// half as large as it is
    pub room: Vec3,
}

type Cell = (IVec3, IVec3);
const WHOLE: IVec3 = IVec3::splat(i32::MAX);
/// Into what it has broken: cells round points thrown at random, some of them grown together again, and some gone to pieces.
struct Plates {
    seed: u64,
    /// (nought deep: it is all in one plane)
    size: Vec3,
    shards: f32,
    of: FxHashMap<Cell, Cell>,
}
impl Plates {
    fn lots(&self, c: IVec3, tag: u64) -> Vec3 {
        let h = mix(self.seed ^ tag ^ (c.x as u32 as u64) ^ (c.y as u32 as u64).rotate_left(21) ^ (c.z as u32 as u64).rotate_left(42));
        Vec3::new((h & 0xFFFF) as f32, (h >> 16 & 0xFFFF) as f32, (h >> 32 & 0xFFFF) as f32) / 65535.0
    }
    /// Three numbers of its own.
    fn own(&self, c: Cell) -> Vec3 {
        self.lots(c.0, if c.1 == WHOLE { 7 } else { mix(c.1.x as u32 as u64 ^ (c.1.y as u32 as u64) << 20 ^ (c.1.z as u32 as u64) << 40) })
    }
    /// And one that belongs to two of them together.
    fn both(&self, a: Cell, b: Cell) -> f32 {
        ((self.own(a) + self.own(b)).dot(Vec3::new(91.7, 57.3, 33.1))).fract()
    }
    /// The nearest two cells of a lattice so wide, and how far it is to where they meet, metres.
    fn near(&self, p: Vec3, size: Vec3, tag: u64) -> (IVec3, IVec3, f32) {
        // (askew, or the folds would run along the walls)
        let flat = self.size.z == 0.0;
        let (q, size) = if flat { (Vec3::new((p.x + 0.31 * p.y) / size.x, (p.y - 0.22 * p.x) / size.y, 0.0), Vec3::new(size.x, size.y, 1.0)) } else { (Vec3::new(p.x + 0.31 * p.y, p.y - 0.22 * p.x + 0.17 * p.z, p.z - 0.27 * p.y) / size, size) };
        let c = q.floor().as_ivec3();
        let mid = |o: IVec3| { let m = o.as_vec3() + 0.08 + self.lots(o, tag) * 0.84; if flat { m.with_z(0.0) } else { m } };
        let all = if flat { 9..18 } else { 0..27 };
        let (mut best, mut own) = (f32::MAX, c);
        for k in all.clone() {
            let o = c + IVec3::new(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1);
            let d = ((q - mid(o)) * size).length_squared();
            if d < best { (best, own) = (d, o); }
        }
        let (mut edge, mut other) = (f32::MAX, own);
        let a = mid(own);
        for k in all {
            let o = own + IVec3::new(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1);
            if o == own { continue; }
            let b = mid(o);
            let w = (b - a) * size;
            let d = (((a + b) * 0.5 - q) * size).dot(w / w.length().max(1e-5));
            if d < edge { (edge, other) = (d, o); }
        }
        (own, other, edge)
    }
    /// The plate that a place is on, the one beyond the nearest fold, and how far that is, metres.
    fn at(&self, p: Vec3, whole: bool) -> (Cell, Cell, f32) {
        let (a, b, e) = self.near(p, self.size, 1);
        if whole || self.lots(a, 11).x >= self.shards { return ((a, WHOLE), (b, WHOLE), e); }
        let (c, d, f) = self.near(p, self.size * Vec3::new(0.36, 0.48, 0.36), 2);
        if f < e { ((a, c), (a, d), f) } else { ((a, c), (b, WHOLE), e) }
    }
    fn root(&mut self, c: Cell) -> Cell {
        let p = *self.of.get(&c).unwrap_or(&c);
        if p == c { return c; }
        let r = self.root(p);
        self.of.insert(c, r);
        r
    }
}

/// Two points beside one another that were so far apart before are not of one piece, metres.
const EDGED: f32 = 0.060;
const INK: [f32; 3] = [0.0045, 0.0035, 0.0030];
const OILY: [f32; 3] = [0.0120, 0.0075, 0.0040];
const DUST: [f32; 3] = [0.0750, 0.0480, 0.0280];
const EDGE: [f32; 3] = [0.66, 0.60, 0.54];
const WIRE: [f32; 3] = [0.30, 0.29, 0.27];
const ZINC: [f32; 3] = [0.44, 0.45, 0.44];
const CORDS: [[f32; 3]; 5] = [[0.36, 0.035, 0.025], [0.035, 0.085, 0.25], [0.40, 0.25, 0.05], [0.46, 0.17, 0.07], [0.20, 0.20, 0.19]];

/// One point of a painting in the making: a colour, how thickly it lies, and since when.
#[derive(Clone, Copy, Default)]
struct Dab {
    c: [f32; 3],
    a: f32,
    t: f32,
}
impl Dab {
    fn lay(&mut self, rgb: [f32; 3], a: f32, t: f32) {
        let a = a.clamp(0.0, 1.0);
        let all = a + self.a * (1.0 - a);
        if all <= 0.0 { return; }
        for k in 0..3 { self.c[k] = (rgb[k] * a + self.c[k] * self.a * (1.0 - a)) / all; }
        // (whatever lies thickest on it says since when)
        if a >= self.a * 0.8 { self.t = t; }
        self.a = all;
    }
}

/// Somebody who has been pressed, on the bench: what goes in, and how it is looked at.
struct Work<'a> {
    form: Form,
    p: &'a Press,
    g: &'a Grain,
    living: bool,
    /// half as large as what comes out
    room: Vec3,
    fine: f32,
    sides: usize,
    /// so far behind whatever is before it a face is seen all the same: of the way from the middle to the wall
    clear: f32,
}
impl Work<'_> {
    fn sights(&self, skins: &[Skin], now: &[Vec<Vec3>]) -> Vec<Sight> {
        let mut out: Vec<Sight> = SIDES[..self.sides].iter().map(|s| {
            let (w, h) = dots(self.room, s, self.fine);
            let n = (w * h) as usize;
            Sight { w, h, px: vec![[0; 4]; n], m: vec![-1.0; n], was: vec![9.0; n], whose: vec![0; n], place: vec![(Vec3::ZERO, 0); n] }
        }).collect();
        let flat = self.form == Form::Plate;
        for (k, (s, q)) in skins.iter().zip(now).enumerate() {
            let face = self.living && k + 1 == skins.len();
            for t in s.idx.chunks_exact(3) {
                let i = [t[0] as usize, t[1] as usize, t[2] as usize];
                let v = i.map(|i| q[i] / self.room);
                let on = if flat { [0, 1, 0] } else { v.map(side_of) };
                // (how deep it lay, each corner under the wall it has come to)
                let far = |f: &Side, z: usize| self.p.far.half.dot(f.n.abs()) - s.pos[i[z]].dot(f.n);
                let own = [0, 1, 2].map(|z| far(&SIDES[on[z]], z));
                for a in 0..3 {
                    if a > 0 && on[a] == on[0] || a > 1 && on[a] == on[1] { continue; }
                    let (f, o) = (&SIDES[on[a]], &mut out[on[a]]);
                    let c = v.map(|v| Vec2::new((v.dot(f.right) * 0.5 + 0.5) * o.w as f32, (0.5 - v.dot(f.up) * 0.5) * o.h as f32));
                    let area = (c[1] - c[0]).perp_dot(c[2] - c[0]);
                    if area.abs() < 1e-6 { continue; }
                    let deep = v.map(|v| v.dot(f.n));
                    let own = if flat { [0, 1, 2].map(|z| far(f, z)) } else { own };
                    let (lo, hi) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
                    for y in (lo.y.floor() as i32).max(0)..=(hi.y.ceil() as i32).min(o.h - 1) {
                        for x in (lo.x.floor() as i32).max(0)..=(hi.x.ceil() as i32).min(o.w - 1) {
                            let e = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                            let g = [(c[2] - c[1]).perp_dot(e - c[1]) / area, (c[0] - c[2]).perp_dot(e - c[2]) / area, (c[1] - c[0]).perp_dot(e - c[0]) / area];
                            if g.iter().any(|v| *v < -1e-4) { continue; }
                            let m = deep[0] * g[0] + deep[1] * g[1] + deep[2] * g[2] + if face { self.clear } else { 0.0 };
                            let j = (y * o.w + x) as usize;
                            if m <= o.m[j] { continue; }
                            // (a face that is painted elsewhere is there, whatever is on it just now)
                            let mut col = if face { [255; 4] } else { s.texel(s.uv[i[0]] * g[0] + s.uv[i[1]] * g[1] + s.uv[i[2]] * g[2]) };
                            if col[3] < 128 { continue; }
                            for z in 0..3 { col[z] = (col[z] as u32 * s.tint[i[0]][z] as u32 / 255) as u8; }
                            (o.m[j], o.px[j], o.was[j], o.whose[j]) = (m, col, own[0] * g[0] + own[1] * g[1] + own[2] * g[2], 1 + face as u8);
                            o.place[j] = (s.pos[i[0]] * g[0] + s.pos[i[1]] * g[1] + s.pos[i[2]] * g[2], if face { 0 } else { k as u16 });
                        }
                    }
                }
            }
        }
        if flat {
            // what was in them has been squeezed out at the edge, and stands there as a dark rim
            for o in &mut out {
                let was = o.whose.clone();
                for j in 0..was.len() {
                    if was[j] != 0 { continue; }
                    let (x, y) = (j as i32 % o.w, j as i32 / o.w);
                    let k = 0.5 + 3.4 * self.g.oil * (soft(x as f32 * 0.13, y as f32 * 0.13, self.p.seed ^ 71) - 0.35).max(0.0);
                    let r = k as i32;
                    if k >= 1.0 && (-r..=r).any(|dy| (-r..=r).any(|dx| (dx * dx + dy * dy) as f32 <= k * k && x + dx >= 0 && x + dx < o.w && y + dy >= 0 && y + dy < o.h && was[((y + dy) * o.w + x + dx) as usize] != 0)) { (o.whose[j], o.m[j], o.was[j]) = (3, 0.3, 0.2); }
                }
            }
        }
        out
    }

    /// What the press does to every side of it.
    fn veils(&self, sights: &[Sight]) -> Vec<Veil> {
        let (p, g) = (self.p, self.g);
        let flat = self.form == Form::Plate;
        let one = 1.0 / self.fine;
        let size = if flat { Vec3::new(0.17, 0.21, 0.0) } else { Vec3::new(0.170, 0.105, 0.170) * (self.room.max_element() / 0.25).powf(0.5) } * g.plate;
        let mut plates = Plates { seed: mix(p.seed ^ 0x9_1A7E), size, shards: g.shards, of: FxHashMap::default() };
        // ---- which plate every place is on
        let mut cells: Vec<Vec<(Cell, Cell, f32)>> = vec![];
        for (i, o) in sights.iter().enumerate() {
            let f = &SIDES[i];
            cells.push((0..o.w * o.h).map(|j| {
                let (x, y) = (j % o.w, j / o.w);
                let (u, v) = ((x as f32 + 0.5) / o.w as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / o.h as f32 * 2.0);
                // (a face does not go to pieces)
                let looks = |x: i32, y: i32| o.whose[(y.clamp(0, o.h - 1) * o.w + x.clamp(0, o.w - 1)) as usize] == 2;
                let at = (f.n * if flat { 0.0 } else { 1.0 } + f.right * u + f.up * v) * self.room;
                plates.at(at, looks(x, y) || looks(x - 2, y) || looks(x + 2, y) || looks(x, y - 2) || looks(x, y + 2))
            }).collect());
        }
        for c in cells.iter().flatten() {
            if c.0.1 == WHOLE && c.1.1 == WHOLE && plates.both(c.0, c.1) < 0.30 {
                let (a, b) = (plates.root(c.0), plates.root(c.1));
                if a != b { plates.of.insert(a, b); }
            }
        }
        // (whatever the face is on stays where it is)
        let mut looks: FxHashMap<Cell, (u32, u32)> = FxHashMap::default();
        for (c, o) in cells.iter().zip(sights) {
            for (j, c) in c.iter().enumerate() {
                let e = looks.entry(plates.root(c.0)).or_default();
                e.0 += (o.whose[j] == 2) as u32;
                e.1 += 1;
            }
        }
        // (and where there is nothing at all, something of them has been pushed in from elsewhere: from the middle of whatever there is enough of)
        let spare: Vec<(usize, i32, i32)> = if flat { vec![] } else {
            sights.iter().enumerate().flat_map(|(i, o)| (3..o.h - 3).step_by(3).flat_map(move |y| (3..o.w - 3).step_by(3).map(move |x| (i, x, y))).filter(|(_, x, y)| {
                [(0, 0), (-3, -3), (3, -3), (-3, 3), (3, 3)].iter().all(|(a, b)| o.whose[((y + b) * o.w + x + a) as usize] == 1)
            })).collect()
        };
        (0..sights.len()).map(|i| {
            let o = &sights[i];
            let (w, h) = (o.w, o.h);
            let n = (w * h) as usize;
            let mut d = Dice::new(p.seed ^ (i as u64) << 9 ^ 0xB_A1E);
            let ji = |x: i32, y: i32| (y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize;
            let stands = i < 4;
            // ---- the plates: each has slid a little, turned a little, and is higher or lower than the next
            let mut roots = Vec::with_capacity(n);
            let mut from = vec![0u32; n];
            let mut tops = vec![0.0f32; n];
            for j in 0..n {
                let r = plates.root(cells[i][j].0);
                roots.push(r);
                let tag = r.0 + if r.1 == WHOLE { IVec3::ZERO } else { r.1 };
                let (l, q) = (plates.own(r), plates.lots(tag, 23));
                let (x, y) = (j as i32 % w, j as i32 / w);
                let small = if r.1 == WHOLE { 1.0 } else { 0.6 };
                let seen = looks.get(&r).is_some_and(|k| k.0 * 12 > k.1);
                tops[j] = g.proud * (l.x + 0.10 * ((l.y - 0.5) * x as f32 * 0.21 + (l.z - 0.5) * y as f32 * 0.21 + l.x * 6.0).sin());
                let here = (i as u32) << 24 | j as u32;
                from[j] = if o.whose[j] == 0 && !spare.is_empty() {
                    let cell = cells[i][j].0;
                    let k = plates.lots(cell.0 + if cell.1 == WHOLE { IVec3::ZERO } else { cell.1 * 3 }, 91);
                    let (si, sx, sy) = spare[(k.x * spare.len() as f32) as usize % spare.len()];
                    let q = &sights[si];
                    let v = Vec2::from_angle(k.y * 6.28).rotate(Vec2::new(((x as f32 * 0.9 + k.y * 40.0) % 14.0) - 7.0, ((y as f32 * 0.9 + k.z * 40.0) % 14.0) - 7.0));
                    let t = ((sy + v.y as i32).clamp(0, q.h - 1) * q.w + (sx + v.x as i32).clamp(0, q.w - 1)) as usize;
                    if q.whose[t] == 1 { (si as u32) << 24 | t as u32 } else { here }
                } else if seen || o.whose[j] == 0 || o.whose[j] == 3 { here } else {
                    let turn = (q.z - 0.5) * if flat { 0.12 } else { 0.34 } * small;
                    let c = Vec2::new(l.y * w as f32, l.z * h as f32);
                    let v = Vec2::from_angle(turn).rotate(Vec2::new(x as f32, y as f32) - c) + c + Vec2::new(q.x - 0.5, q.y - 0.5) * (g.slid * small * 2.0 * self.fine);
                    let t = ji(v.x.round() as i32, v.y.round() as i32);
                    // (nobody has two faces)
                    if o.whose[t] == 2 && o.whose[j] != 2 || o.whose[t] == 0 { here } else { (i as u32) << 24 | t as u32 }
                };
            }
            let at = |j: usize| (&sights[(from[j] >> 24) as usize], (from[j] & 0xFF_FFFF) as usize);
            let whose = |j: usize| { let (o, t) = at(j); o.whose[t] };
            // (what has been pushed in lies deeper than what was there)
            let was = |j: usize| if o.whose[j] == 0 { 0.11 } else { let (o, t) = at(j); o.was[t].min(0.40) };
            let there = |j: usize| !flat || o.whose[j] != 0;
            let mut out = vec![Dab::default(); n];
            // ---- where one thing lies over another it is dark: along the edge of it, and less and less
            const R: i32 = 6;
            let place = |j: usize| { let (o, t) = at(j); o.place[t] };
            let gap: Vec<f32> = (0..n).map(|j| {
                if !there(j) { return 0.0; }
                let (x, y) = (j as i32 % w, j as i32 / w);
                let here = was(j);
                let mut k = 0.0f32;
                // (and an arm that lies flat on a knee has an outline all the same)
                if whose(j) == 1 && o.whose[j] == 1 {
                    let a = place(j);
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let q = ji(x + dx, y + dy);
                        if q == j || roots[q] != roots[j] || o.whose[q] != 1 || whose(q) == 0 { continue; }
                        let b = place(q);
                        if (a.1 != b.1 || a.0.distance_squared(b.0) > EDGED * EDGED) && (here, j) > (was(q), q) { k = 0.80; }
                    }
                }
                for dy in -R..=R { for dx in -R..=R {
                    let far = ((dx * dx + dy * dy) as f32).sqrt();
                    if far < 0.5 || far > R as f32 || x + dx < 0 || x + dx >= w || y + dy < 0 || y + dy >= h { continue; }
                    let q = ((y + dy) * w + x + dx) as usize;
                    if !there(q) { continue; }
                    let up = here - was(q) - 0.012 - 1.3 * far * one;
                    if up > 0.0 { k = k.max((up / 0.035).min(1.0) * (1.0 - (far - 1.0) / R as f32)); }
                } }
                k
            }).collect();
            for j in 0..n {
                let l = plates.own(roots[j]);
                // each plate has the light on it in its own way
                let tone = (l.z - 0.45) * if flat { 0.6 } else { 0.85 };
                if tone < 0.0 { out[j].lay(INK, -tone * 0.62, 0.5) } else { out[j].lay(EDGE, tone * 0.20, 0.5) }
                let k = gap[j];
                out[j].lay(INK, if k > 0.74 { 0.90 } else if k > 0.45 { 0.58 } else if k > 0.20 { 0.32 } else { 0.0 }, 0.35 + 0.3 * (1.0 - k));
                if o.whose[j] == 0 && !flat { out[j].lay(INK, if whose(j) == 0 { 0.7 } else { 0.42 }, 0.6); }
            }
            // ---- what stands up throws a shadow, from above and the left; and catches the light there
            for j in 0..n {
                let (x, y) = (j as i32 % w, j as i32 / w);
                let t = 0.25 + 0.5 * plates.own(roots[j]).y;
                if (1..=3).any(|k| tops[ji(x - k, y - k)] - tops[j] > 0.18 * g.proud * k as f32 + 0.0002) { out[j].lay(INK, 0.40, t); }
                if tops[j] - tops[ji(x - 1, y - 1)] > 0.14 * g.proud { out[j].lay(EDGE, 0.30, t); }
            }
            // ---- where the plates meet
            let mut wet: Vec<(i32, i32)> = vec![];
            for j in 0..n {
                let (a, b, e) = cells[i][j];
                let rb = plates.root(b);
                if roots[j] == rb || !there(j) { continue; }
                let k = (plates.both(roots[j], rb) * 5.31).fract();
                let upper = plates.own(roots[j]).x > plates.own(rb).x;
                let k2 = (k * 7.13).fract();
                let t = 0.12 + 0.76 * (k2 * 3.7).fract();
                let (x, y) = (j as i32 % w, j as i32 / w);
                let living = whose(j) == 2;
                let small = a.1 != WHOLE && b.1 != WHOLE;
                // (what has broken across a face is fine as a hair, and not everywhere)
                if living && (k2 > 0.55 || lot(x / 2, y / 2, p.seed ^ 61) < 0.16) { continue; }
                if small && lot(a.1.x ^ b.1.x, a.1.y ^ b.1.y ^ a.1.z ^ b.1.z, p.seed ^ 62) < 0.38 {
                    if e < one * 0.6 && upper { out[j].lay(EDGE, 0.22, t); }
                } else if k < g.seams || small {
                    let torn = k2 < g.torn && !living && !small;
                    let wide = if torn { one * (1.2 + 2.0 * soft(x as f32 * 0.16, y as f32 * 0.16, p.seed ^ 5 ^ i as u64)) } else { one * if living { 0.5 } else { 0.62 } };
                    if e < wide {
                        out[j].lay(INK, 1.0, t);
                        if d.chance(0.10) { wet.push((x, y)); }
                        if torn && e < wide - one * 0.6 && lot((x + y) / 6, (x - y).div_euclid(9), p.seed ^ 21) < 0.5 {
                            let c = CORDS[(lot((x + y) / 6, (x - y).div_euclid(9), p.seed ^ 22) * 5.0) as usize % 5];
                            out[j].lay(c, if (x + y) % 6 == 0 { 0.35 } else { 0.80 }, t);
                        }
                    } else if e < wide + one && upper && !living {
                        out[j].lay(EDGE, 0.44, t);
                    }
                }
            }
            // ---- the corners of a block have been against steel
            for j in 0..n {
                let (x, y) = (j as i32 % w, j as i32 / w);
                let rim = x.min(w - 1 - x).min(y).min(h - 1 - y);
                if rim < 2 && whose(j) != 2 && !flat {
                    let k = soft(x as f32 * 0.21, y as f32 * 0.21, p.seed ^ 31 ^ i as u64);
                    if k > 0.60 + rim as f32 * 0.14 { out[j].lay(EDGE, 0.24, 0.7); } else if k < 0.34 - rim as f32 * 0.12 { out[j].lay(INK, 0.72, 0.7); }
                }
            }
            // ---- oil stands in the folds, and has run out of them
            for (x, y) in wet {
                if !d.chance(g.oil) { continue; }
                let long = d.int(3, 5 + (26.0 * g.oil) as i32);
                let mut u = x;
                for k in 0..long {
                    let v = if stands { y + k } else { y };
                    if !stands { u += 1; }
                    if v >= h || u >= w { break; }
                    let j = (v * w + u) as usize;
                    if whose(j) == 2 && k > 2 || !there(j) { break; }
                    out[j].lay(OILY, if k + 2 >= long { 0.55 } else { 0.80 }, (0.55 + 0.02 * k as f32).min(0.95));
                    if stands && d.chance(0.06) { u = (u + if d.chance(0.5) { 1 } else { -1 }).clamp(0, w - 1); }
                }
            }
            for j in 0..n {
                if whose(j) == 2 || !there(j) { continue; }
                let (x, y) = (j as i32 % w, j as i32 / w);
                let e = cells[i][j].2;
                let m = soft(x as f32 * 0.09, y as f32 * 0.09, p.seed ^ 41 ^ i as u64) * 0.7 + soft(x as f32 * 0.31, y as f32 * 0.31, p.seed ^ 42 ^ i as u64) * 0.3;
                if m > 0.84 - 0.24 * g.oil - (0.02 - e).max(0.0) * 6.0 { out[j].lay(OILY, 0.62, (1.9 - m).clamp(0.5, 0.95)); }
                let m = soft(x as f32 * 0.07, y as f32 * 0.07, p.seed ^ 51 ^ i as u64);
                if lot(x, y, p.seed ^ 52 ^ i as u64) < (m - 0.45) * 0.9 * g.soot { out[j].lay(DUST, 0.55, 0.9); }
            }
            let deep: Vec<f32> = (0..n).map(|j| if flat { 0.004 * gap[j] + g.proud - tops[j] } else { 0.018 * gap[j] + g.proud * 1.2 - tops[j] }).collect();
            let mut v = Veil { w, h, px: out.iter().map(|c| [srgb(c.c[0]), srgb(c.c[1]), srgb(c.c[2]), (c.a * 255.0) as u8]).collect(), when: out.iter().map(|c| (c.t.clamp(0.0, 1.0) * 255.0) as u8).collect(), deep, from };
            self.tied(i, &mut v, o);
            v
        }).collect()
    }

    /// Wires round it, and the tag that hangs on them.
    fn tied(&self, i: usize, v: &mut Veil, o: &Sight) {
        if self.form == Form::Plate { return; }
        let (w, h) = (v.w, v.h);
        let mut put = |x: i32, y: i32, c: [f32; 3], a: f32| if x >= 0 && y >= 0 && x < w && y < h {
            let j = (y * w + x) as usize;
            let was = v.px[j];
            let mut d = Dab { c: [lin(was[0]), lin(was[1]), lin(was[2])], a: was[3] as f32 / 255.0, t: 1.0 };
            d.lay(c, a, 1.0);
            v.px[j] = [srgb(d.c[0]), srgb(d.c[1]), srgb(d.c[2]), (d.a * 255.0) as u8];
            v.when[j] = 255;
        };
        let mut d = Dice::new(self.p.seed ^ 0x3171E);
        for k in 0..self.g.wires {
            // round its middle, or over the top of it; never across the eyes
            let at = if self.g.wires == 1 { 0.86 } else { [0.86, 0.10, 0.55][k as usize % 3] } + d.range(-0.04, 0.04);
            let over = k == 2;
            let along = match (over, i) { (false, 0..=3) => Some(true), (true, 0 | 1 | 4 | 5) => Some(false), _ => None };
            let Some(level) = along else { continue };
            let long = if level { w } else { h };
            // (what is on the right in front is on the left behind)
            let at = if over && i == 1 { 1.0 - at } else { at };
            for u in 0..long {
                let q = (at * if level { h } else { w } as f32) as i32 + if (u / 9 + k as i32) % 4 == 0 { 1 } else { 0 };
                let hue = if u % 3 == 0 { 0.55 } else { 1.0 };
                let (a, b) = if level { ((u, q), (u, q + 1)) } else { ((q, u), (q + 1, u)) };
                put(a.0, a.1, WIRE.map(|c| c * hue), 1.0);
                put(b.0, b.1, INK, 0.75);
            }
        }
        if let (0, Some(n)) = (i, self.g.number) {
            let s = format!("{:04}", n % 10_000);
            let (tw, th) = (s.len() as i32 * 4 + 3, 9);
            let (x0, y0) = (w - tw - 4 - d.int(0, 4), h - th - 3);
            let _ = o;
            let mut t = Tile::blank(tw, th, crate::stuff::IRON);
            t.write(2, 2, &s, 1, [1, 2, 3, 255]);
            for y in 0..th { for x in 0..tw {
                let rim = x == 0 || y == 0 || x == tw - 1 || y == th - 1;
                if (x == 0 || x == tw - 1) && (y == 0 || y == th - 1) { continue; }
                let ink = t.px[(y * tw + x) as usize] == [1, 2, 3, 255];
                let k = if ink { 0.05 } else if rim { 0.55 } else { 0.86 + 0.2 * soft(x as f32 * 0.4, y as f32 * 0.4, self.p.seed ^ 3) };
                put(x0 + x, y0 + y, ZINC.map(|c| c * k), 1.0);
            } }
            for x in 0..tw - 2 { put(x0 + 1 + x, y0 + th, INK, 0.6); }
        }
    }
}

/// Where the picture of each side is on the sheet, and how large that is.
fn plan(d: &[(i32, i32)]) -> ([[i32; 4]; 6], i32, i32) {
    const RIM: i32 = 2;
    let mut at = [[0; 4]; 6];
    let (mut y, mut wide) = (0, 0);
    for row in d.chunks(3).enumerate() {
        let (mut x, mut high) = (0, 0);
        for (k, (w, h)) in row.1.iter().enumerate() {
            at[row.0 * 3 + k] = [x + RIM, y + RIM, *w, *h];
            x += w + 2 * RIM;
            high = high.max(h + 2 * RIM);
        }
        (wide, y) = (wide.max(x), y + high);
    }
    // (whatever is narrower than that is taken for a face: `person.gdshader`)
    (at, wide.max(128), y)
}

/// How many points of the painting a face would have if nothing lay across it.
fn spread(s: &Skin, q: &[Vec3], k: &Work) -> f32 {
    s.idx.chunks_exact(3).map(|t| {
        let v = [0, 1, 2].map(|z| q[t[z] as usize] / k.room);
        let f = &SIDES[if k.form == Form::Plate { 0 } else { side_of(v[0]) }];
        let (w, h) = dots(k.room, f, k.fine);
        let c = v.map(|v| Vec2::new(v.dot(f.right) * 0.5 * w as f32, v.dot(f.up) * 0.5 * h as f32));
        (c[1] - c[0]).perp_dot(c[2] - c[0]).abs() * 0.5
    }).sum()
}
/// And how many it has.
fn seen(v: &[Sight]) -> f32 {
    v.iter().map(|o| o.whose.iter().filter(|w| **w == 2).count()).sum::<usize>() as f32
}

impl Bale {
    /// How much of the face in it one sees from in front, of all there is of it: as much as the painting of the front has a hole for. (A little more than all of it, if it is bent.)
    pub fn looks_out(&self) -> f32 {
        let [x0, y0, w, h] = self.at[0];
        let gone = (y0..y0 + h).flat_map(|y| (x0..x0 + w).map(move |x| (y * self.body.w + x) as usize)).filter(|j| self.body.px[*j][3] < 128).count();
        let whole: f32 = self.face.idx.chunks_exact(3).map(|t| { let v = [0, 1, 2].map(|k| self.face.pos[t[k] as usize].truncate()); ((v[1] - v[0]).perp_dot(v[2] - v[0]) * 0.5).abs() }).sum();
        gone as f32 / (w * h).max(1) as f32 * self.room.x * self.room.y * 4.0 / whole.max(1e-5)
    }
}
/// Bake it. `skins`: whatever is in there as it was folded into the chamber, from its middle, cut fine enough. `living`: the last of them is a face, and
/// goes on being one.
pub fn bale(skins: &[Skin], living: bool, p: &Press, form: Form, g: &Grain) -> Bale {
    let now: Vec<Vec<Vec3>> = skins.iter().map(|s| s.pos.iter().map(|q| p.inside(*q)).collect()).collect();
    // ---- how large it has become: as large as the walls stand, and where there are none as far as it goes
    let reach = skins.iter().zip(&now).flat_map(|(s, q)| s.idx.iter().map(|i| q[*i as usize].abs())).fold(Vec3::splat(0.01), Vec3::max);
    let fine = if form == Form::Plate { FINE.min(300.0 / (reach.y * 2.0)) } else { FINE };
    let room = Vec3::from_array([0, 1, 2].map(|i| if p.now[i] < p.far.half[i] * REACH { p.now[i] } else { reach[i] + 5.0 / fine }));
    let mut k = Work { form, p, g, living, room, fine, sides: if form == Form::Plate { 2 } else { 6 }, clear: 0.0 };
    let mut see = k.sights(skins, &now);
    // (whoever is in there still has a face. If less than a third of it would be seen, because a shoulder or a visor has come to lie across it, that has given way)
    if let (true, Some(s), Some(q)) = (living, skins.last(), now.last()) {
        let whole = spread(s, q, &k);
        for clear in [0.35, 0.8, 2.1] {
            if seen(&see) >= whole * 0.34 { break; }
            k.clear = clear;
            see = k.sights(skins, &now);
        }
    }
    let veil = k.veils(&see);
    let (at, w, h) = plan(&see.iter().map(|s| (s.w, s.h)).collect::<Vec<_>>());
    let n = (w * h) as usize;
    let (mut sheet, mut over, mut when) = (vec![[0u8; 4]; n], vec![[0u8; 4]; n], vec![255u8; n]);
    for (i, (o, v)) in see.iter().zip(&veil).enumerate() {
        for y in -2..o.h + 2 {
            for x in -2..o.w + 2 {
                let j = (y.clamp(0, o.h - 1) * o.w + x.clamp(0, o.w - 1)) as usize;
                let (s, t) = (&see[(v.from[j] >> 24) as usize], (v.from[j] & 0xFF_FFFF) as usize);
                let (c, q) = (s.px[t], v.px[j]);
                let a = q[3] as f32 / 255.0;
                let z = ((at[i][1] + y) * w + at[i][0] + x) as usize;
                (over[z], when[z]) = (q, v.when[j]);
                let on = |c: [u8; 4]| -> [u8; 4] {
                    let glow = (204..252).contains(&c[3]);
                    let m: [u8; 3] = std::array::from_fn(|z| srgb(lin(c[z]) * (1.0 - a) + lin(q[z]) * a));
                    [m[0], m[1], m[2], if glow && a < 0.5 { c[3] } else { 255 }]
                };
                sheet[z] = match s.whose[t] {
                    2 => if a > 0.93 { [q[0], q[1], q[2], 255] } else { [0; 4] },
                    0 if form == Form::Plate => [0; 4],
                    0 => on([10, 8, 8, 255]),
                    3 => { let k = 0.8 + 0.5 * lot(x, y, p.seed ^ 81); [srgb(OILY[0] * k), srgb(OILY[1] * k), srgb(OILY[2] * k), 255] }
                    _ => on(c),
                };
            }
        }
    }
    let mut body = Skin { w, h, px: sheet, ..Skin::default() };
    if form == Form::Plate { flat_mesh(&mut body, &k, &see, &veil, &at) } else { block_mesh(&mut body, &k, &veil, &at) }
    // ---- and the face, a hair's breadth behind the painting
    let mut face = Skin::default();
    if let (true, Some(s), Some(q)) = (living, skins.last(), now.last()) {
        let back = if form == Form::Plate { Vec3::new(1.0, 1.0, 1.0 - (g.proud * 1.8 + 0.0015) / room.z) } else { Vec3::splat(1.0 - (g.proud * 2.4 + 0.004) / room.max_element()) };
        face = Skin { pos: q.iter().zip(&s.pos).map(|(v, _)| *v * back + Vec3::Z * if form == Form::Plate { bends(room, *v, p.seed) } else { 0.0 }).collect(), px: vec![], ..s.clone() };
    }
    Bale { body, face, veil: over, when, at, room }
}

/// The six sides of a block, so many squares to each.
fn block_mesh(body: &mut Skin, k: &Work, veil: &[Veil], at: &[[i32; 4]; 6]) {
    let cells = |half: f32| ((half * 2.0 / 0.042).round() as i32).clamp(4, 20);
    let n = [cells(k.room.x), cells(k.room.y), cells(k.room.z)];
    let knot = |f: &Side, a: i32, b: i32, na: i32, nb: i32| -> (IVec3, Vec3) {
        let s = f.n + f.right * (a as f32 / na as f32 * 2.0 - 1.0) + f.up * (b as f32 / nb as f32 * 2.0 - 1.0);
        ((s * 4096.0).round().as_ivec3(), s)
    };
    let dims = |f: &Side| { let d = |v: Vec3| if v.x != 0.0 { n[0] } else if v.y != 0.0 { n[1] } else { n[2] }; (d(f.right), d(f.up)) };
    // where every knot of the lattice has been pushed to, from however many sides it is on
    let mut push: FxHashMap<IVec3, Vec3> = FxHashMap::default();
    for (f, v) in SIDES.iter().zip(veil) {
        let (na, nb) = dims(f);
        for a in 0..=na {
            for b in 0..=nb {
                let (q, _) = knot(f, a, b, na, nb);
                // as deep as most of what is round it
                let (cx, cy) = ((a as f32 / na as f32 * v.w as f32) as i32, ((1.0 - b as f32 / nb as f32) * v.h as f32) as i32);
                let mut near: Vec<f32> = (0..25).map(|q| v.deep[((cy + q / 5 - 2).clamp(0, v.h - 1) * v.w + (cx + q % 5 - 2).clamp(0, v.w - 1)) as usize]).collect();
                near.sort_unstable_by(f32::total_cmp);
                *push.entry(q).or_insert(Vec3::ZERO) -= f.n * near[10];
            }
        }
    }
    for (i, f) in SIDES.iter().enumerate() {
        let (na, nb) = dims(f);
        for a in 0..na {
            for b in 0..nb {
                let base = body.pos.len() as u32;
                let mut q = [Vec3::ZERO; 4];
                for (z, (da, db)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
                    let (c, s) = knot(f, a + da, b + db, na, nb);
                    q[z] = s * k.room + push[&c];
                    let (u, v) = ((a + da) as f32 / na as f32 * at[i][2] as f32, (1.0 - (b + db) as f32 / nb as f32) * at[i][3] as f32);
                    body.pos.push(q[z]);
                    body.tint.push([255; 4]);
                    body.uv.push(Vec2::new((at[i][0] as f32 + u) / body.w as f32, (at[i][1] as f32 + v) / body.h as f32));
                }
                // (cut along whichever way it is folded less)
                let t = if (q[0] - q[2]).length() < (q[1] - q[3]).length() { [0, 2, 1, 0, 3, 2] } else { [1, 3, 2, 1, 0, 3] };
                body.idx.extend(t.map(|z| base + z));
            }
        }
    }
}
/// How far a plate stands out of its plane: it has been through rolls, and keeps a little of that.
fn bends(room: Vec3, p: Vec3, seed: u64) -> f32 {
    let h = |i: u64| (mix(seed ^ 0xBE4D ^ i) >> 40) as f32 / 16_777_216.0;
    let (x, y) = (p.x / room.x, p.y / room.y);
    let much = 0.004 + 0.014 * h(1);
    much * ((y * (1.4 + 1.6 * h(2)) + h(3) * 6.28).sin() + 0.5 * (x * (1.2 + h(4)) + h(5) * 6.28).sin()) * room.y.min(1.2)
}
/// Two sides and the edge between them.
fn flat_mesh(body: &mut Skin, k: &Work, see: &[Sight], veil: &[Veil], at: &[[i32; 4]; 6]) {
    const C: i32 = 8;
    let z0 = k.room.z;
    let up = |v: Vec3| v + Vec3::Z * bends(k.room, v, k.p.seed);
    let quad = |body: &mut Skin, q: [Vec3; 4], uv: [Vec2; 4]| {
        let base = body.pos.len() as u32;
        body.pos.extend(q);
        body.uv.extend(uv);
        body.tint.extend([[255; 4]; 4]);
        body.idx.extend([0, 2, 1, 0, 3, 2].map(|z| base + z));
    };
    for i in 0..2 {
        let (f, o, v) = (&SIDES[i], &see[i], &veil[i]);
        let on = |x: i32, y: i32| x >= 0 && y >= 0 && x < o.w && y < o.h && o.whose[(y * o.w + x) as usize] != 0;
        // (a point of its picture, as a place)
        let put = |x: i32, y: i32, deep: f32| up((f.right * (x as f32 / o.w as f32 * 2.0 - 1.0) + f.up * (1.0 - y as f32 / o.h as f32 * 2.0)) * k.room + f.n * (z0 - deep));
        let uv = |x: f32, y: f32| Vec2::new((at[i][0] as f32 + x) / body_w(at, see), (at[i][1] as f32 + y) / body_h(at, see));
        let deep = |x: i32, y: i32| { let mut n: Vec<f32> = (0..9).map(|q| v.deep[((y + q / 3 - 1).clamp(0, o.h - 1) * o.w + (x + q % 3 - 1).clamp(0, o.w - 1)) as usize]).collect(); n.sort_unstable_by(f32::total_cmp); n[4] };
        for y in (0..o.h).step_by(C as usize) {
            for x in (0..o.w).step_by(C as usize) {
                let (x1, y1) = ((x + C).min(o.w), (y + C).min(o.h));
                if !(y..y1).any(|v| (x..x1).any(|u| on(u, v))) { continue; }
                let c = [(x, y1), (x1, y1), (x1, y), (x, y)];
                quad(body, c.map(|(a, b)| put(a, b, deep(a, b))), c.map(|(a, b)| uv(a as f32, b as f32)));
            }
        }
        if i == 1 { continue; }
        // ---- the edge, as thick as it is: along every step of its outline, as far as that goes straight on
        let edge = |body: &mut Skin, a: (i32, i32), b: (i32, i32), c: (i32, i32)| {
            let t = uv(c.0 as f32 + 0.5, c.1 as f32 + 0.5);
            let (p, q) = (put(a.0, a.1, 0.0), put(b.0, b.1, 0.0));
            let back = Vec3::Z * (2.0 * z0);
            quad(body, [q + back, p + back, p, q], [t; 4]);
        };
        for y in 0..=o.h {
            let mut x = 0;
            while x < o.w {
                let (a, b) = (on(x, y - 1), on(x, y));
                if a == b { x += 1; continue; }
                let from = x;
                while x < o.w && (on(x, y - 1), on(x, y)) == (a, b) && x - from < 12 { x += 1; }
                let c = (from, if a { y - 1 } else { y });
                if a { edge(body, (from, y), (x, y), c) } else { edge(body, (x, y), (from, y), c) }
            }
        }
        for x in 0..=o.w {
            let mut y = 0;
            while y < o.h {
                let (a, b) = (on(x - 1, y), on(x, y));
                if a == b { y += 1; continue; }
                let from = y;
                while y < o.h && (on(x - 1, y), on(x, y)) == (a, b) && y - from < 12 { y += 1; }
                let c = (if a { x - 1 } else { x }, from);
                if a { edge(body, (x, y), (x, from), c) } else { edge(body, (x, from), (x, y), c) }
            }
        }
    }
}
fn body_w(at: &[[i32; 4]; 6], see: &[Sight]) -> f32 {
    ((0..see.len()).map(|i| at[i][0] + at[i][2] + 2).max().unwrap_or(0)).max(128) as f32
}
fn body_h(at: &[[i32; 4]; 6], see: &[Sight]) -> f32 {
    (0..see.len()).map(|i| at[i][1] + at[i][3] + 2).max().unwrap_or(1) as f32
}

/// A plate torn lengthwise, and what lies there afterwards: so many ribbons as broad as two fingers, over one another as they fell, with whatever was painted on
/// the plate still on them.
pub fn strips(b: &Bale, seed: u64) -> Skin {
    let mut out = Skin { w: b.body.w, h: b.body.h, px: b.body.px.clone(), ..Skin::default() };
    let mut d = Dice::new(seed ^ 0x57_121B5);
    let [x0, y0, w, h] = b.at[0];
    let fine = w as f32 / (b.room.x * 2.0).max(1e-3);
    let broad = ((0.042 * fine).round() as i32).max(3);
    let on = |x: i32, y: i32| x >= 0 && x < w && y >= 0 && y < h && b.body.px[((y0 + y) * b.body.w + x0 + x) as usize][3] > 127;
    let mut torn: Vec<(i32, i32, i32)> = vec![];
    for x in (0..w).step_by(broad as usize) {
        let mut from = None;
        for y in 0..=h {
            let there = (0..broad).filter(|i| on(x + i, y)).count() as i32 * 2 >= broad;
            match (there, from) {
                (true, None) => from = Some(y),
                (false, Some(f)) => { if y - f > broad * 2 { torn.push((x, f, y)); } from = None; }
                _ => {}
            }
        }
    }
    // (as they fell: the long ones across one another, the short ones wherever there was room)
    let heap = Vec2::new(0.34, 0.24) * (torn.len() as f32 / 40.0).sqrt().clamp(0.5, 1.6);
    let n = torn.len().max(1) as f32;
    d.shuffle(&mut torn);
    for (i, (x, a, z)) in torn.into_iter().enumerate() {
        let step = broad * 2;
        let k = ((z - a) / step).max(2);
        let long = (z - a) as f32 / fine / k as f32;
        let mut at = Vec3::new(d.near(0.0, heap.x), 0.0, d.near(0.0, heap.y));
        let (mut way, turn) = (d.range(0.0, TAU), d.near(0.0, 0.9));
        let (high, waves, off) = (0.012 + 0.16 * i as f32 / n * d.range(0.5, 1.0), d.range(7.0, 16.0), d.range(0.0, TAU));
        let (roll, twist) = (d.near(0.0, 0.7), d.near(0.0, 0.5));
        let base = out.pos.len() as u32;
        for j in 0..=k {
            let s = j as f32 * long;
            let u = j as f32 / k as f32;
            // (it lies on what is under it, less and less high towards the rim of the heap, and springs up a little)
            let rim = (1.0 - Vec2::new(at.x / heap.x, at.z / heap.y).length() * 0.42).clamp(0.05, 1.0);
            let y = high * rim + 0.022 * ((s * waves + off).sin() + 1.0) * rim.sqrt() + 0.004;
            let dir = Vec3::new(way.cos(), 0.0, way.sin());
            let side = Vec3::Y.cross(dir);
            let r = roll + twist * (u - 0.5) * 3.0;
            let across = (side * r.cos() + Vec3::Y * r.sin()) * (broad as f32 / fine * 0.5);
            let y = y.max(across.y.abs() + 0.002);
            for e in [-1.0f32, 1.0] {
                out.pos.push(Vec3::new(at.x, y, at.z) + across * e);
                let v = Vec2::new(x0 as f32 + x as f32 + broad as f32 * (0.5 + 0.46 * e), y0 as f32 + (a as f32 + u * (z - a) as f32).clamp(a as f32 + 0.5, z as f32 - 0.5));
                out.uv.push(v / Vec2::new(b.body.w as f32, b.body.h as f32));
                out.tint.push([255; 4]);
            }
            at += dir * long;
            // (at the edge of the heap it turns back)
            let out_there = Vec2::new(at.x / heap.x, at.z / heap.y);
            way += turn * long * 4.0 + if out_there.length() > 1.5 { let q = ((-at.z).atan2(-at.x) - way).rem_euclid(TAU); (if q > PI { q - TAU } else { q }) * 0.55 } else { 0.0 };
            if j > 0 {
                let i = base + j as u32 * 2;
                out.idx.extend([i - 2, i, i - 1, i - 1, i, i + 1]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::squash::Far;

    /// A sheet, so high and so wide, that looks out in front from so far before the middle.
    fn sheet(half: f32, z: f32) -> Skin {
        let c = [[-half, -half], [half, -half], [half, half], [-half, half]];
        Skin { pos: c.iter().map(|c| Vec3::new(c[0], c[1], -z)).collect(), uv: vec![Vec2::ZERO; 4], tint: vec![[255; 4]; 4], idx: vec![0, 2, 1, 0, 3, 2], w: 1, h: 1, px: vec![[90, 90, 90, 255]], ..Skin::default() }
    }
    /// Whoever is in there looks out: a plate that lies across a face gives way; and where nothing lies across it nothing is different.
    #[test]
    fn whoever_is_in_there_looks_out() {
        let half = Vec3::splat(0.3);
        for (before, name) in [(0.29f32, "a plate before it"), (0.10, "nothing before it")] {
            let skins = [sheet(0.28, before), sheet(0.12, 0.20)];
            let far = Far::of(skins.iter().flat_map(|s| s.pos.clone())).into(half);
            let b = bale(&skins, true, &Press::shut(&far, 7), Form::Block, &Grain::of(7, Form::Block));
            let holes = b.body.px.iter().filter(|c| c[3] < 128).count();
            assert!(holes > 40, "{name}: one sees {holes} points of a face");
        }
    }
}
