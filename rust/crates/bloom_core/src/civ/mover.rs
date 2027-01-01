//! Parts of a building that move: wheels, gears, pendulums, the hands of clocks, lifts and gondolas.
//!
//! They are made of the same blocks as the rest of it, drawn round a still point, and carry on by
//! themselves: `pose` says where one is at a moment, and nothing else has to be remembered. Whoever plays
//! can push against them and ride on them (`solids`). People know nothing of them, so they are kept
//! out of their way: overhead, in a pit, behind a rail.

use super::canvas::KEEP;
use crate::world::block::*;
use crate::world::props::{self, Prop, Quad};
use glam::{Quat, Vec2, Vec3};
use rustc_hash::FxHashMap;
use std::f32::consts::TAU;

/// How a part moves. Axes: 0 across the front, 1 up, 2 from front to back, and three more for the same the
/// other way. Times are in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// Round and round: turns a second.
    Spin { axis: u8, rate: f32 },
    /// The same, driven by the wind: turns a second in a fresh breeze.
    Wind { axis: u8, rate: f32 },
    /// To and fro about an axis: how far each way in radians, how long there and back, how late it began.
    Swing { axis: u8, far: f32, every: f32, late: f32 },
    /// Along an axis and back: how far, how long, what share of the time it rests at each end.
    Slide { axis: u8, far: f32, every: f32, rest: f32, late: f32 },
    /// The hand of a clock.
    Hand { axis: u8, minutes: bool },
    /// Carried round something without ever tipping: the radius, turns a second, where on the ring it began.
    Ring { axis: u8, r: f32, rate: f32, late: f32 },
    /// Along an axis, and then again from the beginning: how far, how long that takes, what share of the way it had
    /// gone at first. Where it sets out and where it arrives had better be out of sight.
    Belt { axis: u8, far: f32, every: f32, late: f32 },
    /// Along a line that has been laid somewhere else, round its bends, stopping on the way (`civ::trains`): which, how far behind the front of the train, and how late.
    Track { path: u32, back: f32, late: f32 },
}

#[derive(Clone, Debug)]
pub struct Mover {
    /// the still point, in the building's own blocks
    pub at: [f32; 3],
    pub motion: Motion,
    /// blocks, counted from the one the still point is in
    pub b: Vec<([i16; 3], State)>,
    /// furniture that goes along, measured from the still point
    pub props: Vec<Prop>,
    /// stops when nobody is at work here
    pub works: bool,
}

fn axis(a: u8) -> Vec3 {
    [Vec3::X, Vec3::Y, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y, Vec3::NEG_Z][a as usize % 6]
}

impl Mover {
    /// Where it is at a moment, from its still point, and how it is turned.
    pub fn pose(&self, t: f32, wind: f32, hour: f32) -> (Vec3, Quat) {
        let ease = |k: f32| k * k * (3.0 - 2.0 * k);
        match self.motion {
            Motion::Spin { axis: a, rate } => (Vec3::ZERO, Quat::from_axis_angle(axis(a), (t * rate).fract() * TAU)),
            Motion::Wind { axis: a, rate } => (Vec3::ZERO, Quat::from_axis_angle(axis(a), (t * rate * (0.35 + wind * 0.13).min(2.4)).fract() * TAU)),
            Motion::Swing { axis: a, far, every, late } => (Vec3::ZERO, Quat::from_axis_angle(axis(a), ((t / every + late).fract() * TAU).sin() * far)),
            Motion::Slide { axis: a, far, every, rest, late } => {
                let k = (t / every + late).fract() * 2.0;
                let k = if k < 1.0 { k } else { 2.0 - k };
                (axis(a) * far * ease(((k - rest) / (1.0 - 2.0 * rest).max(0.01)).clamp(0.0, 1.0)), Quat::IDENTITY)
            }
            Motion::Hand { axis: a, minutes } => {
                let k = if minutes { hour.fract() } else { (hour / 12.0).fract() };
                (Vec3::ZERO, Quat::from_axis_angle(axis(a), k * TAU))
            }
            Motion::Ring { axis: a, r, rate, late } => {
                let k = (t * rate + late).fract() * TAU;
                (match a % 3 { 0 => Vec3::new(0.0, k.cos() * r, k.sin() * r), 1 => Vec3::new(k.sin() * r, 0.0, k.cos() * r), _ => Vec3::new(-k.sin() * r, k.cos() * r, 0.0) }, Quat::IDENTITY)
            }
            Motion::Belt { axis: a, far, every, late } => (axis(a) * far * (t / every + late).rem_euclid(1.0), Quat::IDENTITY),
            Motion::Track { path, back, late } => super::trains::course(path).map_or((Vec3::ZERO, Quat::IDENTITY), |c| c.car(t + late, back)),
        }
    }
    /// How far any of it gets from the still point.
    pub fn reach(&self) -> f32 {
        let own = self.b.iter().map(|(p, _)| Vec3::from(p.map(|v| v as f32)).length() + 1.0).fold(0.5, f32::max);
        own + match self.motion { Motion::Slide { far, .. } | Motion::Belt { far, .. } => far.abs(), Motion::Ring { r, .. } => r, Motion::Track { path, .. } => super::trains::course(path).map_or(0.0, |c| c.reach()), _ => 0.0 }
    }
    /// What there is of it to push against and to stand on, in blocks round its still point.
    pub fn solids(&self) -> Vec<[f32; 6]> {
        let has: FxHashMap<[i16; 3], State> = self.b.iter().copied().collect();
        let off = Vec3::from(self.at.map(|v| v.floor() - v));
        let (mut out, mut bx) = (vec![], vec![]);
        for (p, s) in self.b.iter().filter(|b| b.1 != KEEP && !passable(b.1)) {
            let base = Vec3::from(p.map(|v| v as f32)) + off;
            let get = |a: [i16; 3]| has.get(&[p[0] + a[0], p[1] + a[1], p[2] + a[2]]).copied().unwrap_or(AIR);
            boxes(*s, joined(*s, &get), &mut bx);
            out.extend(bx.iter().map(|b| [b[0] + base.x, b[1] + base.y, b[2] + base.z, b[3] + base.x, b[4] + base.y, b[5] + base.z]));
        }
        for q in self.props.iter().filter(|q| q.def().solid) {
            let [w, h, d] = q.def().size.map(|v| v / 32.0);
            let (s, c) = q.yaw.sin_cos();
            let (x, z) = ((w * c.abs() + d * s.abs()) * 0.5, (w * s.abs() + d * c.abs()) * 0.5);
            out.push([q.pos[0] - x, q.pos[1], q.pos[2] - z, q.pos[0] + x, q.pos[1] + h, q.pos[2] + z]);
        }
        out
    }
    /// What it looks like, in texels round its still point.
    pub fn quads(&self) -> Vec<Quad> {
        let has: FxHashMap<[i16; 3], State> = self.b.iter().copied().collect();
        let off = Vec3::from(self.at.map(|v| v.floor() - v));
        let mut out = vec![];
        let mut bx = vec![];
        for (p, s) in &self.b {
            if *s == KEEP || *s == AIR {
                continue;
            }
            let base = Vec3::from(p.map(|v| v as f32)) + off;
            let get = |a: [i16; 3]| has.get(&[p[0] + a[0], p[1] + a[1], p[2] + a[2]]).copied().unwrap_or(AIR);
            block(*s, base, &get, &mut bx, &mut out);
        }
        for q in &self.props {
            let turn = Quat::from_rotation_y(q.yaw);
            let at = Vec3::from(q.pos);
            out.extend(props::model(q.kind, q.culture, q.tier, q.seed, q.fill).into_iter().map(|mut v| {
                v.p = v.p.map(|p| at * 32.0 + turn * p);
                v.n = turn * v.n;
                v
            }));
        }
        out
    }
}

/// Which way a stair turns a corner, and which of its neighbours a fence, a wall or a pane holds on to.
fn joined(s: State, get: &impl Fn([i16; 3]) -> State) -> u8 {
    let m = meta(s) & 31;
    let near = |d: usize| get([DIR[d].0 as i16, 0, DIR[d].1 as i16]);
    if !matches!(fast()[id(s) as usize].kind, Kind::Mat | Kind::Glass) {
        0
    } else if (shape::STAIR..shape::PANEL).contains(&m) {
        stair_form(s, near)
    } else if matches!(m, shape::WALL | shape::FENCE | shape::PANE) {
        (0..4).fold(0u8, |a, d| a | (joins(s, near(d)) as u8) << d)
    } else {
        0
    }
}

/// One block of it, with the faces that lie against its fellows left out.
fn block(s: State, base: Vec3, get: &impl Fn([i16; 3]) -> State, bx: &mut Vec<[f32; 6]>, out: &mut Vec<Quad>) {
    let q = &fast()[id(s) as usize];
    let tint = if q.flags & f::GRASS != 0 { [122, 168, 74] } else if q.flags & f::FOLIAGE != 0 { [104, 150, 66] } else { [255; 3] };
    let flags = if q.flags & f::GLOW != 0 { props::Q_GLOW } else { 0 } | if q.flags & f::CUT != 0 { props::Q_CUT } else if matches!(q.kind, Kind::Glass | Kind::Liquid) { props::Q_BLEND } else { 0 };
    if matches!(q.kind, Kind::Plant | Kind::Crop) {
        for (a, b) in [(Vec3::new(0.05, 0.0, 0.05), Vec3::new(0.95, 0.0, 0.95)), (Vec3::new(0.95, 0.0, 0.05), Vec3::new(0.05, 0.0, 0.95))] {
            let n = (b - a).cross(Vec3::Y).normalize();
            let (a, b) = (base + a, base + b);
            out.push(Quad { p: [a + Vec3::Y, a, b, b + Vec3::Y].map(|p| p * 32.0), n, uv: [Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X], layer: q.layers[1], tint, flags: props::Q_CUT });
        }
        return;
    }
    if matches!(q.kind, Kind::Model | Kind::Vine) {
        return;
    }
    boxes(s, joined(s, get), bx);
    for b in bx.iter() {
        let (lo, hi) = (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
        for (ax, up) in [(0, false), (0, true), (1, false), (1, true), (2, false), (2, true)] {
            let edge = if up { hi[ax] >= 0.999 } else { lo[ax] <= 0.001 };
            let mut to = [0i16; 3];
            to[ax] = if up { 1 } else { -1 };
            let by = get(to);
            if edge && (full_opaque(by) || q.kind == Kind::Glass && by == s) {
                continue;
            }
            let k = if up { hi[ax] } else { lo[ax] };
            // corners as they are seen from outside: top left, bottom left, bottom right, top right
            let (c, uv): ([Vec3; 4], fn(Vec3, bool) -> Vec2) = match (ax, up) {
                (0, true) => ([Vec3::new(k, hi.y, hi.z), Vec3::new(k, lo.y, hi.z), Vec3::new(k, lo.y, lo.z), Vec3::new(k, hi.y, lo.z)], |p, _| Vec2::new(1.0 - p.z, 1.0 - p.y)),
                (0, false) => ([Vec3::new(k, hi.y, lo.z), Vec3::new(k, lo.y, lo.z), Vec3::new(k, lo.y, hi.z), Vec3::new(k, hi.y, hi.z)], |p, _| Vec2::new(p.z, 1.0 - p.y)),
                (2, true) => ([Vec3::new(lo.x, hi.y, k), Vec3::new(lo.x, lo.y, k), Vec3::new(hi.x, lo.y, k), Vec3::new(hi.x, hi.y, k)], |p, _| Vec2::new(p.x, 1.0 - p.y)),
                (2, false) => ([Vec3::new(hi.x, hi.y, k), Vec3::new(hi.x, lo.y, k), Vec3::new(lo.x, lo.y, k), Vec3::new(lo.x, hi.y, k)], |p, _| Vec2::new(1.0 - p.x, 1.0 - p.y)),
                (_, true) => ([Vec3::new(lo.x, k, lo.z), Vec3::new(lo.x, k, hi.z), Vec3::new(hi.x, k, hi.z), Vec3::new(hi.x, k, lo.z)], |p, _| Vec2::new(p.x, p.z)),
                _ => ([Vec3::new(lo.x, k, hi.z), Vec3::new(lo.x, k, lo.z), Vec3::new(hi.x, k, lo.z), Vec3::new(hi.x, k, hi.z)], |p, _| Vec2::new(p.x, 1.0 - p.z)),
            };
            let mut n = Vec3::ZERO;
            n[ax] = if up { 1.0 } else { -1.0 };
            let layer = q.layers[match (ax, up) { (1, true) => 0, (1, false) => 2, _ => 1 }];
            out.push(Quad { p: c.map(|p| (base + p) * 32.0), n, uv: c.map(|p| uv(p, up)), layer, tint, flags });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_part_turns_about_its_still_point() {
        let mut m = Mover { at: [4.5, 9.5, 2.5], motion: Motion::Spin { axis: 2, rate: 0.25 }, b: vec![([0, 0, 0], OAK), ([1, 0, 0], OAK)], props: vec![], works: false };
        // two blocks side by side show ten faces between them, wound so that they face outward
        let q = m.quads();
        assert_eq!(q.len(), 10);
        for v in &q {
            let n = (v.p[1] - v.p[0]).cross(v.p[2] - v.p[1]);
            assert!(n.dot(v.n) > 0.0, "{v:?}");
        }
        let (_, r) = m.pose(1.0, 0.0, 0.0);
        assert!((r * Vec3::X - Vec3::Y).length() < 1e-4);
        // what hangs from a ring keeps its feet down, and never leaves it
        m.motion = Motion::Ring { axis: 2, r: 5.0, rate: 0.1, late: 0.3 };
        for k in 0..40 {
            let (p, r) = m.pose(k as f32 * 0.7, 0.0, 0.0);
            assert!((p.length() - 5.0).abs() < 1e-3 && r == Quat::IDENTITY);
        }
        // and a lift stays between its two landings
        m.motion = Motion::Slide { axis: 1, far: 8.0, every: 20.0, rest: 0.2, late: 0.0 };
        let ys: Vec<f32> = (0..200).map(|k| m.pose(k as f32 * 0.1, 0.0, 0.0).0.y).collect();
        assert!(ys.iter().all(|y| (0.0..=8.0).contains(y)) && ys.contains(&8.0) && ys.contains(&0.0));
        // what goes along a belt goes one way only, and turns up again where it began
        m.motion = Motion::Belt { axis: 3, far: 12.0, every: 24.0, late: 0.5 };
        let xs: Vec<f32> = (0..960).map(|k| m.pose(k as f32 * 0.1, 0.0, 0.0).0.x).collect();
        assert!(xs.iter().all(|x| (-12.0..=0.0).contains(x)) && xs.windows(2).filter(|w| w[1] > w[0]).count() == 4, "it is seen to go back");
        assert!(m.reach() > 12.0);
    }
}
