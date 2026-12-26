//! A chain, link by link.
//!
//! Many small steps to a frame and one stiff correction in each keep it from stretching or
//! ringing. Every joint falls, swings, drags along whatever it lies on, is pushed out of
//! walls, tables and people, and passes the pull on to its neighbours. How much the links
//! knock against each other on the way is counted, for whoever makes the noise.

use glam::{Mat3, Quat, Vec3};

/// Metres from one link to the next, and how thick the wire is.
pub const PITCH: f32 = 0.046;
pub const WIRE: f32 = 0.0062;
/// How far off a surface the middle of a link lies.
const FAT: f32 = 0.013;
const STEPS: usize = 12;
const G: Vec3 = Vec3::new(0.0, -9.81, 0.0);

/// Something round for the chain to lie against: a limb, a trunk, a head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub a: Vec3,
    pub b: Vec3,
    pub r: f32,
    /// how it is moving, so that what lies on it goes along
    pub vel: Vec3,
}

#[derive(Clone, Debug, Default)]
pub struct Links {
    /// joints between links, from the collar end to the hand end
    pub p: Vec<Vec3>,
    v: Vec<Vec3>,
    ends: [Vec3; 2],
    /// which way is up for the first link, kept from frame to frame so that nothing flips
    up: Vec3,
    /// how hard links have been knocking together, since last asked
    pub clatter: f32,
    /// share of its length the two ends are apart; more than one when it is pulled straight
    pub taut: f32,
    /// newtons in the first link, near enough
    pub pull: f32,
}

impl Links {
    pub fn new(a: Vec3, b: Vec3, len: f32) -> Links {
        let n = joints(len);
        // laid out with the slack hanging, rather than all in one place
        let slack = (len - (b - a).length()).max(0.0);
        let p: Vec<Vec3> = (0..=n).map(|i| { let k = i as f32 / n as f32; a.lerp(b, k) - Vec3::Y * slack * 0.45 * (std::f32::consts::PI * k).sin() }).collect();
        Links { v: vec![Vec3::ZERO; p.len()], p, ends: [a, b], up: Vec3::Y, ..Default::default() }
    }
    pub fn len(&self) -> usize {
        self.p.len().saturating_sub(1)
    }
    pub fn is_empty(&self) -> bool {
        self.p.len() < 2
    }

    /// Chain is paid out or hauled in at the far end, where the hand is.
    fn pay(&mut self, len: f32) {
        let n = joints(len);
        while self.len() < n {
            let k = self.len();
            let (p, v) = (self.p[k], self.v[k]);
            self.p.insert(k, p + Vec3::NEG_Y * 0.004);
            self.v.insert(k, v);
        }
        while self.len() > n {
            let k = self.len() - 1;
            self.p.remove(k);
            self.v.remove(k);
        }
    }

    /// One frame. `a` is always made fast; the far end is loose when `b` is nothing. `boxes` are whatever is solid
    /// near by: x0 y0 z0 x1 y1 z1.
    pub fn step(&mut self, dt: f32, a: Vec3, b: Option<Vec3>, len: f32, boxes: &[[f32; 6]], rounds: &[Round], wind: Vec3) {
        if self.is_empty() || !a.is_finite() || b.is_some_and(|b| !b.is_finite()) {
            return;
        }
        let dt = dt.clamp(1e-4, 0.05);
        // set down somewhere else altogether
        if (a - self.ends[0]).length() > 4.0 || b.is_some_and(|b| (b - self.ends[1]).length() > 4.0) {
            let clatter = self.clatter;
            *self = Links::new(a, b.unwrap_or(a - Vec3::Y * len * 0.5), len);
            self.clatter = clatter;
        }
        self.pay(len);
        let n = self.len();
        let from = self.ends;
        let to = [a, b.unwrap_or(self.p[n])];
        let apart = b.map_or(0.0, |b| (b - a).length());
        self.taut = apart / len.max(0.1);
        // the two who hold it decide how far apart they are. If that is too far, every link
        // gives a hair rather than one of them breaking
        let pitch = PITCH * (apart / (n as f32 * PITCH)).max(1.0);
        let tight = if b.is_some() { ((self.taut - 0.995) / 0.03).clamp(0.0, 1.0) } else { 0.0 };
        let h = dt / STEPS as f32;
        // whatever is near enough to matter to each joint this frame
        let near: Vec<[u16; 6]> = self
            .p
            .iter()
            .zip(&self.v)
            .map(|(p, v)| {
                let m = 0.06 + v.length() * dt;
                let mut out = [u16::MAX; 6];
                let mut k = 0;
                for (i, q) in boxes.iter().enumerate() {
                    if p.x > q[0] - m && p.x < q[3] + m && p.y > q[1] - m && p.y < q[4] + m && p.z > q[2] - m && p.z < q[5] + m {
                        out[k] = i as u16;
                        k += 1;
                        if k == 6 {
                            break;
                        }
                    }
                }
                out
            })
            .collect();
        let drag = (-h * 0.55).exp();
        let mut was = self.p.clone();
        let mut knock = 0.0;
        for s in 0..STEPS {
            let k = (s + 1) as f32 / STEPS as f32;
            let (pa, pb) = (from[0].lerp(to[0], k), from[1].lerp(to[1], k));
            was.copy_from_slice(&self.p);
            for i in 1..=n {
                self.v[i] = (self.v[i] + G * h + (wind * 0.25 - self.v[i] * 0.02) * h) * drag;
                self.p[i] += self.v[i] * h;
            }
            self.p[0] = pa;
            let free = b.is_none();
            if !free {
                self.p[n] = pb;
            }
            if tight > 0.0 {
                // pulled hard, the slack is drawn out of all of it at once
                for i in 1..n {
                    let line = pa.lerp(pb, i as f32 / n as f32);
                    self.p[i] = self.p[i].lerp(line, tight * 0.35);
                }
            }
            // the pull runs down the chain from one end and back from the other
            for sweep in 0..4 {
                for j in 0..n {
                    let i = if sweep % 2 == 0 { j } else { n - 1 - j };
                    let d = self.p[i + 1] - self.p[i];
                    let l = d.length();
                    // links slide in one another: slack is free, stretch is not
                    let goal = if l > pitch { pitch } else if l < pitch * 0.42 { pitch * 0.42 } else { continue };
                    let e = if l > 1e-6 { d * ((l - goal) / l) } else { Vec3::Y * -goal };
                    let (wa, wb) = ((i != 0) as u8 as f32, (i + 1 != n || free) as u8 as f32);
                    let w = wa + wb;
                    if w > 0.0 {
                        self.p[i] += e * (wa / w);
                        self.p[i + 1] -= e * (wb / w);
                    }
                }
            }
            for i in 1..=n {
                if i == n && !free {
                    continue;
                }
                let mut p = self.p[i];
                for q in near[i].iter().take_while(|q| **q != u16::MAX) {
                    let q = &boxes[*q as usize];
                    let lo = Vec3::new(q[0], q[1], q[2]) - FAT;
                    let hi = Vec3::new(q[3], q[4], q[5]) + FAT;
                    if p.cmpgt(lo).all() && p.cmplt(hi).all() {
                        // out by the nearest face, tops preferred: that is where things lie
                        let out = [(p.x - lo.x, Vec3::NEG_X), (hi.x - p.x, Vec3::X), ((hi.y - p.y) * 0.8, Vec3::Y), (p.y - lo.y, Vec3::NEG_Y), (p.z - lo.z, Vec3::NEG_Z), (hi.z - p.z, Vec3::Z)];
                        let (depth, nrm) = out.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, Vec3::Y));
                        let depth = if nrm == Vec3::Y { depth / 0.8 } else { depth };
                        knock += (depth / h * 0.02).min(0.5) * (depth > 0.0012) as u8 as f32;
                        p += nrm * depth;
                        // iron drags on stone
                        let slide = p - was[i];
                        let along = slide - nrm * slide.dot(nrm);
                        let l = along.length();
                        if l > 1e-7 {
                            p -= along * (0.55 * depth / l).min(1.0);
                        }
                    }
                }
                for c in rounds {
                    let ab = c.b - c.a;
                    let k = ((p - c.a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                    let d = p - (c.a + ab * k);
                    let l = d.length();
                    let r = c.r + FAT;
                    if l < r && l > 1e-6 {
                        let nrm = d / l;
                        p += nrm * (r - l);
                        // cloth holds a chain better than stone does, and carries it along
                        let slide = p - was[i] - c.vel * h;
                        let along = slide - nrm * slide.dot(nrm);
                        let l2 = along.length();
                        if l2 > 1e-7 {
                            p -= along * (0.7 * (r - l) / l2).min(1.0);
                        }
                    }
                }
                self.p[i] = p;
            }
            for i in 0..=n {
                let v = (self.p[i] - was[i]) / h;
                // a link caught between two others gives up what it cannot do
                self.v[i] = v.clamp_length_max(26.0);
            }
        }
        // iron on iron: neighbours moving at odds with one another
        for i in 1..n {
            let j = (self.v[i + 1] - self.v[i] * 2.0 + self.v[i - 1]).length();
            knock += (j - 0.28).max(0.0) * 0.040;
        }
        self.clatter += knock * dt * 12.0;
        self.ends = to;
        let hang = self.p.iter().take(n.min(40)).map(|p| (a.y - p.y).max(0.0)).sum::<f32>() * 0.05;
        self.pull = hang + if self.taut > 0.985 { (self.taut - 0.985) * 4000.0 } else { 0.0 };
    }

    /// Where each link is and how it is turned: long side along Z, every other one on edge.
    pub fn poses(&mut self) -> Vec<(Vec3, Quat)> {
        let n = self.len();
        let mut out = Vec::with_capacity(n);
        let mut up = self.up;
        let mut last = (self.p[1] - self.p[0]).normalize_or(Vec3::NEG_Y);
        for i in 0..n {
            let d = (self.p[i + 1] - self.p[i]).normalize_or(last);
            // carried along from the one before without any twist of its own
            up = Quat::from_rotation_arc(last, d) * up;
            up -= d * up.dot(d);
            // hanging dead straight, "up" is hardly across it at all, and what is left of it is mostly error
            up = if up.length_squared() < 1e-4 { d.any_orthonormal_vector() } else { up.normalize() };
            up = (up - d * up.dot(d)).normalize();
            if i == 0 {
                self.up = up;
            }
            last = d;
            let side = if i % 2 == 0 { up } else { up.cross(d).normalize() };
            let x = side.cross(d).normalize();
            out.push(((self.p[i] + self.p[i + 1]) * 0.5, Quat::from_mat3(&Mat3::from_cols(x, side, d)).normalize()));
        }
        out
    }
    /// How much noise it has made, and back to silence.
    pub fn rattle(&mut self) -> f32 {
        std::mem::take(&mut self.clatter)
    }
}

fn joints(len: f32) -> usize {
    ((len / PITCH).round() as usize).clamp(3, 140)
}

/// One link: a ring of wire drawn out long, as points, normals and triangles. Along Z.
pub fn ring(sides: usize, round: usize) -> (Vec<Vec3>, Vec<Vec3>, Vec<i32>) {
    let (half, r) = (PITCH * 0.5, 0.0118f32);
    // the middle of the wire: two straights and two half circles
    let mut path: Vec<(Vec3, Vec3)> = vec![];
    for (z, turn) in [(half, 0.0f32), (-half, std::f32::consts::PI)] {
        for i in 0..=round {
            let a = turn + std::f32::consts::PI * i as f32 / round as f32;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            path.push((Vec3::new(0.0, 0.0, z) + out * r, out));
        }
    }
    let (mut p, mut n, mut t) = (vec![], vec![], vec![]);
    let m = path.len();
    for (c, out) in &path {
        for k in 0..sides {
            let a = std::f32::consts::TAU * k as f32 / sides as f32;
            let q = *out * a.cos() + Vec3::Y * a.sin();
            p.push(*c + q * WIRE);
            n.push(q);
        }
    }
    for i in 0..m {
        for k in 0..sides {
            let at = |i: usize, k: usize| ((i % m) * sides + k % sides) as i32;
            t.extend([at(i, k), at(i, k + 1), at(i + 1, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)]);
        }
    }
    (p, n, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn long(c: &Links) -> f32 {
        c.p.windows(2).map(|w| (w[1] - w[0]).length()).sum()
    }

    /// Hung between two hooks it makes the curve a chain makes, and does not stretch.
    #[test]
    fn hangs_as_a_chain_hangs() {
        let (a, b) = (Vec3::new(0.0, 3.0, 0.0), Vec3::new(2.0, 3.0, 0.0));
        let mut c = Links::new(a, b, 3.4);
        for _ in 0..900 {
            c.step(1.0 / 60.0, a, Some(b), 3.4, &[], &[], Vec3::ZERO);
        }
        assert!((long(&c) / 3.4 - 1.0).abs() < 0.02, "{} m of a 3.4 m chain", long(&c));
        let low = c.p.iter().map(|p| p.y).fold(9.0, f32::min);
        // a catenary of 3.4 m over a gap of 2 m sags 1.23 m
        assert!((3.0 - low - 1.23).abs() < 0.08, "sags {}", 3.0 - low);
        assert!((c.p[c.len() / 2].x - 1.0).abs() < 0.05);
        assert!(c.v.iter().all(|v| v.length() < 0.25), "never comes to rest");
        c.rattle();
        for _ in 0..60 {
            c.step(1.0 / 60.0, a, Some(b), 3.4, &[], &[], Vec3::ZERO);
        }
        assert!(c.rattle() < 0.02, "a chain at rest is quiet");
    }

    /// Every link always has a proper way round: hanging dead straight, doubled back on itself,
    /// with its ends in one place, or set down on the other side of the world.
    #[test]
    fn no_link_is_ever_nowhere() {
        let at = Vec3::new(1041.3, 71.2, -2210.7);
        let sound = |c: &mut Links| c.poses().iter().all(|(p, q)| p.is_finite() && (q.length() - 1.0).abs() < 1e-4);
        for k in 0..60 {
            // all but straight down, each time a hair further off
            let lean = Vec3::new(10f32.powf(-7.0 + k as f32 * 0.12), 0.0, 0.0);
            let mut c = Links::new(at, at - Vec3::Y * 0.8 + lean, 0.8);
            assert!(sound(&mut c), "leaning by {}", lean.x);
            c.step(1.0 / 60.0, at, Some(at - Vec3::Y * 0.8 + lean), 0.8, &[], &[], Vec3::ZERO);
            assert!(sound(&mut c), "leaning by {}, let go", lean.x);
        }
        let mut c = Links::new(at, at, 0.2);
        for i in 0..240 {
            let far = if i == 90 { Vec3::splat(300.0) } else { Vec3::ZERO };
            let len = 0.2 + (i as f32 * 0.13).sin().abs() * 1.4;
            c.step(if i % 7 == 0 { 0.4 } else { 0.016 }, at + far, Some(at + far), len, &[], &[Round { a: at, b: at, r: 0.1, vel: Vec3::ZERO }], Vec3::X);
            assert!(sound(&mut c), "at {i}");
        }
    }

    /// Dragged over a step and round a post it stays out of both, and says so.
    #[test]
    fn lies_on_things_and_goes_round_them() {
        let floor = [-9.0, -1.0, -9.0, 9.0, 0.0, 9.0];
        let step = [0.5, 0.0, -9.0, 9.0, 0.5, 9.0];
        let post = Round { a: Vec3::new(-0.6, 0.0, 0.0), b: Vec3::new(-0.6, 2.0, 0.0), r: 0.12, vel: Vec3::ZERO };
        let (mut a, b) = (Vec3::new(-1.5, 1.0, 0.3), Vec3::new(1.2, 1.3, 0.0));
        let mut c = Links::new(a, b, 3.4);
        let mut noise = 0.0;
        for i in 0..400 {
            a.z = 0.3 - (i as f32 * 0.02).sin() * 1.2;
            c.step(1.0 / 60.0, a, Some(b), 3.4, &[floor, step], &[post], Vec3::ZERO);
            noise += c.rattle();
            if i > 30 {
                for p in &c.p[1..c.len()] {
                    assert!(p.is_finite() && p.y > -0.02, "through the floor at {p}");
                    assert!(!(p.x > 0.52 && p.y < 0.47), "inside the step at {p}");
                    assert!((p.x + 0.6).hypot(p.z) > 0.10 || p.y > 2.0, "through the post at {p}");
                }
            }
        }
        eprintln!("dragged about for seven seconds: noise {noise:.2}");
        assert!(noise > 0.2, "not a sound: {noise}");
        assert!(long(&c) < 3.4 * 1.03, "{} m of a 3.4 m chain", long(&c));
    }

    /// Pulled further than it is long it goes straight; let go at one end it falls down.
    #[test]
    fn taut_and_loose() {
        let a = Vec3::new(0.0, 2.0, 0.0);
        let mut c = Links::new(a, Vec3::new(1.0, 2.0, 0.0), 2.0);
        for i in 0..200 {
            let b = Vec3::new(1.0 + (i as f32 * 0.02).min(1.1), 2.0, 0.0);
            c.step(1.0 / 60.0, a, Some(b), 2.0, &[], &[], Vec3::ZERO);
        }
        assert!(c.taut > 1.04 && c.pull > 100.0);
        let sag = c.p.iter().map(|p| (p.y - 2.0).abs()).fold(0.0, f32::max);
        assert!(sag < 0.05, "it ought to be straight as a rod, and sags {sag}");
        let floor = [-9.0, -1.0, -9.0, 9.0, 0.0, 9.0];
        for _ in 0..240 {
            c.step(1.0 / 60.0, a, None, 2.0, &[floor], &[], Vec3::ZERO);
        }
        let end = c.p[c.len()];
        assert!(end.y < 0.12 && (end.x - a.x).abs() < 0.5, "the loose end is at {end}");
        // hauled in and paid out, it is as long as it is told to be
        for (len, _) in [(1.1, 0), (3.0, 1)] {
            for _ in 0..90 {
                c.step(1.0 / 60.0, a, Some(Vec3::new(0.8, 1.6, 0.0)), len, &[floor], &[], Vec3::ZERO);
            }
            assert!((c.len() as f32 * PITCH - len).abs() < PITCH && long(&c) < len * 1.05);
        }
        let v = c.poses();
        assert_eq!(v.len(), c.len());
        for w in v.windows(2) {
            // each stands on edge to the next
            let (x, y) = (w[0].1 * Vec3::Y, w[1].1 * Vec3::Y);
            assert!(x.dot(y).abs() < 0.75, "two links lie flat together");
        }
    }

    #[test]
    fn quick_enough_for_every_frame() {
        let a = Vec3::new(0.0, 1.0, 0.0);
        let mut c = Links::new(a, Vec3::new(2.0, 1.4, 0.0), 3.4);
        let boxes: Vec<[f32; 6]> = (0..120).map(|i| { let (x, z) = ((i % 12) as f32 - 4.0, (i / 12) as f32 - 4.0); [x, -1.0, z, x + 1.0, 0.0, z + 1.0] }).collect();
        let rounds = [Round { a: Vec3::ZERO, b: Vec3::Y, r: 0.2, vel: Vec3::ZERO }; 12];
        let t = std::time::Instant::now();
        for i in 0..120 {
            c.step(1.0 / 60.0, a + Vec3::X * (i as f32 * 0.1).sin(), Some(Vec3::new(2.0, 1.4, 0.0)), 3.4, &boxes, &rounds, Vec3::ZERO);
        }
        let ms = t.elapsed().as_secs_f32() * 1e3 / 120.0;
        eprintln!("{ms:.3} ms a frame");
        assert!(ms < 6.0, "{ms} ms a frame, unoptimised");
        let (p, n, t) = ring(6, 5);
        assert!(p.len() == n.len() && t.iter().all(|i| (*i as usize) < p.len()) && t.len() == p.len() * 6);
    }
}
