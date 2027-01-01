//! Roofs, by how high they are.
//!
//! A roof is a height over every place: so much for each step in from the eaves, a little less where it kicks up over the
//! street, more where it is steep. Where two of them meet, the higher one is there, and there is the valley. Nobody has to think
//! of valleys. What is drawn of it takes, in every block, the shape that fits it best (`kit::fitting`), so that a slope of any
//! steepness looks laid and not stacked; and where a wall goes up under it to the ridge, there is a gable, and somebody has
//! to think of something to do with that (`Build::gables`).

use super::wall::Face;
use super::Build;
use crate::civ::canvas::KEEP;
use crate::civ::own::kit::fitting;
use crate::civ::style::Roof;
use crate::world::block::*;

/// The cross-section of a roof, from the wall inward.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    /// Two sides, so much up for one in.
    Gable(f32),
    /// Four.
    Hip(f32),
    /// Two, and the ends leaning back at the top: how much of the height they begin at.
    Jerkin(f32, f32),
    /// Steep first and then shallow, on two sides: a barn.
    Gambrel,
    /// The same on four, and the steep part a storey high.
    Mansard(f32),
    /// Round: how high for how wide.
    Barrel(f32),
    /// Falling in a curve and turned up at the corners.
    Swept(f32),
    /// The same with a gable riding on top of it.
    Irimoya(f32),
    /// The hull of a ship, upside down.
    Hull(f32),
    /// Teeth, glass on the steep side of each: how long a tooth.
    Saw(i32),
    /// One side only, falling toward N E S W.
    Shed(f32, usize),
    /// To a point, over something square.
    Pyramid(f32),
    /// To a point, over something with eight sides, or round.
    Cone(f32),
    /// A bowl, upside down: how high for how wide.
    Dome(f32),
    /// None: a deck with something round it.
    Flat,
}
impl Form {
    /// What it is taken for from far off, and by whoever furnishes attics.
    pub fn plain(self) -> Roof {
        match self {
            Form::Gable(p) | Form::Jerkin(p, _) => if p > 1.4 { Roof::Steep } else { Roof::Gable },
            Form::Hip(_) => Roof::Hip,
            Form::Gambrel => Roof::Barn,
            Form::Mansard(_) => Roof::Mansard,
            Form::Barrel(_) | Form::Hull(_) => Roof::Vault,
            Form::Swept(_) | Form::Irimoya(_) => Roof::Swept,
            Form::Saw(_) => Roof::Saw,
            Form::Shed(..) => Roof::Shed,
            Form::Pyramid(p) | Form::Cone(p) => if p > 1.6 { Roof::Spire } else { Roof::Hip },
            Form::Dome(_) => Roof::Dome,
            Form::Flat => Roof::Flat,
        }
    }
}

/// A roof over a rectangle.
#[derive(Clone, Copy, Debug)]
pub struct Top {
    pub form: Form,
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
    /// the first row of blocks over the wall
    pub base: i32,
    /// does the ridge go from left to right, seen from the street
    pub along_x: bool,
    /// how far it hangs over, N E S W
    pub over: [f32; 4],
    /// what it is laid with, if not with what the rest of the house is
    pub m: Option<Id>,
}

/// Where on a roof a place is.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub y: f32,
    /// steps down from the ridge, and in from the edge that lies nearest
    pub ridge: f32,
    pub rim: f32,
    /// is that edge over a gable?
    pub verge: bool,
}

/// A wall that goes up under a roof to its ridge.
#[derive(Clone, Copy, Debug)]
pub struct Gable {
    /// the wall under it, as wide as the roof
    pub q: Face,
    /// the middle of it, and its highest block
    pub u: i32,
    pub y: i32,
    pub base: i32,
    pub m: Id,
}

impl Top {
    /// The roof over a wing, with the same eaves all round.
    pub fn over(form: Form, (x0, z0, x1, z1): (i32, i32, i32, i32), base: i32, along_x: bool, eave: f32) -> Top {
        Top { form, x0, z0, x1, z1, base, along_x, over: [eave; 4], m: None }
    }
    pub fn span(&self) -> (f32, f32) {
        ((self.x1 - self.x0 + 1) as f32, (self.z1 - self.z0 + 1) as f32)
    }
    /// How high it is over a place, if there is any of it there.
    pub fn at(&self, x: f32, z: f32) -> Option<Spot> {
        // from each wall inward: N E S W
        let d = [z - self.z0 as f32, self.x1 as f32 + 1.0 - x, self.z1 as f32 + 1.0 - z, x - self.x0 as f32];
        if (0..4).any(|i| d[i] < -self.over[i]) {
            return None;
        }
        let (w, l) = self.span();
        let b = self.base as f32;
        // across the ridge, from the nearer eave, and along it, from the nearer end; and half of the one and of the other
        let (a, e, half, long) = if self.along_x { (d[0].min(d[2]), d[1].min(d[3]), l * 0.5, w * 0.5) } else { (d[1].min(d[3]), d[0].min(d[2]), w * 0.5, l * 0.5) };
        let rim = (0..4).map(|i| d[i] + self.over[i]).fold(f32::MAX, f32::min);
        let verge = e < a;
        // over the street a roof kicks up a little
        let kick = |t: f32, p: f32| if t < 0.0 { t * p.min(0.75) } else { t * p };
        let spot = |y: f32, ridge: f32, verge: bool| Some(Spot { y: b + y, ridge, rim, verge });
        match self.form {
            Form::Flat => None,
            Form::Gable(p) => spot(kick(a, p), half - a, verge),
            Form::Jerkin(p, from) => {
                let (h, top) = (kick(a, p), half * p);
                let end = top * from + e.max(-9.0) * p * 1.15;
                spot(h.min(end.max(-0.4)), half - a, verge)
            }
            Form::Hip(p) => { let t = a.min(e); spot(kick(t, p), (half - a).min((long.min(half) - e).max(0.0) + 9.0), false) }
            Form::Gambrel => {
                let knee = (half * 0.42).max(1.0);
                spot(if a < knee { kick(a, 2.0) } else { knee * 2.0 + (a - knee) * 0.75 }, half - a, verge)
            }
            Form::Mansard(h) => {
                let t = a.min(e);
                let steep = 2.6;
                let knee = h / steep;
                spot(if t < 0.0 { t * 0.5 } else if t < knee { t * steep } else { h + (t - knee) * 0.34 }, half.min(long) - t, false)
            }
            Form::Barrel(k) => {
                if a < 0.0 { return None }
                let t = (1.0 - a / half).clamp(0.0, 1.0);
                spot((1.0 - t * t).max(0.0).sqrt() * half * k, half - a, verge)
            }
            Form::Swept(p) => {
                let t = a.min(e);
                spot(self.lift(d, sweep(t, p)), half - a, false)
            }
            Form::Irimoya(p) => {
                // the skirt goes round all four sides; over it stands a gable, a little steeper
                let skirt = (half * 0.42).clamp(1.5, 3.5);
                let t = a.min(e);
                let low = sweep(t.min(skirt), p);
                if e < skirt { return spot(self.lift(d, low), half - a, false) }
                spot(low.max(sweep(a, p)), half - a, e - skirt < 1.0)
            }
            Form::Hull(k) => {
                // fore and aft it draws in, and the keel rises
                let t = (1.0 - e.max(0.0) / long).clamp(0.0, 1.0);
                let s = half * (1.0 - 0.52 * t.powi(4)) + 0.6;
                let off = (half - a) / s;
                if off > 1.0 { return None }
                spot((1.0 - off.powf(2.4)) * half * k + 1.6 * t.powi(5) * (1.0 - off), half - a, verge)
            }
            Form::Saw(n) => {
                if (0..4).any(|i| d[i] < 0.0) { return None }
                let n = n as f32;
                let t = if self.along_x { (x - self.x0 as f32).rem_euclid(n) } else { (z - self.z0 as f32).rem_euclid(n) };
                spot(t * (3.2 / n) + 0.4, 9.0, false)
            }
            Form::Shed(p, to) => { let t = [l - d[2], w - d[3], l - d[0], w - d[1]][to]; spot(t * p + 0.5, 9.0, false) }
            Form::Pyramid(p) => { let t = a.min(e); spot(kick(t, p), half.min(long) - t, false) }
            Form::Cone(p) => {
                let (cx, cz) = ((self.x0 + self.x1 + 1) as f32 * 0.5, (self.z0 + self.z1 + 1) as f32 * 0.5);
                let r = half.min(long) + self.over[0].max(self.over[2]);
                let q = (x - cx).hypot(z - cz);
                if q > r + 0.2 { return None }
                Some(Spot { y: b + (r - q) * p - self.over[0] * p * 0.6, ridge: q, rim: r - q, verge: false })
            }
            Form::Dome(k) => {
                let (cx, cz) = ((self.x0 + self.x1 + 1) as f32 * 0.5, (self.z0 + self.z1 + 1) as f32 * 0.5);
                let r = half.min(long);
                let q = (x - cx).hypot(z - cz);
                if q > r + 0.15 { return None }
                Some(Spot { y: b + (1.0 - (q / r).powi(2)).max(0.0).sqrt() * r * k, ridge: q, rim: r - q, verge: false })
            }
        }
    }
    /// The corners of a swept roof are turned up.
    fn lift(&self, d: [f32; 4], y: f32) -> f32 {
        let (ns, ew) = ((d[0] + self.over[0]).min(d[2] + self.over[2]), (d[1] + self.over[1]).min(d[3] + self.over[3]));
        let near = (1.0 - (ns + ew) / 5.0).max(0.0);
        y + near * near * 1.9
    }
}
/// Rises slowly at first, and then does not.
fn sweep(t: f32, p: f32) -> f32 {
    if t < 0.0 { t * 0.42 } else { p * (0.62 * t + 0.085 * t * t).min(t * 1.55) }
}

impl Build<'_> {
    /// Lay every roof there is (`tops`), and the walls under them up to where they are.
    pub fn roofing(&mut self) {
        let tops = self.tops.clone();
        if tops.iter().all(|t| t.form == Form::Flat) {
            return;
        }
        let (w, d) = (self.k.w, self.k.d);
        let (ys, n) = (self.sh.ys.clone(), self.sh.storeys());
        // the highest there is over each quarter of a cell
        let up = |x: f32, z: f32| tops.iter().enumerate().filter_map(|(i, t)| t.at(x, z).map(|s| (i, s))).max_by(|a, b| a.1.y.total_cmp(&b.1.y));
        let mut high: Vec<[f32; 4]> = vec![[f32::NAN; 4]; (w * d) as usize];
        let mut kind: Vec<Option<(usize, Spot)>> = vec![None; (w * d) as usize];
        for z in 0..d {
            for x in 0..w {
                let i = (z * w + x) as usize;
                for (k, h) in high[i].iter_mut().enumerate() {
                    if let Some((_, s)) = up(x as f32 + 0.25 + 0.5 * (k & 1) as f32, z as f32 + 0.25 + 0.5 * (k >> 1) as f32) {
                        *h = s.y;
                    }
                }
                kind[i] = up(x as f32 + 0.5, z as f32 + 0.5).or_else(|| (0..4).find_map(|k| up(x as f32 + 0.25 + 0.5 * (k & 1) as f32, z as f32 + 0.25 + 0.5 * (k >> 1) as f32)));
            }
        }
        let least = |i: usize| high[i].iter().copied().filter(|h| h.is_finite()).fold(f32::MAX, f32::min);
        let most = |i: usize| high[i].iter().copied().filter(|h| h.is_finite()).fold(f32::MIN, f32::max);
        for z in 0..d {
            for x in 0..w {
                let i = (z * w + x) as usize;
                let Some((t, s)) = kind[i] else { continue };
                // the storey whose walls it stands on here, if any
                let under = (0..n).rev().find(|f| self.sh.mask(*f, x, z));
                let floor = under.map_or(0, |f| ys[f as usize + 1]);
                let own = least(i);
                // down to where the lowest beside it begins, or one would see in between the courses; and no thicker than that
                // (a roof far below is another roof, and there is a wall between them or nothing)
                let low = DIR.iter().filter_map(|(a, b)| { let (p, q) = (x + a, z + b); (p >= 0 && q >= 0 && p < w && q < d).then(|| (q * w + p) as usize) }).filter(|j| kind[*j].is_some_and(|k| k.0 == t) || most(*j) > own - 2.2).map(most).filter(|v| *v > f32::MIN).fold(own, f32::min);
                let from = ((low - 0.05).floor() as i32).min((own - 0.55).floor() as i32).max(floor + 1);
                let most = most(i);
                let m = self.tile(&tops[t], &s, x, z);
                for y in from..=most.ceil() as i32 {
                    // which eighths of the block are under it
                    let mut w8 = 0u8;
                    for (k, h) in high[i].iter().enumerate() {
                        for v in 0..2 {
                            if h.is_finite() && y as f32 + 0.25 + 0.5 * v as f32 <= *h + 0.06 {
                                w8 |= 1 << (k + 4 * v);
                            }
                        }
                    }
                    if w8 == 0 {
                        continue;
                    }
                    let Some(form) = (if w8 == 255 { Some(shape::CUBE) } else { fitting(w8) }) else { continue };
                    let was = self.k.c.get(x, y, z);
                    if was == KEEP || was == AIR {
                        self.k.c.put(x, y, z, st(m, form));
                    }
                }
                // what is between the topmost floor and the roof is a loft
                if let Some(f) = under {
                    let wall = self.sh.boundary(f, x, z);
                    let gable = self.m.gable;
                    for y in floor + 1..from {
                        if self.k.c.get(x, y, z) == KEEP {
                            self.k.c.put(x, y, z, if wall { gable } else { AIR });
                        }
                    }
                }
            }
        }
        // whoever has something to hang in a gable has to know where there is one
        for q in self.faces_last() {
            let y = q.hi;
            let top = |u: i32| (y + 1..self.k.c.h).take_while(|k| { let s = self.see(&q, u, *k, 0); s != KEEP && id(s) == self.m.gable }).last().unwrap_or(y);
            let Some(u) = (0..q.len).max_by_key(|u| (top(*u) * 64 - (2 * u - q.len + 1).abs(), -*u)) else { continue };
            if top(u) >= y + 2 {
                self.gables.push(Gable { q, u, y: top(u), base: y, m: self.m.gable });
            }
        }
    }
    /// The walls that have nothing on them but a roof.
    pub fn faces_last(&self) -> Vec<Face> {
        (0..self.sh.storeys()).flat_map(|f| self.faces(f)).filter(|q| q.last && q.len >= 3).collect()
    }
    /// What a roof is laid with at a place: the ridge, the edges, and a course here and there of something else.
    fn tile(&self, t: &Top, s: &Spot, x: i32, z: i32) -> Id {
        let m = t.m.unwrap_or(self.m.roof);
        if s.rim < 0.62 && s.verge {
            return self.m.verge;
        }
        if s.ridge < 0.62 && !matches!(t.form, Form::Saw(_) | Form::Shed(..) | Form::Barrel(_) | Form::Dome(_)) {
            return self.m.ridge;
        }
        if let Form::Saw(n) = t.form {
            let k = if t.along_x { x - t.x0 } else { z - t.z0 }.rem_euclid(n);
            return if k == n - 1 { self.m.trim } else { m };
        }
        (self.m.bond)(m, x, s.y.round() as i32, z, s)
    }
    /// Something on the very top of a roof: a knob of `m` on a stalk, and under it a little house of glass if it is large enough to
    /// have a light in it.
    pub fn crest(&mut self, t: &Top, m: Id, lit: bool) {
        let (cx, cz) = ((t.x0 + t.x1) / 2, (t.z0 + t.z1) / 2);
        let Some(top) = (1..self.k.c.h).rev().find(|y| !matches!(self.k.c.get(cx, *y, cz), KEEP | AIR)) else { return };
        let mut y = top + 1;
        if lit {
            for k in 0..2 {
                self.k.put(cx, y + k, cz, if k == 0 { st(GLASS_AMBER, shape::CUBE) } else { st(m, shape::SLAB) });
            }
            self.k.put(cx, y - 1, cz, LAMP_WARM);
            y += 2;
        }
        self.k.soft(cx, y, cz, st(m, shape::WALL));
        self.k.soft(cx, y + 1, cz, st(m, shape::THIN));
        self.k.soft(cx, y + 2, cz, st(m, shape::THIN));
    }
    /// How high a roof is over a cell.
    pub fn eaves(&self, x: i32, z: i32) -> Option<f32> {
        self.tops.iter().filter_map(|t| t.at(x as f32 + 0.5, z as f32 + 0.5)).map(|s| s.y).max_by(f32::total_cmp)
    }

    /// A window that stands up out of a roof, over the wall `q`: its middle, its sill, and how deep it goes back into the slope.
    #[allow(clippy::too_many_arguments)]
    pub fn dormer(&mut self, q: &Face, u: i32, half: i32, y: i32, back: i32, wall: Id, roof: Id, glass: Id) {
        let high = 2;
        for o in -back..=0 {
            for k in -half - 1..=half + 1 {
                // the cheeks, and its own little roof
                let (x, z) = q.at(u + k, o);
                if !self.k.c.inside(x, y, z) {
                    continue;
                }
                let buried = |b: &Self, y: i32| { let s = b.k.c.get(x, y, z); s != KEEP && s != AIR };
                if k.abs() <= half {
                    for h in 0..high {
                        if !buried(self, y + h) || o == 0 {
                            let s = if o == 0 && k.abs() < half.max(1) || o == 0 && half == 0 { pane_of(glass) } else if k.abs() == half || o == 0 { wall } else { AIR };
                            self.put(q, u + k, y + h, o, s);
                        }
                    }
                }
                let rise = half + 1 - k.abs();
                let at = y + high + rise - 1;
                for h in y + high..=at {
                    if buried(self, h) {
                        continue;
                    }
                    let s = if h < at { wall } else if k == 0 { st(roof, shape::SLAB) } else { super::wall::stair(roof, if k < 0 { E } else { W }) };
                    self.put(q, u + k, h, o, s);
                }
            }
        }
    }
}
fn pane_of(m: Id) -> State {
    super::wall::pane(m)
}
