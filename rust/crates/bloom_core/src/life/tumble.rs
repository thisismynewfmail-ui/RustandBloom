//! How a thing with corners falls, rolls and comes to rest.
//!
//! Most of what is let go of in this world falls as a lump does (`hands::loose`): down, and it stays where it lands. A head does
//! not. It has a brow, a chin and two cheeks, it is about as round as a cobble, and what becomes of it on a stair is a matter of
//! which corner it comes down on. An arm lies along the step it fell on, or over the edge of it.
//!
//! So here a thing is one or two boxes with their edges rounded off, and those are reckoned as the balls that would just fill
//! their corners. Every ball that has got into something is pushed out of it again, with a little of the speed it came with, and
//! drags on what it touches. That is all there is to it: that a head rolls down a hill, bounces off a kerb, comes to lie on a
//! cheek, or floats with its face in the water, is what comes of that, and is written down nowhere.
//!
//! Who it is that falls, and what they make of it, is in `berth.rs`. This knows nothing of anybody.

use crate::body::shape::{Shape, PX};
use crate::droid::{Class, Droid, Lump, Seat};
use glam::{Affine3A, Mat3, Quat, Vec3};

/// How fast things that are let go of gather speed, metres a second and second.
pub const PULL: f32 = 16.0;
/// Of a step of the world, the longest piece that is reckoned at one go, seconds.
const PIECE: f32 = 0.0125;
/// How hard it is to push along the ground, against how hard it leans on it.
const GRIP: f32 = 0.62;
/// Slower than this, and turning no faster, it is as good as lying there.
const CREEP: f32 = 0.07;
const ROCK: f32 = 0.30;

/// A box with its edges rounded: its middle, half its size each way, and how far they are rounded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub mid: Vec3,
    pub half: Vec3,
    pub round: f32,
}

/// What it is that falls.
#[derive(Clone, Debug, PartialEq)]
pub struct Stone {
    /// the balls at its corners: where, from whatever it is measured from, and how large
    balls: Vec<(Vec3, f32)>,
    /// where the weight of it is, and how much there is
    pub heavy: Vec3,
    pub mass: f32,
    /// how unwilling it is to be turned, for a kilogram of it, about each of its own axes
    gyre: Vec3,
    /// how much of a knock it gives back
    pub spring: f32,
    /// what water would bear of it, if it were all under, against what it weighs: over 1 it floats
    pub float: f32,
}

impl Stone {
    pub fn new(blocks: &[Block], heavy: Vec3, mass: f32, spring: f32, float: f32) -> Stone {
        let mut balls = vec![];
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for b in blocks {
            let half = b.half.max(Vec3::splat(0.01));
            let r = b.round.min(half.min_element()).max(0.008);
            let i = half - r;
            (lo, hi) = (lo.min(b.mid - half), hi.max(b.mid + half));
            // (as many along each edge as it takes to leave no gap that a step would fit into)
            let n = i.to_array().map(|v| if v < 0.008 { 1 } else { 2 + (2.0 * v / (1.7 * r)) as i32 });
            let along = |k: i32, n: i32, v: f32| if n == 1 { 0.0 } else { -v + 2.0 * v * k as f32 / (n - 1) as f32 };
            for x in 0..n[0] {
                for y in 0..n[1] {
                    for z in 0..n[2] {
                        let inside = |k: i32, n: i32| n > 2 && k > 0 && k < n - 1;
                        if inside(x, n[0]) && inside(y, n[1]) && inside(z, n[2]) {
                            continue;
                        }
                        balls.push((b.mid + Vec3::new(along(x, n[0], i.x), along(y, n[1], i.y), along(z, n[2], i.z)), r));
                    }
                }
            }
        }
        let s = (hi - lo).max(Vec3::splat(0.04));
        // (somewhere between a box and a ball of that size)
        let gyre = Vec3::new(s.y * s.y + s.z * s.z, s.x * s.x + s.z * s.z, s.x * s.x + s.y * s.y) / 11.0;
        Stone { balls, heavy, mass: mass.max(0.05), gyre, spring, float }
    }
    /// A head by itself, measured from the end of its neck. It is a little heavier under the chin than at the crown, or
    /// nobody would ever stand one on a shelf.
    pub fn head(s: &Shape, mass: f32, class: Class) -> Stone {
        let (b, tall) = (brow(s), s.h / PX);
        Stone::new(&[b], Vec3::new(0.0, tall * 0.44, b.mid.z), mass, give(class), buoyant(class))
    }
    /// A head and the trunk it is on, from the end of its neck as well: the trunk is under that.
    pub fn bust(s: &Shape, head: f32, trunk: f32) -> Stone {
        let up = collar(s);
        let b = brow(s);
        let h = Block { mid: Vec3::new(0.0, (s.h / PX - up) * 0.5, b.mid.z), half: Vec3::new(b.half.x, (s.h / PX - up) * 0.5, b.half.z), ..b };
        let (low, high) = (0.0 - up, s.shoulder / PX - up);
        let half = Vec3::new(s.shoulder_x / PX + 0.02, (high - low).max(0.12) * 0.5, 3.6 * s.s / PX);
        let t = Block { mid: Vec3::new(0.0, (low + high) * 0.5, 0.0), half, round: half.z * 0.72 };
        let heavy = (h.mid * head + t.mid * trunk) / (head + trunk).max(0.1);
        Stone::new(&[h, t], heavy, head + trunk, 0.16, 0.7)
    }
    /// Somebody who has been pressed, from the middle of the side they stand on; or a thing that has been, from the middle of it. It is flat, and hard, and lies
    /// where it comes down; and another will stand on it.
    pub fn slab(size: Vec3, mass: f32, stands: bool) -> Stone {
        let half = (size * 0.5).max(Vec3::splat(0.01));
        let r = (half.min_element() * 0.24).clamp(0.008, 0.05).min(half.min_element());
        let (i, mid) = (half - r, if stands { Vec3::Y * half.y } else { Vec3::ZERO });
        // (a hand's breadth apart, along the edges of it: a wall that long would be a thousand balls, and nobody would notice)
        let n = i.to_array().map(|v| if v < 0.008 { 1 } else { (2 + (2.0 * v / 0.15) as i32).min(9) });
        let along = |k: i32, n: i32, v: f32| if n == 1 { 0.0 } else { -v + 2.0 * v * k as f32 / (n - 1) as f32 };
        let rim = |k: i32, n: i32| k == 0 || k == n - 1;
        let mut balls = vec![];
        for x in 0..n[0] {
            for y in 0..n[1] {
                for z in 0..n[2] {
                    if rim(x, n[0]) as u8 + rim(y, n[1]) as u8 + rim(z, n[2]) as u8 >= 2 {
                        balls.push((mid + Vec3::new(along(x, n[0], i.x), along(y, n[1], i.y), along(z, n[2], i.z)), r));
                    }
                }
            }
        }
        let s = size.max(Vec3::splat(0.04));
        let gyre = Vec3::new(s.y * s.y + s.z * s.z, s.x * s.x + s.z * s.z, s.x * s.x + s.y * s.y) / 12.0;
        Stone { balls, heavy: mid, mass: mass.max(0.05), gyre, spring: 0.05, float: 0.3 }
    }
    /// Whoever has nothing to stand on, as they are just now.
    pub fn of(d: &Droid, s: &Shape) -> Stone {
        if let Some(q) = &d.pressed {
            return Stone::slab(q.size(), d.mass(), true);
        }
        let head = d.head.mass();
        if d.torso.is_none() { Stone::head(s, head, d.class()) } else { Stone::bust(s, head, d.mass() - head) }
    }
    /// Something with nobody in it, from the middle of it (`Lump::bulk`).
    pub fn part(l: &Lump) -> Stone {
        let half = l.bulk().1;
        if l.pressed.is_some() {
            return Stone::slab(half * 2.0, l.mass(), false);
        }
        if l.limb.seat == Seat::Head {
            let round = half.min_element() * 0.72;
            return Stone::new(&[Block { mid: Vec3::ZERO, half, round }], Vec3::NEG_Y * half.y * 0.12, l.mass(), give(l.limb.class), buoyant(l.limb.class));
        }
        Stone::new(&[Block { mid: Vec3::ZERO, half, round: half.min_element() * 0.8 }], Vec3::ZERO, l.mass(), 0.20, 0.6)
    }

    /// How far down the lowest of it is, lying like that.
    pub fn low(&self, turn: Quat) -> f32 {
        self.balls.iter().map(|(p, r)| (turn * *p).y - r).fold(f32::MAX, f32::min)
    }
    pub fn high(&self, turn: Quat) -> f32 {
        self.balls.iter().map(|(p, r)| (turn * *p).y + r).fold(f32::MIN, f32::max)
    }
    /// How far from where it is measured the furthest of it is.
    pub fn reach(&self) -> f32 {
        self.balls.iter().map(|(p, r)| p.length() + r).fold(0.0, f32::max)
    }
}

/// How high the end of the neck is over the ground in the measurements of whoever has one: nought, of a head by itself. (A head
/// is drawn standing on it, so that is where everything about how it lies is measured from.)
pub fn collar(s: &Shape) -> f32 {
    (s.chin - 0.55 * s.head_h / 12.6).max(0.0) / PX
}
/// The head, as the box it fills: standing on the end of its neck, which is at nought.
fn brow(s: &Shape) -> Block {
    let tall = (s.head_h * (1.0 + 0.55 / 12.6)) / PX;
    // (there is hair on it, or a lamp, or a hat of some kind)
    let half = Vec3::new((s.head_w + 0.6) * 0.5 / PX, tall * 0.5, (s.head_d + 0.6) * 0.5 / PX);
    Block { mid: Vec3::new(0.0, tall * 0.5, -0.35 * s.head_h / 13.0 / PX), half, round: half.min_element() * 0.72 }
}
/// How much of a knock each sort gives back: porcelain rings and jumps, plate lies where it lands.
fn give(c: Class) -> f32 {
    [0.32, 0.36, 0.40, 0.16, 0.26][c as usize]
}
/// What water would bear of it. There is a good deal of air behind a pretty face, and very little behind a visor.
fn buoyant(c: Class) -> f32 {
    [1.12, 1.34, 1.55, 0.45, 0.86][c as usize]
}

/// Where it is, how it lies, and where it is off to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    /// where whatever it is measured from is just now: of a head, the end of its neck
    pub at: Vec3,
    pub turn: Quat,
    pub vel: Vec3,
    /// radians a second, about each axis of the world
    pub spin: Vec3,
    /// for how many seconds it has hardly moved
    pub still: f32,
}
impl Fall {
    pub fn new(at: Vec3, turn: Quat) -> Fall {
        Fall { at, turn, vel: Vec3::ZERO, spin: Vec3::ZERO, still: 0.0 }
    }
    pub fn lie(&self) -> Affine3A {
        Affine3A::from_rotation_translation(self.turn, self.at)
    }
    /// How fast it is going, all told: what a corner of it is doing that is a hand's breadth from the middle.
    pub fn stir(&self) -> f32 {
        self.vel.length() + self.spin.length() * 0.12
    }
}

/// Somebody who is in the way: where their feet are, where they are going, how wide they are and how tall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Post {
    pub id: u32,
    pub at: Vec3,
    pub vel: Vec3,
    pub wide: f32,
    pub tall: f32,
}

/// What it has knocked against.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knock {
    /// how fast it was going, straight at it
    pub speed: f32,
    pub at: Vec3,
    /// which way that pushed it
    pub from: Vec3,
    /// where on itself, from whatever it is measured from
    pub on: Vec3,
    /// whom, if it was somebody
    pub who: u32,
}

/// Everything it might touch.
pub struct Round<'a> {
    pub boxes: &'a [[f32; 6]],
    pub posts: &'a [Post],
    /// is there water at such a place?
    pub wet: &'a mut dyn FnMut(Vec3) -> bool,
}

/// Where a ball touches something: which way out, how deep it is in, how fast the thing itself is going, and whom.
type Touch = (Vec3, Vec3, f32, Vec3, u32);

/// The nearest way out of a box, for a ball with its middle there.
fn out_of(b: &[f32; 6], c: Vec3, r: f32) -> Option<(Vec3, f32)> {
    let (lo, hi) = (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
    let p = c.clamp(lo, hi);
    let d = c - p;
    let l = d.length();
    if l > 1e-5 {
        return (l < r).then(|| (d / l, r - l));
    }
    // its middle is in there: out by whichever side is nearest, and upward if there is anything in it
    let far = [(c.y - hi.y).abs() * 0.7, (c.x - lo.x).abs(), (c.x - hi.x).abs(), (c.z - lo.z).abs(), (c.z - hi.z).abs(), (c.y - lo.y).abs() * 1.4];
    let k = (0..6).min_by(|a, b| far[*a].total_cmp(&far[*b])).unwrap_or(0);
    let n = [Vec3::Y, Vec3::NEG_X, Vec3::X, Vec3::NEG_Z, Vec3::Z, Vec3::NEG_Y][k];
    let deep = [hi.y - c.y, c.x - lo.x, hi.x - c.x, c.z - lo.z, hi.z - c.z, c.y - lo.y][k];
    Some((n, deep + r))
}
fn holds(b: &[f32; 6], p: Vec3) -> bool {
    p.x > b[0] && p.x < b[3] && p.y > b[1] && p.y < b[4] && p.z > b[2] && p.z < b[5]
}

/// One ball against everything there is.
fn touches(c: Vec3, r: f32, w: &Round, out: &mut Vec<Touch>) {
    for b in w.boxes {
        if c.x + r < b[0] || c.x - r > b[3] || c.y + r < b[1] || c.y - r > b[4] || c.z + r < b[2] || c.z - r > b[5] {
            continue;
        }
        let Some((mut n, mut deep)) = out_of(b, c, r) else { continue };
        // the ground is laid in squares, and there is no edge where two of them meet
        if n.abs().max_element() < 0.999 {
            let p = c - n * (r - deep);
            let mut m = n;
            for (axis, v) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().zip(n.to_array()) {
                if v.abs() > 1e-3 && v.abs() < 0.999 {
                    // is there more of the same just beyond this edge?
                    let q = p + axis * v.signum() * 0.012 - (n - axis * v).normalize_or_zero() * 0.012;
                    if w.boxes.iter().any(|o| holds(o, q)) {
                        m -= axis * m.dot(axis);
                    }
                }
            }
            let l = m.length();
            if l < 0.05 {
                continue;
            }
            if l < 0.999 {
                m /= l;
                // (as deep as it is in that way, and no deeper)
                let gone = if m.y.abs() > 0.99 { if m.y > 0.0 { b[4] - (c.y - r) } else { c.y + r - b[1] } } else if m.x.abs() > 0.99 { if m.x > 0.0 { b[3] - (c.x - r) } else { c.x + r - b[0] } } else if m.z.abs() > 0.99 { if m.z > 0.0 { b[5] - (c.z - r) } else { c.z + r - b[2] } } else { deep };
                (n, deep) = (m, gone.min(r));
            }
        }
        if deep > 0.0 {
            out.push((c - n * (r - deep * 0.5), n, deep, Vec3::ZERO, 0));
        }
    }
    for p in w.posts {
        // (feet and shins: whoever stands there is as round as a post)
        if c.y + r < p.at.y || c.y - r > p.at.y + p.tall {
            continue;
        }
        let d = Vec3::new(c.x - p.at.x, 0.0, c.z - p.at.z);
        let l = d.length();
        if l < p.wide + r {
            let n = if l > 1e-3 { d / l } else { Vec3::X };
            out.push((c - n * r, n, p.wide + r - l, p.vel, p.id));
        }
    }
}

/// Does it lie there, or is it only balanced: on an edge of itself, on a corner, on end? If that is all it is, which way it goes, and
/// how the weight of it stands over whatever bears it.
///
/// It is tipped a very little, this way and that, over whatever bears it: if there is a way that brings the weight of it down, it is
/// not lying yet. (So a rod may lie on any side of itself, and a trunk that has been stood on its hips stands.)
fn leans(s: &Stone, f: &Fall, w: &Round) -> Option<(Vec3, Vec3)> {
    // whatever is as good as touching bears it as soon as it moves: how far under the middle of the weight, and what gap there is
    const HAIR: f32 = 0.012;
    let com = f.at + f.turn * s.heavy;
    let mut on: Vec<(Vec3, f32)> = vec![];
    let mut t: Vec<Touch> = vec![];
    for (p, r) in &s.balls {
        let c = f.at + f.turn * *p;
        t.clear();
        touches(c, r + HAIR, w, &mut t);
        for q in &t {
            if q.1.y > 0.4 {
                // (how deep it has sunk in is only how it is reckoned: it touches, and that is all)
                on.push((c - com, (HAIR - q.2).max(0.0)));
            } else if q.2 > HAIR && (q.4 == 0 || q.3.length_squared() < 0.01) {
                // (it leans on something, and may; and on somebody's boot, for as long as they stand there)
                return None;
            }
        }
    }
    if on.is_empty() {
        return None;
    }
    const TIP: f32 = 0.08;
    let low = on.iter().map(|q| -q.1).fold(f32::MIN, f32::max);
    let mut best = (low - 0.00005, None);
    // whatever stands on a long edge goes over straight across it, or not at all
    let edge = on.iter().filter(|q| -q.1 > low - 0.001).map(|q| q.0);
    let first = edge.clone().next().unwrap_or(Vec3::ZERO);
    let along = edge.map(|v| v - first).max_by(|a, b| a.x.hypot(a.z).total_cmp(&b.x.hypot(b.z))).map_or(Vec3::ZERO, |v| Vec3::new(v.z, 0.0, -v.x).normalize_or_zero());
    let round = (0..12).map(|k| Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / 12.0) * Vec3::X);
    for d in [along, -along].into_iter().filter(|d| *d != Vec3::ZERO).chain(round) {
        let over = Quat::from_axis_angle(Vec3::Y.cross(d), TIP);
        let up = on.iter().map(|(v, gap)| v.y - (over * *v).y - gap).fold(f32::MIN, f32::max);
        if up < best.0 {
            best = (up, Some(d));
        }
    }
    let n = on.len() as f32;
    best.1.map(|d| (d, -on.iter().map(|v| v.0).sum::<Vec3>() / n))
}

/// So many seconds of it. Whatever it knocked against that anybody would hear of goes to `knocks`, the hardest first. True once it has
/// come to rest.
pub fn tumble(s: &Stone, f: &mut Fall, w: &mut Round, dt: f32, knocks: &mut Vec<Knock>) -> bool {
    let least = s.balls.iter().map(|b| b.1).fold(f32::MAX, f32::min);
    let fast = f.vel.length() + f.spin.length() * s.reach();
    let n = (dt / PIECE).ceil().max((fast * dt / (least * 0.6)).ceil()).clamp(1.0, 24.0) as i32;
    let h = dt / n as f32;
    let mut t: Vec<Touch> = Vec::with_capacity(16);
    let mut held = false;
    for _ in 0..n {
        // ---- what pulls at it, and what bears it up
        let com = f.at + f.turn * s.heavy;
        // (the turning of it is reckoned in its own axes)
        let m = Mat3::from_quat(f.turn);
        let ease = Vec3::ONE / s.gyre;
        let lighter = |v: Vec3| m * (ease * (m.transpose() * v));
        f.vel.y -= PULL * h;
        let (each, mut under) = (1.0 / s.balls.len().max(1) as f32, 0.0);
        for (p, _) in &s.balls {
            let p = f.at + f.turn * *p;
            if (w.wet)(p) {
                // each corner of it by itself: so it floats whichever way up it likes best
                let up = PULL * s.float * each * h;
                (under, f.vel.y) = (under + each, f.vel.y + up);
                f.spin += lighter((p - com).cross(Vec3::Y * up));
            }
        }
        f.vel *= (1.0 - (0.08 + 3.4 * under) * h).max(0.0);
        f.spin *= (1.0 - (0.10 + 3.0 * under) * h).max(0.0);
        // ---- what it touches
        t.clear();
        for (p, r) in &s.balls {
            touches(f.at + f.turn * *p, *r, w, &mut t);
        }
        held = !t.is_empty() || under > 0.0;
        let (mut push, mut drag) = (vec![0.0f32; t.len()], vec![Vec3::ZERO; t.len()]);
        let want: Vec<f32> = t.iter().map(|(p, n, _, v, _)| { let u = (f.vel + f.spin.cross(*p - com) - *v).dot(*n); if u < -1.0 { -u * s.spring } else { 0.0 } }).collect();
        for (p, n, _, v, who) in &t {
            let u = -(f.vel + f.spin.cross(*p - com) - *v).dot(*n);
            if u > 0.7 {
                let k = Knock { speed: u, at: *p, from: *n, on: f.turn.inverse() * (*p - f.at), who: *who };
                match knocks.iter_mut().find(|q| q.who == *who && q.from.dot(*n) > 0.6) { Some(q) => if u > q.speed { *q = k }, None => knocks.push(k) }
            }
        }
        for _ in 0..6 {
            for (i, (p, n, _, v, _)) in t.iter().enumerate() {
                let a = *p - com;
                let u = f.vel + f.spin.cross(a) - *v;
                // ---- out of it, and a little back the way it came
                let k = 1.0 + lighter(a.cross(*n)).cross(a).dot(*n);
                let more = ((want[i] - u.dot(*n)) / k).max(-push[i]);
                push[i] += more;
                f.vel += *n * more;
                f.spin += lighter(a.cross(*n * more));
                // ---- and it drags: as much as it leans on it, and no more, however often that is asked
                let u = f.vel + f.spin.cross(a) - *v;
                let slip = u - *n * u.dot(*n);
                let l = slip.length();
                if l > 1e-4 {
                    let d = slip / l;
                    let k = 1.0 + lighter(a.cross(d)).cross(a).dot(d);
                    let was = drag[i];
                    drag[i] = (was - d * (l / k)).clamp_length_max(GRIP * push[i]);
                    let j = drag[i] - was;
                    f.vel += j;
                    f.spin += lighter(a.cross(j));
                }
            }
        }
        if !t.is_empty() {
            // nothing rolls for ever, on any floor
            let l = f.spin.length();
            if l > 1e-4 {
                f.spin -= f.spin / l * (0.9 * h + l * 0.30 * h).min(l);
            }
            let l = f.vel.length();
            if l > 1e-4 && l < 0.8 {
                f.vel -= f.vel / l * (0.5 * h).min(l);
            }
        }
        // ---- on it goes
        f.spin = f.spin.clamp_length_max(60.0);
        f.vel = f.vel.clamp_length_max(60.0);
        let com = com + f.vel * h;
        f.turn = (Quat::from_scaled_axis(f.spin * h) * f.turn).normalize();
        f.at = com - f.turn * s.heavy;
        // and nothing stays inside of anything
        for _ in 0..3 {
            t.clear();
            for (p, r) in &s.balls {
                touches(f.at + f.turn * *p, *r, w, &mut t);
            }
            let Some(d) = t.iter().filter(|q| q.2 > 0.004).max_by(|a, b| a.2.total_cmp(&b.2)) else { break };
            f.at += d.1 * (d.2 - 0.003).min(0.05);
        }
    }
    knocks.sort_by(|a, b| b.speed.total_cmp(&a.speed));
    let slow = f.vel.length() < CREEP && f.spin.length() < ROCK;
    f.still = if held && slow { f.still + dt } else { 0.0 };
    // on an edge, or a corner, and as good as balanced on it: that is not lying, and it goes over in the end. (Not at once: whatever is
    // only rocking comes to that point as well, and goes back by itself)
    if let Some((d, arm)) = if f.still > 0.12 { leans(s, f, w) } else { None } {
        let o = Vec3::Y.cross(d) * 0.7;
        f.spin += o;
        f.vel += o.cross(arm);
        f.still = 0.0;
    }
    if f.still > 0.35 {
        (f.vel, f.spin) = (Vec3::ZERO, Vec3::ZERO);
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::droid::form::Figure;
    use crate::droid::code::Cast;
    use crate::droid::Limb;
    use crate::rng::Rng;

    fn one(c: Class) -> Droid {
        let mut d = Droid::new(c, 0, &mut Rng::new(7));
        d.take(Seat::Torso);
        d
    }
    fn stone(d: &Droid) -> Stone {
        Stone::of(d, &Figure::of(d, Cast::plain(), 1.0).shape())
    }
    /// So many squares of ground, as the world is made of them.
    fn floor(n: i32) -> Vec<[f32; 6]> {
        (-n..n).flat_map(|x| (-n..n).map(move |z| [x as f32, -1.0, z as f32, x as f32 + 1.0, 0.0, z as f32 + 1.0])).collect()
    }
    /// Until it lies still, or for so long. How long that was, and the hardest knock of it.
    fn run(s: &Stone, f: &mut Fall, b: &[[f32; 6]], secs: f32, wet: &mut dyn FnMut(Vec3) -> bool) -> (f32, f32) {
        let (mut t, mut worst) = (0.0, 0.0f32);
        while t < secs {
            let near: Vec<[f32; 6]> = b.iter().copied().filter(|b| b[0] < f.at.x + 1.6 && b[3] > f.at.x - 1.6 && b[2] < f.at.z + 1.6 && b[5] > f.at.z - 1.6).collect();
            let mut k = vec![];
            let done = tumble(s, f, &mut Round { boxes: &near, posts: &[], wet }, 0.05, &mut k);
            worst = worst.max(k.first().map_or(0.0, |k| k.speed));
            assert!(f.at.is_finite() && f.turn.is_finite() && f.vel.is_finite() && f.spin.is_finite());
            t += 0.05;
            if done {
                break;
            }
        }
        (t, worst)
    }
    /// Which side of it is down, and how nearly.
    fn down(q: Quat) -> (Vec3, f32) {
        let d = q.inverse() * Vec3::NEG_Y;
        let a = d.abs();
        let m = a.max_element();
        (if a.x == m { Vec3::X * d.x.signum() } else if a.y == m { Vec3::Y * d.y.signum() } else { Vec3::Z * d.z.signum() }, m)
    }

    /// Every sort of head there is, kicked every way there is: it goes a few metres, stops, and lies on one side of itself, on the
    /// ground and not in it. Not always the same side.
    #[test]
    fn a_head_rolls_and_comes_to_lie_on_a_side_of_itself() {
        let b = floor(24);
        for c in Class::ALL {
            let s = stone(&one(c));
            let mut sides = std::collections::HashSet::new();
            for k in 0..14 {
                let a = k as f32 * 0.7;
                let mut f = Fall::new(Vec3::new(0.3, 0.0, 0.3), Quat::from_rotation_y(a * 1.3));
                f.vel = Vec3::new(a.cos() * 6.0, 2.2, a.sin() * 6.0);
                f.spin = Vec3::Y.cross(f.vel) * 1.6;
                let (t, _) = run(&s, &mut f, &b, 20.0, &mut |_| false);
                let far = (f.at - Vec3::new(0.3, 0.0, 0.3)).length();
                let (side, flat) = down(f.turn);
                assert!(t < 14.0 && (2.0..16.0).contains(&far), "{c:?}: {far:.1} m in {t:.1} s");
                assert!(flat > 0.97, "{c:?} stands on an edge of itself: {:?}", f.turn);
                assert!((f.at.y + s.low(f.turn)).abs() < 0.02, "{c:?} is {} over the ground", f.at.y + s.low(f.turn));
                sides.insert((side.x as i32, side.y as i32, side.z as i32));
            }
            assert!(sides.len() >= 3, "{c:?} falls like a cat: {sides:?}");
        }
    }

    /// Set down on its neck it stays standing on its neck.
    #[test]
    fn what_is_set_down_stands() {
        for c in Class::ALL {
            let s = stone(&one(c));
            let mut f = Fall::new(Vec3::new(0.4, 0.02, 0.4), Quat::from_rotation_y(1.0));
            let (t, knock) = run(&s, &mut f, &floor(3), 5.0, &mut |_| false);
            assert!(t < 1.2 && knock < 1.0 && (f.turn * Vec3::Y).y > 0.999 && f.at.y.abs() < 0.012, "{c:?}: {t} {:?}", f);
        }
        // and so does a head with a trunk under it
        let mut d = Droid::new(Class::Fembot, 0, &mut Rng::new(8));
        for s in Seat::LIMBS {
            d.take(s);
        }
        let shape = Figure::of(&d, Cast::plain(), 1.0).shape();
        let (s, up) = (Stone::of(&d, &shape), collar(&shape));
        assert!((0.3..0.9).contains(&up) && (s.low(Quat::IDENTITY) + up).abs() < 0.02, "{up} {}", s.low(Quat::IDENTITY));
        let mut f = Fall::new(Vec3::new(0.4, up + 0.02, 0.4), Quat::IDENTITY);
        let (t, _) = run(&s, &mut f, &floor(3), 5.0, &mut |_| false);
        assert!(t < 1.5 && (f.turn * Vec3::Y).y > 0.99, "{t} {f:?}");
        // but not if somebody has pushed it over
        f.spin = Vec3::X * 7.0;
        run(&s, &mut f, &floor(6), 9.0, &mut |_| false);
        assert!((f.turn * Vec3::Y).y < 0.5 && f.at.y < up, "{f:?}");
    }

    /// Down a flight of twelve steps: every one of them is a knock, it does not go through any, and it is lying at the bottom.
    #[test]
    fn down_the_stairs() {
        let mut b = vec![];
        for z in -5..5 {
            for x in -6..0 { b.push([x as f32, 5.0, z as f32, x as f32 + 1.0, 6.0, z as f32 + 1.0]) }
            for k in 0..12 { b.push([k as f32 * 0.5, -1.0, z as f32, k as f32 * 0.5 + 0.5, 5.5 - k as f32 * 0.5, z as f32 + 1.0]) }
            for x in 6..22 { b.push([x as f32, -1.0, z as f32, x as f32 + 1.0, 0.0, z as f32 + 1.0]) }
        }
        // (a banister on either side of it)
        b.extend([[-6.0, 0.0, -5.0, 22.0, 9.0, -4.0], [-6.0, 0.0, 4.0, 22.0, 9.0, 5.0], [21.0, 0.0, -5.0, 22.0, 9.0, 5.0]]);
        let s = stone(&one(Class::Nandroid));
        let mut there = 0;
        for k in 0..8 {
            let mut f = Fall::new(Vec3::new(-0.6, 6.0, 0.1 * k as f32), Quat::from_rotation_y(k as f32));
            f.vel = Vec3::new(3.6, 1.0, 0.0);
            let (mut t, mut hard) = (0.0, 0);
            while t < 20.0 {
                let mut n = vec![];
                let done = tumble(&s, &mut f, &mut Round { boxes: &b, posts: &[], wet: &mut |_| false }, 0.05, &mut n);
                hard += n.iter().any(|k| k.speed > 1.8) as i32;
                t += 0.05;
                if done { break }
            }
            assert!(f.at.y + s.low(f.turn) > -0.03, "it went through the floor: {f:?}");
            there += (f.at.x > 5.4 && f.at.y < 0.6 && hard >= 3) as i32;
        }
        assert!(there >= 6, "{there} of 8 got to the bottom");
    }

    /// Fine work floats, with its face more or less out of it. Plate goes to the bottom.
    #[test]
    fn some_of_them_float() {
        let b: Vec<[f32; 6]> = floor(6).into_iter().map(|b| [b[0], -4.0, b[2], b[3], -3.0, b[5]]).collect();
        for (c, floats) in [(Class::Nandroid, true), (Class::Fembot, true), (Class::Labor, false)] {
            let s = stone(&one(c));
            let mut f = Fall::new(Vec3::new(0.2, 2.0, 0.2), Quat::from_rotation_x(1.0));
            run(&s, &mut f, &b, 12.0, &mut |p| p.y < 0.0);
            assert!(if floats { f.at.y > -0.6 && f.at.y + s.high(f.turn) > 0.02 } else { f.at.y < -2.3 }, "{c:?}: {f:?}");
        }
    }

    /// An arm does not stand on its shoulder, and a trunk does not stand on its neck.
    #[test]
    fn parts_lie_as_long_as_they_are() {
        let b = floor(12);
        for seat in [Seat::ArmL, Seat::LegR, Seat::Torso] {
            for c in Class::ALL {
                let l = Lump::from(Limb::new(c, 0, seat, 5));
                let (s, half) = (Stone::part(&l), l.bulk().1);
                if half.max_element() < half.min_element() * 2.2 {
                    continue;
                }
                let mut f = Fall::new(Vec3::new(0.0, 1.6, 0.0), Quat::from_rotation_z(0.3));
                f.vel = Vec3::new(2.5, 1.0, 0.7);
                let (t, _) = run(&s, &mut f, &b, 15.0, &mut |_| false);
                let long = if half.y >= half.x && half.y >= half.z { Vec3::Y } else if half.x >= half.z { Vec3::X } else { Vec3::Z };
                assert!(t < 14.0 && (f.turn * long).y.abs() < 0.35, "the {} of a {} stands up by itself: {f:?}", seat.name(), c.name());
            }
        }
    }

    /// Whoever has been pressed falls as a crate does: it comes to lie on one of its sides, not on an edge and not in the ground; and another comes to lie on it. A
    /// plate falls over.
    #[test]
    fn a_block_lies_flat_and_another_stands_on_it() {
        let floor = floor(8);
        let flat = |f: &Fall| [Vec3::X, Vec3::Y, Vec3::Z].iter().map(|a| (f.turn * *a).y.abs()).fold(0.0, f32::max);
        for (k, side) in [0.25f32, 0.5, 0.75, 1.0].into_iter().enumerate() {
            let s = Stone::slab(Vec3::splat(side), 700.0 * side.powi(3), true);
            assert!(s.balls.len() < 400, "{}", s.balls.len());
            for j in 0..6 {
                let mut f = Fall::new(Vec3::new(0.0, 1.2, 0.0), Quat::from_rotation_x(0.35 * j as f32) * Quat::from_rotation_z(0.2 * k as f32 + 0.21 * j as f32));
                f.vel = Vec3::new(0.8, 0.0, 0.3);
                let (t, _) = run(&s, &mut f, &floor, 15.0, &mut |_| false);
                assert!(t < 14.0 && flat(&f) > 0.985, "{side} m, thrown {j}: it stands on an edge after {t:.1} s: {f:?}");
                assert!((f.at.y + s.low(f.turn)).abs() < 0.015, "{side} m: {:.3} m over the ground", f.at.y + s.low(f.turn));
            }
            // ---- let down on another that lies there
            let mut b = floor.clone();
            b.push([-side * 0.5, 0.0, -side * 0.5, side * 0.5, side, side * 0.5]);
            let mut f = Fall::new(Vec3::new(0.05 * side, side + 0.06, -0.04 * side), Quat::from_rotation_y(0.3));
            let (t, _) = run(&s, &mut f, &b, 15.0, &mut |_| false);
            assert!(t < 5.0 && (f.at.y - side).abs() < 0.015 && flat(&f) > 0.999, "{side} m: {f:?}");
        }
        let s = Stone::slab(Vec3::new(0.6, 1.8, 0.025), 60.0, true);
        assert!(s.balls.len() < 400, "{}", s.balls.len());
        let mut f = Fall::new(Vec3::new(0.0, 0.3, 0.0), Quat::from_rotation_x(0.12));
        let (t, _) = run(&s, &mut f, &floor, 15.0, &mut |_| false);
        assert!(t < 14.0 && (f.turn * Vec3::Z).y.abs() > 0.99, "a plate stands by itself: {f:?}");
    }

    /// Whoever walks into it moves it along; and it knows whom it has knocked against.
    #[test]
    fn a_foot_in_the_way() {
        let (s, b) = (stone(&one(Class::Basic)), floor(8));
        let mut f = Fall::new(Vec3::new(0.0, 0.0, 0.0), Quat::IDENTITY);
        let mut met = false;
        for k in 0..60 {
            let x = -1.0 + k as f32 * 0.05 * 1.4;
            let mut n = vec![];
            tumble(&s, &mut f, &mut Round { boxes: &b, posts: &[Post { id: 9, at: Vec3::new(x, 0.0, 0.03), vel: Vec3::X * 1.4, wide: 0.2, tall: 1.7 }], wet: &mut |_| false }, 0.05, &mut n);
            met |= n.iter().any(|k| k.who == 9);
        }
        assert!(f.at.x > 1.0 && met, "{f:?} {met}");
    }
}
