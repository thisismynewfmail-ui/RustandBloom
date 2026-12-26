//! Bodies for what goes on two wheels, behind a horse, on coal or on the water.
//!
//! The same trade as `wheels.rs`, older tools: here are the bicycle, the scooter and the motorbike,
//! the handcart, the wain and the coach, the steam wagon and the rowing boat.

use super::props::{M, Q_GLOW, W};
use super::wheels::*;
use crate::color::Rgb;
use crate::life::drive::makes::*;
use glam::{Quat, Vec3};

const RUBBER: Rgb = hue(0x33343A);
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub(super) fn build(k: &mut Shop, d: &Dress) {
    match d.make {
        Make::Bicycle => bicycle(k, d),
        Make::Motorbike => motorbike(k, d),
        Make::Scooter => scooter(k, d),
        Make::HandCart => handcart(k, d),
        Make::Wain => wain(k, d),
        Make::Coach => coach(k, d),
        Make::SteamWagon => steam(k, d),
        _ => boat(k, d),
    }
}

/// A wheel one can see through: tyre, rim, hub, and spokes from side to side.
fn spoked(m: &mut M, r: f32, wide: f32, thick: f32, n: usize) {
    m.hoop([r - thick, r], wide, 16, "tyre", RUBBER);
    m.hoop([r - thick - 1.0, r - thick], wide * 0.62, 16, "brushed", hue(0xD8DCE0));
    for i in 0..n {
        m.r(0.0, 0.0, 0.0, 0.45, (r - thick) * 2.0 - 1.0, 0.45, [i as f32 * 180.0 / n as f32, 0.0, 0.0], "brushed", hue(0xC8CCD2));
    }
    m.disc(r * 0.13 + 0.4, [-wide * 0.55 - 0.4, wide * 0.55 + 0.4], 8, "brushed", "brushed", W);
}

/// A cartwheel: iron round wood.
fn cartwheel(m: &mut M, r: f32, wide: f32, n: usize, wood: &str, iron: &str) {
    let h = wide * 0.5;
    m.hoop([r - 0.9, r], wide, 16, iron, hue(0xB0B2B6));
    m.hoop([r - 3.2, r - 0.9], wide * 0.9, 16, wood, W);
    for i in 0..n {
        m.r(0.0, 0.0, 0.0, wide * 0.5, r * 2.0 - 5.0, 1.7, [i as f32 * 180.0 / n as f32, 0.0, 0.0], wood, W);
    }
    m.disc(3.0, [-h - 1.4, h + 1.4], 8, wood, wood, W);
    m.disc(1.7, [-h - 2.2, h + 2.2], 8, iron, iron, W);
}

/// What is heaped in the back, by how much of it there is. What the husbandmen and the wreckers of
/// the neon city cart about is not turnips.
pub(super) fn goods(m: &mut M, d: &Dress, y: f32, x: [f32; 2], z: [f32; 2]) {
    if d.load < 0.02 {
        return;
    }
    let (nx, nz) = (((x[1] - x[0]) / 12.5).floor().max(1.0) as i64, ((z[1] - z[0]) / 12.5).floor().max(1.0) as i64);
    let (dx, dz) = ((x[1] - x[0]) / nx as f32, (z[1] - z[0]) / nz as f32);
    for layer in 0..2i64 {
        for i in 0..nx {
            for j in 0..nz {
                let n = 200 + (layer * 64 + i * 16 + j) * 7;
                if d.h(n) > d.load * 1.25 - layer as f32 * 0.62 {
                    continue;
                }
                let (px, pz) = (x[0] + (i as f32 + 0.5) * dx + (d.h(n + 1) - 0.5) * 1.6, z[0] + (j as f32 + 0.5) * dz + (d.h(n + 2) - 0.5) * 1.6);
                let (py, turn) = (y + layer as f32 * 9.5, (d.h(n + 3) - 0.5) * 26.0);
                let kind = (d.h(n + 4) * 5.0) as i32;
                match (d.culture, kind) {
                    (9, 0 | 1) => { m.r(px, py + 4.0, pz, 10.0, 8.0, 9.0, [0.0, turn, 0.0], "hide", W); m.r(px + 1.0, py + 8.6, pz, 3.0, 2.0, 3.0, [0.0, turn, 20.0], "hide", W); }
                    (9, 2) => { m.r(px, py + 4.6, pz, 10.6, 9.2, 10.6, [0.0, turn, 0.0], "bio_plate", W); m.r(px, py + 9.4, pz, 9.0, 1.0, 9.0, [0.0, turn, 0.0], "skull", W); }
                    (9, _) => for q in 0..4 { m.r(px + (d.h(n + q) - 0.5) * 6.0, py + 1.6 + q as f32 * 1.5, pz, 1.8, 1.8, 13.0, [d.h(n + q + 9) * 20.0, d.h(n + q) * 90.0, 0.0], "bio_bone", W); },
                    // arms, and now and then a face, with the light still on
                    (3, 0..=2) => {
                        for q in 0..3 {
                            let (a, e) = (d.h(n + q + 20) * 160.0, 14.0 + d.h(n + q) * 26.0);
                            m.r(px, py + 2.0 + q as f32 * 2.2, pz, 2.6, 2.6, 8.0, [e, a, 0.0], "ceramic", hue(0xE8E2DC));
                            m.r(px + 2.0, py + 3.0 + q as f32 * 2.2, pz + 3.0, 1.6, 1.6, 6.0, [e - 40.0, a, 0.0], "steel_dark", W);
                        }
                        if kind == 0 {
                            m.r(px - 1.0, py + 8.0, pz, 6.0, 7.0, 6.4, [30.0, turn * 6.0, 14.0], "ceramic", hue(0xE8DCD4));
                            m.mark(Q_GLOW, |m| m.r(px - 1.0, py + 8.6, pz, 4.4, 1.0, 7.0, [30.0, turn * 6.0, 14.0], "plastic", hue(0xC83A3A)));
                        }
                    }
                    (_, 0) => { m.r(px, py + 5.0, pz, 10.6, 10.0, 10.6, [0.0, turn, 0.0], "crate", W); }
                    (_, 1) => m.drum(px, py, pz, 4.8, 11.0, "crate", "barrel", W),
                    (_, 2) => { m.r(px, py + 3.6, pz, 10.0, 7.2, 8.6, [0.0, turn, 0.0], "cloth_twill", hue(0xC8AE80)); m.r(px + 3.0, py + 7.6, pz, 3.0, 1.8, 3.0, [0.0, turn, 0.0], "cloth_twill", hue(0xB89A6A)); }
                    (_, 3) => { m.r(px, py + 3.0, pz, 10.0, 6.0, 10.0, [0.0, turn, 0.0], "wicker", W); m.r(px, py + 6.0, pz, 8.8, 1.6, 8.8, [0.0, turn, 0.0], d.pick(n + 5, &["fruit_red", "veg_leaf", "fruit_orange", "fruit_green"]), W); }
                    _ => m.r(px, py + 4.4, pz, 11.0, 8.8, 11.0, [0.0, turn, 0.0], "hay", W),
                }
            }
        }
    }
}

/// Where the front of something one sits astride turns, and how far that leans back.
fn stem(make: Make) -> ([f32; 3], f32) {
    match make {
        Make::Motorbike => ([0.0, 28.0, -15.0], 0.44),
        Make::Scooter => ([0.0, 25.0, -12.4], 0.35),
        _ => ([0.0, 25.0, -12.2], 0.30),
    }
}

/// Into the leaning space of the fork from the upright one of the frame.
fn lean(make: Make, p: Vec3) -> Vec3 {
    let (at, tilt) = stem(make);
    Quat::from_rotation_x(-tilt) * (p - Vec3::from(at))
}

/// Where the hands go: right and left grip, measured from the stem.
pub fn grips(make: Make) -> Vec3 {
    match make {
        Make::Motorbike => v(10.6, 4.4, 1.8),
        Make::Scooter => v(9.4, 7.0, 1.6),
        _ => v(8.2, 7.4, 3.6),
    }
}
pub fn stem_of(make: Make) -> (Vec3, f32) {
    let (at, tilt) = stem(make);
    (at.into(), tilt)
}

fn bicycle(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    let [zf, zr, _, r, _, wide] = s.axle;
    let t = d.tier.min(4) as usize;
    let c = hue(d.pick(1, &[0xE8B62C, 0x3A7A8A, 0xB8443A, 0x2C3038, 0x4A7446, 0xE8E4DA])).mix(hue(0x8A7060), [0.45, 0.2, 0.05, 0.0, 0.0][t]);
    let (bb, head, post, axle) = (v(0.0, 10.0, 0.0), v(0.0, 24.6, -12.0), v(0.0, 23.0, 6.6), v(0.0, r, zr));
    let paint = "plastic";
    k.part(Joint::Body, [0.0; 3], 0.0, |m| {
        m.mark(PAINT, |m| {
            m.bar(head - v(0.0, 2.6, 0.6), bb, 1.7, paint, c);
            // some are made to be got onto in a skirt
            let low = d.h(2) < 0.5;
            m.bar(head, if low { bb.lerp(post, 0.42) } else { post }, 1.5, paint, c);
            m.bar(bb, post, 1.6, paint, c);
            m.bar(head + v(0.0, 2.0, 0.7), head - v(0.0, 4.4, -1.4), 2.2, paint, c);
            for q in [-1.0f32, 1.0] {
                m.bar(axle + v(q * 1.5, 0.0, 0.0), bb + v(q * 1.2, 0.0, 0.0), 0.8, paint, c);
                m.bar(axle + v(q * 1.5, 0.0, 0.0), post + v(q * 1.0, -1.0, 0.0), 0.8, paint, c);
            }
            guard(m, axle, r + 1.0, [-150.0, 50.0], 2.4, c);
        });
        m.bar(post, v(0.0, 26.0, 7.4), 1.0, "brushed", W);
        m.t(0.0, 25.8, 9.4, 5.6, 1.7, 5.4, "leather", hue(0xF0C8A0));
        m.t(0.0, 25.8, 4.8, 2.4, 1.4, 5.0, "leather", hue(0xF0C8A0));
        // a rack behind, with what fits on it
        for q in [-1.8, 0.0, 1.8] {
            m.b(q, 23.4, 17.0, 0.6, 0.6, 15.0, "steel_dark");
        }
        m.bar(axle + v(2.0, 0.0, 0.0), v(2.0, 23.4, 21.0), 0.6, "steel_dark", W);
        m.bar(axle - v(2.0, 0.0, 0.0), v(-2.0, 23.4, 21.0), 0.6, "steel_dark", W);
        if d.load > 0.02 {
            m.t(0.0, 24.0, 17.0, 9.0, 6.0, 12.0, "leather", hue(0xF4D0A8));
            m.t(0.0, 28.4, 17.0, 9.4, 0.8, 12.4, "leather", hue(0xC09878));
            m.t(0.0, 26.0, 10.8, 1.6, 2.4, 0.5, "brass", W);
        }
        // the chain and what keeps skirts out of it
        m.t(2.0, 8.2, 8.0, 0.5, 0.7, 17.0, "steel_dark", DARK);
        m.mark(PAINT, |m| m.t(2.4, 10.6, 8.0, 0.5, 2.6, 16.0, paint, c));
        m.light(if d.harm.lamps >> 2 & 1 == 0 { Lamp::Tail } else { Lamp::None }, 0.0, 19.6, 24.8, 2.6, 2.2, 1.0, "ceramic", hue(0xE8281E));
        if t >= 2 {
            m.t(0.0, 14.0, 5.4, 1.8, 6.0, 1.8, "brushed", hue(0xC8D8E0));
        }
    });
    let l = |p: Vec3| lean(d.make, p);
    let (at, tilt) = stem(d.make);
    k.part(Joint::Fork, at, tilt, |m| {
        let hub = l(v(0.0, r, zf));
        for q in [-1.0f32, 1.0] {
            m.mark(PAINT, |m| m.bar(v(q * 1.6, -3.0, 0.0), hub + v(q * 1.6, 0.0, 0.0), 0.9, paint, c));
            m.bar(v(q * 1.0, 6.0, 0.0), v(q * 8.2, 7.4, 0.4), 1.0, "brushed", W);
            m.bar(v(q * 8.2, 7.4, 0.2), v(q * 8.2, 7.4, 5.0), 1.0, "brushed", W);
            m.t(q * 8.2, 6.6, 4.4, 1.7, 1.7, 5.0, "leather", hue(0xC09878));
            m.bar(v(q * 7.8, 6.6, 1.0), v(q * 6.6, 5.4, 4.6), 0.5, "steel_dark", W);
        }
        m.t(0.0, -3.4, 0.0, 4.2, 1.2, 1.4, "brushed", W);
        m.bar(v(0.0, -2.0, 0.0), v(0.0, 6.6, 0.0), 1.3, "brushed", W);
        m.mark(PAINT, |m| guard(m, hub, r + 1.0, [-60.0, 110.0], 2.4, c));
        m.t(4.4, 7.4, 1.0, 1.8, 1.5, 1.8, "brass", W);
        lantern(m, d, v(0.0, 0.6, -2.4), 3.0, Lamp::Head);
        // a basket for the shopping
        if d.h(3) < 0.75 {
            let (y, z) = (1.6, -7.8);
            m.t(0.0, y, z, 10.6, 0.7, 7.6, "wicker", W);
            for q in [-1.0f32, 1.0] {
                m.t(q * 5.4, y, z, 0.7, 7.0, 7.6, "wicker", W);
                m.t(0.0, y, z + q * 3.6, 10.6, 7.0, 0.7, "wicker", W);
            }
            if d.load > 0.3 {
                m.r(1.6, y + 6.0, z, 2.4, 2.4, 13.0, [38.0, 20.0, 0.0], "crust", W);
                m.t(-2.0, y + 1.0, z, 5.0, 4.8, 5.0, "paper", W);
            }
        }
    });
    k.part(Joint::Crank, bb.into(), 0.0, |m| {
        m.disc(3.2, [1.8, 2.4], 10, "brushed", "brushed", W);
        m.t(3.0, 0.0, 0.0, 0.8, 6.4, 1.1, "brushed", W);
        m.t(-3.0, -6.4, 0.0, 0.8, 6.4, 1.1, "brushed", W);
        m.t(0.0, -0.7, 0.0, 6.6, 1.4, 1.4, "steel_dark", W);
    });
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.part(Joint::Pedal(i as u8), [q * 4.8, bb.y + q * 6.4, 0.0], 0.0, |m| m.t(0.0, -0.6, 0.0, 3.0, 1.2, 3.4, "steel_dark", W));
    }
    for (i, z) in [(0u8, zf), (2, zr)] {
        k.part(Joint::Wheel(i), [0.0, r, z], 0.0, |m| spoked(m, r, wide, 1.4, 7));
    }
}

/// A mudguard: so many short plates round a wheel, from one bearing to another, 0 on top and
/// forward counted as less.
fn guard(m: &mut M, hub: Vec3, r: f32, arc: [f32; 2], wide: f32, c: Rgb) {
    let n = ((arc[1] - arc[0]) / 26.0).round().max(2.0) as i32;
    let step = (arc[1] - arc[0]) / n as f32;
    for i in 0..n {
        let a = (arc[0] + step * (i as f32 + 0.5)).to_radians();
        m.r(hub.x, hub.y + a.cos() * r, hub.z + a.sin() * r, wide, 0.8, r * step.to_radians() * 1.06, [a.to_degrees(), 0.0, 0.0], "plastic", c);
    }
}

/// A lamp in a round housing, looking forward.
fn lantern(m: &mut M, d: &Dress, at: Vec3, s: f32, lamp: Lamp) {
    m.t(at.x, at.y - s * 0.5, at.z, s, s, s * 0.7, "brushed", W);
    let ok = d.harm.lamps & 1 == 0;
    let (l, c) = if ok { (lamp, hue(0xFFF8E4)) } else { (Lamp::None, DARK) };
    m.light(l, at.x, at.y - s * 0.36, at.z - s * 0.4, s * 0.72, s * 0.72, s * 0.2, "ceramic", c);
}

fn plate_at(m: &mut M, d: &Dress, at: Vec3) {
    let (bg, fg) = if d.culture == 3 { (hue(0xF2F0E8), hue(0x1E6A4A)) } else { (hue(0xF0D25A), hue(0x24262C)) };
    m.t(at.x, at.y - 2.0, at.z, 10.4, 4.0, 0.5, "plastic", bg);
    m.write(&plate(d.culture, d.seed), at + v(0.0, 0.0, 0.3), 0.34, 2, fg, 0);
}

fn motorbike(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    let [zf, zr, _, r, _, wide] = s.axle;
    let t = d.tier.min(4) as usize;
    let east = d.culture == 3;
    let c = hue(d.pick(1, if east { &[0xD8387A, 0x1C1E24, 0x2FB4C0, 0xB7F22A] } else { &[0xB8443A, 0x24262C, 0x3A6A9A, 0xE0972C] })).mix(hue(0x8A7060), [0.45, 0.2, 0.05, 0.0, 0.0][t]);
    let hub = v(0.0, r, zr);
    k.part(Joint::Body, [0.0; 3], 0.0, |m| {
        // frame
        let head = v(0.0, 26.0, -14.0);
        for q in [-1.0f32, 1.0] {
            m.bar(head + v(q, 0.0, 0.0), v(q * 4.0, 9.0, -8.0), 1.5, "steel_dark", DARK);
            m.bar(v(q * 4.0, 9.0, -9.0), v(q * 4.0, 8.0, 9.0), 1.5, "steel_dark", DARK);
            m.bar(v(q * 4.0, 9.0, 8.0), hub + v(q * 4.0, 0.0, 0.0), 2.0, "brushed", hue(0xB8BCC2));
            m.bar(hub + v(q * 4.6, 0.6, 0.0), v(q * 4.6, 21.0, 16.0), 2.0, "brushed", W);
            for i in 0..5 {
                let p = (hub + v(q * 4.6, 1.0, 0.0)).lerp(v(q * 4.6, 20.0, 16.4), 0.3 + i as f32 * 0.13);
                m.r(p.x, p.y, p.z, 2.9, 0.7, 2.9, [-20.0, 0.0, 0.0], "steel_dark", W);
            }
            // pegs
            m.b(q * 6.6, 8.0, 3.0, 4.4, 1.2, 1.8, "steel_dark");
        }
        m.bar(head, v(0.0, 22.0, 20.0), 1.8, "steel_dark", DARK);
        // the engine: cases, and two cylinders in a vee, finned
        m.b(0.0, 7.0, -1.0, 9.0, 7.0, 13.0, "steel");
        m.disc(3.6, [4.4, 6.0], 10, "brushed", "brushed", W);
        let n = m.q.len();
        m.place(n - 18, v(0.0, 10.4, -2.0), Quat::IDENTITY);
        for (z, a) in [(-4.6f32, -24.0f32), (2.6, 24.0)] {
            m.r(0.0, 17.0, z, 5.0, 9.0, 5.0, [a, 0.0, 0.0], "steel_dark", W);
            for i in 0..5 {
                let u = Quat::from_rotation_x(a.to_radians()) * v(0.0, i as f32 * 1.7 - 3.0, 0.0);
                m.r(0.0, 17.0 + u.y, z + u.z, 7.4, 0.7, 7.0, [a, 0.0, 0.0], "brushed", W);
            }
        }
        // pipes down the right-hand side
        for (y, z) in [(15.0, -8.0), (14.0, 5.0)] {
            m.bar(v(3.0, y, z), v(5.6, 7.4, z + 3.0), 1.7, "brushed", W);
        }
        m.bar(v(5.6, 7.4, -5.0), v(5.6, 8.4, 14.0), 1.8, "brushed", W);
        m.bar(v(5.9, 8.4, 12.0), v(6.2, 11.4, 32.0), 3.0, "brushed", hue(0xD0D4DA));
        m.r(6.3, 11.6, 32.4, 1.6, 1.6, 1.0, [8.0, 0.0, 0.0], "plastic", DARK);
        // ---- tank, seat, tail
        m.mark(PAINT, |m| {
            m.r(0.0, 27.0, -7.0, 10.0, 7.0, 15.0, [-4.0, 0.0, 0.0], "plastic", c);
            m.r(0.0, 29.6, -7.4, 7.0, 3.0, 12.0, [-4.0, 0.0, 0.0], "plastic", c);
            m.t(0.0, 21.0, 20.0, 7.4, 4.0, 14.0, "plastic", c);
            m.r(0.0, 25.0, 28.4, 6.4, 3.4, 8.0, [14.0, 0.0, 0.0], "plastic", c);
            guard(m, hub, r + 1.6, [-20.0, 78.0], 6.2, c);
            for q in [-1.0f32, 1.0] {
                m.t(q * 4.6, 14.0, 9.0, 1.0, 6.4, 8.0, "plastic", c);
            }
        });
        m.disc(1.5, [-0.7, 0.7], 8, "brushed", "brushed", W);
        let n = m.q.len();
        m.place(n - 14, v(0.0, 31.4, -8.0), Quat::from_rotation_z(1.5708));
        m.t(0.0, 22.4, 5.4, 9.4, 3.2, 14.0, "leather", hue(0x6E6A72));
        m.t(0.0, 23.8, 16.6, 8.6, 3.2, 11.0, "leather", hue(0x6E6A72));
        let tail = if d.harm.lamps >> 2 & 1 == 0 { Lamp::Tail } else { Lamp::None };
        m.light(tail, 0.0, 25.0, 32.4, 5.0, 2.6, 1.2, "ceramic", hue(0xE8281E));
        for (l, q) in [(Lamp::Left, -1.0f32), (Lamp::Right, 1.0)] {
            m.light(l, q * 5.4, 24.4, 31.0, 2.4, 2.0, 1.8, "ceramic", hue(0xF0922A));
        }
        plate_at(m, d, v(0.0, 17.0, 34.6));
        if east && t >= 2 {
            let n = hue(d.pick(45, &[0x2AE8E0, 0xFF3D91, 0x9A5AFF]));
            for q in [-1.0f32, 1.0] {
                m.mark(Q_GLOW, |m| m.t(q * 5.0, 6.4, 0.0, 0.6, 0.7, 17.0, "plastic", n));
            }
        }
        if d.load > 0.02 {
            for q in [-1.0f32, 1.0] {
                m.t(q * 7.0, 13.0, 20.0, 4.6, 9.0, 13.0, "leather", hue(0xB89880));
                m.t(q * 7.0, 20.6, 20.0, 5.2, 2.0, 13.4, "leather", hue(0x98806C));
            }
        }
    });
    let (at, tilt) = stem(d.make);
    k.part(Joint::Fork, at, tilt, |m| {
        let hub = lean(d.make, v(0.0, r, zf));
        for q in [-1.0f32, 1.0] {
            m.bar(v(q * 4.0, 3.0, 0.0), v(q * 4.0, -12.0, hub.z * 0.6), 2.0, "brushed", W);
            m.bar(v(q * 4.0, -10.0, hub.z * 0.6), hub + v(q * 4.0, 0.0, 0.0), 2.6, "steel_dark", W);
            m.bar(v(q * 1.5, 3.4, 0.0), v(q * 7.0, 4.4, 0.6), 1.2, "brushed", W);
            m.bar(v(q * 6.6, 4.4, 0.4), v(q * 12.4, 4.4, 2.2), 1.2, "brushed", W);
            m.bar(v(q * 8.6, 4.4, 1.1), v(q * 12.6, 4.4, 2.3), 1.9, "leather", DARK);
            m.bar(v(q * 8.0, 4.8, -0.6), v(q * 12.0, 4.6, -0.8), 0.5, "brushed", W);
            // mirrors
            m.bar(v(q * 6.8, 4.6, 0.6), v(q * 9.4, 10.6, 0.0), 0.6, "steel_dark", W);
            m.t(q * 10.0, 10.0, 0.0, 5.0, 3.0, 0.8, "plastic", DARK);
            m.t(q * 10.0, 10.3, 0.5, 4.4, 2.4, 0.2, "brushed", hue(0xC8DCEA));
            m.light(if q < 0.0 { Lamp::Left } else { Lamp::Right }, q * 6.2, -1.0, -3.6, 2.2, 2.0, 1.8, "ceramic", hue(0xF0922A));
        }
        for y in [-3.4, 2.6] {
            m.t(0.0, y, 0.0, 9.6, 1.4, 3.0, "steel_dark", W);
        }
        m.mark(PAINT, |m| guard(m, hub, r + 1.5, [-62.0, 66.0], 6.0, c));
        // the lamp, in a nacelle or behind a screen
        m.t(0.0, -2.6, -5.0, 7.6, 7.4, 5.0, "brushed", W);
        let ok = d.harm.lamps & 1 == 0;
        m.light(if ok { Lamp::Head } else { Lamp::None }, 0.0, -1.8, -7.7, 6.0, 5.8, 0.8, "ceramic", if ok { hue(0xFFF8E4) } else { DARK });
        if east {
            m.mark(PAINT, |m| {
                m.r(0.0, 6.6, -5.4, 9.0, 6.0, 1.2, [24.0, 0.0, 0.0], "plastic", c);
                for q in [-1.0f32, 1.0] {
                    m.r(q * 5.0, 1.0, -4.4, 1.0, 10.0, 7.0, [0.0, q * 12.0, 0.0], "plastic", c);
                }
            });
            m.pane([v(4.2, 12.6, -2.2), v(4.2, 8.6, -4.6), v(-4.2, 8.6, -4.6), v(-4.2, 12.6, -2.2)], hue(0x8AA0B0), d.harm.front > 0.3);
        }
        m.mark(INSIDE | Q_GLOW, |m| {
            m.r(-2.0, 5.2, -1.6, 3.4, 0.4, 3.4, [18.0, 0.0, 0.0], "plastic", hue(0x1E3A34));
            m.r(2.0, 5.2, -1.6, 3.4, 0.4, 3.4, [18.0, 0.0, 0.0], "plastic", hue(0x1E3A34));
        });
    });
    for (i, z) in [(0u8, zf), (2, zr)] {
        k.part(Joint::Wheel(i), [0.0, r, z], 0.0, |m| {
            spoked(m, r, wide - if i == 0 { 1.0 } else { 0.0 }, 3.0, 5);
            m.hoop([2.4, 5.0], 0.8, 12, "brushed", W);
            let n = m.q.len();
            m.place(n - 48, v(if i == 0 { 2.8 } else { -2.8 }, 0.0, 0.0), Quat::IDENTITY);
        });
    }
}

fn scooter(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    let [zf, zr, _, r, _, wide] = s.axle;
    let t = d.tier.min(4) as usize;
    let coats: &[u32] = if d.culture == 3 { &[0xE8EAEC, 0x2FB4C0, 0xD8387A, 0x24262C, 0xE8D8B0] } else { &[0xE8D8B0, 0x9AC8B8, 0xC8503C, 0x5A7A9A, 0xE8E4DA] };
    let worn = [0.40, 0.2, 0.05, 0.0, 0.0][t];
    let c = hue(d.pick(1, coats)).mix(hue(0x8A7060), worn);
    let brown = hue(0xE0A080);
    k.part(Joint::Body, [0.0; 3], 0.0, |m| {
        m.t(0.0, 6.0, -3.0, 12.0, 2.0, 16.0, "plastic", DARK);
        m.mark(PAINT, |m| {
            // the shield for the knees, the hump under the seat
            m.r(0.0, 15.6, -11.6, 14.0, 19.0, 1.6, [16.0, 0.0, 0.0], "plastic", c);
            for q in [-1.0f32, 1.0] {
                m.r(q * 6.6, 15.0, -10.6, 1.4, 17.0, 2.6, [16.0, 0.0, 0.0], "plastic", c);
                m.t(q * 5.2, 9.0, 13.0, 2.4, 9.6, 21.0, "plastic", c);
                m.t(q * 6.2, 10.4, 14.4, 1.2, 6.4, 15.0, "plastic", c.scale(0.9));
            }
            m.t(0.0, 8.0, 3.6, 9.4, 12.6, 2.4, "plastic", c);
            m.t(0.0, 15.4, 13.6, 10.8, 5.4, 21.0, "plastic", c);
            m.t(0.0, 12.0, 23.6, 9.0, 5.6, 2.6, "plastic", c);
        });
        m.t(0.0, 20.8, 11.4, 9.6, 2.9, 17.0, "leather", brown);
        m.t(0.0, 23.2, 19.8, 9.0, 1.6, 4.0, "leather", brown.scale(0.85));
        // engine, silencer, stand
        m.t(-3.4, 5.0, 15.0, 4.0, 6.0, 10.0, "steel", W);
        m.t(4.4, 4.8, 18.0, 2.8, 2.8, 14.0, "brushed", hue(0xC0C4CA));
        for q in [-1.0f32, 1.0] {
            m.b(q * 2.0, 21.0, 24.4, 0.7, 0.7, 8.0, "brushed");
        }
        m.b(0.0, 21.0, 28.0, 6.0, 0.7, 0.7, "brushed");
        m.light(if d.harm.lamps >> 2 & 1 == 0 { Lamp::Tail } else { Lamp::None }, 0.0, 13.8, 25.2, 4.4, 2.8, 1.0, "ceramic", hue(0xE8281E));
        for (l, q) in [(Lamp::Left, -1.0f32), (Lamp::Right, 1.0)] {
            m.light(l, q * 5.6, 14.0, 24.0, 2.0, 2.0, 1.6, "ceramic", hue(0xF0922A));
        }
        m.t(0.0, 6.2, 25.6, 9.0, 5.4, 0.6, "plastic", DARK);
        plate_at(m, d, v(0.0, 9.0, 26.2));
        // whoever brings supper has a box to bring it in
        if d.load > 0.02 || d.culture == 3 && d.h(4) < 0.35 {
            m.mark(PAINT, |m| m.t(0.0, 22.0, 25.0, 12.0, 11.0, 11.0, "plastic", hue(0xC8322A)));
            m.t(0.0, 32.4, 25.0, 12.6, 1.4, 11.6, "plastic", hue(0xF0EEE8));
            m.write("HOT", v(0.0, 28.0, 30.7), 0.9, 2, hue(0xF0EEE8), 0);
        }
    });
    let (at, tilt) = stem(d.make);
    k.part(Joint::Fork, at, tilt, |m| {
        let hub = lean(d.make, v(0.0, r, zf));
        m.bar(v(0.0, 6.0, 0.0), v(0.0, -11.4, hub.z * 0.6), 2.4, "brushed", hue(0xB8BCC2));
        for q in [-1.0f32, 1.0] {
            m.bar(v(q * 2.8, -11.0, hub.z * 0.6), hub + v(q * 2.8, 0.0, 0.0), 1.6, "brushed", hue(0xB8BCC2));
            m.bar(v(q * 3.6, 7.0, 0.4), v(q * 11.0, 7.0, 2.0), 1.2, "brushed", W);
            m.bar(v(q * 7.4, 7.0, 1.1), v(q * 11.4, 7.0, 2.1), 2.0, "leather", brown);
            m.bar(v(q * 4.6, 8.0, 0.4), v(q * 7.6, 14.0, 0.0), 0.5, "brushed", W);
            m.t(q * 8.2, 13.4, 0.0, 3.8, 3.2, 0.8, "plastic", DARK);
            m.t(q * 8.2, 13.7, 0.5, 3.2, 2.6, 0.2, "brushed", hue(0xC8DCEA));
        }
        m.mark(PAINT, |m| {
            m.t(0.0, 4.6, -0.6, 8.0, 4.8, 5.0, "plastic", c);
            guard(m, hub, r + 1.8, [-70.0, 84.0], 5.6, c);
            for q in [-1.0f32, 1.0] {
                m.t(q * 2.6, hub.y + 1.0, hub.z, 0.8, 7.6, 11.0, "plastic", c);
            }
        });
        let ok = d.harm.lamps & 1 == 0;
        m.t(0.0, 4.4, -3.4, 5.6, 5.2, 1.6, "brushed", W);
        m.light(if ok { Lamp::Head } else { Lamp::None }, 0.0, 4.9, -4.4, 4.4, 4.2, 0.8, "ceramic", if ok { hue(0xFFF8E4) } else { DARK });
        m.mark(INSIDE | Q_GLOW, |m| m.r(0.0, 9.6, 0.4, 4.6, 0.3, 2.8, [14.0, 0.0, 0.0], "plastic", hue(0x1E3A34)));
        if d.h(5) < 0.4 {
            m.pane([v(5.4, 21.0, 2.0), v(5.4, 9.6, -1.6), v(-5.4, 9.6, -1.6), v(-5.4, 21.0, 2.0)], hue(0xB8CCD4), d.harm.front > 0.3);
        }
    });
    for (i, z) in [(0u8, zf), (2, zr)] {
        k.part(Joint::Wheel(i), [0.0, r, z], 0.0, |m| {
            m.disc(r, [-wide * 0.5, wide * 0.5], 14, "tyre", "plastic", RUBBER);
            for q in [-1.0f32, 1.0] {
                let x = |a: f32, b: f32| if q < 0.0 { [-wide * 0.5 - b, -wide * 0.5 - a] } else { [wide * 0.5 + a, wide * 0.5 + b] };
                m.disc(r * 0.78, x(-0.4, 0.15), 14, "ceramic", "ceramic", hue(0xF2EEE4));
                m.disc(r * 0.56, x(-0.4, 0.3), 10, "brushed", "brushed", W);
                for i in 0..3 {
                    let a = (i as f32 * 120.0f32).to_radians();
                    m.r(q * (wide * 0.5 + 0.3), a.cos() * r * 0.36, a.sin() * r * 0.36, 0.3, 1.3, 1.3, [i as f32 * 120.0, 0.0, 0.0], "plastic", DARK);
                }
            }
        });
    }
}

// ------------------------------------------------------------- wood and horses

fn handcart(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    let zr = s.axle[1];
    let (y, a, b) = (12.0, -13.0, 29.0);
    k.old(d, Joint::Body, [0.0; 3], |m| {
        let (wood, deck, iron, _) = m.stock();
        m.b(0.0, y, (a + b) * 0.5, 27.0, 1.8, b - a, deck);
        for z in [a + 4.0, b - 4.0] {
            m.b(0.0, y - 1.8, z, 27.0, 1.8, 2.4, wood);
        }
        for q in [-1.0f32, 1.0] {
            // one long pole each side: shaft in front, frame behind
            m.bar(v(q * 12.4, y, b), v(q * 12.4, y, a), 2.2, wood, W);
            m.bar(v(q * 12.4, y, a), v(q * 11.0, 26.0, -36.0), 2.0, wood, W);
            for (i, h) in [3.0f32, 7.4].into_iter().enumerate() {
                m.t(q * 13.6, y + h, (a + b) * 0.5, 1.0, 2.8, b - a - 2.0 * i as f32, deck, W);
            }
            for z in [a + 2.0, 8.0, b - 2.0] {
                m.b(q * 12.6, y, z, 1.6, 11.0, 1.8, wood);
            }
            // legs to stand on while nobody holds it up
            m.bar(v(q * 11.6, y, a - 1.0), v(q * 11.6, 0.4, a - 3.6), 1.6, wood, W);
            m.b(q * 9.0, 7.6, zr, 10.0, 2.4, 2.4, iron);
        }
        m.b(0.0, 25.0, -36.0, 24.0, 2.0, 2.0, wood);
        for z in [a, b] {
            m.b(0.0, y + 1.8, z, 27.0, 8.0, 1.2, deck);
        }
        goods(m, d, y + 1.8, [-12.4, 12.4], [a + 1.4, b - 1.4]);
        if d.tier >= 2 {
            hung(m, d, v(13.0, 23.0, -20.0), 0.8);
        }
    });
    for i in [2u8, 3] {
        let [x, z] = s.wheel(i as usize);
        k.old(d, Joint::Wheel(i), [x, s.axle[4], z], |m| { let (wood, _, iron, _) = m.stock(); cartwheel(m, s.axle[4], s.axle[5], 4, wood, iron) });
    }
}

/// A lantern on a hook: the only lamp a cart has.
fn hung(m: &mut M, d: &Dress, at: Vec3, s: f32) {
    let ok = d.harm.lamps & 1 == 0;
    m.b(at.x, at.y + 1.0 * s, at.z, 0.8, 4.0 * s, 0.8, "steel_dark");
    m.b(at.x, at.y - 1.0 * s, at.z, 5.0 * s, 1.4 * s, 5.0 * s, "brass");
    m.b(at.x, at.y - 9.0 * s, at.z, 5.0 * s, 1.4 * s, 5.0 * s, "brass");
    m.light(if ok { Lamp::Head } else { Lamp::None }, at.x, at.y - 7.6 * s, at.z, 3.8 * s, 6.6 * s, 3.8 * s, "ceramic", if ok { hue(0xFFD890) } else { DARK });
    for q in [-1.0, 1.0] {
        for p in [-1.0, 1.0] {
            m.b(at.x + q * 2.0 * s, at.y - 7.6 * s, at.z + p * 2.0 * s, 0.6, 6.6 * s, 0.6, "brass");
        }
    }
}

/// From the driver's hands along the backs of the beasts.
fn reins(k: &mut Shop, hands: Vec3, backs: &[f32], far: f32) {
    k.part(Joint::Reins, [0.0; 3], 0.0, |m| {
        for x in backs {
            for q in [-1.0f32, 1.0] {
                let mid = v(x + q * 6.0, 50.0, hands.z - (hands.z - far) * 0.62);
                m.bar(hands + v(q * 2.6, 0.0, 0.0), mid, 0.6, "leather", hue(0x8A6A50));
                m.bar(mid, v(x + q * 4.0, 52.0, far), 0.6, "leather", hue(0x8A6A50));
            }
        }
    });
}

fn wain(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    reins(k, v(-9.0, 46.5, -45.0), &[0.0], -118.0);
    let zr = s.axle[1];
    let (y, a, b, half) = (22.0, -42.0, 50.0, 18.5);
    // the ones who can afford it keep the rain off
    let tilt = d.tier >= 2 && d.h(2) < 0.75;
    k.old(d, Joint::Body, [0.0; 3], |m| {
        let (wood, deck, iron, cloth) = m.stock();
        m.b(0.0, y, (a + b) * 0.5, half * 2.0, 2.0, b - a, deck);
        for q in [-1.0f32, 1.0] {
            m.b(q * 11.0, y - 3.0, 4.0, 3.0, 3.0, 92.0, wood);
            m.b(q * 14.0, 16.6, zr, 13.0, 3.0, 3.0, iron);
            m.b(q * 11.0, 17.0, zr, 4.0, 5.0, 7.0, wood);
            // boards with daylight between them
            for (i, h) in [2.0f32, 7.4, 12.8].into_iter().enumerate() {
                if !(d.tier == 0 && i == 2 && q > 0.0) {
                    m.t(q * (half + 0.4), y + h, (a + b) * 0.5 + 6.0, 1.4, 4.0, b - a - 14.0, deck, W);
                }
            }
            for i in 0..5 {
                m.b(q * (half - 0.4), y, -26.0 + i as f32 * 18.6, 2.0, 18.0, 2.4, wood);
            }
            // the shafts
            m.bar(v(q * 11.0, y - 1.6, -40.0), v(q * 10.0, 27.0, -64.0), 2.8, wood, W);
            m.bar(v(q * 10.0, 27.0, -63.0), v(q * 9.6, 30.0, -112.0), 2.4, wood, W);
            m.b(q * 9.6, 28.0, -100.0, 3.2, 3.6, 2.4, iron);
        }
        m.b(0.0, 21.6, -45.0, 24.0, 2.4, 3.0, wood);
        // ---- the box: a bench, a board for the feet, a brake
        m.b(0.0, 33.0, -31.0, 38.0, 2.0, 12.0, deck);
        for q in [-1.0, 1.0] {
            m.b(q * 17.0, 24.0, -31.0, 2.4, 9.0, 10.0, wood);
        }
        m.t(0.0, 34.8, -31.0, 30.0, 1.2, 10.0, "cloth_twill", cloth);
        m.r(0.0, 43.0, -24.6, 38.0, 7.0, 1.4, [8.0, 0.0, 0.0], deck, W);
        m.r(0.0, 27.0, -44.6, 36.0, 12.0, 1.4, [-24.0, 0.0, 0.0], deck, W);
        m.bar(v(19.6, 20.0, -30.0), v(21.0, 42.0, -34.0), 1.4, iron, W);
        m.t(21.0, 40.0, -34.0, 2.0, 4.0, 2.0, wood, W);
        hung(m, d, v(-20.6, 42.0, -40.0), 0.9);
        if tilt {
            // hoops, and canvas over them
            let c = if d.culture == 9 { ("hide", W) } else { ("cloth", hue(0xFFF6E0).mix(cloth, 0.08)) };
            let (z0, z1) = (-18.0, 50.0);
            let arc = [(-19.4f32, 40.0f32), (-18.0, 56.0), (-11.0, 66.0), (0.0, 69.0), (11.0, 66.0), (18.0, 56.0), (19.4, 40.0)];
            for w in arc.windows(2) {
                let (p, q) = (w[0], w[1]);
                m.sheet([v(p.0, p.1, z0), v(p.0, p.1, z1), v(q.0, q.1, z1), v(q.0, q.1, z0)], c.0, c.1, 0);
                m.sheet([v(q.0, q.1, z0), v(q.0, q.1, z1), v(p.0, p.1, z1), v(p.0, p.1, z0)], c.0, c.1.scale(0.72), 0);
                for i in 0..5 {
                    let z = z0 + 0.6 + (z1 - z0 - 1.2) * i as f32 / 4.0;
                    m.bar(v(p.0 * 1.02, p.1 + 0.4, z), v(q.0 * 1.02, q.1 + 0.4, z), 1.1, if d.culture == 9 { "bio_bone" } else { wood }, W);
                }
            }
        }
        goods(m, d, y + 2.0, [-half + 1.0, half - 1.0], [-22.0, b - 2.0]);
    });
    k.old(d, Joint::Boot, [0.0, y + 1.0, b - 0.6], |m| {
        let (wood, deck, iron, _) = m.stock();
        m.b(0.0, 0.6, 0.0, half * 2.0 - 1.0, 15.0, 1.6, deck);
        for q in [-1.0, 1.0] {
            m.b(q * 12.0, 0.0, 1.2, 2.4, 15.6, 1.2, wood);
            m.b(q * 17.0, 9.0, 1.0, 1.4, 2.6, 2.4, iron);
        }
    });
    for i in [2u8, 3] {
        let [x, z] = s.wheel(i as usize);
        k.old(d, Joint::Wheel(i), [x, s.axle[4], z], |m| { let (wood, _, iron, _) = m.stock(); cartwheel(m, s.axle[4], s.axle[5], 6, wood, iron) });
    }
}

fn coach(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    let [zf, zr, _, rf, rr, wide] = s.axle;
    let t = d.tier.min(4) as usize;
    let c = hue(d.pick(1, &[0x3A1420, 0x14243E, 0x1A2E26, 0x1C1C22])).mix(hue(0x8A7060), [0.4, 0.2, 0.04, 0.0, 0.0][t]);
    let (y, a, b, half, top) = (19.0, -25.0, 34.0, 20.0, 72.0);
    let gilt = if t >= 3 { "gold" } else { "brass" };
    let gone = |i: u8| d.harm.glass >> i & 1 == 1;
    k.old(d, Joint::Body, [0.0; 3], |m| {
        let (wood, _, iron, cloth) = m.stock();
        // ---- undercarriage and springs
        m.b(0.0, 15.0, 4.0, 4.0, 3.4, 96.0, wood);
        m.b(0.0, rr - 1.4, zr, 40.0, 2.8, 2.8, iron);
        for q in [-1.0f32, 1.0] {
            for z in [zf + 4.0, zr] {
                for i in 0..3 {
                    m.b(q * 15.0, 16.0 + i as f32 * 1.0, z, 3.0, 0.9, 20.0 - i as f32 * 5.0, iron);
                }
            }
        }
        m.mark(PAINT, |m| {
            // ---- the body: waisted below, a rail under the windows
            m.t(0.0, y, (a + b) * 0.5, half * 2.0 - 6.0, 4.0, b - a - 4.0, "plastic", c);
            m.t(0.0, top, (a + b) * 0.5, half * 2.0 + 2.0, 2.4, b - a + 3.0, "plastic", c);
            for z in [a, b] {
                m.t(0.0, y + 3.0, z, half * 2.0 - 2.0, 24.0, 2.0, "plastic", c);
                m.t(0.0, 62.0, z, half * 2.0 - 2.0, 10.0, 2.0, "plastic", c);
                for q in [-1.0f32, 1.0] {
                    m.t(q * (half - 4.0), 46.0, z, 6.0, 16.0, 2.0, "plastic", c);
                }
            }
            for q in [-1.0f32, 1.0] {
                for (z0, z1) in [(a, -5.0), (13.0, b)] {
                    let (m0, w) = ((z0 + z1) * 0.5, z1 - z0);
                    m.t(q * (half - 1.0), y + 3.0, m0, 2.0, 24.0, w, "plastic", c);
                    m.t(q * (half - 1.0), 64.0, m0, 2.0, 8.0, w, "plastic", c);
                    for z in [z0 + 1.6, z1 - 1.6] {
                        m.t(q * (half - 1.0), 46.0, z, 2.0, 18.0, 3.2, "plastic", c);
                    }
                }
            }
        });
        for q in [-1.0f32, 1.0] {
            for (y, h) in [(45.4, 0.9), (22.6, 0.8), (70.6, 0.8)] {
                m.b(q * (half + 0.2), y, (a + b) * 0.5, 0.8, h, b - a + 1.0, gilt);
            }
            for (z0, z1, i) in [(a + 3.2, -8.2, 0u8), (16.2, b - 3.2, 1)] {
                if !gone(if q < 0.0 { 2 } else { 3 }) {
                    let (p, e) = if q < 0.0 { (z0, z1) } else { (z1, z0) };
                    let x = q * (half - 1.0);
                    m.pane([v(x, 64.0, p), v(x, 46.0, p), v(x, 46.0, e), v(x, 64.0, e)], hue(0xD0D8D0), d.harm.left.max(d.harm.right) > 0.3);
                }
                let _ = i;
            }
            // lamps either side of the box
            hung(m, d, v(q * 23.0, 60.0, a - 2.0), 1.0);
            m.t(q * (half + 0.3), 31.0, 4.0 - q * 0.0 + 18.0, 0.4, 7.0, 6.0, gilt, W);
        }
        for (z, x) in [(a + 0.2, 13.0), (b - 0.2, 13.0)] {
            m.pane([v(-x, 62.0, z), v(-x, 46.0, z), v(x, 46.0, z), v(x, 62.0, z)], hue(0xD0D8D0), false);
        }
        // ---- within: buttoned benches, facing
        m.mark(INSIDE, |m| {
            m.t(0.0, 22.4, (a + b) * 0.5, half * 2.0 - 5.0, 0.8, b - a - 3.0, "carpet_red", W);
            for (z, f) in [(24.0f32, 1.0f32), (-16.0, -1.0)] {
                m.t(0.0, 23.0, z, half * 2.0 - 5.0, 7.0, 13.0, wood, W);
                m.t(0.0, 30.0, z, half * 2.0 - 5.0, 3.8, 14.0, "leather", hue(0xE8787C));
                m.t(0.0, 34.0, z + f * 6.6, half * 2.0 - 5.0, 20.0, 3.0, "leather", hue(0xE8787C));
            }
            for q in [-1.0f32, 1.0] {
                m.t(q * (half - 2.4), 47.0, -12.0, 0.6, 17.0, 4.0, "cloth_rib", cloth);
                m.t(q * (half - 2.4), 47.0, 20.0, 0.6, 17.0, 4.0, "cloth_rib", cloth);
            }
        });
        // ---- the box in front, trunks behind and on top
        m.mark(PAINT, |m| {
            m.t(0.0, 30.0, -36.0, 34.0, 16.0, 12.0, "plastic", c);
            m.r(0.0, 34.0, -55.0, 32.0, 12.0, 1.6, [-32.0, 0.0, 0.0], "plastic", c);
        });
        m.b(0.0, 38.4, -48.0, 32.0, 1.6, 14.0, wood);
        m.t(0.0, 49.0, -41.0, 36.0, 3.0, 12.0, "leather", hue(0xC8A088));
        m.b(0.0, 46.0, -39.0, 34.0, 3.0, 12.0, wood);
        m.r(0.0, 57.0, -33.6, 36.0, 12.0, 2.0, [10.0, 0.0, 0.0], "leather", hue(0xC8A088));
        for q in [-1.0f32, 1.0] {
            m.bar(v(q * 18.0, 52.0, -46.0), v(q * 18.0, 56.0, -34.0), 1.2, gilt, W);
            m.bar(v(q * 14.0, 30.0, -34.0), v(q * 14.0, 17.0, zf), 2.4, iron, W);
            m.b(q * 21.6, 13.0, 4.0, 6.0, 1.2, 12.0, iron);
            m.bar(v(q * 20.0, 14.0, 4.0), v(q * 17.0, 21.0, 4.0), 1.2, iron, W);
        }
        m.b(0.0, 22.0, b + 13.0, 36.0, 1.6, 22.0, wood);
        for i in 0..=((d.load * 3.0) as i32) {
            let q = [0.0f32, -9.0, 9.0, 2.0][i as usize];
            m.t(q, 23.6 + (i / 3) as f32 * 11.0, b + 12.0, 16.0, 11.0, 15.0, "leather", hue([0xE0B890, 0xA89080, 0xF0D0A0, 0x8A7A7A][i as usize]));
            m.b(q, 26.0 + (i / 3) as f32 * 11.0, b + 19.8, 3.0, 3.0, 0.6, gilt);
        }
        for q in [-1.0f32, 1.0] {
            m.b(q * 17.0, 74.4, (a + b) * 0.5, 1.0, 3.6, b - a - 6.0, gilt);
            m.b(0.0, 77.0, (a + b) * 0.5 + q * 26.0, 34.0, 1.0, 1.0, gilt);
        }
        m.light(Lamp::Tail, 0.0, 40.0, b + 1.6, 3.0, 4.0, 1.4, "ceramic", hue(0xC82A1E));
    });
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.old(d, Joint::Door(i as u8), [q * (half - 1.0), 0.0, -4.6], |m| {
            let long = 17.2;
            m.mark(PAINT, |m| {
                m.t(0.0, y + 3.0, long * 0.5, 2.2, 24.0, long, "plastic", c);
                m.t(0.0, 64.0, long * 0.5, 2.2, 7.6, long, "plastic", c);
                for z in [1.2, long - 1.2] {
                    m.t(0.0, 46.0, z, 2.2, 18.0, 2.4, "plastic", c);
                }
            });
            if !gone(2 + i as u8) {
                let (p, e) = if q < 0.0 { (2.4, long - 2.4) } else { (long - 2.4, 2.4) };
                m.pane([v(0.0, 64.0, p), v(0.0, 46.0, p), v(0.0, 46.0, e), v(0.0, 64.0, e)], hue(0xD0D8D0), d.harm.left.max(d.harm.right) > 0.3);
            }
            m.b(q * 1.4, 42.0, long - 3.0, 1.2, 1.4, 3.0, gilt);
            // whose it is
            m.t(q * 1.3, 29.0, long * 0.5, 0.4, 9.0, 8.0, gilt, W);
            m.t(q * 1.6, 31.0, long * 0.5, 0.4, 5.4, 4.6, "plastic", hue(0x7A1F33));
            m.t(q * 1.8, 33.0, long * 0.5, 0.4, 1.2, 4.6, gilt, W);
            m.mark(INSIDE, |m| m.t(-q * 1.3, 24.0, long * 0.5, 0.4, 22.0, long - 1.0, "leather", hue(0xE8787C)));
        });
    }
    reins(k, v(-9.0, 63.0, -55.0), &[-13.7, 13.7], -132.0);
    k.old(d, Joint::Shafts, [0.0, rf, zf], |m| {
        let (wood, _, iron, _) = m.stock();
        m.b(0.0, -1.4, 0.0, 40.0, 2.8, 2.8, iron);
        m.b(0.0, 1.0, 0.0, 34.0, 3.0, 5.0, wood);
        m.disc(8.0, [-0.7, 0.7], 12, iron, iron, W);
        let n = m.q.len();
        m.place(n - 22, v(0.0, 4.4, 0.0), Quat::from_rotation_z(1.5708));
        m.bar(v(0.0, 1.0, -2.0), v(0.0, 16.0, -88.0), 2.8, wood, W);
        m.b(0.0, 1.4, -14.0, 40.0, 2.0, 2.4, wood);
        m.b(0.0, 16.0, -86.0, 26.0, 1.6, 1.8, iron);
    });
    for i in 0..4u8 {
        let [x, z] = s.wheel(i as usize);
        let r = if i < 2 { rf } else { rr };
        k.old(d, Joint::Wheel(i), [x, r, z], |m| {
            let (_, _, iron, _) = m.stock();
            m.mark(PAINT, |m| cartwheel(m, r, wide - 1.0, if i < 2 { 5 } else { 6 }, "plastic", iron));
            m.q.iter_mut().filter(|q| q.layer == super::tex::id("plastic")).for_each(|q| q.tint = { let k = hue(if t >= 3 { 0xC8A03A } else { 0x8A2A2E }); [k.0, k.1, k.2] });
        });
    }
}

// ------------------------------------------------------------- coal

/// A round thing lying along the road.
fn barrel(m: &mut M, at: Vec3, r: f32, long: f32, n: usize, side: &str, end: &str, c: Rgb) {
    let from = m.q.len();
    m.disc(r, [-long * 0.5, long * 0.5], n, side, end, c);
    m.place(from, at, Quat::from_rotation_y(-1.5708));
}

fn steam(k: &mut Shop, d: &Dress) {
    let s = d.make.spec();
    let [_, zr, _, rf, rr, wide] = s.axle;
    let t = d.tier.min(4) as usize;
    let c = hue(d.pick(1, &[0x1E3A2A, 0x5A1E1A, 0x22283A, 0x3A2E1E])).mix(hue(0x7A5A44), [0.5, 0.3, 0.1, 0.0, 0.0][t]);
    let trim = if t >= 2 { "brass" } else { "copper" };
    let gone = |i: u8| d.harm.glass >> i & 1 == 1;
    k.old(d, Joint::Body, [0.0; 3], |m| {
        let (wood, deck, _, _) = m.stock();
        // ---- the frame, the bed
        for q in [-1.0f32, 1.0] {
            m.t(q * 13.0, 17.0, 6.0, 3.4, 5.0, 160.0, "steel_dark", W);
            m.t(q * 30.0, 27.0, 50.0, 3.0, 4.0, 74.0, "steel_dark", W);
            for i in 0..5 {
                m.b(q * 31.0, 27.0, 18.0 + i as f32 * 16.0, 2.6, 22.0, 3.0, wood);
            }
            for h in [31.0, 38.0, 44.6] {
                m.t(q * 30.4, h, 51.0, 1.4, 5.0, 72.0, deck, W);
            }
        }
        m.b(0.0, rr - 2.0, zr, 46.0, 4.0, 4.0, "steel_dark");
        m.b(0.0, 27.0, 51.0, 60.0, 3.0, 74.0, deck);
        m.b(0.0, 30.0, 15.0, 60.0, 20.0, 1.8, deck);
        goods(m, d, 30.0, [-28.0, 28.0], [18.0, 84.0]);
        // ---- the boiler, banded, with the furnace at its back
        barrel(m, v(0.0, 40.0, -55.0), 14.0, 52.0, 12, "steel_dark", "steel_dark", c.mix(W, 0.25));
        for z in [-80.0, -64.0, -48.0, -34.0] {
            barrel(m, v(0.0, 40.0, z), 14.6, 2.0, 12, trim, trim, W);
        }
        barrel(m, v(0.0, 40.0, -82.6), 12.6, 3.4, 12, "steel_dark", "steel_dark", DARK);
        barrel(m, v(0.0, 40.0, -84.8), 3.0, 1.6, 8, trim, trim, W);
        m.b(7.0, 39.0, -84.8, 11.0, 2.0, 1.4, "steel_dark");
        m.b(-9.0, 42.0, -84.6, 2.0, 5.0, 1.4, trim);
        m.t(0.0, 24.0, -26.0, 30.0, 34.0, 13.0, "steel_dark", c.mix(W, 0.2));
        for q in [-1.0f32, 1.0] {
            for i in 0..5 {
                for z in [-31.0, -21.0] {
                    m.b(q * 15.2, 27.0 + i as f32 * 6.6, z, 0.8, 1.2, 1.2, "brushed");
                }
            }
            // water tanks, painted, under the boiler
            m.mark(PAINT, |m| m.t(q * 24.0, 17.0, -34.0, 15.0, 17.0, 22.0, "plastic", c));
            m.b(q * 24.0, 34.0, -34.0, 4.0, 1.6, 4.0, trim);
        }
        // ---- chimney, dome, whistle, and pipes to and fro (`CHIMNEY` is the top of it)
        m.drum(0.0, 51.0, -74.0, 5.0, 34.0, "steel_dark", "steel_dark", DARK.mix(W, 0.2));
        m.drum(0.0, 84.0, -74.0, 7.0, 6.0, "steel_dark", trim, W);
        m.b(0.0, 89.6, -74.0, 7.0, 1.0, 7.0, "plastic");
        m.drum(0.0, 52.0, -54.0, 5.4, 8.0, trim, trim, W);
        m.b(5.0, 53.0, -40.0, 1.4, 9.0, 1.4, trim);
        m.b(5.0, 61.0, -40.0, 2.4, 2.6, 2.4, trim);
        m.bar(v(12.0, 47.0, -52.0), v(20.0, 34.0, -38.0), 1.8, "copper", W);
        m.bar(v(-12.0, 47.0, -58.0), v(-20.0, 34.0, -42.0), 1.8, "copper", W);
        // the cylinder over the firebox
        barrel(m, v(-9.0, 56.0, -40.0), 5.0, 18.0, 8, "steel", trim, W);
        m.b(9.0, 53.0, -33.0, 8.0, 8.0, 12.0, "steel");
        // ---- the cab: a tin roof on posts
        m.mark(PAINT, |m| {
            for q in [-1.0f32, 1.0] {
                m.t(q * 30.0, 24.0, 1.0, 2.0, 24.0, 24.0, "plastic", c);
                m.t(q * 23.0, 24.0, -17.0, 16.0, 26.0, 2.0, "plastic", c);
            }
            m.t(0.0, 24.0, 13.4, 62.0, 28.0, 2.0, "plastic", c);
        });
        for q in [-1.0f32, 1.0] {
            for z in [-17.0, 13.0] {
                m.b(q * 29.6, 48.0, z, 2.0, 38.0, 2.0, "steel_dark");
            }
            m.b(q * 30.0, 47.6, 1.0, 2.4, 1.2, 25.0, trim);
            m.b(q * 34.0, 16.0, -9.0, 6.0, 1.4, 11.0, "grate");
        }
        m.r(0.0, 87.6, -3.0, 66.0, 1.8, 44.0, [-2.0, 0.0, 0.0], if t == 0 { "corrugated_rust" } else { "corrugated" }, W);
        if !gone(0) {
            for q in [-1.0f32, 1.0] {
                let (p, e) = if q > 0.0 { (28.0, 7.0) } else { (-7.0, -28.0) };
                m.pane([v(p, 76.0, -17.0), v(p, 52.0, -17.0), v(e, 52.0, -17.0), v(e, 76.0, -17.0)], hue(0xC8CCB8), d.harm.front > 0.25);
                m.b((p + e) * 0.5, 76.0, -17.0, 23.0, 1.6, 1.6, "steel_dark");
            }
        }
        // ---- within
        m.mark(INSIDE, |m| {
            m.b(0.0, 24.0, -1.0, 58.0, 2.0, 27.0, "grate");
            m.t(0.0, 23.6, -1.0, 58.0, 0.6, 27.0, "steel_dark", W);
            for q in [-1.0f32, 1.0] {
                m.b(q * 13.0, 26.0, 1.0, 14.0, 9.0, 12.0, wood);
                m.t(q * 13.0, 35.0, 1.0, 16.0, 3.0, 14.0, "leather", hue(0xC8A088));
                m.r(q * 13.0, 47.0, 9.4, 16.0, 18.0, 2.6, [8.0, 0.0, 0.0], "leather", hue(0xC8A088));
            }
            // the fire
            m.b(0.0, 26.0, -18.6, 14.0, 12.0, 1.6, "steel_dark");
            m.mark(Q_GLOW, |m| m.t(0.0, 28.0, -17.8, 9.0, 7.0, 0.6, "ember", W));
            for i in 0..4 {
                m.b(-3.6 + i as f32 * 2.4, 28.0, -17.3, 0.8, 7.0, 0.6, "steel_dark");
            }
            m.b(0.0, 26.0, 9.0, 9.0, 9.0, 7.0, "steel_dark");
            m.b(0.0, 34.4, 9.0, 8.0, 1.6, 6.0, "ore_coal");
            // gauges, all of them brass
            for (x, y, r) in [(-7.0, 48.0, 3.0), (0.0, 50.0, 3.6), (7.0, 48.0, 3.0)] {
                m.t(x, y - r, -18.6, r * 2.0, r * 2.0, 1.6, trim, W);
                m.mark(Q_GLOW, |m| m.t(x, y - r * 0.8, -17.7, r * 1.6, r * 1.6, 0.3, "plastic", hue(0xE8DCB8)));
            }
            for (x, h) in [(4.0, 18.0), (7.0, 15.0), (-24.0, 20.0)] {
                m.bar(v(x, 26.0, -8.0), v(x, 26.0 + h, -5.0), 1.1, "brushed", W);
                m.t(x, 26.0 + h, -5.0, 2.0, 2.4, 2.0, trim, W);
            }
        });
        // ---- lamps and a name in front
        for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
            let ok = d.harm.lamps >> i & 1 == 0;
            m.b(q * 21.0, 22.0, -82.0, 2.0, 14.0, 2.0, "steel_dark");
            m.b(q * 21.0, 35.0, -84.0, 9.0, 10.0, 7.0, trim);
            m.light(if ok { Lamp::Head } else { Lamp::None }, q * 21.0, 36.4, -87.8, 7.0, 7.0, 0.8, "ceramic", if ok { hue(0xFFE4A8) } else { DARK });
            m.light(Lamp::Tail, q * 26.0, 21.0, 88.4, 4.0, 4.0, 1.4, "ceramic", hue(0xC82A1E));
        }
        m.t(0.0, 17.0, -85.0, 58.0, 5.0, 3.0, "steel_dark", W);
        m.t(0.0, 22.6, -86.0, 34.0, 6.0, 1.0, trim, W);
        m.write(&marque(d.make, d.culture, d.seed).to_uppercase(), v(0.0, 25.6, -86.7), 0.74, 0, DARK, 0);
        for i in 0..10 {
            m.b(-27.0 + i as f32 * 6.0, 18.7, -86.7, 1.6, 1.6, 0.6, trim);
        }
    });
    k.old(d, Joint::Boot, [0.0, 29.0, 87.4], |m| {
        let (wood, deck, iron, _) = m.stock();
        m.b(0.0, 0.6, 0.0, 58.0, 20.0, 1.8, deck);
        for q in [-1.0, 0.0, 1.0] {
            m.b(q * 24.0, 0.0, 1.4, 3.0, 20.6, 1.4, wood);
        }
        for q in [-1.0, 1.0] {
            m.b(q * 28.0, 13.0, 1.4, 2.0, 3.0, 2.0, iron);
        }
    });
    if let Some((at, tilt, r)) = helm_at(d.make, d.culture) {
        k.part(Joint::Steer, at.into(), tilt, |m| helm(m, r, d));
    }
    k.part(Joint::Speed, [0.0, 50.0, -17.4], 0.0, |m| m.t(0.0, -0.4, 0.0, 0.5, 3.0, 0.2, "plastic", hue(0xB82A1E)));
    k.part(Joint::Fuel, [-7.0, 48.0, -17.4], 0.0, |m| m.t(0.0, -0.4, 0.0, 0.5, 2.4, 0.2, "plastic", DARK));
    k.part(Joint::Fly, [18.6, 53.0, -40.0], 0.0, |m| {
        m.hoop([9.6, 12.0], 4.0, 16, "steel_dark", hue(0xC8483A));
        for i in 0..3 {
            m.r(0.0, 0.0, 0.0, 1.6, 20.0, 2.4, [i as f32 * 60.0, 0.0, 0.0], "steel_dark", hue(0xC8483A));
        }
        m.disc(2.4, [-6.0, 3.0], 8, "brushed", "brushed", W);
        m.b(3.2, 5.0, 0.0, 1.6, 2.2, 2.2, "brass");
    });
    k.part(Joint::Rod, [22.2, 59.0, -40.0], 0.0, |m| m.t(0.0, -0.9, 13.0, 1.4, 1.8, 27.0, "brushed", W));
    for i in 0..4u8 {
        let [x, z] = s.wheel(i as usize);
        let r = if i < 2 { rf } else { rr };
        k.part(Joint::Wheel(i), [x, r, z], 0.0, |m| {
            let red = hue(0xB03A2C).mix(hue(0x7A5A44), [0.5, 0.3, 0.1, 0.0, 0.0][t]);
            m.hoop([r - 1.6, r], wide, 18, "tyre", RUBBER);
            m.hoop([r - 3.4, r - 1.6], wide * 0.86, 18, "steel_dark", red.mix(W, 0.2));
            for i in 0..5 {
                m.r(0.0, 0.0, 0.0, 2.6, r * 2.0 - 6.0, 2.2, [i as f32 * 36.0, 0.0, 0.0], "plastic", red);
            }
            m.disc(r * 0.26, [-wide * 0.5 - 0.8, wide * 0.5 + 0.8], 10, "plastic", "plastic", red);
            m.disc(r * 0.14, [-wide * 0.5 - 1.8, wide * 0.5 + 1.8], 8, trim, trim, W);
        });
    }
}

// ------------------------------------------------------------- water

/// Where an oar is held in the side, and how much of it is within and without.
/// Where the smoke of a steam wagon comes out.
pub const CHIMNEY: [f32; 3] = [0.0, 91.0, -74.0];
pub const LOCK: [f32; 3] = [19.4, 19.0, -5.0];
pub const LOOM: [f32; 2] = [17.0, 50.0];

fn boat(k: &mut Shop, d: &Dress) {
    let c = hue(d.pick(1, &[0x4E7A80, 0xB04A3A, 0xE8E4DA, 0x3A5A3E, 0xC8963A]));
    let bio = d.culture == 9;
    // half the width, station by station, from bow to stern
    let ribs = [(-54.0f32, 2.0f32), (-46.0, 9.0), (-34.0, 15.0), (-18.0, 18.6), (2.0, 19.4), (24.0, 18.6), (42.0, 15.6), (53.0, 12.6)];
    k.old(d, Joint::Body, [0.0; 3], |m| {
        let (wood, deck, iron, _) = m.stock();
        let (wood, deck) = if bio { ("bio_rib", "bio_plate") } else { (wood, deck) };
        for w in ribs.windows(2) {
            let ((z0, h0), (z1, h1)) = (w[0], w[1]);
            let (mid, long) = ((z0 + z1) * 0.5, z1 - z0);
            // boards one over the other, each a little further out than the one below
            for (i, (out, y0, y1)) in [(0.74f32, 1.0f32, 7.0f32), (0.89, 6.0, 12.6), (1.0, 11.6, 18.4)].into_iter().enumerate() {
                let lift = ((z0.min(z1) + 34.0).min(0.0) * -0.16 + (mid - 40.0).max(0.0) * 0.1).max(0.0);
                for q in [-1.0f32, 1.0] {
                    let (a, b) = (v(q * h0 * out, 0.0, z0), v(q * h1 * out, 0.0, z1));
                    let yaw = (b.x - a.x).atan2(long).to_degrees();
                    let paint = if i == 2 && !bio && d.tier >= 1 { c } else { W };
                    m.r((a.x + b.x) * 0.5, (y0 + y1) * 0.5 + lift, mid, 1.4, y1 - y0, (b - a).length() + 0.9, [0.0, yaw, 0.0], deck, paint);
                    if i == 2 {
                        m.r((a.x + b.x) * 0.5, y1 + lift + 0.3, mid, 2.6, 1.4, (b - a).length() + 1.0, [0.0, yaw, 0.0], wood, W);
                    }
                }
            }
            let half = h0.min(h1) * 0.76;
            m.b(0.0, 0.4, mid, half * 2.0 + 1.0, 1.4, long + 0.2, wood);
            // dry boards, above whatever has come in
            m.b(0.0, 5.8, mid, h0.min(h1) * 1.6, 1.2, long - 0.5, deck);
            m.b(0.0, 1.0, z0, h0 * 1.7, 13.0, 1.2, if bio { "bio_bone" } else { wood });
        }
        m.b(0.0, 0.0, 0.0, 1.8, 1.4, 104.0, wood);
        m.r(0.0, 13.0, -55.0, 3.0, 24.0, 3.0, [-14.0, 0.0, 0.0], wood, W);
        m.b(0.0, 1.4, 53.2, 25.0, 19.6, 1.8, deck);
        // somewhere to sit
        for (z, half) in [(4.0f32, 18.6f32), (30.0, 16.8), (-26.0, 15.6)] {
            m.b(0.0, 13.2, z, half * 2.0, 1.8, 9.0, wood);
        }
        for q in [-1.0f32, 1.0] {
            for e in [-1.4, 1.4] {
                m.b(q * LOCK[0], 18.6, LOCK[2] + e, 1.0, 3.6, 1.0, iron);
            }
        }
        m.b(0.0, 7.0, -40.0, 7.0, 2.4, 7.0, "cloth_rib");
        if d.tier >= 1 {
            // a light at the bow, for the fish and for the fog
            m.b(0.0, 20.0, -50.0, 1.4, 16.0, 1.4, wood);
            m.b(0.0, 35.0, -53.0, 1.2, 1.2, 7.0, wood);
            hung(m, d, v(0.0, 33.6, -56.0), 0.9);
        }
        goods(m, d, 7.0, [-9.0, 9.0], [38.0, 51.0]);
        if bio {
            for i in 0..3 {
                m.b(0.0, 23.0 + i as f32 * 5.0, -56.0 - i as f32 * 1.4, 7.0, 6.0, 6.0, "skull");
            }
        }
    });
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.old(d, Joint::Oar(i as u8), [q * LOCK[0], LOCK[1] + 1.0, LOCK[2]], |m| {
            let (wood, _, _, _) = m.stock();
            let wood = if bio { "bio_bone" } else { wood };
            m.t(q * (LOOM[1] - LOOM[0]) * 0.5, -0.8, 0.0, LOOM[0] + LOOM[1], 1.6, 1.6, wood, W);
            m.t(q * (LOOM[1] - 6.0), -2.6, 0.0, 13.0, 5.2, 0.8, wood, if bio { W } else { c });
            m.t(-q * (LOOM[0] - 3.0), -1.1, 0.0, 6.0, 2.2, 2.2, "leather", W);
        });
    }
}
