//! What is sewn, riveted and buckled on: buttons, buckles, rings, straps, pockets, and whatever is tied.

use super::stuff::*;
use crate::body::*;
use crate::cloth::*;
use crate::head::Fine;
use crate::math::*;
use crate::mesh::*;
use crate::paint::*;
use glam::{Mat3, Quat, Vec2, Vec3};

/// A place on somebody and which way things lie there: across, up, and out of it.
#[derive(Clone, Copy, Debug)]
pub struct Spot { pub p: Vec3, pub x: Vec3, pub y: Vec3, pub z: Vec3 }
impl Spot {
    pub fn new(p: Vec3, out: Vec3, up: Vec3) -> Spot {
        let z = out.normalize_or(Vec3::Z);
        let y = (up - z * up.dot(z)).normalize_or(Vec3::Y);
        Spot { p, x: y.cross(z), y, z }
    }
    /// So far across, up and out from there.
    pub fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.p + self.x * x + self.y * y + self.z * z
    }
    pub fn turn(&self) -> Quat {
        Quat::from_mat3(&Mat3::from_cols(self.x, self.y, self.z))
    }
    /// The same turned in its own plane, degrees.
    pub fn tilt(&self, d: f32) -> Spot {
        let (s, c) = d.to_radians().sin_cos();
        Spot { p: self.p, x: self.x * c + self.y * s, y: self.y * c - self.x * s, z: self.z }
    }
    pub fn moved(&self, x: f32, y: f32, z: f32) -> Spot {
        Spot { p: self.at(x, y, z), ..*self }
    }
}
/// A place on the trunk, so far across (their right above nought) and so high, before or behind, and so far off it.
pub fn on_trunk(b: &Body, x: f32, y: f32, back: bool, fit: Fit, off: f32) -> Spot {
    let a = b.round_to(x, y, back);
    Spot::new(b.trunk_off(a, y, fit, off), b.trunk_way(a, y, fit), Vec3::Y)
}
/// A place on a leg, so far round it (`Body::leg`) and so high.
pub fn on_leg(b: &Body, side: usize, u: f32, y: f32, off: f32) -> Spot {
    Spot::new(b.leg(side, u, y, CLOSE, off), b.leg_way(side, u, y, CLOSE, off), Vec3::Y)
}
/// And on an arm, `a` round it from the outside by the front, radians, `s` along it.
pub fn on_arm(b: &Body, side: usize, a: f32, s: f32, off: f32) -> Spot {
    let t = b.arm_t(s);
    Spot::new(b.arm(side, a, t, CLOSE, off), b.arm_way(side, a, t, CLOSE, off), -b.arm_axes(side).0)
}

/// Whoever sews it on: the mesh, the sheet, the body, how finely, and what size things are.
pub struct Kit<'a> { pub m: &'a mut Mesh, pub s: &'a mut Sheet, pub b: &'a Body, pub f: Fine, pub swings: &'a mut Vec<crate::hair::Swing>, pub next: [u8; 3], pub memo: Vec<([u32; 5], Patch)> }
pub type Held<'a> = &'a dyn Fn(Vec3) -> Hold;

impl Kit<'_> {
    pub fn k(&self) -> f32 {
        self.b.b.k
    }
    /// A picture that has been painted already: there are two sleeves to a shirt, and one does for both.
    pub fn known(&self, key: [u32; 5]) -> Option<Patch> {
        if self.s.apart { return None; }
        self.memo.iter().find(|q| q.0 == key).map(|q| q.1)
    }
    fn make(&mut self, stuff: Stuff, line: f32) -> Make {
        self.m.make(stuff, line)
    }
    /// A button, with a rim and a dip; or a stud, without.
    pub fn button(&mut self, at: &Spot, r: f32, c: Hue, stud: bool, hold: Held) {
        let uv = self.s.plain(c);
        let mk = self.make(if stud { Stuff::Metal } else { Stuff::Gloss }, 0.5);
        let prof: &[(f32, f32)] = if stud { &[(0.0, 1.0), (0.22, 0.94), (0.42, 0.66), (0.50, 0.0)] } else { &[(0.0, 1.0), (0.26, 1.0), (0.34, 0.86), (0.26, 0.66), (0.24, 0.0)] };
        let p: Vec<(f32, f32)> = prof.iter().map(|(l, w)| (l * r, w * r)).collect();
        self.m.lathe(at.p, at.z, at.y, &p, self.f.n(12, 6), 1.0, uv, hold, Vec3::ONE, mk);
    }
    /// A block lying on something: so wide, high and thick, its edges taken off.
    pub fn plate(&mut self, at: &Spot, size: [f32; 3], round: f32, c: Hue, stuff: Stuff, hold: Held) {
        let uv = self.s.plain(c);
        let mk = self.make(stuff, 0.6);
        self.m.block(at.at(0.0, 0.0, size[2] * 0.5), Vec3::from(size), at.turn(), round, Vec2::ONE, uv, hold, Vec3::ONE, mk);
    }
    /// A ring that stands on it or lies on it, so large and so thick.
    pub fn ring(&mut self, at: &Spot, r: [f32; 2], thick: f32, c: Hue, hold: Held) {
        let uv = self.s.plain(c);
        let mk = self.make(Stuff::Metal, 0.55);
        let (n, q) = (self.f.n(20, 10), 6);
        let (x, y, z) = (at.x, at.y, at.z);
        let p = at.p;
        self.m.grid(q + 1, n + 1, mk, |i, j| {
            let (a, e) = ((j % n) as f32 / n as f32 * TAU, -((i % q) as f32) / q as f32 * TAU);
            let o = x * (a.sin() * r[0]) + y * (a.cos() * r[1]);
            let d = (x * a.sin() + y * a.cos()).normalize();
            let c = p + o + (d * e.cos() + z * e.sin()) * thick;
            (c, uv, hold(p), Vec3::ONE)
        });
    }
    /// A buckle: a frame, its tongue, and (`tail`) what goes through it.
    pub fn buckle(&mut self, at: &Spot, w: f32, h: f32, c: Hue, hold: Held) {
        let t = (w.min(h) * 0.16).clamp(0.16, 0.55);
        for (x, y, sx, sy) in [(0.0, h * 0.5, w, t), (0.0, -h * 0.5, w, t), (-w * 0.5, 0.0, t, h), (w * 0.5, 0.0, t, h)] { self.plate(&at.moved(x, y, 0.0), [sx + if sx > sy { t } else { 0.0 }, sy + if sy > sx { t } else { 0.0 }, t * 1.1], t * 0.35, c, Stuff::Metal, hold); }
        self.plate(&at.moved(w * 0.06, 0.0, t * 0.5), [w * 1.02, t * 0.75, t * 0.8], t * 0.3, tone(c, 0.18), Stuff::Metal, hold);
    }
    /// A clasp of the kind that snaps shut: two halves, a tongue in each, a red catch.
    pub fn clasp(&mut self, at: &Spot, w: f32, h: f32, c: Hue, catch: Hue, hold: Held) {
        self.plate(at, [w, h, h * 0.34], h * 0.10, c, Stuff::Gloss, hold);
        for s in [-1.0f32, 1.0] { self.plate(&at.moved(s * w * 0.34, 0.0, h * 0.20), [w * 0.20, h * 1.12, h * 0.22], h * 0.08, tone(c, 0.16), Stuff::Gloss, hold); }
        self.plate(&at.moved(0.0, 0.0, h * 0.30), [w * 0.20, h * 0.34, h * 0.10], h * 0.04, catch, Stuff::Gloss, hold);
    }
    /// The picture of a strap: so wide, its edges turned and stitched, with holes in it if it has any.
    pub fn strap_skin(&mut self, c: Hue, wide: f32, holes: bool, worn: f32) -> Patch {
        let key = [1, c.x.to_bits() ^ c.y.to_bits().rotate_left(9) ^ c.z.to_bits().rotate_left(17), wide.to_bits(), holes as u32, worn.to_bits()];
        if let Some(p) = self.known(key) { return p; }
        let p = self.s.finer(wide, 12.0, 1.1);
        self.memo.push((key, p));
        let (d, line) = (p.dot(), against(c, 0.34));
        self.s.fill(&p, |x, y| {
            let e = wide * 0.5 - (x - wide * 0.5).abs();
            let mut q = tone(c, (rough(x * 1.3, y * 1.3, 5) - 0.5) * 0.16 * (1.0 + worn));
            q = Wash(tone(c, -0.5), 0.6 * stroke(e - wide * 0.10, 0.06, 0.06 + d)).on(q);
            q = Wash(line, 0.55 * stitch(e - wide * 0.17, y, 0.07, 0.5, 0.05 + d)).on(q);
            if holes { let v = (y / 3.0).fract() * 3.0 - 1.5; q = Wash(tone(c, -0.9), 1.0 - ease(0.14, 0.22 + d, (x - wide * 0.5).hypot(v))).on(q); }
            q
        });
        p
    }
    /// A band of leather or webbing round the trunk, lying on whatever is there.
    #[allow(clippy::too_many_arguments)]
    pub fn girdle(&mut self, y: Line, wide: f32, lift: Lay, fit: Fit, thick: f32, c: Hue, stuff: Stuff, holes: bool) {
        let p = self.strap_skin(c, wide, holes, 0.0);
        let mk = self.make(stuff, 0.8);
        band(self.m, self.b, self.f, mk, &|a| y(a) + wide * 0.5, &|a| y(a) - wide * 0.5, fit, lift, thick, &|a, v| p.share(v.clamp(0.02, 0.98), (a * 16.0 / 12.0).rem_euclid(1.0)), Vec3::ONE);
    }
    /// A strap round a limb.
    #[allow(clippy::too_many_arguments)]
    pub fn strap_round(&mut self, arm: bool, side: usize, at: f32, wide: f32, lift: &dyn Fn(f32, f32) -> f32, thick: f32, c: Hue, stuff: Stuff) {
        let p = self.strap_skin(c, wide, false, 0.0);
        let mk = self.make(stuff, 0.7);
        let (from, to) = if arm { (at - wide * 0.5, at + wide * 0.5) } else { (at + wide * 0.5, at - wide * 0.5) };
        ring(self.m, self.b, self.f, mk, arm, side, from, to, lift, thick, &|t, v| p.share(v.clamp(0.02, 0.98), (t * 2.4).fract()), Vec3::ONE);
    }

    /// A piece that lies on the trunk, before or behind, as wide and as high as that at each height of it: a pocket, its flap, a yoke, a badge. `edge(u)`: how far its lower edge is up or
    /// down there, `u` across it -1..1; `c`: its colour, by centimetres across from its middle and down from its top.
    #[allow(clippy::too_many_arguments)]
    pub fn patch(&mut self, x: f32, y: f32, w: f32, h: f32, tilt: f32, back: bool, fit: Fit, lift: Lay, thick: f32, edge: Line, stuff: Stuff, c: &dyn Fn(f32, f32, f32) -> Hue) {
        let p = self.s.finer(w, h * 1.35, 1.1);
        let d = p.dot();
        self.s.fill(&p, |u, v| c(u - w * 0.5, v, d));
        let (rows, cols) = (self.f.n(((h / 1.1) as usize).clamp(3, 12), 3).max(3), self.f.n(((w / 1.1) as usize).clamp(4, 14), 4).max(4));
        let mk = self.make(stuff, 0.6);
        let b = self.b;
        let (sn, cs) = tilt.to_radians().sin_cos();
        // (from outside what is on their right is on the left, before; and behind it is the other way about)
        let flip = if back { 1.0 } else { -1.0 };
        let e = Edge { thick, deep: 0.3, on: [true; 4] };
        self.m.cloth(rows, cols, mk, e, |i, j| {
            let (u, v) = (j as f32 / (cols - 1) as f32 * 2.0 - 1.0, i as f32 / (rows - 1) as f32);
            let down = v * h - edge(u) * v;
            let (px, py) = (u * w * 0.5, -down);
            let (qx, qy) = (px * cs - py * sn, px * sn + py * cs);
            let (wx, wy) = (x + qx * flip, y + qy);
            let a = b.round_to(wx, wy, back);
            let q = b.trunk_off(a, wy, fit, lift(a, wy) + thick);
            (q, p.uv(px + w * 0.5, down.clamp(0.0, h * 1.35)), b.trunk_hold(q), Vec3::ONE)
        });
    }
    /// The same on a leg: round it from `u`, and so high.
    #[allow(clippy::too_many_arguments)]
    pub fn leg_patch(&mut self, side: usize, u: f32, y: f32, w: f32, h: f32, lift: &dyn Fn(f32, f32) -> f32, thick: f32, edge: Line, stuff: Stuff, c: &dyn Fn(f32, f32, f32) -> Hue) {
        let p = self.s.finer(w, h * 1.35, 1.0);
        let d = p.dot();
        self.s.fill(&p, |x, v| c(x - w * 0.5, v, d));
        let (rows, cols) = (self.f.n(((h / 1.4) as usize).clamp(3, 12), 3).max(3), self.f.n(((w / 1.2) as usize).clamp(4, 12), 4).max(4));
        let mk = self.make(stuff, 0.6);
        let b = self.b;
        let wide = { let (lw, lf, lb, _) = b.leg_at(y); PI * (lw + (lf + lb) * 0.5) };
        let way = if side == 1 { -1.0 } else { 1.0 };
        self.m.cloth(rows, cols, mk, Edge { thick, deep: 0.3, on: [true; 4] }, |i, j| {
            let (t, v) = (j as f32 / (cols - 1) as f32 * 2.0 - 1.0, i as f32 / (rows - 1) as f32);
            let down = v * h - edge(t) * v;
            let uu = u + way * t * w * 0.5 / wide * 0.80;
            let q = b.leg(side, uu, y - down, CLOSE, lift(uu, y - down) + thick);
            (q, p.uv((t * 0.5 + 0.5) * w, down.clamp(0.0, h * 1.35)), b.leg_hold(side, q), Vec3::ONE)
        });
    }

    /// Links for something that hangs from the chest (1) or the hips (2).
    pub fn swing(&mut self, row: usize, at: Vec3, links: &[Vec3], s: crate::hair::Swing) -> Option<usize> {
        let (first, all) = self.b.n.links[row];
        if self.next[row] as usize + links.len() > all as usize { return None; }
        self.swings.push(crate::hair::Swing { at, links: links.to_vec(), first: first + self.next[row], ..s });
        self.next[row] += links.len() as u8;
        Some(self.swings.len() - 1)
    }
    /// What a place on something follows that hangs on those.
    pub fn held(&self, on: usize, q: Vec3) -> Hold {
        crate::hair::follow(&self.swings[on], None, q)
    }
    /// A strip that hangs: from a place down its links, so wide above and below; `c` its colour across (-1..1) and down it, centimetres.
    #[allow(clippy::too_many_arguments)]
    pub fn hanging(&mut self, row: usize, at: Vec3, out: Vec3, links: &[Vec3], wide: [f32; 2], thick: f32, point: f32, stuff: Stuff, s: crate::hair::Swing, c: &dyn Fn(f32, f32, f32) -> Hue) -> Option<usize> {
        let on = self.swing(row, at, links, s)?;
        let long: f32 = links.iter().map(|l| l.length()).sum();
        let w = wide[0].max(wide[1]);
        let p = self.s.finer(w, long + point, 0.9);
        let d = p.dot();
        self.s.fill(&p, |x, y| c((x / w * 2.0 - 1.0).clamp(-1.0, 1.0), y, d));
        let mut joints = vec![at];
        for l in links { joints.push(joints[joints.len() - 1] + *l); }
        let path = Path::new(&joints);
        let n = self.f.n(links.len() * 4, links.len() * 2);
        let mk = self.make(stuff, 0.7);
        const CUT: [(f32, f32); 7] = [(-1.0, 0.0), (-1.0, 0.72), (-0.86, 1.0), (0.0, 1.06), (0.86, 1.0), (1.0, 0.72), (1.0, 0.0)];
        for back in [false, true] {
            let first = self.m.dots.len();
            self.m.grid(n + 1, CUT.len(), mk, |i, j| {
                let t = i as f32 / n as f32;
                let (m, y) = (path.at(t), path.way(t));
                let z = (out - y * out.dot(y)).normalize_or(Vec3::NEG_Z) * if back { -1.0 } else { 1.0 };
                let x = z.cross(y).normalize_or(Vec3::X);
                let (u, h) = CUT[j];
                let wd = lerp(wide[0], wide[1], t) * 0.5;
                // (its end is cut slantwise, or to a point)
                let low = if t > 0.99 { y * (point * (1.0 - u.abs())) } else { Vec3::ZERO };
                (m + x * (u * wd) + z * (h * thick * 0.5) + low, p.uv((u * if back { -1.0 } else { 1.0 } * 0.5 + 0.5) * w, t * long + if t > 0.99 { point * (1.0 - u.abs()) } else { 0.0 }), Hold::one(0), Vec3::splat(if back { 0.8 } else { 1.0 }))
            });
            for i in first..self.m.dots.len() { let h = self.held(on, self.m.dots[i].p); self.m.dots[i].hold = h; }
        }
        Some(on)
    }
    /// A knot: a roll of cloth over others, where something is tied.
    pub fn knot(&mut self, at: &Spot, r: f32, c: Hue, hold: Held) {
        let (base, dark) = (self.s.plain(c), self.s.plain(tone(c, -0.35)));
        for (tilt, w, h, z, uv) in [(0.0, 1.5, 0.95, 0.0, dark), (62.0, 1.15, 0.70, 0.28, base)] {
            let q = at.tilt(tilt);
            let mk = self.make(Stuff::Cloth, 0.8);
            let (n, rows) = (self.f.n(14, 8), self.f.n(8, 5));
            self.m.grid(rows + 1, n + 1, mk, |i, j| {
                let (v, a) = (i as f32 / rows as f32 * PI, (j % n) as f32 / n as f32 * TAU);
                let (sv, cv) = (v.sin().max(0.0), v.cos());
                let crease = 1.0 - 0.10 * (a * 5.0).sin().abs();
                let p = q.at(a.sin() * sv.powf(0.8) * r * w * crease, cv * r * h, (a.cos() * sv * 0.72 * crease + z + 0.3) * r);
                (p, uv, hold(at.p), Vec3::splat(if a.cos() < 0.0 { 0.7 } else { 1.0 }))
            });
        }
    }
    /// A bow: two loops, a knot between them, and two ends.
    pub fn bow(&mut self, at: &Spot, size: f32, c: Hue, ends: f32, hold: Held) {
        let (base, dark) = (self.s.plain(c), self.s.plain(tone(c, -0.42)));
        for s in [-1.0f32, 1.0] {
            // the ends of it lie behind
            if ends > 0.0 {
                let mk = self.make(Stuff::Silk, 0.8);
                let pts = [at.at(s * 0.2 * size, -0.1 * size, 0.10 * size), at.at(s * 0.55 * size, -ends * 0.45, 0.14 * size), at.at(s * 0.80 * size, -ends, 0.10 * size)];
                let z = at.z;
                ribbon(self.m, &pts, self.f.n(7, 3), &|t| size * lerp(0.36, 0.66, t), 0.10 * size, mk, &|t, _| if t > 0.94 { dark } else { base }, hold, &|_| z);
            }
            let mk = self.make(Stuff::Silk, 0.8);
            let (rows, n) = (self.f.n(9, 5), self.f.n(14, 8));
            self.m.grid(rows + 1, n + 1, mk, |i, j| {
                let (t, a) = (i as f32 / rows as f32, (j % n) as f32 / n as f32 * TAU * -s);
                // a loop: narrow in the knot, broad outside, and folded there
                let w = size * lerp(0.20, 0.62, ease(0.0, 0.85, t)) * (1.0 - 0.35 * ease(0.86, 1.0, t));
                let d = size * lerp(0.16, 0.34, ease(0.0, 0.6, t)) * (1.0 - 0.75 * ease(0.80, 1.0, t));
                let pleat = 1.0 - 0.16 * (1.0 - t) * (a * 4.0).sin().abs();
                let p = at.at(s * t * size * 1.12, a.cos() * w * pleat + 0.10 * size * t, (a.sin() * 0.5 * d + d * 0.6) * pleat + 0.05 * size);
                (p, if a.sin() < -0.1 { dark } else { base }, hold(at.p), Vec3::splat(lerp(0.72, 1.0, ease(0.0, 0.45, t))))
            });
        }
        self.knot(&at.moved(0.0, 0.0, 0.18 * size), size * 0.24, tone(c, -0.08), hold);
    }
}
