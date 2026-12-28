//! What flies about: sparks, steam, drops of oil, drops of iron. Each is somewhere for a moment by a rule and nothing else, so that a picture of
//! any moment can be made without the ones before it.

use crate::dice::{at, stir};
use crate::draw::Mote;
use crate::kit::across;
use crate::rig::Spot;
use crate::score::{Emit, Fx, Score};
use glam::Vec3;

/// How a kind of thing flies.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    /// how many of them a second
    pub rate: f32,
    /// how fast they set out, least and most, and how wide the cone is (0 a line, 1 half a sphere)
    pub fast: [f32; 2],
    pub wide: f32,
    /// what pulls them down (metres a second, a second; steam rises), and how soon the air has stopped them
    pub fall: f32,
    pub drag: f32,
    pub life: [f32; 2],
    /// how large at first and at last
    pub size: [f32; 2],
    /// its colour at first and at last; above one it shines
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// how solid it is
    pub solid: f32,
    /// how long a streak it draws, in seconds of its way
    pub streak: f32,
}
impl Fx {
    pub const fn flight(self) -> Flight {
        const F: Flight = Flight { rate: 60.0, fast: [1.0, 3.0], wide: 0.3, fall: 9.8, drag: 0.6, life: [0.3, 0.8], size: [0.012, 0.006], from: [3.2, 2.0, 0.7], to: [1.4, 0.3, 0.04], solid: 1.0, streak: 0.030 };
        match self {
            Fx::Sparks => Flight { rate: 130.0, fast: [2.5, 6.5], wide: 0.20, life: [0.25, 0.75], ..F },
            Fx::Arc => Flight { rate: 90.0, fast: [1.0, 4.0], wide: 0.9, life: [0.12, 0.5], from: [2.4, 3.0, 4.2], to: [2.0, 0.9, 0.2], ..F },
            Fx::Slag => Flight { rate: 40.0, fast: [0.6, 3.2], wide: 0.7, life: [0.6, 1.4], size: [0.024, 0.014], streak: 0.018, ..F },
            Fx::Steam => Flight { rate: 34.0, fast: [1.2, 3.4], wide: 0.22, fall: -0.7, drag: 2.6, life: [0.7, 1.7], size: [0.07, 0.42], from: [0.44, 0.40, 0.37], to: [0.13, 0.11, 0.10], solid: 0.30, streak: 0.0 },
            Fx::Smoke => Flight { rate: 16.0, fast: [0.3, 0.9], wide: 0.35, fall: -0.9, drag: 1.0, life: [1.6, 3.4], size: [0.12, 0.62], from: [0.05, 0.045, 0.042], to: [0.022, 0.02, 0.02], solid: 0.42, streak: 0.0 },
            Fx::Fire => Flight { rate: 80.0, fast: [1.0, 2.4], wide: 0.16, fall: -3.0, drag: 1.4, life: [0.18, 0.5], size: [0.10, 0.02], from: [2.6, 1.5, 0.4], to: [1.3, 0.22, 0.02], solid: 0.8, streak: 0.0 },
            Fx::Embers => Flight { rate: 18.0, fast: [0.3, 1.4], wide: 0.8, fall: -0.8, drag: 0.8, life: [1.2, 3.0], size: [0.014, 0.006], streak: 0.016, ..F },
            Fx::Oil => Flight { rate: 26.0, fast: [0.1, 0.9], wide: 0.35, drag: 0.1, life: [0.5, 1.0], size: [0.022, 0.016], from: [0.014, 0.012, 0.013], to: [0.010, 0.009, 0.010], solid: 1.0, streak: 0.024, ..F },
            Fx::Gush => Flight { rate: 150.0, fast: [1.4, 4.0], wide: 0.26, drag: 0.2, life: [0.4, 0.9], size: [0.034, 0.02], from: [0.018, 0.014, 0.014], to: [0.012, 0.010, 0.010], solid: 1.0, streak: 0.026, ..F },
            Fx::Coolant => Flight { rate: 60.0, fast: [0.6, 2.2], wide: 0.24, drag: 0.2, life: [0.4, 0.9], size: [0.022, 0.014], from: [0.34, 0.62, 0.58], to: [0.20, 0.36, 0.34], solid: 0.9, streak: 0.024, ..F },
            Fx::Shards => Flight { rate: 46.0, fast: [1.0, 4.4], wide: 0.7, drag: 0.2, life: [0.5, 1.1], size: [0.022, 0.018], from: [0.42, 0.40, 0.38], to: [0.24, 0.22, 0.21], solid: 1.0, streak: 0.0, ..F },
            Fx::Dust => Flight { rate: 24.0, fast: [0.3, 1.4], wide: 0.9, fall: 0.3, drag: 2.0, life: [0.7, 1.9], size: [0.05, 0.34], from: [0.13, 0.09, 0.06], to: [0.06, 0.045, 0.035], solid: 0.30, streak: 0.0 },
            Fx::Pour => Flight { rate: 170.0, fast: [0.7, 1.0], wide: 0.03, drag: 0.0, life: [0.5, 0.9], size: [0.050, 0.040], from: [3.6, 2.3, 0.7], to: [3.0, 1.1, 0.12], solid: 1.0, streak: 0.030, ..F },
            Fx::Water => Flight { rate: 110.0, fast: [1.6, 4.0], wide: 0.18, drag: 0.4, life: [0.3, 0.8], size: [0.020, 0.014], from: [0.32, 0.38, 0.42], to: [0.18, 0.22, 0.25], solid: 0.5, streak: 0.028, ..F },
            Fx::Crackle => Flight { rate: 40.0, fast: [0.2, 0.8], wide: 1.0, fall: 0.0, drag: 2.0, life: [0.05, 0.12], size: [0.02, 0.01], from: [2.6, 3.4, 5.0], to: [1.6, 2.2, 4.0], solid: 1.0, streak: 0.12 },
        }
    }
}

/// Everything of one kind that is in the air at a moment. `place` says where the spot was at some moment, and which way its own directions
/// lay then (`way` is turned by them).
pub fn motes(e: &Emit, n: u64, t: f32, place: &mut dyn FnMut(Spot, Vec3, f32) -> (Vec3, Vec3), out: &mut Vec<Mote>) {
    let f = e.what.flight();
    let rate = f.rate * e.much.max(0.05);
    let first = ((t - f.life[1] - e.t).max(0.0) * rate) as i32;
    let last = ((t.min(e.t + e.long) - e.t) * rate) as i32;
    for i in first..=last {
        let born = e.t + i as f32 / rate;
        let r = |k: i32| at(i, k, n ^ 0x51AB);
        let life = f.life[0] + (f.life[1] - f.life[0]) * r(1);
        let age = t - born;
        if age < 0.0 || age >= life || born > e.t + e.long {
            continue;
        }
        let (p, w) = place(e.at, e.way, born);
        let (x, y, d) = across(w);
        let a = r(2) * std::f32::consts::TAU;
        let s = r(3).sqrt() * f.wide;
        let v = (d + (x * a.cos() + y * a.sin()) * s).normalize() * (f.fast[0] + (f.fast[1] - f.fast[0]) * r(4)) * e.much.clamp(0.5, 1.6).sqrt();
        let go = |a: f32| {
            let k = if f.drag > 0.01 { (1.0 - (-f.drag * a).exp()) / f.drag } else { a };
            let mut q = p + v * k - Vec3::Y * 0.5 * f.fall * a * a * if f.fall < 0.0 { 1.0 } else { 1.0 / (1.0 + f.drag * a * 0.5) };
            if f.size[1] > 0.2 { q += Vec3::new(stir(a * 1.6, i as u64), 0.0, stir(a * 1.4, i as u64 ^ 9)) * a * 0.22; }
            // the floor
            if q.y < 0.02 && f.fall > 1.0 { q.y = 0.02 + (0.02 - q.y).min(0.3) * 0.25; }
            q
        };
        let u = age / life;
        let mix = |a: [f32; 3], b: [f32; 3]| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * u);
        let q = go(age);
        out.push(Mote { p: q, q: if f.streak > 0.0 { go((age - f.streak).max(0.0)) } else { q }, r: f.size[0] + (f.size[1] - f.size[0]) * u.sqrt(), c: mix(f.from, f.to), a: f.solid * if f.streak == 0.0 { (1.0 - u) * (u * 8.0).min(1.0) } else { 1.0 } });
    }
}
/// Everything a score has in the air at a moment.
pub fn all(s: &Score, t: f32, place: &mut dyn FnMut(Spot, Vec3, f32) -> (Vec3, Vec3)) -> Vec<Mote> {
    let mut out = vec![];
    for (n, e) in s.fx.iter().enumerate() {
        if t >= e.t && t < e.t + e.long + e.what.flight().life[1] {
            motes(e, n as u64 * 7919, t, place, &mut out);
        }
    }
    out
}
