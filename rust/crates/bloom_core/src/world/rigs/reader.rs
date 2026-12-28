//! A chair for somebody who is only a head, and a mouth that says what is in there.
//!
//! It was made by a dentist, for people who had something to confess and would not. There is a high back of vertebrae, with ears to it, and through one of them one can be spoken to and not
//! seen. There is a seat, and nobody is on it. There are arms, and they are arms, and lie where arms lie; the hands on the ends of them are stuffed with horsehair. Behind the head stands a
//! wheel of cards, like the light behind a saint, and that is everything they know. Over it hangs a hood, which is a hand as well, and has eight fingers.
//!
//! As long as nothing is going on the hands do what theirs would do, if they had any: they hold on when somebody is afraid, they lie open when they sleep. One gets used to them, and forgets
//! whose they are. Then the hood comes down, and feels along the skull until it has found the seam. And if there is something that they would rather not have read out, and they turn away,
//! the hands come up from the arms of the chair and turn their face to the front again, as one does with a child. They are very gentle.
//!
//! What reads is a mouth on a stalk. It is of brass, and has lips made of plates. It clears its throat first. It has never been in any of the places it talks about, and it does all the
//! voices. What there is to be afraid of is the last of those, for that is one's own, and it is said before one's own mouth.
//!
//! When there is nobody in it, and somebody comes near, it pats the seat.

use super::shapes::{Skin, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::{hash01, Rng};
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats: what it remembers is read aloud
const COME: u8 = 1;
const FEEL: u8 = 2;
const SEAM: u8 = 3;
const CLEAR: u8 = 4;
const READ: u8 = 5;
const BREATH: u8 = 6;
const SHY: u8 = 7;
const OUT: u8 = 8;
const GIVE: u8 = 9;
const REST: u8 = 10;
// ---- a name is looked for
const FLIP: u8 = 11;
const NOT: u8 = 12;
const BACK: u8 = 13;
const DRAW: u8 = 14;
const NAME: u8 = 15;
const AWAY: u8 = 16;
// ---- and what it dreams
const DUSK: u8 = 17;
const DRIFT: u8 = 18;
const WHISPER: u8 = 19;
const START: u8 = 20;
const DAWN: u8 = 21;
/// for whoever stands there on their own feet (`begins`)
const STOOD: u8 = 22;

// ---- the joints
/// what goes up and down the back, with the collar on it; and the collar, that turns
const LIFT: u8 = 1;
const COLLAR: u8 = 2;
const PAN: u8 = 3;
/// the hood: two lengths, and the palm; and its fingers, of two lengths each
const HOOD: [u8; 3] = [4, 5, 6];
const FINGER: u8 = 7;
/// the arms of the chair: shoulder, elbow, wrist, and the fingers
const ARM: [[u8; 4]; 2] = [[23, 24, 25, 26], [27, 28, 29, 30]];
/// the mouth: shoulder, elbow, and the horn; its lips, and what is behind them
const MOUTH: [u8; 3] = [31, 32, 33];
const UPPER: u8 = 34;
const LOWER: u8 = 35;
const TONGUE: u8 = 36;
const DRUM: u8 = 37;
const PAPER: u8 = 38;
const PEN: u8 = 39;
const WHEEL: u8 = 40;
const CARD: u8 = 41;
const LAMP: u8 = 42;
/// a sheet that is torn off; and what the mouth stands on, which can be drawn out
const NOTE: u8 = 43;
const STEM: u8 = 44;

/// Where the end of the neck is of whoever is only a head; and how high over the end of it the middle of the wheel is, and the palm of the hood when it has them.
const NECK: Vec3 = Vec3::new(0.0, 60.0, 2.0);
const HALO: f32 = 10.5;
const OVER: f32 = 19.4;
/// The hood, as it hangs when it wants nothing.
const BOOM: [Vec3; 3] = [Vec3::new(0.0, 87.0, 35.0), Vec3::new(0.0, 104.6, 24.0), Vec3::new(0.0, 97.0, 3.0)];
/// The arms on the right of whoever sits there. The other is the same the other way round.
const SHOULDER: Vec3 = Vec3::new(17.0, 57.0, 21.0);
const ELBOW: Vec3 = Vec3::new(20.5, 41.0, 11.0);
const WRIST: Vec3 = Vec3::new(19.0, 41.6, -11.0);
/// What the mouth is on; and how far the middle of the lips is from the end of that.
const STALK: [Vec3; 3] = [Vec3::new(31.0, 46.0, 4.0), Vec3::new(38.0, 58.0, -10.0), Vec3::new(27.0, 50.0, -24.0)];
const LIPS: f32 = 13.4;
/// The drum with the paper on it, where that is torn off, and the lamp.
const ROLL: Vec3 = Vec3::new(31.0, 31.0, -6.0);
const TORN: Vec3 = Vec3::new(31.0, 27.6, -12.4);
const SHINE: Vec3 = Vec3::new(-23.0, 90.0, -8.0);
/// So many cards.
const CARDS: usize = 15;

fn side(v: Vec3, q: f32) -> Vec3 {
    Vec3::new(v.x * q, v.y, v.z)
}
/// So many degrees round from the front, to the right of whoever sits there.
fn round(a: f32) -> Vec3 {
    let (s, c) = a.to_radians().sin_cos();
    Vec3::new(s, 0.0, -c)
}
/// Where the fingers of the hood are round it, and how long each of them is: the two in front are shorter, for they are to end over the eyes and not in them.
fn finger(i: usize) -> (f32, f32) {
    (22.5 + 45.0 * i as f32, if i == 0 || i == 7 { 0.66 } else { 1.0 })
}
/// Its root, its knuckle and its end: how far out from the middle of the palm, and how far over that.
fn joints_of(long: f32) -> [Vec2; 3] {
    [Vec2::new(6.8, -2.4), Vec2::new(6.8 + 4.6 * long, -2.4 - 2.2 * long), Vec2::new(6.8 + 2.4 * long, -2.4 - 13.0 * long)]
}

// ---------------------------------------------------------------------------------------- shapes

/// So many squares each way through wherever `f` says, both of them 0..1: from the left to the right of whoever looks at the outside of it, and from below upwards. Its picture goes
/// on from one to the next. `both`: it is as thin as cloth, and has an inside.
fn sheet(m: &mut M, [nu, nv]: [usize; 2], both: bool, t: &str, c: Rgb, f: impl Fn(f32, f32) -> Vec3) {
    let at = |i: usize, j: usize| f(i as f32 / nu as f32, j as f32 / nv as f32);
    let wide: f32 = (0..nu).map(|i| at(i + 1, nv / 2).distance(at(i, nv / 2))).sum();
    let high: f32 = (0..nv).map(|j| at(nu / 2, j + 1).distance(at(nu / 2, j))).sum();
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let (mut v, mut uv) = (vec![], vec![]);
    for j in 0..nv {
        for i in 0..nu {
            let p = [at(i, j + 1), at(i, j), at(i + 1, j), at(i + 1, j + 1)];
            let n = (p[1] - p[0]).cross(p[2] - p[1]) + (p[2] - p[1]).cross(p[3] - p[2]);
            if n.length_squared() < 1e-6 {
                continue;
            }
            for q in p {
                (lo, hi) = (lo.min(q), hi.max(q));
            }
            let (a, b) = ([i as f32, i as f32 + 1.0].map(|k| k / nu as f32 * wide / 32.0), [(nv - j - 1) as f32, (nv - j) as f32].map(|k| k / nv as f32 * high / 32.0));
            let u = [[a[0], b[0]], [a[0], b[1]], [a[1], b[1]], [a[1], b[0]]].map(Vec2::from);
            // (there is something between the two sides of it, or each would shine through the other)
            let thin = n.normalize() * if both { 0.05 } else { 0.0 };
            v.push((p.map(|q| q + thin), 0.0));
            uv.push(u);
            if both {
                v.push(([p[3], p[2], p[1], p[0]].map(|q| q - thin), 0.0));
                uv.push([u[3], u[2], u[1], u[0]]);
            }
        }
    }
    let from = m.q.len();
    m.faces((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(0.2)), Quat::IDENTITY, t, c, v);
    for (q, uv) in m.q[from..].iter_mut().zip(uv) {
        q.uv = uv;
    }
}
/// A pipe through so many points, open at both ends: for whatever begins in one thing and ends in another.
fn cord(m: &mut M, pts: &[Vec3], r: &[f32], n: usize, t: &str, c: Rgb) {
    let way = |i: usize| (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::Y);
    let mut x = way(0).any_orthonormal_vector();
    let rings: Vec<Vec<Vec3>> = pts.iter().enumerate().map(|(i, at)| {
        // (carried along, so that it does not twist where it bends)
        let w = way(i);
        x = (x - w * x.dot(w)).normalize_or(w.any_orthonormal_vector());
        let (z, r) = (x.cross(w), r[i.min(r.len() - 1)]);
        (0..n).map(|k| { let (s, c) = ((k as f32 + 0.5) / n as f32 * TAU).sin_cos(); *at + (x * c + z * s) * r }).collect()
    }).collect();
    let (mut from, mut v) = (0.0, vec![]);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for (i, w) in rings.windows(2).enumerate() {
        for k in 0..n {
            let j = (k + 1) % n;
            v.push(([w[1][k], w[0][k], w[0][j], w[1][j]], from));
            (lo, hi) = (lo.min(w[0][k]).min(w[1][k]), hi.max(w[0][k]).max(w[1][k]));
        }
        from += pts[i].distance(pts[i + 1]);
    }
    m.faces((lo + hi) * 0.5, (hi - lo) * 0.5, Quat::IDENTITY, t, c, v);
}
/// A length of an arm: a knob at each end of it, and thin between.
fn bone(m: &mut M, a: Vec3, b: Vec3, r: f32, n: usize, t: &str, c: Rgb) {
    cord(m, &[a, a.lerp(b, 0.14), a.lerp(b, 0.42), a.lerp(b, 0.86), b], &[r * 0.8, r * 1.15, r * 0.62, r * 1.0, r * 0.7], n, t, c);
}
/// What an arm turns on.
fn hub(m: &mut M, at: Vec3, axis: Vec3, half: f32, r: f32, t: &str, c: Rgb) {
    m.horn(&[(at - axis * half).into(), (at + axis * half).into()], &[r, r * 0.94], 6, t, c);
}

/// What it is covered with, for whoever has bought it.
struct Cover {
    hide: (&'static str, Rgb),
    base: (&'static str, Rgb),
    trim: (&'static str, Rgb),
    lips: (&'static str, Rgb),
    card: (&'static str, Rgb),
    tabs: [Rgb; 4],
    light: Rgb,
    /// what is lit at the edge of things, if anything is
    line: Option<Rgb>,
}
fn cover(k: &Skin) -> Cover {
    let (hide, base, trim, lips) = match (k.tier, k.kuro) {
        (0, _) => (("leather", hx(0xA88878)), ("rust_plate", W), ("rust_plate", hx(0xF0D8C0)), ("copper", hx(0xA88070))),
        (1, false) => (("leather", hx(0xB07868)), ("crackle", hx(0xD0C4A4)), ("brass", hx(0xB0A080)), ("copper", hx(0xC8A090))),
        (_, false) => (("leather", hx(0xC06858)), ("ceramic", if k.tier > 2 { W } else { hx(0xE4DCCC) }), ("brass", W), ("copper", hx(0xF0C0B0))),
        (1, true) => (("leather", hx(0x6A6468)), ("steel_dark", W), ("steel", W), ("red_lacquer", hx(0xD0B0B0))),
        (_, true) => (("leather", hx(0x524C54)), ("cladding_black", W), ("brushed", W), ("red_lacquer", W)),
    };
    let lit = k.kuro && k.tier > 0;
    let tabs = if lit { [0xFF4FA0, 0x40E0D0, 0x282830, 0xF0F0F0] } else { [0xC85038, 0x6C9A60, 0x5480AC, 0xD8AC48] }.map(hx);
    Cover { hide, base, trim, lips, tabs, card: if lit { ("holo", W) } else { ("ledger_page", hx(0xF4E8CC)) }, light: if k.kuro { hx(0xD0F0FF) } else { hx(0xFFE2B0) }, line: lit.then_some(hx(0xFF4FA0)) }
}

// ---------------------------------------------------------------------------------------- how it is made

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let d = cover(&k);
    let on = f > 0.5;
    foot(m, &k, &d, on);
    back(m, &k, &d);
    ears(m, &k, &d);
    lift(m, &k, &d, on);
    m.joint(PAN, [0.0, 37.0, 13.0], |m| pan(m, &k, &d));
    hood(m, &k, &d, on);
    for (i, q) in LR.into_iter().enumerate() {
        arm(m, i, q, &k, &d);
    }
    desk(m, &k, &d, on);
    mouth(m, &k, &d);
    lamp(m, &k, &d, on);
    listener(m, &k, &d);
}

/// It stands on a foot like a horseshoe, open to the front: whoever still has feet stands in the middle of that.
fn foot(m: &mut M, k: &Skin, d: &Cover, on: bool) {
    let (t, c) = d.base;
    // (out from behind, round, and to the front)
    let way = |q: f32| [Vec3::new(0.0, 3.0, 35.0), Vec3::new(q * 14.0, 3.0, 34.0), Vec3::new(q * 21.0, 3.0, 26.0), Vec3::new(q * 22.0, 3.0, 8.0), Vec3::new(q * 20.0, 2.8, -10.0), Vec3::new(q * 17.6, 2.4, -20.0)];
    for q in LR {
        let p = way(q);
        let half = |i: usize, u: f32| {
            let a = (p[(i + 1).min(5)] - p[i.saturating_sub(1)]).normalize();
            let out = Vec3::new(a.z, 0.0, -a.x);
            // across the top of it, from one side of the floor to the other
            let (x, y) = [(-5.0f32, 0.0f32), (-4.2, 5.6), (4.2, 5.6), (5.0, 0.0)][(u * 3.0).round() as usize];
            let r = [1.5, 1.35, 1.1, 0.9, 0.75, 0.42][i];
            Vec3::new(p[i].x, 0.0, p[i].z) + out * x * r + Vec3::Y * y * (0.55 + 0.45 * r)
        };
        sheet(m, [3, 5], false, t, c.scale(0.96), |u, v| half((v * 5.0).round() as usize, if q > 0.0 { 1.0 - u } else { u }));
        m.round([q * 22.0, 0.0, 14.0], [q * 22.0, 1.2, 14.0], 5.4, 5.2, 7, "rubber", RUB);
        // it ends in a claw, as such things do
        let end = p[5];
        for (n, a) in [-34.0f32, 0.0, 34.0].into_iter().enumerate() {
            let way = round(q * 8.0 + a);
            let l = if n == 1 { 1.0 } else { 0.86 };
            cord(m, &[end + Vec3::new(0.0, 0.6, 1.4) + way * 0.4, end + way * 3.6 * l + Vec3::Y * 0.9, end + way * 6.4 * l - Vec3::Y * 0.4, end + way * 8.0 * l - Vec3::Y * 2.0], &[2.0, 1.7, 1.2, 0.2], 4, d.trim.0, d.trim.1);
        }
    }
    // ---- a ram, from when it was still a chair that one pumped up; and a pedal for that
    m.round([0.0, 6.0, 31.0], [0.0, 24.0, 31.0], 6.4, 5.6, 9, t, c);
    m.round([0.0, 24.0, 31.0], [0.0, 25.6, 31.0], 6.6, 6.6, 9, d.trim.0, d.trim.1);
    m.round([0.0, 25.0, 31.0], [0.0, 38.0, 31.0], 3.4, 3.4, 8, "brushed", W);
    m.taper([24.0, 4.0, 18.0], [33.0, 5.4, 15.0], [3.0, 1.6], [6.0, 1.2], 0.0, d.trim.0, d.trim.1);
    if on {
        m.glow(-18.4, 3.4, -20.6, 1.6, 1.0, 1.0, "lamp_white", d.line.unwrap_or(d.light));
    }
    for q in LR {
        // what it is fed by
        cord(m, &[Vec3::new(q * 9.0, 4.0, 36.0), Vec3::new(q * 12.0, 24.0, 40.0), Vec3::new(q * 8.0, 46.0, 38.0), Vec3::new(q * 10.0, 70.0, 37.0), Vec3::new(q * 4.0, 88.0, 38.0)], &[1.7, 1.9, 1.7, 1.6, 1.4], 5, k.hose, RUB);
    }
}

/// Vertebrae, and every other one of them has a wing to each side; and before them something to lean on, for whoever has a back.
fn back(m: &mut M, k: &Skin, d: &Cover) {
    let line = |y: f32| Vec3::new(0.0, y, 29.0 - 5.0 * ((y - 34.0) / 66.0 * PI).sin());
    cord(m, &[line(32.0), line(48.0), line(64.0), line(80.0), line(96.0)], &[4.4, 4.6, 4.4, 4.0, 3.2], 6, "vertebrae", k.tint);
    for i in 0..9 {
        let y = 35.0 + 7.0 * i as f32;
        let (o, big) = (line(y), 1.0 - 0.045 * i as f32);
        cord(m, &[o + Vec3::Z * 3.0, o + Vec3::new(0.0, -3.6, 9.4) * big], &[2.6 * big, 0.3], 3, k.bone, k.tint.scale(0.9));
        if i % 2 == 0 {
            for q in LR {
                cord(m, &[o + Vec3::new(q * 2.0, 0.0, 0.0), o + Vec3::new(q * 9.0, 2.6, 1.0) * big, o + Vec3::new(q * 13.4, 1.0, -7.0) * big], &[2.4 * big, 1.9 * big, 0.5], 4, k.bone, k.tint.scale(0.96));
            }
        }
    }
    // ---- what one leans on: three cushions, one over the other, with two buttons in each
    for (i, (y, h, w)) in [(38.0f32, 13.0f32, 12.6f32), (51.2, 12.0, 13.4), (63.4, 11.0, 12.0)].into_iter().enumerate() {
        let z = line(y + h * 0.5).z - 5.0;
        let at = |u: f32, v: f32| {
            let (a, b) = (1.0 - 2.0 * u, 2.0 * v - 1.0);
            Vec3::new(a * w * (1.0 - 0.10 * b * b), y + h * 0.5 + b * h * 0.5 * (1.0 - 0.12 * a * a), z - 4.2 * (1.0 - a.powi(4)).max(0.0).sqrt() * (1.0 - b.powi(4)).max(0.0).sqrt())
        };
        sheet(m, [4, 3], false, d.hide.0, d.hide.1.scale([0.82, 0.94, 1.0][i]), at);
        for q in LR {
            m.round([q * 5.4, y + h * 0.5, z - 3.6], [q * 5.4, y + h * 0.5, z - 4.7], 0.8, 0.6, 5, d.trim.0, d.trim.1);
        }
    }
    m.taper([0.0, 36.0, 24.0], [0.0, 76.0, 23.0], [22.0, 3.0], [20.0, 3.0], 0.0, "dark_planks", W);
    // ---- two rods, that whatever holds the neck goes up and down on
    for q in LR {
        cord(m, &[Vec3::new(q * 2.6, 40.0, 14.6), Vec3::new(q * 2.6, 92.0, 17.6)], &[0.8], 4, "blued", hx(0xC8C8D0));
    }
    // ---- and over the top of it a rail, with a knob at each end
    cord(m, &[Vec3::new(-19.0, 86.0, 21.0), Vec3::new(-12.0, 91.0, 25.0), Vec3::new(0.0, 94.0, 27.0), Vec3::new(12.0, 91.0, 25.0), Vec3::new(19.0, 86.0, 21.0)], &[1.6, 2.0, 2.6, 2.0, 1.6], 6, k.bone, k.tint);
    for q in LR {
        m.lathe([q * 20.0, 85.0, 20.0], [q * 0.8, 0.7, -0.4], &[[0.1, -1.4], [2.2, 0.0], [2.4, 1.8], [0.0, 3.8]], 7, d.trim.0, d.trim.1);
    }
}

/// The ears of the chair. Through the one of them one can be spoken to, and not seen; that was thought to be a help.
fn ears(m: &mut M, k: &Skin, d: &Cover) {
    for q in LR {
        // two ribs to each side, from the back round to the front, and what is stretched between them
        let low = [Vec3::new(q * 9.0, 50.0, 24.0), Vec3::new(q * 18.0, 50.0, 18.0), Vec3::new(q * 20.6, 52.0, 6.0), Vec3::new(q * 18.6, 55.0, -4.0)];
        let high = [Vec3::new(q * 9.0, 78.0, 25.0), Vec3::new(q * 18.0, 82.0, 19.0), Vec3::new(q * 20.4, 82.0, 8.0), Vec3::new(q * 18.6, 77.0, 0.0)];
        cord(m, &low, &[2.0, 2.3, 1.9, 0.6], 5, k.bone, k.tint);
        cord(m, &high, &[2.0, 2.2, 1.8, 0.6], 5, k.bone, k.tint);
        cord(m, &[low[3], low[3].lerp(high[3], 0.5) - Vec3::Z * 1.6, high[3]], &[0.8, 1.3, 0.8], 4, k.bone, k.tint);
        let at = |u: f32, v: f32| {
            let i = (u * 2.0).round() as usize + 1;
            low[i].lerp(high[i], v)
        };
        if q < 0.0 {
            sheet(m, [2, 1], true, "grate", hx(0xC8A888), |u, v| at(1.0 - u, v));
        } else {
            sheet(m, [2, 1], true, d.hide.0, d.hide.1.scale(0.72), at);
        }
    }
}

/// What the neck is held by: it comes from behind, and there is nothing under it. The wheel with the cards goes along.
fn lift(m: &mut M, k: &Skin, d: &Cover, on: bool) {
    m.joint(LIFT, [0.0, NECK.y, 16.0], |m| {
        let [x, y, z] = NECK.to_array();
        m.b(x, y - 5.0, 14.6, 10.0, 7.6, 4.0, k.joint);
        for q in LR {
            m.round([q * 5.0, y - 1.2, 14.4], [q * 6.6, y - 1.2, 14.4], 2.2, 1.9, 6, d.trim.0, d.trim.1);
        }
        cord(m, &[Vec3::new(x, y - 2.4, 13.0), Vec3::new(x, y - 3.4, 9.0), Vec3::new(x, y - 3.0, 6.0)], &[2.7, 2.2, 2.4], 6, k.bone, k.tint);
        m.joint(COLLAR, NECK.into(), |m| {
            m.lathe(NECK.into(), [0.0, 1.0, 0.0], &[[2.4, -3.4], [4.8, -2.6], [5.0, -0.4], [2.7, -0.1]], 9, d.trim.0, d.trim.1);
            m.lathe(NECK.into(), [0.0, 1.0, 0.0], &[[3.0, 0.5], [2.4, -0.1], [2.4, -2.4]], 9, d.hide.0, d.hide.1);
            m.mat(x, y - 0.3, z, 4.0, 4.0, 0.0, "copper", W);
            if on {
                m.glow(x, y - 2.4, z - 4.8, 1.8, 0.8, 0.5, "lamp_white", d.line.unwrap_or(d.light));
            }
        });
        // ---- everything they know, a card to each
        let o = Vec3::new(0.0, y + HALO, 14.4);
        m.joint(WHEEL, o.into(), |m| {
            m.round((o + Vec3::Z * 1.2).into(), (o - Vec3::Z * 1.4).into(), 4.2, 3.6, 9, d.trim.0, d.trim.1);
            for i in 0..CARDS {
                card(m, d, o, i as f32 * 360.0 / CARDS as f32, i);
            }
        });
        m.joint(CARD, (o + Vec3::Y * 12.0).into(), |m| card(m, d, o + Vec3::Z * 0.4, 0.0, 3));
    });
}
/// One of them: it stands on the rim of the wheel, a little across, so that each lies over the next.
fn card(m: &mut M, d: &Cover, o: Vec3, a: f32, i: usize) {
    let (s, c) = a.to_radians().sin_cos();
    let (up, along) = (Vec3::new(s, c, 0.0), Vec3::new(-c, s, 0.0));
    let j = 1.0 + 0.10 * (m.s.h(520 + i as i64) - 0.5);
    let at = |x: f32, r: f32, z: f32| (o + along * x + up * r - Vec3::Z * z).to_array();
    let tint = d.card.1.scale(0.86 + 0.16 * m.s.h(540 + i as i64));
    let from = m.q.len();
    m.film([at(3.4, 17.0 * j, 0.7), at(2.2, 4.0, 0.2), at(-2.2, 4.0, -0.8), at(-3.4, 17.0 * j, -1.4)], d.card.0, tint);
    // (each has something else written on it)
    let v = (i * 5 % 11) as f32 / 32.0;
    for q in &mut m.q[from..] {
        q.uv = q.uv.map(|u| Vec2::new(u.x * 0.6 + 0.2, u.y + v));
    }
    // and a tab, by which it is found: what for, only it knows
    let (x, r, c) = ([2.2f32, 0.2, -1.8][i % 3], 16.8 * j, d.tabs[i * 7 % 4]);
    m.film([at(x + 0.9, r + 1.7, 0.5 - 0.3 * x), at(x + 1.0, r, 0.5 - 0.3 * x), at(x - 1.0, r, 0.5 - 0.3 * x), at(x - 0.9, r + 1.7, 0.5 - 0.3 * x)], if d.line.is_some() { "plastic" } else { "leather" }, c);
}

/// The seat. There is nobody on it. It is let down when somebody comes who has a body, and hangs behind their legs.
fn pan(m: &mut M, k: &Skin, d: &Cover) {
    let at = |u: f32, v: f32| {
        let (a, b) = (1.0 - 2.0 * u, v);
        // (somebody has sat on it for a long time)
        let worn = 1.5 * (1.0 - a * a) * (b * PI).sin();
        Vec3::new(a * (13.0 + 1.6 * (1.0 - b)), 39.6 - 3.6 * (1.0 - (1.0 - (2.0 * b - 1.0).powi(6)).max(0.0).sqrt()) - worn - 1.6 * a.powi(4), -13.0 + 25.4 * b)
    };
    sheet(m, [4, 4], false, d.hide.0, d.hide.1, at);
    m.b(0.0, 33.6, -0.6, 25.0, 3.4, 24.0, "dark_planks");
    for q in LR {
        cord(m, &[Vec3::new(q * 13.0, 36.0, 12.4), Vec3::new(q * 14.6, 36.4, 0.0), Vec3::new(q * 13.4, 36.0, -12.0), Vec3::new(q * 8.0, 34.6, -14.6)], &[1.5, 1.8, 1.7, 0.8], 5, k.bone, k.tint);
    }
    m.bolts([-10.0, 35.2, -12.8], [10.0, 35.2, -12.8], 5, 1.1, [0.0, 0.0, -1.0]);
}

/// A hand, and it has eight fingers. It hangs over them by the wrist.
fn hood(m: &mut M, k: &Skin, d: &Cover, on: bool) {
    let [a, b, c] = BOOM;
    m.joint(HOOD[0], a.into(), |m| {
        hub(m, a, Vec3::X, 4.0, 3.6, k.joint, W);
        cord(m, &[a, a.lerp(b, 0.5) + Vec3::new(0.0, 1.0, 2.2), b], &[3.4, 3.0, 2.8], 6, "vertebrae", k.tint);
        for h in [0.25f32, 0.7] {
            let o = a.lerp(b, h) + Vec3::new(0.0, 1.0, 1.6);
            cord(m, &[o, o + Vec3::new(0.0, 3.0, 6.0)], &[2.2, 0.3], 3, k.bone, k.tint);
        }
        m.joint(HOOD[1], b.into(), |m| {
            hub(m, b, Vec3::X, 3.4, 3.0, d.trim.0, d.trim.1);
            cord(m, &[b, b.lerp(c, 0.5) + Vec3::Y * 2.4, c + Vec3::Y * 1.0], &[2.8, 2.6, 2.4], 6, "vertebrae", k.tint);
            for h in [0.3f32, 0.68] {
                let o = b.lerp(c, h) + Vec3::Y * 3.0;
                cord(m, &[o, o + Vec3::new(0.0, 5.6, 1.6)], &[2.0, 0.3], 3, k.bone, k.tint);
            }
            cord(m, &[b - Vec3::Y * 2.0, b.lerp(c, 0.5) - Vec3::Y * 4.4, c - Vec3::Y * 0.4], &[1.1], 4, k.hose, RUB);
            m.joint(HOOD[2], c.into(), |m| {
                // the palm: a cup, with leather in it, and a light in the middle of that
                m.lathe(c.into(), [0.0, 1.0, 0.0], &[[7.6, -4.4], [7.8, -2.4], [6.0, 1.0], [2.6, 2.8], [0.0, 3.0]], 10, d.base.0, d.base.1);
                m.lathe(c.into(), [0.0, 1.0, 0.0], &[[0.1, 0.4], [5.0, -0.6], [7.6, -4.4]], 10, d.hide.0, d.hide.1);
                if on {
                    m.glow(c.x, c.y - 0.9, c.z, 2.6, 0.7, 2.6, "lamp_warm", d.light);
                }
                for i in 0..8 {
                    let (a, long) = finger(i);
                    let [p, q, e] = joints_of(long).map(|v| c + round(a) * v.x + Vec3::Y * v.y);
                    let id = FINGER + 2 * i as u8;
                    m.joint(id, p.into(), |m| {
                        cord(m, &[p, p.lerp(q, 0.4) + Vec3::Y * 0.6, q], &[1.7, 1.2, 1.4], 5, k.bone, k.tint);
                        m.joint(id + 1, q.into(), |m| {
                            hub(m, q, round(a + 90.0), 1.3, 1.2, d.trim.0, d.trim.1);
                            let mid = q.lerp(e, 0.5) + round(a) * 1.0 * long;
                            cord(m, &[q, mid, e], &[1.15, 0.95, 0.5], 4, k.bone, k.tint.scale(1.05));
                            // (and what goes in is thinner than that)
                            cord(m, &[q.lerp(e, 0.9), e + (e - mid).normalize() * 2.6], &[0.45, 0.06], 3, "brushed", W);
                        });
                    });
                }
            });
        });
    });
}

/// An arm of the chair. It is upholstered, down to the ends of the fingers.
fn arm(m: &mut M, i: usize, q: f32, k: &Skin, d: &Cover) {
    let (a, b, c) = (side(SHOULDER, q), side(ELBOW, q), side(WRIST, q));
    let [s, e, w, fingers] = ARM[i];
    let bend = (b - a).cross(c - b).normalize();
    let (t, hide) = d.hide;
    m.joint(s, a.into(), |m| {
        hub(m, a, bend, 3.0, 3.4, k.joint, W);
        bone(m, a, b, 2.8, 5, k.bone, k.tint);
        m.joint(e, b.into(), |m| {
            hub(m, b, bend, 2.8, 2.6, d.trim.0, d.trim.1);
            bone(m, b, c, 2.0, 5, k.bone, k.tint);
            // a pad along the top of it, for somebody else's arm
            let pad = |u: f32, v: f32| {
                let (x, o) = ((1.0 - 2.0 * u) * 3.0, b.lerp(c, 0.10 + 0.78 * (1.0 - v)));
                o + Vec3::new(x, 3.6 - 1.7 * (2.0 * u - 1.0).powi(2) - 0.8 * (2.0 * v - 1.0).powi(4), 0.0)
            };
            sheet(m, [4, 3], false, t, hide.scale(1.04), pad);
            for z in [0.06f32, 0.90] {
                m.lathe(b.lerp(c, z).into(), (c - b).to_array(), &[[2.9, -0.7], [3.1, 0.0], [2.9, 0.7]], 7, d.trim.0, d.trim.1);
            }
            m.joint(w, c.into(), |m| {
                let at = |x: f32, y: f32, z: f32| c + Vec3::new(x * -q, y, -z);
                cord(m, &[at(0.0, 0.2, -1.0), at(0.0, 0.2, 1.4)], &[2.0, 2.2], 6, d.trim.0, d.trim.1);
                m.round(at(0.0, 3.0, 4.6).into(), at(0.0, 4.0, 4.7).into(), 0.9, 0.7, 5, d.trim.0, d.trim.1);
                // the back of the hand, and the ball of the thumb
                cord(m, &[at(0.0, 0.2, 0.6), at(0.0, 0.5, 3.0), at(0.0, 0.3, 6.4), at(0.0, -0.4, 7.4)], &[1.8, 2.9, 3.1, 1.8], 6, t, hide);
                cord(m, &[at(2.0, -0.4, 1.8), at(3.6, -1.2, 4.4), at(3.0, -2.2, 7.4), at(2.4, -2.6, 8.4)], &[1.0, 1.35, 1.0, 0.3], 5, t, hide.scale(0.94));
                m.joint(fingers, at(0.0, 0.0, 6.4).into(), |m| {
                    for x in [-2.5f32, -0.85, 0.85, 2.5] {
                        let l = 1.0 - 0.07 * x.abs();
                        cord(m, &[at(x, 0.1, 6.0), at(x * 1.06, 0.2, 6.0 + 3.4 * l), at(x * 1.04, -1.4, 6.0 + 6.4 * l), at(x, -2.4, 6.0 + 7.4 * l)], &[1.15, 1.2, 0.95, 0.25], 4, t, hide.scale(1.02));
                    }
                });
            });
        });
    });
}

/// What it writes down: a drum, a pen, and paper that runs into a basket.
fn desk(m: &mut M, k: &Skin, d: &Cover, on: bool) {
    let o = ROLL;
    // ---- a stalk out of the foot of the chair, for this and for the mouth
    cord(m, &[Vec3::new(22.0, 4.0, 10.0), Vec3::new(30.0, 8.0, 6.0), Vec3::new(31.4, 20.0, 5.0), Vec3::new(31.0, 34.0, 4.4), STALK[0] - Vec3::Y * 2.0], &[3.4, 3.0, 2.4, 2.2, 2.8], 6, k.bone, k.tint);
    m.round([o.x, STALK[0].y - 4.4, STALK[0].z], [o.x, STALK[0].y - 1.4, STALK[0].z], 3.6, 4.0, 8, d.trim.0, d.trim.1);
    for q in LR {
        cord(m, &[Vec3::new(o.x + q * 1.6, o.y - 9.0, o.z + 10.0), Vec3::new(o.x + q * 7.0, o.y - 7.0, o.z + 3.0), Vec3::new(o.x + q * 7.2, o.y, o.z)], &[1.5, 1.2, 1.6], 4, d.trim.0, d.trim.1);
    }
    m.joint(DRUM, o.into(), |m| {
        m.round([o.x - 5.6, o.y, o.z], [o.x + 5.6, o.y, o.z], 5.2, 5.2, 10, "ledger_page", hx(0xF4E8CC));
        for q in LR {
            m.round([o.x + q * 5.4, o.y, o.z], [o.x + q * 6.4, o.y, o.z], 5.9, 5.9, 8, d.trim.0, d.trim.1);
        }
    });
    m.joint(PEN, [o.x + 3.0, o.y + 9.0, o.z + 7.0], |m| {
        cord(m, &[Vec3::new(o.x + 3.0, o.y + 9.0, o.z + 7.0), Vec3::new(o.x + 1.4, o.y + 9.6, o.z + 1.0), Vec3::new(o.x, o.y + 5.3, o.z - 1.4)], &[0.8, 0.6, 0.12], 4, "brushed", W);
    });
    cord(m, &[Vec3::new(o.x + 3.0, o.y + 4.0, o.z + 10.0), Vec3::new(o.x + 3.0, o.y + 9.6, o.z + 7.0)], &[1.2, 1.0], 4, d.trim.0, d.trim.1);
    // ---- the paper. All of it is written the same way, so that it can run and nobody sees where it begins
    let hang = |y: f32| Vec3::new(o.x, y, o.z - if y > o.y { (5.4f32.powi(2) - (y - o.y).powi(2)).max(0.0).sqrt() } else { 5.4 + 1.6 * ((26.0 - y) / 26.0 * PI).sin().max(0.0) });
    let page = |m: &mut M, n: usize, from: f32, out: f32| {
        let first = m.q.len();
        sheet(m, [1, n], true, "ledger_page", hx(0xF4E8CC), |u, v| hang(from + LINE * n as f32 * v) + Vec3::new(4.4 - 8.8 * u, 0.0, -out));
        for q in &mut m.q[first..] {
            let lo = q.uv.iter().map(|v| v.y).fold(f32::MAX, f32::min);
            q.uv = q.uv.map(|v| Vec2::new(v.x + 0.1, v.y - lo));
        }
    };
    m.joint(PAPER, [o.x, o.y, o.z - 5.4], |m| page(m, 8, 3.0, 0.0));
    // a bar across it, that it is torn off against
    m.b(o.x, 27.5, o.z - 6.1, 13.4, 4.6, 0.6, d.trim.0);
    for q in LR {
        m.taper([o.x + q * 6.9, 28.2, o.z - 6.0], [o.x + q * 6.9, 30.4, o.z + 0.6], [0.7, 1.6], [0.7, 1.8], 0.0, d.trim.0, d.trim.1);
    }
    // (what is torn off lies before the rest of it, and is not seen before it is)
    m.joint(NOTE, TORN.into(), |m| page(m, 3, TORN.y - 3.0 * LINE, 0.3));
    m.lathe([o.x, 0.0, o.z - 7.0], [0.0, 1.0, 0.0], &[[0.1, 0.5], [6.6, 0.5], [8.0, 9.0], [7.4, 9.0], [6.0, 1.6]], 8, "wicker", hx(0xB09878));
    for i in 0..4 {
        // (it is read by nobody)
        let (y, j) = (2.4 + 1.7 * i as f32, m.s.h(560 + i) - 0.5);
        m.r(o.x + 3.0 * j, y, o.z - 7.0 + 2.0 * j, 8.6, 0.24, 6.6, [16.0 * if i % 2 == 0 { 1.0 } else { -1.0 }, 30.0 * j, 5.0 * j], "ledger_page", hx(0xF4E8CC).scale(0.86 + 0.04 * i as f32));
    }
    if on {
        m.glow(o.x, STALK[0].y - 3.6, STALK[0].z - 3.9, 1.4, 1.4, 0.8, "lamp_white", d.line.unwrap_or(d.light));
    }
}

/// It is of brass, and is on an arm, and looks at whoever it speaks to. Its lips are seven plates each, and each of those is pulled by itself.
fn mouth(m: &mut M, k: &Skin, d: &Cover) {
    let [a, b, c] = STALK;
    let bend = (b - a).cross(c - b).normalize();
    m.joint(STEM, a.into(), |m| {
        m.round((a - Vec3::Y * 18.0).into(), (a - Vec3::Y * 1.0).into(), 1.5, 1.5, 5, "brushed", W);
        shank(m, k, d, bend);
    });
}
fn shank(m: &mut M, k: &Skin, d: &Cover, bend: Vec3) {
    let [a, b, c] = STALK;
    let (t, brass) = d.trim;
    m.joint(MOUTH[0], a.into(), |m| {
        hub(m, a, bend, 2.8, 2.9, k.joint, W);
        bone(m, a, b, 2.2, 5, k.bone, k.tint);
        cord(m, &[a + Vec3::new(2.0, 1.0, 2.0), a.lerp(b, 0.5) + Vec3::new(4.0, -1.0, 2.4), b + Vec3::new(1.6, -1.0, 1.0)], &[1.1], 4, k.hose, RUB);
        m.joint(MOUTH[1], b.into(), |m| {
            hub(m, b, bend, 2.5, 2.3, t, brass);
            cord(m, &[b, b.lerp(c, 0.5) + Vec3::Y * 1.6, c], &[1.9, 1.5, 1.9], 5, "windpipe", hx(0xC8B8A0));
            m.joint(MOUTH[2], c.into(), |m| {
                let at = |x: f32, y: f32, f: f32| c + Vec3::new(x, y, -f);
                // ---- a horn, like the flower of a bindweed, and dark inside
                let ring = |u: f32, f: f32, r: f32| { let (s, c) = (-u * TAU).sin_cos(); let r = r * if (u * 12.0).round() as i32 % 2 == 0 { 1.0 } else { 1.0 - 0.006 * f }; at(-s * r * (1.0 + 0.010 * f), c * r * (1.0 - 0.008 * f), f) };
                const BELL: [[f32; 2]; 5] = [[-1.0, 1.9], [3.6, 1.9], [7.2, 3.1], [9.6, 5.2], [11.0, 8.2]];
                sheet(m, [12, 4], false, t, brass, |u, v| { let [f, r] = BELL[(v * 4.0).round() as usize]; ring(u, f, r) });
                const THROAT: [[f32; 2]; 3] = [[11.0, 8.1], [9.4, 4.3], [4.8, 0.1]];
                sheet(m, [12, 2], false, "red_lacquer", hx(0x6A3028), |u, v| { let [f, r] = THROAT[(v * 2.0).round() as usize]; ring(u, f, r) });
                sheet(m, [12, 1], false, t, brass, |u, v| if v < 0.5 { ring(u, 11.0, 8.2) } else { ring(u, 11.5, 7.3) });
                // ---- Lips, of seven plates each, that lie over one another from the corners to the middle. `t`: from the one corner to the other; `n`: which line along them, from below upwards
                let lip = |m: &mut M, upper: bool| {
                    let line = |t: f32, n: usize, lift: f32| {
                        let k = (1.0 - t.abs().powf(2.2)).max(0.0);
                        let (mid, full) = ((-(t / 0.20).powi(2)).exp(), k.powf(0.75));
                        let part = -0.42 * mid;
                        let (y, f) = match (upper, n) {
                            (true, 0) => (part + 1.1 * k, 10.4),
                            (true, 1) => (part + 0.08, 12.2 + 1.9 * k),
                            (true, 2) => (part + 0.08 + 1.6 * full, 12.5 + 2.5 * k),
                            (true, _) => (0.2 + (3.1 - 0.95 * mid) * full, 12.0 + 1.2 * k),
                            (false, 0) => (-0.3 - 3.9 * full, 11.6 + 0.9 * k),
                            (false, 1) => (part - 0.08 - 2.0 * full, 12.3 + 3.0 * k),
                            (false, 2) => (part - 0.08, 12.1 + 2.0 * k),
                            (false, _) => (part - 1.3 * k, 10.0),
                        };
                        at(-6.4 * t, y * (1.0 + 0.10 * lift), f + 0.34 * lift)
                    };
                    const AT: [f32; 8] = [-1.0, -0.70, -0.42, -0.15, 0.15, 0.42, 0.70, 1.0];
                    for i in 0..7 {
                        let (a, b) = (AT[i], AT[i + 1]);
                        // (the end that is nearer to the middle is over the next one)
                        let (a, b, la, lb) = match i { 0..=2 => (a, b + 0.03, 0.0, 1.0), 3 => (a, b, 0.0, 0.0), _ => (a - 0.03, b, 1.0, 0.0) };
                        sheet(m, [1, 3], false, d.lips.0, d.lips.1.scale(if i % 2 == 0 { 1.0 } else { 0.86 }), |u, v| line(a + (b - a) * u, (v * 3.0).round() as usize, la + (lb - la) * u));
                    }
                    // and what they are pulled by
                    for t in [-0.55f32, 0.0, 0.55] {
                        let up = if upper { 1.0 } else { -1.0 };
                        cord(m, &[line(t, if upper { 3 } else { 0 }, 0.0) - Vec3::Z * 0.3, at(-7.0 * t, up * 7.2 * (1.0 - 0.45 * t * t), 10.4)], &[0.34, 0.24], 3, "brushed", W);
                    }
                };
                // (and teeth, that were the keys of something)
                let row = |m: &mut M, up: f32| {
                    let from = m.q.len();
                    sheet(m, [4, 1], false, "piano", W, |u, v| { let a = (u - 0.5) * 2.2; at(-5.0 * a.sin(), up * (if up > 0.0 { 0.2 + 2.4 * v } else { 2.6 - 2.4 * v }), 7.8 + 3.0 * a.cos()) });
                    for (n, q) in m.q[from..].iter_mut().enumerate() {
                        let (a, b) = (n as f32 / 4.0, (n + 1) as f32 / 4.0);
                        q.uv = [[a, 0.74], [a, 0.97], [b, 0.97], [b, 0.74]].map(Vec2::from);
                    }
                };
                row(m, 1.0);
                m.joint(UPPER, at(0.0, 1.4, 9.0).into(), |m| lip(m, true));
                m.joint(LOWER, at(0.0, -1.0, 7.0).into(), |m| {
                    lip(m, false);
                    row(m, -1.0);
                });
                m.joint(TONGUE, at(0.0, -2.0, 4.0).into(), |m| m.taper(at(0.0, -2.2, 4.0).into(), at(0.0, -1.8, 10.4).into(), [2.6, 1.2], [4.6, 0.9], 0.0, "leather", hx(0xD04838)));
            });
        });
    });
}

/// A lamp, on a bracket of its own, so that they can see what is done.
fn lamp(m: &mut M, k: &Skin, d: &Cover, on: bool) {
    let o = SHINE;
    cord(m, &[Vec3::new(-20.0, 86.0, 20.0), Vec3::new(-28.0, 97.0, 9.0), Vec3::new(-25.0, 97.4, -3.0), o + Vec3::Y * 3.0], &[1.7, 1.4, 1.2, 1.3], 5, k.bone, k.tint);
    m.joint(LAMP, o.into(), |m| {
        m.lathe(o.into(), [0.0, 0.0, -1.0], &[[0.1, -4.4], [3.0, -3.8], [6.4, 1.0], [6.9, 4.0], [6.1, 3.8], [4.6, 0.8]], 10, d.base.0, d.base.1);
        m.glow = on;
        m.lathe(o.into(), [0.0, 0.0, -1.0], &[[4.7, 0.9], [2.4, 2.0], [0.0, 2.3]], 10, if on { "lamp_white" } else { "plastic" }, if on { d.light } else { hx(0x6A6860) });
        m.glow = false;
        for q in LR {
            cord(m, &[o + Vec3::new(q * 6.6, 0.0, -2.0), o + Vec3::new(q * 8.4, 0.0, -5.4)], &[0.7, 0.9], 4, d.trim.0, d.trim.1);
        }
    });
}

/// For whoever has come to listen: something to sit on, low down; and what has been left there by those who did.
fn listener(m: &mut M, k: &Skin, d: &Cover) {
    let o = Vec3::new(-26.0, 0.0, -30.0);
    for a in [20.0f32, 140.0, 260.0] {
        cord(m, &[o + Vec3::Y * 5.0, o + round(a) * 5.0 + Vec3::Y * 2.6, o + round(a) * 8.6], &[1.7, 1.4, 1.1], 4, k.bone, k.tint);
    }
    m.round([o.x, 4.0, o.z], [o.x, 11.0, o.z], 1.5, 1.5, 6, "brushed", W);
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[3.0, 10.4], [7.4, 11.0], [8.0, 13.0], [6.6, 14.8], [0.0, 14.0]], 9, d.hide.0, d.hide.1.scale(0.9));
    // ---- a tray, with a glass on it, and a mirror on a stick, and a handkerchief
    let t = Vec3::new(-31.0, 38.0, -4.0);
    cord(m, &[Vec3::new(-21.6, 4.0, 4.0), Vec3::new(-30.6, 8.0, 1.0), Vec3::new(-31.4, 24.0, -2.0), t], &[2.2, 1.7, 1.3, 1.6], 5, k.bone, k.tint);
    m.lathe(t.into(), [0.0, 1.0, 0.0], &[[2.0, -0.6], [6.6, 0.2], [7.2, 1.4], [6.6, 1.2], [0.0, 0.6]], 9, "brushed", W);
    m.b(t.x - 2.6, t.y + 0.7, t.z + 2.0, 2.6, 4.0, 2.6, "glass");
    m.b(t.x - 2.6, t.y + 0.9, t.z + 2.0, 2.1, 1.7, 2.1, "ice");
    cord(m, &[t + Vec3::new(4.4, 1.0, 3.4), t + Vec3::new(-0.6, 1.3, -3.4)], &[0.35, 0.3], 3, "brushed", W);
    m.r(t.x - 1.0, t.y + 1.5, t.z - 4.0, 2.4, 0.4, 2.4, [0.0, 30.0, 0.0], "glass_blue", W);
    m.r(t.x + 2.6, t.y + 1.1, t.z - 0.8, 4.2, 0.9, 3.4, [0.0, 24.0, 4.0], "cloth", hx(0xE8E4DC));
    // ---- a hat, over the knob of the chair. Nobody has been back for it
    let h = Vec3::new(21.4, 87.4, 18.6);
    m.lathe(h.into(), [0.34, 0.9, -0.2], &[[3.4, 0.4], [6.0, -0.2], [6.2, 0.5], [3.7, 0.9], [3.6, 4.0], [0.0, 5.2]], 9, "cloth_twill", hx(0x3A3438));
}

// ---------------------------------------------------------------------------------------- whoever is in it

/// How a head is held: where the end of the neck is, which way it looks (degrees, to its own left), how far up, and how far over to one side.
#[derive(Clone, Copy)]
struct Lie {
    at: Vec3,
    yaw: f32,
    up: f32,
    lean: f32,
}
impl Lie {
    fn turn(&self) -> Quat {
        turned(self.up, self.yaw, self.lean)
    }
    /// Where something is of theirs, said from the end of the neck.
    fn on(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.at + self.turn() * Vec3::new(x, y, z)
    }
}
/// How near whoever looks on has come: 0 .. 1 at arm's length; and where they are. If nobody is there it is read to the stool.
fn near(c: &Cue) -> f32 {
    c.eye.map_or(0.0, |e| 1.0 - ease(((e.x.hypot(e.z) - 80.0) / 80.0).clamp(0.0, 1.0)))
}
fn you(c: &Cue) -> Vec3 {
    c.eye.unwrap_or(Vec3::new(-26.0, 42.0, -46.0))
}
/// Somebody who still has a body, and stands there.
fn stands(c: &Cue) -> Option<Cargo> {
    c.load.filter(|l| l.sort == Sort::Body)
}
/// How large the head is, against one that is like most: across, and from below upwards.
fn big(c: &Cue) -> [f32; 2] {
    let [h, w] = c.load.map_or([12.6, 11.0], |l| l.head);
    [(w / 11.0).clamp(0.8, 1.5), (h / 12.6).clamp(0.8, 1.6)]
}
/// How high the palm of the hood is over the end of their neck when it has them. (Its fingers cannot be folded up any smaller, however small somebody is.)
fn over(c: &Cue) -> f32 {
    (OVER * big(c)[1]).max(17.8)
}
/// How much higher than for others it needs the mouth.
fn stem(c: &Cue) -> f32 {
    stands(c).map_or(0.0, |l| (l.long() - NECK.y).clamp(0.0, 15.0))
}
/// Is there somebody in it, or at least something?
fn here(c: &Cue) -> bool {
    c.seats[0].here || c.beat.what != IDLE || stands(c).is_some()
}
/// To which side they turn away.
fn away(c: &Cue) -> f32 {
    if c.die(3) < 0.5 { 1.0 } else { -1.0 }
}

/// Where the head is from one moment to the next. Somebody with a body holds their own.
fn head(c: &Cue) -> Lie {
    let s = c.seats[0];
    let (near, you) = (near(c), you(c));
    if let Some(l) = stands(c) {
        return Lie { at: Vec3::new(0.0, l.long(), NECK.z), yaw: 0.0, up: 0.0, lean: 0.0 };
    }
    let there = (NECK.x - you.x).atan2(NECK.z - you.z).to_degrees().clamp(-50.0, 50.0);
    let rest = if here(c) {
        // it turns them to whoever comes, and a little to and fro by itself
        let calm = 1.0 - 0.7 * s.voice.min(1.0);
        Lie { at: NECK + Vec3::Y * (0.4 * c.sway(0.15, 0.0) - 1.2 * (1.0 - s.awake)), yaw: there * near * 0.8 + 9.0 * c.sway(0.033, 0.2) * (1.0 - 0.6 * near) * calm, up: 1.2 * c.sway(0.11, 0.4) * calm - 7.0 * (1.0 - s.awake), lean: 1.8 * c.sway(0.06, 0.1) * calm }
    } else {
        // held out, for whoever it might be for
        Lie { at: NECK + Vec3::new(0.0, -1.0 + 0.8 * c.sway(0.08, 0.0), -3.0 * near), yaw: 0.6 * there * near + 5.0 * c.sway(0.04, 0.0), up: -8.0 - 8.0 * near + 2.0 * c.sway(0.09, 0.3), lean: 0.0 }
    };
    let still = Lie { at: NECK + Vec3::Y * 0.3 * c.sway(0.15, 0.0), yaw: 0.0, up: 0.0, lean: 0.0 };
    let alive = c.load.is_none_or(|l| l.soul) as u8 as f32;
    let to = |a: Lie, b: Lie, k: f32| { let f = |x: f32, y: f32| x + (y - x) * k; Lie { at: a.at.lerp(b.at, k), yaw: f(a.yaw, b.yaw), up: f(a.up, b.up), lean: f(a.lean, b.lean) } };
    let asleep = Lie { at: still.at - Vec3::Y * 1.4, yaw: 5.0 * c.sway(0.05, 0.1), up: -9.0 + 1.5 * c.sway(0.10, 0.0), lean: 5.0 + 2.0 * c.sway(0.045, 0.3) };
    match c.beat.what {
        COME => to(rest, still, c.from(0.05, 0.8)),
        REST => to(if c.beat.arg == 2 { Lie { up: -2.0, ..still } } else { still }, rest, c.from(0.1, 0.95)),
        FEEL => Lie { yaw: 7.0 * (c.k * TAU).sin(), lean: 3.0 * (c.k * TAU * 1.5).sin(), ..still },
        // (that is what it is like)
        SEAM => { let k = alive * c.over(0.58, 0.64, 0.70, 0.96); Lie { up: 9.0 * k, at: still.at + Vec3::Y * 0.8 * k, ..still } }
        READ => { let (o, _) = voice(c); Lie { up: 1.6 * o, yaw: 3.0 * c.sway(0.3, 0.0) * hump(c.k), ..still } }
        SHY => {
            // away from it; and it is brought back
            let (go, back) = (c.from(0.04, 0.24), c.from(0.48, 0.80));
            let k = go * (1.0 - back);
            Lie { at: still.at + Vec3::new(0.0, -2.0 * k, 1.0 * k), yaw: away(c) * (54.0 * k + 3.0 * (c.since() * 11.0).sin() * k * (1.0 - back)), up: -13.0 * k, lean: away(c) * -7.0 * k }
        }
        FLIP | NOT | BACK => Lie { yaw: 1.4 * alive * (c.since() * 19.0).sin() * hump(c.k) * (c.beat.what == FLIP) as u8 as f32, up: 2.0, ..still },
        DRAW | NAME | AWAY => { let k = match c.beat.what { DRAW => c.from(0.3, 0.9), NAME => 1.0, _ => 1.0 - c.from(0.2, 0.8) }; Lie { yaw: 33.0 * k, up: 2.0 + 10.0 * k, ..still } }
        DUSK => to(still, asleep, c.from(0.15, 0.95)),
        DRIFT | WHISPER => asleep,
        START => {
            // something has gone through them. Then it goes by
            let k = c.over(0.06, 0.10, 0.24, 0.7);
            Lie { at: asleep.at + Vec3::Y * 1.2 * k, up: asleep.up + 17.0 * k, yaw: asleep.yaw + 8.0 * k * (c.since() * 17.0).sin(), ..asleep }
        }
        DAWN => to(asleep, Lie { up: -2.0, ..still }, c.from(0.1, 0.8)),
        IDLE => rest,
        _ => still,
    }
}

// ---------------------------------------------------------------------------------------- the mouth

/// How it moves its lips for whatever it says: how far open, and how wide, -1 (a kiss) .. 1. A breath between one sentence and the next.
fn speaks(t: f32) -> (f32, f32) {
    let line = (t / 2.6).fract();
    let on = ease((line / 0.05).min(1.0)) * (1.0 - ease(((line - 0.80) / 0.08).clamp(0.0, 1.0)));
    let (n, k) = ((t * 4.7).floor(), (t * 4.7).fract());
    let die = |n: f32, s: i64| hash01(n as i64 as u64, &[s, 0x5EA]);
    let wide = |n: f32| 2.0 * die(n, 2) - 1.0;
    (on * hump(k) * (0.25 + 0.75 * die(n, 1)), on * (wide(n) + (wide(n + 1.0) - wide(n)) * ease(k)))
}
/// The same in a beat: as it is said there. (When they say something themselves it stops, and lets them finish.)
fn voice(c: &Cue) -> (f32, f32) {
    let b = c.beat;
    let t = c.since() + 40.0 * c.die(6);
    let ends = c.over(0.0, 0.06, 0.92, 1.0) * (1.0 - 0.95 * (c.voice * 1.8).min(1.0));
    let ((o, w), much) = match b.what {
        // four of them: as it stands there; a high one; a low one, slowly; and one very near
        READ if b.arg & 8 == 0 => match b.arg & 3 { 0 => (speaks(t), 0.85), 1 => (speaks(t * 1.25), 0.62), 2 => (speaks(t * 0.72), 1.0), _ => (speaks(t * 0.95), 0.72) },
        // (it opens, and there is nothing)
        READ => ((hump(c.from(0.1, 0.9)), 0.0), 0.5),
        WHISPER if b.arg & 8 > 0 => ((hump(c.from(0.25, 0.75)), 0.0), 0.4),
        WHISPER => (speaks(t * 0.8), 0.30),
        // one word
        NAME if b.arg & 8 > 0 => ((c.over(0.36, 0.50, 0.60, 0.80), -0.4), 0.5),
        NAME => ((c.over(0.36, 0.44, 0.46, 0.54).max(0.8 * c.over(0.54, 0.60, 0.62, 0.74)), 0.8 - 1.6 * c.from(0.50, 0.60)), 0.9),
        // twice, and once more, politely
        CLEAR => ((c.over(0.34, 0.37, 0.39, 0.46).max(c.over(0.50, 0.53, 0.55, 0.63)).max(0.4 * c.over(0.72, 0.76, 0.80, 0.90)), -0.7), 0.7),
        BREATH => ((c.over(0.15, 0.45, 0.60, 0.90), -0.2), 0.45),
        // (what they say themselves it says after them, and nothing is heard of it)
        IDLE => { let k = 0.7 * c.voice.min(1.0); let (o, w) = speaks(c.t); return (o * k, w * k) }
        _ => return (0.0, 0.0),
    };
    (o * much * ends, w * ends)
}

/// The horn: where the end of its arm is, and what it is turned to.
fn horn(c: &Cue, h: &Lie) -> (Vec3, Vec3) {
    let b = c.beat;
    let (you, near) = (you(c), near(c));
    let face = h.on(0.0, 4.0, -6.0);
    let hang = 0.8 * c.sway(0.13, 0.2);
    let mix = |a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k));
    // (if it is the lips that are to be somewhere)
    let lips = |at: Vec3, to: Vec3| (at - (to - at).normalize_or(Vec3::NEG_Z) * LIPS, to);
    let rest = {
        // it listens to whoever is in the chair, if they say something; and else it looks round
        let at = Vec3::new(27.0, 49.0 + hang, -21.0);
        let ahead = at + Vec3::new(18.0 * c.sway(0.037, 0.4) - 8.0, 4.0 * c.sway(0.05, 0.1), -40.0);
        (at, ahead.lerp(you, near).lerp(face, 0.5 * c.voice.min(1.0)))
    };
    // it looks at whoever it is about
    let looks = |k: f32| (rest.0 + Vec3::new(1.0, 1.0, 3.0) * k, rest.1.lerp(face, 0.75 * k));
    // Before them, and lower than the face, so that one sees whose it is. But for the last of the voices it is before their own mouth, and one sees only their eyes over it.
    let low = h.at.y - 9.0;
    let (o, _) = voice(c);
    let (deep, down) = stands(c).map_or((0.0, -3.6), |l| ((l.half.z - 5.0).max(0.0) + 1.5, -1.2));
    let across = 9.0 * (you.x / 90.0).clamp(-0.6, 1.0);
    let at = |n: u8| match n & 3 {
        0 => (Vec3::new(11.0 + across, low, -32.0), you),
        1 => (Vec3::new(13.0 + across, low + 3.5, -31.0), you),
        2 => (Vec3::new(9.0 + across, low - 3.5, -30.0), you),
        _ => (h.on(0.0, down, -20.6 - NECK.z - deep), h.on(0.0, down, -90.0).lerp(you, 0.12)),
    };
    // (from where the last one was read)
    let said = |n: u8, k: f32| {
        let from = if (CLEAR..=SHY).contains(&c.was.what) { c.was.arg } else { n };
        let a = mix(at(from), at(n), k);
        let (l, w) = if n & 3 == 3 { (Vec3::new(0.0, 0.4 * o, -0.8 * o), 0.3) } else { (Vec3::new(0.0, 1.6 * o, -1.5 * o), 1.0) };
        lips(a.0 + l + Vec3::new(1.4 * c.sway(0.31, 0.0), hang, 0.0) * w, a.1)
    };
    // as near to whoever listens as it can come, and not nearer than one whispers
    let ear = {
        let way = (you - STALK[0]).normalize_or(Vec3::NEG_Z);
        lips(STALK[0] + way * (you.distance(STALK[0]) - 13.0).clamp(24.0, 48.0) + Vec3::Y * hang, you)
    };
    // and before the card, but not before their face
    let card = shown(c);
    let reads = (Vec3::new(22.0, h.at.y.max(NECK.y) - 9.0, -14.0), card);
    match b.what {
        COME | DUSK => looks(c.from(0.2, 0.7)),
        FEEL | SEAM | FLIP | NOT | BACK | DRIFT => looks(1.0),
        CLEAR => {
            let a = mix(looks(1.0), said(b.arg, 1.0), c.from(0.02, 0.30));
            (a.0 + Vec3::new(0.0, 2.6 * c.over(0.18, 0.30, 0.32, 0.38), 2.0 * o), a.1.lerp(a.0 + Vec3::new(0.0, 26.0, -43.0), 0.30 * c.over(0.12, 0.30, 0.64, 0.80)))
        }
        READ => said(b.arg, c.from(0.0, 0.20)),
        BREATH => said(b.arg, 1.0),
        // it waits, politely, until that is over
        SHY => mix(said(b.arg, 1.0), looks(1.0), c.over(0.08, 0.32, 0.80, 1.0)),
        OUT => mix(said(b.arg, 1.0), rest, c.from(0.1, 0.85)),
        GIVE => (rest.0, rest.1.lerp(note(c).0, 0.6 * c.over(0.2, 0.4, 0.6, 0.8))),
        DRAW => mix(looks(1.0), reads, c.from(0.5, 1.0)),
        NAME => { let a = mix(reads, said(0, 1.0), c.over(0.28, 0.42, 0.78, 0.98)); (a.0 + Vec3::Y * 0.6 * o, a.1) }
        AWAY => mix(reads, rest, c.from(0.0, 0.7)),
        WHISPER => mix(looks(1.0), ear, c.over(0.0, 0.22, 0.82, 1.0)),
        START => looks(1.0),
        DAWN => looks(1.0 - c.from(0.3, 0.9)),
        _ => rest,
    }
}

// ---------------------------------------------------------------------------------------- the cards

/// The middle of the wheel.
fn wheel(h: &Lie) -> Vec3 {
    // (and not so high that nobody gets at them)
    Vec3::new(0.0, (h.at.y + HALO).min(78.0), 14.4)
}
/// From one card to the next, degrees; and how far it has got. By itself it goes on by one now and then, as such clocks do.
const STEP: f32 = 360.0 / CARDS as f32;
fn far(c: &Cue) -> f32 {
    let t = c.t / 5.2;
    let own = STEP * (t.floor() + ease((t.fract() * 9.0).min(1.0)));
    let whole = |k: f32| 360.0 * (0.62 * c.beat.secs).round().max(1.0) * k;
    // (one too many, if it is to go back by one)
    let over = if c.beat.arg & 1 > 0 { STEP } else { 0.0 };
    own + match c.beat.what {
        // quickly, and then slower and slower, card by card
        FLIP => { let k = c.from(0.0, 0.3) * (1.0 - (1.0 - (c.k / 0.94).min(1.0)).powi(3)); whole(k) + over * k }
        BACK => STEP * (1.0 - c.from(0.34, 0.60)),
        BREATH => STEP * thud(c.from(0.30, 0.55)),
        DRIFT => -STEP * 2.0 * c.k,
        _ => 0.0,
    }
}
/// Where the one is that has been taken out: up to the light.
fn shown(c: &Cue) -> Vec3 {
    let y = stands(c).map_or(NECK.y, |l| l.long().clamp(NECK.y, 64.0));
    Vec3::new(-17.0, y + 26.0, -17.0)
}
/// How far it is out: 0 it stands with the others .. 1 it is held up. And how far one is that is only looked at, and put back.
fn drawn(c: &Cue) -> [f32; 2] {
    match c.beat.what { DRAW => [c.from(0.34, 0.90), 0.0], NAME => [1.0, 0.0], AWAY => [1.0 - c.from(0.04, 0.42), 0.0], NOT => [0.0, c.over(0.34, 0.50, 0.66, 0.80)], _ => [0.0; 2] }
}
/// Its middle, and how it is turned, if it stands so many degrees from the top as long as it stands with the others.
fn taken(c: &Cue, h: &Lie, from: f32) -> (Vec3, Quat) {
    let o = wheel(h);
    let [k, peep] = drawn(c);
    let a = Quat::from_rotation_z(from.to_radians());
    let there = o + a * Vec3::Y * 12.0 + Vec3::Y * (9.0 * (k * 3.0).min(1.0) + 7.0 * peep);
    let turn = if c.is(NAME) { 0.5 * (c.since() * 0.9).sin() * hump(c.k) } else { 0.0 };
    let show = Quat::from_rotation_y(0.16 + turn) * Quat::from_rotation_x(0.12);
    let m = ease(((k - 0.25) / 0.75).clamp(0.0, 1.0));
    (there.lerp(shown(c), m) + Vec3::new(0.0, 3.0, -2.0) * hump(m), a.slerp(show, m).normalize())
}

// ---------------------------------------------------------------------------------------- the paper

/// How often the drum goes round in a beat. Whole turns, so that it is where it was; and it is as far round as eight lines are long.
const LINE: f32 = 5.2 * TAU / 8.0;
fn runs(c: &Cue) -> f32 {
    let some = |hz: f32| (hz * c.beat.secs).round().max(1.0);
    match c.beat.what {
        CLEAR => c.from(0.40, 0.95),
        READ => some(0.24) * c.k,
        BREATH => c.from(0.15, 0.75),
        WHISPER => some(0.12) * c.k,
        // (what has been torn off is made good)
        GIVE => c.from(0.38, 0.85),
        _ => 0.0,
    }
}
/// The sheet that is torn off: where its upper edge is, how it is turned, and how much of it there is.
fn note(c: &Cue) -> (Vec3, Quat, f32) {
    let to = you(c);
    let out = Vec3::new(9.0, 49.5, -24.0);
    let yaw = (out.x - to.x).atan2(out.z - to.z).clamp(-0.9, 0.9);
    let over = Vec3::new(30.0, 32.0, -14.0);
    match c.beat.what {
        GIVE => {
            let (off, k) = (c.from(0.25, 0.31), c.from(0.33, 0.60));
            let at = (TORN + Vec3::new(-1.4, 2.6, -1.6) * off).lerp(out, k) + Vec3::new(0.0, 3.0, -4.0) * hump(k) + Vec3::new(0.0, 0.6, -2.6) * c.over(0.74, 0.82, 0.88, 0.99);
            // (it hangs by one corner, and swings)
            let hangs = 0.30 * (c.since() * 6.5).sin() * off * (1.0 - c.from(0.3, 0.95));
            (at, Quat::from_rotation_y(yaw * k) * Quat::from_rotation_z(-0.16 * off) * Quat::from_rotation_x(hangs), 1.0)
        }
        // nobody has taken it. It goes to the others
        REST if c.beat.arg == 0 => {
            let (k, fall) = (c.from(0.04, 0.40), ((c.k - 0.44) / 0.20).clamp(0.0, 1.0));
            let at = out.lerp(over, k) + Vec3::new(3.0, 3.0, -5.0) * hump(k) - Vec3::Y * 21.0 * fall * fall;
            (at, Quat::from_rotation_y(yaw * (1.0 - k)) * Quat::from_rotation_z(-0.16 * (1.0 - fall)) * Quat::from_rotation_x(0.5 * hump(fall)), 1.0 - c.from(0.64, 0.70))
        }
        _ => (TORN, Quat::IDENTITY, 0.0),
    }
}

// ---------------------------------------------------------------------------------------- its hands

/// One of them: where the palm is, how it is turned, and how far the fingers are bent.
#[derive(Clone, Copy)]
struct Hand {
    at: Vec3,
    turn: Quat,
    bent: f32,
}
/// From the wrist to there; and to the ends of the fingers, if they are bent a little.
const PALM: Vec3 = Vec3::new(0.0, -2.4, -4.6);
const TIPS: Vec3 = Vec3::new(0.0, -4.0, -11.8);
impl Hand {
    /// Which way the fingers go, and which way the palm looks.
    fn of(at: Vec3, f: Vec3, p: Vec3, bent: f32) -> Hand {
        Hand { at, turn: both(Vec3::NEG_Z, Vec3::NEG_Y, f, p), bent }
    }
    /// It has something between its fingers, and that is there.
    fn picks(at: Vec3, f: Vec3, p: Vec3, bent: f32) -> Hand {
        let h = Hand::of(at, f, p, bent);
        Hand { at: at + h.turn * (PALM - TIPS), ..h }
    }
    /// On the arm of the chair, turned about itself.
    fn lying(q: f32, f: Vec3, p: Vec3, bent: f32) -> Hand {
        let h = Hand::of(Vec3::ZERO, f, p, bent);
        Hand { at: side(WRIST, q) + h.turn * PALM, ..h }
    }
    fn to(self, o: Hand, k: f32) -> Hand {
        Hand { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize(), bent: self.bent + (o.bent - self.bent) * k }
    }
    /// The same by a way that goes round through the open.
    fn by(self, o: Hand, k: f32, out: Vec3) -> Hand {
        let a = self.to(o, k);
        Hand { at: a.at + out * hump(k), ..a }
    }
    fn up(self, by: Vec3) -> Hand {
        Hand { at: self.at + by, ..self }
    }
}
/// Where one of them lies as long as there is nothing for it to do: on the end of the arm, or on the shoulder of whoever stands there. `tight`: 0 it only lies .. 1 it holds on.
fn lies(c: &Cue, i: usize, tight: f32) -> Hand {
    let q = LR[i];
    let hold = tight * (1.0 + 0.05 * (c.t * 23.0 + q).sin());
    if let Some(l) = stands(c) {
        let [x, y] = l.shoulder;
        return Hand::of(Vec3::new(q * (x * 0.8 + 1.4), l.long() - y * 0.6 + 1.2, NECK.z - 1.0), Vec3::new(-q * 0.10, -0.34, -1.0), Vec3::new(-q * 0.2, -1.0, 0.3), 12.0 + 24.0 * hold);
    }
    Hand::lying(q, Vec3::new(-q * 0.06, -0.05, -1.0), Vec3::new(-q * 0.05, -1.0, 0.0), 2.0 + 34.0 * hold).up(Vec3::Y * 0.3 * c.sway(0.15, 0.25 * q))
}
/// Turned up, and open.
fn open(c: &Cue, i: usize) -> Hand {
    let q = LR[i];
    Hand::lying(q, Vec3::new(-q * 0.22, 0.10, -1.0), Vec3::new(-q * 0.62, 0.78, 0.0), 18.0 + 7.0 * c.sway(0.12, 0.3 * i as f32))
}
/// When nothing is going on. Then they do what theirs would do, if they had any: they hold on when somebody is afraid, and lie open when they sleep, and go along with whatever they say.
fn idles(c: &Cue, i: usize) -> Hand {
    let (q, s) = (LR[i], c.seats[0]);
    let of = |every: f32, late: f32| { let t = c.t / every + late; t - t.floor() };
    let within = |k: f32, a: f32, b: f32, d: f32, e: f32| ease(((k - a) / (b - a)).clamp(0.0, 1.0)) * (1.0 - ease(((k - d) / (e - d)).clamp(0.0, 1.0)));
    if here(c) {
        let fear = s.fear * s.awake;
        let a = lies(c, i, 0.10 + 0.75 * fear);
        if stands(c).is_some() {
            return a;
        }
        // every now and then one of them drums its fingers
        let k = of(9.5, 0.5 * i as f32);
        let drum = within(k, 0.50, 0.53, 0.66, 0.69) * (c.t * 11.0).sin().abs() * s.awake * (1.0 - fear);
        let says = s.voice.min(1.0) * s.awake;
        let a = Hand { bent: a.bent - 13.0 * drum + 5.0 * says * c.sway(0.9, 0.2 * q), ..a }.up(Vec3::Y * 1.2 * says * (1.0 + c.sway(0.7, 0.25 * q)));
        // or smooths what would be their lap
        let k = of(26.0, 0.5 * i as f32 + 0.3);
        let lap = Hand::of(Vec3::new(q * 5.0, 39.0, 5.0 - 15.0 * ease(((k - 0.70) / 0.12).clamp(0.0, 1.0))), Vec3::new(-q * 0.30, -0.05, -0.95), Vec3::NEG_Y, 2.0);
        a.by(lap, within(k, 0.62, 0.70, 0.82, 0.90) * s.awake * (1.0 - fear), Vec3::new(0.0, 5.0, -3.0)).to(open(c, i), 0.72 * (1.0 - s.awake))
    } else {
        // There is nobody. It has its hands open, and if anybody comes near it pats the seat.
        let k = of(8.0, 0.0);
        let much = if i == 1 { near(c) * within(k, 0.08, 0.26, 0.64, 0.82) } else { 0.0 };
        let pat = ((k - 0.26) / 0.36).clamp(0.0, 1.0);
        let on = Hand::of(Vec3::new(q * 4.0, 38.6 + 4.4 * (pat * 3.0 * PI).sin().abs(), -3.0), Vec3::new(-q * 0.6, -0.05, -0.8), Vec3::NEG_Y, 3.0);
        open(c, i).by(on, much, Vec3::new(0.0, 5.0, -3.0))
    }
}
/// With a card between its fingers that is so far out.
fn at_card(p: Vec3, q: Quat, k: f32) -> Hand {
    // (from beside it, as long as it is among the others; and from below, when it is held up)
    let m = ease(((k - 0.3) / 0.7).clamp(0.0, 1.0));
    let (f, w) = (Vec3::new(0.80, 0.10, 0.45).lerp(Vec3::new(0.55, 0.80, 0.05), m), Vec3::new(0.25, -0.55, -0.80).lerp(Vec3::new(0.30, 0.0, -0.95), m));
    Hand::picks(p + q * Vec3::new(-2.4, -1.0 - 3.6 * m, 0.7), f, w, 16.0)
}
/// Which of them is laid over their eyes.
fn blind(c: &Cue) -> usize {
    (c.die(4) < 0.5) as usize
}

fn hands(c: &Cue, h: &Lie) -> [Hand; 2] {
    let b = c.beat;
    let [w, hh] = big(c);
    let (soul, fear) = c.load.map_or((true, 0.3), |l| (l.soul, l.fear * l.awake as u8 as f32));
    let hold = 0.10 + 0.6 * fear;
    let rest = [0, 1].map(|i| lies(c, i, hold));
    let turn = h.turn();
    // on their cheeks; and over their eyes
    let cheek = |i: usize| { let q = LR[i]; Hand::of(h.on(q * 5.9 * w, 4.6 * hh, -0.8), turn * Vec3::new(-q * 0.05, 0.86, 0.35), turn * Vec3::new(-q, 0.0, 0.12), 14.0) };
    let over = |i: usize, off: f32| { let q = LR[i]; Hand::of(h.on(q * 1.5 * w, 6.9 * hh, -6.4 * w - off), turn * Vec3::new(-q * 0.97, 0.17, 0.08), turn * Vec3::new(0.0, 0.05, 1.0), 9.0) };
    // beside the wheel, ready
    let waits = at_card(wheel(h) + Vec3::new(-3.4, 13.6, 1.0), Quat::IDENTITY, 0.0);
    let has = { let (p, q) = taken(c, h, 0.0); at_card(p, q, drawn(c)[0]) };
    let aside = if stands(c).is_some() { Vec3::new(-9.0, 2.0, 3.0) } else { Vec3::new(-5.0, 6.0, -12.0) };
    match b.what {
        IDLE => [0, 1].map(|i| idles(c, i)),
        COME if c.way == 1 => [rest[0].by(waits, c.from(0.26, 0.98), aside), rest[1]],
        // it goes in, and they take hold of what there is
        SEAM if soul => [0, 1].map(|i| lies(c, i, hold + (1.0 - hold) * c.over(0.57, 0.62, 0.72, 0.98))),
        CLEAR => {
            // if you please
            let to = (you(c) - Vec3::new(15.0, 48.0, -18.0)).normalize_or(Vec3::NEG_Z);
            let please = Hand::of(Vec3::new(15.0, 47.0 + 0.6 * c.sway(0.5, 0.0), -19.0), Vec3::new(to.x * 0.6, 0.12, -1.0), Vec3::new(-0.55, 0.80, 0.0), 12.0);
            [rest[0], rest[1].by(please, c.over(0.40, 0.58, 0.80, 1.0), Vec3::new(0.0, 2.0, -2.0))]
        }
        READ => {
            let t = c.since();
            let much = c.over(0.05, 0.22, 0.84, 1.0);
            // it says it with its hands as well: with one, or the other; or presses all of it down
            let says = |i: usize, high: f32| { let q = LR[i]; Hand::of(Vec3::new(q * 15.5, 45.0 + high + 1.5 * (t * 2.9).sin(), -17.0 + (t * 1.7).cos()), Vec3::new(-q * (0.25 + 0.15 * (t * 2.3).sin()), 0.35 + 0.18 * (t * 2.9).cos(), -0.9), Vec3::new(-q * 0.85, -0.40, 0.0), 14.0 + 9.0 * (t * 3.7).sin()) };
            match b.arg & 3 {
                0 => [rest[0], rest[1].to(says(1, 1.0), much)],
                1 => [rest[0].to(says(0, 3.0), much), rest[1]],
                2 => [0, 1].map(|i| { let q = LR[i]; rest[i].to(Hand::of(Vec3::new(q * 16.0, 42.0 + 1.8 * (t * 1.8 + 0.4 * q).sin(), -16.0), Vec3::new(-q * 0.2, 0.22, -1.0), Vec3::new(-q * 0.15, -1.0, -0.2), 4.0), much) }),
                // (and there it does nothing with them)
                _ => [0, 1].map(|i| rest[i].to(open(c, i), 0.85 * c.from(0.25, 0.8))),
            }
        }
        SHY => [0, 1].map(|i| {
            let q = LR[i];
            let (k, back) = (c.from(0.22, 0.46), c.from(0.90, 1.0));
            // (and once down the cheek with it, before it goes)
            let stroke = c.over(0.82, 0.90, 0.92, 1.0);
            // (from beside it, or it would go through whatever is turned away)
            let off = 6.5 * (1.0 - c.from(0.36, 0.48));
            let a = cheek(i).up(turn * Vec3::new(q * (0.5 * stroke + off), -2.2 * stroke - 0.4 * off, -0.35 * off));
            lies(c, i, hold * (1.0 - k)).by(a, k * (1.0 - 0.75 * back), Vec3::new(q * 4.0, -2.0, -6.0))
        }),
        GIVE | REST if b.arg == 0 || b.what == GIVE => {
            let (p, q, much) = note(c);
            // (by the corner that is nearer to the chair, and from the side: there is a drum behind it)
            let corner = p + q * Vec3::new(-3.6, -0.7, 0.2);
            let hangs = Hand::picks(corner, Vec3::new(0.84, -0.34, -0.40), Vec3::new(-0.1, -0.78, 0.60), 20.0);
            let shown = Hand::picks(corner, Vec3::new(-0.50, -0.20, -0.84), Vec3::new(0.10, -0.95, 0.30), 20.0);
            let a = if b.what == GIVE {
                rest[1].by(hangs, c.from(0.02, 0.23), Vec3::new(-1.0, 2.0, -3.0)).to(shown, c.from(0.33, 0.58))
            } else {
                // (it opens its fingers, and that is all it does)
                let let_go = Hand { bent: 20.0 - 26.0 * c.over(0.42, 0.46, 0.60, 0.80), ..shown.to(hangs, c.from(0.05, 0.36)) };
                let there = Hand { at: let_go.at + Vec3::Y * 21.0 * ((c.k - 0.44) / 0.20).clamp(0.0, 1.0).powi(2), ..let_go };
                there.by(rest[1], c.from(0.56, 0.96), Vec3::new(-1.0, 3.0, -2.0))
            };
            [rest[0], if much > 0.0 || b.what == REST { a } else { rest[1] }]
        }
        FLIP | BACK | NOT => {
            // the other one has nothing to do, and drums its fingers
            let drum = (c.since() * 9.0).sin().abs() * hump(c.k);
            let left = if b.what == NOT { waits.to(has, c.over(0.12, 0.30, 0.84, 0.98)) } else { waits };
            [left, Hand { bent: rest[1].bent - 12.0 * drum, ..rest[1] }]
        }
        DRAW | NAME | AWAY => {
            let left = match b.what { DRAW => waits.to(has, c.from(0.08, 0.28)), NAME => has, _ => has.to(waits, c.from(0.42, 0.52)).by(rest[0], c.from(0.46, 1.0), aside) };
            // and the other turns their face to it, by the chin: they are to see it as well
            let chin = Hand::picks(h.on(0.8, 0.8, -6.2 * w), Vec3::new(-0.80, 0.50, 0.22), Vec3::new(0.05, 0.66, 0.75), 24.0);
            let k = match b.what { DRAW => c.from(0.10, 0.34), NAME => 1.0, _ => 1.0 - c.from(0.70, 1.0) };
            [left, if stands(c).is_some() { rest[1] } else { rest[1].by(chin, k, Vec3::new(2.0, -4.0, -7.0)) }]
        }
        DUSK | DRIFT | WHISPER | START | DAWN => [0, 1].map(|i| {
            if i != blind(c) {
                // the other lies there and lets go of everything
                let k = match b.what { DUSK => c.from(0.3, 0.9), START => 1.0 - c.over(0.05, 0.10, 0.40, 0.95), DAWN => 1.0 - c.from(0.3, 0.9), _ => 1.0 };
                return lies(c, i, if b.what == START { 1.0 } else { hold }).to(open(c, i), 0.7 * k);
            }
            let q = LR[i];
            let way = Vec3::new(q * 6.0, -3.0, -9.0);
            let still = over(i, 0.12 * (1.0 + c.sway(0.15, 0.0)));
            match b.what {
                DUSK => rest[i].by(still, c.from(0.38, 0.94), way),
                // over the brow with it, and back
                DRIFT => still.up(turn * Vec3::new(-q * 0.8, 1.5, -0.4) * c.over(0.25, 0.45, 0.55, 0.80)),
                START => Hand { bent: still.bent + 14.0 * c.over(0.05, 0.10, 0.45, 0.80), ..still },
                // (it is lifted a little, to see whether they are awake)
                DAWN => still.up(turn * Vec3::new(q * 1.0, -1.0, -3.4) * c.over(0.08, 0.20, 0.30, 0.42)).by(rest[i], c.from(0.44, 0.98), way),
                _ => still,
            }
        }),
        _ => rest,
    }
}

/// Which way an elbow goes: down, and out, as long as the hand is before the chair; back, if it is up behind it. From the one to the other it goes by the inside, for outside are the ears.
/// (Somebody who stands there is held from above.)
fn elbow(q: f32, to: Vec3, stands: bool) -> Vec3 {
    let way = (to - side(SHOULDER, q)).normalize_or(Vec3::NEG_Z);
    let flat = |v: Vec3| (v - way * v.dot(way)).normalize_or(way.any_orthonormal_vector());
    if stands {
        return flat(Vec3::new(q * 0.25, 1.0, 0.2));
    }
    let (low, back) = (flat(Vec3::new(q * 0.35, -1.0, 0.1)), flat(Vec3::new(q * 0.1, 0.35, 1.0)));
    let inwards = if way.cross(low).x * q < 0.0 { 1.0 } else { -1.0 };
    let a = low.cross(back).dot(way).atan2(low.dot(back)) * inwards;
    let high = ease(((to.y - 66.0) / 10.0).clamp(0.0, 1.0));
    Quat::from_axis_angle(way, inwards * high * if a < -1.0 { a + TAU } else { a }) * low
}
/// An arm puts its hand there: shoulder, elbow and wrist as they are drawn, and which way the elbow goes. (`Joints::reach` does that too, but there a forearm turns over about itself when
/// it comes past the square; and these are looked at.)
fn reaches(j: &mut Joints, id: [u8; 2], [s, e, w]: [Vec3; 3], to: Vec3, elbow: Vec3) {
    let (l1, l2) = (s.distance(e), e.distance(w));
    let way = (to - s).normalize_or(Vec3::NEG_Y);
    let l = to.distance(s).clamp((l1 - l2).abs() + 0.05, l1 + l2 - 0.05);
    let out = (elbow - way * elbow.dot(way)).normalize_or(way.any_orthonormal_vector());
    // how far along the elbow is, and how far out
    let x = (l * l + l1 * l1 - l2 * l2) / (2.0 * l);
    let mid = way * x + out * (l1 * l1 - x * x).max(0.0).sqrt();
    let (drawn, flat) = ((e - s).cross(w - e), out.cross(way));
    j.face(id[0], both(e - s, drawn, mid, flat), 1.0).face(id[1], both(w - e, drawn, way * l - mid, flat), 1.0);
}

// ---------------------------------------------------------------------------------------- the hood

/// Where the palm of it is, how it is turned, and how high that is over the end of their neck.
fn hood_at(c: &Cue, h: &Lie) -> (Vec3, Quat) {
    let s = c.seats[0];
    let up = over(c);
    let breath = 0.7 * c.sway(0.15, 0.1);
    let on = |more: f32| (h.on(0.0, up + more, -0.6), h.turn());
    // (whoever is taller than most has it higher up)
    let top = Vec3::new(0.0, BOOM[2].y.max(h.at.y + 35.0) + breath, BOOM[2].z);
    let rest = if here(c) {
        // it listens, and looks round for a moment at whoever comes; and it is lower over somebody who is afraid, as one lays a hand on their head
        (top - Vec3::Y * (2.0 * s.voice.min(1.0) + 7.0 * s.fear * s.awake), turned(6.0 + 6.0 * near(c), 0.0, 4.0 * c.sway(0.07, 0.2)))
    } else {
        // held out, as one holds out a hand
        (top - Vec3::new(0.0, 3.0, 3.0), turned(24.0 + 16.0 * near(c) + 4.0 * c.sway(0.09, 0.0), 0.0, 5.0 * c.sway(0.06, 0.3)))
    };
    let mix = |a: (Vec3, Quat), b: (Vec3, Quat), k: f32| (a.0.lerp(b.0, k), a.1.slerp(b.1, k));
    match c.beat.what {
        IDLE => rest,
        COME => mix(rest, on(3.0), c.from(0.10, 0.96)),
        FEEL => on(3.0 - 3.0 * c.from(0.0, 0.25)),
        // (as far in as they go)
        SEAM => on(1.4 * c.over(0.30, 0.52, 0.56, 0.62)),
        FLIP | NOT | BACK | DRAW | NAME => on(2.6),
        AWAY => on(2.6 + 2.4 * c.from(0.5, 1.0)),
        OUT => on(5.0 * c.from(0.30, 0.95)),
        GIVE => on(5.0),
        REST => mix(on(5.0), rest, c.from(0.05, 0.95)),
        DUSK => mix(rest, on(0.4), c.from(0.0, 0.62)),
        DRIFT | WHISPER => on(0.4 + 0.3 * c.sway(0.15, 0.1)),
        START => on(0.4 + 2.0 * c.over(0.05, 0.11, 0.30, 0.80)),
        DAWN => on(0.4 + 4.6 * c.from(0.30, 0.95)),
        _ => on(0.0),
    }
}
/// Where the end of one of its fingers is: how far out, and how far over the palm (it is under it, mostly).
fn tip(c: &Cue, h: &Lie, i: usize) -> [f32; 2] {
    let s = c.seats[0];
    let (_, long) = finger(i);
    let [w, hh] = big(c);
    let front = i == 0 || i == 7;
    let n = i as f32;
    let mix = |a: [f32; 2], b: [f32; 2], k: f32| [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
    // as they hang: a wave goes round
    let wave = c.sway(0.19, n / 8.0);
    let hangs = if here(c) { [9.8 + 0.9 * wave + 2.4 * s.voice.min(1.0) - 1.4 * s.fear * s.awake, -2.4 - (11.6 + 0.9 * wave) * long] } else { [15.4 + 1.0 * wave, -2.4 - (5.0 + 1.6 * wave) * long] };
    let wide = [12.6, -2.4 - 9.6 * long];
    // on their head, so far out and so high over the end of the neck, for a hood that is so far over that
    let up = over(c);
    let on = |r: f32, y: f32, more: f32| [r * w, y * hh - up - more];
    let seam = |more: f32| on(6.5, 10.3, more);
    let deep = |more: f32| on(4.2, 10.3, more);
    let t = c.since();
    let lies = |more: f32| on(6.5, if front { 10.9 } else { 8.6 } + 0.9 * (c.t * 0.9 + n * 0.8).sin(), more);
    // on the wheel, where every card clicks past it
    let rim = |more: f32| { let k = far(c) / STEP; [11.6, wheel(h).y + 14.6 - h.at.y - up - more + 1.7 * (k - k.floor()).powi(3)] };
    let behind = i == 3 || i == 4;
    match c.beat.what {
        IDLE => hangs,
        COME if c.way == 1 && behind => mix(mix(hangs, wide, c.from(0.0, 0.5)), rim(3.0), c.from(0.55, 0.95)),
        COME => mix(hangs, wide, c.from(0.0, 0.5)),
        FEEL => {
            let found = i == [2usize, 3, 5, 6][(c.beat.arg & 3) as usize];
            // each for itself, up and down, and off, and on again; and then one of them stops, and all the others do
            let ends = c.from(0.70, 0.80);
            let (y, off) = (if front { 11.0 + 0.9 * (t * 2.3 + n).sin() } else { 7.6 + 3.4 * (t * 1.9 + n * 2.4).sin() }, ((t * 7.0 + n * 2.36).sin().max(0.0)).powi(2) * 2.4);
            let taps = if found { 1.8 * (c.over(0.83, 0.86, 0.86, 0.89) + c.over(0.90, 0.93, 0.93, 0.96)) } else { 0.5 * ends };
            let more = 3.0 - 3.0 * c.from(0.0, 0.25);
            mix(wide, on(6.5 + off * (1.0 - ends) + taps, y + ((if front { 10.6 } else { 10.3 }) - y) * ends * found as u8 as f32, more), c.from(0.02, 0.16))
        }
        SEAM => {
            // to where that one is, one after the other; they are lifted; and in
            let k = c.from(0.05 + 0.03 * n, 0.22 + 0.03 * n);
            let more = 1.4 * c.over(0.30, 0.52, 0.56, 0.62);
            mix(mix(on(7.0, 9.0, 0.0), seam(more), k), deep(more), c.from(0.575, 0.625))
        }
        CLEAR | SHY => deep(0.0),
        // (they are at work in there)
        READ | BREATH => { let a = deep(0.0); [a[0] + 0.9 * (t * 8.0 + n * 2.36).sin().max(0.0) * voice(c).0.min(1.0), a[1]] }
        OUT => mix(deep(5.0 * c.from(0.30, 0.95)), wide, c.from(0.16 + 0.02 * n, 0.34 + 0.05 * n)),
        // two of them are at the cards
        FLIP | NOT | BACK | DRAW | NAME if behind => rim(2.6),
        AWAY if behind => mix(rim(2.6), wide, c.from(0.6, 1.0)),
        // and the others hold their head
        FLIP | NOT | BACK | DRAW | NAME => on(6.6 + 0.3 * wave, if front { 11.0 } else { 9.0 }, 2.6),
        AWAY => mix(on(6.6, if front { 11.0 } else { 9.0 }, 2.6 + 2.4 * c.from(0.5, 1.0)), wide, c.from(0.35, 0.9)),
        DUSK => mix(mix(hangs, wide, c.from(0.0, 0.40)), lies(0.4), c.from(0.42 + 0.03 * n, 0.62 + 0.04 * n)),
        DRIFT | WHISPER => lies(0.4),
        START => { let k = c.over(0.05, 0.10, 0.30, 0.80); let a = lies(0.4 + 2.0 * c.over(0.05, 0.11, 0.30, 0.80)); [a[0] + 2.0 * k, a[1]] }
        DAWN => mix(lies(0.4 + 4.6 * c.from(0.30, 0.95)), wide, c.from(0.10 + 0.03 * n, 0.40 + 0.05 * n)),
        GIVE => wide,
        _ => mix(wide, hangs, c.from(0.2, 1.0)),
    }
}
/// A finger of the hood puts its end there. It bends outwards, as they do.
fn curls(j: &mut Joints, i: usize, to: [f32; 2]) {
    let (a, long) = finger(i);
    let [p, q, e] = joints_of(long);
    let (l1, l2) = (p.distance(q), q.distance(e));
    let d = Vec2::from(to) - p;
    let l = d.length().clamp((l1 - l2).abs() + 0.05, l1 + l2 - 0.05);
    let at = |v: Vec2| v.y.atan2(v.x);
    // (all of it is under the root, or beside it; so it is counted from straight up, where none of them ever goes)
    let first = at(d) + ((l * l + l1 * l1 - l2 * l2) / (2.0 * l * l1)).clamp(-1.0, 1.0).acos();
    let knee = Vec2::new(first.cos(), first.sin()) * l1;
    let second = at(d.normalize_or(Vec2::NEG_Y) * l - knee);
    let wrap = |x: f32| x - TAU * (x / TAU).round();
    let (t1, t2) = (wrap(first - at(q - p)), wrap(second - at(e - q)));
    let axis = round(a).cross(Vec3::Y);
    let id = FINGER + 2 * i as u8;
    j.turn(id, axis, t1.to_degrees()).turn(id + 1, axis, wrap(t2 - t1).to_degrees());
}

// ---------------------------------------------------------------------------------------- the light

/// What the lamp is turned to, and how bright it is.
fn light(c: &Cue, h: &Lie) -> (Vec3, f32) {
    let s = c.seats[0];
    let face = h.on(0.0, 6.0, -9.0);
    // on the floor behind it, where it is of no use to anybody
    let low = Vec3::new(-25.0, 30.0, 4.0);
    let card = shown(c);
    let mix = |a: (Vec3, f32), b: (Vec3, f32), k: f32| (a.0.lerp(b.0, k), a.1 + (b.1 - a.1) * k);
    let (day, night, held) = ((face, 1.0), (low, 0.08), (card, 1.1));
    match c.beat.what {
        IDLE if here(c) => (face.lerp(you(c), 0.45 * near(c) * s.awake), (0.35 + 0.45 * s.awake) * (1.0 - 0.2 * s.fear)),
        // on the empty seat; and on whoever might like to
        IDLE => (Vec3::new(0.0, 40.0, -6.0).lerp(you(c), 0.6 * near(c)), 0.55),
        DRAW => mix(day, held, c.from(0.35, 0.90)),
        NAME => held,
        AWAY => mix(held, day, c.from(0.10, 0.60)),
        DUSK => mix(day, night, c.from(0.05, 0.60)),
        DRIFT | WHISPER | START => night,
        DAWN => mix(night, day, c.from(0.40, 0.95)),
        _ => day,
    }
}

// ---------------------------------------------------------------------------------------- how all of it stands

/// (Nothing has begun yet for as long as that lasts.)
fn begun(c: &Cue) -> Cue {
    if c.is(STOOD) { Cue { beat: Beat::new(IDLE, 6.0), ..*c } } else { *c }
}
fn pose(c: &Cue, j: &mut Joints) {
    let c = &begun(c);
    let b = c.beat;
    let h = head(c);
    let body = stands(c);
    // ---- what the neck is in, and the wheel behind it
    j.slide(LIFT, Vec3::Y * (h.at.y - NECK.y));
    j.slide(COLLAR, Vec3::new(h.at.x, 0.0, h.at.z - NECK.z)).face(COLLAR, h.turn(), 1.0);
    j.turn(WHEEL, Vec3::Z, far(c) % 360.0);
    let o = wheel(&h);
    j.slide(WHEEL, o - Vec3::Y * (h.at.y + HALO) - Vec3::Z * o.z);
    // (as long as it is one of them it goes round with them)
    let [k, peep] = drawn(c);
    let (at, turn) = taken(c, &h, far(c).rem_euclid(STEP) * (1.0 - ((k + peep) * 6.0).min(1.0)));
    j.slide(CARD, at - Vec3::new(0.0, h.at.y + HALO + 12.0, o.z)).face(CARD, turn, 1.0);
    // ---- the seat gives a little, as if there were somebody on it; and it hangs down when somebody comes who has a body
    let pat = if here(c) { 0.0 } else { let a = idles(c, 1).at; (1.0 - ((a.y - 38.6) / 2.5).clamp(0.0, 1.0)) * (1.0 - ((a.x - 8.0) / 6.0).clamp(0.0, 1.0)) };
    j.turn(PAN, Vec3::X, if body.is_some() { -90.0 } else { -1.2 * here(c) as u8 as f32 - 0.5 * c.sway(0.15, 0.0) - 1.6 * pat });

    // ---- the hood
    let (at, turn) = hood_at(c, &h);
    reaches(j, [HOOD[0], HOOD[1]], BOOM, at, Vec3::new(0.0, 1.0, 0.25));
    j.face(HOOD[2], turn, 1.0);
    for i in 0..8 {
        curls(j, i, tip(c, &h, i));
    }

    // ---- its hands
    for (i, (q, a)) in LR.into_iter().zip(hands(c, &h)).enumerate() {
        let [s, e, w, fingers] = ARM[i];
        let to = a.at - a.turn * PALM;
        reaches(j, [s, e], [SHOULDER, ELBOW, WRIST].map(|v| side(v, q)), to, elbow(q, to, body.is_some()));
        j.face(w, a.turn, 1.0);
        j.turn(fingers, Vec3::NEG_X, a.bent);
    }

    // ---- the mouth
    let (end, to) = horn(c, &h);
    let dir = (to - end).normalize_or(Vec3::NEG_Z);
    // (when it is before somebody's face its elbow is before the chair, and not in the ear of it)
    let near = 1.0 - ((end.x - 4.0) / 12.0).clamp(0.0, 1.0);
    // (and it stands higher for whoever is tall)
    let high = Vec3::Y * stem(c);
    j.slide(STEM, high);
    reaches(j, [MOUTH[0], MOUTH[1]], STALK.map(|v| v + high), end, Vec3::new(0.55, 1.0, -0.35).lerp(Vec3::new(0.4, 0.5, -1.0), near));
    j.face(MOUTH[2], both(Vec3::NEG_Z, Vec3::Y, dir, Vec3::Y), 1.0);
    let (o, wide) = voice(c);
    let (o, wide) = (o + 0.03 * (1.0 + c.sway(0.15, 0.6)), wide);
    let kiss = (-wide).max(0.0);
    j.turn(UPPER, Vec3::X, 15.0 * o).size(UPPER, Vec3::new(1.0 + 0.13 * wide, 1.0 + 0.10 * kiss, 1.0 + 0.10 * kiss));
    j.turn(LOWER, Vec3::X, -25.0 * o).size(LOWER, Vec3::new(1.0 + 0.13 * wide, 1.0 + 0.06 * kiss, 1.0 + 0.08 * kiss));
    j.turn(TONGUE, Vec3::X, 5.0 + 16.0 * o * (c.t * 9.0).sin().max(0.0) - 8.0 * o);

    // ---- what is written down
    let far = runs(c);
    let line = far * 8.0;
    j.turn(DRUM, Vec3::X, -360.0 * far);
    j.slide(PAPER, Vec3::NEG_Y * LINE * (line - line.floor()));
    let (lifted, runs) = match b.what { READ | WHISPER => (0.0, voice(c).0), DRIFT => (0.0, 0.0), NAME => (0.0, voice(c).0), CLEAR | BREATH => (6.0 * (1.0 - c.from(0.7, 0.9)), 0.0), _ => (7.0 + 1.0 * c.sway(0.15, 0.2), 0.0) };
    // (one long line is all there is to be written down of it, as long as nothing happens)
    let along = if b.what == DRIFT { 5.0 * (c.k * TAU).sin() } else { 4.0 * runs * (c.since() * 13.0).sin() };
    j.turn(PEN, Vec3::Y, along).turn(PEN, Vec3::X, lifted);
    let (at, turn, much) = note(c);
    j.slide(NOTE, at - TORN).face(NOTE, turn, 1.0);
    let crushed = if b.what == REST { ((c.k - 0.44) / 0.20).clamp(0.0, 1.0) } else { 0.0 };
    j.size(NOTE, Vec3::new(1.0, 1.0 - 0.6 * crushed, 1.0 + crushed) * much.max(0.001));

    // ---- the lamp
    let (to, _) = light(c, &h);
    j.aim(LAMP, Vec3::NEG_Z, to, 1.0);
}

/// Somebody who still has a body is where they stand, whatever it does. Whoever has none is where the collar is.
fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    (hand == 0).then(|| stands(c).map_or_else(|| Grip::new(j.grip(COLLAR)), |l| Grip { at: place(Vec3::new(0.0, l.long(), NECK.z), Quat::IDENTITY), held: Held::hung() }))
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let c = &begun(c);
    let h = head(c);
    let mut push = |what: Stuff, at: Vec3, way: Vec3, much: f32, hue: u32| out.push(Fx { what, at, way, much, hue });
    // ---- the lamp
    let m = j.at(LAMP);
    let (_, much) = light(c, &h);
    push(Stuff::Glow, m.transform_point3(SHINE + Vec3::NEG_Z * 9.0), Vec3::X * 100.0, much, 0xFFEED8);
    // and the one in the palm of the hood
    push(Stuff::Glow, j.at(HOOD[2]).transform_point3(BOOM[2] - Vec3::Y * 13.0), Vec3::X * 40.0, 0.22, 0xFFC890);
    let mouth = j.at(MOUTH[2]);
    let (lips, ahead) = (mouth.transform_point3(STALK[2] + Vec3::NEG_Z * 13.0), mouth.transform_vector3(Vec3::NEG_Z));
    let (o, _) = voice(c);
    match c.beat.what {
        SEAM if (0.58..0.70).contains(&c.k) => {
            let i = [2.0f32, 3.0, 5.0, 6.0][(c.dice % 4) as usize];
            push(Stuff::Arc, h.on(0.0, 10.4, 0.0) + h.turn() * round(22.5 + 45.0 * i) * 6.6, h.turn() * (round(22.5 + 45.0 * i) * 3.0 + Vec3::Y * 4.0), 0.7, 0x9AD0FF);
            push(Stuff::Glow, h.on(0.0, 12.0, 0.0), Vec3::X * 46.0, 0.9, 0xA8D8FF);
        }
        // (nobody has blown it out for some time)
        CLEAR if o > 0.25 => push(Stuff::Dust, lips, ahead * 16.0 + Vec3::NEG_Y * 2.0, 0.9 * o, 0xC8B898),
        READ if c.beat.arg & 8 > 0 && o > 0.1 => push(Stuff::Dust, lips, ahead * 7.0 + Vec3::NEG_Y * 4.0, 0.3 * o, 0xC8B898),
        WHISPER if o > 0.05 => push(Stuff::Steam, lips + ahead * 1.0, ahead * 9.0 + Vec3::Y * 3.0, 0.5 * o, 0xE8E4DC),
        DRAW | NAME | AWAY => push(Stuff::Glow, j.pivot(CARD) + Vec3::new(-2.0, 1.0, -6.0), Vec3::X * 34.0, 0.9 * drawn(c)[0], 0xFFF0D0),
        _ => {}
    }
    // ---- behind their eyelids. It comes through between the fingers
    let k = match c.beat.what { DUSK => c.from(0.7, 1.0), DRIFT | WHISPER => 1.0, START => 1.0 + 2.2 * c.over(0.04, 0.09, 0.25, 0.7), DAWN => 1.0 - c.from(0.0, 0.3), _ => 0.0 };
    if k > 0.0 && c.load.is_none_or(|l| l.soul) {
        let x = 3.0 * (c.t * 1.9).sin() + 1.2 * (c.t * 7.3).sin();
        push(Stuff::Glow, h.on(x, 7.0, -8.0), Vec3::X * 30.0, k * (0.40 + 0.18 * (c.t * 5.1).sin() * (c.t * 1.3).sin()), 0x9FB4FF);
    }
}

// ---------------------------------------------------------------------------------------- what it does

/// Is there a head in it, by itself or on somebody.
fn fits(l: &Cargo) -> bool {
    l.sort == Sort::Head || l.sort == Sort::Body && l.has(Seat::Head)
}
/// What everything begins with, for somebody who stands there on their own feet: something that is over before anybody has seen it. (Whoever runs it does not say who was in it while it still
/// had nothing to do, and goes over from there in the first beat. All of it would be where it is for a head, as long as that takes: so it is to take no time.)
fn begins(l: &Cargo) -> Vec<Beat> {
    if l.sort == Sort::Body { vec![Beat::new(STOOD, 0.05)] } else { vec![] }
}
/// So many seconds in all and no more.
fn within_reason(mut v: Vec<Beat>, most: f32) -> Vec<Beat> {
    let all: f32 = v.iter().map(|b| b.secs).sum();
    for b in v.iter_mut().filter(|b| b.what != STOOD) {
        b.secs *= (most / all).min(1.0);
    }
    v
}

fn aloud(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let afraid = if l.soul && l.awake { l.fear } else { 0.0 };
    let mut v = begins(l);
    v.push(Beat::new(COME, r.range(2.2, 2.8)));
    v.push(Beat::of(FEEL, r.below(4) as u8, r.range(3.2, 4.2)));
    v.push(Beat::new(SEAM, r.range(2.2, 2.8)));
    // ---- three of them, in any order; and which of those comes twice, or not at all
    let mut left: Vec<u8> = vec![0, 1, 2];
    let mut last = left.remove(r.below(3));
    v.push(Beat::of(CLEAR, last, r.range(2.6, 3.2)));
    if !l.soul {
        // it opens its mouth. It has never happened to it before that there was nothing
        for _ in 0..1 + r.below(2) {
            v.push(Beat::of(READ, last | 8, r.range(2.0, 2.8)));
            last = r.below(3) as u8;
            v.push(Beat::of(CLEAR, last, r.range(2.2, 2.8)));
        }
        v.push(Beat::of(READ, last | 8, r.range(2.6, 3.4)));
        v.push(Beat::of(OUT, last, r.range(1.8, 2.2)));
        v.push(Beat::new(GIVE, r.range(2.8, 3.2)).does(Does::Reads).at(0.62));
        v.push(Beat::new(REST, r.range(2.6, 3.0)));
        return v;
    }
    let n = 1 + r.below(2) + (r.chance(0.3) as usize);
    let mut shy = false;
    for i in 0..n {
        v.push(Beat::of(READ, last, r.range(3.8, 5.4)));
        // (it knows very well where that was)
        if !shy && l.awake && r.chance(0.30 + 0.55 * afraid) {
            v.push(Beat::of(SHY, last, r.range(4.4, 5.2)));
            shy = true;
        } else if r.chance(0.5) {
            v.push(Beat::of(BREATH, last, r.range(1.5, 2.1)));
        }
        if i + 1 < n && !left.is_empty() {
            last = left.remove(r.below(left.len()));
        }
    }
    // ---- and the last of the voices is theirs
    if let Some(b) = v.last().copied().filter(|b| b.what == READ) {
        v.push(Beat::of(BREATH, b.arg, r.range(1.4, 1.9)));
    }
    v.push(Beat::of(READ, 3, r.range(4.6, 6.0)));
    v.push(Beat::of(OUT, 3, r.range(2.0, 2.6)));
    v.push(Beat::new(GIVE, r.range(3.2, 3.8)).does(Does::Reads).at(0.62));
    v.push(Beat::new(REST, r.range(2.8, 3.2)));
    within_reason(v, 39.5)
}
fn name(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let mut v = begins(l);
    v.push(Beat::new(COME, r.range(1.9, 2.4)));
    // ---- how often it takes the wrong one; and whether it goes one too far
    let wrong = if l.soul { r.below(3) } else { 2 + r.below(2) };
    let past = l.soul && r.chance(0.75);
    for _ in 0..wrong {
        v.push(Beat::new(FLIP, r.range(1.8, 2.6)));
        v.push(Beat::of(NOT, r.below(2) as u8, r.range(1.7, 2.2)));
    }
    v.push(Beat::of(FLIP, past as u8, r.range(2.8, 3.8)));
    if past {
        v.push(Beat::new(BACK, r.range(1.5, 2.0)));
    }
    v.push(Beat::new(DRAW, r.range(2.4, 3.0)));
    v.push(Beat::of(NAME, (!l.soul) as u8 * 8, if l.soul { r.range(3.8, 5.0) } else { r.range(2.6, 3.2) }).does(Does::Own(1)).at(0.44));
    v.push(Beat::new(AWAY, r.range(2.8, 3.3)));
    v.push(Beat::of(REST, 1, r.range(2.0, 2.4)));
    within_reason(v, 29.5)
}
fn dreams(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if !fits(l) {
        return vec![];
    }
    let mut v = begins(l);
    v.push(Beat::new(DUSK, r.range(3.6, 4.4)));
    v.push(Beat::of(DRIFT, r.below(3) as u8, r.range(3.6, 5.0)));
    if !l.soul {
        // there is nothing. It waits all the same, for as long as it always does
        for _ in 0..2 + r.below(2) {
            v.push(Beat::of(DRIFT, r.below(3) as u8, r.range(3.0, 5.0)));
        }
        v.push(Beat::of(WHISPER, 8, r.range(3.0, 3.6)).does(Does::Own(2)).at(0.7));
        v.push(Beat::new(DAWN, r.range(2.8, 3.4)));
        v.push(Beat::of(REST, 2, r.range(2.0, 2.4)));
        return v;
    }
    let n = 2 + r.below(2);
    let at = r.below(n + 1);
    for i in 0..n {
        v.push(Beat::of(WHISPER, r.below(3) as u8, r.range(4.6, 6.2)));
        if i == at {
            v.push(Beat::of(START, r.below(2) as u8, r.range(2.6, 3.4)));
        }
        if i + 1 < n {
            v.push(Beat::of(DRIFT, r.below(3) as u8, r.range(3.2, 5.0)));
        }
    }
    // (what it has whispered last of all is what is written down)
    if let Some(b) = v.iter_mut().rfind(|b| b.what == WHISPER) {
        (b.does, b.when) = (Does::Own(2), 0.84);
    }
    v.push(Beat::new(DAWN, r.range(3.0, 3.8)));
    v.push(Beat::of(REST, 2, r.range(2.0, 2.6)));
    within_reason(v, 44.5)
}

fn feels(b: &Beat) -> Touch {
    match b.what {
        COME => Touch::Taken,
        FEEL | DRAW => Touch::Looked,
        SEAM => Touch::Opened,
        CLEAR | DRIFT => Touch::Waits,
        READ | NAME | WHISPER | FLIP => Touch::Read,
        SHY | DUSK | START => Touch::Held,
        GIVE => Touch::Judged,
        REST => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        COME => &[Heard(0.06, "creak_brass", 0.2), Heard(0.20, "servo", 0.2), Heard(0.44, "bone_fan", 0.2)],
        FEEL => &[Heard(0.08, "drum_fingers", 0.2), Heard(0.34, "drum_fingers", 0.2), Heard(0.58, "drum_fingers", 0.15), Heard(0.85, "tock", 0.2), Heard(0.92, "tock", 0.25)],
        SEAM => &[Heard(0.06, "drum_fingers", 0.15), Heard(0.32, "creak_brass", 0.2), Heard(0.585, "needle", 0.35), Heard(0.63, "click", 0.3)],
        CLEAR => &[Heard(0.03, "creak_brass", 0.25), Heard(0.34, "horn_cough", 0.35), Heard(0.64, "tape", 0.2)],
        READ if b.arg & 8 > 0 => &[Heard(0.14, "old_breath", 0.25), Heard(0.88, "click", 0.15)],
        READ if b.arg & 3 == 3 => &[Heard(0.05, "horn_reads", 0.35), Heard(0.12, "scribble", 0.2), Heard(0.56, "horn_reads", 0.30)],
        READ => &[Heard(0.05, "horn_reads", 0.35), Heard(0.14, "scribble", 0.2), Heard(0.40, "tape", 0.12), Heard(0.64, "scribble", 0.2)],
        BREATH => &[Heard(0.12, "breath", 0.25), Heard(0.34, "tape", 0.2), Heard(0.56, "tock", 0.2)],
        SHY => &[Heard(0.05, "strain", 0.15), Heard(0.25, "creak_brass", 0.2), Heard(0.46, "silk", 0.2), Heard(0.50, "servo", 0.15), Heard(0.84, "silk", 0.2)],
        OUT => &[Heard(0.16, "wet_pull", 0.15), Heard(0.36, "bone_fan", 0.2), Heard(0.60, "creak_brass", 0.15)],
        GIVE => &[Heard(0.20, "page", 0.2), Heard(0.26, "tear", 0.2), Heard(0.44, "tape", 0.2), Heard(0.60, "page", 0.3)],
        REST => &[Heard(0.10, "bone_fan", 0.15), Heard(0.50, "page", 0.15), Heard(0.90, "clunk", 0.15)],
        // (the last time it takes longer over it: then it is the right one)
        FLIP if b.secs > 2.62 => &[Heard(0.0, "card_found", 0.35), Heard(0.94, "tock", 0.3)],
        FLIP => &[Heard(0.0, "card_run", 0.35), Heard(0.94, "tock", 0.3)],
        NOT => &[Heard(0.32, "page", 0.25), Heard(0.56, "old_breath", 0.15), Heard(0.76, "tock", 0.25)],
        BACK => &[Heard(0.36, "creak_brass", 0.15), Heard(0.58, "tock", 0.35)],
        DRAW => &[Heard(0.28, "page", 0.25), Heard(0.60, "creak_brass", 0.15), Heard(0.90, "servo", 0.15)],
        NAME if b.arg & 8 > 0 => &[Heard(0.10, "page", 0.15), Heard(0.40, "old_breath", 0.15)],
        NAME => &[Heard(0.10, "page", 0.15), Heard(0.40, "horn_word", 0.4), Heard(0.60, "horn_word", 0.3)],
        AWAY => &[Heard(0.30, "creak_brass", 0.15), Heard(0.60, "tock", 0.3)],
        DUSK => &[Heard(0.05, "shutter", 0.2), Heard(0.30, "creak_brass", 0.15), Heard(0.86, "silk", 0.2)],
        DRIFT => &[Heard(0.24, "silk", 0.15), Heard(0.50, "tock", 0.12), Heard(0.70, "silk", 0.12)],
        WHISPER if b.arg & 8 > 0 => &[Heard(0.30, "old_breath", 0.2)],
        WHISPER => &[Heard(0.05, "creak_brass", 0.12), Heard(0.24, "horn_whisper", 0.3), Heard(0.54, "horn_whisper", 0.25), Heard(0.88, "breath", 0.12)],
        START => &[Heard(0.05, "strain", 0.15), Heard(0.10, "drum_fingers", 0.2), Heard(0.45, "silk", 0.2)],
        DAWN => &[Heard(0.10, "silk", 0.15), Heard(0.40, "shutter", 0.2), Heard(0.55, "bone_fan", 0.15)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::READER,
    draw: frame,
    calls: "the reader",
    says: "A chair for somebody who is only a head, and a mouth that says what is in there. It has hands. When there is nobody in it, it pats the seat.",
    ways: &[
        Way { calls: "read aloud", says: "It feels for the seam, goes in, and clears its throat. It does all the voices. If they turn away it turns their face to you again.", plan: aloud },
        Way { calls: "look for a name", says: "All of them are on cards, and it goes through those quickly. It holds the one up to the light, and says it to you.", plan: name },
        Way { calls: "read what it dreams", says: "The lamp goes down, and a hand is laid over their eyes. It is whispered, so as not to wake them.", plan: dreams },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("clockwork", 0.12)),
    places: 1,
    ports: &[],
    solid: &[[-22.0, 0.0, 10.0, 22.0, 104.0, 42.0], [-24.0, 0.0, -22.0, -13.0, 46.0, 10.0], [13.0, 0.0, -22.0, 24.0, 46.0, 10.0], [24.0, 0.0, -22.0, 40.0, 60.0, 10.0], [-39.0, 0.0, -12.0, -24.0, 44.0, 6.0], [-34.0, 0.0, -38.0, -18.0, 15.0, -22.0]],
}];
