//! Hair, in locks.
//!
//! Nobody draws hairs: one draws what they gather into. So hair here is a shell over the skull, which is hardly ever seen, and on it locks like the blades of a leaf: broad where they are laid
//! over the head, thick along their middle, and drawn out to a point; the large ones first, falling from the crown or from a parting, smaller ones over and between them. Each has its own edge
//! and its own light, and that is what makes a head of hair look combed and not poured.
//!
//! What is long hangs on links that swing ([`Swing`]): a lock that is laid over the crown goes over into them as it leaves the head. How all of it is worn is told by [`Comb`], which has a field
//! for every part a way of wearing it may have (`bloom_core::body::folk::locks::STYLES` is where those are written down, one table for both modes).

use crate::bones::*;
use crate::head::{Fine, Lines, Seat};
use crate::math::*;
use crate::mesh::*;
use crate::paint::*;
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fringe { Blunt, Swept, Parted, Side, Wispy, Edge, Crop, SideM, Messy, Slick, Curls, Recede, Rolls, Waves, Locs, Hawk }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tail { Low, High, Side, Twin }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plait { Back, Twin, Many }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bun { Back, Top, Twin, Sticks, Messy }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beard { None, Goatee, Full, Long, Moustache, Short, Braided, Forked, Chops }

/// A way of wearing it, and whose hair it is. Lengths are centimetres on a head of the usual size, heights are counted from the eyes.
#[derive(Clone, Copy, Debug)]
pub struct Comb {
    pub fringe: Fringe,
    /// how low it comes at the sides and behind; how full it stands, 1 being a good deal
    pub side: f32,
    pub back: f32,
    pub full: f32,
    /// how long the locks before the ears are, what hangs down the back, and what is cut off round the jaw
    pub locks: f32,
    pub curtain: f32,
    pub bob: f32,
    /// how much it waves and how much it curls, 0..1, and how tightly
    pub wave: f32,
    pub curl: f32,
    pub coil: bool,
    pub tail: Option<Tail>,
    pub braid: Option<Plait>,
    pub bun: Option<Bun>,
    pub tufts: usize,
    pub bald: bool,
    pub beads: bool,
    pub crown: bool,
    pub flick: bool,
    pub half: bool,
    pub hawk: bool,
    pub hime: bool,
    pub locs: bool,
    pub loops: bool,
    pub ringlets: bool,
    pub sharp: bool,
    pub shaved: bool,
    pub ahoge: bool,
    /// which way it is parted, 1 or -1; how long all of it is, 1 being usual; how far they are grown 0..1
    pub part: f32,
    pub long: f32,
    pub grow: f32,
    pub seed: u64,
    /// a hat: nothing stands above so high, and what is below it lies close
    pub brim: Option<f32>,
    pub hood: bool,
    pub beard: Beard,
    /// its colour and that of the skin it grows out of, the colour its ends have been dipped in, what it is tied with, and beads
    pub hair: Hue,
    pub skin: Hue,
    pub dip: Option<Hue>,
    pub tie: Hue,
    pub bead: Hue,
}
pub const PLAIN: Comb = Comb {
    fringe: Fringe::Swept, side: -6.0, back: -7.5, full: 0.72, locks: 0.0, curtain: 0.0, bob: 0.0, wave: 0.0, curl: 0.0, coil: false, tail: None, braid: None, bun: None, tufts: 0, bald: false, beads: false, crown: false, flick: false, half: false,
    hawk: false, hime: false, locs: false, loops: false, ringlets: false, sharp: false, shaved: false, ahoge: false, part: 1.0, long: 1.0, grow: 1.0, seed: 1, brim: None, hood: false, beard: Beard::None, hair: Vec3::new(0.66, 0.35, 0.14), skin: Vec3::new(0.98, 0.89, 0.84), dip: None, tie: Vec3::new(0.3, 0.3, 0.35), bead: Vec3::new(0.85, 0.66, 0.3),
};

/// A row of links that something hangs on: where it is fastened, which way each of them goes and how far, and the number of the first. Centimetres, on the whole body.
#[derive(Clone, Debug)]
pub struct Swing {
    pub at: Vec3,
    pub links: Vec<Vec3>,
    pub first: u8,
    /// how much it holds its shape, and the same of its first link; how late it is, how heavy, and how thick
    pub stiff: f32,
    pub root: f32,
    pub drag: f32,
    pub weight: f32,
    pub thick: f32,
    /// does it hang down their back, and is it kept out of their arms?
    pub back: bool,
    pub arms: bool,
}

/// What a place follows on something that hangs on links: whatever those hang from (`from`) as long as it is above where they begin, and then one of them after the other.
pub fn follow(w: &Swing, from: Option<u8>, q: Vec3) -> Hold {
    // (how far down the row it is, by the nearest place on it)
    let (mut best, mut way, mut at) = (f32::MAX, 0.0f32, w.at);
    for (i, d) in w.links.iter().enumerate() {
        let n = d.length().max(1e-3);
        let t = (q - at).dot(*d) / (n * n);
        let c = if i == 0 { t.min(1.0) } else if i == w.links.len() - 1 { t.max(0.0) } else { t.clamp(0.0, 1.0) };
        let far = (q - at - *d * c).length();
        if far < best { best = far; way = i as f32 + c; }
        at += *d;
    }
    if let Some(host) = from { if way < 0.35 { return Hold::two(host, w.first, ease(-0.9, 0.35, way)); } }
    let way = way.max(0.0);
    let (i, t) = ((way as usize).min(w.links.len() - 1), way.fract());
    let here = w.first + i as u8;
    if t < 0.3 && i > 0 && way < w.links.len() as f32 { Hold::two(here - 1, here, 0.5 + 0.5 * ease(0.0, 0.3, t)) } else if t > 0.7 && i + 1 < w.links.len() { Hold::two(here, here + 1, 0.5 * ease(0.7, 1.0, t)) } else { Hold::one(here) }
}

/// Where a lock goes: on the head (how far round from straight before, degrees, their right above nought; how high over the eyes; how far off the skull), or anywhere.
#[derive(Clone, Copy, Debug)]
pub enum P { On(f32, f32, f32), At(f32, f32, f32) }
use P::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End { Point, Chisel, Round }

/// A lock: how broad and how thick it is, how broad where it begins (of that), how it ends, how far its point leans to a side, how dark it lies, and what it hangs on.
#[derive(Clone, Copy, Debug)]
pub struct Lock { pub wide: f32, pub thick: f32, pub root: f32, pub end: End, pub lean: f32, pub dark: f32, pub on: Option<usize>, pub flat: f32, pub free: bool }
pub const LOCK: Lock = Lock { wide: 5.0, thick: 1.0, root: 0.5, end: End::Point, lean: 0.0, dark: 0.0, on: None, flat: 0.45, free: false };

/// Everything that is known while somebody is combed.
struct Hair<'a> {
    m: &'a mut Mesh,
    l: &'a Lines,
    seat: Seat,
    b: &'a Bones,
    f: Fine,
    c: Comb,
    r: Dice,
    look: Patch,
    swings: Vec<Swing>,
    next: u8,
    /// how full it stands, of what is usual
    v: f32,
}
/// How long and how wide the picture of strands is.
const LONG: f32 = 30.0;
/// Where the corners of a lock are across it: close together at its edges, for the stroke along them.
const ACROSS: [f32; 8] = [-1.0, -0.94, -0.62, -0.22, 0.22, 0.62, 0.94, 1.0];
const WIDE: f32 = 26.0;
/// The middle of a skull, from which its hair goes out.
const MID: Vec3 = Vec3::new(0.0, 3.2, 0.8);

/// Strands: fine dark strokes that run with a lock, its root in shade, its end paler or dipped in something.
fn strands(s: &mut Sheet, c: &Comb) -> Patch {
    let p = s.finer(WIDE, LONG, 0.9);
    let soft = p.dot();
    let l = lum(c.hair);
    let (deep, pale) = (tone(c.hair, -0.34), tone(c.hair, if l < 0.25 { 0.20 } else { 0.26 }));
    let line = tone(c.hair, if l < 0.2 { -0.60 } else { -0.52 });
    let warm = { let q = lab(c.hair); unlab(v3((q.x * 1.05).min(0.97), q.y * 1.12 + 0.012, q.z * 1.10 + 0.010)) };
    let seed = (c.seed % 9973) as i32;
    s.fill(&p, |x, y| {
        let t = y / LONG;
        let x = x + (y * 0.21).sin() * 0.25 * (0.3 + c.wave);
        let mut q = c.hair;
        q = Wash(deep, 0.60 * ease(0.26, 0.0, t)).on(q);
        q = Wash(warm, 0.80 * ease(0.40, 1.0, t)).on(q);
        // broad ones, lighter and darker
        let i = (x / 1.9).floor();
        let u = x / 1.9 - i;
        let h = hash(i as i32, 3, seed);
        q = Wash(if h > 0.5 { pale } else { deep }, 0.17 * (h - 0.5).abs() * 2.0 * ease(0.0, 0.30, u) * ease(1.0, 0.70, u)).on(q);
        // and fine ones, each from somewhere to somewhere
        for (n, w, much) in [(2.10f32, 0.070f32, 0.42f32), (0.95, 0.040, 0.20)] {
            let i = (x / n).floor();
            for d in -1..=1 {
                let j = i as i32 + d;
                let at = (j as f32 + 0.15 + 0.7 * hash(j, 7, seed + n.to_bits() as i32 % 97)) * n;
                let (a, b) = (hash(j, 11, seed) * 0.55 - 0.1, 0.55 + hash(j, 13, seed) * 0.6);
                let thin = ease(a, a + 0.18, t) * ease(b, b - 0.22, t);
                q = Wash(line, much * stroke(x - at, w * (0.5 + thin), 0.03 + soft) * thin).on(q);
            }
        }
        if let Some(d) = c.dip { q = Wash(d, ease(0.56, 0.72, t + 0.05 * (x * 1.7).sin())).on(q); }
        q
    });
    p
}

impl Hair<'_> {
    /// A place on the head or off it, on a head of the usual size.
    fn p(&self, p: P) -> Vec3 {
        match p {
            At(x, y, z) => v3(x, y, z),
            On(a, y, h) => {
                let a = a.to_radians();
                // (under the cheeks there is nothing to lie on behind: it hangs down from where it was)
                let low = lerp(-2.4, -4.5, ease(0.3, 0.9, a.cos()));
                let yy = y.clamp(low, self.l.top() - 0.04);
                // (it stands highest over the crown: a head of hair is a dome, and not a lid)
                let h = h + if h > 0.45 { self.h(1.25) * ease(9.6, 13.2, yy) } else { 0.0 };
                let q = self.l.bone(a, yy);
                let out = { let o = (q - MID) * v3(1.0, if yy > 4.0 { 1.0 } else { 0.25 }, 1.0); o.normalize_or(Vec3::Y) };
                v3(q.x, y.max(low).min(yy).min(q.y) + (y - yy).min(0.0), q.z) + out * h
            }
        }
    }
    /// The skull straight out from its middle that way, and so far off it.
    fn out(&self, d: Vec3, h: f32) -> Vec3 {
        let d = d.normalize_or(Vec3::Y);
        let a = d.x.atan2(-d.z);
        let e = d.y.atan2(d.x.hypot(d.z));
        let (mut lo, mut hi) = (-7.0f32, self.l.top() - 0.02);
        for _ in 0..16 { let m = (lo + hi) * 0.5; let q = self.l.bone(a, m) - MID; if q.y.atan2(q.x.hypot(q.z)) < e { lo = m } else { hi = m } }
        self.l.bone(a, (lo + hi) * 0.5) + d * h
    }
    /// So much hair stands off a skull where it is fullest.
    fn h(&self, much: f32) -> f32 {
        much * (0.42 + 0.80 * self.v)
    }
    /// Links to hang something on. Nothing, when there are not so many left.
    fn swing(&mut self, at: Vec3, links: &[Vec3], s: Swing) -> Option<usize> {
        let (first, all) = self.b.links[0];
        if self.next as usize + links.len() > all as usize { return None; }
        let (at, links) = (self.seat.put(at), links.iter().map(|l| *l * self.seat.k).collect::<Vec<_>>());
        self.swings.push(Swing { at, links, first: first + self.next, thick: s.thick * self.seat.k, ..s });
        self.next += self.swings[self.swings.len() - 1].links.len() as u8;
        Some(self.swings.len() - 1)
    }
    /// What a place on something follows that hangs on those: the head as long as it is above where they begin, and then one link after the other.
    fn held(&self, on: usize, q: Vec3) -> Hold {
        follow(&self.swings[on], Some(self.b.head), q)
    }

    /// Lay a lock along a way.
    fn lock(&mut self, pts: &[P], o: Lock) {
        let pts: Vec<Vec3> = pts.iter().map(|p| self.p(*p)).collect();
        self.laid(&pts, o)
    }
    fn laid(&mut self, pts: &[Vec3], o: Lock) {
        let path = Path::new(pts);
        let wave = self.c.wave.max(self.c.curl * 0.8);
        let fine = (path.long / 1.5) as usize;
        let rows = self.f.n(fine.clamp(7, 20), 5).max(5);
        let across: &[f32] = if self.f.k > 0.6 { &ACROSS } else { &[-1.0, -0.5, 0.0, 0.5, 1.0] };
        let u0 = self.r.f() * (WIDE - o.wide.min(WIDE - 1.0));
        let (turns, start, side) = (path.long / 8.5, self.r.f() * 6.0, if self.r.f() < 0.5 { 1.0 } else { -1.0 });
        let m = self.m.fresh();
        let hold: Vec<Option<Hold>> = vec![];
        let _ = hold;
        let (seat, bones, look) = (self.seat, self.b.head, self.look);
        // the rows of it: where its middle is, which way is across and out, and how broad and thick it is there
        struct Row { c: Vec3, x: Vec3, z: Vec3, w: f32, h: f32, t: f32, l: f32 }
        let mut last = None::<Vec3>;
        let ring: Vec<Row> = (0..=rows).map(|i| {
            let t = i as f32 / rows as f32;
            // (closer together at its end)
            let t = lerp(t, 1.0 - (1.0 - t) * (1.0 - t), 0.35);
            let (c, y) = (path.at(t), path.way(t));
            let away = if o.free { last.unwrap_or(c - MID) } else { let d = c - MID; v3(d.x, if c.y > 3.0 { d.y } else { d.y * 0.15 }, d.z) };
            let z = (away - y * away.dot(y)).try_normalize().or(last).unwrap_or(Vec3::NEG_Z);
            let z = if o.free { z } else { last.map_or(z, |q| q.lerp(z, 0.75).normalize_or(z)) };
            last = Some(z);
            let x = z.cross(y).normalize_or(Vec3::X);
            let q = match o.end { End::Point => ((t - 0.50) / 0.50).max(0.0), End::Chisel => ((t - 0.80) / 0.20).max(0.0), End::Round => ((t - 0.72) / 0.28).max(0.0) };
            let w = o.wide * lerp(o.root, 1.0, ease(0.0, 0.34, t)) * match o.end { End::Point => (1.0 - q.powf(1.75)).max(0.0).powf(0.95), End::Chisel => 1.0 - 0.42 * q * q, End::Round => (1.0 - q * q).max(0.0).sqrt() };
            let h = o.thick * lerp(0.35, 1.0, ease(0.0, 0.25, t)) * lerp(1.0, 0.45, ease(0.45, 1.0, t));
            // (it waves to one side and the other, and more so the further it is from its root)
            let sway = wave * 0.95 * ease(0.15, 0.55, t) * ((t * turns + start) * TAU * 0.5).sin() * side;
            let rise = wave * 0.35 * ease(0.15, 0.55, t) * ((t * turns + start) * TAU * 0.5 + 1.3).cos();
            Row { c: c + x * (o.lean * o.wide * 0.5 * q * q + sway) + z * rise, x, z, w: w.max(0.015), h: h * if t >= 1.0 { 0.1 } else { 1.0 }, t, l: t }
        }).collect();
        let sw = o.on;
        // (it is darker where it begins, and along its edges there is a stroke: that is what tells one from the next)
        let tone_ = |t: f32, u: f32| Vec3::splat((1.0 - o.dark) * lerp(0.84, 1.0, ease(0.0, 0.26, t)) * if u.abs() > 0.97 { lerp(0.72, 0.46, ease(0.0, 0.15, t)) } else { 1.0 });
        for below in [false, true] {
            let mk = Make { stuff: Stuff::Hair, line: 0.72, smooth: self.m.fresh(), part: m };
            let cols = if below { 4 } else { across.len() };
            let first = self.m.grid(rows + 1, cols, mk, |i, j| {
                let r = &ring[i];
                let u = if below { 1.0 - j as f32 / (cols - 1) as f32 * 2.0 } else { across[j] };
                // (round over the head, and thick along its middle)
                let bow = -o.flat * (u * r.w * 0.5).powi(2) / 11.0;
                let z = bow + if below { -0.30 * r.h * (1.0 - u * u) } else { r.h * (1.0 - u.abs().powf(2.2)) };
                let q = r.c + r.x * (u * r.w * 0.5) + r.z * z;
                let c = tone_(r.t, u) * if below { 0.72 } else { 1.0 };
                (seat.put(q), look.uv((u0 + (u * 0.5 + 0.5) * o.wide).clamp(0.0, WIDE), r.l * (LONG - 0.2) + 0.1), Hold::one(bones), c)
            });
            // its light: half its own, and half that of the whole head, or it would be all stripes
            if !below {
                self.m.looks(first, rows + 1, cols, |i, j, _| {
                    let r = &ring[i];
                    let u = across[j];
                    let own = (r.z + r.x * (u.signum() * u.abs().powf(1.2) * 2.2 * r.h / (r.w * 0.5).max(0.3)).clamp(-1.3, 1.3)).normalize_or(r.z);
                    let all = if r.c.y > -3.0 { (r.c + r.x * (u * r.w * 0.5) - MID).normalize_or(r.z) } else { r.z };
                    Some(own.lerp(all, 0.52))
                });
            }
            if let Some(on) = sw {
                for k in first as usize..self.m.dots.len() { let h = self.held(on, self.m.dots[k].p); self.m.dots[k].hold = h; }
            }
        }
    }
    /// The same laid on one side of the head or the other.
    fn side(&mut self, s: f32, pts: &[P], o: Lock) {
        let q: Vec<P> = pts.iter().map(|p| match *p { On(a, y, h) => On(a * s, y, h), At(x, y, z) => At(x * s, y, z) }).collect();
        self.lock(&q, Lock { lean: o.lean * s, ..o });
    }

    /// Where hair begins, so far round: over the brow, down the temples, round the ears, down to the nape.
    fn line(&self, a: f32) -> f32 {
        let d = a.to_degrees().rem_euclid(360.0);
        let d = if d > 180.0 { 360.0 - d } else { d };
        let c = &self.c;
        let (s, b) = (if c.tail.is_some() || c.bun.is_some() || c.braid.is_some() { c.side.max(1.6) } else { c.side }, c.back);
        let front = match self.c.fringe { Fringe::Recede => 9.4, Fringe::Edge | Fringe::Hawk => 8.0, Fringe::Slick | Fringe::SideM => 7.6, _ => 6.9 };
        Curve::new(&[(0.0, front), (16.0, front + 0.12), (34.0, front + 0.20), (52.0, lerp(front, 3.4, 0.5)), (66.0, (2.8f32).max(s)), (76.0, (0.6f32).max(s)), (88.0, (s + 1.6).max(s.min(1.8))), (104.0, s.min(2.4).max(b.min(s))), (130.0, lerp(s, b, 0.6)), (180.0, b)]).at(d)
    }
    /// What lies under all of it, so that no skin shows between the locks. `h`: how far off the skull, and how dark.
    fn shell(&mut self, h: f32, dark: f32, top: f32, plain: Option<glam::Vec2>) {
        let mk = self.m.make(Stuff::Hair, 0.7);
        let (rows, n) = (self.f.n(18, 9), self.f.n(40, 20));
        let (seat, head, look, hi) = (self.seat, self.b.head, self.look, self.l.top() - 0.02);
        let e = Edge { thick: h.max(0.12) * 0.9, deep: 0.3, on: [false, true, false, false] };
        let low: Vec<f32> = (0..=n).map(|j| { let a = PI - j as f32 / n as f32 * TAU; self.line(a).max(self.l.low(a) + 0.5) }).collect();
        let pts: Vec<Vec<Vec3>> = (0..=rows).map(|i| (0..=n).map(|j| {
            let a = PI - j as f32 / n as f32 * TAU;
            let t = i as f32 / rows as f32;
            let y = lerp(hi.min(top), low[j], lerp(t.powf(1.7), t, ease(0.0, 0.7, t)));
            let q = self.l.bone(a, y);
            q + (q - MID).normalize_or(Vec3::Y) * (h * ease(1.0, 0.72, t).max(0.4) + if h > 0.24 && plain.is_none() { self.h(1.15) * ease(9.6, 13.2, y) } else { 0.0 })
        }).collect()).collect();
        self.m.cloth(rows + 1, n + 1, mk, e, |i, j| (seat.put(pts[i][j]), plain.unwrap_or_else(|| look.uv((j as f32 * 2.1).rem_euclid(WIDE - 2.2) + 0.1, i as f32 / rows as f32 * LONG * 0.6)), Hold::one(head), Vec3::splat(1.0 - dark)));
    }
}

/// Comb somebody, and say what of it swings.
pub fn hair(m: &mut Mesh, s: &mut Sheet, l: &Lines, seat: &Seat, b: &Bones, f: Fine, c: &Comb) -> Vec<Swing> {
    let look = strands(s, c);
    let first = m.dots.len();
    let mut h = Hair { m, l, seat: *seat, b, f, c: *c, r: Dice::new(c.seed), look, swings: vec![], next: 0, v: c.full };
    if !c.bald { h.all(s); }
    let swings = h.swings;
    if let Some(brim) = c.brim { press(&mut m.dots[first..], l, seat, b, brim); }
    swings
}
/// How far hair that a hat sits on stands off the skull.
pub const PRESSED: f32 = 0.75;
/// Whatever is under a hat lies flat: everything above its edge, and what is just below that comes out from under it.
fn press(dots: &mut [Dot], l: &Lines, seat: &Seat, b: &Bones, brim: f32) {
    let top = l.top();
    for d in dots.iter_mut().filter(|d| d.hold == Hold::one(b.head)) {
        let q = (d.p - seat.at) / seat.k;
        let much = ease(brim - 2.9, brim - 1.0, q.y);
        if much <= 0.0 { continue; }
        // (how far out the skull is on the way from the middle of it to there)
        let way = q - MID;
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        let far = |t: f32| { let p = MID + way * t; if p.y >= top - 0.02 { return true; } let e = l.bone(p.x.atan2(-p.z), p.y); p.x.hypot(p.z) > e.x.hypot(e.z) };
        if !far(1.0) { continue; }
        for _ in 0..11 { let t = (lo + hi) * 0.5; if far(t) { hi = t } else { lo = t } }
        let long = way.length();
        let (skull, off) = (long * lo, long * (1.0 - lo));
        // (one lock still lies over the other, only closer)
        // (and the dark side of it, and its edges, go in under the next)
        let flat = PRESSED * (1.0 - (-off / 1.6).exp()) * if d.c.x < 0.74 { 0.35 } else { 1.0 };
        d.p = seat.at + (MID + way / long * (skull + lerp(off, flat, much))) * seat.k;
    }
}

const DOWN: Vec3 = Vec3::NEG_Y;
const SWING: Swing = Swing { at: Vec3::ZERO, links: vec![], first: 0, stiff: 0.10, root: 0.0, drag: 0.07, weight: 1.0, thick: 1.4, back: true, arms: false };

impl Hair<'_> {
    fn all(&mut self, s: &mut Sheet) {
        let c = self.c;
        if c.beard != Beard::None { self.beard(s); }
        if c.bald { return; }
        let gathered = c.tail.is_some() || c.bun.is_some() || matches!(c.braid, Some(Plait::Back | Plait::Twin));
        // (cropped close, or shaved at the sides, it is no more than a shadow with a nap to it)
        let nap = |h: &Self, s: &mut Sheet, much: f32| s.plain(blend(h.c.skin, tone(h.c.hair, -0.12), much));
        if c.fringe == Fringe::Edge { let u = nap(self, s, 0.84); self.shell(0.20, 0.0, 99.0, Some(u)); } else {
            if c.shaved { let was = (self.c.side, self.c.back); (self.c.side, self.c.back) = (was.0.min(-0.2), was.1.min(-4.6)); let u = nap(self, s, 0.42); self.shell(0.07, 0.0, 99.0, Some(u)); (self.c.side, self.c.back) = was; }
            if !c.hawk { self.shell(self.h(if c.coil || c.fringe == Fringe::Curls { 1.7 } else { 0.55 }).max(0.25), 0.16, 99.0, None); }
        }
        // (of whoever has a hood up one sees what comes out from under the rim of it)
        self.fringe();
        if c.hood { if c.locks > 0.0 { self.sidelocks(); } return; }
        if gathered { let two = matches!(c.tail, Some(Tail::Twin)) || matches!(c.bun, Some(Bun::Twin)) || matches!(c.braid, Some(Plait::Twin)); self.drawn(if two { &[1.0, -1.0] } else { &[0.0] }); }
        else if c.fringe == Fringe::Slick { self.slicked(); }
        else if c.fringe != Fringe::Edge && !c.hawk && !c.locs && !(c.coil && c.curtain == 0.0) && !(c.fringe == Fringe::Curls) { self.mantle(); }
        if c.locks > 0.0 { self.sidelocks(); }
        if c.curtain > 0.0 { self.curtain(); }
        if c.bob > 0.0 { self.bob(); }
        if let Some(t) = c.tail { self.tails(s, t); }
        if let Some(t) = c.braid { self.braids(s, t); }
        if let Some(t) = c.bun { self.buns(s, t); }
        if c.locs { self.locs(s); }
        if c.ringlets { self.ringlets(); }
        if c.loops { self.loops(s); }
        if (c.coil || c.fringe == Fringe::Curls) && !gathered && !c.locs { self.cloud(); }
        if c.brim.is_some() { return; }
        if c.crown { self.wreath(); }
        if c.hawk { self.crest(); }
        if c.tufts > 0 { self.tufts(c.tufts); }
        if c.ahoge { self.ahoge(); }
    }

    /// How it falls over the brow. Everything is told for a parting on their left: the other way about it is the same in a mirror.
    fn fringe(&mut self) {
        let (m, g) = (self.c.part, (0.42 + 0.80 * self.v) / 0.996);
        let put = |h: &mut Self, v: &[[f32; 3]], o: Lock| { let q: Vec<P> = v.iter().map(|p| On(p[0], p[1], p[2] * g)).collect(); h.side(m, &q, o); };
        match self.c.fringe {
            Fringe::Swept => {
                // what lies under: the temples, and the brow beside the parting
                put(self, &[[34.0, 12.0, 0.6], [56.0, 8.6, 1.2], [66.0, 4.0, 1.2], [70.0, -0.6, 1.0], [70.0, -4.8, 0.8]], Lock { wide: 6.0, dark: 0.14, ..LOCK });
                put(self, &[[-36.0, 12.0, 0.6], [-58.0, 8.6, 1.2], [-68.0, 4.0, 1.2], [-72.0, -0.4, 1.0], [-72.0, -4.2, 0.8]], Lock { wide: 6.0, dark: 0.14, ..LOCK });
                put(self, &[[-10.0, 11.6, 0.7], [-2.0, 8.4, 1.4], [6.0, 4.8, 1.5], [13.0, 1.9, 1.3]], Lock { wide: 4.6, dark: 0.08, lean: 0.3, ..LOCK });
                // the long one from the parting down past one eye, and two beside it
                put(self, &[[-15.0, 12.6, 0.8], [2.0, 10.2, 2.1], [18.0, 6.6, 2.5], [31.0, 2.6, 2.4], [41.0, -1.4, 2.0]], Lock { wide: 6.4, thick: 1.25, lean: 0.25, ..LOCK });
                put(self, &[[-8.0, 12.9, 0.9], [22.0, 10.8, 2.2], [42.0, 7.0, 2.6], [54.0, 2.0, 2.4], [60.0, -3.4, 2.0]], Lock { wide: 6.2, thick: 1.25, lean: 0.2, ..LOCK });
                put(self, &[[-12.0, 12.2, 0.9], [0.0, 9.2, 2.0], [9.0, 6.0, 2.1], [15.0, 3.2, 1.8]], Lock { wide: 2.8, thick: 0.8, lean: 0.3, ..LOCK });
                // and on the other side of it
                put(self, &[[-18.0, 12.6, 0.8], [-34.0, 10.0, 2.1], [-48.0, 6.2, 2.4], [-58.0, 1.8, 2.2], [-62.0, -2.8, 1.8]], Lock { wide: 6.0, thick: 1.2, lean: -0.2, ..LOCK });
                put(self, &[[-17.0, 12.0, 0.8], [-26.0, 9.0, 1.9], [-34.0, 5.6, 2.0], [-38.0, 2.6, 1.7]], Lock { wide: 3.4, thick: 0.9, lean: -0.35, ..LOCK });
            }
            Fringe::Blunt => {
                for q in [1.0f32, -1.0] { put(self, &[[q * 34.0, 12.0, 0.6], [q * 58.0, 8.6, 1.3], [q * 67.0, 4.0, 1.3], [q * 70.0, -0.8, 1.1], [q * 70.0, -4.6, 0.9]], Lock { wide: 6.0, dark: 0.10, lean: -q * 0.2, ..LOCK }); }
                // one broad piece next to the other, every second a little under its neighbours, cut off over the brows
                for (i, a) in [-2i32, 0, 2, -3, -1, 1, 3].into_iter().enumerate() {
                    let (f, over) = (a as f32, if i > 2 { 0.35 } else { 0.0 });
                    let end = 1.9 + 0.25 * f.abs() - 0.9 * (f.abs() > 2.5) as i32 as f32 + self.r.s() * 0.25;
                    put(self, &[[f * 9.0, 12.7, 0.8], [f * 13.0, 9.6, 2.0 + over], [f * 15.0, 5.8, 2.3 + over], [f * 16.0, end, 2.0 + over]], Lock { wide: 4.7, thick: 1.0, root: 0.55, end: End::Chisel, dark: if i > 2 { 0.0 } else { 0.07 }, lean: f * 0.05, ..LOCK });
                }
            }
            Fringe::Parted | Fringe::Rolls => {
                for q in [1.0f32, -1.0] {
                    put(self, &[[q * 30.0, 12.2, 0.6], [q * 56.0, 9.0, 1.3], [q * 67.0, 4.4, 1.4], [q * 71.0, -0.6, 1.2], [q * 71.0, -5.0, 0.9]], Lock { wide: 6.4, dark: 0.12, lean: -q * 0.2, ..LOCK });
                    put(self, &[[q * 4.0, 12.4, 0.8], [q * 16.0, 9.6, 1.7], [q * 29.0, 6.0, 1.9], [q * 38.0, 2.6, 1.6]], Lock { wide: 3.8, dark: 0.06, lean: q * 0.4, ..LOCK });
                    put(self, &[[q * 3.0, 12.9, 0.9], [q * 20.0, 10.8, 2.3], [q * 38.0, 7.2, 2.6], [q * 52.0, 2.6, 2.4], [q * 58.0, -2.4, 2.0]], Lock { wide: 6.0, thick: 1.25, lean: q * 0.3, ..LOCK });
                }
                if self.c.fringe == Fringe::Rolls && self.c.brim.is_none() { self.rolls(); }
            }
            Fringe::Wispy => {
                for q in [1.0f32, -1.0] { put(self, &[[q * 30.0, 12.2, 0.6], [q * 54.0, 9.0, 1.3], [q * 64.0, 4.6, 1.4], [q * 68.0, 0.0, 1.3], [q * 66.0, -4.2, 1.0]], Lock { wide: 5.2, dark: 0.08, lean: -q * 0.3, ..LOCK }); }
                for (a, b, y, w) in [(-26.0, -36.0, 1.6, 3.4), (-12.0, -19.0, 2.6, 2.8), (1.0, -2.0, 3.0, 2.2), (12.0, 15.0, 2.2, 3.0), (26.0, 33.0, 1.2, 3.6)] { put(self, &[[a * 0.6, 12.6, 0.8], [a, 9.6, 1.9], [(a + b) * 0.5, 6.0, 2.1], [b, y, 1.8]], Lock { wide: w, thick: 0.85, lean: self.c.part * 0.35, ..LOCK }); }
            }
            Fringe::Side | Fringe::Waves => {
                put(self, &[[34.0, 12.0, 0.6], [58.0, 8.6, 1.2], [68.0, 4.0, 1.2], [72.0, -0.8, 1.0], [72.0, -5.0, 0.8]], Lock { wide: 6.2, dark: 0.12, ..LOCK });
                put(self, &[[-22.0, 12.2, 0.8], [-8.0, 9.4, 1.7], [8.0, 6.2, 1.9], [24.0, 3.4, 1.7]], Lock { wide: 4.8, dark: 0.07, lean: 0.4, ..LOCK });
                put(self, &[[-24.0, 12.8, 0.9], [-4.0, 11.0, 2.4], [18.0, 8.0, 2.8], [39.0, 4.2, 2.7], [56.0, -0.6, 2.2]], Lock { wide: 6.8, thick: 1.3, lean: 0.3, ..LOCK });
                put(self, &[[-14.0, 13.1, 0.9], [18.0, 11.2, 2.4], [42.0, 7.6, 2.7], [57.0, 2.8, 2.5], [64.0, -3.0, 2.0]], Lock { wide: 5.8, thick: 1.2, lean: 0.2, ..LOCK });
                put(self, &[[-27.0, 12.6, 0.8], [-44.0, 9.6, 2.0], [-58.0, 5.4, 2.2], [-67.0, 0.4, 1.9], [-69.0, -4.2, 1.5]], Lock { wide: 6.0, thick: 1.15, lean: -0.2, ..LOCK });
            }
            Fringe::SideM | Fringe::Crop | Fringe::Recede => {
                let crop = self.c.fringe == Fringe::Crop;
                if self.c.fringe == Fringe::Recede { for q in [1.0f32, -1.0] { for i in 0..3 { let a = q * (30.0 + 14.0 * i as f32); put(self, &[[a * 0.7, 12.6, 0.5], [a, 10.8, 0.8], [a * 1.06, 8.6, 0.6]], Lock { wide: 4.2, thick: 0.5, dark: 0.05, ..LOCK }); } } return; }
                if crop {
                    for (i, a) in [-3i32, -1, 1, 3, -2, 0, 2].into_iter().enumerate() { let f = a as f32; let j = self.r.s(); put(self, &[[f * 8.0, 12.6, 0.8], [f * 13.0, 10.4, 1.7], [f * 15.5 + j * 2.0, 7.8, 1.9], [f * 16.5 + j * 5.0, 5.4 + j * 0.4, 1.5]], Lock { wide: 3.8, thick: 0.9, dark: if i < 4 { 0.08 } else { 0.0 }, lean: j * 0.5, ..LOCK }); }
                } else {
                    // up from the parting, over, and down at the temple
                    for (i, d) in [0.0f32, 1.0, 2.0, 3.0].into_iter().enumerate() { let o = d * 9.0; put(self, &[[-26.0 + o * 0.5, 12.0 - d * 0.1, 0.8], [-12.0 + o, 11.4 - d * 0.2, 2.9], [10.0 + o, 9.4 - d * 0.5, 3.1], [30.0 + o * 0.9, 6.6 - d * 0.8, 2.3]], Lock { wide: 5.0, thick: 1.15, dark: if i % 2 == 1 { 0.06 } else { 0.0 }, lean: 0.35, ..LOCK }); }
                    put(self, &[[-29.0, 12.0, 0.7], [-42.0, 9.6, 1.6], [-52.0, 6.6, 1.5], [-58.0, 3.8, 1.1]], Lock { wide: 4.6, lean: -0.3, ..LOCK });
                    put(self, &[[-30.0, 11.0, 0.6], [-20.0, 8.6, 1.3], [-8.0, 6.6, 1.3]], Lock { wide: 3.4, dark: 0.10, lean: 0.5, ..LOCK });
                }
                for q in [1.0f32, -1.0] { put(self, &[[q * 50.0, 10.6, 0.8], [q * 64.0, 7.0, 1.2], [q * 72.0, 3.4, 1.0], [q * 74.0, 0.6, 0.6]], Lock { wide: 4.6, thick: 0.8, dark: 0.07, ..LOCK }); }
            }
            Fringe::Messy => {
                for q in [1.0f32, -1.0] { put(self, &[[q * 32.0, 12.2, 0.7], [q * 56.0, 9.0, 1.6], [q * 67.0, 4.4, 1.7], [q * 71.0, self.c.side.max(-4.4) + 2.0, 1.2]], Lock { wide: 5.4, dark: 0.10, lean: -q * 0.4, ..LOCK }); }
                for (i, a) in [-30.0f32, -6.0, 18.0, 40.0, -44.0, -18.0, 6.0, 30.0].into_iter().enumerate() { let (j, d) = (self.r.s(), self.r.s()); put(self, &[[a * 0.5, 12.7, 0.9], [a * 0.9, 10.2, 2.3], [a + 6.0 + j * 4.0, 6.6, 2.5], [a + 13.0 + j * 9.0, 2.6 + d * 1.1, 2.0]], Lock { wide: 4.0, thick: 1.0, dark: if i < 4 { 0.08 } else { 0.0 }, lean: 0.5, ..LOCK }); }
            }
            Fringe::Locs => for i in -3..=3 { let f = i as f32; let j = self.r.s(); put(self, &[[f * 9.0, 12.6, 0.8], [f * 13.0, 9.6, 1.8], [f * 15.0, 6.2, 1.9], [f * 16.0 + j * 3.0, 3.0 + j, 1.6]], Lock { wide: 1.9, thick: 1.2, root: 0.9, end: End::Round, flat: 0.0, dark: if i % 2 == 0 { 0.06 } else { 0.0 }, ..LOCK }); },
            Fringe::Curls => {}
            Fringe::Slick | Fringe::Edge | Fringe::Hawk => {}
        }
    }
    /// Locks all round, from the crown down to where it ends.
    fn mantle(&mut self) {
        let crown = [0.0f32, 12.9];
        let _ = crown;
        for (i, a) in [180.0f32, 152.0, -152.0, 124.0, -124.0, 97.0, -97.0, 166.0, -166.0, 138.0, -138.0, 110.0, -110.0, 82.0, -82.0].into_iter().enumerate() {
            let low = self.line(a.to_radians());
            let over = i >= 7;
            let g = self.h(if over { 2.3 } else { 1.9 }) * if self.c.shaved { 0.55 } else { 1.0 };
            let end = low - if over { -1.2 } else { 0.6 } + self.r.s() * 0.5;
            let (turn, lean, h0) = (self.r.s() * 4.0, self.r.s() * 0.3, self.h(1.0));
            self.lock(&[On(a * 0.9, 13.72, h0), On(a, 10.4, g), On(a, lerp(10.4, end, 0.40), g * 1.06), On(a, lerp(10.4, end, 0.75), g * 0.96), On(a + turn, end, g * if self.c.flick { 1.3 } else { 0.55 })], Lock { wide: if over { 5.0 } else { 7.2 }, thick: 1.2, root: 0.4, dark: if over { 0.0 } else { 0.07 }, lean, ..LOCK });
        }
    }
    /// Where it is gathered: behind, or on either side.
    fn knot(&self, s: f32) -> Vec3 {
        let c = &self.c;
        let back = self.h(1.0);
        match (c.tail, c.bun, c.braid) {
            (Some(Tail::Low), ..) => v3(0.0, -4.6, 9.2 + back),
            (Some(Tail::High), ..) => v3(0.0, 9.0, 10.6 + back),
            (Some(Tail::Side), ..) => v3(-7.6 - back, -2.6, 5.4),
            (Some(Tail::Twin), ..) | (_, _, Some(Plait::Twin)) => v3(s * (8.2 + back), if c.tail.is_some() { 7.2 } else { -3.4 }, 4.6),
            (_, Some(Bun::Top), _) => v3(0.0, 14.2, 3.6),
            (_, Some(Bun::Twin), _) => v3(s * 7.2, 12.6, 3.0),
            (_, Some(Bun::Sticks), _) => v3(1.6, 10.4, 9.2),
            (_, Some(Bun::Messy), _) => v3(0.6, 13.0, 6.0),
            _ => v3(0.0, -2.4, 10.4 + back),
        }
    }
    /// Combed to where it is gathered, from all round: one skin of hair, in furrows that run together there.
    fn drawn(&mut self, to: &[f32]) {
        let (seat, head, look) = (self.seat, self.b.head, self.look);
        for s in to {
            let k = self.knot(*s);
            let dir = (k - MID).normalize();
            let up = (Vec3::Y - dir * dir.y).try_normalize().unwrap_or(Vec3::NEG_Z);
            let east = dir.cross(up);
            let (n, rows) = (self.f.n(72, 28), self.f.n(16, 8));
            let ridges = if *s == 0.0 { 13.0 } else { 9.0 };
            let off = self.r.f();
            let g = self.h(1.0);
            // from there that way until it comes to where hair begins (or to the parting between two)
            let begin: Vec<f32> = (0..=n).map(|j| {
                let f = (j % n) as f32 / n as f32 * TAU;
                let e = up * f.cos() + east * f.sin();
                let inside = |w: f32| { let d = dir * w.cos() + e * w.sin(); let q = self.out(d, 0.0); q.y > self.line(q.x.atan2(-q.z)) && (*s == 0.0 || q.x * s > -0.05) };
                let mut w = 0.12f32;
                while w < 2.9 && inside(w + 0.06) { w += 0.06; }
                let (mut lo, mut hi) = (w, w + 0.06);
                for _ in 0..8 { let m = (lo + hi) * 0.5; if inside(m) { lo = m } else { hi = m } }
                lo
            }).collect();
            let mk = self.m.make(Stuff::Hair, 0.72);
            let pts: Vec<Vec<(Vec3, f32, f32)>> = (0..=rows).map(|i| (0..=n).map(|j| {
                let f = (j % n) as f32 / n as f32;
                let t = i as f32 / rows as f32;
                let e = up * (f * TAU).cos() + east * (f * TAU).sin();
                let w = begin[j] * (1.0 - t * 0.985);
                let d = dir * w.cos() + e * w.sin();
                // (the furrows: deepest near the tie, and hardly any at the brow)
                let r = (f + off * 0.0) * ridges;
                let ridge = (r.fract() * PI).sin().abs().powf(0.55);
                let lift = lerp(0.30, 1.0, ease(0.0, 0.22, t)) * lerp(1.0, 0.62, ease(0.70, 1.0, t));
                let q = self.out(d, g * 1.25 * lift + 0.55 * ridge * ease(0.0, 0.35, t));
                let q = q.lerp(k - dir * 0.4, ease(0.80, 1.0, t) * 0.55);
                (q, ridge, t)
            }).collect()).collect();
            let edge = Edge { thick: 0.5, deep: 0.4, on: [true, false, false, false] };
            self.m.cloth(rows + 1, n + 1, mk, edge, |i, j| {
                let (q, ridge, t) = pts[i][j];
                let f = j as f32 / n as f32;
                (seat.put(q), look.uv((f * 78.0).rem_euclid(WIDE - 0.2) + 0.1, (0.10 + 0.55 * t) * LONG), Hold::one(head), Vec3::splat(lerp(0.66, 1.0, ease(0.0, 0.55, ridge)) * lerp(0.90, 1.0, ease(0.0, 0.2, t)) * lerp(1.0, 0.84, ease(0.80, 1.0, t))))
            });
        }
    }
    fn sidelocks(&mut self) {
        let c = self.c;
        for s in [1.0f32, -1.0] {
            if c.half && s == -c.part { continue; }
            let l = c.locks * c.long * lerp(0.7, 1.0, c.grow) + self.r.s() * 0.8;
            let (g, w) = (self.h(1.5), if c.hime { 5.0 } else { 3.9 });
            let top = self.p(On(s * 74.0, 0.5, g));
            let end = if c.hime { End::Chisel } else { End::Point };
            if l > 11.0 {
                let at = top + v3(s * 0.3, -3.0, 0.2);
                let n = if l > 18.0 { 4 } else { 3 };
                let on = self.swing(at, &vec![DOWN * ((l - 3.0) / n as f32); n], Swing { stiff: 0.24, back: false, arms: true, ..SWING });
                let p = |y: f32, x: f32, z: f32| top + v3(s * x, y, z);
                let (a, b) = (self.p(On(s * 58.0, 10.0, g * 1.1)), self.p(On(s * 70.0, 5.0, g * 1.15)));
                self.laid(&[a, b, top, p(-l * 0.35, 0.4, 0.0), p(-l * 0.70, 0.5, -0.3), p(-l, -0.3, -0.8)], Lock { wide: w, thick: 1.3, end, on, lean: -s * 0.3, ..LOCK });
                self.laid(&[a + v3(0.0, -0.5, 0.8), b + v3(0.0, 0.0, 1.0), top + v3(0.0, 0.0, 1.1), p(-l * 0.30, 0.1, 1.2), p(-l * 0.60, 0.0, 1.3), p(-l * 0.86, -0.4, 0.9)], Lock { wide: w * 0.8, thick: 1.1, end, on, dark: 0.10, ..LOCK });
            } else {
                self.lock(&[On(s * 56.0, 10.4, g), On(s * 68.0, 5.6, g * 1.15), On(s * 73.0, 0.8, g * 1.1), On(s * 73.0, 0.8 - l * 0.55, g), On(s * 69.0, 0.8 - l, g * 0.7)], Lock { wide: w, thick: 1.2, end, lean: -s * 0.35, ..LOCK });
                self.lock(&[On(s * 64.0, 9.4, g * 0.8), On(s * 76.0, 4.8, g), On(s * 80.0, 0.4, g), On(s * 80.0, 0.4 - l * 0.40, g * 0.9), On(s * 78.0, 0.4 - l * 0.74, g * 0.6)], Lock { wide: w * 0.8, thick: 1.0, end, dark: 0.10, ..LOCK });
            }
        }
    }
    fn band(&mut self, s: &mut Sheet, at: Vec3, way: Vec3, r: f32, h: f32, c: Hue, on: Option<usize>) {
        let uv = s.plain(c);
        let mk = self.m.make(Stuff::Silk, 0.7);
        let (seat, head) = (self.seat, self.b.head);
        let first = self.m.dots.len();
        self.m.lathe(seat.put(at - way * h * 0.5), way, Vec3::Z, &[(0.0, r * 0.80), (h * 0.06, r * 0.96), (h * 0.28, r * 1.06), (h * 0.5, r * 1.08), (h * 0.72, r * 1.06), (h * 0.94, r * 0.96), (h, r * 0.80)].map(|(l, w)| (l * seat.k, w * seat.k)), self.f.n(20, 10), 1.0, uv, &|_| Hold::one(head), Vec3::ONE, mk);
        if let Some(on) = on { for k in first..self.m.dots.len() { let h = self.held(on, self.m.dots[k].p); self.m.dots[k].hold = h; } }
    }
    /// A tail: out of what it is tied with, full at once, and drawn out to several points.
    fn tail(&mut self, s: &mut Sheet, at: Vec3, long: f32, wide: f32, out: Vec3, then: Vec3) {
        let g = lerp(0.7, 1.0, self.c.grow);
        let (long, wide) = (long * g, wide * g);
        let (out, then) = (out.normalize(), then.normalize());
        let links = [out * 2.6 * g, then * long * 0.33, DOWN * long * 0.33, DOWN * long * 0.34];
        let Some(on) = self.swing(at, &links, Swing { stiff: 0.045, root: 0.6, drag: 0.045, thick: wide * 0.34, ..SWING }) else { return };
        let mut joint = vec![at];
        for l in links { joint.push(joint[joint.len() - 1] + l); }
        // the way down the middle of it
        let axis = Path::new(&joint);
        let fr = frames(&axis, 33, if out.z.abs() > 0.5 { Vec3::X } else { Vec3::Z });
        let n = 9;
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU + 0.35;
            // (the outer ones are shorter, and turn away at their ends)
            let end = if i == 0 { 1.0 } else { lerp(0.74, 0.98, self.r.f()) };
            let flip = self.r.s() * 0.5;
            let pts: Vec<Vec3> = (0..=6).map(|q| {
                let t = q as f32 / 6.0 * end;
                let (x, z, _) = fr[((t * 32.0).round() as usize).min(32)];
                let full = wide * 0.5 * (0.22 + 0.78 * ease(0.0, 0.26, t)) * lerp(1.0, 0.42, ease(0.45, 1.0, t)) * 0.74;
                let turn = a + flip * ease(0.4, 1.0, t);
                axis.at(t) + (x * turn.sin() + z * turn.cos() * 0.72) * (full * (1.0 + 0.22 * ease(0.60, 1.0, t / end)))
            }).collect();
            let lean = self.r.s() * 0.5;
            self.free(&pts, &axis, Lock { wide: wide * 0.62, thick: wide * 0.17, root: 0.35, on: Some(on), dark: if i % 3 == 1 { 0.08 } else { 0.0 }, lean, flat: 0.9, free: true, ..LOCK });
        }
        let tie = self.c.tie;
        self.band(s, at + out * 1.5 * g, out, wide * 0.26, 1.5, tie, Some(on));
    }
    /// A lock that looks away from the middle of something it is one of, and not from the head.
    fn free(&mut self, pts: &[Vec3], axis: &Path, o: Lock) {
        let first = self.m.dots.len();
        // (turned so that its back is to that)
        let was = MID;
        let _ = was;
        let path = Path::new(pts);
        let near = |p: Vec3| { let mut b = (f32::MAX, Vec3::ZERO); for i in 0..=24 { let q = axis.at(i as f32 / 24.0); let d = (q - p).length_squared(); if d < b.0 { b = (d, q); } } b.1 };
        let z0 = path.at(0.3) - near(path.at(0.3));
        self.around(pts, z0, &near, o);
        debug_assert!(first <= self.m.dots.len());
    }
    fn around(&mut self, pts: &[Vec3], z0: Vec3, near: &dyn Fn(Vec3) -> Vec3, o: Lock) {
        let path = Path::new(pts);
        let rows = self.f.n(((path.long / 1.6) as usize).clamp(8, 18), 6).max(6);
        let across: &[f32] = if self.f.k > 0.6 { &ACROSS } else { &[-1.0, -0.5, 0.0, 0.5, 1.0] };
        let u0 = self.r.f() * (WIDE - o.wide.min(WIDE - 1.0));
        let wave = self.c.wave.max(self.c.curl * 0.8);
        let (turns, start) = (path.long / 9.0, self.r.f() * 6.0);
        let part = self.m.fresh();
        let (seat, head, look) = (self.seat, self.b.head, self.look);
        let mut last = z0;
        let ring: Vec<(Vec3, Vec3, Vec3, f32, f32, f32)> = (0..=rows).map(|i| {
            let t = i as f32 / rows as f32;
            let t = lerp(t, 1.0 - (1.0 - t) * (1.0 - t), 0.35);
            let (c, y) = (path.at(t), path.way(t));
            let d = c - near(c);
            let z = (d - y * d.dot(y)).try_normalize().unwrap_or(last);
            let z = last.lerp(z, 0.6);
            let z = (z - y * z.dot(y)).normalize_or(last);
            last = z;
            let x = z.cross(y).normalize_or(Vec3::X);
            let q = match o.end { End::Point => ((t - 0.52) / 0.48).max(0.0), _ => ((t - 0.80) / 0.20).max(0.0) };
            let w = o.wide * lerp(o.root, 1.0, ease(0.0, 0.25, t)) * match o.end { End::Point => (1.0 - q.powf(1.8)).max(0.0).powf(0.95), End::Chisel => 1.0 - 0.45 * q * q, End::Round => (1.0 - q * q).max(0.0).sqrt() };
            let sway = wave * 1.1 * ease(0.15, 0.5, t) * ((t * turns + start) * TAU * 0.5).sin();
            (c + x * (o.lean * o.wide * 0.4 * q * q + sway), x, z, w.max(0.015), o.thick * lerp(0.4, 1.0, ease(0.0, 0.2, t)) * lerp(1.0, 0.4, ease(0.45, 1.0, t)), t)
        }).collect();
        for below in [false, true] {
            let mk = Make { stuff: Stuff::Hair, line: 0.72, smooth: self.m.fresh(), part };
            let cols = if below { 4 } else { across.len() };
            let first = self.m.grid(rows + 1, cols, mk, |i, j| {
                let (c, x, z, w, h, t) = ring[i];
                let u = if below { 1.0 - j as f32 / (cols - 1) as f32 * 2.0 } else { across[j] };
                let up = -o.flat * (u * w * 0.5).powi(2) / (o.wide * 0.9) + if below { -0.3 * h * (1.0 - u * u) } else { h * (1.0 - u.abs().powf(2.2)) };
                let edge = if u.abs() > 0.97 && !below { lerp(0.7, 0.5, ease(0.0, 0.2, t)) } else { 1.0 };
                (seat.put(c + x * (u * w * 0.5) + z * up), look.uv((u0 + (u * 0.5 + 0.5) * o.wide).clamp(0.0, WIDE), (0.16 + 0.83 * t) * LONG), Hold::one(head), Vec3::splat((1.0 - o.dark) * edge * if below { 0.72 } else { lerp(0.74, 1.0, ease(0.0, 0.16, t)) }))
            });
            if let Some(on) = o.on { for k in first as usize..self.m.dots.len() { let h = self.held(on, self.m.dots[k].p); self.m.dots[k].hold = h; } }
        }
    }
    fn tails(&mut self, s: &mut Sheet, t: Tail) {
        let long = match t { Tail::High => 27.0, Tail::Twin => 26.0, _ => 23.0 } * self.c.long;
        match t {
            Tail::Low => { let k = self.knot(0.0); self.tail(s, k, long, 8.6, v3(0.0, -0.25, 1.0), v3(0.0, -1.0, 0.20)) }
            Tail::High => { let k = self.knot(0.0); self.tail(s, k, long, 8.8, v3(0.0, 0.35, 1.0), v3(0.0, -1.0, 0.5)) }
            Tail::Side => { let k = self.knot(0.0); self.tail(s, k, long * 0.95, 7.8, v3(-1.0, -0.3, 0.2), v3(-0.25, -1.0, 0.0)) }
            Tail::Twin => for q in [1.0, -1.0] { let k = self.knot(q); self.tail(s, k, long, 7.6, v3(q, 0.15, 0.35), v3(q * 0.35, -1.0, 0.1)) },
        }
    }
    /// Combed straight back from the brow, in furrows, and down to where it ends.
    fn slicked(&mut self) {
        for (i, x) in [-5.4f32, -1.8, 1.8, 5.4, -7.6, -3.6, 0.0, 3.6, 7.6].into_iter().enumerate() {
            let low = self.line(PI * 0.94);
            let g = self.h(1.3);
            let a = (x / 8.2).clamp(-0.95, 0.95).asin();
            let y0 = self.line(a) + 0.2;
            let from = self.l.bone(a, y0);
            let (p1, p2) = (self.out(v3(x * 0.95, 8.0, -6.4), g * 1.2), self.out(v3(x * 1.05, 10.0, 0.6), g * 1.25));
            let (p3, p4) = (self.out(v3(x * 1.05, 5.0, 9.0), g), self.p(On(180.0 - x * 7.0, low + 0.6, 0.35)));
            self.laid(&[from, p1, p2, p3, p4], Lock { wide: 4.4, thick: 0.95, root: 0.75, end: End::Chisel, dark: if i < 4 { 0.08 } else { 0.0 }, ..LOCK });
        }
        for q in [1.0f32, -1.0] { let g = self.h(0.9); self.lock(&[On(q * 62.0, 4.8, 0.3), On(q * 84.0, 6.4, g), On(q * 112.0, 4.6, g), On(q * 140.0, self.line(2.4) + 1.0, 0.4)], Lock { wide: 4.8, thick: 0.8, root: 0.7, end: End::Chisel, dark: 0.05, ..LOCK }); }
    }
    /// Long hair down the back: laid over the head from the crown, and from the nape on it swings.
    fn curtain(&mut self) {
        let c = self.c;
        let long = c.curtain * c.long * lerp(0.6, 1.0, c.grow);
        let free = long > 17.0;
        let n = if free { 4 } else { 2 };
        let back = self.h(1.6);
        for (i, u) in [-1.0f32, 1.0, 0.0, -0.5, 0.5].into_iter().enumerate() {
            let a = 180.0 - u * 72.0;
            let root = self.p(On(a, -5.0, back * (1.0 - 0.25 * u.abs())));
            let root = v3(root.x * 0.96, root.y, root.z);
            let l = long * (1.0 - u.abs() * if c.hime { 0.0 } else { 0.10 }) + if c.hime { 0.0 } else { self.r.s() * 1.2 };
            let on = if c.brim.is_some() || free || i < 5 { self.swing(root, &vec![DOWN * (l / n as f32); n], Swing { stiff: if free { 0.08 } else { 0.22 }, thick: 1.5, ..SWING }) } else { None };
            let over = if i >= 2 { 0.5 } else { 0.0 };
            let (g, wide) = (self.h(1.9) + over, 8.6);
            let flick = if c.flick { 2.4 } else { -0.4 };
            let end = if c.hime || c.fringe == Fringe::Blunt && c.wave < 0.3 { End::Chisel } else { End::Point };
            let (j, lean) = (self.r.s() * 0.8, self.r.s() * 0.4);
            let p = |x: f32, y: f32, z: f32| root + v3(x, y, z + over);
            self.laid(&[self.p(On(a * 0.94, 13.72, self.h(1.0))), self.p(On(a, 10.2, g)), self.p(On(a, 4.0, g * 1.05)), p(0.0, 2.0, 0.1), p(u * 0.5, -l * 0.35, 0.2), p(u * 0.8 + j, -l * 0.70, 0.0), p(u * if c.flick { 2.2 } else { 0.6 } + j, -l, flick)], Lock { wide, thick: 1.5, root: 0.35, end, on, dark: if i < 2 { 0.09 } else { 0.0 }, lean, ..LOCK });
            if end == End::Point {
                // and beside each a thinner one that ends sooner
                let (w, e) = (self.r.between(3.4, 4.6), self.r.between(0.62, 0.84));
                let x = if u == 0.0 { 2.6 } else { u.signum() * 2.4 };
                self.laid(&[self.p(On(a + x * 2.0, 8.0, g + 0.3)), self.p(On(a + x * 2.0, 2.0, g + 0.4)), p(x, -2.0, 0.9), p(x * 1.1, -l * e * 0.55, 1.0), p(x * 1.2 + j, -l * e, 0.5 + flick * 0.6)], Lock { wide: w, thick: 1.0, on, lean: -lean, ..LOCK });
            }
        }
    }
    /// Cut off round the jaw: it stands out over the ears and turns in underneath.
    fn bob(&mut self) {
        let c = self.c;
        let g = self.h(2.0);
        let end = -6.2 - c.bob * c.long * 0.62;
        for (i, a) in [78.0f32, -78.0, 102.0, -102.0, 128.0, -128.0, 154.0, -154.0, 180.0, 90.0, -90.0, 115.0, -115.0, 141.0, -141.0, 167.0, -167.0].into_iter().enumerate() {
            if c.half && a * c.part < 0.0 && a.abs() < 120.0 { continue; }
            let over = i >= 9;
            let j = if c.sharp { 0.0 } else { self.r.s() * 0.9 };
            // (longer before than behind, where it is cut with a line)
            let y = end - if c.sharp { 2.2 * ease(170.0, 80.0, a.abs()) } else { 0.0 } + j;
            let (out, turn) = (if over { g + 0.35 } else { g }, self.r.s() * if c.sharp { 0.0 } else { 5.0 });
            let tip = if c.flick { out * 1.5 } else { out * 0.30 - 0.9 };
            self.lock(&[On(a * 0.92, 13.72, self.h(1.0)), On(a, 9.8, out), On(a, 3.6, out * 1.10), On(a, -2.0, out * 1.16), On(a, lerp(-2.0, y, 0.62), out * 1.05), On(a + turn, y, tip)], Lock { wide: if over { 4.6 } else { 7.0 }, thick: 1.25, root: 0.35, end: if c.sharp { End::Chisel } else { End::Point }, dark: if over { 0.0 } else { 0.08 }, lean: turn * 0.06, ..LOCK });
        }
    }
    /// Plaited: one half of it over the other, and over again, each time a fat drop of it.
    fn plait(&mut self, s: &mut Sheet, at: Vec3, long: f32, wide: f32, stiff: f32) {
        let n = ((long / 4.4).round() as usize).clamp(2, 6);
        let Some(on) = self.swing(at, &vec![DOWN * (long / n as f32); n], Swing { stiff, arms: true, thick: wide * 0.5, ..SWING }) else { return };
        let each = wide * 0.72;
        let m = (long / each).round().max(3.0) as usize;
        for i in 0..m {
            for side in [1.0f32, -1.0] {
                let y = -(i as f32 + if side > 0.0 { 0.0 } else { 0.5 }) * each;
                let w = wide * lerp(1.0, 0.66, ease(0.35, 1.0, -y / long));
                let pts = [v3(side * w * 0.46, y + each * 0.55, -0.02 * w), v3(side * w * 0.44, y, 0.10 * w), v3(side * w * 0.20, y - each * 0.55, 0.22 * w), v3(-side * w * 0.16, y - each * 1.08, 0.12 * w)].map(|q| at + q);
                let axis = Path::new(&[at + v3(0.0, y + 2.0, -0.2 * w), at + v3(0.0, y - 2.0, -0.2 * w)]);
                let near = |p: Vec3| { let _ = &axis; v3(at.x, p.y, at.z - 0.15 * w) };
                self.around(&pts, v3(side * 0.6, 0.0, 1.0), &near, Lock { wide: w * 0.64, thick: w * 0.30, root: 0.55, end: End::Round, on: Some(on), dark: if side > 0.0 { 0.0 } else { 0.05 }, flat: 0.8, ..LOCK });
                let back = pts.map(|p| v3(p.x, p.y, at.z - (p.z - at.z) - 0.2 * w));
                self.around(&back, v3(side * 0.6, 0.0, -1.0), &near, Lock { wide: w * 0.64, thick: w * 0.28, root: 0.55, end: End::Round, on: Some(on), dark: 0.10, flat: 0.8, ..LOCK });
            }
        }
        let e = at + DOWN * long;
        let (tie, bead) = (self.c.tie, self.c.bead);
        self.band(s, e, DOWN, wide * 0.34, 1.2, if self.c.beads { bead } else { tie }, Some(on));
        let near = |p: Vec3| v3(at.x, p.y, at.z);
        for i in 0..4 { let a = i as f32 * 1.6; let d = v3(a.sin(), 0.0, a.cos()) * wide * 0.2; self.around(&[e + d * 0.5, e + d * 1.5 + DOWN * 1.8, e + d * 0.9 + DOWN * 4.2], d, &near, Lock { wide: wide * 0.44, thick: wide * 0.16, root: 0.6, on: Some(on), flat: 0.8, ..LOCK }); }
        if self.c.beads { for t in [0.28, 0.62] { self.band(s, at + DOWN * (long * t), DOWN, wide * 0.50, 0.9, bead, Some(on)); } }
    }
    fn braids(&mut self, s: &mut Sheet, t: Plait) {
        let long = lerp(0.68, 1.0, self.c.grow) * self.c.long;
        match t {
            Plait::Back => { let k = self.knot(0.0); self.plait(s, k + v3(0.0, 0.4, 0.0), 27.0 * long, 5.0, 0.10); }
            Plait::Twin => for q in [1.0, -1.0] { let k = self.knot(q); self.plait(s, k + v3(0.0, 0.3, 0.0), 24.0 * long, 4.2, 0.14); },
            Plait::Many => for i in 0..7 { let u = (i as f32 / 6.0 - 0.5) * 2.0; let q = self.p(On(180.0 - u * 96.0, -4.0, self.h(1.2))); self.plait(s, q, (17.0 - u.abs() * 3.5) * long, 2.5, 0.16); },
        }
    }
    /// Ropes of it.
    fn locs(&mut self, s: &mut Sheet) {
        let g = lerp(0.7, 1.0, self.c.grow) * self.c.long;
        for i in 0..11 {
            let a = (i as f32 / 10.0 - 0.5) * 2.0 * 112.0;
            if self.c.shaved && a.abs() > 74.0 { continue; }
            let l = (13.0 + self.r.f() * 7.5) * g;
            let b = 180.0 - a;
            let out = self.h(1.5);
            let root = self.p(On(b, -1.0, out));
            let on = if i % 2 == 0 { self.swing(root, &[DOWN * (l / 3.0); 3], Swing { stiff: 0.18, arms: true, thick: 0.9, ..SWING }) } else { self.swings.len().checked_sub(1) };
            for d in [0.0f32, 1.0] {
                let j = self.r.s() * 2.0;
                let x = b + (d - 0.5) * 9.0;
                let (p0, p1, p2) = (self.p(On(x * 0.96, 13.5, self.h(0.8))), self.p(On(x, 8.0, out * 1.1 + d * 0.5)), self.p(On(x, 1.0, out + d * 0.5)));
                let e = root + v3((d - 0.5) * 1.6, 0.0, d * 0.7);
                let near = |p: Vec3| if p.y > -2.0 { MID } else { v3(0.0, p.y, 0.0) };
                self.around(&[p0, p1, p2, e + DOWN * l * 0.35, e + v3(j * 0.3, -l * (0.92 - d * 0.14), 0.0)], v3(0.0, 1.0, 0.3), &near, Lock { wide: 1.75, thick: 0.85, root: 0.9, end: End::Round, on, dark: d * 0.08, flat: 0.0, ..LOCK });
            }
            if self.c.beads && i % 2 == 0 { if let Some(on) = on { let c = self.c.bead; self.band(s, root + DOWN * (l * 0.72), DOWN, 1.15, 1.1, c, Some(on)); } }
        }
    }
    fn ringlets(&mut self) {
        for i in 0..7 {
            let u = (i as f32 / 6.0 - 0.5) * 2.0;
            let l = 15.0 * self.c.long;
            let root = self.p(On(180.0 - u * 104.0, -4.0, self.h(1.4)));
            let on = self.swing(root, &[DOWN * (l / 4.0); 4], Swing { drag: 0.08, weight: 0.8, arms: true, thick: 1.5, ..SWING });
            self.coil(root + v3(0.0, 1.5, 0.0), DOWN, l, 1.05, 2.5, on);
        }
    }
    /// A curl, wound about a way that it hangs.
    fn coil(&mut self, at: Vec3, way: Vec3, long: f32, r: f32, wide: f32, on: Option<usize>) {
        let turns = (long / (wide * 0.98)).max(1.0);
        let start = self.r.f() * TAU;
        let (x, z) = { let z = (v3(0.3, 0.2, 1.0) - way * way.dot(v3(0.3, 0.2, 1.0))).normalize(); (way.cross(z), z) };
        let n = (turns * 6.0) as usize + 2;
        let pts: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = start + t * turns * TAU; at + way * (long * t) + (x * a.sin() + z * a.cos()) * (r * lerp(0.7, 1.0, ease(0.0, 0.2, t)) * lerp(1.0, 0.55, ease(0.6, 1.0, t))) }).collect();
        let near = |p: Vec3| at + way * (p - at).dot(way);
        let was = self.f.k;
        self.f.k = was.min(1.0);
        self.around(&pts, pts[0] - at, &near, Lock { wide, thick: 0.95, root: 0.7, on, flat: 0.5, ..LOCK });
        self.f.k = was;
    }
    /// Curls that stand out all round: fat drops of them, turned every way.
    fn cloud(&mut self) {
        let c = self.c;
        let deep = self.h(if c.coil { 3.6 } else { 2.6 });
        let n = if c.coil { 120 } else { 74 };
        // (spread evenly over the head, as far down as it goes)
        for i in 0..n {
            let y = 1.0 - (i as f32 + 0.5) / n as f32 * 1.72;
            let a = i as f32 * 2.399_963;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let d = v3(a.sin() * r, y, -a.cos() * r);
            let q = self.out(d, 0.0);
            let az = q.x.atan2(-q.z);
            if q.y < self.line(az) + 0.8 || (az.abs() < 1.15 && q.y < 7.2) { continue; }
            let size = lerp(2.5, 3.5, self.r.f()) * if c.coil { 0.84 } else { 1.0 };
            let h = deep * lerp(0.80, 1.05, self.r.f()) * if y > 0.3 { 1.0 } else { 0.86 };
            let side = v3(self.r.s(), self.r.s(), self.r.s());
            let t = (side - d * side.dot(d)).normalize_or(Vec3::X);
            let b = d.cross(t);
            let m = q + d * h * 0.46;
            // a drop that goes round on itself, and is closed in the middle
            let pts: Vec<Vec3> = (0..7).map(|k| { let w = k as f32 / 6.0; let g = w * 4.2; m + (t * g.cos() + b * g.sin()) * (size * lerp(0.50, 0.10, w)) + d * (h * 0.30 * w) }).collect();
            let near = |_: Vec3| m - d * 3.0;
            self.around(&pts, d, &near, Lock { wide: size * 1.05, thick: 1.15, root: 0.7, end: End::Round, dark: if i % 3 == 0 { 0.10 } else { 0.0 }, flat: 0.9, ..LOCK });
        }
    }
    fn loops(&mut self, s: &mut Sheet) {
        for q in [1.0f32, -1.0] {
            let c = v3(q * (8.0 + self.h(1.6)), -1.0, 1.0);
            let pts: Vec<Vec3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * 5.6 - 0.3; c + v3(q * 0.3, a.cos() * 4.2, a.sin() * 3.6) }).collect();
            let near = |_: Vec3| c;
            self.around(&pts, Vec3::Y, &near, Lock { wide: 3.0, thick: 1.4, root: 0.9, end: End::Chisel, flat: 0.2, ..LOCK });
            self.around(&pts, v3(q, 0.0, 0.0), &|p| p - v3(q, 0.0, 0.0), Lock { wide: 2.4, thick: 0.9, root: 0.9, end: End::Chisel, flat: 0.2, dark: 0.05, ..LOCK });
            let g = self.c.bead;
            self.band(s, c + v3(0.0, 4.2, -0.6), v3(0.0, 0.3, 1.0).normalize(), 1.7, 1.0, g, None);
        }
    }
    /// Wound up into a ball.
    fn ball(&mut self, at: Vec3, r: f32, up: Vec3) {
        let up = up.normalize();
        let x = up.any_orthonormal_vector();
        let z = up.cross(x);
        let n = 9;
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU;
            // each from below on the one side over the top, round to the other
            let pts: Vec<Vec3> = (0..=6).map(|k| { let t = k as f32 / 6.0; let (b, e) = (a + t * 1.9, lerp(-1.05, 1.25, t)); at + (x * b.sin() + z * b.cos()) * (r * e.cos()) + up * (r * 0.86 * e.sin()) }).collect();
            let near = |_: Vec3| at;
            self.around(&pts, x * a.sin() + z * a.cos(), &near, Lock { wide: r * 0.98, thick: r * 0.24, root: 0.6, end: End::Round, dark: if i % 2 == 0 { 0.06 } else { 0.0 }, flat: 0.7, ..LOCK });
        }
    }
    fn buns(&mut self, s: &mut Sheet, t: Bun) {
        let (tie, k) = (self.c.tie, self.knot(1.0));
        let t = if self.c.brim.is_some() { Bun::Back } else { t };
        let k = if self.c.brim.is_some() { v3(0.0, -2.4, 10.4 + self.h(1.0)) } else { k };
        match t {
            Bun::Twin => for q in [1.0f32, -1.0] { let k = self.knot(q); let up = v3(q * 0.55, 1.0, 0.1).normalize(); self.ball(k + up * 3.4, 3.9, up); self.band(s, k + up * 0.2, up, 2.6, 1.1, tie, None); },
            _ => {
                let up = (k - MID).normalize();
                let r = if t == Bun::Back { 4.3 } else { 4.5 };
                self.ball(k + up * r * 0.72, r, up);
                self.band(s, k - up * 0.2, up, r * 0.68, 1.1, tie, None);
                if t == Bun::Sticks {
                    let uv = s.plain(hex(0xE6DCC8));
                    let red = s.plain(hex(0xC23A3A));
                    let mk = self.m.make(Stuff::Gloss, 0.6);
                    let (seat, head) = (self.seat, self.b.head);
                    for q in [1.0f32, -1.0] {
                        let way = v3(q * 0.75, 0.55, -0.2).normalize();
                        let c = k + up * r * 0.85;
                        self.m.lathe(seat.put(c - way * 7.5), way, Vec3::Z, &[(0.0, 0.05), (1.0, 0.22), (14.0, 0.30), (15.0, 0.30), (15.0, 0.0)].map(|(l, w)| (l * seat.k, w * seat.k)), 8, 1.0, uv, &|_| Hold::one(head), Vec3::ONE, mk);
                        self.m.lathe(seat.put(c + way * 7.0), way, Vec3::Z, &[(0.0, 0.0), (0.2, 0.55), (0.8, 0.80), (1.4, 0.55), (1.6, 0.0)].map(|(l, w)| (l * seat.k, w * seat.k)), 10, 1.0, red, &|_| Hold::one(head), Vec3::ONE, mk);
                    }
                }
                if t == Bun::Messy { for _ in 0..7 { let a = self.r.f() * TAU; let c = k + up * r * 0.9; let d = (v3(a.sin(), 0.35 + self.r.f() * 0.5, a.cos())).normalize(); let l = self.r.between(2.4, 4.6); self.laid(&[c + d * r * 0.7, c + d * (r + l * 0.5) + v3(0.0, 0.6, 0.0), c + d * (r + l) - v3(0.0, 0.4, 0.0)], Lock { wide: 1.5, thick: 0.4, flat: 0.0, ..LOCK }); } }
            }
        }
    }
    /// A braid laid right round the head.
    fn wreath(&mut self) {
        let n = 26;
        let g = self.h(1.7);
        for i in 0..n {
            let a = i as f32 / n as f32 * 360.0;
            let side = if i % 2 == 0 { 1.0f32 } else { -1.0 };
            let lift = 8.6 + 1.2 * a.to_radians().cos();
            let p = |d: f32, y: f32, h: f32| self.p(On(a + d, lift + y, g + h));
            let pts = [p(-9.0, side * 1.3, 0.1), p(-3.0, side * 1.1, 0.8), p(5.0, side * 0.2, 1.2), p(12.0, -side * 0.9, 0.6)];
            self.around(&pts, pts[1] - MID, &|_| MID, Lock { wide: 2.5, thick: 1.0, root: 0.6, end: End::Round, dark: if side > 0.0 { 0.0 } else { 0.06 }, flat: 0.5, ..LOCK });
        }
    }
    fn crest(&mut self) {
        for i in 0..9 {
            let t = i as f32 / 8.0;
            let d = v3(0.0, lerp(0.75, 0.62, (t - 0.45).abs() * 2.0), lerp(-1.0, 0.95, t));
            let q = self.out(d, 0.1);
            let up = (q - MID).normalize();
            let tall = 5.2 + 4.6 * (t * PI).sin() + self.r.s() * 0.6;
            for s in [1.0f32, -1.0] {
                let pts = [q, q + up * tall * 0.45 + v3(s * 0.25, 0.0, 0.3), q + up * tall * 0.8 + v3(0.0, 0.2, 1.2), q + up * tall + v3(self.r.s() * 0.5, 0.4, 2.4)];
                self.around(&pts, v3(s, 0.0, 0.0), &|p| p - v3(s, 0.0, 0.0), Lock { wide: 3.8, thick: 0.9, root: 0.8, dark: if i % 2 == 0 { 0.05 } else { 0.0 }, flat: 0.1, ..LOCK });
            }
        }
    }
    fn tufts(&mut self, n: usize) {
        for i in 0..n + 3 {
            let a = i as f32 / (n + 3) as f32 * TAU + self.r.f();
            let e = self.r.between(0.55, 1.15);
            let d = v3(a.sin() * e.cos(), e.sin(), a.cos() * e.cos());
            if d.z < -0.55 { continue; }
            let (q, l) = (self.out(d, self.h(1.4)), self.r.between(3.2, 4.6));
            // (down along the head first, and then off it)
            let along = v3(d.x, -0.55, d.z * 0.9 + 0.1).normalize();
            let along = (along - d * along.dot(d)).normalize_or(Vec3::X);
            let s = self.r.s();
            self.laid(&[q - along * 1.6 - d * 0.5, q + along * l * 0.45 + d * 0.5, q + along * l + d * 1.5 + v3(s * 0.6, 0.0, 0.0)], Lock { wide: 3.6, thick: 0.85, root: 0.7, lean: s * 0.6, flat: 0.3, ..LOCK });
        }
    }
    fn rolls(&mut self) {
        for q in [1.0f32, -1.0] {
            let c = self.out(v3(q * 0.50, 0.95, -0.55), 2.6);
            let way = v3(q * 0.35, -0.22, -1.0).normalize();
            let up = (c - MID).normalize();
            let x = way.cross(up).normalize();
            for ring in 0..3 {
                let o = way * ((ring as f32 - 1.0) * 2.5);
                let r = [2.7, 3.1, 2.8][ring];
                let pts: Vec<Vec3> = (0..=9).map(|k| { let g = k as f32 / 9.0 * 7.4 * q; let rr = r * lerp(1.0, 0.42, ease(0.5, 1.0, k as f32 / 9.0)); c + o + (up * g.cos() + x * g.sin()) * rr }).collect();
                self.around(&pts, up, &|p| { let d = (p - c).dot(way); c + way * d }, Lock { wide: 3.0, thick: 0.6, root: 0.8, end: End::Chisel, dark: if ring == 1 { 0.0 } else { 0.05 }, flat: 0.0, ..LOCK });
            }
        }
    }
    /// A beard: locks from the cheeks and the chin, as short or as long as it is worn. (Stubble is painted, whoever paints the face does that.)
    fn beard(&mut self, s: &mut Sheet) {
        let kind = self.c.beard;
        let l = self.l;
        let on = |x: f32, y: f32, h: f32| l.before(x, y) + v3(x * 0.05, 0.0, -h);
        if kind != Beard::Chops {
            // on the lip, from under the nose out past the corners of the mouth; and down there if there is nothing else of it
            let droop = kind == Beard::Moustache;
            for q in [1.0f32, -1.0] { self.laid(&[on(q * 0.10, -4.42, 0.10), on(q * 1.25, -4.66, 0.20), on(q * 2.25, if droop { -5.20 } else { -5.05 }, 0.14), on(q * if droop { 2.75 } else { 2.7 }, if droop { -6.3 } else { -5.9 }, 0.04)], Lock { wide: 1.15, thick: 0.30, root: 0.62, lean: q * 0.2, flat: 0.3, ..LOCK }); }
        }
        match kind {
            Beard::Moustache | Beard::None => {}
            Beard::Chops => { self.jaw([93.0, 40.0], 0.5, 0.45); self.jaw([-40.0, -93.0], 0.5, 0.45); }
            Beard::Goatee => self.jaw([19.0, -19.0], 2.3, 0.50),
            Beard::Short => self.jaw([93.0, -93.0], 1.0, 0.45),
            Beard::Full => self.jaw([93.0, -93.0], 3.0, 0.75),
            Beard::Long => self.jaw([93.0, -93.0], 7.4, 0.85),
            Beard::Braided | Beard::Forked => {
                self.jaw([93.0, -93.0], 2.6, 0.75);
                let was = (self.c.beads, self.c.tie);
                (self.c.beads, self.c.tie) = (false, self.c.bead);
                for x in if kind == Beard::Forked { &[1.7f32, -1.7][..] } else { &[0.0][..] } { let p = l.skin(0.0, -8.3); self.plait(s, v3(*x, -9.6, p.z + 0.9), 7.0, 2.1, 0.24); }
                (self.c.beads, self.c.tie) = was;
            }
        }
    }
    /// A beard, as it lies on a jaw: down beside the ears, round under the cheeks and about the mouth, and below the chin out in points. `span`: from where to where round the face, degrees.
    fn jaw(&mut self, span: [f32; 2], long: f32, thick: f32) {
        let l = self.l;
        let whole = span[0] > 60.0 && span[1] < -60.0;
        let mk = self.m.make(Stuff::Hair, 0.72);
        let (rows, n) = (self.f.n(18, 9), self.f.n(((span[0] - span[1]) * 0.45) as usize, 10));
        let (seat, head, look, turn) = (self.seat, self.b.head, self.look, self.r.f() * 9.0);
        // where it begins
        let small = !whole && span[0] < 30.0;
        let high = if small { Curve::new(&[(0.0, -6.50), (9.0, -6.55), (19.0, -7.3), (30.0, -7.8)]) } else { Curve::new(&[(0.0, -6.50), (11.0, -6.42), (19.0, -5.75), (25.0, -5.05), (36.0, -4.75), (52.0, -4.0), (66.0, -2.3), (79.0, 0.2), (93.0, 1.6)]) };
        let tooth = |d: f32, w: f32| 1.0 - ((d / w + turn).rem_euclid(1.0) * 2.0 - 1.0).abs();
        let pts: Vec<Vec<Vec3>> = (0..=rows).map(|i| (0..=n).map(|j| {
            let d = lerp(span[0], span[1], j as f32 / n as f32);
            let (a, t) = (d.to_radians(), i as f32 / rows as f32);
            let end = ease(0.0, 7.0, span[0] - d) * ease(0.0, 7.0, d - span[1]);
            let (top, edge) = (high.at(d.abs()) + 0.42 * tooth(d * 1.0, 8.5), l.low(a) + 0.25);
            let top = if whole { top } else { lerp((top + edge) * 0.5, top, end) };
            // (the first part of it lies on the face, the last hangs from that)
            let on = (t / 0.62).min(1.0);
            let y = lerp(top.max(edge + 0.3), edge, on);
            let p = l.skin(a, y);
            let out = v3(p.x * 0.9, 0.10 * (y + 5.0), p.z).normalize_or(Vec3::NEG_Z);
            let p = p + out * (0.04 + thick * ease(0.0, 0.55, on) * (0.75 + 0.25 * bell(d / 40.0)));
            let u = ((t - 0.62) / 0.38).max(0.0);
            let far = (if small { bell(d / 15.0) } else { 0.10 + 0.90 * bell(d / if long > 5.0 { 30.0 } else { 44.0 }) }) * (0.58 + 0.42 * tooth(d, 12.5)) * long + 0.35;
            p + v3(-p.x * 0.34 * u * u * (long / 5.0).min(1.4), -far * u, (0.10 + 0.16 * far) * u * u)
        }).collect()).collect();
        let e = Edge { thick: thick * 0.8, deep: 0.6, on: [false, true, !whole, !whole] };
        let wide = (WIDE - 0.4) / n as f32;
        self.m.cloth(rows + 1, n + 1, mk, e, |i, j| {
            let (t, d) = (i as f32 / rows as f32, lerp(span[0], span[1], j as f32 / n as f32));
            let c = lerp(0.80, 1.0, ease(0.0, 0.25, t)) * lerp(1.0, 0.66 + 0.34 * tooth(d, 12.5), ease(0.62, 1.0, t));
            (seat.put(pts[i][j]), look.uv(0.2 + j as f32 * wide, 1.0 + t * LONG * 0.55), Hold::one(head), Vec3::splat(c))
        });
    }
    /// The lock that will not lie down: up from the crown, over, and down at its tip.
    fn ahoge(&mut self) {
        let s = self.c.part;
        let at = self.out(v3(-0.10 * s, 1.0, -0.22), self.h(1.2));
        let on = self.swing(at, &[v3(s * 1.0, 3.4, -0.2), v3(s * 2.9, 1.0, -0.2)], Swing { stiff: 0.42, drag: 0.05, weight: 0.4, thick: 0.5, back: false, ..SWING });
        self.laid(&[at - v3(0.0, 1.0, 0.0), at + v3(s * 0.2, 1.6, 0.0), at + v3(s * 1.2, 3.6, -0.2), at + v3(s * 3.0, 4.6, -0.3), at + v3(s * 4.8, 3.9, -0.5)], Lock { wide: 1.5, thick: 0.4, root: 0.7, on, flat: 0.0, ..LOCK });
    }
}
