//! What all of it is worked from; and what it can be stopped by, if one gets there.
//!
//! The desk stands behind the glass, over the well. It is an organ: three rows, one behind the other, round whoever sits at it: levers, one for every
//! machine there is, keys that were cut from the wrong sort of ivory, and stops. Over them are dials, a lamp for each floor and each thing on it, and
//! the tubes, that go down to where somebody may be saying something. The tubes turn their mouths to whoever is in the room. On the left there is a drum
//! with a pen, that writes down how loud it is.
//!
//! Nobody has to play it. If somebody pulls a lever elsewhere it goes over here as well, and when a floor is set down the keys go down for that, one
//! after another, with nobody in front of them. The seat belongs to somebody with a tail: one sees it by the back of it, and by the floor.
//!
//! The stop is a post with a red knob in a cage. It works. The paint is off it where a palm goes. There are scratches on the post too, and those begin a
//! good deal lower down than one would think.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::rng::{hash01, Rng};
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// ---- the beats of the desk
const CHORD: u8 = 1;
const DOWN: u8 = 2;
const UP: u8 = 3;
const HAND: u8 = 4;
const HUSH: u8 = 5;
const CALL: u8 = 6;
const SEAL: u8 = 7;
const HAUL: u8 = 8;
const ALL: u8 = 9;
// ---- and its joints
const LEVER: u8 = 1;
const KEYS: u8 = 20;
const STOPS: u8 = 28;
const NEEDLE: u8 = 32;
const TUBE: u8 = 40;
const LID: u8 = 48;
const DRUM: u8 = 56;
const PEN: u8 = 57;
const MAIN: u8 = 58;
const LONG: u8 = 59;
const LEAD: u8 = 60;
const SEAT: u8 = 61;
const PEDAL: u8 = 62;
const REEL: u8 = 66;

const LEVERS: usize = 13;
const TUBES: usize = 7;
/// Everything on it goes round this: where the knees of whoever sits there are.
const ROUND: Vec3 = Vec3::new(0.0, 0.0, -25.0);
/// The four dials: to which side, degrees; and how large they are.
const DIALS: [f32; 4] = [-37.0, -20.0, 20.0, 37.0];
const DIAL: f32 = 5.4;
/// Where the long lever turns, and the one for how fast.
const LONG_AT: Vec3 = Vec3::new(47.0, 13.0, -2.0);
const MAIN_AT: Vec3 = Vec3::new(31.5, 25.0, -12.0);
/// The drum with the paper.
const PAPER: Vec3 = Vec3::new(-41.0, 32.0, -6.0);

/// So far to the side, degrees, so far out, and so high.
fn at(deg: f32, r: f32, y: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    ROUND + Vec3::new(s * r, y, c * r)
}
/// A sheet through wherever `f` says, both of them 0..1: from the left to the right of whoever looks at it, and from below upwards.
fn sheet(m: &mut M, [nu, nv]: [usize; 2], big: [f32; 2], t: &str, c: Rgb, f: impl Fn(f32, f32) -> Vec3) {
    let p = |i: usize, j: usize| f(i as f32 / nu as f32, j as f32 / nv as f32);
    let v: Vec<[Vec3; 4]> = (0..nv).flat_map(|j| (0..nu).map(move |i| (i, j))).map(|(i, j)| [p(i, j + 1), p(i, j), p(i + 1, j), p(i + 1, j + 1)]).collect();
    let (lo, hi) = v.iter().flatten().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, q| (a.0.min(*q), a.1.max(*q)));
    let from = m.q.len();
    m.faces((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(0.2)), Quat::IDENTITY, t, c, v.into_iter().map(|q| (q, 0.0)));
    // (the picture goes on from one square to the next)
    for (n, q) in m.q[from..].iter_mut().enumerate() {
        let (i, j) = ((n % nu) as f32, (nv - 1 - n / nu) as f32);
        let g = |a: f32, b: f32| Vec2::new((i + a) / nu as f32 * big[0], (j + b) / nv as f32 * big[1]) / 32.0;
        q.uv = [g(0.0, 0.0), g(0.0, 1.0), g(1.0, 1.0), g(1.0, 0.0)];
    }
}
/// One square that shines, or would.
fn lamp(m: &mut M, o: Vec3, right: Vec3, up: Vec3, c: Rgb, on: bool) {
    m.glow = on;
    m.decal([(o - right + up).into(), (o - right - up).into(), (o + right - up).into(), (o + right + up).into()], if on { "lamp_white" } else { "glass_dark" }, if on { c } else { c.scale(0.45) });
    m.glow = false;
}
/// A dial that looks towards `out`, and its needle.
fn dial(m: &mut M, o: Vec3, out: Vec3, r: f32, id: u8, red: bool) {
    let w = out.normalize();
    let up = (Vec3::Y - w * w.y).normalize();
    let x = up.cross(w);
    m.round((o - w * r * 0.5).into(), (o + w * r * 0.10).into(), r * 1.16, r * 1.08, 10, "brass", OILED);
    let f = o + w * r * 0.13;
    let q = |k: usize| { let (s, c) = (k as f32 / 10.0 * TAU).sin_cos(); f + (x * c + up * s) * r };
    m.faces(f, Vec3::splat(r * 0.6), Quat::IDENTITY, "plaster_cream", hx(0xE8DCC0), (0..10).step_by(2).map(|k| ([f, q(k), q(k + 1), q(k + 2)], 0.0)));
    let f = o + w * r * 0.15;
    for i in 0..9 {
        let a = (-120.0 + 30.0 * i as f32).to_radians();
        let (d, s) = (up * a.cos() - x * a.sin(), up * a.sin() + x * a.cos());
        let (b, l) = if i % 2 == 0 { (0.045, 0.62) } else { (0.03, 0.74) };
        m.decal([(f + d * r * 0.9 - s * r * b).into(), (f + d * r * l - s * r * b).into(), (f + d * r * l + s * r * b).into(), (f + d * r * 0.9 + s * r * b).into()], "cast_black", if red && i > 6 { hx(0xFF5040) } else { W });
    }
    let f = o + w * r * 0.24;
    m.joint(id, f.into(), |m| {
        m.taper((f - up * r * 0.22).into(), (f + up * r * 0.80).into(), [r * 0.15, r * 0.05], [r * 0.05, r * 0.05], 0.0, "cast_black", W);
        m.round((f - w * r * 0.02).into(), (f + w * r * 0.08).into(), r * 0.12, r * 0.1, 5, "brass", W);
    });
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    let (warm, cold) = if k.kuro { (hx(0x60E0FF), hx(0xFF40A0)) } else { (hx(0xFFC060), hx(0xFF4028)) };
    // ---- the body of it, turned about whoever sits there: a step for the levers, one for the keys, one for the stops, and a wall for the dials
    const LINE: [[f32; 2]; 10] = [[25.0, 17.0], [23.6, 20.4], [24.4, 22.4], [30.6, 23.2], [31.0, 26.2], [37.0, 27.2], [37.4, 30.0], [41.4, 31.0], [44.6, 45.4], [47.0, 46.4]];
    let line = |v: f32| { let x = v * 9.0; let i = (x as usize).min(8); let k = x - i as f32; [0, 1].map(|n| LINE[i][n] + (LINE[i + 1][n] - LINE[i][n]) * k) };
    const WIDE: f32 = 56.0;
    sheet(m, [12, 9], [96.0, 62.0], k.plate, k.coat, |u, v| { let [r, y] = line(v); at(WIDE - 2.0 * WIDE * u, r, y) });
    // the back of it, that nobody cleans
    sheet(m, [8, 3], [110.0, 46.0], "greeble_dark", W, |u, v| at(-WIDE + 2.0 * WIDE * u, [44.0, 48.4, 48.0, 47.0][(v * 3.0).round() as usize], [6.0, 16.0, 34.0, 46.4][(v * 3.0).round() as usize]));
    for q in LR {
        // (shut at each end: a cheek, as an organ has, and a scroll on it)
        let e = |r: f32, y: f32| at(q * WIDE, r, y).to_array();
        for w in [[[25.0, 17.0], [23.6, 20.4], [24.4, 22.4], [30.6, 23.2]], [[25.0, 17.0], [31.0, 26.2], [37.0, 27.2], [44.0, 6.0]], [[37.0, 27.2], [41.4, 31.0], [44.6, 45.4], [47.4, 30.0]], [[44.0, 6.0], [37.0, 27.2], [47.4, 30.0], [48.4, 16.0]], [[25.0, 17.0], [30.6, 23.2], [31.0, 26.2], [31.0, 26.2]], [[44.6, 45.4], [47.0, 46.4], [48.0, 34.0], [47.4, 30.0]]] {
            m.film(w.map(|w| e(w[0], w[1])), k.plate, k.coat.scale(0.85));
        }
        m.horn(&[e(23.0, 15.6), e(22.0, 20.0), e(25.0, 24.6), e(31.0, 27.0), e(37.0, 31.4), e(42.0, 37.0), e(45.0, 48.0)], &[2.0, 2.6, 2.2, 1.8, 1.9, 2.2, 1.4], 6, k.bone, k.tint);
    }
    // a lip of bone to every step
    for (r, y, b) in [(23.8, 21.8, 1.5), (30.7, 24.6, 0.9), (37.2, 28.6, 0.8), (45.6, 46.8, 1.3)] {
        m.horn(&(0..=10).map(|i| at(WIDE - WIDE * 0.2 * i as f32, r, y).to_array()).collect::<Vec<_>>(), &[b], 5, k.bone, k.tint);
    }
    // ---- what it stands on: two haunches, and between them everything it knows goes down through the floor
    for q in LR {
        let b = |a: Vec3, r: f32| (at(q * a.x, a.z, a.y).to_array(), r);
        let v = [b(Vec3::new(38.0, 20.0, 36.0), 4.6), b(Vec3::new(44.0, 14.0, 41.0), 5.4), b(Vec3::new(46.0, 7.0, 38.0), 3.4), b(Vec3::new(45.0, 2.4, 33.0), 3.0), b(Vec3::new(44.0, 1.2, 27.0), 2.0)];
        m.horn(&v.map(|p| p.0), &v.map(|p| p.1), 7, k.bone, k.tint);
        for i in 0..3 {
            let a = 40.0 + 5.0 * i as f32;
            m.horn(&[at(q * a, 31.0, 1.8).to_array(), at(q * (a - 1.0), 26.0, 2.2).to_array(), at(q * (a - 1.6), 22.6, 0.5).to_array()], &[1.6, 1.4, 0.5], 5, k.bone, k.tint.scale(0.95));
        }
    }
    for i in 0..11 {
        let a = -40.0 + 8.0 * i as f32;
        let j = s.h(5100 + i as i64) - 0.5;
        let t = ["bio_conduit", k.hose, "cable_black", "bio_conduit", "cable_red"][i % 5];
        m.gut(&[at(a, 38.0 + 3.0 * j, 24.0).to_array(), at(a + 3.0 * j, 41.0, 14.0).to_array(), at(a * 0.72 + 4.0 * j, 40.0 + 4.0 * j, 7.0).to_array(), at(a * 0.72 + 4.0 * j, 40.0 + 4.0 * j, 0.6).to_array()], 1.3 + 0.8 * (j + 0.5), t, if t == k.hose { RUB } else { W });
    }
    sheet(m, [6, 1], [70.0, 12.0], k.joint, W, |u, v| at(42.0 - 84.0 * u, 34.0, 8.0 + 12.0 * v));

    // ---- the first row: a lever for every machine. No two of the grips are the same: they came off different people
    for i in 0..LEVERS {
        let a = -45.0 + 90.0 * i as f32 / (LEVERS - 1) as f32;
        let (o, d) = (at(a, 27.4, 22.2), at(a, 1.0, 0.0) - ROUND);
        let j = s.h(5200 + i as i64);
        let side = Vec3::Y.cross(d);
        // (a slot, with a worn edge)
        m.decal([(o - side * 0.9 + d * 2.9 + Vec3::Y * 0.86).into(), (o - side * 0.9 - d * 2.9 + Vec3::Y * 0.42).into(), (o + side * 0.9 - d * 2.9 + Vec3::Y * 0.42).into(), (o + side * 0.9 + d * 2.9 + Vec3::Y * 0.86).into()], "cast_black", hx(0x504848));
        m.joint(LEVER + i as u8, o.into(), |m| {
            let h = 8.4 + 1.6 * j;
            m.horn(&[o.into(), (o + Vec3::Y * h).into()], &[0.62, 0.5], 4, "brushed", OILED);
            let t = o + Vec3::Y * h;
            match i % 3 {
                // the end of a bone; a ball; two joints of a finger
                0 => m.horn(&[(t - Vec3::Y * 1.0).into(), (t + Vec3::Y * 0.8).into(), (t + Vec3::Y * 2.0).into(), (t + Vec3::Y * 2.9).into()], &[0.7, 0.85, 1.5, 0.9], 5, k.bone, k.tint.scale(1.1)),
                1 => m.horn(&[(t - Vec3::Y * 0.4).into(), (t + Vec3::Y * 0.5).into(), (t + Vec3::Y * 1.9).into(), (t + Vec3::Y * 2.7).into()], &[0.6, 1.5, 1.5, 0.6], 6, "cast_black", W),
                _ => m.horn(&[(t - Vec3::Y * 0.6).into(), (t + Vec3::Y * 0.4).into(), (t + Vec3::Y * 1.7).into(), (t + Vec3::Y * 2.3).into(), (t + Vec3::Y * 4.1).into()], &[0.7, 1.05, 0.7, 0.98, 0.5], 5, "cast_bone", IVORY),
            }
        });
        // and which one it is
        m.decal([at(a - 1.3, 25.9, 23.0).into(), at(a - 1.3, 24.7, 22.86).into(), at(a + 1.3, 24.7, 22.86).into(), at(a + 1.3, 25.9, 23.0).into()], "label", hx(0xD8CCB0));
    }
    // ---- the second: keys. They were teeth
    const N: usize = 27;
    for g in 0..5u8 {
        m.joint(KEYS + g, at(0.0, 34.0, 27.0).into(), |m| {
            for i in (0..N).filter(|i| (i * 3 + i / 5) % 5 == g as usize) {
                let a = -46.0 + 92.0 * i as f32 / (N - 1) as f32;
                let j = s.h(5300 + i as i64);
                let long = 5.0 + 0.8 * j;
                let (b, e) = (at(a, 36.8, 28.0), at(a, 36.8 - long, 27.9 - 0.5 * j));
                m.taper(b.into(), e.into(), [1.2, 2.0], [1.7, 1.9 + 0.3 * j], 0.0, "cast_bone", IVORY.lerp(hx(0x9A7A50), 0.55 * s.h(5340 + i as i64)));
            }
        });
    }
    // ---- the third: what they are pulled by, like the stops of an organ
    for g in 0..3u8 {
        m.joint(STOPS + g, at(0.0, 38.0, 31.0).into(), |m| {
            for i in (0..12).filter(|i| i % 3 == g as usize) {
                let a = -46.0 + 92.0 * i as f32 / 11.0;
                let (b, e) = (at(a, 41.0, 33.4), at(a, 37.6, 34.4));
                m.horn(&[b.into(), e.into()], &[0.5, 0.5], 4, "brass", OILED);
                m.horn(&[(e + (b - e) * 0.24).into(), e.into(), (e - (b - e) * 0.10).into()], &[0.8, 1.5, 1.1], 6, if i % 4 == 0 { "cast_black" } else { "cast_bone" }, IVORY);
            }
        });
    }
    // ---- the wall: four dials, and between them a lamp for every floor and for everything on it
    let lean = |a: f32| { let d = at(a, 1.0, 0.0) - ROUND; (-d + Vec3::Y * 0.22).normalize() };
    for (i, a) in DIALS.into_iter().enumerate() {
        dial(m, at(a, 42.4, 38.8), lean(a), DIAL, NEEDLE + i as u8, i % 2 == 1);
        // (what of: enamel, chipped at one corner)
        let (o, w, side) = (at(a, 44.0, 45.0), lean(a), Vec3::Y.cross(at(a, 1.0, 0.0) - ROUND));
        let up = (Vec3::Y - w * w.y).normalize();
        m.taper((o - side * 3.0 + w * 0.4).into(), (o + side * 3.0 + w * 0.4).into(), [1.7, 0.7], [1.7, 0.7], 0.0, "plaster_white", hx(0xE8E4D8));
        m.decal([(o + side * 2.6 + up * 0.7 + w * 0.82).into(), (o + side * 2.6 - up * 0.7 + w * 0.82).into(), (o - side * 2.6 - up * 0.7 + w * 0.82).into(), (o - side * 2.6 + up * 0.7 + w * 0.82).into()], "label", W);
    }
    let (o, out) = (at(0.0, 42.6, 38.6), lean(0.0));
    let up = (Vec3::Y - out * out.y).normalize();
    m.taper((o - up * 6.8).into(), (o + up * 7.2).into(), [20.0, 1.6], [22.0, 1.6], 0.0, k.joint, W);
    let o = o + out * 1.0;
    for floor in 0..5 {
        let y = 5.2 - 2.6 * floor as f32;
        let n = [3, 7, 6, 7, 6][floor];
        for i in 0..n {
            let x = (i as f32 - (n - 1) as f32 * 0.5) * 2.4;
            let c = o + Vec3::X * x + up * y;
            let j = s.h(5400 + (floor * 9 + i) as i64);
            let hue = if j < 0.12 { cold } else if j < 0.24 { hx(0x70FF90) } else { warm };
            if j > 0.86 && on {
                // (somebody is at the switch down there, or it is loose)
                m.quick(Motion::Flicker { on: 0.6 + 0.3 * s.h(5450 + i as i64) }, c.into(), |m| lamp(m, c, Vec3::NEG_X * 0.7, up * 0.7, hue, true));
            } else {
                lamp(m, c, Vec3::NEG_X * 0.7, up * 0.7, hue, on && j > 0.05);
            }
        }
    }
    m.taper((o + up * 7.4 - out * 0.8).into(), (o + up * 10.0 - out * 1.4).into(), [12.0, 2.0], [7.0, 1.6], 0.0, k.bone, k.tint);
    for a in [-52.0, -28.6, 28.6, 52.0] {
        let (o, w) = (at(a, 42.0, 36.4), lean(a));
        let (up, x) = ((Vec3::Y - w * w.y).normalize(), at(a, 1.0, 0.0) - ROUND);
        let x = Vec3::Y.cross(x);
        let r = if a.abs() > 40.0 { 2.6 } else { 2.2 };
        m.decal([(o + x * r + up * r + w * 0.5).into(), (o + x * r - up * r + w * 0.9).into(), (o - x * r - up * r + w * 0.9).into(), (o - x * r + up * r + w * 0.5).into()].map(|v: [f32; 3]| v), if a.abs() > 40.0 { "gauges" } else { "board" }, W);
    }

    // ---- the tubes. They come up behind it and bend over, each with a mouth, and on the mouth a lid with a whistle in it
    for i in 0..TUBES {
        let a = -48.0 + 16.0 * i as f32;
        let high = 58.0 + [2.0, 7.0, 3.0, 9.0, 5.0, 8.0, 1.0][i];
        let (o, d) = (at(a, 40.4, high - 3.0), at(a, 1.0, 0.0) - ROUND);
        m.gut(&[at(a, 48.0, 10.0).to_array(), at(a * 1.02, 49.6, 30.0).to_array(), at(a, 48.4, high - 9.0).to_array(), at(a, 46.4, high - 1.0).to_array(), (o + d * 2.4 + Vec3::Y * 1.2).into()], 1.6, if i % 2 == 0 { "brass" } else { "copper" }, OILED);
        m.joint(TUBE + i as u8, o.into(), |m| {
            let w = (-d - Vec3::Y * 0.42).normalize();
            m.round((o - w * 3.4).into(), (o + w * 0.6).into(), 2.1, 1.9, 7, k.joint, W);
            // (seen from in front it is an ear)
            m.lathe(o.into(), w.into(), &[[1.7, 0.4], [1.9, 2.6], [2.8, 4.6], [4.4, 6.0], [4.0, 6.0], [2.3, 4.4], [1.0, 1.0], [0.0, 1.0]], 8, "brass", if i % 2 == 0 { OILED } else { OILED.scale(0.86) });
            let hinge = o + w * 6.0 + (Vec3::Y - w * w.y).normalize() * 4.4;
            m.joint(LID + i as u8, hinge.into(), |m| {
                let c = o + w * 6.05;
                m.round(c.into(), (c + w * 0.8).into(), 4.4, 3.9, 8, k.plate, k.coat);
                m.round((c + w * 0.6).into(), (c + w * 2.4).into(), 1.0, 0.8, 5, "brass", W);
            });
        });
    }

    // ---- on the left a drum, and a pen that says how loud it is
    let o = PAPER;
    m.taper([o.x - 1.0, 18.0, o.z + 6.0], [o.x, o.y - 6.4, o.z + 1.0], [9.0, 8.0], [15.0, 6.0], 0.0, k.plate, k.coat);
    for q in LR {
        m.taper([o.x + q * 7.4, o.y - 7.0, o.z], [o.x + q * 7.4, o.y + 1.8, o.z], [1.3, 6.0], [1.3, 3.0], 0.0, k.joint, W);
    }
    m.joint(DRUM, o.into(), |m| {
        m.round([o.x - 6.4, o.y, o.z], [o.x + 6.4, o.y, o.z], 5.0, 5.0, 12, "paper", hx(0xE8DCC0));
        m.round([o.x - 7.8, o.y, o.z], [o.x + 7.8, o.y, o.z], 1.1, 1.1, 6, "brass", W);
    });
    m.joint(PEN, [o.x, o.y - 1.0, o.z - 9.0], |m| {
        m.horn(&[[o.x, o.y - 1.0, o.z - 9.0], [o.x, o.y + 3.4, o.z - 7.4], [o.x, o.y + 2.6, o.z - 4.7]], &[0.7, 0.4, 0.16], 4, "brushed", W);
        m.round([o.x, o.y - 2.0, o.z - 9.0], [o.x, o.y, o.z - 9.0], 1.1, 0.9, 6, "brass", W);
    });
    m.b(o.x, o.y - 6.8, o.z - 8.0, 14.0, 5.0, 3.6, k.joint);
    m.round([o.x + 5.0, o.y - 1.8, o.z - 8.0], [o.x + 5.0, o.y + 0.6, o.z - 8.0], 1.3, 0.9, 6, "glass_dark", hx(0x502020));
    // (it has been writing for a long time, and nobody tears it off)
    let strip = [[o.y - 3.4, 4.6], [o.y - 9.0, 8.4], [10.0, 9.6], [3.2, 7.0], [1.0, 1.0], [2.4, -5.0], [0.9, -11.0], [3.0, -8.0], [1.6, -14.0]];
    for (i, w) in strip.windows(2).enumerate() {
        let x = |n: usize| o.x + 2.0 * ((i + n) as f32 * 1.7).sin() * (i + n > 3) as u8 as f32;
        let e = |n: usize, q: f32| [x(n) + q * 5.8, w[n][0], o.z + w[n][1]];
        m.film([e(0, 1.0), e(1, 1.0), e(1, -1.0), e(0, -1.0)], "paper", hx(0xE0D4B8).scale(1.0 - 0.05 * i as f32));
    }

    // ---- on the right the one for how fast, in a quadrant with teeth; and beyond that the long one
    let o = MAIN_AT;
    m.taper((o - Vec3::Y * 8.0).into(), (o - Vec3::Y * 1.0).into(), [6.0, 9.0], [4.0, 7.0], 0.0, k.plate, k.coat);
    for i in 0..7 {
        let a = (-42.0 + 14.0 * i as f32).to_radians();
        let d = Vec3::new(0.0, a.cos(), a.sin());
        m.taper((o + d * 5.4 + Vec3::X * 1.6).into(), (o + d * 7.6 + Vec3::X * 1.6).into(), [0.9, 1.7], [0.7, 0.8], 0.0, "brass", W);
    }
    m.horn(&(0..=6).map(|i| { let a = (-46.0 + 92.0 * i as f32 / 6.0).to_radians(); (o + Vec3::new(1.6, a.cos() * 5.4, a.sin() * 5.4)).to_array() }).collect::<Vec<_>>(), &[0.8], 4, "brass", OILED);
    m.joint(MAIN, o.into(), |m| {
        m.round((o - Vec3::X * 2.4).into(), (o + Vec3::X * 2.6).into(), 1.9, 1.9, 8, k.joint, W);
        m.horn(&[o.into(), (o + Vec3::Y * 11.0).into()], &[1.0, 0.7], 5, "brushed", OILED);
        m.horn(&[(o + Vec3::new(-3.4, 11.6, 0.0)).into(), (o + Vec3::new(0.0, 11.4, 0.0)).into(), (o + Vec3::new(3.4, 11.6, 0.0)).into()], &[1.3, 1.0, 1.3], 6, k.bone, k.tint.scale(1.1));
    });
    let o = LONG_AT;
    m.taper([o.x, 0.0, o.z + 1.0], [o.x, o.y + 2.0, o.z], [15.0, 17.0], [8.0, 9.0], 0.0, k.plate, k.coat);
    m.bolts([o.x - 5.4, 1.6, o.z - 7.4], [o.x + 5.4, 1.6, o.z - 7.4], 3, 1.5, [0.0, 0.2, -1.0]);
    for q in LR {
        m.taper([o.x + q * 3.4, o.y - 2.0, o.z], [o.x + q * 3.4, o.y + 4.0, o.z], [1.6, 8.0], [1.4, 4.0], 0.0, k.joint, W);
        // (what it goes down between, and knocks against)
        m.horn(&[[o.x + q * 3.4, o.y + 1.0, o.z + 3.4], [o.x + q * 3.6, o.y + 9.0, o.z + 6.4], [o.x + q * 3.6, o.y + 14.0, o.z + 4.4]], &[1.3, 1.0, 1.2], 5, k.bone, k.tint);
    }
    m.b(o.x, o.y - 3.6, o.z - 11.4, 8.6, 3.0, 4.6, k.joint);
    m.b(o.x, o.y - 0.8, o.z - 11.4, 6.6, 1.0, 3.4, "rubber");
    m.b(o.x, 0.0, o.z - 9.8, 6.0, 9.8, 4.0, k.joint);
    m.joint(LONG, o.into(), |m| {
        m.round((o - Vec3::X * 4.6).into(), (o + Vec3::X * 4.6).into(), 1.7, 1.7, 7, "brass", OILED);
        m.horn(&[-3.0f32, 3.0, 9.0, 15.0, 21.0, 28.0, 35.0].map(|y| (o + Vec3::Y * y).to_array()), &[2.4, 1.9, 1.6, 1.4, 1.3, 1.2, 1.2], 6, "red_lacquer", hx(0xD0C0B8));
        m.horn(&[(o + Vec3::Y * 33.6).into(), (o + Vec3::Y * 35.0).into(), (o + Vec3::Y * 38.0).into(), (o + Vec3::Y * 41.0).into(), (o + Vec3::Y * 42.4).into()], &[1.2, 1.9, 1.5, 1.9, 1.1], 7, k.bone, k.tint.scale(1.1));
    });
    // a wire round it, that goes through the bone behind, and lead on the wire
    let w = o + Vec3::new(0.0, 12.6, 1.8);
    m.horn(&[(w + Vec3::new(3.4, 0.0, 3.0)).into(), (w + Vec3::new(1.6, 0.4, -3.4)).into(), (w + Vec3::new(-1.6, 0.2, -3.4)).into(), (w + Vec3::new(-3.4, 0.0, 3.0)).into()], &[0.22], 3, "copper", W);
    m.joint(LEAD, (w + Vec3::new(0.0, 0.0, -3.6)).into(), |m| {
        let w = w + Vec3::new(0.0, 0.0, -3.6);
        m.horn(&[w.into(), (w - Vec3::Y * 2.0).into()], &[0.2], 3, "copper", W);
        m.round((w + Vec3::new(0.0, -3.2, 0.6)).into(), (w + Vec3::new(0.0, -3.2, -0.6)).into(), 1.7, 1.7, 8, "red_lacquer", hx(0xC0A8A0));
    });

    // ---- under it ribs, to put one's feet on
    for g in 0..2u8 {
        m.joint(PEDAL + g, at(0.0, 34.0, 5.0).into(), |m| {
            for i in (0..9).filter(|i| i % 2 == g as usize) {
                let a = -28.0 + 7.0 * i as f32;
                m.horn(&[at(a, 34.6, 6.0).to_array(), at(a, 27.0, 5.4).to_array(), at(a, 20.0, 3.0).to_array()], &[1.0, 1.3, 0.8], 5, k.bone, k.tint.scale(0.9));
            }
        });
    }
    sheet(m, [6, 1], [40.0, 8.0], k.joint, W, |u, v| at(34.0 - 68.0 * u, 34.8 + 0.6 * v, 0.2 + 8.0 * v));

    // ---- and the seat. There is a place left in the back of it, low down
    let z = -14.0;
    m.round([0.0, 0.0, z], [0.0, 1.4, z], 7.6, 6.6, 10, k.joint, W);
    m.round([0.0, 1.0, z], [0.0, 11.0, z], 1.7, 1.5, 7, "brushed", OILED);
    m.joint(SEAT, [0.0, 11.0, z], |m| {
        m.round([0.0, 9.8, z], [0.0, 12.4, z], 2.6, 3.6, 8, k.joint, W);
        m.taper([0.0, 12.0, z], [0.0, 14.4, z], [12.0, 11.0], [15.0, 13.6], 0.0, "leather", hx(0x8A7060));
        // (worn on the one side, where the weight has been)
        m.r(-2.4, 14.4, z - 0.6, 7.6, 0.4, 8.6, [0.0, 8.0, 2.0], "sackcloth", hx(0xB09878));
        for q in LR {
            m.horn(&[[q * 5.4, 13.0, z - 5.6], [q * 5.8, 20.0, z - 8.4], [q * 5.2, 30.0, z - 8.6]], &[1.0, 1.1, 0.8], 5, k.bone, k.tint);
            m.horn(&[[q * 6.6, 13.4, z - 2.0], [q * 8.4, 18.6, z - 1.6], [q * 8.0, 19.4, z + 4.4]], &[0.9, 0.9, 1.1], 5, k.bone, k.tint);
            // the back is cut away in the middle, and bound with cloth where it rubbed
            m.taper([q * 4.0, 17.6, z - 8.2], [q * 3.4, 26.0, z - 8.8], [3.2, 1.6], [6.4, 1.6], 0.0, "leather", hx(0x8A7060));
            m.taper([q * 2.7, 17.0, z - 8.2], [q * 1.5, 23.6, z - 8.7], [1.1, 2.1], [1.1, 2.1], 0.0, "cloth_rib", hx(0x8A8478));
        }
        m.taper([0.0, 25.0, z - 8.7], [0.0, 31.6, z - 9.0], [12.0, 1.7], [10.0, 1.5], 0.0, "leather", hx(0x94786A));
        for i in 0..4 {
            // (and there is some of it on the edge)
            let j = s.h(5500 + i) - 0.5;
            m.horn(&[[1.6 - 1.1 * i as f32, 22.6, z - 8.8], [1.4 - 1.0 * i as f32 + j, 20.8, z - 10.4], [1.2 - 1.0 * i as f32 + 3.0 * j, 19.2, z - 10.6]], &[0.18, 0.1], 3, "cloth_rib", hx(0x6A5A50));
        }
    });
    // the floor behind it, where that has gone to and fro
    for i in 0..3 {
        let r = 9.2 + 1.1 * i as f32;
        let e = |k: f32, r: f32| { let (s, c) = (k * 1.05 + 0.14 * i as f32).sin_cos(); [s * r, 0.16 + 0.05 * i as f32, z - c * r] };
        for n in 0..4 {
            let (a, b) = (-1.0 + 0.5 * n as f32, -0.5 + 0.5 * n as f32);
            m.decal([e(b, r), e(b, r + 0.45), e(a, r + 0.45), e(a, r)], "brushed", hx(0x9A948C));
        }
    }
    // ---- what somebody left there: a mug, a brush with what was in it, and a hook with a pair of gloves that fit nobody
    let o = at(12.0, 44.8, 46.6);
    m.vessel(o.x, o.y, o.z + 0.6, 1.9, 3.6, "tin", W, "steel_dark", 0.6);
    let o = at(-13.0, 45.0, 47.0);
    m.r(o.x, o.y + 0.6, o.z, 6.4, 0.9, 2.0, [0.0, 24.0, 0.0], "dark_planks", W);
    m.r(o.x - 1.0, o.y + 1.4, o.z + 0.4, 3.8, 1.0, 1.7, [0.0, 24.0, 0.0], "cloth_rib", hx(0x6A5A50));
    let reel = at(-29.0, 45.0, 49.4);
    m.joint(REEL, reel.into(), |m| {
        // (a little thing in a frame, that turns when it is warm)
        m.b(reel.x, reel.y, reel.z, 3.6, 0.3, 0.5, "brushed");
        m.b(reel.x, reel.y, reel.z, 0.5, 0.31, 3.6, "brushed");
        for q in LR {
            m.b(reel.x + q * 1.7, reel.y - 1.0, reel.z, 0.2, 1.6, 1.4, if q > 0.0 { "cast_black" } else { "plaster_white" });
            m.b(reel.x, reel.y - 1.0, reel.z + q * 1.7, 1.4, 1.6, 0.2, if q > 0.0 { "cast_black" } else { "plaster_white" });
        }
    });
    m.b(reel.x, reel.y - 3.4, reel.z, 0.4, 3.4, 0.4, "brass");
    m.b(reel.x, reel.y - 3.8, reel.z, 2.8, 0.7, 2.8, "brass");
}

// ---------------------------------------------------------------------------------------- what the desk does

/// The keys go down for the ones it is about; which of them, by a throw.
fn chord(r: &mut Rng, a: f32, b: f32) -> Beat {
    Beat::of(CHORD, r.below(12) as u8, r.range(a, b))
}
fn all_stop(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let mut v = vec![];
    if r.chance(0.6) {
        v.push(chord(r, 0.7, 1.1));
    }
    v.push(Beat::of(DOWN, r.below(4) as u8, r.range(1.8, 2.6)));
    v.push(Beat::of(HAND, 0, r.range(1.0, 1.6)));
    v.push(Beat::of(HUSH, r.below(4) as u8, r.range(1.2, 2.2)));
    v
}
fn go_on(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let mut v = vec![Beat::of(CALL, r.below(7) as u8, r.range(1.2, 1.8)), Beat::of(UP, r.below(4) as u8, r.range(1.8, 2.6)), Beat::of(HAND, 1, r.range(1.0, 1.6))];
    if r.chance(0.7) {
        v.push(chord(r, 0.9, 1.6));
    }
    v
}
fn quicker(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    nudge(r, 2)
}
fn slower(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    nudge(r, 3)
}
/// A tooth at a time, and a look at what comes of it.
fn nudge(r: &mut Rng, way: u8) -> Vec<Beat> {
    let mut v = vec![];
    for _ in 0..2 + r.below(2) {
        v.push(Beat::of(HAND, way, r.range(1.0, 1.3)));
        v.push(chord(r, 1.0, 1.5));
    }
    v
}
/// There is a seal on that.
fn everybody(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let mut v = vec![Beat::of(HUSH, 4 + r.below(4) as u8, r.range(1.3, 2.0)), Beat::of(SEAL, r.below(3) as u8, r.range(0.9, 1.3)), Beat::of(HAUL, r.below(4) as u8, r.range(2.0, 2.6)), Beat::of(ALL, r.below(4) as u8, r.range(1.8, 2.4))];
    if r.chance(0.3) {
        v.insert(0, Beat::of(CALL, r.below(7) as u8, r.range(0.7, 0.9)));
    }
    v
}

/// How far over a lever of the first row is, -1 down .. 1 up. They go one after another, from one end, or the other, or from the middle outward.
fn stands(c: &Cue, i: usize) -> f32 {
    let x = i as f32 / (LEVERS - 1) as f32;
    let late = match c.beat.arg & 3 { 0 => x, 1 => 1.0 - x, 2 => (x - 0.5).abs() * 2.0, _ => 1.0 - (x - 0.5).abs() * 2.0 };
    let run = ease(c.run.clamp(0.0, 1.0));
    // (there are always some that stand otherwise: something is shut for the day down there)
    let own = if hash01(i as u64, &[73]) < 0.18 { 0.1 } else { 1.0 };
    let up = |k: f32| -1.0 + (1.0 + own) * k;
    match c.beat.what {
        DOWN => up(1.0 - thud(((c.k - 0.06 - 0.62 * late) / 0.26).clamp(0.0, 1.0))),
        UP => up(thud(((c.k - 0.06 - 0.62 * late) / 0.26).clamp(0.0, 1.0))),
        HAND if c.beat.arg == 0 => -1.0,
        HAND if c.beat.arg == 1 => up(1.0),
        CALL if c.way == 1 => -1.0,
        HUSH if c.beat.arg < 4 => -1.0,
        ALL => up(1.0 - thud(((c.k - 0.10 - 0.2 * late) / 0.3).clamp(0.0, 1.0))),
        CHORD if c.way == 0 => up(1.0),
        IDLE if c.way == 4 => -1.0,
        IDLE => {
            // now and then one of them goes over, and nobody has touched it: somebody else has pulled it, at the other end
            let n = (c.t * 0.21).floor();
            let who = |n: f32| hash01(n as i64 as u64, &[i as i64, 71]) > 0.90;
            let k = thud(((c.t * 0.21).fract() * 5.0).clamp(0.0, 1.0));
            let off = |b: bool| if b { 1.0 } else { 0.0 };
            let o = off(who(n - 1.0)) + (off(who(n)) - off(who(n - 1.0))) * k;
            up(run * (1.0 - 0.72 * o))
        }
        _ => up(1.0),
    }
}
/// How far down a fifth of the keys is.
fn struck(c: &Cue, g: usize) -> f32 {
    let one = |at: f32, long: f32| ease((1.0 - ((c.k - at) / long).abs()).clamp(0.0, 1.0) * 1.6).min(1.0);
    match c.beat.what {
        // a few of them, one after another, and never the same few
        CHORD => (0..4).map(|n| if (c.die(200 + n + c.beat.arg as i64) * 5.0) as usize == g { one(0.14 + 0.22 * n as f32, 0.13) } else { 0.0 }).fold(0.0, f32::max),
        UP => one(0.12 + 0.19 * g as f32, 0.12),
        DOWN => one(0.12 + 0.19 * (4 - g) as f32, 0.12),
        // all of them, and they stay down
        ALL => thud(((c.k - 0.12) / 0.16).clamp(0.0, 1.0)) * (1.0 - 0.6 * c.from(0.9, 1.0)),
        _ => 0.0,
    }
}
/// What the one for how fast stands at, 0..1.
fn speed(c: &Cue) -> f32 {
    let run = c.run.clamp(0.0, 1.0);
    match (c.beat.what, c.beat.arg) {
        (HAND, 0) => 1.0 - thud(c.from(0.1, 0.8)),
        (HAND, 1) => 0.86 * c.from(0.1, 0.9),
        // over a tooth, and it falls into the next
        (HAND, a) => 0.86 * run + 0.14 * if a == 2 { 1.0 } else { -1.0 } * (thud(((c.k - 0.15) / 0.5).clamp(0.0, 1.0)) - 0.4 * c.from(0.7, 1.0)),
        (HUSH, a) if a < 4 => 0.0,
        (CALL, _) if c.way == 1 => 0.0,
        (DOWN, _) => 0.86,
        (UP, _) => 0.0,
        _ => 0.86 * run,
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let live = c.run.clamp(0.0, 1.0);
    for i in 0..LEVERS {
        let a = -45.0 + 90.0 * i as f32 / (LEVERS - 1) as f32;
        let axis = Vec3::Y.cross(at(a, 1.0, 0.0) - ROUND);
        // (what they are fixed to shakes)
        let shake = 0.8 * live * c.sway(7.0 + i as f32 * 0.37, i as f32 * 0.21);
        j.turn(LEVER + i as u8, axis, 21.0 * stands(c, i) + shake);
    }
    for g in 0..5 {
        j.slide(KEYS + g as u8, Vec3::NEG_Y * 1.0 * struck(c, g));
    }
    let pulled = |g: u8| match c.beat.what { UP => c.from(0.2 * g as f32, 0.3 + 0.2 * g as f32), HAND if c.beat.arg > 1 && g == c.beat.arg - 2 => c.over(0.0, 0.3, 0.7, 1.0), ALL => 1.0 - c.from(0.0, 0.3), DOWN => 1.0 - c.from(0.2 * g as f32, 0.3 + 0.2 * g as f32), HUSH | HAUL => 0.0, _ => 0.25 + 0.75 * live * (g != 1) as u8 as f32 };
    for g in 0..3u8 {
        j.slide(STOPS + g, Vec3::new(0.0, 0.3, -1.0) * 1.8 * pulled(g));
    }
    // ---- how fast, how hot, how full, and how badly it sticks
    let tremble = |i: f32| 0.012 * c.sway(3.1 + i, i * 0.3) + 0.010 * c.sway(7.3 - i, i * 0.7);
    for (i, v) in [speed(c) * 0.4 + live * 0.6, c.heat, c.full, c.jam].into_iter().enumerate() {
        let w = -(at(DIALS[i], 1.0, 0.0) - ROUND) + Vec3::Y * 0.22;
        j.turn(NEEDLE + i as u8, w, 120.0 - 240.0 * (v.clamp(0.0, 1.0) * 0.94 + 0.02 + tremble(i as f32) * (0.4 + live)));
    }
    // ---- the tubes hear who is there. One of them has something to say, now and then; or all of them have
    for i in 0..TUBES {
        let (o, d) = (at(-48.0 + 16.0 * i as f32, 40.4, 60.0), at(-48.0 + 16.0 * i as f32, 1.0, 0.0) - ROUND);
        let id = TUBE + i as u8;
        let mouth = (-d - Vec3::Y * 0.42).normalize();
        let sway = Vec3::new(3.0 * c.sway(0.06, i as f32 * 0.31), 2.0 * c.sway(0.09, i as f32 * 0.17), 0.0);
        if let Some(e) = c.eye {
            let to = (e + sway - o).normalize_or(mouth);
            // (they are made of brass, and go only so far)
            let near = 1.0 - (((e - o).length() - 60.0) / 160.0).clamp(0.0, 1.0);
            j.aim(id, mouth, o + mouth.lerp(to, 0.42 * ease(near)).normalize() * 40.0, 1.0);
        } else {
            j.turn(id, Vec3::Y, sway.x).turn(id, Vec3::X, sway.y);
        }
        let turn = (c.t * 0.11 + i as f32 * 0.37 + hash01(i as u64, &[74])).fract();
        let says = hump(((turn - 0.90) * 10.0).clamp(0.0, 1.0));
        let open = match c.beat.what {
            HUSH => says * (1.0 - c.from(0.1 * i as f32, 0.1 * i as f32 + 0.16)) + 0.9 * (1.0 - c.from(0.06 + 0.1 * i as f32, 0.1 * i as f32 + 0.2)) * (c.beat.arg > 3) as u8 as f32,
            CALL => { let k = ((i + 7 - c.beat.arg as usize % 7) % 7) as f32 * 0.09; c.over(k, k + 0.12, k + 0.3, k + 0.46) }
            ALL => c.from(0.14, 0.24) * (0.86 + 0.14 * (c.since() * 23.0 + i as f32).sin()),
            SEAL | HAUL => 0.0,
            _ => (says * (0.7 + 0.3 * (c.t * 17.0 + i as f32).sin())).max(0.8 * c.voice * (i == 3) as u8 as f32),
        };
        j.turn(LID + i as u8, Vec3::Y.cross(d), -78.0 * open.clamp(0.0, 1.0));
    }
    // ---- how loud it is
    j.turn(DRUM, Vec3::X, -9.0 * c.t);
    let loud = 0.10 + 0.25 * live + 0.5 * c.voice + 0.3 * c.jam + if c.is(ALL) { 0.9 * c.from(0.1, 0.2) } else { 0.0 } - if c.is(HUSH) { 0.3 * live * c.from(0.2, 1.0) } else { 0.0 };
    let pen = (c.t * 9.1).sin() * 0.5 + (c.t * 23.7).sin() * 0.3 + (c.t * 3.3).sin() * 0.4;
    j.turn(PEN, Vec3::Y, 26.0 * (loud * pen).clamp(-1.0, 1.0));
    j.turn(MAIN, Vec3::X, -42.0 + 84.0 * speed(c) + 0.6 * live * c.sway(6.1, 0.0));
    // ---- the long one: a jerk against the wire; and then the whole way down, with one stop where it always sticks
    let down = match c.beat.what {
        SEAL => 0.035 * c.from(0.1, 0.5) + 0.03 * c.from(0.62, 0.7),
        HAUL => { let k = c.k; 0.065 + 0.42 * ease((k / 0.42).min(1.0)) + 0.02 * (c.since() * 31.0).sin() * c.over(0.40, 0.46, 0.56, 0.6) + 0.515 * thud(((k - 0.60) / 0.36).clamp(0.0, 1.0)) }
        ALL => 1.0,
        IDLE | CHORD | HAND if c.way == 4 => 1.0,
        _ => 0.0,
    };
    j.turn(LONG, Vec3::X, 11.0 - 92.0 * down + 0.3 * c.sway(0.4, 0.0));
    let gone = match c.beat.what { SEAL => slam((c.k - 0.62) / 0.24), HAUL | ALL => 1.0, IDLE if c.way == 4 => 1.0, _ => 0.0 };
    j.slide(LEAD, Vec3::new(-1.4, -13.6, -5.4) * Vec3::new(gone, gone * gone, gone));
    j.turn(LEAD, Vec3::Z, 5.0 * c.sway(0.7, 0.0) * (1.0 - gone) + 74.0 * gone);
    // ---- the pedals go with the keys; the seat goes round to whoever comes in, as far as it takes to look at them
    for g in 0..2u8 {
        j.slide(PEDAL + g, Vec3::NEG_Y * 1.3 * struck(c, g as usize * 2 + 1).max(struck(c, g as usize)));
    }
    let to = c.eye.map_or(0.0, |e| { let d = e - Vec3::new(0.0, 0.0, -14.0); let k = 1.0 - ((d.length() - 70.0) / 150.0).clamp(0.0, 1.0); (-d.x).atan2((-d.z).max(6.0)).to_degrees().clamp(-70.0, 70.0) * ease(k) });
    j.turn(SEAT, Vec3::Y, 0.8 * to + 5.0 * c.sway(0.031, 0.2));
    j.turn(REEL, Vec3::Y, c.now * (40.0 + 200.0 * c.heat));
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    out.push(Fx { what: Stuff::Glow, at: at(0.0, 36.0, 40.0), way: Vec3::X * 74.0, much: 0.4 + 0.06 * c.sway(1.7, 0.0), hue: 0xFFC078 });
    if matches!(c.beat.what, CALL | ALL) {
        for i in 0..TUBES {
            let o = j.pivot(LID + i as u8);
            let k = ((i + 7 - c.beat.arg as usize % 7) % 7) as f32 * 0.09;
            let much = if c.is(ALL) { 0.35 * c.over(0.14, 0.24, 0.7, 1.0) } else { 0.5 * c.over(k, k + 0.12, k + 0.3, k + 0.46) };
            if much > 0.03 {
                out.push(Fx { what: Stuff::Steam, at: o - Vec3::Y * 4.0, way: (at(0.0, 0.0, 34.0) - o) * 0.4, much, hue: 0xD8D8D0 });
            }
        }
    }
    if c.is(HAUL) && c.k > 0.90 {
        out.push(Fx { what: Stuff::Dust, at: LONG_AT + Vec3::new(0.0, 1.0, -12.0), way: Vec3::new(0.0, 4.0, -12.0), much: 1.0 - (c.k - 0.9) * 10.0, hue: 0x8A7A6A });
    }
}
fn heard(b: &Beat) -> &'static [Heard] {
    match (b.what, b.arg) {
        (CHORD, _) => &[Heard(0.12, "click", 0.4), Heard(0.34, "click", 0.4), Heard(0.56, "click", 0.4), Heard(0.78, "click", 0.4)],
        (DOWN, _) => &[Heard(0.10, "clamp", 0.4), Heard(0.24, "clamp", 0.4), Heard(0.38, "clamp", 0.4), Heard(0.52, "clamp", 0.4), Heard(0.66, "clamp", 0.4), Heard(0.80, "clamp", 0.5)],
        (UP, _) => &[Heard(0.10, "ratchet", 0.3), Heard(0.30, "ratchet", 0.3), Heard(0.50, "ratchet", 0.3), Heard(0.70, "ratchet", 0.4)],
        (HAND, 0) => &[Heard(0.10, "ratchet", 0.5), Heard(0.78, "thud", 0.6)],
        (HAND, _) => &[Heard(0.15, "ratchet", 0.5), Heard(0.40, "click", 0.5)],
        (HUSH, _) => &[Heard(0.10, "tick", 0.4), Heard(0.30, "tick", 0.4), Heard(0.50, "tick", 0.4), Heard(0.70, "tick", 0.4), Heard(0.86, "breath", 0.3)],
        (CALL, _) => &[Heard(0.06, "whistle", 0.5), Heard(0.36, "whistle", 0.4), Heard(0.66, "whistle", 0.4)],
        (SEAL, _) => &[Heard(0.10, "strain", 0.4), Heard(0.62, "snip", 0.7), Heard(0.86, "coin", 0.4)],
        (HAUL, _) => &[Heard(0.04, "groan", 0.6), Heard(0.42, "strain", 0.6), Heard(0.60, "groan", 0.5), Heard(0.95, "press_slam", 0.6)],
        (ALL, _) => &[Heard(0.12, "clash", 0.7), Heard(0.16, "whistle", 0.8), Heard(0.20, "klaxon", 0.6)],
        _ => &[],
    }
}

// ---------------------------------------------------------------------------------------- the stop

// ---- its beats
const HIT: u8 = 1;
const RING: u8 = 2;
const STARE: u8 = 3;
const REST: u8 = 4;
const TWIST: u8 = 5;
const GIVES: u8 = 6;
const OUT: u8 = 7;
const SHUT: u8 = 8;
// ---- and its joints
const KNOB: u8 = 1;
const CAGE: u8 = 2;
const BROW: [u8; 2] = [3, 4];
const GONG: u8 = 5;
const HAMMER: u8 = 6;
const TICKET: u8 = 7;

/// The middle of the knob, and which way one hits it.
const KNOB_AT: Vec3 = Vec3::new(0.0, 35.0, -1.2);
const INTO: Vec3 = Vec3::new(0.0, -0.2588, 0.9659);
const LIGHT: Vec3 = Vec3::new(0.0, 43.0, 0.4);

pub fn stop(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    // ---- a shin, with a foot to it, screwed to the floor
    m.taper([0.0, 0.0, 0.6], [0.0, 1.8, 0.6], [14.0, 12.0], [11.0, 9.6], 0.0, k.plate, k.coat);
    for q in LR {
        m.bolts([q * 4.8, 1.8, -2.6], [q * 4.8, 1.8, 3.8], 2, 1.3, [0.0, 1.0, 0.0]);
    }
    m.horn(&[[0.0, 1.0, 1.0], [0.0, 3.6, 0.8], [0.3, 7.0, 0.6], [0.4, 16.0, 0.9], [0.0, 25.0, 0.7], [0.0, 29.0, 0.6], [0.0, 31.0, 0.6]], &[4.0, 3.4, 2.2, 1.9, 2.3, 3.6, 3.0], 7, k.bone, k.tint);
    m.gut(&[[-3.4, 0.0, 4.0], [-3.0, 6.0, 3.6], [-2.4, 16.0, 3.4], [-3.0, 26.0, 4.0], [-2.0, 32.0, 4.0]], 0.8, k.hose, RUB);
    m.gut(&[[3.0, 0.0, 4.4], [2.6, 8.0, 3.4], [2.8, 20.0, 3.2], [2.0, 31.0, 3.6]], 0.5, "copper", W);
    // the scratches: four and four, and under those four that are shorter
    for (n, (x, y, l, lean)) in [(-0.5f32, 23.0f32, 5.4f32, 7.0f32), (0.5, 14.4, 6.2, -6.0), (0.3, 7.4, 3.0, 11.0)].into_iter().enumerate() {
        for i in 0..4 {
            let j = s.h(5600 + (n * 4 + i) as i64);
            let x = x + (i as f32 - 1.5) * 0.72;
            let z = [-1.12, -0.80, -1.34][n] + 0.13 * (x - 0.3).powi(2);
            m.r(x, y - 0.5 * j, z, 0.17, l * (0.70 + 0.42 * j), 0.5, [0.0, 0.0, lean + 5.0 * (j - 0.5)], "cast_black", hx(0x5A4A44));
        }
    }
    // ---- the head of it, and in that the knob. It has been red all over
    let (o, w) = (KNOB_AT, INTO);
    let up = (Vec3::Y - w * w.y).normalize();
    m.taper((o + w * 1.6 - up * 5.4).into(), (o + w * 2.4 + up * 5.4).into(), [10.6, 5.0], [9.0, 5.4], 0.0, k.plate, k.coat);
    m.taper((o + w * 5.0 - up * 4.4).into(), (o + w * 5.4 + up * 3.6).into(), [7.6, 4.0], [6.4, 4.0], 0.0, k.joint, W);
    m.round((o + w * 0.2).into(), (o - w * 1.2).into(), 4.3, 3.9, 10, "hazard", W);
    m.joint(KNOB, o.into(), |m| {
        m.round((o + w * 1.0).into(), (o - w * 2.6).into(), 1.7, 1.7, 8, "brushed", W);
        m.lathe(o.into(), (-w).into(), &[[1.4, 2.2], [3.5, 2.4], [3.7, 3.2], [3.0, 4.3]], 10, "red_lacquer", hx(0xFF8878));
        // (bare metal in the middle of it, where the heel of a hand comes, and over that where three fingers do)
        let e = |k: usize, r: f32, d: f32| { let (s, c) = (k as f32 / 10.0 * TAU).sin_cos(); o - w * d + (Vec3::X * c + up * s) * r };
        for k in 0..10 {
            let bare = matches!(k, 1..=3 | 6 | 8);
            m.faces(o - w * 4.6, Vec3::splat(1.6), Quat::IDENTITY, if bare { "brushed" } else { "red_lacquer" }, if bare { hx(0xD0C4BC) } else { hx(0xFF8878) }, [([e(k + 1, 3.0, 4.3), e(k + 1, 1.7, 4.85), e(k, 1.7, 4.85), e(k, 3.0, 4.3)], 0.0)]);
        }
        m.faces(o - w * 4.9, Vec3::splat(1.2), Quat::IDENTITY, "brushed", hx(0xE8DCD4), (0..10).step_by(2).map(|k| ([o - w * 5.0, e(k + 2, 1.7, 4.85), e(k + 1, 1.7, 4.85), e(k, 1.7, 4.85)], 0.0)));
    });
    // ---- a cage, so that nobody leans on it. Two of the bars have been pulled apart
    m.joint(CAGE, (o + w * 0.6).into(), |m| {
        for (i, a) in [20.0f32, 64.0, 116.0, 160.0, 214.0, 326.0].into_iter().enumerate() {
            let (s, c) = a.to_radians().sin_cos();
            let bent = if i == 1 { -14.0f32 } else if i == 2 { 17.0 } else { 0.0 };
            let (s2, c2) = (a + bent).to_radians().sin_cos();
            let e = |s: f32, c: f32, r: f32, d: f32| (o - w * d + (Vec3::X * c + up * s) * r).to_array();
            m.horn(&[e(s, c, 5.0, -0.6), e(s2, c2, 6.2, 2.6), e(s2, c2, 5.2, 5.2), e(s, c, 2.4, 6.0)], &[0.7, 0.62, 0.55, 0.5], 5, k.bone, k.tint);
        }
        let ring: Vec<[f32; 3]> = (0..=8).map(|i| { let (s, c) = (i as f32 / 8.0 * TAU).sin_cos(); (o - w * 6.0 + (Vec3::X * c + up * s) * 2.5).to_array() }).collect();
        m.horn(&ring, &[0.5], 4, "brushed", OILED);
    });
    // ---- over it a light, with a lid above and a lid below
    let l = LIGHT;
    m.taper([0.0, 38.6, 1.6], [0.0, 45.6, 2.4], [7.6, 4.4], [6.0, 3.6], 0.0, k.bone, k.tint);
    let ring: Vec<[f32; 3]> = (0..=10).map(|i| { let (s, c) = (i as f32 / 10.0 * TAU).sin_cos(); [c * 3.3, l.y + s * 2.7, l.z] }).collect();
    m.horn(&ring, &[0.8], 5, k.bone, k.tint.scale(0.94));
    if on {
        m.glow(0.0, l.y - 1.9, l.z + 0.2, 4.8, 3.8, 1.2, "lamp_white", hx(0xFF3A20));
    } else {
        m.t(0.0, l.y - 1.9, l.z + 0.2, 4.8, 3.8, 1.2, "glass_dark", hx(0x802018));
    }
    for (i, q) in LR.into_iter().enumerate() {
        m.joint(BROW[i], [0.0, l.y + q * 2.4, l.z + 0.2], |m| {
            let e = |x: f32, y: f32, z: f32| Vec3::new(x, l.y + q * y, l.z - z);
            sheet(m, [4, 2], [7.0, 3.0], k.plate, k.coat, |u, v| {
                let x = 1.0 - 2.0 * u;
                let v = if q > 0.0 { v } else { 1.0 - v };
                e(x * 3.0, -0.1 + 2.6 * v, (1.1 + 0.5 * (1.0 - v)) * (1.0 - x * x).max(0.0).sqrt() + 0.1)
            });
        });
    }
    // ---- a gong at its ear, and what strikes it; and a ticket, with the number of whoever used it last
    let g = Vec3::new(6.4, 40.6, 1.0);
    m.bar([2.6, 40.6, 2.0], [g.x - 0.4, g.y, g.z + 0.4], 1.0, k.joint, W);
    m.joint(GONG, g.into(), |m| m.lathe(g.into(), [1.0, 0.0, 0.0], &[[2.7, -0.5], [2.6, 0.2], [1.5, 1.1], [0.0, 1.4]], 9, "brass", OILED));
    m.joint(HAMMER, [4.2, 44.4, 1.4], |m| {
        m.horn(&[[4.2, 44.4, 1.4], [5.0, 43.2, 0.0], [5.0, 42.0, -0.8]], &[0.3, 0.3, 0.8], 5, "steel_dark", W);
    });
    m.joint(TICKET, [-4.6, 31.4, -1.6], |m| {
        m.b(-4.6, 29.4, -1.6, 0.2, 2.0, 0.2, "copper");
        m.b(-4.6, 25.4, -1.6, 3.6, 4.2, 0.24, "paper");
        m.decal([[-2.9, 29.5, -1.76], [-2.9, 25.5, -1.76], [-6.3, 25.5, -1.76], [-6.3, 29.5, -1.76]], "bio_tag", W);
    });
}

fn halt(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    vec![Beat::of(HIT, r.below(3) as u8, r.range(0.5, 0.75)), Beat::of(RING, r.below(4) as u8, r.range(1.3, 2.2)), Beat::of(STARE, r.below(4) as u8, r.range(0.8, 1.2)), Beat::of(REST, r.below(3) as u8, r.range(0.6, 0.9))]
}
fn again(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let mut v = vec![Beat::of(TWIST, r.below(3) as u8, r.range(1.2, 1.6))];
    if r.chance(0.35) {
        // (it does not always want to)
        v.push(Beat::of(GIVES, r.below(3) as u8, r.range(0.4, 0.6)));
        v.push(Beat::of(TWIST, 3 + r.below(3) as u8, r.range(0.7, 1.0)));
    }
    v.push(Beat::of(OUT, r.below(3) as u8, r.range(0.5, 0.7)));
    v.push(Beat::of(SHUT, r.below(4) as u8, r.range(1.4, 1.9)));
    v
}
/// How far in the knob is, how far round, and how far open the light over it.
fn knob(c: &Cue) -> (f32, f32, f32) {
    // it has been hit, and nobody has let it out since
    let held = (c.way == 0 && c.run < 0.5) as u8 as f32;
    match c.beat.what {
        HIT => (thud((c.k * 2.6).min(1.0)), 0.0, 0.0),
        RING => (1.0, 0.0, 0.25 * c.from(0.4, 1.0)),
        STARE => (1.0, 0.0, 0.25 + 0.75 * thud(((c.k - 0.1) / 0.6).clamp(0.0, 1.0))),
        REST => (1.0, 0.0, 1.0),
        TWIST => (1.0 - 0.06 * c.from(0.5, 1.0), ease(c.k), 1.0),
        GIVES => (0.94 + 0.06 * c.from(0.0, 0.3), 1.0 - thud((c.k * 1.6).min(1.0)), 1.0),
        OUT => (1.0 - thud(((c.k - 0.1) / 0.8).clamp(0.0, 1.0)), 1.0, 1.0),
        SHUT => (0.0, 1.0 - c.from(0.2, 0.7), 1.0 - c.from(0.3, 0.85)),
        // it looks out from under its lid at whoever comes near: they might be wanting it
        _ => (held, 0.0, held.max(c.eye.map_or(0.0, |e| 0.30 * ease(1.0 - (((e - LIGHT).length() - 30.0) / 70.0).clamp(0.0, 1.0)))) * (1.0 - 0.8 * hump(((c.now * 0.19).fract() * 14.0).min(1.0)))),
    }
}
fn stop_pose(c: &Cue, j: &mut Joints) {
    let (deep, round, open) = knob(c);
    let live = c.run.clamp(0.0, 1.0);
    let hum = 0.05 * live * c.sway(11.0, 0.0);
    j.slide(KNOB, INTO * (1.9 * deep) + Vec3::X * hum);
    j.turn(KNOB, -INTO, 70.0 * round);
    // (the cage rings with it)
    let blow = match c.beat.what { HIT => (-4.0 * c.k).exp() * (c.since() * 70.0).sin(), OUT => 0.4 * (-4.0 * c.k).exp() * (c.since() * 60.0).sin(), _ => 0.0 };
    j.turn(CAGE, Vec3::Z, 2.4 * blow + 0.25 * live * c.sway(9.0, 0.3)).turn(CAGE, Vec3::X, 1.6 * blow);
    let slit = 0.10 + 0.90 * open;
    j.turn(BROW[1], Vec3::X, 74.0 * slit).turn(BROW[0], Vec3::X, -58.0 * slit);
    let ring = match c.beat.what { RING => 1.0 - c.from(0.75, 1.0), HIT => c.from(0.6, 1.0), SHUT => c.over(0.80, 0.84, 0.90, 1.0), _ => 0.0 };
    let beat = (c.since() * 15.0).sin();
    j.turn(HAMMER, Vec3::X, -26.0 * ring * beat.max(0.0) + 1.0 * c.sway(0.8, 0.0));
    j.turn(GONG, Vec3::Z, 3.0 * ring * (c.since() * 48.0).sin());
    j.turn(TICKET, Vec3::X, 4.0 * c.sway(0.37, 0.0) + 24.0 * blow).turn(TICKET, Vec3::Y, 9.0 * c.sway(0.13, 0.2));
}
fn stop_fx(c: &Cue, _: &Joints, out: &mut Vec<Fx>) {
    let (_, _, open) = knob(c);
    if open > 0.04 {
        // round and round, as such a light does
        let turn = if matches!(c.beat.what, STARE | REST) || c.is(IDLE) && open > 0.6 { 0.62 + 0.38 * c.sway(1.1, 0.0) } else { 1.0 };
        out.push(Fx { what: Stuff::Glow, at: LIGHT + Vec3::NEG_Z * 3.0, way: Vec3::X * (24.0 + 76.0 * open), much: 0.9 * open * turn, hue: 0xFF3420 });
    }
    if c.is(HIT) && c.k < 0.3 {
        out.push(Fx { what: Stuff::Dust, at: KNOB_AT, way: Vec3::new(0.0, -8.0, -10.0), much: 0.3 * (1.0 - c.k * 3.3), hue: 0x8A7060 });
    }
}
fn stop_heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        HIT => &[Heard(0.04, "thud", 0.7), Heard(0.10, "rattle", 0.4)],
        RING => &[Heard(0.0, "bell", 0.9), Heard(0.24, "bell", 0.8), Heard(0.48, "bell", 0.7), Heard(0.72, "bell", 0.5)],
        STARE => &[Heard(0.10, "iris", 0.4), Heard(0.40, "klaxon", 0.6)],
        TWIST => &[Heard(0.10, "ratchet", 0.4), Heard(0.60, "strain", 0.3)],
        GIVES => &[Heard(0.30, "click", 0.4)],
        OUT => &[Heard(0.12, "pop", 0.6)],
        SHUT => &[Heard(0.34, "iris", 0.4), Heard(0.82, "bell", 0.5)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 2] = [
    Rig {
        kind: p::CONSOLE,
        draw: frame,
        calls: "the desk",
        says: "Everything in the building can be done from here, by somebody who has been shown how. Some of it is done without them.",
        ways: &[
            Way { calls: "stop everything", says: "Every rail, every belt, every machine, where it is. Whoever is in one stays in it.", plan: all_stop },
            Way { calls: "start again", says: "All of it goes on from where it was.", plan: go_on },
            Way { calls: "faster", says: "One tooth more. It can stand it. They have less time to look about.", plan: quicker },
            Way { calls: "slower", says: "One tooth less. Nobody is let go by it.", plan: slower },
            Way { calls: "all of them down", says: "There is a seal on that lever. It sends down everybody who is on the rail, whatever has been decided about them.", plan: everybody },
        ],
        pose,
        hold: no_hold,
        fx,
        feels: unfelt,
        heard,
        hum: Some(("hum_coil", 0.2)),
        places: 0,
        ports: &[],
        solid: &[[-50.0, 0.0, -10.0, -22.0, 40.0, 24.0], [-24.0, 0.0, 6.0, 24.0, 48.0, 24.0], [22.0, 0.0, -12.0, 55.0, 40.0, 24.0], [-7.0, 0.0, -21.0, 7.0, 16.0, -7.0]],
    },
    Rig {
        kind: p::STOP_POST,
        draw: stop,
        calls: "the stop",
        says: "A red knob in a cage. It stops what is nearest, at once.",
        ways: &[Way { calls: "stop", says: "It stops where it is.", plan: halt }, Way { calls: "go on", says: "The knob has to be turned, and then it comes out by itself; and it goes on.", plan: again }],
        pose: stop_pose,
        hold: no_hold,
        fx: stop_fx,
        feels: unfelt,
        heard: stop_heard,
        hum: None,
        places: 0,
        ports: &[],
        solid: &[[-6.0, 0.0, -5.0, 6.0, 46.0, 7.0]],
    },
];
