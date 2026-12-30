//! Finds a course for a way through a building that is already full: a belt that must not climb too steeply, a chute that never goes up, a chain of cups that goes wherever it likes.
//! It knows nothing of the building but how dear every place in it is ([`Field`]), and each way that has been laid is in the way of the next.
//!
//! The house uses it when its ways are laid anew (`civ/own/mill/course.rs` in the core); nobody else needs it while the game runs.

use crate::flow::Kind;
use glam::{IVec3, Vec3};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// How fine it looks.
pub const CELL: f32 = 0.5;

/// How much room what goes along a way needs: to either side of its middle, over it and under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Girth {
    pub side: f32,
    pub up: f32,
    pub down: f32,
}
pub fn girth(k: Kind) -> Girth {
    match k {
        Kind::Rail | Kind::Drop => Girth { side: 0.8, up: 0.3, down: 2.9 },
        Kind::Pipe => Girth { side: 0.2, up: 0.2, down: 0.2 },
        Kind::Belt => Girth { side: 0.55, up: 0.85, down: 0.35 },
        Kind::Cups => Girth { side: 0.35, up: 0.75, down: 0.25 },
        Kind::Chute => Girth { side: 0.5, up: 0.6, down: 0.4 },
        Kind::Lift => Girth { side: 0.45, up: 0.9, down: 0.3 },
        Kind::Wire => Girth { side: 0.3, up: 0.15, down: 0.5 },
        Kind::Line => Girth { side: 0.35, up: 0.2, down: 0.9 },
        // (somebody stands on it, and holds their elbows in)
        Kind::Plate => Girth { side: 0.46, up: 1.9, down: 0.10 },
    }
}

/// The building, as a way sees it.
#[derive(Clone)]
pub struct Field {
    lo: Vec3,
    n: IVec3,
    /// what nothing goes through
    hard: Vec<bool>,
    /// and of that, what does not give way even right before the mouth of a machine: rock, the wall of a stair
    rock: Vec<bool>,
    /// walls and floors: through them, if it has to be, and then a hole is cut
    wall: Vec<bool>,
    /// how dear a metre is there, in tenths; 10 is what it costs anywhere
    dear: Vec<u8>,
    /// the same for whatever is so thick: made when the first of its sort is laid
    /// (and rock by itself: that is there before a mouth as well)
    seen: Vec<(Girth, Vec<bool>, Vec<bool>, Vec<bool>)>,
}
/// How it goes on from a place: so many cells along, so many up, and how dear a metre of that is.
struct Pace { run: i32, rise: i32, dear: f32 }

fn paces(k: Kind) -> Vec<Pace> {
    let p = |run, rise, dear| Pace { run, rise, dear };
    match k {
        // (where it is steep it has fingers, that hold what lies on it)
        Kind::Belt => vec![p(1, 0, 1.0), p(2, 1, 1.25), p(2, -1, 1.15), p(1, 1, 2.6), p(1, -1, 2.4), p(1, 2, 4.0), p(1, -2, 3.6), p(0, 1, 4.6), p(0, -1, 4.2)],
        Kind::Chute => vec![p(1, 0, 12.0), p(4, -1, 5.0), p(3, -1, 2.6), p(2, -1, 1.3), p(1, -1, 1.0), p(1, -2, 1.05), p(0, -1, 1.2)],
        Kind::Line => vec![p(1, 0, 1.0), p(1, 1, 1.2), p(1, -1, 1.2), p(0, 1, 1.0), p(0, -1, 1.0)],
        Kind::Lift => vec![p(1, 0, 1.4), p(1, 1, 2.0), p(1, -1, 2.0), p(0, 1, 1.0), p(0, -1, 1.0)],
        _ => vec![p(1, 0, 1.0), p(2, 1, 1.05), p(2, -1, 1.05), p(1, 1, 1.1), p(1, -1, 1.1), p(0, 1, 1.2), p(0, -1, 1.2)],
    }
}
const SIDES: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
/// Upright: it has no side it goes toward.
const UP: usize = 4;

impl Field {
    pub fn new(lo: Vec3, hi: Vec3) -> Field {
        let n = ((hi - lo) / CELL).ceil().as_ivec3();
        let m = (n.x * n.y * n.z) as usize;
        Field { lo, n, hard: vec![false; m], rock: vec![false; m], wall: vec![false; m], dear: vec![10; m], seen: vec![] }
    }
    fn ix(&self, c: IVec3) -> Option<usize> {
        (c.cmpge(IVec3::ZERO).all() && c.cmplt(self.n).all()).then(|| ((c.y * self.n.z + c.z) * self.n.x + c.x) as usize)
    }
    fn cell(&self, p: Vec3) -> IVec3 {
        ((p - self.lo) / CELL).floor().as_ivec3()
    }
    /// Every cell whose middle is in a box.
    fn each(&self, lo: Vec3, hi: Vec3) -> impl Iterator<Item = usize> {
        let (n, a) = (self.n, ((lo - self.lo) / CELL - 0.5).ceil().as_ivec3().max(IVec3::ZERO));
        let b = ((hi - self.lo) / CELL - 0.5).floor().as_ivec3().min(self.n - 1);
        (a.y..=b.y).flat_map(move |y| (a.z..=b.z).flat_map(move |z| (a.x..=b.x).map(move |x| ((y * n.z + z) * n.x + x) as usize)))
    }
    /// Nothing goes through here.
    pub fn bar(&mut self, lo: Vec3, hi: Vec3) {
        for i in self.each(lo, hi) { self.hard[i] = true; }
        let mut seen = std::mem::take(&mut self.seen);
        for (g, hard, ..) in &mut seen {
            for i in self.each(lo - Vec3::new(g.side, g.up, g.side) + 0.1, hi + Vec3::new(g.side, g.down, g.side) - 0.1) { hard[i] = true; }
        }
        self.seen = seen;
    }
    /// Nor anywhere near it, whoever has a mouth there.
    pub fn rock(&mut self, lo: Vec3, hi: Vec3) {
        for i in self.each(lo, hi) { self.rock[i] = true; }
        self.bar(lo, hi);
    }
    pub fn unbar(&mut self, lo: Vec3, hi: Vec3) {
        for i in self.each(lo, hi) { self.hard[i] = false; self.wall[i] = false; }
        self.seen.clear();
    }
    /// A wall, or a floor.
    pub fn wall(&mut self, lo: Vec3, hi: Vec3) {
        for i in self.each(lo, hi) { self.wall[i] = true; }
        self.seen.clear();
    }
    /// How dear a metre is here: 1 as anywhere.
    pub fn dear(&mut self, lo: Vec3, hi: Vec3, k: f32) {
        let k = (k * 10.0).round().clamp(1.0, 250.0) as u8;
        for i in self.each(lo, hi) { self.dear[i] = k; }
    }
    /// The same, where it is not dearer already.
    pub fn dearer(&mut self, lo: Vec3, hi: Vec3, k: f32) {
        let k = (k * 10.0).round().clamp(1.0, 250.0) as u8;
        for i in self.each(lo, hi) { self.dear[i] = self.dear[i].max(k); }
    }
    /// Something that goes along a line of points is in the way of others.
    pub fn bar_along(&mut self, pts: &[Vec3], g: Girth) {
        for w in pts.windows(2) {
            let m = (w[0].distance(w[1]) / CELL).ceil().max(1.0) as i32;
            for i in 0..=m {
                let p = w[0].lerp(w[1], i as f32 / m as f32);
                self.bar(p - Vec3::new(g.side, g.down, g.side), p + Vec3::new(g.side, g.up, g.side));
            }
        }
    }
    /// What is within so much of something of the sort is as good as the thing itself.
    fn grown(&self, v: &[bool], g: Girth) -> Vec<bool> {
        let n = self.n;
        let r = (g.side / CELL - 0.2).ceil() as i32;
        // (over a wall by what hangs down, under it by what stands up)
        let (up, down) = ((g.down / CELL - 0.2).ceil().max(0.0) as i32, (g.up / CELL - 0.2).ceil().max(0.0) as i32);
        let sweep = |v: &[bool], step: usize, long: i32, a: i32, b: i32, at: &dyn Fn(usize) -> i32| {
            let mut out = vec![false; v.len()];
            for (i, _) in v.iter().enumerate().filter(|q| *q.1) {
                let c = at(i);
                for q in (c - a).max(0)..=(c + b).min(long - 1) { out[(i as i64 + (q - c) as i64 * step as i64) as usize] = true; }
            }
            out
        };
        let (nx, nz) = (n.x as usize, n.z as usize);
        let a = sweep(v, 1, n.x, r, r, &|i| (i % nx) as i32);
        let b = sweep(&a, nx, n.z, r, r, &|i| (i / nx % nz) as i32);
        sweep(&b, nx * nz, n.y, down, up, &|i| (i / (nx * nz)) as i32)
    }

    /// The cheapest course from a place that is left in such a direction to another that is come to in such a one, past these places on the way. If there is none: how near it got.
    pub fn route(&mut self, k: Kind, from: (Vec3, Vec3), to: (Vec3, Vec3), past: &[Vec3]) -> Result<Vec<Vec3>, Vec3> {
        let g = girth(k);
        let i = self.seen.iter().position(|s| s.0 == g).unwrap_or_else(|| { let (a, b, c) = (self.grown(&self.hard, g), self.grown(&self.wall, g), self.grown(&self.rock, Girth { side: g.side + 0.25, ..g })); let a = a.iter().zip(&c).map(|(a, c)| *a || *c).collect(); self.seen.push((g, a, b, c)); self.seen.len() - 1 });
        let (_, mut hard, wall, rock) = std::mem::replace(&mut self.seen[i], (g, vec![], vec![], vec![]));
        // (right at its two mouths it goes through whatever is there, for as far as somebody hangs down from a rail at the most: that is the machine. If it is shut in on that side, then by way of the next)
        let mouth = |p: Vec3, ways: [Vec3; 3]| {
            for d in ways {
                let d = d.normalize_or_zero();
                let mut v = vec![p + d * CELL];
                while v.len() < 9 && self.ix(self.cell(v[v.len() - 1])).is_none_or(|i| hard[i]) { v.push(p + d * CELL * (v.len() + 1) as f32); }
                if v.len() < 9 { return v; }
            }
            vec![p + ways[0].normalize_or_zero() * CELL]
        };
        let (go, come) = (mouth(from.0, [from.1, if k == Kind::Chute { Vec3::NEG_Y } else { Vec3::Y }, Vec3::NEG_Y]), mouth(to.0, [-to.1, Vec3::Y, Vec3::NEG_Y]));
        let (a0, b1) = (go[go.len() - 1], come[come.len() - 1]);
        // (which way it goes there, if it is not the one that was asked for)
        let (out, into) = ((a0 - from.0).normalize_or(from.1), (to.0 - b1).normalize_or(to.1));
        let mut was = vec![];
        // (a mouth that is itself in a wall of rock, or a hand's breadth from one, has to do with what there is)
        let close = |p: Vec3| self.ix(self.cell(p)).is_none_or(|i| rock[i]);
        for part in [&go[..], &come[..], past] {
            let tight = part.iter().any(|p| close(*p));
            for p in part { for i in self.each(*p - 0.8, *p + 0.8) { was.push((i, hard[i])); hard[i] = if tight { self.rock[i] } else { rock[i] }; } }
        }
        let mut v = vec![from.0];
        let mut a = (a0, if from.1.length() > 0.1 { out } else { from.1 });
        let mut bad = None;
        for p in past.iter().map(|p| (*p, None)).chain([(b1, Some(into).filter(|_| to.1.length() > 0.1))]) {
            let leg = match self.leg(k, &hard, &wall, a, p) { Ok(l) => l, Err(e) => { bad = Some(e); break } };
            a = (leg[leg.len() - 1], leg[leg.len() - 1] - leg[leg.len().max(2) - 2]);
            v.extend(leg);
        }
        for (i, h) in was.into_iter().rev() { hard[i] = h; }
        self.seen[i] = (g, hard, wall, rock);
        v.push(to.0);
        match bad { Some(e) => Err(e), None => Ok(plain(&v)) }
    }
    fn leg(&self, k: Kind, hard: &[bool], wall: &[bool], from: (Vec3, Vec3), to: (Vec3, Option<Vec3>)) -> Result<Vec<Vec3>, Vec3> {
        let side = |d: Vec3| if d.y.abs() > d.x.abs().max(d.z.abs()) || d.length() < 0.1 { UP } else { (0..4).max_by(|a, b| { let f = |i: usize| d.x * SIDES[i].0 as f32 + d.z * SIDES[i].1 as f32; f(*a).total_cmp(&f(*b)) }).unwrap() };
        // (the grid is laid so that it begins exactly where the way does; its end is fitted afterwards)
        let base = self.cell(from.0);
        let goal = base + ((to.0 - from.0) / CELL).round().as_ivec3();
        let (Some(start), Some(end)) = (self.ix(base), self.ix(goal)) else { return Err(from.0) };
        let mut near = (f32::MAX, base);
        let last = to.1.map(side);
        // every step there is: which way it looks, the cells it goes through, what it costs
        struct Go { side: usize, by: IVec3, through: Vec<IVec3>, cost: f32 }
        let mut go = vec![];
        for p in paces(k) { for t in 0..=UP {
            if (p.run == 0) != (t == UP) { continue; }
            let d = if t == UP { (0, 0) } else { SIDES[t] };
            let m = p.run.max(p.rise.abs());
            let through: Vec<IVec3> = (1..=m).map(|q| { let r = (p.run * q * 2 + m) / (2 * m); IVec3::new(d.0 * r, (p.rise.abs() * q * 2 + m) / (2 * m) * p.rise.signum(), d.1 * r) }).collect();
            go.push(Go { side: t, by: IVec3::new(d.0 * p.run, p.rise, d.1 * p.run), through, cost: CELL * ((p.run * p.run + p.rise * p.rise) as f32).sqrt() * p.dear / m as f32 });
        } }
        let bend = match k { Kind::Rail | Kind::Belt => 2.2, Kind::Chute => 1.2, _ => 0.9 };
        // (it leans toward its end rather more than it ought to: what is good enough is good enough)
        let h = |c: IVec3| { let d = (goal - c).abs(); let (f, y) = ((d.x + d.z) as f32, d.y as f32); 1.3 * CELL * match k { Kind::Lift | Kind::Line => f + y, Kind::Belt => f.max(y * 2.0), _ => f.max(y) } };
        let u = |i: usize| { let i = i as i32; IVec3::new(i % self.n.x, i / (self.n.x * self.n.z), i / self.n.x % self.n.z) };
        let mut best = vec![f32::MAX; hard.len() * 5];
        let mut back = vec![u32::MAX; hard.len() * 5];
        let mut open: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
        let s0 = start * 5 + side(from.1);
        best[s0] = 0.0;
        open.push(Reverse(((h(base) * 128.0) as u32, s0 as u32)));
        let mut left = 900_000u32;
        while let Some(Reverse((f, q))) = open.pop() {
            let (i, s) = (q as usize / 5, q as usize % 5);
            let c = u(i);
            let cost = best[q as usize];
            if f > ((cost + h(c)) * 128.0) as u32 + 2 { continue; }
            if i == end && last.is_none_or(|e| e == s) {
                let mut v = vec![];
                let mut q = q;
                loop {
                    v.push(from.0 + (u(q as usize / 5) - base).as_vec3() * CELL);
                    if back[q as usize] == u32::MAX { break; }
                    q = back[q as usize];
                }
                v.reverse();
                fit(&mut v, to.0);
                return Ok(v);
            }
            if h(c) < near.0 { near = (h(c), c); }
            if left == 0 { break; }
            left -= 1;
            for g in &go {
                if s != UP && g.side != UP && (s + 2) % 4 == g.side { continue; }
                let mut sum = 0.0;
                let mut ok = true;
                for t in &g.through {
                    let Some(j) = self.ix(c + *t) else { ok = false; break };
                    if hard[j] { ok = false; break; }
                    sum += self.dear[j] as f32 * 0.1 + if wall[j] { 2.5 } else { 0.0 };
                }
                if !ok { continue; }
                let to = c + g.by;
                let Some(j) = self.ix(to) else { continue };
                let c2 = cost + g.cost * sum + if g.side == s { 0.0 } else { bend };
                let j = j * 5 + g.side;
                if c2 < best[j] - 1e-4 {
                    best[j] = c2;
                    back[j] = q;
                    open.push(Reverse((((c2 + h(to)) * 128.0) as u32, j as u32)));
                }
            }
        }
        Err(from.0 + (near.1 - base).as_vec3() * CELL)
    }
}

/// The end of it is moved to where it ought to be, by less than a cell: whatever ran level or upright before the last corner still does.
fn fit(v: &mut [Vec3], to: Vec3) {
    let n = v.len();
    let by = to - v[n - 1];
    for a in 0..3 {
        let mut i = n - 1;
        // (back to the last piece that runs along this axis: that one is made longer or shorter)
        while i > 0 && (v[i][a] - v[i - 1][a]).abs() < 1e-3 {
            v[i][a] += by[a];
            i -= 1;
        }
        if i > 0 {
            v[i][a] += by[a];
        } else {
            // (nothing of it runs that way: it leans a little, all along)
            for q in 1..n { v[q][a] += by[a] * (q as f32 / (n - 1) as f32 - 1.0); }
        }
    }
}
/// Without the points that lie on a straight line between their neighbours.
pub fn plain(v: &[Vec3]) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = vec![];
    for p in v {
        if out.last().is_some_and(|q| q.distance(*p) < 0.02) { continue; }
        while out.len() > 1 {
            let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
            if (b - a).normalize_or_zero().dot((*p - b).normalize_or_zero()) > 0.9995 { out.pop(); } else { break; }
        }
        out.push(*p);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> Field {
        Field::new(Vec3::ZERO, Vec3::new(20.0, 12.0, 20.0))
    }
    /// A chute never goes up, a belt never climbs like a ladder, and both arrive where they were sent.
    #[test]
    fn they_arrive_and_nothing_slides_uphill() {
        let mut f = room();
        f.bar(Vec3::new(8.0, 0.0, 0.0), Vec3::new(10.0, 12.0, 14.0));
        for (k, a, b) in [(Kind::Chute, Vec3::new(3.0, 11.0, 3.0), Vec3::new(16.2, 1.3, 4.1)), (Kind::Belt, Vec3::new(3.0, 2.0, 3.0), Vec3::new(16.2, 4.3, 4.1)), (Kind::Cups, Vec3::new(3.0, 2.0, 3.0), Vec3::new(16.2, 9.3, 4.1))] {
            let v = f.route(k, (a, Vec3::X), (b, Vec3::X), &[]).unwrap_or_else(|e| panic!("{k:?} got to {e}"));
            assert!(v[0].distance(a) < 1e-3 && v[v.len() - 1].distance(b) < 1e-3, "{k:?}: {v:?}");
            for w in v.windows(2) {
                let d = w[1] - w[0];
                let flat = d.x.hypot(d.z);
                if k == Kind::Chute { assert!(d.y < 0.03, "{v:?}"); }
                if k == Kind::Belt { assert!(d.y.abs() < flat * 1.1 + 0.02, "where there is room it goes gently: {v:?}"); }
                for i in 0..=20 { let p = w[0].lerp(w[1], i as f32 / 20.0); assert!(!(p.x > 8.0 && p.x < 10.0 && p.z < 14.0), "{k:?} goes through the wall at {p}"); }
            }
        }
    }
    /// Where one lies another cannot.
    #[test]
    fn two_do_not_share_a_place() {
        let mut f = room();
        let a = f.route(Kind::Belt, (Vec3::new(2.0, 2.0, 10.0), Vec3::X), (Vec3::new(18.0, 2.0, 10.0), Vec3::X), &[]).unwrap();
        f.bar_along(&a, girth(Kind::Belt));
        let b = f.route(Kind::Belt, (Vec3::new(10.0, 2.0, 2.0), Vec3::Z), (Vec3::new(10.0, 2.0, 18.0), Vec3::Z), &[]).unwrap();
        let far = b.windows(2).flat_map(|w| (0..=20).map(move |i| w[0].lerp(w[1], i as f32 / 20.0))).filter(|p| (p.z - 10.0).abs() < 0.6).map(|p| (p.y - 2.0).abs()).fold(9.0, f32::min);
        assert!(far > 0.8, "{b:?}");
    }
}
