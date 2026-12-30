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
use crate::civ::canvas::KEEP; use crate::world::block::*; use crate::world::props::Prop; use glam::{Quat, Vec3}; use rustc_hash::FxHashMap; use std::f32::consts::TAU;
/// How a part moves. Axes: 0 across the front, 1 up, 2 from front to back, and three more for the same the
/// other way. Times are in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Spin { axis: u8, rate: f32 },
    Wind { axis: u8, rate: f32 },
    Swing { axis: u8, far: f32, every: f32, late: f32 },
    Slide { axis: u8, far: f32, every: f32, rest: f32, late: f32 },
    Hand { axis: u8, minutes: bool },
    Ring { axis: u8, r: f32, rate: f32, late: f32 },
    Belt { axis: u8, far: f32, every: f32, late: f32 },
}

#[derive(Clone, Debug)]
pub struct Mover {
    pub at: [f32; 3],
    pub motion: Motion,
    pub b: Vec<([i16; 3], State)>,
    pub props: Vec<Prop>,
    pub works: bool,
}

fn axis(a: u8) -> Vec3 {
    [Vec3::X, Vec3::Y, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y, Vec3::NEG_Z][a as usize % 6]
}

impl Mover {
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
        }
    }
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
}
