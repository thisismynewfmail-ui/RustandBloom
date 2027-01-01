//! The tools for laying out a town: streets along any line, squares and gardens of any shape, water, walls, and ground set aside
//! for something in particular. All of it is put straight on the ground, a cell to a metre, and what is there stays there: a
//! street does not go through a square, nor through a house.

use super::*;
use crate::civ::arch::*;
use crate::civ::canvas::Stand;
use crate::civ::names;
use crate::civ::plan::{self, Order};
use crate::noise::perlin2;

pub type P = (f32, f32);
/// In how many directions the edge of a town is known.
pub const ROUND: usize = 128;

/// A sort of street: half as wide as it is without its pavements, how wide those are, and what there is on it.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub half: f32,
    pub walk: f32,
    pub rank: u8,
    pub sort: u8,
    /// the longest bridge it is worth
    pub bridge: f32,
}
pub const fn way(half: f32, walk: f32, bridge: f32) -> Way {
    Way { half, walk, rank: 2, sort: sort::PLAIN, bridge }
}
impl Way {
    pub fn of(self, sort: u8) -> Way {
        Way { sort, ..self }
    }
    pub fn wide(self) -> f32 {
        self.half + self.walk
    }
}

/// So far from `c` in a direction.
pub fn out(c: P, a: f32, r: f32) -> P {
    (c.0 + a.cos() * r, c.1 + a.sin() * r)
}
pub fn apart(a: P, b: P) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
/// A line from one place to another in pieces of about so many metres.
pub fn pieces(a: P, b: P, long: f32) -> Vec<P> {
    let n = (apart(a, b) / long).round().max(1.0) as i32;
    (0..=n).map(|k| mix(a, b, k as f32 / n as f32)).collect()
}
/// The same through some corners, and each of them taken in a curve, as far as there is room for it: what runs on rails does not turn on its heel. If it comes back to
/// where it began there is no corner there either: it begins in the middle of its first side.
pub fn curved(v: &[P], r: f32, long: f32) -> Vec<P> {
    let round = v.len() > 3 && apart(v[0], v[v.len() - 1]) < 0.5;
    let mut w: Vec<P> = vec![];
    if round { let half = mix(v[0], v[1], 0.5); w.push(half); w.extend(&v[1..v.len() - 1]); w.push(v[0]); w.push(half); } else { w.extend(v); }
    let mut out: Vec<P> = vec![w[0]];
    let mut to = |out: &mut Vec<P>, p: P, long: f32| { let a = out[out.len() - 1]; if apart(a, p) > 0.5 { out.extend(pieces(a, p, long).into_iter().skip(1)); } };
    for k in 1..w.len() - 1 {
        let (a, b, c) = (w[k - 1], w[k], w[k + 1]);
        let (l0, l1) = (apart(a, b).max(0.1), apart(b, c).max(0.1));
        let (u, n) = (((b.0 - a.0) / l0, (b.1 - a.1) / l0), ((c.0 - b.0) / l1, (c.1 - b.1) / l1));
        let turn = (u.0 * n.1 - u.1 * n.0).atan2(u.0 * n.0 + u.1 * n.1);
        if turn.abs() < 0.05 { to(&mut out, b, long); continue }
        let t = (r * (turn.abs() * 0.5).tan()).min(l0.min(l1) * 0.46);
        let (p, q) = ((b.0 - u.0 * t, b.1 - u.1 * t), (b.0 + n.0 * t, b.1 + n.1 * t));
        to(&mut out, p, long);
        // (a bow between the two that touches both streets)
        let many = (r * turn.abs() / 4.0).ceil().max(2.0) as i32;
        let r = t / (turn.abs() * 0.5).tan();
        let side = turn.signum();
        let mid = (p.0 - u.1 * r * side, p.1 + u.0 * r * side);
        let from = (p.1 - mid.1).atan2(p.0 - mid.0);
        for i in 1..many { let e = from + turn * i as f32 / many as f32; out.push((mid.0 + e.cos() * r, mid.1 + e.sin() * r)); }
        out.push(q);
    }
    to(&mut out, w[w.len() - 1], long);
    out
}
pub fn mix(a: P, b: P, t: f32) -> P {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}
/// How far a place is from a straight line between two others, and how much of the way along it.
pub fn beside(p: P, a: P, b: P) -> (f32, f32) {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let l = (dx * dx + dz * dz).max(1e-4);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dz) / l).clamp(0.0, 1.0);
    ((p.0 - a.0 - dx * t).hypot(p.1 - a.1 - dz * t), t)
}
/// A line drawn through some places without a corner, a place every few metres.
pub fn smooth(p: &[P], step: f32) -> Vec<P> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let g = |i: i32| p[i.clamp(0, p.len() as i32 - 1) as usize];
    let mut v = vec![p[0]];
    for i in 0..p.len() as i32 - 1 {
        let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        let n = (apart(b, c) / step).ceil().max(1.0) as i32;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            v.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    v
}

/// Which of the four ways a house looks that stands at one place and has the other before it.
pub fn toward(a: P, b: P) -> usize {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    if dx.abs() > dz.abs() { if dx > 0.0 { 1 } else { 3 } } else if dz > 0.0 { 2 } else { 0 }
}
/// The nearest direction in which walls stand.
pub fn upright(a: f32) -> f32 {
    (a / std::f32::consts::FRAC_PI_2).round() * std::f32::consts::FRAC_PI_2
}

impl Draft<'_, '_> {
    // ------------------------------------------------------------ where the town ends

    pub fn angle(&self, p: P) -> f32 {
        (p.1 - self.m.1).atan2(p.0 - self.m.0)
    }
    /// How far out it goes in a direction.
    pub fn reach(&self, a: f32) -> f32 {
        let t = a.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * ROUND as f32;
        let (i, k) = (t as usize % ROUND, t.fract());
        self.edge[i] * (1.0 - k) + self.edge[(i + 1) % ROUND] * k
    }
    pub fn inside(&self, x: i32, z: i32) -> bool {
        let p = (x as f32 + 0.5, z as f32 + 0.5);
        let q = apart(p, self.m);
        q < self.rad * 0.5 || q <= self.reach(self.angle(p))
    }
    /// It goes out a little here and in a little there.
    pub fn ragged(&mut self, much: f32) {
        let s = self.p.s.seed as u32 ^ 0x3D6E;
        self.edge = (0..ROUND).map(|i| { let a = i as f32 / ROUND as f32 * std::f32::consts::TAU; self.rad * (0.95 + perlin2(s, a.cos() * 1.9, a.sin() * 1.9) * much * 1.6).min(1.0) }).collect();
    }
    /// It ends where somebody says it does.
    pub fn bound(&mut self, f: impl Fn(f32) -> f32) {
        self.edge = (0..ROUND).map(|i| f(i as f32 / ROUND as f32 * std::f32::consts::TAU).min(self.rad)).collect();
    }

    // ------------------------------------------------------------ what the land says

    pub fn cell(&self, p: P) -> Option<usize> {
        self.p.i(p.0.floor() as i32, p.1.floor() as i32)
    }
    pub fn is_wet(&self, p: P) -> bool {
        self.cell(p).is_none_or(|i| self.p.t.wet.at(i))
    }
    /// Height of the ground, in blocks.
    pub fn high(&self, p: P) -> f32 {
        self.cell(p).map_or(0.0, |i| self.p.t.h2.at(i) as f32 * 0.5)
    }
    /// The highest dry place between two distances from the middle, not too close to the water.
    pub fn height_of_land(&self, from: f32, to: f32) -> P {
        let mut best = (f32::MIN, self.m);
        for i in 0..48 {
            for k in 0..6 {
                let q = out(self.m, i as f32 / 48.0 * std::f32::consts::TAU, from + (to - from) * k as f32 / 5.0);
                if self.dry(q, 18.0) {
                    let v = self.high(q) - apart(q, self.m) * 0.012;
                    if v > best.0 { best = (v, q); }
                }
            }
        }
        best.1
    }
    /// Is it dry so far all round?
    pub fn dry(&self, p: P, r: f32) -> bool {
        !self.is_wet(p) && (0..12).all(|i| !self.is_wet(out(p, i as f32 * std::f32::consts::TAU / 12.0, r)))
    }
    /// How steep it is round a place: the difference between the highest and the lowest within so many metres, in blocks.
    pub fn steep(&self, p: P, r: f32) -> f32 {
        let v: Vec<f32> = (0..12).flat_map(|i| [0.5, 1.0].map(|k| self.high(out(p, i as f32 * std::f32::consts::TAU / 12.0, r * k)))).collect();
        v.iter().copied().fold(f32::MIN, f32::max) - v.iter().copied().fold(f32::MAX, f32::min)
    }
    /// The direction in which most of the water lies, and how much of the town's ground is under it. Nothing, if it is hardly any.
    pub fn water(&self) -> Option<(f32, f32)> {
        let (mut x, mut z, mut n, mut all) = (0.0, 0.0, 0.0, 0.0);
        for i in 0..64 {
            for k in 1..=10 {
                let a = i as f32 / 64.0 * std::f32::consts::TAU;
                let r = self.rad * k as f32 / 10.0;
                all += k as f32;
                if self.is_wet(out(self.m, a, r)) { x += a.cos() * k as f32; z += a.sin() * k as f32; n += k as f32; }
            }
        }
        (n > all * 0.03).then(|| (z.atan2(x), n / all))
    }
    /// From a place, straight on in a direction: the last dry step before the water, if there is any within so many metres.
    pub fn bank(&self, from: P, a: f32, far: f32) -> Option<P> {
        let mut k = 0.0;
        while k < far {
            let p = out(from, a, k);
            self.cell(p)?;
            if self.is_wet(p) { return (k > 2.0).then(|| out(from, a, k - 2.0)); }
            k += 1.0;
        }
        None
    }

    /// The line that whoever only passes through will take: between the two gates that lie farthest from one another. As an angle.
    pub fn axis(&self) -> f32 {
        let mut best: Option<(f32, f32)> = None;
        for (i, a) in self.gates.iter().enumerate() {
            for b in &self.gates[..i] {
                let v = -(self.angle(*a) - self.angle(*b)).cos();
                if best.is_none_or(|q| v > q.0) { best = Some((v, (b.1 - a.1).atan2(b.0 - a.0))); }
            }
        }
        match best { Some((v, a)) if v > -0.2 => a, _ => self.gates.first().map_or((self.p.s.seed % 4) as f32 * std::f32::consts::FRAC_PI_2, |g| self.angle(*g)) }
    }
    /// How far every cell is from the nearest of some sort, in metres (nearly), and as smooth as a line that somebody walks.
    pub fn distance(&self, of: impl Fn(usize) -> bool) -> Vec<f32> {
        let n = self.p.t.n as usize;
        let mut v: Vec<f32> = (0..n * n).map(|i| if of(i) { 0.0 } else { 4000.0 }).collect();
        const D: f32 = 1.4142;
        for i in 0..n * n {
            let (x, z) = (i % n, i / n);
            let mut b = v[i];
            if x > 0 { b = b.min(v[i - 1] + 1.0); }
            if z > 0 { b = b.min(v[i - n] + 1.0); if x > 0 { b = b.min(v[i - n - 1] + D); } if x + 1 < n { b = b.min(v[i - n + 1] + D); } }
            v[i] = b;
        }
        for i in (0..n * n).rev() {
            let (x, z) = (i % n, i / n);
            let mut b = v[i];
            if x + 1 < n { b = b.min(v[i + 1] + 1.0); }
            if z + 1 < n { b = b.min(v[i + n] + 1.0); if x > 0 { b = b.min(v[i + n - 1] + D); } if x + 1 < n { b = b.min(v[i + n + 1] + D); } }
            v[i] = b;
        }
        self.soften(v, 5)
    }
    /// The same land with its corners off: every value the mean of those so many steps round it.
    pub fn soften(&self, v: Vec<f32>, by: usize) -> Vec<f32> {
        let n = self.p.t.n as usize;
        let mut v = v;
        for along in [true, false, true, false] {
            let at = |a: usize, b: usize| if along { b * n + a } else { a * n + b };
            let mut out = vec![0.0; n * n];
            for b in 0..n {
                let (mut sum, mut k) = (0.0, 0.0);
                for a in 0..by.min(n) { sum += v[at(a, b)]; k += 1.0; }
                for a in 0..n {
                    if a + by < n { sum += v[at(a + by, b)]; k += 1.0; }
                    if a > by { sum -= v[at(a - by - 1, b)]; k -= 1.0; }
                    out[at(a, b)] = sum / k;
                }
            }
            v = out;
        }
        v
    }
    /// A line on which some field is everywhere the same, as somebody would walk it who starts at a place: both ways, until the town ends or
    /// it comes back to where it was.
    pub fn level(&self, field: &[f32], start: P, want: f32, out: f32) -> Vec<P> {
        let n = self.p.t.n;
        let f = |p: P| -> Option<f32> { let (x, z) = (p.0 - self.p.t.x0 as f32, p.1 - self.p.t.z0 as f32); if x < 2.0 || z < 2.0 || x > (n - 3) as f32 || z > (n - 3) as f32 { return None } Some(field[(z as i32 * n + x as i32) as usize]) };
        let slope = |p: P| -> Option<P> { let (a, b, c, d) = (f((p.0 + 2.0, p.1))?, f((p.0 - 2.0, p.1))?, f((p.0, p.1 + 2.0))?, f((p.0, p.1 - 2.0))?); let (x, z) = ((a - b) * 0.25, (c - d) * 0.25); let l = x.hypot(z); (l > 0.02).then_some((x, z)) };
        // (first down or up to the line itself)
        let settle = |mut p: P| -> Option<P> { for _ in 0..24 { let g = slope(p)?; let l2 = (g.0 * g.0 + g.1 * g.1).max(0.01); let e = ((want - f(p)?) / l2).clamp(-6.0 / l2.sqrt(), 6.0 / l2.sqrt()); if (want - f(p)?).abs() < 0.4 { return Some(p) } p = (p.0 + g.0 * e, p.1 + g.1 * e); } Some(p) };
        let Some(first) = settle(start) else { return vec![] };
        let mut line = vec![first];
        for way in [1.0f32, -1.0] {
            let mut p = first;
            let mut part = vec![];
            for k in 0..220 {
                let Some(g) = slope(p) else { break };
                let l = g.0.hypot(g.1);
                let Some(q) = settle((p.0 - g.1 / l * 6.0 * way, p.1 + g.0 / l * 6.0 * way)) else { break };
                if apart(q, self.m) > out * self.reach(self.angle(q)) || k > 8 && apart(q, first) < 5.0 { break }
                p = q;
                part.push(p);
            }
            if way > 0.0 { line.extend(part); line.reverse(); } else { line.extend(part); }
        }
        line
    }
    /// The best place for something so wide and so deep between two distances from the middle: dry and level, with nothing there yet, and whatever
    /// else somebody would like of it.
    pub fn room(&self, from: f32, to: f32, w: f32, d: f32, like: impl Fn(P) -> f32) -> Option<P> {
        let mut best: Option<(f32, P)> = None;
        for i in 0..48 {
            for k in 0..7 {
                let c = out(self.m, i as f32 / 48.0 * std::f32::consts::TAU + k as f32 * 0.07, from + (to - from) * k as f32 / 6.0);
                let (mut wet, mut all, mut lo, mut hi, mut taken) = (0, 0, f32::MAX, f32::MIN, false);
                let mut z = -d / 2.0;
                while z <= d / 2.0 && !taken {
                    let mut x = -w / 2.0;
                    while x <= w / 2.0 {
                        all += 1;
                        match self.cell((c.0 + x, c.1 + z)) {
                            Some(i) if !self.held[i] && !matches!(self.p.t.tile.at(i), LOT | PLAZA_T | WALL_T) => { wet += self.p.t.wet.at(i) as i32; let h = self.p.t.h2.at(i) as f32 * 0.5; lo = lo.min(h); hi = hi.max(h); if self.p.t.tile.at(i) == ROAD && self.rank[i] == 1 { taken = true; } }
                            _ => { taken = true; break }
                        }
                        x += 4.0;
                    }
                    z += 4.0;
                }
                if taken || wet * 30 > all { continue }
                let v = like(c) - (hi - lo) * 0.28 - wet as f32 * 0.4;
                if best.is_none_or(|b| v > b.0) { best = Some((v, c)); }
            }
        }
        best.map(|b| b.1)
    }

    /// Where there is land beside water, looking one way from the middle: the near bank, and the far one if there is one.
    pub fn banks(&self, a: f32) -> Vec<P> {
        let (mut v, mut k) = (vec![], 2.0);
        let mut was = self.is_wet(out(self.m, a, 1.0));
        while k < self.rad * 0.96 {
            let p = out(self.m, a, k);
            let now = self.is_wet(p);
            if now != was { v.push(out(self.m, a, if now { k - 7.0 } else { k + 7.0 })); }
            was = now;
            k += 1.0;
        }
        v.truncate(2);
        v
    }

    // ------------------------------------------------------------ streets

    /// From now on streets are called this, until somebody says otherwise. Of two with the same name both are the same street.
    pub fn call(&mut self, great: bool) {
        if self.p.t.ways.len() > 240 {
            self.name = 0;
            return;
        }
        let c = self.culture();
        let mut n = names::street(c, great, &mut self.r);
        for _ in 0..14 {
            if !self.p.t.ways.iter().any(|w| *w == n) { break }
            n = names::street(c, great, &mut self.r);
        }
        self.p.t.ways.push(n);
        self.name = self.p.t.ways.len().min(255) as u8;
    }
    pub fn nameless(&mut self) {
        self.name = 0;
    }
    /// A street straight from one place to another, as far as the ground lets it: over water only where it is worth a bridge. Says how many
    /// metres of it there are now.
    pub fn lay(&mut self, a: P, b: P, w: Way) -> f32 {
        let len = apart(a, b);
        if len < 2.0 {
            return 0.0;
        }
        let n = len.ceil() as i32;
        let at = |k: i32| mix(a, b, k as f32 / n as f32);
        // what of it can be built: dry, or a bridge with both ends on land
        let wet: Vec<bool> = (0..=n).map(|k| self.is_wet(at(k))).collect();
        let mut ok = wet.iter().map(|w| !w).collect::<Vec<_>>();
        let mut k = 0;
        while k <= n as usize {
            if wet[k] {
                let from = k;
                while k <= n as usize && wet[k] { k += 1; }
                if from > 0 && k <= n as usize && (k - from) as f32 <= w.bridge { ok[from..k].iter_mut().for_each(|o| *o = true); }
            } else {
                k += 1;
            }
        }
        let (mut k, mut laid) = (0, 0.0);
        while k <= n as usize {
            if !ok[k] { k += 1; continue }
            let from = k;
            while k <= n as usize && ok[k] { k += 1; }
            if k - from < 3 && n > 4 { continue }
            let (p, q) = (at(from as i32), at(k as i32 - 1));
            let s = Street { a: [p.0, p.1], b: [q.0, q.1], half: w.half, walk: w.walk, name: self.name, rank: w.rank, sort: w.sort };
            self.pave(&s);
            self.p.lanes.push(s);
            laid += apart(p, q);
        }
        laid
    }
    /// Put a street on the ground.
    pub fn pave(&mut self, s: &Street) {
        let (a, b) = ((s.a[0], s.a[1]), (s.b[0], s.b[1]));
        let r = s.half + s.walk;
        for z in (a.1.min(b.1) - r - 1.0) as i32..=(a.1.max(b.1) + r + 1.0) as i32 {
            for x in (a.0.min(b.0) - r - 1.0) as i32..=(a.0.max(b.0) + r + 1.0) as i32 {
                let Some(i) = self.p.i(x, z) else { continue };
                let t = self.p.t.tile.at(i);
                if matches!(t, LOT | PLAZA_T | WALL_T | TOWER_T) || self.held[i] {
                    continue;
                }
                let (d, _) = beside((x as f32 + 0.5, z as f32 + 0.5), a, b);
                if d <= s.half {
                    self.p.t.tile.set(i, ROAD);
                } else if d <= r && matches!(t, WILD | WALK | CANAL) {
                    self.p.t.tile.set(i, WALK);
                } else {
                    continue;
                }
                self.rank[i] = if self.rank[i] == 0 { s.rank.max(1) } else { self.rank[i].min(s.rank.max(1)) };
            }
        }
    }
    /// A street along a line of places.
    pub fn run(&mut self, p: &[P], w: Way) -> f32 {
        p.windows(2).map(|q| self.lay(q[0], q[1], w)).sum()
    }
    /// Straight through a place in a direction and the one against it, as far as the town goes.
    pub fn across(&mut self, p: P, a: f32, w: Way) -> f32 {
        let far = |d: &Self, a: f32| { let mut t = 0.0; loop { let q = out(p, a, t + 4.0); if t > d.rad * 2.1 || !d.inside(q.0 as i32, q.1 as i32) { return t } t += 4.0; } };
        let (e, f) = (far(self, a), far(self, a + std::f32::consts::PI));
        self.lay(out(p, a, -f), out(p, a, e), w)
    }
    /// The same without corners.
    pub fn bend(&mut self, p: &[P], w: Way) -> f32 {
        let v = smooth(p, 9.0);
        self.run(&v, w)
    }
    /// From one place to another as a path goes that became a street: a little to the left, a little to the right.
    pub fn stray(&mut self, a: P, b: P, much: f32, w: Way) -> f32 {
        let len = apart(a, b);
        let n = (len / 16.0).round().max(1.0) as i32;
        let (ux, uz) = ((b.0 - a.0) / len.max(0.1), (b.1 - a.1) / len.max(0.1));
        let s = self.p.s.seed as u32 ^ 0x57A7;
        let v: Vec<P> = (0..=n).map(|k| {
            let t = k as f32 / n as f32;
            let p = mix(a, b, t);
            let q = perlin2(s, p.0 * 0.021, p.1 * 0.021) * much * 2.2 * (t * (1.0 - t) * 4.0).min(1.0);
            (p.0 - uz * q, p.1 + ux * q)
        }).collect();
        self.bend(&v, w)
    }
    /// Round a place, as far from it in each direction as somebody says.
    pub fn ring(&mut self, c: P, r: impl Fn(f32) -> f32, w: Way) -> f32 {
        let most = (0..16).map(|i| r(i as f32 / 16.0 * std::f32::consts::TAU)).fold(0.0, f32::max);
        let n = ((most * std::f32::consts::TAU / 10.0) as i32).clamp(12, 200);
        let v: Vec<P> = (0..=n).map(|i| { let a = i as f32 / n as f32 * std::f32::consts::TAU; out(c, a, r(a)) }).collect();
        self.run(&v, w)
    }
    /// A pier: on posts, straight out over the water from the bank, so long. It lies just over the water.
    pub fn pier(&mut self, from: P, a: f32, len: f32, half: f32) -> Option<P> {
        let (mut k, mut wet, mut deck) = (0.0, 0.0, None);
        let mut end = from;
        while k < 16.0 && !self.is_wet(out(from, a, k)) { k += 1.0; }
        let start = k;
        while k < start + len {
            let p = out(from, a, k);
            self.cell(p)?;
            // (it stops short of the other side, and of whatever is there already)
            if !self.is_wet(p) || !self.is_wet(out(from, a, k + 5.0)) { break }
            if deck.is_none() { deck = Some((self.p.map.ground(p.0, p.1).1.ceil() as i16 + 1) * 2); }
            wet += 1.0;
            end = p;
            k += 1.0;
        }
        let y = deck.filter(|_| wet >= 8.0)?;
        let s = Street { a: [from.0, from.1], b: [end.0, end.1], half, walk: 0.0, name: self.name, rank: 3, sort: sort::BOARDS };
        for z in (from.1.min(end.1) - half - 1.0) as i32..=(from.1.max(end.1) + half + 1.0) as i32 {
            for x in (from.0.min(end.0) - half - 1.0) as i32..=(from.0.max(end.0) + half + 1.0) as i32 {
                let Some(i) = self.p.i(x, z) else { continue };
                if beside((x as f32 + 0.5, z as f32 + 0.5), from, end).0 > half || !matches!(self.p.t.tile.at(i), WILD | WALK) { continue }
                self.p.t.tile.set(i, ROAD);
                self.rank[i] = 3;
                if self.p.t.wet.at(i) { self.p.t.h2.set(i, y); }
            }
        }
        self.p.lanes.push(s);
        Some(end)
    }
    /// The cross-piece at the end of a pier, as high as the pier is.
    pub fn head(&mut self, a: P, b: P, half: f32) {
        let Some(y) = self.cell(mix(a, b, 0.5)).map(|i| self.p.t.h2.at(i)) else { return };
        for k in 0..=(apart(a, b) as i32) {
            for i in self.over(mix(a, b, k as f32 / apart(a, b)), half, |x, z| x.abs().max(z.abs()) <= half) {
                if self.p.t.wet.at(i) && self.p.t.tile.at(i) == WILD { self.p.t.tile.set(i, ROAD); self.p.t.h2.set(i, y); self.rank[i] = 3; }
            }
        }
        self.p.lanes.push(Street { a: [a.0, a.1], b: [b.0, b.1], half, walk: 0.0, name: self.name, rank: 3, sort: sort::BOARDS });
    }
    /// The nearest bit of street to a place, no worse than such a rank, and how far off.
    pub fn nearest(&self, p: P, rank: u8) -> Option<(P, f32)> {
        self.p.lanes.iter().filter(|s| s.rank <= rank).map(|s| { let (a, b) = ((s.a[0], s.a[1]), (s.b[0], s.b[1])); let (d, t) = beside(p, a, b); (mix(a, b, t), d) }).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    // ------------------------------------------------------------ ground

    /// Every cell of a shape within so many metres of a place.
    pub fn over(&self, c: P, r: f32, f: impl Fn(f32, f32) -> bool) -> Vec<usize> {
        let mut v = vec![];
        for z in (c.1 - r).floor() as i32..=(c.1 + r).ceil() as i32 {
            for x in (c.0 - r).floor() as i32..=(c.0 + r).ceil() as i32 {
                if let Some(i) = self.p.i(x, z) {
                    if f(x as f32 + 0.5 - c.0, z as f32 + 0.5 - c.1) { v.push(i); }
                }
            }
        }
        v
    }
    /// An open place in the town, paved. Nothing is built on it that is not put there on purpose.
    pub fn square(&mut self, c: P, r: f32, f: impl Fn(f32, f32) -> bool) {
        for i in self.over(c, r, f) {
            if !self.p.t.wet.at(i) && !matches!(self.p.t.tile.at(i), LOT | WALL_T) {
                self.p.t.tile.set(i, PLAZA_T);
                self.rank[i] = 1;
                self.held[i] = false;
            }
        }
        self.p.squares.push((c.0 as i32, c.1 as i32, r as i32));
    }
    /// Ground of some sort that is kept as it is: a garden, a close, water. Not where there is a street or a house already.
    pub fn keep(&mut self, v: &[usize], tile: u8) {
        for &i in v {
            if matches!(self.p.t.tile.at(i), WILD) && !self.p.t.wet.at(i) {
                self.p.t.tile.set(i, tile);
                self.held[i] = true;
            }
        }
    }
    /// Change what sort of ground it is, where it has been kept.
    pub fn sow(&mut self, v: &[usize], tile: u8) {
        for &i in v {
            if self.held[i] && !self.p.t.wet.at(i) && !matches!(self.p.t.tile.at(i), LOT | ROAD) { self.p.t.tile.set(i, tile); }
        }
    }
    /// A path through a garden: along a line, so wide each way.
    pub fn path(&mut self, p: &[P], half: f32) {
        for q in p.windows(2) {
            let r = half + 1.0;
            for z in (q[0].1.min(q[1].1) - r) as i32..=(q[0].1.max(q[1].1) + r) as i32 {
                for x in (q[0].0.min(q[1].0) - r) as i32..=(q[0].0.max(q[1].0) + r) as i32 {
                    let Some(i) = self.p.i(x, z) else { continue };
                    if self.held[i] && !dug(self.p.t.tile.at(i)) && !matches!(self.p.t.tile.at(i), LOT) && beside((x as f32 + 0.5, z as f32 + 0.5), q[0], q[1]).0 <= half { self.p.t.tile.set(i, PATH_T); }
                }
            }
        }
    }
    /// Water brought in between walls, along a line: so wide each way, with a walk on both sides if somebody is to go there. It lies as low as
    /// the lowest of its banks, a stretch at a time.
    pub fn canal(&mut self, p: &[P], half: f32, walk: f32, sort: u8) {
        let low: Vec<f32> = p.iter().map(|q| self.high(*q)).collect();
        let n = p.len();
        for k in 0..n.saturating_sub(1) {
            let (a, b) = (p[k], p[k + 1]);
            // (level with its neighbours for some way in both directions, and lower only in whole steps)
            let y = (k.saturating_sub(4)..(k + 6).min(n)).map(|i| low[i]).fold(f32::MAX, f32::min);
            let y = ((y - 2.0) / 3.0).floor() * 3.0;
            let r = half + walk + 1.0;
            for z in (a.1.min(b.1) - r) as i32..=(a.1.max(b.1) + r) as i32 {
                for x in (a.0.min(b.0) - r) as i32..=(a.0.max(b.0) + r) as i32 {
                    let Some(i) = self.p.i(x, z) else { continue };
                    let (d, _) = beside((x as f32 + 0.5, z as f32 + 0.5), a, b);
                    if self.p.t.wet.at(i) || matches!(self.p.t.tile.at(i), LOT | PLAZA_T) { continue }
                    if d <= half && !matches!(self.p.t.tile.at(i), ROAD) {
                        self.p.t.tile.set(i, CANAL);
                        self.rank[i] = 0;
                    } else if d <= half + walk && matches!(self.p.t.tile.at(i), WILD) {
                        self.p.t.tile.set(i, WALK);
                        self.rank[i] = 3;
                    }
                }
            }
            self.p.t.runs.push(Run { a: [a.0, a.1], b: [b.0, b.1], half, y: [y, y], sort });
        }
    }
    /// Something on legs along a line, so high over the ground at each place of it.
    pub fn viaduct(&mut self, p: &[P], half: f32, over: f32, sort: u8) {
        // (where it goes as walls do it goes along the middle of a row of stones, and a train five of them wide fits on it)
        let grid = sort == run::IRON && p.windows(2).all(|q| (q[0].0 - q[1].0).abs() < 0.6 || (q[0].1 - q[1].1).abs() < 0.6);
        let p: Vec<P> = if grid { p.iter().map(|q| (q.0.floor() + 0.5, q.1.floor() + 0.5)).collect() } else { p.to_vec() };
        let p = &p[..];
        // it goes up and down less than the ground does
        let y: Vec<f32> = p.iter().map(|q| self.high(*q).max(crate::world::map::SEA)).collect();
        let n = p.len();
        // (and water goes only one way; and what runs on rails likes them level, as long as nobody has to climb a tower to get on)
        let (low, top) = y.iter().copied().fold((f32::MAX, f32::MIN), |q, h| (q.0.min(h), q.1.max(h)));
        let most = if matches!(sort, run::IRON | run::BEAM) && top - low < 7.0 { (top + over - 1.0).round() } else { top + over };
        let level: Vec<f32> = (0..n).map(|k| { if sort == run::AQUEDUCT || matches!(sort, run::IRON | run::BEAM) && top - low < 7.0 { return most } let v = &y[k.saturating_sub(5)..(k + 6).min(n)]; v.iter().copied().fold(f32::MIN, f32::max) * 0.6 + v.iter().sum::<f32>() / v.len() as f32 * 0.4 + over }).collect();
        for k in 0..n.saturating_sub(1) {
            self.p.t.runs.push(Run { a: [p[k].0, p[k].1], b: [p[k + 1].0, p[k + 1].1], half, y: [level[k], level[k + 1]], sort });
        }
    }

    /// Streets that go over water on something worth looking at. The way over it rises to the middle, so that a boat gets through below.
    pub fn bridges(&mut self) {
        let c = self.culture();
        for s in self.p.lanes.clone() {
            if s.sort == sort::BOARDS || s.rank > 3 { continue }
            let (a, b) = ((s.a[0], s.a[1]), (s.b[0], s.b[1]));
            let n = apart(a, b).ceil() as i32;
            if n < 8 { continue }
            let at = |k: i32| mix(a, b, k as f32 / n as f32);
            let wet = |d: &Self, k: i32| d.cell(at(k)).is_some_and(|i| d.p.t.wet.at(i) && !dug(d.p.t.tile.at(i)) && d.p.t.tile.at(i) == ROAD);
            let mut k = 1;
            while k < n {
                if !wet(self, k) { k += 1; continue }
                let from = k;
                while k < n && wet(self, k) { k += 1; }
                if k >= n || k - from < 6 { continue }
                let (p, q) = (at((from - 2).max(0)), at((k + 1).min(n)));
                let len = apart(p, q);
                let (y0, y1) = (self.high(p), self.high(q));
                // (iron lies flat; stone and wood have to lean on something)
                let rise = match c { DEEP => 0.5, METRO | KURO => (len * 0.045).min(4.0), _ => (len * 0.085).min(if s.rank <= 2 { 5.0 } else { 3.0 }) };
                let wide = s.half + s.walk;
                let r = wide + 1.0;
                for z in (p.1.min(q.1) - r) as i32..=(p.1.max(q.1) + r) as i32 {
                    for x in (p.0.min(q.0) - r) as i32..=(p.0.max(q.0) + r) as i32 {
                        let Some(i) = self.p.i(x, z) else { continue };
                        let (d, t) = beside((x as f32 + 0.5, z as f32 + 0.5), p, q);
                        if d > wide || !self.p.t.wet.at(i) || !matches!(self.p.t.tile.at(i), ROAD | WALK) { continue }
                        let h = y0 + (y1 - y0) * t + rise * (1.0 - (2.0 * t - 1.0).powi(2));
                        self.p.t.h2.set(i, (h * 2.0).round() as i16);
                    }
                }
                self.p.t.runs.push(Run { a: [p.0, p.1], b: [q.0, q.1], half: wide, y: [y0, y1], sort: run::SPAN });
            }
        }
    }

    // ------------------------------------------------------------ walls

    /// A wall all the way round, two blocks and a half thick, where the town ends; towers on it every so often, and a gate wherever a street of the
    /// first rank goes through. What is outside it stays outside.
    pub fn wall(&mut self, c: P, r: impl Fn(f32) -> f32, towers: f32) {
        let n = self.p.t.n;
        let (x0, z0) = (self.p.t.x0, self.p.t.z0);
        let most = (0..32).map(|i| r(i as f32 / 32.0 * std::f32::consts::TAU)).fold(0.0, f32::max);
        for b in 0..n {
            for a in 0..n {
                let p = ((x0 + a) as f32 + 0.5, (z0 + b) as f32 + 0.5);
                let q = apart(p, c);
                if q > most + 6.0 { continue }
                let i = (b * n + a) as usize;
                let t = (p.1 - c.1).atan2(p.0 - c.0);
                let w = r(t);
                // (as thick where it goes in and out as where it goes round)
                let lean = ((r(t + 0.012) - r(t - 0.012)) / 0.024 / w.max(1.0)).clamp(-3.0, 3.0);
                if (q - w).abs() <= 1.5 * (1.0 + lean * lean).sqrt() && !self.p.t.wet.at(i) && matches!(self.p.t.tile.at(i), WILD | WALK) { self.p.t.tile.set(i, WALL_T); self.rank[i] = 0; self.held[i] = true; }
            }
        }
        // towers: where the wall is, and not where the street goes through it
        let round = most * std::f32::consts::TAU;
        let k = (round / towers).round().max(4.0) as i32;
        for i in 0..k {
            let a = (i as f32 + 0.5) / k as f32 * std::f32::consts::TAU;
            let p = out(c, a, r(a));
            let v = self.over(p, 4.0, |x, z| x.hypot(z) <= 3.7);
            if v.iter().filter(|i| self.p.t.tile.at(**i) == WALL_T).count() > 12 && v.iter().all(|i| matches!(self.p.t.tile.at(*i), WALL_T | WILD) && !self.p.t.wet.at(*i)) {
                for i in v { self.p.t.tile.set(i, TOWER_T); self.held[i] = true; }
                // (its floor is as high as the ground before its door)
                let p = (p.0.floor() + 0.5, p.1.floor() + 0.5);
                let to = if (c.0 - p.0).abs() > (c.1 - p.1).abs() { (p.0 + (c.0 - p.0).signum() * 5.0, p.1) } else { (p.0, p.1 + (c.1 - p.1).signum() * 5.0) };
                let y = self.high(to).floor();
                self.p.t.runs.push(Run { a: [p.0, p.1], b: [to.0, to.1], half: 3.7, y: [y, y], sort: run::TOWER });
            }
        }
        // and where a street goes through it, the wall goes on over the street
        let n = (round * 1.3) as i32;
        let at = |i: i32| { let a = i as f32 / n as f32 * std::f32::consts::TAU; out(c, a, r(a)) };
        let street = |d: &Self, p: P| d.cell(p).is_some_and(|i| matches!(d.p.t.tile.at(i), ROAD | WALK) && !d.p.t.wet.at(i));
        let wall = |d: &Self, p: P| d.over(p, 2.0, |x, z| x.hypot(z) <= 2.0).into_iter().any(|i| matches!(d.p.t.tile.at(i), WALL_T | TOWER_T));
        let mut i = 0;
        while i < n {
            if !street(self, at(i)) { i += 1; continue }
            let from = i;
            while i < n && street(self, at(i)) { i += 1; }
            let (a, b) = (at(from - 1), at(i));
            let len = apart(a, b);
            if (2.5..20.0).contains(&len) && wall(self, a) && wall(self, b) {
                let (p, q) = (self.high(a).floor(), self.high(b).floor());
                self.p.t.runs.push(Run { a: [a.0, a.1], b: [b.0, b.1], half: 1.5, y: [p, q], sort: run::PORTAL });
            }
        }
    }
    /// A gatehouse astride a street that goes out of the town there, `f` being the way out. The street is there already, and goes on through it.
    pub fn gate_at(&mut self, at: P, f: usize) -> bool {
        let o = self.order_of(GATEHOUSE, 2.0, at);
        let (w, d) = plan::footprint(&o);
        let (sw, sd) = if f % 2 == 0 { (w, d) } else { (d, w) };
        let s = Stand { x: at.0 as i32 - sw / 2, y: self.high(at).floor() as i32, z: at.1 as i32 - sd / 2, rot: f as u8, w, d };
        for z in s.z..s.z + sd { for x in s.x..s.x + sw { if self.p.i(x, z).is_none_or(|i| self.p.t.wet.at(i) || matches!(self.p.t.tile.at(i), LOT | PLAZA_T)) { return false } } }
        self.take(&o, s, true);
        true
    }

    // ------------------------------------------------------------ houses that have a certain place

    /// An order for a house of some kind as it would be built at a place: by whoever lives there, as well off as they are, in the manner of the
    /// street.
    pub fn order_of(&mut self, arch: u16, tier: f32, p: P) -> Order {
        let w = self.p.t.ward_at(p.0 as i32, p.1 as i32).cloned();
        let a = &ARCHES[arch as usize];
        let culture = w.as_ref().map_or(self.culture(), |w| if builds(w.culture, arch) { w.culture } else { self.culture() });
        let tier = (tier.round().clamp(0.0, 4.0) as u8).clamp(a.tier.0, a.tier.1);
        let gene = w.as_ref().map_or(self.town, |w| if w.culture == culture && w.gene != 0 { Gene(w.gene) } else { self.town });
        let form = tuned(gene.child(culture, 0.22, &mut self.r), &self.set).0;
        let low = w.as_ref().map_or(self.p.s.wealth, |w| w.tier);
        let wear = if low < 1.5 && !matches!(a.cat, Cat::Farm | Cat::Mega) { ((1.5 - low) * 17.0 + self.r.range(-6.0, 9.0)).clamp(0.0, 34.0) as u8 } else { 0 };
        Order { arch, culture, tier, seed: self.r.next_u64(), attached: [false; 4], w: 0, d: 0, look: w.map_or(0, |w| w.look), wear, fit: None, form, face: 0, high: 0 }
    }
    /// Mark a house on the ground.
    pub fn take(&mut self, o: &Order, s: Stand, loose: bool) {
        let (sw, sd) = s.span();
        let n = self.p.t.lots.len() as u16 + 1;
        for z in s.z..s.z + sd {
            for x in s.x..s.x + sw {
                if let Some(i) = self.p.i(x, z) { self.owner[i] = n; self.held[i] = true; }
            }
        }
        self.p.claim(o, s);
        self.loose.push(loose);
    }
    /// Set ground aside for one of these, the first that these people build and that the town has not got yet: the middle of its front at `at`, looking
    /// `f`. `clear` is how much room is left round it, and a street goes round that if `road` is the rank of one. Says what it was.
    pub fn seat(&mut self, list: &[u16], at: P, f: usize, clear: i32, road: u8) -> Option<u16> {
        let c = self.culture();
        let arch = list.iter().copied().find(|a| builds(c, *a) && crate::civ::own::sober(*a) && !self.p.t.lots.iter().any(|l| l.order.arch == *a))?;
        self.seat_one(arch, at, f, clear, road).then_some(arch)
    }
    /// What they are known for. The first of it in a capital stands at the head of the square if there is ground for it, on whichever side is best;
    /// whatever else there is has a place of its own further out, or stands in the water if that is where it belongs. `c` and `half`: where the
    /// square is, and how far it goes to each side (left and right, up and down).
    pub fn great(&mut self, c: P, half: P) {
        let v = crate::civ::site::great_works_of(self.p.s, self.p.map.seed, 1);
        let n = if self.set.marvels < 0.25 { 0 } else if self.set.marvels > 1.6 && self.capital() { 3 } else { v.len() };
        for (k, a) in v.into_iter().take(n).enumerate() {
            let site = ARCHES[a as usize].own.map(|o| o.site);
            if site == Some(Site::Quay) { if self.p.by_water(a, true, false) { self.sync(); } continue }
            let done = k == 0 && self.capital() && self.head_of(a, c, half);
            if !done { self.estate(a, if self.big() { 0.34 } else { 0.5 }, 0.74); }
        }
    }
    /// At the head of a square: behind it on one of its four sides, looking at it, with a street up to the door.
    pub fn head_of(&mut self, a: u16, c: P, half: P) -> bool {
        let o = self.order_of(a, 4.0, c);
        let (w, d) = plan::footprint(&o);
        let mut v: Vec<(f32, usize, P)> = vec![];
        for f in 0..4usize {
            let (fx, fz) = crate::world::block::DIR[f];
            for off in [9.0f32, 16.0, 26.0] {
                let far = if f % 2 == 0 { half.1 } else { half.0 } + off;
                let at = (c.0 - fx as f32 * far, c.1 - fz as f32 * far);
                let mid = (at.0 - fx as f32 * d as f32 * 0.5, at.1 - fz as f32 * d as f32 * 0.5);
                let wet = self.over(mid, (w.max(d) / 2) as f32, |_, _| true).into_iter().step_by(13).filter(|i| self.p.t.wet.at(*i)).count();
                v.push((-self.steep(mid, d as f32 * 0.5) * 0.6 - wet as f32 * 1.5 - off * 0.05, f, at));
            }
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (q, f, at) in v {
            if q < -22.0 { break }
            if self.seat_one(a, at, f, 3, 2) {
                let (fx, fz) = crate::world::block::DIR[f];
                let w = self.way(1);
                self.lay((at.0 + fx as f32 * 2.0, at.1 + fz as f32 * 2.0), (c.0 - fx as f32 * half.0.min(half.1) * 0.5, c.1 - fz as f32 * half.0.min(half.1) * 0.5), w);
                return true;
            }
        }
        false
    }
    /// On ground of its own, between so far out and so far, looking at the middle of town, with a street all round it.
    pub fn estate(&mut self, a: u16, from: f32, to: f32) -> bool {
        let o = self.order_of(a, 4.0, self.m);
        let (w, d) = plan::footprint(&o);
        let side = (w.max(d) + 16) as f32;
        let high = ARCHES[a as usize].own.is_some_and(|o| o.site == Site::Height);
        let Some(c) = self.room(self.rad * from, self.rad * to, side, side, |p| if high { self.high(p) * 0.4 } else { -apart(p, self.m) * 0.02 }) else { return false };
        let f = toward(c, self.m);
        let (fx, fz) = crate::world::block::DIR[f];
        self.seat_one(a, (c.0 + fx as f32 * d as f32 * 0.5, c.1 + fz as f32 * d as f32 * 0.5), f, 3, 3)
    }
    /// What the old planner has put up by itself is here now, too.
    pub fn sync(&mut self) {
        for k in self.loose.len()..self.p.t.lots.len() {
            let s = self.p.t.lots[k].stand;
            let (sw, sd) = s.span();
            for z in s.z..s.z + sd { for x in s.x..s.x + sw { if let Some(i) = self.p.i(x, z) { self.owner[i] = k as u16 + 1; self.held[i] = true; } } }
            self.loose.push(true);
        }
    }
    pub fn seat_one(&mut self, arch: u16, at: P, f: usize, clear: i32, road: u8) -> bool {
        let tier = self.p.t.tier_of(at.0 as i32, at.1 as i32) + 0.7;
        let o = self.order_of(arch, tier, at);
        let (w, d) = plan::footprint(&o);
        let (sw, sd) = if f % 2 == 0 { (w, d) } else { (d, w) };
        let (fx, fz) = crate::world::block::DIR[f];
        // its front is at the place, and the rest of it behind that
        let mid = (at.0 as i32 - fx * (if f % 2 == 1 { sw } else { 0 }) / 2, at.1 as i32 - fz * (if f % 2 == 0 { sd } else { 0 }) / 2);
        let (x, z) = (mid.0 - sw / 2, mid.1 - sd / 2);
        let pad = clear + if road > 0 { self.way(road).wide().ceil() as i32 + 1 } else { 0 };
        let mut wet = 0;
        let (mut lo, mut hi) = (i16::MAX, i16::MIN);
        for b in -pad..sd + pad {
            for a in -pad..sw + pad {
                let Some(i) = self.p.i(x + a, z + b) else { return false };
                let within = a >= 0 && b >= 0 && a < sw && b < sd;
                if self.p.t.tile.at(i) == LOT || within && matches!(self.p.t.tile.at(i), PLAZA_T | ROAD | CANAL | WALL_T | TOWER_T) { return false }
                wet += self.p.t.wet.at(i) as i32;
                if within { lo = lo.min(self.p.t.h2.at(i)); hi = hi.max(self.p.t.h2.at(i)); }
            }
        }
        if wet > (sw * sd) / 30 || hi - lo > 40 {
            return false;
        }
        for b in 0..sd { for a in 0..sw { if let Some(i) = self.p.i(x + a, z + b) { self.p.t.wet.set(i, false); } } }
        let door = (at.0 + fx as f32 * 2.0, at.1 + fz as f32 * 2.0);
        let y = if self.cell(door).is_some_and(|i| self.rank[i] > 0) { self.high(door).floor() as i32 } else { (lo as i32 + hi as i32).div_euclid(4) };
        self.take(&o, Stand { x, y, z, rot: f as u8, w, d }, true);
        if clear > 0 {
            let v = self.over(((x + sw / 2) as f32, (z + sd / 2) as f32), (sw.max(sd) / 2 + clear + 1) as f32, |a, b| a.abs() <= (sw / 2 + clear) as f32 && b.abs() <= (sd / 2 + clear) as f32);
            self.keep(&v, YARD);
        }
        if road > 0 {
            let w = self.way(road);
            let q = (clear as f32) + w.wide();
            let (x0, z0, x1, z1) = (x as f32 - q, z as f32 - q, (x + sw) as f32 + q, (z + sd) as f32 + q);
            self.run(&[(x0, z0), (x1, z0), (x1, z1), (x0, z1), (x0, z0)], w);
        }
        true
    }
}
