// where everybody hangs at a beat of the stroke, as mill_hall.rs has it
pub use bloom_mill::fall::{Leg, Stroke, STOREY};
use bloom_mill::ride::yaw_of;
use bloom_mill::track::Track;
use crate::hull::inset;
use glam::*;
use std::f32::consts::*;
fn at(a: f32, b: f32, y: f32) -> Vec3 { Vec3::new(92.0 - a, y, b) }
pub fn everybody(house: u8, beat: f32, s: &Stroke) -> Vec<(Vec3, f32, usize)> {
    let mut v = vec![];
    let k = house & 1;
    let secs = beat as f64 * 1.165 + 300.0;
    let oval = |ra: f32, rb: f32, y: f32, back: bool| -> Vec<Vec3> { (0..72).map(|i| { let u = i as f32 / 72.0 * TAU * if back { -1.0 } else { 1.0 }; at(46.0 - ra * u.cos(), 54.0 - ra * u.sin() - (rb - ra) * if u.sin().abs() > 1e-4 { u.sin().signum() } else { 0.0 }, y) }).collect() };
    let (g, sm) = if k == 1 { ((9.2, 20.0), (6.2, 15.0)) } else { ((17.3, 17.3), (13.0, 13.0)) };
    let i = inset(house, -7) as f32;
    let p = |q: &[[f32; 2]], y: f32, i: f32| q.iter().map(|q| at(q[0] + i, q[1], y)).collect::<Vec<_>>();
    let rings: Vec<(Vec<Vec3>, usize, usize, f32)> = vec![
        (oval(g.0, g.1, 20.05, false), 48, 40, 0.0), (oval(sm.0, sm.1, 15.5, true), 36, 30, 0.0),
        (p(&[[25.6, 83.2], [28.9, 83.2], [32.0, 78.6], [32.0, 34.4], [30.8, 28.7], [27.4, 28.8], [24.0, 33.6], [24.0, 74.4]], -0.95, i), 30, 20, 0.5),
        (p(&[[37.6, 29.0], [31.8, 31.4], [31.8, 62.0], [33.8, 64.2], [58.2, 64.2], [60.2, 62.0], [60.2, 31.4], [56.0, 29.0]], -42.95, 0.0), 20, 9, 0.5),
    ];
    let mut n = 0;
    for (p, places, taken, speed) in rings {
        let t = Track::new(&p, 1.2, true);
        let speed = if speed > 0.0 { speed } else { t.long() / places as f32 / 4.66 };
        for i in 0..places { if (i + 1) * taken / places > i * taken / places { let q = (i as f64 * t.long() as f64 / places as f64 + speed as f64 * secs) as f32; let (x, d) = t.at(q); v.push((x, yaw_of(d), n)); n += 1; } }
    }
    // ---- the row
    let line = 27.2;
    for f in [14.0f32, 7.0, 0.0] { let y = f + 6.05 - 7.0 * s.down(beat).0 - s.gives(beat); v.push((at(line + inset(house, f as i32 - 7) as f32, 42.0, y), -FRAC_PI_2, n)); n += 1; }
    let gate = |n: usize, side: f32| { let f = -14 - 7 * n as i32; at(20.9 + inset(house, f) as f32, 46.0 + 8.0 * n as f32 + side, f as f32 + 6.05) };
    for q in 0..=5usize {
        let f = -14 - 7 * q as i32;
        let e = at(line + inset(house, f + 7) as f32, 42.0 + 8.0 * q as f32, (f + 7) as f32 + 6.05);
        let mut p = vec![];
        if q > 0 { p.push(gate(q - 1, 2.6)); }
        if q == 5 { p.push(at(line, 82.6, e.y)); } else { p.extend([e, e - Vec3::Y * STOREY, gate(q, -2.6)]); }
        let t = Track::new(&p, 0.0, false);
        let l = Leg::of(&t);
        let l = if q == 0 { Leg { edge: 0.0, ..l } } else { l };
        let x = t.at(l.along(s, beat)).0 - Vec3::Y * s.gives(beat);
        let u = s.within(beat);
        v.push((x, if q == 0 { -FRAC_PI_2 } else { FRAC_PI_2 + PI * u }, n)); n += 1;
    }
    v
}
