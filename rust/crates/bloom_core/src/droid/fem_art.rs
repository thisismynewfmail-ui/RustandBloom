//! What each fembot has that no other has: what is painted on her, and what has been fitted to her for the work she does. The
//! order is that of the catalogue (`fem::MODELS`); the first ten are here, and the rest in `fem_work`.
//!
//! A `coat` says what the shell is at one point of the picture; `bits` puts on whatever stands off it; a `sheet` is a picture
//! of her own that is laid on some of those. Where somebody has something on, whatever would come through it is left off.

use super::fem::*;
use super::fem_brush::*;
use super::fem_wig as wigs;
use super::kit::{self, *};
use super::shell::{written, Coat, Ink, Stuff};
use super::Seat;
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::Part;
use crate::body::skeleton::B;
use crate::color::Rgb;
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---------------------------------------------------------------- 1: hostess of a casino

/// Gold laid into every line of it, and rays that go out from the lamp.
pub static VESPER_CUTS: Cuts = Cuts {
    ribs: &[
        &[(0.0, 0.5), (0.0, 1.7)], &[(0.0, 5.7), (0.0, 9.7)], &[(0.35, 2.0), (1.0, 0.9)], &[(0.52, 2.8), (2.4, 1.5)], &[(0.56, 3.6), (3.0, 4.4), (3.6, 4.6)], &[(0.50, 4.6), (2.0, 7.2), (3.0, 9.7)], &[(0.26, 5.4), (0.9, 9.7)],
        &[(6.0, 0.8), (6.0, 9.7)], &[(6.0, 2.6), (4.6, 1.2)], &[(6.0, 4.4), (4.4, 4.2), (3.6, 4.6)], &[(6.0, 6.4), (4.6, 9.7)],
    ],
    hips: &[&[(0.0, 12.4), (0.0, 14.8)], &[(0.4, 12.4), (0.72, 18.6)], &[(0.9, 12.4), (1.7, 18.0)], &[(1.7, 12.4), (3.0, 17.8)], &[(6.0, 12.4), (6.0, 19.4)], &[(5.3, 12.4), (4.6, 18.2)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-6.0, 5.9), (6.0, 5.9)], &[(-6.0, 6.4), (6.0, 6.4)]],
    leg: &[&[(0.0, 5.0), (0.0, 5.4)], &[(0.0, 10.7), (0.0, 11.3)], &[(-6.0, 17.2), (6.0, 17.2)], &[(-6.0, 17.7), (6.0, 17.7)], &[(3.0, 13.5), (3.0, 17.0)]],
    wide: 0.17, dab: Dab::Trim,
};
pub fn vesper_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let lacquer = of(q.t.second);
    let i = match a.part {
        // fluted, from the lamp outward
        Part::Torso if a.y < 9.8 && a.face != 2 => { let t = (a.x).atan2(a.y - 3.6) / PI * 14.0; if (t.floor() as i32).rem_euclid(2) == 0 { i.lit(0.45) } else { i.lit(-0.55) } }
        Part::Torso => { let t = a.x.abs() * 0.75 - (a.y - 12.0) * 0.18; if (t.floor() as i32).rem_euclid(2) == 0 { i.lit(0.35) } else { i.lit(-0.35) } }
        // gloves to over the elbow, and spats
        Part::Arm(_) if a.y > 6.2 => lacquer.lit(if a.y > 9.5 { 0.3 } else { 0.0 }),
        Part::Leg(_) if a.y > 17.4 => lacquer,
        _ => i,
    };
    sheen(a, i, 1.0)
}
/// Smoked glass, with a lamp behind it; and a card.
pub fn vesper_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    match seat {
        Seat::Torso if x < 28 && y < 40 => {
            let (dx, dy) = ((x as f32 - 13.5) / 14.0, (y as f32 - 21.0) / 20.0);
            let d = dx.hypot(dy);
            let slat = y % 5 == 0;
            let c = q.t.glow;
            let v = if d < 0.24 { Some(c.mix(Rgb::hex(0xFFE8B0), 0.55)) } else if d < 0.46 { Some(c) } else if d < 0.68 { Some(c.scale(0.62)) } else { None };
            Some(match v {
                Some(v) if !slat => Ink::new(v, Stuff::Lamp),
                _ => Ink::new(Rgb::hex(if (x - y).rem_euclid(26) < 3 { 0x5A4A48 } else { 0x2C2022 }).mix(c, (0.9 - d).max(0.0) * 0.4), Stuff::Glass),
            })
        }
        Seat::ArmL | Seat::ArmR if q.l.seat == Seat::ArmL && x < 15 && y < 20 => {
            let red = Rgb::hex(0xB82A34);
            let edge = x == 0 || y == 0 || x == 14 || y == 19;
            let pip = ((x - 7).abs() + (y - 10).abs() < 5) || ((x - 2).abs() + (y - 3).abs() < 2) || ((x - 12).abs() + (y - 16).abs() < 2);
            Some(if edge { hx(0xB8AE9C) } else if pip { of(red) } else { hx(0xF0EADC) })
        }
        // and four more, eleven points by sixteen
        Seat::ArmL | Seat::ArmR if x < 44 && y < 16 => {
            let (n, x) = (x / 11, x % 11);
            let edge = x == 0 || y == 0 || x == 10 || y == 15;
            let on = |x0: i32, y0: i32| (0..5).contains(&(x - x0)) && (0..5).contains(&(y - y0)) && SUITS[n as usize][(y - y0) as usize][(x - x0) as usize] == b'1';
            Some(if edge { hx(0xB8AE9C) } else if on(3, 5) || (x == 2 && y == 2) || (x == 8 && y == 13) { hx(if n % 2 == 1 { 0xB82A34 } else { 0x2A2430 }) } else { hx(0xF0EADC) })
        }
        _ => None,
    }
}
const SUITS: [[&[u8; 5]; 5]; 4] = [[b"..1..", b".111.", b"11111", b"1.1.1", b"..1.."], [b".1.1.", b"11111", b"11111", b".111.", b"..1.."], [b".111.", b".111.", b"11111", b"11111", b"..1.."], [b"..1..", b".111.", b"11111", b".111.", b"..1.."]];
pub fn vesper(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso => {
            if !k.clad.chest && kept(k, 1) {
                // a pane at the breastbone, six-sided, in a gold frame
                let p = [(-0.55f32, 1.75f32), (0.55, 1.75), (1.35, 2.7), (1.35, 4.5), (0.45, 5.9), (-0.45, 5.9), (-1.35, 4.5), (-1.35, 2.7)];
                let at = |k: &Kit, i: usize, z: f32| front(k, -p[i].0, p[i].1, z);
                let r = |x0: f32, y0: f32, x1: f32, y1: f32| [x0, y0, x1 - x0, y1 - y0];
                for (q, rect) in [([0, 1, 2, 7], r(3.0, 0.0, 11.0, 4.6)), ([7, 2, 3, 6], r(0.0, 4.6, 14.0, 13.3)), ([6, 3, 4, 5], r(2.0, 13.3, 12.0, 20.0))] {
                    let v = q.map(|i| at(k, i, 0.14));
                    picture(k, v, rect, Vec3::NEG_Z, CHEST);
                }
                let v: Vec<Vec3> = (0..8).map(|i| at(k, i, 0.12)).collect();
                rail(k, &v, 0.15 * u, Dab::Trim, CHEST, true);
            }
            let r = k.s.neck_r;
            for (y, w) in [(0.52f32, 1.10f32), (0.88, 1.05)] {
                let c = throat(k, y);
                k.collar(c, Vec3::Y, r * w, 0.17 * u, Dab::Trim, W::one(B::Neck));
            }
        }
        Seat::Head => {
            let hk = k.hk();
            let from = k.b.v.len();
            lay(k, &[wigs::VESPER_GOLD], false, |_| [255; 3]);
            recolour(k, from, Dab::Trim);
            if kept(k, 2) {
                // one earring, on the side where there is an ear to see
                let (a, b) = (k.head(7.0, 5.0, 0.6), k.head(7.2, 3.2, 0.6));
                k.rod(a, b, 0.11 * hk, Dab::Trim, HEAD);
                let c = k.head(7.2, 2.0, 0.6);
                k.hull(c, Quat::IDENTITY, &[[1.2 * hk, 0.10 * hk, 0.10 * hk, 0.0, 0.0], [0.1 * hk, 0.24 * hk, 0.62 * hk, 0.0, 0.0], [-1.9 * hk, 0.08 * hk, 0.10 * hk, 0.0, 0.0]], 0.3, Dab::Trim, &|_| HEAD);
            }
        }
        Seat::ArmL | Seat::ArmR => {
            let [_, _, fo, ..] = B::arm(k.side());
            if k.l.seat == Seat::ArmL && k.clad.sleeve < 16 && kept(k, 3) {
                // there is always one more up her sleeve
                let (a, b) = (beside(k, 16.0, 0.0, 0.10), beside(k, 19.4, 0.0, 0.34));
                k.plate(beside(k, 16.3, 0.0, 0.02), Vec3::new(0.16, 0.30, 1.9) * u, Quat::IDENTITY, Dab::Black, W::one(fo));
                card(k, (a + b) * 0.5, reads(k.side()), a - b, (1.5 * u, (a - b).length()), [0.0, 0.0, 7.5, 10.0], W::one(fo));
            }
            if k.l.seat == Seat::ArmR && k.clad.sleeve == 0 && !k.clad.chest && kept(k, 4) {
                // the hand on her shoulder is a losing one: that is what it is for
                let [cl, ..] = B::arm(k.side());
                let (l, side, w) = (k.arm(), k.side(), W::one(cl));
                let c = l.shoulder + Vec3::new(side * 0.55, 0.95, 0.30) * u;
                k.block(c + Vec3::Y * 0.12 * u, Vec3::new(1.5, 0.62, 1.1) * u, rz(-side * 16.0), 0.14 * u, Dab::Trim, w);
                for i in 0..4 {
                    let t = (4.0 + 21.0 * i as f32).to_radians();
                    let (up, z) = (Vec3::new(side * t.sin(), t.cos(), 0.16).normalize(), 0.20 - 0.13 * i as f32);
                    let right = up.cross(Vec3::Z).normalize();
                    let m = c + up * 1.72 * u + Vec3::Z * z * u;
                    card(k, m, -right, up, (1.72 * u, 2.5 * u), [5.5 * i as f32, 0.0, 5.5, 8.0], w);
                    // (they all have the same back)
                    let uv = k.dab(Dab::Second);
                    let (x, y, b) = (right * 0.86 * u, up * 1.25 * u, Vec3::Z * 0.05 * u);
                    k.flat([m + x + y + b, m - x + y + b, m - x - y + b, m + x - y + b], [uv + Vec2::new(0.5, 0.5), uv + Vec2::new(5.5, 0.5), uv + Vec2::new(5.5, 6.0), uv + Vec2::new(0.5, 6.0)], Vec3::Z, w, WHITE);
                }
            }
        }
        _ => {
            // four of them down the side of either leg, in the order they are worth
            if (k.clad.legs as f32) < 5.0 && !k.clad.skirt {
                let [th, ..] = B::leg(k.side());
                for (i, m) in SUITS.iter().enumerate() {
                    let c = beside(k, 6.2 + 1.2 * i as f32, 0.0, 0.03);
                    k.cutout(c, reads(k.side()), Vec3::Y, 0.18 * u, (5, 5), &|x, y| (m[y as usize][x as usize] == b'1').then_some(Dab::Trim), W::one(th));
                }
            }
        }
    }
}

// ---------------------------------------------------------------- 2: airline cabin crew

pub static HALCYON_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 5.4), (0.0, 9.7)], &[(3.0, 4.2), (3.0, 9.7)], &[(5.2, 2.6), (6.8, 2.6), (6.8, 7.0), (5.2, 7.0), (5.2, 2.6)], &[(6.0, 7.0), (6.0, 9.7)]],
    hips: &[&[(0.5, 12.4), (0.5, 13.4)], &[(0.5, 16.2), (0.5, 19.2)], &[(6.0, 12.4), (6.0, 13.4)], &[(6.0, 16.2), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.0), (6.0, 3.0)], &[(-0.8, 11.0), (0.8, 11.0), (0.8, 15.0), (-0.8, 15.0), (-0.8, 11.0)]],
    leg: &[&[(0.0, 4.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.10, dab: Dab::Trim,
};
/// The edge of her jacket, from the neck down.
const LAPEL: &[(f32, f32)] = &[(1.0, 0.7), (0.66, 2.6), (0.0, 5.4)];
pub fn halcyon_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (white, sky, navy) = (hx(0xEAF0F2), of(q.t.second), of(q.t.trim));
    let (x, y) = (a.x.abs(), a.y);
    let i = match a.part {
        Part::Torso if y < 9.9 => if a.face == 0 && y < under(LAPEL, x) { white.lit(0.4) } else { sky },
        // round her hips goes what goes round the aeroplane: a stripe, and a row of windows in it
        Part::Torso => match y {
            y if y < 13.4 => i,
            y if y < 13.9 || (15.8..16.3).contains(&y) => navy,
            y if y < 15.8 => if (14.4..15.4).contains(&y) && (a.x + 40.25).rem_euclid(2.0) < 1.0 { Ink::new(Rgb::hex(0x22304A), Stuff::Glass).lit(if y < 14.9 { 1.5 } else { 0.0 }) } else { sky },
            _ => i,
        },
        Part::Arm(_) => if (16.3..16.8).contains(&y) || (17.3..17.8).contains(&y) || (18.3..18.8).contains(&y) { hx(0xD8B050).lit(0.6) } else if y > 15.8 { navy } else { sky },
        Part::Leg(_) => if a.fore().abs() < 0.8 && y < 11.6 { sky } else if (1.0..1.5).contains(&a.fore().abs()) && y < 11.6 { navy } else { i },
        Part::Neck => white.lit(-0.3),
        _ => i,
    };
    let i = match a.part {
        Part::Torso if a.face == 2 && says("HB-172", a.b + 5.75, y - 3.5) => navy,
        Part::Arm(_) if says("NO", a.o + 1.75, y - 11.6) => navy,
        _ => i,
    };
    sheen(a, i, 0.6)
}
const WINGS: [&[u8; 15]; 6] = [b"11...........11", b"1111.......1111", b".11111.2.11111.", b"...11122211 1..", b".....12221.....", b".......2......."];
/// The skirt of a jacket, off the lower edge of her ribs, pleated, and stiff enough to stand out over whatever is under it.
fn peplum(k: &mut Kit, deep: f32, flare: f32, [face, lining, hem]: [Dab; 3]) {
    const N: usize = 24;
    let u = k.k;
    let at = |k: &Kit, i: usize, j: usize| {
        let (p, n) = skin(k, i as f32 * 12.0 / N as f32, 9.5);
        let n = Vec3::new(n.x, 0.0, n.z).normalize_or(Vec3::Z);
        let g = j as f32 / 3.0;
        // (it is longer behind)
        let long = deep * (1.0 + 0.16 * (n.z * 0.5 + 0.5));
        p + n * (0.10 + flare * long * g.powf(0.8) + if i % 2 == 0 { 0.0 } else { 0.20 * g }) * u - Vec3::Y * long * g * u
    };
    for i in 0..N {
        for j in 0..3 {
            let v = [at(k, i, j), at(k, i + 1, j), at(k, i + 1, j + 1), at(k, i, j + 1)];
            let o = { let m = (v[0] + v[2]) * 0.5; Vec3::new(m.x, 0.0, m.z) };
            let g = if i % 2 == 0 { 255 } else { 226 };
            for (d, s) in [(face, 1.0f32), (lining, -1.0)] {
                let (uv, w) = (k.dab(d), k.w_torso(v[0]));
                let (x, y) = ((i % 4) as f32 * 1.6, j as f32 * 1.9);
                let b = -o.normalize_or(Vec3::Z) * if s < 0.0 { 0.09 * u } else { 0.0 };
                k.flat(v.map(|p| p + b), [uv + Vec2::new(x, y), uv + Vec2::new(x + 1.5, y), uv + Vec2::new(x + 1.5, y + 1.8), uv + Vec2::new(x, y + 1.8)], o * s, w, [g, g, g, 255]);
            }
        }
        let (a, b) = (at(k, i, 3), at(k, i + 1, 3));
        let w = k.w_torso(a);
        k.cone2(a, b, 0.13 * u, 0.13 * u, 4, hem, hem, w, w);
    }
}
pub fn halcyon(k: &mut Kit) {
    let u = k.k;
    if k.seat == Seat::Torso && !k.clad.chest && !k.clad.hips && !k.clad.skirt && kept(k, 4) {
        peplum(k, 2.7, 0.40, [Dab::Second, Dab::SecondDark, Dab::Trim]);
    }
    match k.seat {
        Seat::Head if !k.clad.hat && kept(k, 1) => {
            // a cap no larger than it need be, on one side
            let hk = k.hk();
            let (c, q) = (k.head(1.7, 14.2 - sunk(k), -0.8), rz(-10.0) * rx(5.0));
            k.hull(c, q, &[[1.60 * hk, 3.3 * hk, 3.2 * hk, 0.0, 0.0], [1.35 * hk, 3.6 * hk, 3.5 * hk, 0.0, 0.0], [-0.50 * hk, 3.75 * hk, 3.65 * hk, 0.0, 0.0]], 0.56, Dab::Second, &|_| HEAD);
            k.hull(c, q, &[[-0.48 * hk, 3.90 * hk, 3.80 * hk, 0.0, 0.0], [-1.30 * hk, 3.94 * hk, 3.84 * hk, 0.0, 0.0]], 0.56, Dab::Trim, &|_| HEAD);
            let o = c + q * Vec3::new(0.0, 0.5, -3.72) * hk;
            k.cutout(o, q * Vec3::NEG_X, q * Vec3::Y, 0.30 * hk, (15, 6), &|x, y| match WINGS[y as usize][x as usize] { b'1' => Some(Dab::Own), b'2' => Some(Dab::Glow), _ => None }, HEAD);
        }
        _ => {}
    }
    match k.seat {
        Seat::Head if kept(k, 2) => {
            // she can be heard at the back
            let p = [k.head(-6.9, 6.2, 0.2), k.head(-7.3, 4.8, -2.8), k.head(-6.4, 3.4, -5.8), k.head(-4.4, 3.0, -7.4)];
            let hk = k.hk();
            k.hose(&p, 0.12 * hk, Dab::Black, &|_| HEAD);
            k.ball(p[3], Vec3::new(0.46, 0.36, 0.36) * hk, Dab::Rubber, HEAD);
        }
        Seat::Torso if !k.clad.chest => {
            piping(k, LAPEL, 0.30, Dab::Trim, 0.02);
            for (r, x) in [(6.4f32, 0.95f32), (8.2, 0.85)] {
                for s in [1.0f32, -1.0] {
                    let c = front(k, s * x, r, 0.02);
                    k.hub(c, Vec3::NEG_Z, 0.27 * u, 0.22 * u, 8, Dab::Own, Dab::Own, CHEST);
                }
            }
            // a scarf that was enamelled on with the rest, knotted at the side
            let r = k.s.neck_r;
            let c = throat(k, 0.0);
            k.hull(c, Quat::IDENTITY, &[[0.72 * u, r * 0.98, r * 0.98, 0.0, 0.0], [0.42 * u, r * 1.24, r * 1.24, 0.0, 0.0], [0.02 * u, r * 1.44, r * 1.40, 0.0, 0.0], [-0.42 * u, r * 1.30, r * 1.22, 0.0, 0.0]], 0.54, Dab::Second, &|_| CHEST);
            k.hull(c, Quat::IDENTITY, &[[0.30 * u, r * 1.36, r * 1.34, 0.0, 0.0], [0.12 * u, r * 1.47, r * 1.43, 0.0, 0.0]], 0.54, Dab::ShellLight, &|_| CHEST);
            let n = front(k, -1.25, 0.80, 0.34);
            k.block(n, Vec3::new(0.95, 0.86, 0.70) * u, rz(20.0), 0.20 * u, Dab::Trim, CHEST);
            for (d, p) in [(Dab::Trim, [(-1.15f32, 1.1f32, 0.16f32), (-0.85, 2.2, 0.50), (-0.72, 3.0, 0.56)]), (Dab::ShellLight, [(-1.4, 1.1, 0.22), (-1.9, 2.4, 0.56), (-2.2, 3.9, 0.66)])] {
                let v: Vec<(Vec3, f32)> = p.iter().map(|(x, r, w)| (front(k, *x, *r, 0.20), *w * u)).collect();
                flap(k, &v, Vec3::new(0.0, 0.2, -1.0), 0.14 * u, [d, Dab::Second], &|_| CHEST);
            }
            if kept(k, 3) {
                let c = front(k, 2.55, 3.1, 0.06);
                let up = (front(k, 2.5, 2.6, 0.0) - front(k, 2.5, 3.6, 0.0)).normalize_or(Vec3::Y);
                k.cutout(c, Vec3::NEG_X, up, 0.135 * u, (15, 6), &|x, y| match WINGS[y as usize][x as usize] { b'1' | b'2' => Some(Dab::Own), _ => None }, CHEST);
            }
        }
        Seat::ArmL | Seat::ArmR if k.clad.sleeve == 0 && !k.clad.chest => {
            // three bars on the shoulder: there was nobody over her but the captain
            let [_, up, ..] = B::arm(k.side());
            let l = k.arm();
            let c = l.shoulder + Vec3::new(0.0, 1.16, 0.0) * u;
            k.block(c, Vec3::new(1.9, 0.20, 1.35) * u, rz(-k.side() * 10.0), 0.07 * u, Dab::Trim, W::one(up));
            for i in 0..3 {
                k.plate(c + rz(-k.side() * 10.0) * Vec3::new((i as f32 - 1.0) * 0.46, 0.13, 0.0) * u, Vec3::new(0.20, 0.08, 1.15) * u, rz(-k.side() * 10.0), Dab::Own, W::one(up));
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 3: typing pool

pub static ROSALIND_CUTS: Cuts = Cuts {
    ribs: &[&[(3.0, 4.6), (3.0, 9.7)], &[(2.4, 1.5), (1.2, 3.6), (0.9, 9.7)], &[(5.0, 1.2), (5.0, 9.7)]],
    hips: &[&[(1.0, 12.4), (1.3, 18.4)], &[(4.6, 12.4), (4.6, 18.2)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.1), (6.0, 3.1)], &[(-0.9, 11.2), (0.9, 11.2), (0.9, 16.2), (-0.9, 16.2), (-0.9, 11.2)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.11, dab: Dab::Black,
};
pub fn rosalind_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (wine, cream) = (of(q.t.second), hx(0xE6DCC4));
    let (x, y) = (a.x.abs(), a.y);
    // (crackle: it was meant not to show fingermarks)
    let i = if hash01(q.seed, &[(a.x * 2.0) as i64, (y * 2.0) as i64, 5]) < 0.16 { i.lit(-0.6) } else { i };
    let i = match a.part {
        // a blouse, with a band down the front for the keys
        Part::Torso if y < 9.9 => if a.face == 0 && x < 1.25 { if x > 0.95 { cream } else { wine } } else { i },
        // and a skirt to the knee, as the regulations had it
        Part::Torso => wine,
        Part::Leg(_) => if y < 9.4 { wine } else { i },
        // what held her sleeves up
        Part::Arm(_) => if (5.6..6.6).contains(&y) { hx(0x2A262C).lit(if (a.x * 2.0) as i32 % 2 == 0 { 0.8 } else { 0.0 }) } else if y > 17.0 { wine } else if y > 16.5 { cream } else { i },
        _ => i,
    };
    // ink
    let hand = match a.part { Part::Arm(_) => ((y - 13.5) / 7.0).max(0.0), Part::Torso if a.face == 0 => ((y - 12.0) / 26.0).max(0.0) * (x > 3.0) as u8 as f32, _ => 0.0 };
    if hand > 0.0 && blots(q, a, 2.6, 2.2, 0x1A) < hand * 0.52 { return hx(0x2A2734); }
    sheen(a, i, 0.5)
}
/// The top of what she is taking down.
pub fn rosalind_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Torso || x >= 54 || y >= 42 {
        return None;
    }
    let h = |a: i32, b: i32| hash01(q.seed ^ 0x7E, &[a as i64, b as i64]);
    let (px, line) = (x - 6, (y - 12).div_euclid(3));
    let ink = if (4..9).contains(&y) { written("DEAR SIR", x - 6, y - 4) } else {
        // words, too small to read: she would like to know what they are
        y >= 12 && (y - 12) % 3 == 0 && (0..(42.0 - 16.0 * h(line, 9) * (line % 4 == 3) as u8 as f32) as i32).contains(&px) && h(line, px / 5 + 50) > 0.10 && px % 5 != 4 && h(line * 60 + px, 3) > 0.12
    };
    Some(Ink::new(Rgb::hex(if ink { 0x3A3640 } else { 0xEFE9DA }), Stuff::Cloth).lit(if x < 2 || x > 51 { -0.8 } else { 0.0 }))
}
pub fn rosalind(k: &mut Kit) {
    let u = k.k;
    if k.seat == Seat::Torso && !k.clad.hips && !k.clad.skirt && kept(k, 4) {
        // open behind, or she could not have got up from the desk
        skirt(k, (-5.86, 5.86), 12.5, 9.6, -0.085, 0.10, [Dab::Second, Dab::SecondDark], Some(Dab::ShellLight));
    }
    if k.seat != Seat::Torso || k.clad.chest {
        return;
    }
    // a round collar, cast in two halves
    let c = throat(k, 0.10);
    let r = k.s.neck_r;
    for s in [1.0f32, -1.0] {
        ruff(k, c, (s * 0.16, s * 2.96), 6, [r * 1.06, r * 1.06, 0.34 * u], &|t: f32| { let e = (t * 6.0).min(1.0); [(r * 1.06 + 1.24 * u * (0.55 + 0.45 * e)), (r * 1.06 + 1.30 * u * (0.55 + 0.45 * e)), -0.52 * u] }, 0.14 * u, [Dab::Second, Dab::SecondDark], CHEST);
    }
    // her buttons are off a machine: round, black, in a bright ring, and each has a letter
    for (i, r) in [2.5f32, 4.3, 6.1, 7.9, 9.3].into_iter().enumerate() {
        let c = front(k, 0.0, r, 0.02);
        let o = Vec3::new(0.0, if r < 4.0 { 0.35 } else { -0.18 }, -1.0);
        k.hub(c, o, 0.46 * u, 0.30 * u, 10, Dab::Joint, Dab::Joint, CHEST);
        k.hub(c + o.normalize() * 0.10 * u, o, 0.36 * u, 0.24 * u, 10, Dab::Black, Dab::Black, CHEST);
        let up = (Vec3::Y - o.normalize() * o.normalize().y).normalize();
        k.stencil(["P", "O", "O", "L", "4"][i], c + o.normalize() * 0.23 * u, Vec3::NEG_X, up, 0.40 * u, Dab::ShellLight, CHEST);
    }
    if !kept(k, 1) {
        return;
    }
    // the carriage, and the sheet that is in it
    let y = k.s.torso(2.0).y;
    let z = k.s.torso(2.0).hb + 0.98 * u;
    let at = |x: f32, dy: f32, dz: f32| Vec3::new(x * u, y + dy * u, z + dz * u);
    k.hub(at(0.0, 0.0, 0.0), Vec3::X, 0.80 * u, 8.6 * u, 12, Dab::Rubber, Dab::Black, CHEST);
    for s in [1.0f32, -1.0] {
        k.hub(at(s * 4.52, 0.0, 0.0), Vec3::X, 0.52 * u, 0.5 * u, 8, Dab::Joint, Dab::Joint, CHEST);
        k.hub(at(s * 5.06, 0.0, 0.0), Vec3::X, 1.02 * u, 0.62 * u, 12, Dab::Black, Dab::Black, CHEST);
        k.hub(at(s * 5.40, 0.0, 0.0), Vec3::X, 0.62 * u, 0.12 * u, 10, Dab::JointDark, Dab::JointDark, CHEST);
        // what it runs on
        k.block(at(s * 3.5, -0.35, -0.72), Vec3::new(0.7, 1.7, 0.9) * u, Quat::IDENTITY, 0.16 * u, Dab::Second, CHEST);
    }
    k.plate(at(0.0, 0.86, 0.56), Vec3::new(8.2, 0.18, 0.30) * u, rx(-30.0), Dab::Joint, CHEST);
    // the lever she throws at the end of a line
    let l = [at(-4.6, 0.3, 0.2), at(-5.6, 1.3, 0.5), at(-6.2, 2.6, 0.6)];
    rail(k, &l, 0.13 * u, Dab::Joint, CHEST, false);
    k.block(l[2], Vec3::new(0.34, 0.9, 0.5) * u, rz(20.0), 0.10 * u, Dab::Joint, CHEST);
    // it leans back, out of the way of her hair
    let p = [(0.42f32, 0.72f32), (1.7, 1.35), (3.6, 2.45), (5.6, 3.15), (7.2, 3.30)];
    let long: f32 = p.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
    let mut gone = 0.0;
    for w in p.windows(2) {
        let step = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        let (v0, v1) = (21.0 - gone / long * 21.0, 21.0 - (gone + step) / long * 21.0);
        gone += step;
        let q = |s: f32, i: usize, o: f32| at(s * 2.9, w[i].0, w[i].1 + o);
        // (read from behind)
        picture(k, [q(-1.0, 1, 0.03), q(1.0, 1, 0.03), q(1.0, 0, 0.03), q(-1.0, 0, 0.03)], [0.0, v1, 27.0, v0 - v1], Vec3::Z, CHEST);
        let uv = k.dab(Dab::ShellLight);
        k.flat([q(1.0, 1, -0.03), q(-1.0, 1, -0.03), q(-1.0, 0, -0.03), q(1.0, 0, -0.03)], [uv, uv + Vec2::new(6.0, 0.0), uv + Vec2::new(6.0, 4.0), uv + Vec2::new(0.0, 4.0)], Vec3::NEG_Z, CHEST, WHITE);
    }
}

// ---------------------------------------------------------------- 4: courier

pub static KESTREL_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 1.8)], &[(3.0, 4.6), (3.0, 9.7)], &[(5.2, 1.4), (6.8, 1.4), (6.8, 4.4), (5.2, 4.4), (5.2, 1.4)], &[(0.0, 8.2), (0.0, 9.7)]],
    hips: &[&[(0.8, 12.4), (2.0, 15.4), (3.0, 17.8)], &[(4.8, 12.4), (4.8, 18.2)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-6.0, 7.4), (-3.0, 7.4), (0.0, 8.4), (3.0, 7.4), (6.0, 7.4)]],
    leg: &[&[(1.0, 4.6), (1.0, 11.3)], &[(-1.0, 4.6), (-1.0, 11.3)]],
    wide: 0.12, dab: Dab::Black,
};
/// Orange down to here, like the breast of a bird, and black under it.
const BREAST: &[(f32, f32)] = &[(0.0, 7.4), (1.0, 5.0), (2.0, 4.6), (3.0, 3.8), (4.0, 4.6), (5.0, 5.0), (6.0, 7.4)];
pub fn kestrel_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (dark, pale) = (of(q.t.second), of(q.t.trim));
    let (x, y) = (a.x.abs(), a.y);
    // what a lamp finds: woven, so that it does so from any side
    let strip = |d: f32| pale.lit(if ((a.x + d) * 2.0 + y * 2.0).rem_euclid(3.0) < 1.0 { -1.1 } else { 0.4 });
    let i = match a.part {
        Part::Torso if y < 9.9 => if y > under(BREAST, x) { dark } else { i },
        Part::Torso => if (13.4..14.4).contains(&y) { strip(1.0) } else { dark },
        Part::Arm(_) => if (11.6..13.0).contains(&y) { strip(0.5) } else if y > 9.5 { dark } else { i },
        Part::Leg(_) => if y < 12.0 { if a.fore().abs() < 1.5 { i } else if a.fore().abs() < 2.0 { pale } else { dark } } else if (19.6..20.8).contains(&y) { strip(0.5) } else { i },
        _ => i,
    };
    let i = if let Part::Torso = a.part { if a.face == 2 && says("07", a.b + 1.75, y - 1.7) { hx(0x2C2E34) } else { i } } else { i };
    // where she has come off at corners
    let hard = match a.part { Part::Arm(_) => (1.0 - (y - 10.0).abs() / 3.4).max((1.0 - (y - 1.6).abs() / 2.0) * 0.6), Part::Leg(_) => (1.0 - (y - 14.0).abs() / 3.0).max((y - 21.0) / 5.0), Part::Torso => (1.0 - (y - 16.4).abs() / 2.4) * 0.5 * (x > 5.0) as u8 as f32, _ => 0.0 };
    let n = tile_value(q.seed ^ 0x5C, (a.x + 40.0) / 2.6, y / 0.9, 64);
    if hard > 0.0 && n > 1.0 - 0.32 * hard { return Ink::new(q.t.primer, Stuff::Enamel).lit(0.6); }
    sheen(a, i, 0.7)
}
pub fn kestrel(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if !k.clad.hat && kept(k, 1) => {
            // pushed up out of the way, as she only needs it out of doors
            let hk = k.hk();
            let c = k.head(0.0, 0.0, 0.0);
            let (w, d) = (k.s.head_w / 13.0, k.s.head_d / 13.0);
            let n = 8;
            for (lo, hi, t, dabs) in [([7.5 * w, 8.3 * d, 12.2 * hk], [7.9 * w, 7.7 * d, 15.0 * hk], 0.20 * hk, [Dab::Own, Dab::Black]), ([7.5 * w, 8.35 * d, 11.7 * hk], [7.55 * w, 8.4 * d, 12.25 * hk], 0.46 * hk, [Dab::Black, Dab::Black]), ([7.9 * w, 7.7 * d, 14.9 * hk], [7.9 * w, 7.6 * d, 15.4 * hk], 0.46 * hk, [Dab::Black, Dab::Black])] {
                ruff(k, c, (-1.30, 1.30), n, lo, &|_| hi, t, dabs, HEAD);
            }
            // (it has had gravel in it)
            for (x, y, l) in [(1.4f32, 13.2f32, 1.6f32), (-3.2, 14.0, 1.0)] {
                k.plate(k.head(x, y, -8.2 + 0.10 * x * x), Vec3::new(l, 0.10, 0.06) * hk, rz(24.0) * ry(x * 7.0), Dab::ShellLight, HEAD);
            }
            for side in [1.0f32, -1.0] {
                let p = k.head(side * 7.6, 13.4, -1.6);
                k.hub(p, Vec3::X, 1.35 * hk, 0.62 * hk, 10, Dab::Black, Dab::Shell, HEAD);
                let q = [p, k.head(side * 7.9, 12.0, 3.2), k.head(side * 5.4, 10.8, 8.0), k.head(0.0, 10.4, 9.2)];
                k.hose(&q, 0.34 * hk, Dab::Black, &|_| HEAD);
            }
        }
        Seat::Torso if !k.clad.chest => {
            piping(k, BREAST, 1.00, Dab::Black, 0.01);
            piping(k, BREAST, 0.68, Dab::Trim, 0.05);
            // a strap from the shoulder to the hip, and what it holds
            for p in [&[(-1.5f32, 0.9f32), (0.0, 4.2), (2.0, 8.2), (2.6, 9.6)][..], &[(-4.5, 0.9), (-6.0, 4.4), (-8.0, 8.4), (-8.8, 9.6)][..]] {
                groove(k, Part::Torso, p, 0.92 * u, Dab::Black, &|q, r| { let q = cut(q, r); crate::body::shape::Sec { hw: q.hw + 0.10 * u, hf: q.hf + 0.10 * u, hb: q.hb + 0.10 * u, ..q } });
            }
            let c = front(k, 0.35, 3.7, 0.22);
            k.boss(c, Vec3::new(0.0, 0.2, -1.0), 0.95 * u, 1.20 * u, 0.24 * u, 0.08 * u, Dab::JointDark, CHEST);
            if kept(k, 2) {
                let c = rear(k, 0.0, 14.0, 0.62);
                k.block(c, Vec3::new(5.4, 2.7, 1.5) * u, rx(9.0), 0.36 * u, Dab::Second, PELVIS);
                k.block(c + Vec3::new(0.0, 0.70, 0.18) * u, Vec3::new(5.6, 1.4, 1.5) * u, rx(9.0), 0.30 * u, Dab::Shell, PELVIS);
                k.plate(c + Vec3::new(0.0, 0.05, 0.98) * u, Vec3::new(0.8, 0.6, 0.2) * u, rx(9.0), Dab::Joint, PELVIS);
            }
        }
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmL && !k.clad.chest && k.clad.sleeve == 0 && kept(k, 3) => {
            // so that she can see what is gaining on her
            let [cl, ..] = B::arm(k.side());
            let (l, side, w) = (k.arm(), k.side(), W::one(cl));
            let a = l.shoulder + Vec3::new(side * 0.15, 1.10, -0.55) * u;
            let p = [a, a + Vec3::new(side * 0.35, 0.95, -0.30) * u, a + Vec3::new(side * 1.15, 1.85, -0.55) * u];
            k.hub(a, Vec3::Y, 0.46 * u, 0.44 * u, 8, Dab::Black, Dab::Black, w);
            rail(k, &p, 0.13 * u, Dab::Joint, w, false);
            let o = Vec3::new(-side * 0.42, 0.22, 0.88).normalize();
            let c = p[2] + Vec3::new(side * 0.10, 0.55, 0.0) * u;
            k.hub(c, o, 0.94 * u, 0.30 * u, 12, Dab::Black, Dab::Shell, w);
            k.hub(c + o * 0.13 * u, o, 0.78 * u, 0.12 * u, 12, Dab::Joint, Dab::Glass, w);
            k.cone(c - o * 0.12 * u, c - o * 0.44 * u, 0.86 * u, 0.40 * u, 10, Dab::Shell, Dab::Shell, w);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 5: display model

pub static MIRAGE_CUTS: Cuts = Cuts {
    ribs: &[&[(1.0, 0.8), (2.4, 4.0), (2.0, 7.0), (1.2, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(1.2, 12.4), (2.4, 15.6), (3.0, 17.9)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.0), (6.0, 3.0)]],
    leg: &[&[(0.0, 4.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.09, dab: Dab::Joint,
};
/// From petrol to violet, 0..1 down the whole of her.
fn shot(q: &Coat, t: f32) -> Rgb {
    let mid = Rgb::hex(0x2C54A8);
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { q.t.shell.mix(mid, t * 2.0) } else { mid.mix(q.t.second, t * 2.0 - 1.0) }
}
pub fn mirage_coat(q: &Coat, a: &At, _: Ink) -> Ink {
    let y = a.y;
    // (laid on with a gun in bands so narrow that one has to be told)
    let (t, mirror) = match a.part {
        Part::Head | Part::Neck => (0.0, 9.0),
        Part::Torso => (0.06 + y / 20.0 * 0.40, if y < 10.0 { 4.6 } else { 16.2 }),
        Part::Arm(_) => (0.08 + y / 20.0 * 0.62, if y < 9.5 { 5.4 } else { 13.8 }),
        Part::Leg(_) => (0.46 + y / 26.0 * 0.58, if y < 12.0 { 5.6 } else { 17.2 }),
        _ => (0.5, 9.0),
    };
    let band = ((a.x * 0.9 + 40.0).floor() as i32 % 2) as f32 * 0.012;
    let i = of(shot(q, t + band));
    // and polished until there is a street in it: sky, a hard edge, and the pavement
    let edge = mirror + (a.x * 0.8).sin() * 0.35;
    let i = if (edge - 2.6..edge).contains(&y) { i.lit(1.6) } else if (edge..edge + 0.55).contains(&y) { i.lit(-1.8) } else if (edge + 0.55..edge + 2.0).contains(&y) { i.lit(-0.7) } else { i };
    sheen(a, i, 1.2)
}
pub fn mirage_tint(y: f32) -> [u8; 3] {
    let t = ((13.6 - y) / 30.0).clamp(0.0, 1.0);
    let (a, b, c) = (Rgb::hex(0x2CC2BC), Rgb::hex(0x4A72D8), Rgb::hex(0x9048D0));
    let v = if t < 0.42 { a.mix(b, t / 0.42) } else { b.mix(c, (t - 0.42) / 0.58) };
    [v.0, v.1, v.2]
}
pub fn mirage_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if !seat.arm() || q.l.seat != Seat::ArmL || x >= 34 || y >= 20 {
        return None;
    }
    let ink = written("NOT FOR", x - 3, y - 4) || written("SALE", x - 9, y - 12);
    let hole = (x - 31).pow(2) + (y - 3).pow(2) < 3;
    Some(Ink::new(Rgb::hex(if hole { 0x2A2830 } else if ink { 0xB02838 } else if x == 0 || y == 0 || x == 33 || y == 19 { 0xC8BCA0 } else { 0xEFE8D4 }), Stuff::Cloth))
}
pub fn mirage(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if !k.clad.hat && kept(k, 1) => {
            // the front of it is alive, like her face: it is the same picture, further up
            let hk = k.hk();
            const N: usize = 10;
            let at = |k: &Kit, i: usize, y: f32, o: f32| { let a = (i as f32 / N as f32 - 0.5) * 2.0 * 1.32; k.head(-a.sin() * (7.5 + o), y, -a.cos() * (7.9 + o) + 0.1) };
            let f = crate::body::face::FACE as f32;
            for i in 0..N {
                let (u0, u1) = (i as f32 / N as f32 * f, (i + 1) as f32 / N as f32 * f);
                let m = |p: Vec3, u: f32, v: f32| V { p, uv: Vec2::new(u.clamp(0.1, f - 0.1), v), w: HEAD, c: WHITE };
                let (a, b, c, d) = (at(k, i, 12.7, 0.2), at(k, i, 10.0, 0.0), at(k, i + 1, 10.0, 0.0), at(k, i + 1, 12.7, 0.2));
                k.f.quad(m(a, u0, 0.05), m(b, u0, 10.95), m(c, u1, 10.95), m(d, u1, 0.05));
                for (y, o) in [(12.9f32, 0.2f32), (9.85, 0.0)] {
                    let (p, q) = (at(k, i, y, o), at(k, i + 1, y, o));
                    k.plate((p + q) * 0.5, Vec3::new((p - q).length() * 1.06, 0.34 * hk, 0.62 * hk), facing(Vec3::Y, Vec3::new((p.x + q.x) * 0.5, 0.0, (p.z + q.z) * 0.5)), Dab::Joint, HEAD);
                }
            }
            for side in [1.0f32, -1.0] {
                let p = k.head(side * 7.45, 11.35, -1.7);
                k.block(p, Vec3::new(0.9, 3.5, 1.5) * hk, Quat::IDENTITY, 0.24 * hk, Dab::Joint, HEAD);
            }
        }
        Seat::Torso if !k.clad.chest => {
            // plate glass, cut and let in round her neck: whoever stops to look at what she has on sees themselves in it
            let uv = k.dab(Dab::Own);
            for i in -4i32..=4 {
                if !kept(k, 30 + i as i64) {
                    continue;
                }
                let (s, n) = (i as f32, i.abs() as f32);
                // (each has a ridge down it, and a point; the longest is in the middle)
                let at = |s: f32, r: f32, z: f32| { let (p, o) = round(k, s, r); (p + o * z * u, o) };
                let (r1, r2) = (2.30 - 0.10 * n, 4.9 - 0.50 * n);
                let row = |s: f32, r: f32, w: f32, z: f32| [at(s - w, r, 0.08), at(s, r, z), at(s + w, r, 0.08)];
                let v = [row(s * 0.86, 0.80, 0.30, 0.20), row(s * 1.24, r1, 0.52, 0.30), row(s * 1.40, (r1 + r2) * 0.5, 0.30, 0.26), row(s * 1.52, r2, 0.02, 0.12)];
                for (i, w) in v.windows(2).enumerate() {
                    for j in 0..2 {
                        let g = (255.0 * [0.92, 1.0, 0.96][i] * [1.0, 0.72][j]) as u8;
                        let uv = |x: f32, y: f32| uv + Vec2::new(0.5 + (j as f32 + x) * 2.6, 0.5 + (i as f32 + y) * 1.7);
                        k.flat([w[0][j].0, w[0][j + 1].0, w[1][j + 1].0, w[1][j].0], [uv(0.0, 0.0), uv(1.0, 0.0), uv(1.0, 1.0), uv(0.0, 1.0)], w[1][1].1, CHEST, [g, g, g, 255]);
                    }
                }
            }
        }
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmL && kept(k, 2) => {
            // it has been on her wrist since the day she was put in the window
            let [_, _, fo, ha, ..] = B::arm(k.side());
            let side = k.side();
            let a = beside(k, 19.2, 0.5, 0.05);
            let b = a + Vec3::new(side * 0.55, -1.5, -0.45) * u;
            k.hose(&[a, a + Vec3::new(side * 0.5, -0.5, -0.2) * u, b], 0.045 * u, Dab::ShellLight, &|t| if t < 0.4 { W::one(fo) } else { W::one(ha) });
            let (r, up) = (reads(side), Vec3::new(side * 0.10, 1.0, 0.24).normalize());
            let r = (r * 0.97 + Vec3::new(0.0, side * 0.24, 0.0)).normalize();
            let c = b - up * 0.95 * u - r * 1.0 * u;
            card(k, c + Vec3::X * side * 0.03 * u, r, up, (3.3 * u, 1.95 * u), [0.0, 0.0, 17.0, 10.0], W::one(ha));
            let uv = k.dab(Dab::ShellLight);
            let (x, y) = (r * 1.65 * u, up * 0.975 * u);
            k.flat([c + x + y, c - x + y, c - x - y, c + x - y], [uv; 4], -Vec3::X * side, W::one(ha), WHITE);
        }
        Seat::LegL | Seat::LegR if k.l.seat == Seat::LegL && k.clad.legs < 20 => {
            // a socket in her calf: in the window she was stood on a rod
            let [_, sh, ..] = B::leg(k.side());
            let q = k.s.leg(k.side(), 18.0);
            let c = Vec3::new(q.cx, q.y, q.hb + 0.05 * u);
            k.hub(c, Vec3::Z, 0.62 * u, 0.7 * u, 10, Dab::Joint, Dab::Black, W::one(sh));
            k.collar(c + Vec3::Z * 0.05 * u, Vec3::Z, 0.86 * u, 0.16 * u, Dab::Joint, W::one(sh));
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 6: street kitchen

pub static SAFFRON_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 6.2)], &[(2.6, 3.3), (1.6, 5.4), (0.72, 6.3), (0.72, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(6.0, 16.8), (6.0, 19.4)], &[(0.7, 16.8), (0.9, 19.0)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)]],
    leg: &[&[(0.0, 4.6), (0.0, 11.3)], &[(3.0, 13.6), (3.0, 20.8)]],
    wide: 0.13, dab: Dab::Black,
};
/// Tiles, three points square, and the grout round them: blue and white by turns, and here and there one with a flower on it.
fn tile(x: f32, y: f32, q: &Coat) -> Ink {
    let (i, j) = ((x * 2.0).floor() as i32, (y * 2.0).floor() as i32);
    let (tx, ty, px, py) = (i.div_euclid(4), j.div_euclid(4), i.rem_euclid(4), j.rem_euclid(4));
    if px == 3 || py == 3 { return hx(0x9C927C).lit(-0.8) }
    let h = hash01(q.seed, &[tx as i64, ty as i64, 9]);
    let blue = (tx + ty).rem_euclid(2) == 0;
    let mark = h < 0.14 && (px == 1 || py == 1);
    // (somebody has leant on them for years)
    if blue != mark { of(q.t.trim) } else { of(q.t.second) }.lit((h - 0.5) * 1.6)
}
pub fn saffron_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let y = a.y;
    let iron = Ink::new(Rgb::hex(0x34302E), Stuff::Metal);
    let edge = of(q.t.trim);
    let i = match a.part {
        Part::Torso if (13.0..16.5).contains(&y) => tile(a.x + 60.0, y - 13.0, q),
        Part::Torso if (12.0..17.0).contains(&y) => edge,
        Part::Arm(_) if (4.5..8.0).contains(&y) => tile(a.o + 60.0, y - 4.5, q),
        Part::Arm(_) if (4.0..8.5).contains(&y) => edge,
        Part::Arm(_) if y > 9.5 => if (y * 2.0) as i32 % 8 == 5 && (a.x * 2.0).floor() as i32 % 4 == 0 { iron.lit(2.0) } else { iron },
        Part::Leg(_) if (21.0..24.5).contains(&y) => tile(a.x + 60.0, y - 21.0, q),
        Part::Leg(_) if y > 20.5 => edge,
        _ => i,
    };
    // it gets everywhere, but mostly under the pipe and over the door
    let soot = match a.part { Part::Torso if a.face == 0 => (1.0 - (y - 6.4).abs() / 2.4).max(0.0) * (1.0 - a.x.abs() / 6.0).max(0.0) * 0.9, Part::Torso => (1.0 - (a.b - 3.0).abs() / 5.0).max(0.0) * (1.0 - (y - 3.0) / 6.0).clamp(0.0, 1.0) * 0.8, Part::Arm(_) => (1.0 - (y - 9.0).abs() / 1.6).max(0.0) * 0.4, _ => 0.0 };
    if soot > 0.05 && blots(q, a, 2.2, 2.0, 0x50) < 0.16 + 0.5 * soot { return Ink { c: i.c.mix(Rgb::hex(0x1C1613), 0.45 + 0.4 * soot), ..i } }
    sheen(a, i, 0.8)
}
pub fn saffron(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso => {
            if !k.clad.chest {
                // the door of it, with a pane of mica, and one can see that it is lit
                let (c, q) = seat(k, 0.0, 6.7, 9.5);
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.block(at(0.0, 0.0, 0.06), Vec3::new(4.7, 2.7, 0.60) * u, q, 0.20 * u, Dab::Own, CHEST);
                k.block(at(0.0, 0.05, 0.34), Vec3::new(3.9, 2.05, 0.36) * u, q, 0.14 * u, Dab::Own, CHEST);
                k.plate(at(0.0, 0.22, 0.52), Vec3::new(2.7, 1.0, 0.06) * u, q, Dab::Glow, CHEST);
                for i in 0..4 {
                    k.plate(at(-0.96 + 0.64 * i as f32, 0.22, 0.56), Vec3::new(0.15, 1.12, 0.08) * u, q, Dab::Own, CHEST);
                }
                for i in 0..5 {
                    k.plate(at(-0.9 + 0.45 * i as f32, -0.66, 0.53), Vec3::new(0.20, 0.34, 0.06) * u, q, Dab::Glow, CHEST);
                }
                for y in [0.66f32, -0.60] {
                    k.hub(at(1.98, y, 0.40), q * Vec3::Y, 0.17 * u, 0.56 * u, 6, Dab::Joint, Dab::Joint, CHEST);
                }
                rail(k, &[at(-1.72, 0.40, 0.55), at(-1.72, 0.40, 0.86), at(-1.72, -0.45, 0.86), at(-1.72, -0.45, 0.55)], 0.09 * u, Dab::Joint, CHEST, false);
                if kept(k, 1) {
                    // and it has to draw
                    let (a, b) = (rear(k, 2.9, 3.3, 0.0), rear(k, 4.1, 3.0, 0.85));
                    let c = b + Vec3::new(0.85, 6.3, 0.1) * u;
                    k.hub(a + Vec3::Z * 0.1 * u, Vec3::Z, 0.98 * u, 0.30 * u, 10, Dab::Own, Dab::Own, CHEST);
                    k.cone(b, a, 0.60 * u, 0.60 * u, 10, Dab::Own, Dab::Own, CHEST);
                    k.ball(b, Vec3::splat(0.66 * u), Dab::Own, CHEST);
                    k.cone(c, b, 0.56 * u, 0.60 * u, 10, Dab::Own, Dab::Black, CHEST);
                    k.collar(b.lerp(c, 0.34), c - b, 0.70 * u, 0.26 * u, Dab::JointDark, CHEST);
                    k.collar(b.lerp(c, 0.96), c - b, 0.68 * u, 0.20 * u, Dab::JointDark, CHEST);
                    let up = (c - b).normalize();
                    for i in 0..3 {
                        let t = i as f32 / 3.0 * TAU;
                        k.rod(c + along(up) * Vec3::new(t.sin(), 0.0, t.cos()) * 0.42 * u, c + up * 0.62 * u + along(up) * Vec3::new(t.sin(), 0.0, t.cos()) * 0.42 * u, 0.06 * u, Dab::Own, CHEST);
                    }
                    k.cone(c + up * 1.20 * u, c + up * 0.60 * u, 0.12 * u, 1.24 * u, 10, Dab::Own, Dab::Black, CHEST);
                }
            }
            if !k.clad.hips && !k.clad.skirt && kept(k, 2) {
                // what she needs, where she can reach it without looking
                let (a, b) = (rear(k, -3.2, 13.2, 0.42), rear(k, 3.2, 13.2, 0.42));
                k.rod(a, b, 0.10 * u, Dab::Joint, PELVIS);
                for x in [-3.0f32, 3.0] {
                    let p = rear(k, x, 13.2, 0.2);
                    k.hub(p, Vec3::Z, 0.24 * u, 0.5 * u, 6, Dab::Joint, Dab::Joint, PELVIS);
                }
                let hang = |k: &Kit, x: f32, d: f32, z: f32| rear(k, x, 13.2, 0.56 + z) - Vec3::Y * d * u;
                let (p, q) = (hang(k, -2.0, 0.0, 0.0), hang(k, -2.0, 3.4, 0.7));
                k.rod(p, q, 0.10 * u, Dab::Joint, PELVIS);
                k.dome(q - Vec3::Y * 0.1 * u, Vec3::new(0.66, 0.52, 0.66) * u, rx(-60.0), -1.0, 0.0, 3, 8, Dab::Joint, PELVIS);
                let (p, q) = (hang(k, -0.4, 0.0, 0.0), hang(k, -0.4, 2.8, 0.6));
                k.rod(p, q, 0.10 * u, Dab::Joint, PELVIS);
                k.plate(q - Vec3::Y * 0.7 * u + Vec3::Z * 0.12 * u, Vec3::new(1.0, 1.5, 0.10) * u, rx(12.0), Dab::Joint, PELVIS);
                // and a cloth
                let p = hang(k, 1.6, 0.0, 0.05);
                flap(k, &[(p + Vec3::Y * 0.1 * u, 0.72 * u), (p + Vec3::new(0.0, -1.6, 0.35) * u, 0.86 * u), (p + Vec3::new(0.1, -3.8, 0.72) * u, 0.92 * u)], Vec3::Z, 0.16 * u, [Dab::Second, Dab::Second], &|_| PELVIS);
                flap(k, &[(p + Vec3::new(0.08, -2.9, 0.62) * u, 0.92 * u), (p + Vec3::new(0.1, -3.3, 0.72) * u, 0.93 * u)], Vec3::Z, 0.24 * u, [Dab::Trim, Dab::Trim], &|_| PELVIS);
            }
        }
        Seat::Head if !k.clad.hat => {
            let hk = k.hk();
            if kept(k, 3) {
                for (a, b, d) in [([-4.4f32, 18.6f32, 2.4f32], [3.6f32, 14.6f32, 4.4f32], Dab::Trim), ([4.6, 18.2, 3.0], [-3.4, 14.7, 4.0], Dab::Second)] {
                    let (p, q) = (k.head(a[0], a[1], a[2]), k.head(b[0], b[1], b[2]));
                    k.rod(p, q, 0.14 * hk, Dab::Joint, HEAD);
                    k.ball(p, Vec3::splat(0.46 * hk), d, HEAD);
                }
            }
            // a cloth folded over her forehead, for the steam
            let (w, d) = (k.s.head_w / 13.0, k.s.head_d / 13.0);
            let c = k.head(0.0, 0.0, 0.0);
            ruff(k, c, (-1.7, 1.7), 10, [7.35 * w, 7.45 * d, 10.9 * hk], &|_| [7.3 * w, 7.2 * d, 12.5 * hk], 0.30 * hk, [Dab::Trim, Dab::Trim], HEAD);
        }
        Seat::ArmL | Seat::ArmR if k.clad.sleeve < 10 => {
            let [_, _, fo, ..] = B::arm(k.side());
            for r in [10.6f32, 11.5, 12.4, 13.3] {
                let q = arm_cut(k.s.arm(k.side(), r), r);
                k.band(&q, 0.15 * u, 0.30 * u, Dab::Own, W::one(fo));
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 7: matron of a poor clinic

pub static JUNO_CUTS: Cuts = Cuts {
    ribs: &[&[(0.92, 1.2), (0.92, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(5.0, 1.2), (5.0, 9.7)]],
    hips: &[&[(4.6, 12.4), (4.6, 18.2)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.11, dab: Dab::ShellDark,
};
/// Five squares of red, `s` texels to each.
fn cross(x: f32, y: f32, s: f32) -> bool {
    let (x, y) = (x.abs() / s, y.abs() / s);
    x < 0.5 && y < 1.5 || y < 0.5 && x < 1.5
}
pub fn juno_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (white, red) = (of(q.t.second), of(q.t.trim));
    let (x, y) = (a.x.abs(), a.y);
    let i = match a.part {
        // the apron is cast on, bib and skirt
        Part::Torso if a.face == 0 && x < 6.0 && y > 1.2 && y < 9.9 => { let i = white.lit(0.3); if cross(a.x + 3.0, y - 3.9, 1.0) { red } else if x > 5.5 { i.lit(-1.2) } else { i } }
        Part::Torso if y > 12.2 && y < 13.2 => white,
        Part::Arm(_) => if (4.4..7.9).contains(&y) { if cross(a.o, y - 6.15, 1.0) { red } else { white } } else if y > 17.4 { white } else { i },
        Part::Leg(_) if y > 20.0 => white.lit(-0.2),
        _ => i,
    };
    sheen(a, i, 0.5)
}
pub fn juno(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if !k.clad.hat && kept(k, 1) => {
            // starched, folded in front, and it has frightened inspectors
            let hk = k.hk();
            let (w, d) = (k.s.head_w / 13.0, k.s.head_d / 13.0);
            let c = k.head(0.0, -0.8 * sunk(k), 0.0);
            let top = move |t: f32| { let s = t * 2.0 - 1.0; [(7.55 + 0.25 * s * s) * w, (8.1 - 0.3 * s * s) * d, (15.9 - 1.5 * s * s) * hk] };
            ruff(k, c, (-1.52, 1.52), 10, [7.15 * w, 7.55 * d, 12.3 * hk], &top, 0.26 * hk, [Dab::Own, Dab::Own], HEAD);
            let edge = move |t: f32| { let [x, z, y] = top(t); [x + 0.02 * hk, z + 0.02 * hk, y + 0.05 * hk] };
            // (a line of mint along the top of it: she is a sister, and not a nurse)
            const N: usize = 10;
            for i in 0..N {
                let p = |i: usize| { let t = i as f32 / N as f32; let a = -1.52 + 3.04 * t; let [x, z, y] = edge(t); c + Vec3::new(-a.sin() * x, y, -a.cos() * z) };
                let (a, b) = (p(i), p(i + 1));
                k.plate((a + b) * 0.5, Vec3::new((a - b).length() * 1.05, 0.36 * hk, 0.38 * hk), facing(Vec3::Y, Vec3::new((a.x + b.x) * 0.5, 0.0, (a.z + b.z) * 0.5)), Dab::Shell, HEAD);
            }
            // the back of it, gathered over the crown
            let uv = k.dab(Dab::Own);
            for i in 0..N {
                let p = |i: usize| { let t = i as f32 / N as f32; let a = -1.52 + 3.04 * t; c + Vec3::new(-a.sin() * 7.1 * w, (14.6 - 0.7 * (t * 2.0 - 1.0).powi(2)) * hk, -a.cos() * 7.5 * d) };
                let m = [i, i + 1].map(|i| { let t = i as f32 / N as f32 * 2.0 - 1.0; k.head(-t * 5.4, 14.9 - 1.1 * t * t - 0.8 * sunk(k), 4.6 - 1.6 * t.abs()) });
                let v = [p(i), p(i + 1), m[1], m[0]];
                k.flat(v, [uv + Vec2::new(0.5, 0.5), uv + Vec2::new(3.0, 0.5), uv + Vec2::new(3.0, 6.0), uv + Vec2::new(0.5, 6.0)], Vec3::Y, HEAD, WHITE);
                let low = |p: Vec3| p + Vec3::new(0.0, -2.2, 1.1) * hk;
                k.flat([m[0], m[1], low(m[1]), low(m[0])], [uv + Vec2::new(0.5, 0.5), uv + Vec2::new(3.0, 0.5), uv + Vec2::new(3.0, 3.0), uv + Vec2::new(0.5, 3.0)], Vec3::Z, HEAD, [226, 226, 226, 255]);
            }
            let (a, b) = (c + Vec3::new(0.0, 12.9 * hk, -7.64 * d - 0.16 * hk), c + Vec3::new(0.0, 15.5 * hk, -8.03 * d - 0.16 * hk));
            k.cutout((a + b) * 0.5, Vec3::NEG_X, b - a, 0.64 * hk, (3, 3), &|x, y| (x == 1 || y == 1).then_some(Dab::Trim), HEAD);
        }
        Seat::Torso if !k.clad.hips && !k.clad.skirt && kept(k, 4) => {
            // it can be hosed down
            skirt(k, (-2.35, 2.35), 12.5, 8.2, 0.10, 0.10, [Dab::Second, Dab::SecondDark], Some(Dab::Shell));
            let (c, n) = skin(k, 0.0, 16.4);
            let c = c + n * 0.30 * u;
            for s in [1.0f32, -1.0] {
                let p = c + Vec3::X * s * 1.75 * u;
                k.block(p, Vec3::new(2.5, 2.3, 0.26) * u, Quat::IDENTITY, 0.10 * u, Dab::Second, PELVIS);
                k.plate(p + Vec3::new(0.0, 1.0, -0.12) * u, Vec3::new(2.5, 0.30, 0.10) * u, Quat::IDENTITY, Dab::Shell, PELVIS);
            }
            // a thermometer, and a pencil
            k.rod(c + Vec3::new(1.3, 2.0, -0.02) * u, c + Vec3::new(1.4, 0.4, 0.0) * u, 0.10 * u, Dab::Glass, PELVIS);
            k.rod(c + Vec3::new(2.1, 2.2, -0.02) * u, c + Vec3::new(2.0, 0.4, 0.0) * u, 0.11 * u, Dab::Trim, PELVIS);
        }
        _ => {}
    }
    match k.seat {
        Seat::Torso if !k.clad.chest && kept(k, 2) => {
            // pinned on upside down, so that she can read it with both hands full
            let (c, q) = seat(k, -2.5, 2.6, 4.6);
            let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
            k.plate(at(0.0, 0.72, 0.10), Vec3::new(1.05, 0.26, 0.20) * u, q, Dab::Joint, CHEST);
            k.plate(at(0.0, 0.26, 0.08), Vec3::new(0.62, 0.86, 0.10) * u, q, Dab::Trim, CHEST);
            k.hub(at(0.0, -0.58, 0.14), q * Vec3::NEG_Z, 0.66 * u, 0.30 * u, 10, Dab::Joint, Dab::Own, CHEST);
            k.plate(at(0.0, -0.40, 0.31), Vec3::new(0.10, 0.42, 0.04) * u, q, Dab::Black, CHEST);
            k.plate(at(0.16, -0.58, 0.31), Vec3::new(0.38, 0.10, 0.04) * u, q, Dab::Black, CHEST);
        }
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmR && k.clad.sleeve < 12 && kept(k, 3) => {
            // it is always open: one gets tired of shutting it
            let [_, _, fo, ..] = B::arm(k.side());
            let (side, w) = (k.side(), W::one(fo));
            let c = beside(k, 13.9, 0.0, 0.0);
            let at = |x: f32, y: f32, z: f32| c + Vec3::new(side * x, y, z) * u;
            k.block(at(0.02, 0.0, 0.0), Vec3::new(0.30, 3.9, 2.5) * u, Quat::IDENTITY, 0.10 * u, Dab::Black, w);
            k.block(at(1.62, 0.0, 0.0), Vec3::new(0.30, 3.7, 2.3) * u, Quat::IDENTITY, 0.10 * u, Dab::Shell, w);
            k.plate(at(0.80, -1.62, 0.0), Vec3::new(1.6, 0.14, 2.0) * u, Quat::IDENTITY, Dab::Joint, w);
            for z in [1.0f32, -1.0] {
                k.plate(at(0.80, -0.62, z), Vec3::new(1.6, 2.1, 0.12) * u, Quat::IDENTITY, Dab::Joint, w);
            }
            k.hub(at(1.90, 0.3, 0.0), Vec3::X, 0.26 * u, 0.42 * u, 8, Dab::Joint, Dab::Joint, w);
            k.plate(at(1.79, -0.62, 0.0), Vec3::new(0.05, 0.66, 1.5) * u, Quat::IDENTITY, Dab::Own, w);
            // two rolls of gauze, something brown, something green, and the scissors
            k.hub(at(0.62, -1.02, -0.46), Vec3::X, 0.46 * u, 0.80 * u, 10, Dab::Own, Dab::Second, w);
            k.hub(at(0.66, -0.10, -0.42), Vec3::X, 0.42 * u, 0.70 * u, 10, Dab::Own, Dab::Second, w);
            for (z, y, d) in [(0.30f32, -0.70f32, Dab::Rust), (0.74, -0.80, Dab::Glow)] {
                k.hub(at(0.70, y, z), Vec3::Y, 0.20 * u, 1.5 * u, 8, d, Dab::ShellLight, w);
                k.hub(at(0.70, y + 0.86, z), Vec3::Y, 0.13 * u, 0.24 * u, 6, Dab::ShellLight, Dab::ShellLight, w);
            }
            k.plate(at(1.24, -0.2, 0.36), Vec3::new(0.08, 2.1, 0.20) * u, rx(9.0), Dab::Joint, w);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 8: hired mourner, and bodyguard

pub static ONYX_CUTS: Cuts = Cuts {
    ribs: &[&[(1.4, 0.9), (0.5, 5.0), (0.0, 9.7)], &[(2.9, 3.4), (1.7, 6.0), (1.0, 9.7)], &[(3.0, 5.6), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)], &[(4.6, 0.9), (5.3, 5.0), (5.0, 9.7)]],
    hips: &[&[(0.0, 12.4), (0.0, 14.2)], &[(0.6, 12.4), (1.6, 18.4)], &[(3.0, 12.4), (3.0, 17.8)]],
    arm: &[&[(-6.0, 3.6), (0.0, 2.8), (6.0, 3.6)], &[(1.4, 10.6), (1.0, 18.4)], &[(-1.4, 10.6), (-1.0, 18.4)]],
    leg: &[&[(0.0, 2.0), (0.0, 11.3)], &[(1.8, 13.7), (1.3, 24.2)], &[(-1.8, 13.7), (-1.3, 24.2)]],
    wide: 0.10, dab: Dab::Trim,
};
pub fn onyx_coat(_: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    // (rubbed down with a cloth and never waxed: nothing on her is to catch the light but the silver)
    let i = Ink { s: Stuff::Plastic, ..i };
    let satin = |i: Ink| i.lit(if (y * 2.0) as i32 % 2 == 0 { 1.5 } else { 1.1 });
    match a.part {
        // lapels, and a stripe down the leg
        Part::Torso if a.face == 0 && y < 9.9 && x > under(&[(0.0, 0.0), (6.0, 0.0)], x) + (9.7 - y) * 0.30 && x < (9.9 - y) * 0.62 && y > 1.0 => satin(i),
        Part::Leg(_) if a.fore().abs() < 0.8 && y < 11.6 => satin(i),
        Part::Arm(_) if (6.0..8.0).contains(&y) => i.lit(-1.6),
        _ => i,
    }
}
/// Net.
pub fn onyx_sheet(_: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Head || x >= 72 || y >= 28 {
        return None;
    }
    let hem = 19.0 + 6.0 * ((x as f32 - 10.0) / 52.0 * PI).sin();
    let (a, b) = ((x + y).rem_euclid(7), (x - y).rem_euclid(7));
    let knot = (x + y).div_euclid(7) + (x - y).div_euclid(7);
    let on = (y as f32) < hem && (a == 0 || b == 0) || (y as f32 - hem).abs() < 0.8 || a < 2 && b < 2 && knot % 3 == 0 && (y as f32) < hem;
    on.then(|| Ink::new(Rgb::hex(0x17161A), Stuff::Cloth))
}
pub fn onyx(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if !k.clad.hat && !k.clad.face && kept(k, 1) => {
            // a saucer of a hat, and what hangs from it, over the side that people try to look at
            let hk = k.hk();
            let (c, q) = (k.head(3.4, 14.5 - sunk(k), -3.2), rz(-24.0) * rx(12.0));
            k.hull(c, q, &[[0.42 * hk, 2.9 * hk, 2.9 * hk, 0.0, 0.0], [0.18 * hk, 3.7 * hk, 3.7 * hk, 0.0, 0.0], [-0.14 * hk, 3.5 * hk, 3.5 * hk, 0.0, 0.0]], 0.56, Dab::Shell, &|_| HEAD);
            k.hull(c, q, &[[0.20 * hk, 3.78 * hk, 3.78 * hk, 0.0, 0.0], [0.04 * hk, 3.78 * hk, 3.78 * hk, 0.0, 0.0]], 0.56, Dab::Trim, &|_| HEAD);
            k.ball(c + q * Vec3::new(0.0, 0.62, 0.0) * hk, Vec3::new(0.8, 0.44, 0.8) * hk, Dab::Trim, HEAD);
            const N: usize = 8;
            for i in 0..N {
                let p = |i: usize, y: f32, o: f32| { let a = -1.36 + 2.0 * i as f32 / N as f32; k.head(-a.sin() * (7.7 + o), y, -a.cos() * (8.5 + o)) };
                let (u0, w) = (i as f32 * 36.0 / N as f32, 36.0 / N as f32);
                picture(k, [p(i, 13.4, 0.0), p(i + 1, 13.4, 0.0), p(i + 1, 6.0, 0.5), p(i, 6.0, 0.5)], [u0, 0.0, w, 14.0], Vec3::NEG_Z, HEAD);
            }
        }
        Seat::Torso if !k.clad.chest && !k.clad.hips && !k.clad.skirt => {
            // the tails of a coat that has not got the rest of it
            for s in [1.0f32, -1.0] {
                if !kept(k, 2 + s as i64) {
                    continue;
                }
                let [th, ..] = B::leg(s);
                let lg = |k: &Kit, r: f32, x: f32, z: f32| { let q = k.s.leg(s, r); Vec3::new(s * x * u, q.y, q.hb + z * u) };
                let p = [
                    (rear(k, s * 1.10, 12.6, 0.16), 0.92 * u), (rear(k, s * 1.40, 14.6, 0.22), 1.26 * u), (rear(k, s * 1.62, 16.8, 0.24), 1.46 * u), (rear(k, s * 1.74, 19.2, 0.22), 1.54 * u),
                    (lg(k, 6.0, 1.86, 0.92), 1.56 * u), (lg(k, 9.4, 1.96, 1.04), 1.50 * u), (lg(k, 12.6, 2.04, 1.12), 1.36 * u), (lg(k, 14.6, 1.96, 0.72), 0.86 * u),
                ];
                let w = move |i: usize| if i < 3 { PELVIS } else { W::mix(B::Pelvis, th, (i - 2) as f32 * 0.13) };
                flap(k, &p, Vec3::Z, 0.20 * u, [Dab::Shell, Dab::Second], &w);
                // edged in silver, so that one sees her go
                for e in [1.0f32, -1.0] {
                    for i in 0..p.len() - 1 {
                        let a = p[i].0 + Vec3::X * e * p[i].1 + Vec3::Z * 0.10 * u;
                        let b = p[i + 1].0 + Vec3::X * e * p[i + 1].1 + Vec3::Z * 0.10 * u;
                        k.cone2(a, b, 0.075 * u, 0.075 * u, 4, Dab::Trim, Dab::Trim, w(i), w(i + 1));
                    }
                }
                let c = rear(k, s * 1.10, 13.2, 0.34);
                k.hub(c, Vec3::Z, 0.34 * u, 0.24 * u, 8, Dab::Trim, Dab::Trim, PELVIS);
            }
        }
        Seat::ArmL | Seat::ArmR if !k.clad.chest && k.clad.sleeve == 0 => {
            let l = k.arm();
            let side = k.side();
            let [_, up, fo, ..] = l.upper;
            // shoulders like the edge of a table
            let o = Vec3::new(side * 0.94, 0.34, 0.0).normalize();
            let c = l.shoulder + Vec3::new(side * 0.35, 1.02, 0.0) * u;
            k.hull(c, facing(o, Vec3::NEG_Z), &[[2.10 * u, 0.06 * u, 0.70 * u, 0.0, 0.0], [1.20 * u, 0.15 * u, 1.46 * u, 0.0, 0.0], [-1.30 * u, 0.20 * u, 1.76 * u, 0.0, 0.0]], 0.42, Dab::Shell, &|_| W::one(up));
            k.hull(c, facing(o, Vec3::NEG_Z), &[[2.16 * u, 0.09 * u, 0.74 * u, 0.0, 0.0], [1.96 * u, 0.11 * u, 0.92 * u, 0.0, 0.0]], 0.42, Dab::Trim, &|_| W::one(up));
            if k.l.seat == Seat::ArmL {
                let q = arm_cut(k.s.arm(side, 7.0), 7.0);
                k.band(&q, 0.05 * u, 0.12 * u, Dab::Trim, W::one(up));
            } else if kept(k, 5) {
                // it folds out. She has not had to do it twice to anybody
                let (a, b) = (beside(k, 10.4, 0.0, 0.26), beside(k, 18.6, 0.0, 0.30));
                k.hull((a + b) * 0.5, facing(a - b, Vec3::NEG_Z), &[[(a - b).length() * 0.5, 0.06 * u, 0.34 * u, 0.0, 0.0], [(a - b).length() * 0.36, 0.14 * u, 0.80 * u, 0.0, 0.0], [-(a - b).length() * 0.36, 0.14 * u, 0.70 * u, 0.0, 0.0], [-(a - b).length() * 0.54, 0.06 * u, 0.12 * u, 0.0, 0.0]], 0.4, Dab::Second, &|_| W::one(fo));
                k.rod(a - Vec3::Z * 0.78 * u - Vec3::Y * 1.0 * u, b - Vec3::Z * 0.66 * u + Vec3::Y * 1.0 * u, 0.07 * u, Dab::Trim, W::one(fo));
                for r in [12.0f32, 17.0] {
                    let c = beside(k, r, 0.0, 0.40);
                    k.hub(c, Vec3::X, 0.24 * u, 0.14 * u, 8, Dab::Trim, Dab::Trim, W::one(fo));
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 9: one of a dozen

pub static TALLOW_CUTS: Cuts = Cuts {
    // (none of them goes where the one on the next piece begins)
    ribs: &[&[(0.12, 0.6), (0.05, 5.0), (0.16, 9.7)], &[(2.5, 3.6), (1.9, 5.4), (0.9, 7.4), (0.12, 7.6)], &[(3.2, 4.6), (3.2, 9.7)], &[(5.8, 0.6), (5.9, 9.7)]],
    hips: &[&[(0.8, 12.4), (1.1, 14.4), (1.9, 16.9), (3.2, 17.2)], &[(6.2, 12.4), (6.1, 19.4)]],
    arm: &[&[(-6.0, 3.5), (0.0, 3.1), (6.0, 3.5)], &[(-0.6, 12.2), (1.0, 11.8), (1.0, 16.4), (-0.7, 16.8), (-0.6, 12.2)]],
    leg: &[&[(0.4, 4.6), (0.2, 11.3)], &[(-0.4, 13.6), (-1.4, 17.0), (-0.8, 24.2)]],
    wide: 0.14, dab: Dab::ShellDark,
};
pub fn tallow_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let y = a.y;
    let col = (a.x * 2.0).floor() as i64;
    let h = |k: i64, n: i64| hash01(q.seed, &[k, n]);
    // the glaze ran before it set: a stripe that starts somewhere, and a bead where it stopped
    let mut i = i.lit((tile_value(q.seed ^ 0x7A, (a.x + 40.0) / 3.0, y / 9.0, 64) - 0.5) * 2.4);
    for n in 0..2 {
        let c = col - n;
        if h(c, 1) < 0.17 {
            let (from, long) = (h(c, 2) * 14.0, 2.0 + 9.0 * h(c, 3));
            let d = y - from;
            if (0.0..long).contains(&d) { i = if n == 0 { i.lit(1.3) } else { i.lit(-1.3) } } else if (long..long + 0.6).contains(&d) { i = if n == 0 { i.lit(2.2) } else { i.lit(-2.4) } }
        }
    }
    // and there was not enough of it to go right round
    let thin = match a.part { Part::Torso if a.face == 2 => 0.30, Part::Leg(_) if a.inner_side() => 0.34, Part::Arm(_) if a.inner_side() => 0.34, _ => 0.06 };
    if blots(q, a, 3.4, 5.0, 0x3E) < thin { i = Ink { c: i.c.mix(of(q.t.second).c, 0.55), ..i }.lit(-0.4) }
    i
}
/// A drop that did not fall.
fn drip(k: &mut Kit, p: Vec3, long: f32, r: f32, w: W) {
    let u = k.k;
    k.cone(p + Vec3::Y * 0.12 * u, p - Vec3::Y * long * u, r * u, r * 0.42 * u, 6, Dab::Shell, Dab::Shell, w);
    k.ball(p - Vec3::Y * (long + 0.05) * u, Vec3::new(r * 0.62, r * 0.80, r * 0.62) * u, Dab::ShellLight, w);
}
pub fn tallow(k: &mut Kit) {
    let u = k.k;
    // where it was poured: they are meant to be sawn off
    let stub = |k: &mut Kit, c: Vec3, o: Vec3, r: f32, long: f32, w: W| {
        let u = k.k;
        k.cone(c + o * long * u, c, r * 0.86 * u, r * u, 8, Dab::ShellDark, Dab::Second, w);
    };
    match k.seat {
        Seat::Torso => {
            if !k.clad.chest {
                // (the rest of the dozen are about somewhere)
                for (s, r) in [("NO 7", 2.2f32), ("OF 12", 3.35)] {
                    let (c, n) = skin(k, -0.40, r);
                    let up = (skin(k, -0.40, r - 0.4).0 - skin(k, -0.40, r + 0.4).0).normalize_or(Vec3::Y);
                    let q = Vec3::new(-0.98, -0.16, 0.0);
                    k.stencil(s, c + n * 0.12 * u, q, (up + q * 0.16).normalize(), 0.80 * u, Dab::Trim, CHEST);
                }
                for (x, z, l, r) in [(-2.1f32, 0.0f32, 0.62f32, 0.24f32), (-1.2, 0.0, 1.05, 0.28), (0.7, 0.0, 0.42, 0.20), (2.0, 0.0, 0.82, 0.24)] {
                    let p = front(k, x, 9.7, -0.10 + z);
                    drip(k, p, l, r, CHEST);
                }
            }
            if !k.clad.hips && !k.clad.skirt {
                for (x, r, l) in [(-3.0f32, 18.7f32, 0.7f32), (0.5, 19.8, 0.9), (2.4, 18.9, 1.2), (3.6, 18.5, 0.5)] {
                    let p = front(k, x, r, -0.14);
                    drip(k, p, l, 0.26, PELVIS);
                }
                let q = k.s.torso(15.6);
                stub(k, Vec3::new(q.hw * 0.98, q.y, 0.2 * u), Vec3::X, 0.42, 0.7, PELVIS);
            }
        }
        Seat::ArmL | Seat::ArmR if k.clad.sleeve == 0 => {
            let l = k.arm();
            let [_, up, fo, ha, ..] = l.upper;
            let side = k.side();
            stub(k, l.shoulder + Vec3::new(-side * 0.2, 1.1, 0.0) * u, Vec3::Y, 0.36, 0.62, W::one(up));
            for (r, f, d, w) in [(8.8f32, 0.6f32, 0.8f32, up), (8.8, -0.5, 0.45, up), (18.8, 0.3, 0.9, fo)] {
                let p = beside(k, r, f, -0.14);
                drip(k, p, d, 0.20, W::one(w));
            }
            let tip = l.wrist - Vec3::Y * (l.hand - 0.2 * u) - Vec3::X * side * 0.6 * u;
            drip(k, tip + Vec3::Z * 0.2 * u, 0.55, 0.13, W::one(ha));
            // what was squeezed out between the two halves of the mould, and never trimmed
            for (a, b, w) in [(4.0f32, 8.4f32, up), (10.6, 18.0, fo)] {
                let n = 6;
                let p: Vec<(Vec3, f32)> = (0..=n).map(|i| { let r = a + (b - a) * i as f32 / n as f32; (beside(k, r, 0.12, 0.05), (0.10 + 0.16 * hash01(k.l.seed as u64, &[i as i64, a as i64])) * u) }).collect();
                flap(k, &p, Vec3::Z, 0.07 * u, [Dab::ShellLight, Dab::ShellLight], &|_| W::one(w));
            }
        }
        Seat::LegL | Seat::LegR if !k.clad.skirt && k.clad.legs == 0 => {
            let [th, sh, ..] = B::leg(k.side());
            for (r, f, d, w) in [(11.4f32, 0.9f32, 0.9f32, th), (11.4, -0.4, 0.5, th), (24.3, 0.2, 0.5, sh)] {
                let p = beside(k, r, f, -0.16);
                drip(k, p, d, 0.22, W::one(w));
            }
            for (a, b, w) in [(4.8f32, 11.0f32, th), (13.9, 24.0, sh)] {
                let n = 7;
                let p: Vec<(Vec3, f32)> = (0..=n).map(|i| { let r = a + (b - a) * i as f32 / n as f32; (beside(k, r, 0.2, 0.05), (0.10 + 0.18 * hash01(k.l.seed as u64, &[i as i64, 7 + a as i64])) * u) }).collect();
                flap(k, &p, Vec3::Z, 0.07 * u, [Dab::ShellLight, Dab::ShellLight], &|_| W::one(w));
            }
        }
        Seat::Head => {
            let hk = k.hk();
            for (x, l) in [(-2.2f32, 0.9f32), (-0.6, 1.5), (1.9, 0.6)] {
                let p = k.head(x, 0.3, -5.3);
                k.cone(p + Vec3::Y * 0.2 * hk, p - Vec3::Y * l * hk, 0.34 * hk, 0.14 * hk, 6, Dab::Shell, Dab::Shell, HEAD);
                k.ball(p - Vec3::Y * l * hk, Vec3::new(0.22, 0.30, 0.22) * hk, Dab::ShellLight, HEAD);
            }
            if !k.clad.hat {
                let c = k.head(-1.8, 12.9, 1.6);
                k.cone(c + Vec3::Y * 0.95 * hk, c, 0.62 * hk, 0.76 * hk, 8, Dab::ShellDark, Dab::Second, HEAD);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 10: wireless, and opera

pub static ISOLDE_CUTS: Cuts = Cuts {
    ribs: &[&[(1.7, 0.9), (1.02, 3.0), (0.92, 7.0), (0.7, 9.7)], &[(3.0, 4.4), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)], &[(4.6, 1.0), (5.2, 9.7)]],
    hips: &[&[(0.35, 12.4), (0.62, 19.0)], &[(0.8, 12.4), (1.5, 18.4)], &[(1.6, 12.4), (2.5, 18.0)], &[(2.6, 12.4), (3.4, 17.8)], &[(5.2, 12.4), (4.6, 18.3)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.1), (6.0, 3.1)], &[(-6.0, 5.4), (6.0, 5.4)], &[(-3.0, 10.4), (-3.0, 18.6)]],
    leg: &[&[(0.0, 1.4), (0.0, 11.3)], &[(1.5, 1.4), (1.5, 11.3)], &[(-1.5, 1.4), (-1.5, 11.3)], &[(3.0, 2.4), (3.0, 11.3)], &[(0.0, 13.6), (0.0, 24.2)], &[(1.5, 13.6), (1.5, 24.2)], &[(-1.5, 13.6), (-1.5, 24.2)], &[(3.0, 13.6), (3.0, 24.2)]],
    wide: 0.12, dab: Dab::Trim,
};
pub fn isolde_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    let brass = Ink::new(q.t.trim, Stuff::Metal);
    let wood = Ink::new(q.t.second, Stuff::Timber);
    let i = match a.part {
        // a cabinet: veneer at the sides of it, and a rail of brass round the foot
        Part::Torso if y < 9.9 => if x > 7.5 && x < 14.5 && y > 4.2 { wood } else if y > 9.2 { brass } else { i },
        // and from there down it falls in folds, like a curtain
        Part::Torso => { let t = (x * 0.62 - (y - 12.0) * 0.10).fract(); if y < 13.0 { brass } else if t < 0.40 { i.lit(-0.8) } else { i.lit(0.3) } }
        Part::Leg(_) => { let t = (a.fore().abs() * 0.62 + 0.2).fract(); if y > 23.6 { brass } else if t < 0.40 { i.lit(-0.8) } else { i.lit(0.3) } }
        // gloves
        Part::Arm(_) => if y > 5.6 { of(q.t.shell.mix(Rgb::hex(0xF6F0E0), 0.6)).lit(if (y * 2.0) as i32 % 5 == 0 { -0.7 } else { 0.0 }) } else { i },
        _ => i,
    };
    sheen(a, i, 0.6)
}
/// Cloth of gold, a fret over it cut like the sun coming up; and a dial.
pub fn isolde_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Torso {
        return None;
    }
    if x < 40 && y < 42 {
        let (dx, dy) = (x as f32 - 19.5, 41.0 - y as f32);
        let (d, t) = (dx.hypot(dy), dx.atan2(dy));
        let ray = ((t / 0.40 + 0.5).fract() - 0.5).abs() < 0.10 + 1.0 / d.max(4.0) * 0.5;
        let ring = (d - 9.0).abs() < 1.1;
        return Some(if ray && d > 9.0 || ring || d < 8.0 && (y + 1) % 4 < 2 { Ink::new(q.t.trim, Stuff::Metal).lit(if y % 2 == 0 { 0.8 } else { 0.0 }) } else if d < 17.0 && (x + y) % 2 == 0 { Ink::new(Rgb::hex(0xE09A40).scale(1.0 - d / 30.0), Stuff::Lamp) } else { Ink::new(Rgb::hex(if (x + y) % 2 == 0 { 0x6A4A2C } else { 0x4E3420 }), Stuff::Cloth) });
    }
    if (44..72).contains(&x) && y < 28 {
        let (dx, dy) = (x as f32 - 57.5, y as f32 - 13.5);
        let d = dx.hypot(dy);
        let t = dx.atan2(-dy);
        let needle = (dx * 0.80 + dy * 0.60).abs() < 0.8 && dx * 0.60 - dy * 0.80 > -3.0 && d < 10.0;
        let mark = (8.6..11.4).contains(&d) && ((t / 0.36).fract().abs() < 0.24) && t.abs() < 2.4;
        return Some(if d < 1.8 { hx(0x3A2820) } else if needle { hx(0xC03028) } else if mark { hx(0x4A3020) } else { Ink::new(Rgb::hex(0xF0CE84).scale(1.05 - 0.02 * d), Stuff::Lamp) });
    }
    None
}
pub fn isolde(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso if !k.clad.chest => {
            // what it comes out of: an arch, in strips, because she is not flat there
            const ARCH: [(f32, f32); 8] = [(0.42, 1.6), (1.18, 2.1), (1.72, 3.0), (1.95, 3.9), (1.95, 4.5), (1.95, 5.1), (1.95, 5.6), (1.95, 6.1)];
            let row = |r: f32| (r - 1.6) / 4.5 * 20.9;
            let (ox, oy, ..) = kit::sheet(k.seat);
            for w in ARCH.windows(2) {
                let ((x0, r0), (x1, r1)) = (w[0], w[1]);
                let uv = |x: f32, r: f32| Vec2::new(ox as f32 + 10.0 - x / 1.95 * 9.9, oy as f32 + row(r));
                let p = [(x0, r0), (-x0, r0), (-x1, r1), (x1, r1)];
                k.flat(p.map(|(x, r)| front(k, x, r, 0.10)), p.map(|(x, r)| uv(x, r)), Vec3::NEG_Z, CHEST, WHITE);
            }
            let v: Vec<Vec3> = ARCH.iter().rev().map(|(x, r)| front(k, *x, *r, 0.13)).chain(ARCH.iter().map(|(x, r)| front(k, -*x, *r, 0.13))).collect();
            rail(k, &v, 0.16 * u, Dab::Trim, CHEST, true);
            // and what it is found with
            let (c, r) = seat(k, 0.0, 7.0, 8.9);
            let at = |x: f32, y: f32, z: f32| c + r * Vec3::new(x, y, -z) * u;
            k.hub(at(0.0, 0.0, 0.04), r * Vec3::NEG_Z, 1.02 * u, 0.30 * u, 12, Dab::Joint, Dab::Joint, CHEST);
            card(k, at(0.0, 0.0, 0.21), Vec3::NEG_X, r * Vec3::Y, (1.36 * u, 1.36 * u), [22.0, 0.0, 14.0, 14.0], CHEST);
            for i in 0..8 {
                let (a, b) = (i as f32 / 8.0 * TAU, (i + 1) as f32 / 8.0 * TAU);
                let (p, q) = (at(a.sin() * 0.84, a.cos() * 0.84, 0.24), at(b.sin() * 0.84, b.cos() * 0.84, 0.24));
                k.rod(p, q, 0.12 * u, Dab::Joint, CHEST);
            }
            for s in [1.0f32, -1.0] {
                k.hub(at(s * 1.95, -0.1, 0.10), r * Vec3::NEG_Z, 0.46 * u, 0.62 * u, 10, Dab::Second, Dab::Second, CHEST);
                k.hub(at(s * 1.95, -0.1, 0.36), r * Vec3::NEG_Z, 0.24 * u, 0.20 * u, 8, Dab::Joint, Dab::Joint, CHEST);
            }
        }
        Seat::Head if !k.clad.hat && kept(k, 1) => {
            tie(k, [0.0, 7.2, 8.3], Vec3::new(0.0, 1.0, -0.2), 1.75, Dab::Trim, HEAD);
            // hairpins, and an aerial: they are the same thing
            let hk = k.hk();
            for s in [1.0f32, -1.0] {
                // (pushed in, when there is only the head of her)
                let up = if alone(k) { 0.34 } else { 1.0 };
                let a = k.head(s * 1.7, 14.6 - 1.6 * sunk(k), 1.2);
                let b = a.lerp(k.head(s * 6.6, 24.6, 3.4), up);
                for (t0, t1, r) in [(0.0f32, 0.42f32, 0.24f32), (0.40, 0.74, 0.17), (0.72, 1.0, 0.11)] {
                    k.cone(a.lerp(b, t1), a.lerp(b, t0), r * hk, r * hk, 6, Dab::Joint, Dab::Trim, HEAD);
                }
                k.ball(b, Vec3::splat(0.34 * hk), Dab::Trim, HEAD);
                k.hub(a, b - a, 0.62 * hk, 0.7 * hk, 8, Dab::Trim, Dab::Trim, HEAD);
            }
        }
        _ => {}
    }
}
