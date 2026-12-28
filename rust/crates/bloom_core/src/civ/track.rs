//! What carries things about a building: a rail overhead, a belt, a chute.
//!
//! A track is a line through the house that goes one way. What goes along it, how close behind one another and for whom it stops is the
//! business of whoever runs the place (`life::mill`); here is only where it runs, and what there is to be seen of it. Which machines it goes
//! past, and where one of them runs into another, is written down nowhere: whoever wants to know looks where they are (`life::mill::floor`), and
//! so nobody can forget to say so.
//!
//! The rail was made like everything else there. It is a spine, and it has ribs.

use super::canvas::{Canvas, KEEP};
use super::mover::{Motion, Mover};
use crate::world::block::{full_opaque, AIR};
use crate::world::goods::{LR, M, W};
use crate::world::props::{self, Quad};
use crate::world::rigs::shapes::Skin;
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum How {
    /// whoever is on it hangs on a yoke, one behind another
    Rail,
    /// whatever is on it lies on it
    Belt,
    /// down by itself, and it does not stop on the way
    Chute,
    /// up, on a chain that does not stop either
    Lift,
}

/// How high over the floor the rail runs, and the surface of a belt: metres. (`world::rig::Port` says the same in texels.)
pub const RAIL: f32 = 132.0 / 32.0;
pub const NECK: f32 = 90.0 / 32.0;
pub const BELT: f32 = 26.0 / 32.0;
/// So far under the rail hangs the end of a neck.
pub const SHANK: f32 = RAIL - NECK;

#[derive(Clone, Debug)]
pub struct Track {
    pub how: How,
    /// points along it, metres in the building's own blocks; and how far along it each of them is
    pub pts: Vec<Vec3>,
    pub far: Vec<f32>,
    /// metres a second, when it goes
    pub speed: f32,
    /// it comes back to where it began
    pub round: bool,
}

impl Track {
    /// Through those places in turn, with the corners taken off, as much as there is room for up to `r`.
    pub fn through(how: How, corners: &[[f32; 3]], r: f32, speed: f32, round: bool) -> Track {
        let p: Vec<Vec3> = corners.iter().map(|p| Vec3::from(*p)).collect();
        let n = p.len();
        let mut pts: Vec<Vec3> = vec![];
        let mut push = |v: Vec3| if pts.last().is_none_or(|l| (*l - v).length() > 0.02) { pts.push(v) };
        for i in 0..n {
            let (a, c) = if round { (p[(i + n - 1) % n], p[(i + 1) % n]) } else { (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]) };
            let b = p[i];
            let (u, v) = (b - a, c - b);
            if !round && (i == 0 || i == n - 1) || u.normalize_or_zero().dot(v.normalize_or_zero()) > 0.9999 {
                push(b);
                continue;
            }
            let t = r.min(u.length() * 0.5).min(v.length() * 0.5);
            let (from, to) = (b - u.normalize() * t, b + v.normalize() * t);
            for k in 0..=8 {
                let k = k as f32 / 8.0;
                push(from.lerp(b, k).lerp(b.lerp(to, k), k));
            }
        }
        if round {
            let first = pts[0];
            pts.push(first);
        }
        let mut far = vec![0.0];
        for w in pts.windows(2) {
            far.push(far[far.len() - 1] + (w[1] - w[0]).length());
        }
        Track { how, pts, far, speed, round }
    }
    pub fn long(&self) -> f32 {
        self.far.last().copied().unwrap_or(0.0)
    }
    /// The place so many metres along it, and which way it goes there.
    pub fn at(&self, s: f32) -> (Vec3, Vec3) {
        let s = if self.round { s.rem_euclid(self.long().max(0.01)) } else { s.clamp(0.0, self.long()) };
        let i = self.far.partition_point(|f| *f <= s).clamp(1, self.pts.len() - 1);
        let (a, b) = (self.pts[i - 1], self.pts[i]);
        let k = (s - self.far[i - 1]) / (self.far[i] - self.far[i - 1]).max(1e-4);
        (a.lerp(b, k), (b - a).normalize_or(Vec3::X))
    }
    /// The nearest it comes to a place: how far along that is, and how far off it is there.
    pub fn near(&self, p: Vec3) -> (f32, f32) {
        let mut best = (0.0, f32::MAX);
        for i in 1..self.pts.len() {
            let (a, b) = (self.pts[i - 1], self.pts[i]);
            let d = b - a;
            let k = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let off = (a + d * k - p).length();
            if off < best.1 {
                best = (self.far[i - 1] + (self.far[i] - self.far[i - 1]) * k, off);
            }
        }
        best
    }
    /// The same track somewhere else: `f` says where each point of it goes.
    pub fn moved(&self, f: impl Fn(Vec3) -> Vec3) -> Track {
        Track { pts: self.pts.iter().map(|p| f(*p)).collect(), ..self.clone() }
    }

    /// What there is to be seen of it, in pieces no longer than a room, each as something that moves and does not: from the still point it is
    /// drawn round. (Belts are furniture: `Canvas` has them. And at `points` there is something that is a rail itself, and turns.)
    pub fn drawn(&self, c: &Canvas, culture: u8, tier: u8, seed: u32, points: &[Vec3]) -> Vec<Mover> {
        const PIECE: f32 = 6.0;
        let n = (self.long() / PIECE).ceil().max(1.0) as usize;
        let step = self.long() / n as f32;
        (0..n).filter_map(|i| {
            let (from, to) = (step * i as f32, step * (i + 1) as f32);
            let mid = self.at((from + to) * 0.5).0;
            let more = props::drawn(culture, tier, seed ^ (i as u32) << 8, |m, s| {
                let k = Skin::of(s);
                match self.how {
                    How::Rail => self.rail(m, &k, c, from, to, mid, points),
                    How::Chute => self.chute(m, &k, from, to, mid),
                    _ => {}
                }
            });
            (!more.is_empty()).then(|| Mover { at: mid.into(), motion: Motion::Still, b: vec![], props: vec![], works: false, more })
        }).collect()
    }
    /// So many metres along it, in texels from `o`.
    fn tx(&self, s: f32, o: Vec3) -> (Vec3, Vec3) {
        let (p, d) = self.at(s);
        ((p - o) * 32.0, d)
    }
    #[allow(clippy::too_many_arguments)]
    fn rail(&self, m: &mut M, k: &Skin, c: &Canvas, from: f32, to: f32, o: Vec3, points: &[Vec3]) {
        let gone = |s: f32| { let p = self.at(s).0; points.iter().any(|q| (p - *q).length() < 34.0 / 32.0) };
        // where it bends it takes more of them
        let mut cuts: Vec<f32> = vec![from];
        cuts.extend(self.far.iter().copied().filter(|f| *f > from + 0.05 && *f < to - 0.05));
        cuts.push(to);
        if !points.is_empty() {
            let n = ((to - from) / 0.04).ceil() as i32;
            let at = |i: i32| from + (to - from) * i as f32 / n as f32;
            cuts.extend((1..n).filter(|i| gone(at(*i)) != gone(at(i - 1))).map(at));
            cuts.sort_by(f32::total_cmp);
        }
        for w in cuts.windows(2).filter(|w| w[1] - w[0] > 1e-3 && !gone((w[0] + w[1]) * 0.5)) {
            let ((a, _), (b, _)) = (self.tx(w[0], o), self.tx(w[1], o));
            let up = |v: Vec3, y: f32| (v + Vec3::Y * y).to_array();
            // (flat is flat, whichever way it runs)
            let side = (b - a).cross(Vec3::Y).normalize_or(Vec3::X);
            let lie = crate::world::rigs::shapes::turn_to((b - a).normalize_or(Vec3::X), side);
            // what the wheels run on, what holds that, and the chain in the groove of it that pulls everybody along
            m.taper(up(a, 0.0), up(b, 0.0), [4.6, 1.6], [4.6, 1.6], lie, "brushed", W);
            m.taper(up(a, 3.4), up(b, 3.4), [1.5, 5.4], [1.5, 5.4], lie, k.joint, W);
            m.taper(up(a, 6.8), up(b, 6.8), [5.6, 1.7], [5.6, 1.7], lie, k.plate, k.coat);
            m.taper(up(a, 1.9), up(b, 1.9), [2.7, 1.2], [2.7, 1.2], lie, "chain", W);
        }
        // the spine along the back of it
        let n = ((to - from) / 0.42).round().max(1.0) as usize;
        for i in 0..n {
            let s = from + (to - from) * (i as f32 + 0.5) / n as f32;
            if gone(s) { continue }
            let (p, d) = self.tx(s, o);
            let side = d.cross(Vec3::Y).normalize_or(Vec3::X);
            let b = p + Vec3::Y * 9.0;
            m.taper((b - d * 5.0).into(), (b + d * 4.4).into(), [6.0, 4.6], [5.0, 3.8], 0.0, k.bone, k.tint);
            for q in LR {
                m.taper((b + side * q * 2.0).into(), (b + side * q * 6.4 - Vec3::Y * 4.0 + d * 2.0).into(), [2.4, 2.4], [0.9, 0.9], 0.0, k.bone, k.tint.scale(0.92));
            }
            m.taper((b + Vec3::Y * 1.4).into(), (b + Vec3::Y * 6.2 - d * 3.0).into(), [2.6, 1.8], [0.9, 0.7], 0.0, k.bone, k.tint.scale(0.88));
        }
        // and what it hangs by: from the ceiling, if there is one, and if not from the nearest edge of anything
        let n = ((to - from) / 2.3).round().max(1.0) as usize;
        for i in 0..n {
            let s = from + (to - from) * (i as f32 + 0.5) / n as f32;
            let (at, d) = self.at(s);
            let Some(by) = held(c, at + Vec3::Y * 0.3).filter(|_| !gone(s)) else { continue };
            let (a, b) = ((at - o) * 32.0 + Vec3::Y * 7.0, (by - o) * 32.0);
            m.bone(a.into(), b.into(), 3.2, k.bone, k.tint);
            let w = (b - a).normalize_or(Vec3::Y);
            m.round((b - w * 2.0).into(), (b + w * 0.2).into(), 6.4, 7.4, 8, k.plate, k.coat);
            // (and a stay to each side, or it would swing)
            for q in LR {
                let e = a + d * q * 13.0 + Vec3::Y * 2.0;
                m.horn(&[e.into(), (a + (b - a) * 0.72).into()], &[0.9], 4, k.joint, W);
            }
        }
    }
    fn chute(&self, m: &mut M, k: &Skin, from: f32, to: f32, o: Vec3) {
        let mut cuts: Vec<f32> = vec![from];
        cuts.extend(self.far.iter().copied().filter(|f| *f > from + 0.05 && *f < to - 0.05));
        cuts.push(to);
        for w in cuts.windows(2) {
            let ((a, d), (b, _)) = (self.tx(w[0], o), self.tx(w[1], o));
            let flat = Vec3::new(d.x, 0.0, d.z);
            // (straight down it is a pipe, with a slit in it through which one can see them go by)
            let side = if flat.length() < 0.2 { Vec3::X } else { d.cross(Vec3::Y).normalize() };
            let back = side.cross(d).normalize_or(Vec3::Y);
            let back = if back.y > 0.0 || flat.length() < 0.2 { -back } else { back };
            let (h, r) = (13.0, 11.0);
            let at = |v: Vec3, x: f32, z: f32| (v + side * x + back * z).to_array();
            for (x0, z0, x1, z1) in [(-h, -r, -h, r * 0.4), (-h, r * 0.4, -h * 0.4, r), (-h * 0.4, r, h * 0.4, r), (h * 0.4, r, h, r * 0.4), (h, r * 0.4, h, -r)] {
                m.film([at(b, x0, z0), at(a, x0, z0), at(a, x1, z1), at(b, x1, z1)], if k.kuro { "bio_plate" } else { "cast_iron" }, W);
            }
            for q in LR {
                m.taper(at(a, q * h, -r), at(b, q * h, -r), [2.0, 2.0], [2.0, 2.0], 0.0, k.joint, W);
            }
        }
        // rings round it, like a windpipe
        let n = ((to - from) / 0.6).round().max(1.0) as usize;
        for i in 0..n {
            let s = from + (to - from) * (i as f32 + 0.5) / n as f32;
            let (p, d) = self.tx(s, o);
            let flat = Vec3::new(d.x, 0.0, d.z);
            let side = if flat.length() < 0.2 { Vec3::X } else { d.cross(Vec3::Y).normalize() };
            let back = side.cross(d).normalize_or(Vec3::Y);
            let back = if back.y > 0.0 || flat.length() < 0.2 { -back } else { back };
            let ring: Vec<[f32; 3]> = [(-14.6, -10.0), (-15.0, 3.0), (-8.0, 12.6), (0.0, 13.6), (8.0, 12.6), (15.0, 3.0), (14.6, -10.0)].iter().map(|(x, z)| (p + side * *x + back * *z).to_array()).collect();
            m.horn(&ring, &[1.2, 1.7, 1.9, 2.1, 1.9, 1.7, 1.2], 5, k.bone, k.tint);
        }
    }
}

/// What a rail can be hung from there: the ceiling over it, or the edge of a floor or a wall beside it.
fn held(c: &Canvas, at: Vec3) -> Option<Vec3> {
    let solid = |p: Vec3| { let s = c.get(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32); s != KEEP && s != AIR && full_opaque(s) };
    for y in 1..=5 {
        let p = at + Vec3::Y * y as f32;
        if solid(p) {
            return Some(Vec3::new(at.x, p.y.floor(), at.z));
        }
    }
    let mut best: Option<Vec3> = None;
    for d in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        for up in [0.0f32, 1.0, 2.0, 3.0, 4.0] {
            for l in 1..=4 {
                let p = at + d * l as f32 + Vec3::Y * up;
                if solid(p) {
                    // (to the face of it that looks this way)
                    let e = if d.x != 0.0 { Vec3::new(p.x.floor() + (d.x < 0.0) as i32 as f32, p.y, p.z) } else { Vec3::new(p.x, p.y, p.z.floor() + (d.z < 0.0) as i32 as f32) };
                    if best.is_none_or(|b| (b - at).length() > (e - at).length() + 0.01) {
                        best = Some(e);
                    }
                    break;
                }
            }
        }
    }
    best
}

/// What a track looks like when there is no house round it: for looking at.
pub fn sample(t: &Track, culture: u8, tier: u8) -> Vec<Quad> {
    t.drawn(&Canvas::new(1, 1, 1, 0), culture, tier, 5, &[]).iter().flat_map(|m| m.quads().into_iter().map(|q| Quad { p: q.p.map(|p| p + Vec3::from(m.at) * 32.0), ..q })).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It goes where it was told to, by corners that nobody is thrown off at, and one finds the way back from any place on it.
    #[test]
    fn it_goes_round_corners() {
        let t = Track::through(How::Rail, &[[2.0, 5.0, 2.0], [12.0, 5.0, 2.0], [12.0, 3.0, 12.0], [4.0, 1.0, 12.0]], 1.5, 0.4, false);
        assert!((t.at(0.0).0 - Vec3::new(2.0, 5.0, 2.0)).length() < 1e-4 && (t.at(1e9).0 - Vec3::new(4.0, 1.0, 12.0)).length() < 1e-4);
        assert!(t.long() > 25.0 && t.long() < 28.5, "{}", t.long());
        let mut was = t.at(0.0);
        let mut s = 0.0;
        while s < t.long() {
            let now = t.at(s);
            assert!((now.0 - was.0).length() < 0.051 && now.1.dot(was.1) > 0.80, "at {s}");
            let (back, off) = t.near(now.0);
            assert!((back - s).abs() < 0.02 && off < 1e-3, "{back} for {s}");
            was = now;
            s += 0.05;
        }
        let r = Track::through(How::Rail, &[[0.0, 4.0, 0.0], [10.0, 4.0, 0.0], [10.0, 4.0, 6.0], [0.0, 4.0, 6.0]], 1.5, 0.4, true);
        assert!((r.at(r.long() + 3.0).0 - r.at(3.0).0).length() < 1e-3 && (r.at(-1.0).0 - r.at(r.long() - 1.0).0).length() < 1e-3);
        assert!((r.pts[0] - r.pts[r.pts.len() - 1]).length() < 1e-4);
        assert!(!sample(&t, 2, 2).is_empty());
    }
}
