//! Somebody being made: their measures, the sheet they are painted on, and the corners there are so far.
//!
//! Everything on them is built with a handful of tools. [`Maker::loft`] draws blocks through rings, four flat sides to each length, every edge an edge; that is what everybody is made of,
//! and what they wear. [`Maker::piece`] is a plain block, tapered or turned: hair, buckles, soles. [`Maker::strand`] is a row of links that hangs and swings, each end from the one above.
//! Everything is measured in squares from the joint it hangs on, and every corner follows up to four bones.

use super::dye::*;
use super::rings::*;
use super::sheet::*;
use super::strand::{Hang, Row, Strand};
use crate::body::build::{descends, PersonLook};
use crate::body::mesh::{Builder, V, W};
use crate::body::skeleton::B;
use crate::color::Rgb;
use crate::rng::Rng;
use glam::{EulerRot, Quat, Vec2, Vec3};
use rustc_hash::FxHashMap;

/// Kept clear of the edge of a picture, so that nobody sees what is painted beside it, squares.
const EDGE: f32 = 0.02;

/// Where the picture comes from that something is covered with.
#[derive(Clone, Copy)]
pub enum Skin {
    /// that part of the body, or what lies over it: each row of a ring is a row of the picture
    Plot(Plot, bool),
    /// these sides, from the first ring to the last
    Faces(Faces),
}

/// Blocks through rings.
pub struct Loft<'a> {
    pub on: J,
    pub rings: &'a [Ring],
    pub skin: Skin,
    /// how much further out it lies than the ring says: sideways, forward, back and up. Told the ring, and how far down it is, 0..1
    pub grow: Option<&'a dyn Fn(&Ring, f32) -> [f32; 4]>,
    pub top: bool,
    pub bottom: bool,
    /// sides that are left open
    pub skip: &'a [Side],
    pub sh: f32,
    /// how much light gets to a place
    pub ao: Option<&'a dyn Fn(Side, &Ring) -> f32>,
    /// the front of it is a living face
    pub face: bool,
}
impl<'a> Loft<'a> {
    pub fn new(on: J, rings: &'a [Ring], skin: Skin) -> Loft<'a> {
        Loft { on, rings, skin, grow: None, top: false, bottom: false, skip: &[], sh: 1.0, ao: None, face: false }
    }
}

/// How a block is set.
#[derive(Clone, Copy)]
pub struct Set<'a> {
    /// turned about its middle (or about `about`), in the order `order`
    pub rot: [f32; 3],
    pub order: EulerRot,
    /// (or as somebody has worked it out)
    pub turn: Option<Quat>,
    pub about: Option<Vec3>,
    /// how wide and how deep its lower end is of its upper one, and how far that is moved
    pub taper: [f32; 2],
    pub shear: [f32; 2],
    pub skip: &'a [Side],
    pub sh: f32,
    /// how light its lower end is, when that is not the same
    pub low: Option<f32>,
    /// the bones it follows, if not only the joint it is on; and its lower end, if not the same
    pub w: Option<W>,
    pub w_low: Option<W>,
}
impl Default for Set<'_> {
    fn default() -> Self {
        Set { rot: [0.0; 3], order: EulerRot::XYZ, turn: None, about: None, taper: [1.0; 2], shear: [0.0; 2], skip: &[], sh: 1.0, low: None, w: None, w_low: None }
    }
}

pub struct Maker<'a> {
    /// what hangs over their legs hides what is under it from so high up, and so far down, texels: there they are a little slimmer than they are, and nothing comes through it. (While `slim` says
    /// so: what hangs there is not under itself)
    pub hides: Option<(f32, f32)>,
    pub slim: bool,
    /// only what has come off them is made, and not whoever it came off (`folk::piece`)
    pub only: bool,
    pub look: &'a PersonLook,
    pub st: Stand,
    pub r: Rings,
    pub s: Sheet,
    pub b: Builder,
    pub f: Builder,
    pub strands: Vec<Strand>,
    /// where the links are, squares
    links: Vec<(B, Vec3)>,
    row: Row,
    pub dice: Rng,
    pub seed: i32,
    /// their skin, and what it goes to where blood is near and where there is shade
    pub skin: Tint,
    pub warm: Tint,
    pub rose: Tint,
    /// bones that are not there any more, with everything that hung on them
    pub gone: [bool; crate::body::skeleton::NB],
    /// what is worn on the head, as far as the hair has to know of it, and as far as the hair has got (`hats`, `locks`)
    pub head: super::HeadRoom,
    /// strips that have been painted already, and how many tiles have been
    pub strips: FxHashMap<(Rgb, i32, u64, i32), Faces>,
    pub tiles: i32,
}

/// So much light, as the colour a corner is laid over with: what is tucked away is cool before it is dark.
fn light(sh: f32) -> [u8; 4] {
    if sh >= 0.999 { return [255; 4]; }
    let s = sh.clamp(0.0, 1.0);
    let q = |shade: f32| ((s * (1.0 - 0.6 * (1.0 - s) * (1.0 - shade))) * 255.0).clamp(0.0, 255.0) as u8;
    [q(0.86), q(0.90), q(1.08), 255]
}

impl<'a> Maker<'a> {
    pub fn new(look: &'a PersonLook, st: Stand) -> Maker<'a> {
        let r = Rings::of(&st);
        let skin = of(crate::body::tone::skin(look.pheno.skin));
        let mut gone = [false; crate::body::skeleton::NB];
        if !look.severed.is_empty() { for (i, g) in gone.iter_mut().enumerate() { let b = B::from_index(i); *g = look.severed.iter().any(|c| descends(b, *c)); } }
        Maker {
            hides: None, slim: true, only: false, look, r, s: Sheet::new(st.m.form.slim()), st, b: Builder::default(), f: Builder::default(), strands: vec![], links: vec![], row: Row::default(), dice: Rng::new(look.seed ^ 0xF01C), seed: (look.seed % 99_991) as i32 + 7,
            skin, warm: mix(skin, tint(228.0, 108.0, 104.0), 0.27), rose: mix(ramp(skin, -0.22), tint(206.0, 118.0, 124.0), 0.3), gone, head: Default::default(), strips: Default::default(), tiles: 0,
        }
    }
    pub fn m(&self) -> &super::measure::Measure {
        &self.st.m
    }
    /// Where a shape's nought is that hangs there, squares.
    pub fn at(&self, j: J) -> Vec3 {
        match j { J::On(_, i) => self.links[i].1, j => self.st.at(j) }
    }

    /// A bone by itself, at a place on a joint.
    pub fn bone(&mut self, b: B, on: J, at: Vec3) -> J {
        let at = self.at(on) + at;
        self.links.push((b, at));
        J::On(b, self.links.len() - 1)
    }
    /// So many links, hung from a place on the head, the chest or the hips. Each goes its own way (squares, as it hangs when nothing pulls at it). When there are no more of them left it is
    /// one stiff thing.
    pub fn strand(&mut self, on: J, at: Vec3, links: &[Vec3], how: Hang) -> Vec<J> {
        let from = match on.bone() { B::Head => B::Head, B::Pelvis => B::Pelvis, _ => B::Chest };
        let start = self.at(on) + at;
        let Some(first) = self.row.take(from, links.len()) else {
            // (hung where they would be, and going with whatever they hang from)
            let mut p = start;
            return links.iter().map(|l| { self.links.push((from, p)); p += *l; J::On(from, self.links.len() - 1) }).collect();
        };
        let mut p = start;
        let mut out = Vec::with_capacity(links.len());
        for (i, l) in links.iter().enumerate() {
            let b = B::from_index(first.i() + i);
            self.links.push((b, p));
            out.push(J::On(b, self.links.len() - 1));
            p += *l;
        }
        let k = self.st.k;
        self.strands.push(Strand { from, first, at: start * k, links: links.iter().map(|l| *l * k).collect(), how });
        out
    }

    fn corner(&self, p: Vec3, uv: Vec2, w: W, sh: f32) -> V {
        let mut p = p * self.st.k;
        if let Some((top, len)) = self.hides.filter(|_| self.slim) {
            let t = (top - p.y) / len.max(0.1);
            let hid = ((t - 0.03) / 0.08).clamp(0.0, 1.0) * ((0.80 - t) / 0.18).clamp(0.0, 1.0);
            // (a hand beside the hips is not under anything)
            let legs = [B::Pelvis, B::ThighL, B::ThighR, B::ShinL, B::ShinR].map(|b| b as u8);
            if hid > 0.0 && w.0.iter().all(|(b, n)| *n <= 0.0 || legs.contains(b)) { (p.x, p.z) = (p.x * (1.0 - 0.085 * hid), p.z * (1.0 - 0.085 * hid)); }
        }
        V { p, uv, w, c: light(sh) }
    }
    /// Has what this follows been taken off them?
    fn lost(&self, ws: &[W; 4]) -> bool {
        if self.look.severed.is_empty() { return false; }
        let n: f32 = ws.iter().flat_map(|w| w.0).filter(|(b, _)| self.gone[*b as usize]).map(|(_, k)| k).sum();
        (n > 2.0) != self.only
    }
    /// One flat side of something: its corners, upper left, upper right, lower right and lower left, as one sees it from outside, in squares from the ground.
    pub fn quad(&mut self, [tl, tr, br, bl]: [Vec3; 4], r: Rect, ws: [W; 4], sh: [f32; 4]) {
        if self.lost(&ws) { return; }
        let u = U as f32;
        let (e, f) = (EDGE.min(r[2].abs() / 4.0) * r[2].signum(), EDGE.min(r[3].abs() / 4.0) * r[3].signum());
        let (u0, u1, v0, v1) = ((r[0] + e) * u, (r[0] + r[2] - e) * u, (r[1] + f) * u, (r[1] + r[3] - f) * u);
        let (a, b, c, d) = (self.corner(tl, Vec2::new(u0, v0), ws[0], sh[0]), self.corner(tr, Vec2::new(u1, v0), ws[1], sh[1]), self.corner(br, Vec2::new(u1, v1), ws[2], sh[2]), self.corner(bl, Vec2::new(u0, v1), ws[3], sh[3]));
        self.b.quad(a, d, c, b);
    }

    pub fn loft(&mut self, o: &Loft) {
        let at = self.at(o.on);
        let n = o.rings.len();
        if n < 2 { return; }
        struct Cut { p: [Vec3; 4], w: W, sh: f32, r: f32, q: Ring }
        // (their right in front, their left in front, left behind, right behind)
        let cuts: Vec<Cut> = o.rings.iter().enumerate().map(|(i, q)| {
            let g = o.grow.map_or([0.0; 4], |f| f(q, i as f32 / (n - 1) as f32));
            let (w, wb) = (q.w * 0.5 + g[0], q.wb.unwrap_or(q.w) * 0.5 + g[0]);
            let (x, y, f, b) = (at.x + q.x, at.y + q.y + g[3], at.z + q.f - g[1], at.z + q.b + g[2]);
            Cut { p: [Vec3::new(x + w, y, f), Vec3::new(x - w, y, f), Vec3::new(x - wb, y, b), Vec3::new(x + wb, y, b)], w: q.on, sh: q.sh * o.sh, r: q.r, q: *q }
        }).collect();
        let (r0, rn) = (cuts[0].r, cuts[n - 1].r);
        let rect = |s: Side, a: f32, b: f32| -> Option<Rect> {
            match &o.skin {
                Skin::Plot(p, over) => { let f = p.faces(*over)[s.i()]?; Some([f[0], f[1] + a, f[2], b - a]) }
                Skin::Faces(f) => { let f = f[s.i()]?; let k = f[3] / (rn - r0).max(1e-6); Some([f[0], f[1] + (a - r0) * k, f[2], (b - a) * k]) }
            }
        };
        for w in cuts.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            for (s, i, j) in [(Side::Right, 3, 0), (Side::Front, 0, 1), (Side::Left, 1, 2), (Side::Back, 2, 3)] {
                if o.skip.contains(&s) { continue; }
                let dim = |q: &Ring| o.ao.map_or(1.0, |f| f(s, q));
                let (s0, s1) = (a.sh * dim(&a.q), b.sh * dim(&b.q));
                let (p, ws, sh) = ([a.p[i], a.p[j], b.p[j], b.p[i]], [a.w, a.w, b.w, b.w], [s0, s0, s1, s1]);
                if o.face && s == Side::Front {
                    let t = super::mien::FACE as f32 / 8.0;
                    let m = |k: usize, u: f32, r: f32| self.corner(p[k], Vec2::new(u * super::mien::FACE as f32, r * t), ws[k], sh[k]);
                    let (tl, tr, br, bl) = (m(0, 0.0, a.r), m(1, 1.0, a.r), m(2, 1.0, b.r), m(3, 0.0, b.r));
                    self.f.quad(tl, bl, br, tr);
                } else if let Some(r) = rect(s, a.r, b.r) {
                    self.quad(p, r, ws, sh);
                }
            }
        }
        for (c, up) in [(&cuts[0], true), (&cuts[n - 1], false)] {
            if !(if up { o.top } else { o.bottom }) { continue; }
            let f = match &o.skin { Skin::Plot(p, over) => p.faces(*over), Skin::Faces(f) => *f };
            let Some(r) = f[if up { Side::Top } else { Side::Bottom }.i()] else { continue };
            let [fr, fl, bl, br] = c.p;
            self.quad(if up { [br, bl, fl, fr] } else { [fr, fl, bl, br] }, r, [c.w; 4], [c.sh; 4]);
        }
    }

    /// A block: its middle and its size, from the joint it is on.
    pub fn piece(&mut self, on: J, c: Vec3, size: Vec3, faces: &Faces, o: Set) {
        let at = self.at(on);
        let h = size * 0.5;
        let turn = o.turn.or_else(|| (o.rot != [0.0; 3]).then(|| Quat::from_euler(o.order, o.rot[0], o.rot[1], o.rot[2])));
        let pv = o.about.unwrap_or(c);
        let v = |x: f32, y: f32, z: f32| { let q = Vec3::new(x, y, z) + c - pv; turn.map_or(q, |t| t * q) + pv + at };
        let top = |x: f32, z: f32| v(x * h.x, h.y, z * h.z);
        let low = |x: f32, z: f32| v(x * h.x * o.taper[0] + o.shear[0], -h.y, z * h.z * o.taper[1] + o.shear[1]);
        let (tfr, tfl, tbl, tbr) = (top(1.0, -1.0), top(-1.0, -1.0), top(-1.0, 1.0), top(1.0, 1.0));
        let (lfr, lfl, lbl, lbr) = (low(1.0, -1.0), low(-1.0, -1.0), low(-1.0, 1.0), low(1.0, 1.0));
        let w = o.w.unwrap_or_else(|| on.w());
        let wl = o.w_low.unwrap_or(w);
        let (sh, lo) = (o.sh, o.low.unwrap_or(o.sh));
        for (s, p) in [(Side::Front, [tfr, tfl, lfl, lfr]), (Side::Back, [tbl, tbr, lbr, lbl]), (Side::Right, [tbr, tfr, lfr, lbr]), (Side::Left, [tfl, tbl, lbl, lfl]), (Side::Top, [tbr, tbl, tfl, tfr]), (Side::Bottom, [lfr, lfl, lbl, lbr])] {
            if o.skip.contains(&s) { continue; }
            let Some(r) = faces[s.i()] else { continue };
            let (ws, k) = match s { Side::Top => ([w; 4], [sh; 4]), Side::Bottom => ([wl; 4], [lo; 4]), _ => ([w, w, wl, wl], [sh, sh, lo, lo]) };
            self.quad(p, r, ws, k);
        }
    }
    /// The same in one colour.
    pub fn block(&mut self, on: J, c: Vec3, size: Vec3, h: Hard, o: Set) {
        let f = self.s.swatch(h);
        self.piece(on, c, size, &f, o);
    }
}
