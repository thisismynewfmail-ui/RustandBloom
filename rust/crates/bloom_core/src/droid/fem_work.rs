//! The other ten of them, from the arcade to the furrier's: what is painted on each, and what has been fitted to her for the work
//! she does. How that is said is in `fem_art`.

use super::fem::*;
use super::fem_brush::*;
use super::fem_look::temper;
use super::kit::{self, *};
use super::shell::{self, written, Coat, Ink, Stuff};
use super::Seat;
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::Part;
use crate::body::skeleton::B;
use crate::color::Rgb;
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---------------------------------------------------------------- 11: arcade attendant

/// What is lit in her runs along here, and turns only at right angles.
pub static PIXEL_CUTS: Cuts = Cuts {
    ribs: &[&[(1.9, 1.0), (1.9, 3.0), (0.72, 3.0), (0.72, 7.0), (1.5, 7.0), (1.5, 9.7)], &[(3.0, 3.6), (3.0, 6.0), (2.3, 6.0), (2.3, 9.7)], &[(5.1, 1.2), (5.1, 8.0), (6.0, 8.0), (6.0, 9.7)]],
    hips: &[&[(1.5, 12.4), (1.5, 13.6), (2.5, 13.6), (2.5, 17.8)], &[(6.0, 12.4), (6.0, 14.0), (5.2, 14.0), (5.2, 18.4)]],
    arm: &[&[(0.0, 2.8), (0.0, 5.2), (0.9, 5.2), (0.9, 8.6)], &[(0.9, 10.6), (0.9, 13.0), (-0.6, 13.0), (-0.6, 18.4)]],
    leg: &[&[(0.0, 4.6), (0.0, 7.6), (1.0, 7.6), (1.0, 11.2)], &[(1.0, 13.7), (1.0, 16.6)]],
    wide: 0.15, dab: Dab::Glow,
};
pub fn pixel_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let i = Ink { s: Stuff::Plastic, ..i };
    let (x, y) = ((a.x * 2.0).floor() as i32, (a.y * 2.0).floor() as i32);
    // from black to violet, in the sixteen steps there were
    let t = match a.part { Part::Torso => if a.y < 10.0 { a.y / 22.0 } else { (20.0 - a.y) / 14.0 }, Part::Arm(_) => a.y / 20.0, Part::Leg(_) => a.y / 25.0, _ => 0.1 };
    const BAYER: [[i32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let i = if t * 15.0 > BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize] as f32 + 0.5 { Ink { c: q.t.second, ..i } } else { i };
    // a row of squares round each arm and leg, that chase each other
    let lit = match a.part { Part::Arm(_) => y == 14 && x.rem_euclid(3) != 0, Part::Leg(_) => y == 33 && x.rem_euclid(3) != 0, _ => false };
    if lit { Ink::new(q.t.trim, Stuff::Lamp) } else { i }
}
pub fn pixel(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if kept(k, 1) => {
            // two tails, in cubes: whoever made them had only seen hair on a screen
            let hk = k.hk();
            for s in [1.0f32, -1.0] {
                let (l1, l2) = if s > 0.0 { (B::LockR1, B::LockR2) } else { (B::LockL1, B::LockL2) };
                const CUBE: [(f32, f32, f32, f32); 6] = [(8.4, 10.4, 1.2, 2.7), (10.1, 7.6, 1.5, 3.3), (10.6, 4.2, 1.7, 2.9), (10.1, 1.3, 1.7, 2.3), (9.5, -1.0, 1.6, 1.7), (9.8, -2.8, 1.5, 1.1)];
                // (they are strung, and not stiff: on a table the lower ones lie beside her)
                let cube = |k: &Kit, i: usize| { let (x, y, z, d) = CUBE[i]; let low = if alone(k) { (d * 0.5 - 0.4 - y).max(0.0) } else { 0.0 }; (x + low * 0.75, y + low, z, d) };
                for i in 0..CUBE.len() {
                    let (x, y, z, side) = cube(k, i);
                    let w = [HEAD, W::one(l1), W::one(l1), W::mix(l1, l2, 0.5), W::one(l2), W::one(l2)][i];
                    // (one colour to a cube, as it would have been)
                    let g = [204u8, 255, 224, 255, 214, 255][i];
                    k.b.block(k.head(s * x, y, z), Vec3::splat(side * hk), Quat::IDENTITY, Vec2::ONE, dyed(2.0 + 1.3 * i as f32), (0.45, 0.45, 0.45), [g, g, g, 255], &|_| w);
                    if (1..4).contains(&i) {
                        // (and a light in the joints)
                        let (x1, y1, z1, s1) = cube(k, i + 1);
                        let c = k.head(s * (x + x1) * 0.5, (y - side * 0.5 + y1 + s1 * 0.5) * 0.5, (z + z1) * 0.5);
                        k.plate(c, Vec3::new(1.3, 0.5, 1.3) * hk, Quat::IDENTITY, Dab::Glow, w);
                    }
                }
                k.plate(k.head(s * 7.2, 9.8, 1.6), Vec3::new(0.9, 1.7, 1.7) * hk, Quat::IDENTITY, Dab::Own, HEAD);
            }
        }
        Seat::Torso => {
            if !k.clad.chest {
                let (c, n) = skin(k, 0.0, 2.3);
                let up = (skin(k, 0.0, 1.6).0 - skin(k, 0.0, 3.0).0).normalize_or(Vec3::Y);
                k.stencil("P1", c + n * 0.06 * u, Vec3::NEG_X, up, 2.0 * u, Dab::Own, CHEST);
                for (s, r) in [("GAME", 3.0f32), ("OVER", 4.5)] {
                    let (c, n) = skin(k, 6.0, r);
                    k.stencil(s, c + n * 0.06 * u, Vec3::X, Vec3::Y, 1.0 * u, Dab::Glow, CHEST);
                }
            }
            if !k.clad.hips && !k.clad.skirt && kept(k, 2) {
                // on her hip, where a purse would hang: a coin box, and what a game costs
                let (c, n) = skin(k, 2.25, 14.7);
                let q = facing(Vec3::Y, Vec3::new(n.x, 0.0, n.z));
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.block(at(0.0, 0.0, 0.10), Vec3::new(3.5, 2.9, 0.42) * u, q, 0.14 * u, Dab::Black, PELVIS);
                for (x, y, w, h) in [(0.0f32, 1.32f32, 3.3f32, 0.13f32), (0.0, -1.32, 3.3, 0.13), (1.60, 0.0, 0.13, 2.7), (-1.60, 0.0, 0.13, 2.7)] {
                    k.plate(at(x, y, 0.30), Vec3::new(w, h, 0.10) * u, q, Dab::Glow, PELVIS);
                }
                k.plate(at(-0.7, 0.10, 0.34), Vec3::new(0.24, 1.4, 0.06) * u, q, Dab::Own, PELVIS);
                k.stencil("1", at(0.72, 0.38, 0.33), q * Vec3::NEG_X, q * Vec3::Y, 0.80 * u, Dab::Own, PELVIS);
                k.stencil("COIN", at(0.72, -0.62, 0.33), q * Vec3::NEG_X, q * Vec3::Y, 0.50 * u, Dab::Glow, PELVIS);
            }
        }
        Seat::ArmL | Seat::ArmR if !k.clad.chest && k.clad.sleeve == 0 => {
            let [_, up, ..] = B::arm(k.side());
            let (l, side, w) = (k.arm(), k.side(), W::one(up));
            let c = l.shoulder + Vec3::new(side * 0.10, 1.16, 0.0) * u;
            if k.l.seat == Seat::ArmL {
                // eight ways, and people cannot leave it alone
                k.hub(c, Vec3::Y, 1.12 * u, 0.46 * u, 8, Dab::Black, Dab::Black, w);
                k.hub(c + Vec3::Y * 0.26 * u, Vec3::Y, 0.62 * u, 0.26 * u, 8, Dab::Rubber, Dab::Rubber, w);
                let t = c + Vec3::new(side * 0.34, 1.75, -0.2) * u;
                k.rod(c, t, 0.15 * u, Dab::Joint, w);
                k.ball(t, Vec3::splat(0.60 * u), Dab::Trim, w);
            } else {
                k.block(c + Vec3::Y * 0.02 * u, Vec3::new(2.0, 0.42, 2.5) * u, rz(-side * 9.0), 0.12 * u, Dab::Black, w);
                for (x, z, d) in [(0.36f32, -0.62f32, Dab::Trim), (-0.40, -0.10, Dab::Glow), (0.36, 0.48, Dab::Own)] {
                    k.hub(c + Vec3::new(x * side, 0.30 - 0.12 * x, z) * u, Vec3::Y, 0.36 * u, 0.30 * u, 8, d, d, w);
                }
            }
        }
        Seat::LegL | Seat::LegR if !k.clad.shoes => {
            // the light in the sole
            let l = k.leg();
            let [_, _, ft, _] = l.bones;
            let c = Vec3::new(k.s.leg(k.side(), 25.0).cx, l.sole + 0.62 * u, -1.5 * u);
            k.plate(c, Vec3::new(l.wide * 0.93, 0.26 * u, l.foot * 0.74), Quat::IDENTITY, Dab::Glow, W::one(ft));
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 12: hotel detective

pub static MARLOWE_CUTS: Cuts = Cuts {
    ribs: &[&[(0.42, 5.4), (0.42, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(5.0, 3.4), (6.0, 4.4), (7.0, 3.4)], &[(6.0, 4.4), (6.0, 9.7)]],
    hips: &[&[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-3.0, 3.4), (-3.0, 8.6)]],
    leg: &[&[(3.0, 1.4), (3.0, 11.3)], &[(3.0, 13.6), (3.0, 24.2)], &[(-3.0, 1.4), (-3.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.10, dab: Dab::SecondDark,
};
/// Where her collar opens.
const REVERS: &[(f32, f32)] = &[(1.3, 0.6), (0.86, 3.0), (0.2, 5.6), (0.0, 5.9)];
pub fn marlowe_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    let brown = of(q.t.second);
    // twill, or the best that a spray gun can do
    let weave = |i: Ink| if ((a.x * 2.0).floor() as i32 + (y * 2.0).floor() as i32).rem_euclid(4) == 0 { i.lit(-0.55) } else { i };
    match a.part {
        Part::Torso if y < 9.9 => if a.face == 0 && y < under(REVERS, x) { if x < 0.9 + y * 0.06 { Ink::new(q.t.trim.mix(Rgb::hex(0x7A2A2A), 0.55), Stuff::Cloth).lit(if (y * 2.0) as i32 % 4 == 0 { 0.9 } else { 0.0 }) } else { hx(0xD8CEB8) } } else { weave(i) },
        Part::Torso => brown.lit(-0.6),
        Part::Leg(_) => sheen(a, brown.lit(-0.4), 0.3),
        Part::Arm(_) => if (16.0..17.4).contains(&y) { brown } else { weave(i) },
        _ => i,
    }
}
pub fn marlowe(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso => {
            if !k.clad.hips && !k.clad.skirt && kept(k, 1) {
                // it was cast from a coat that the manager had left behind
                skirt(k, (0.10, 5.92), 12.6, 6.4, 0.16, 0.12, [Dab::Shell, Dab::Second], None);
                skirt(k, (-5.92, 0.42), 12.6, 6.6, 0.17, 0.24, [Dab::Shell, Dab::Second], None);
            }
            if k.clad.chest {
                return;
            }
            piping(k, REVERS, 0.16, Dab::SecondDark, 0.02);
            // lapels
            for s in [1.0f32, -1.0] {
                let p = |k: &Kit, c: f32, r: f32| { let (p, n) = skin(k, -s * c, r); p + n * 0.13 * u };
                let v = [(p(k, 1.05, 1.2), 0.20 * u), (p(k, 1.30, 2.3), 0.92 * u), (p(k, 0.92, 3.6), 0.80 * u), (p(k, 0.48, 4.8), 0.46 * u), (p(k, 0.22, 5.8), 0.10 * u)];
                flap(k, &v, Vec3::new(0.0, 0.1, -1.0), 0.16 * u, [Dab::Shell, Dab::Second], &|_| CHEST);
            }
            for (x, r) in [(1.42f32, 6.7f32), (-0.75, 6.7), (1.36, 8.6), (-0.70, 8.6)] {
                let c = front(k, x, r, 0.03);
                k.hub(c, Vec3::new(0.0, -0.2, -1.0), 0.30 * u, 0.22 * u, 8, Dab::Second, Dab::Second, CHEST);
            }
            // turned up, indoors and out
            if kept(k, 2) {
                let r = k.s.neck_r;
                let c = throat(k, 0.0);
                ruff(k, c, (0.62, TAU - 0.62), 12, [r * 1.42, r * 1.46, -0.30 * u], &|t| { let e = (t * 2.0 - 1.0).abs(); [r * 1.72 + 0.35 * u * e, r * 1.86 + 0.75 * u * e, (2.35 + 0.35 * e * e) * u] }, 0.20 * u, [Dab::Shell, Dab::Second], CHEST);
            }
            // a belt, knotted and not buckled
            let q = cut(k.s.torso(11.2), 11.2);
            k.band(&q, 0.10 * u, 1.45 * u, Dab::Second, W::one(B::Spine));
            let c = Vec3::new(-1.0 * u, q.y, -q.hf - 0.34 * u);
            k.block(c, Vec3::new(1.1, 1.3, 0.62) * u, rz(10.0), 0.18 * u, Dab::Second, W::one(B::Spine));
            for (x, l) in [(0.55f32, 3.4f32), (-0.5, 2.6)] {
                flap(k, &[(c, 0.34 * u), (c + Vec3::new(-x, -l * 0.5, -0.30) * u, 0.42 * u), (c + Vec3::new(-x * 1.5, -l, -0.42) * u, 0.42 * u)], Vec3::NEG_Z, 0.12 * u, [Dab::Second, Dab::SecondDark], &|i| if i == 0 { W::one(B::Spine) } else { PELVIS });
            }
        }
        Seat::Head if !k.clad.face => {
            let hk = k.hk();
            let v = {
                use super::fem_face as f;
                let (cx, cy, r) = f::eye_at(&super::fem_look::MARLOWE, 1);
                // a barrel, and what is painted at that place on her face is what is in the end of it
                let (a, b) = (f::spot(k, cx, cy, -0.4), f::spot(k, cx, cy, 1.30));
                k.cone(b, a, (r * 0.25 + 0.30) * hk, (r * 0.25 + 0.52) * hk, 12, Dab::Black, Dab::Black, HEAD);
                let m = f::spot(k, cx, cy, 0.62);
                k.collar(m, Vec3::Z, (r * 0.25 + 0.56) * hk, 0.34 * hk, Dab::JointDark, HEAD);
                f::port(k, (cx, cy), r * 0.98, 1.36, 0.3);
                (a, b)
            };
            // the arm it swings on, and a screw to stop it
            let p = k.head(-6.8, 8.6, -4.2);
            k.plate((p + v.0) * 0.5 + Vec3::NEG_Z * 0.35 * hk, Vec3::new((p - v.0).length(), 0.70 * hk, 0.34 * hk), Quat::from_rotation_arc(Vec3::NEG_X, (p - v.0).normalize_or(Vec3::NEG_X)), Dab::JointDark, HEAD);
            k.hub(p, Vec3::X, 0.62 * hk, 0.9 * hk, 8, Dab::Joint, Dab::JointDark, HEAD);
            if !k.clad.hat && kept(k, 3) {
                // for corridors
                let c = k.head(7.9, 10.6, -3.0);
                let o = Vec3::new(0.24, 0.10, -1.0).normalize();
                k.cone(c + o * 1.15 * hk, c, 2.0 * hk, 0.62 * hk, 12, Dab::Joint, Dab::JointDark, HEAD);
                k.hub(c + o * 1.10 * hk, o, 1.72 * hk, 0.14 * hk, 12, Dab::ShellLight, Dab::ShellLight, HEAD);
                k.ball(c + o * 1.25 * hk, Vec3::splat(0.52 * hk), Dab::Glass, HEAD);
                k.hub(c - o * 0.5 * hk, o, 0.70 * hk, 1.2 * hk, 8, Dab::Black, Dab::Black, HEAD);
            }
        }
        Seat::ArmL | Seat::ArmR if k.clad.sleeve < 16 => {
            let [_, _, fo, ..] = B::arm(k.side());
            let q = arm_cut(k.s.arm(k.side(), 16.7), 16.7);
            k.band(&q, 0.12 * u, 0.62 * u, Dab::Second, W::one(fo));
            let c = beside(k, 16.7, 0.4, 0.16);
            k.plate(c, Vec3::new(0.16, 0.95, 0.75) * u, Quat::IDENTITY, Dab::Joint, W::one(fo));
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 13: pool and boats

pub static CALYPSO_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 9.7)], &[(2.4, 2.2), (1.9, 5.6), (1.6, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(5.0, 1.2), (5.3, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(1.6, 12.4), (1.9, 15.2), (2.2, 18.2)], &[(5.3, 12.4), (4.8, 15.2), (4.0, 18.0)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(3.0, 10.6), (3.0, 18.4)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(3.0, 13.6), (3.0, 24.2)]],
    wide: 0.15, dab: Dab::Trim,
};
pub fn calypso_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    let green = of(q.t.second);
    // two colours, and a white line everywhere between them
    let within = |a: &[(f32, f32)], b: &[(f32, f32)]| x > beyond(a, y) && x < beyond(b, y);
    let i = match a.part {
        Part::Torso if y < 9.9 => if within(CALYPSO_CUTS.ribs[1], CALYPSO_CUTS.ribs[3]) { green } else { i },
        Part::Torso => if within(CALYPSO_CUTS.hips[0], CALYPSO_CUTS.hips[1]) { green } else { i },
        Part::Leg(_) => if a.fore().abs() < 2.4 && y < 11.8 { green } else if y > 20.4 { green } else { i },
        Part::Arm(_) => if (5.0..6.4).contains(&y) { of(q.t.trim) } else if y > 15.4 { green } else { i },
        _ => i,
    };
    // it dries on her every evening, and nobody rinses it off
    let salt = match a.part { Part::Leg(_) => (1.0 - (y - 12.0).abs() / 2.2).max(1.0 - (24.6 - y) / 3.0), Part::Torso => (1.0 - (y - 9.2).abs() / 1.6).max(1.0 - (y - 13.0).abs() / 1.4).max(1.0 - (19.8 - y) / 2.0), Part::Arm(_) => (1.0 - (y - 9.5).abs() / 1.8).max(1.0 - (19.0 - y) / 2.2), _ => 0.0 };
    if salt > 0.0 && blots(q, a, 1.8, 1.4, 0x5A) < 0.13 + 0.32 * salt { return Ink { c: i.c.mix(Rgb::hex(0xF0F2EA), 0.62), ..i } }
    sheen(a, i, 1.0)
}
/// What is behind the glass: how much of the sea there is in her goes by how long she has been at it.
pub fn calypso_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Torso || x >= 24 || y >= 24 {
        return None;
    }
    let old = shell::age(q.l);
    let level = 19.0 - 3.6 * old + if (x / 5) % 2 == 0 { 0.0 } else { 1.0 };
    let (fx, fy) = (x as f32, y as f32);
    let h = |k: i64| hash01(q.seed ^ 0x5EA, &[x as i64 / 2, y as i64 / 2, k]);
    let glare = (x - y + 4).rem_euclid(24) < 2 && y < 12;
    Some(if fy > level + 1.0 {
        let deep = (fy - level) / 20.0;
        let weed = old > 2.4 && (fx - 7.0 - (fy * 0.5).sin() * 1.6).abs() < 1.0 || old > 1.4 && (fx - 17.0 + (fy * 0.6).sin()).abs() < 0.8 && fy > 12.0;
        if weed { hx(0x2E4A22) } else if h(1) < 0.05 { hx(0xC8F4E4) } else { Ink::new(Rgb::hex(0x3AA898).mix(Rgb::hex(0x123E4A), 0.2 + deep), Stuff::Glass) }
    } else if fy > level {
        hx(0xD8FAEE).lit(0.6)
    } else if glare { hx(0x9FC0CC) } else { Ink::new(Rgb::hex(0x16262E), Stuff::Glass).lit(if y < 3 { 1.0 } else { 0.0 }) })
}
pub fn calypso(k: &mut Kit) {
    let u = k.k;
    // what has settled on her, and means to stay
    let old = shell::age(&k.l);
    if old > 1.4 && k.seat != Seat::Head {
        let n = (2.0 + (old - 1.4) * 2.3) as i64;
        let seed = k.l.seed as u64;
        for i in 0..n {
            let h = |j: i64| hash01(seed ^ 0xBA6, &[i, j]);
            let (c, o, w) = match k.seat {
                Seat::Torso => { if k.clad.hips { continue } let (c, n) = skin(k, h(1) * 11.0, 14.6 + 3.4 * h(2)); (c, n, PELVIS) }
                Seat::ArmL | Seat::ArmR => { if k.clad.sleeve > 8 { continue } let r = 12.0 + 6.0 * h(1); let side = k.side(); (beside(k, r, (h(2) - 0.5) * 1.6, 0.0), Vec3::X * side, k.w_arm(r)) }
                _ => { if k.clad.legs > 8 { continue } let r = 14.0 + 9.6 * h(1); let side = k.side(); (beside(k, r, (h(2) - 0.5) * 1.8, 0.0), Vec3::X * side, k.w_leg(r)) }
            };
            for j in 0..2 + (h(4) < 0.4) as i64 {
                let t = j as f32 / 3.0 * TAU + h(5) * 6.0;
                let s = (0.55 + 0.6 * h(6 + j)) * u;
                let p = c + along(o) * Vec3::new(t.sin(), 0.0, t.cos()) * 0.42 * u;
                k.cone(p + o * 0.38 * s, p - o * 0.05 * s, 0.24 * s, 0.50 * s, 6, Dab::Own, Dab::Black, w);
            }
        }
    }
    match k.seat {
        Seat::Torso if !k.clad.chest => {
            // the window in her side
            let (c, n) = skin(k, 1.16, 7.3);
            let q = facing(Vec3::Y, n);
            k.hub(c + n * 0.10 * u, n, 1.52 * u, 0.44 * u, 14, Dab::Joint, Dab::Joint, CHEST);
            let o = c + n * 0.35 * u;
            card(k, o, q * Vec3::NEG_X, q * Vec3::Y, (2.0 * u, 2.0 * u), [0.0, 0.0, 12.0, 12.0], CHEST);
            let v: Vec<Vec3> = (0..10).map(|i| { let t = i as f32 / 10.0 * TAU; o + q * Vec3::new(t.sin(), t.cos(), 0.0) * 1.22 * u }).collect();
            rail(k, &v, 0.20 * u, Dab::Joint, CHEST, true);
            for i in 0..6 {
                let t = (i as f32 + 0.5) / 6.0 * TAU;
                k.bolt(o + q * Vec3::new(t.sin(), t.cos(), 0.0) * 1.28 * u + n * 0.12 * u, n, 0.17 * u, Dab::JointDark, CHEST);
            }
            if kept(k, 1) {
                // a whistle: three blasts, and then somebody has to swim
                for s in [1.0f32, -1.0] {
                    groove(k, Part::Torso, &[(s * 2.0, 0.7), (s * 0.7, 2.6), (0.0, 4.4)], 0.14 * u, Dab::Rubber, &|q, r| { let q = cut(q, r); crate::body::shape::Sec { hf: q.hf + 0.05 * u, hw: q.hw + 0.05 * u, ..q } });
                }
                let c = front(k, 0.0, 4.9, 0.36);
                k.hub(c, Vec3::X, 0.36 * u, 0.50 * u, 8, Dab::Trim, Dab::Trim, CHEST);
                k.block(c + Vec3::new(0.0, 0.26, -0.42) * u, Vec3::new(0.42, 0.26, 0.90) * u, rx(-14.0), 0.06 * u, Dab::Trim, CHEST);
            }
            if !k.clad.hips && !k.clad.skirt && kept(k, 2) {
                // twenty metres, coiled, on a cleat
                let (c, n) = skin(k, -4.6, 14.4);
                let q = facing(Vec3::Y, n);
                for (r, z) in [(1.30f32, 0.35f32), (1.12, 0.62), (1.36, 0.86)] {
                    let v: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0 * TAU; c + q * Vec3::new(t.sin() * r * 0.82, t.cos() * r * 1.12 - 0.7, -z) * u }).collect();
                    k.hose(&v, 0.17 * u, Dab::Trim, &|_| PELVIS);
                }
                k.block(c + q * Vec3::new(0.0, 0.62, -0.75) * u, Vec3::new(1.7, 0.36, 0.36) * u, q, 0.10 * u, Dab::Joint, PELVIS);
                k.hub(c + n * 0.3 * u + Vec3::Y * 0.55 * u, n, 0.30 * u, 0.9 * u, 8, Dab::Joint, Dab::Joint, PELVIS);
            }
        }
        Seat::ArmL | Seat::ArmR | Seat::LegL | Seat::LegR => {
            // fins: along the back of the forearm, and the back of the calf
            let side = k.side();
            let arm = k.seat.arm();
            if arm && k.clad.sleeve > 10 || !arm && (k.clad.legs > 13 || k.clad.skirt) || !kept(k, 3) {
                return;
            }
            let rows: &[(f32, f32, f32)] = if arm { &[(11.0, 0.10, 0.0), (12.8, 0.52, 0.42), (15.0, 0.95, 0.92), (17.0, 1.25, 1.42), (18.1, 1.10, 2.05), (18.6, 0.34, 2.80)] } else { &[(15.0, 0.10, 0.0), (17.0, 0.62, 0.50), (19.4, 1.15, 1.10), (21.6, 1.55, 1.80), (22.8, 1.30, 2.60), (23.4, 0.36, 3.50)] };
            let sec = |k: &Kit, r: f32| if arm { arm_cut(k.s.arm(side, r), r) } else { leg_cut(k.s.leg(side, r), r) };
            let mid = sec(k, rows[2].0);
            let c = Vec3::new(mid.cx, mid.y, 0.0);
            let v: Vec<[f32; 5]> = rows.iter().map(|(r, hz, z)| { let q = sec(k, *r); [q.y - c.y, 0.10 * u + 0.03 * u * hz, hz * u, 0.0, q.hb - 0.25 * u + z * u] }).collect();
            let b = if arm { B::arm(side)[2] } else { B::leg(side)[1] };
            k.hull(c, Quat::IDENTITY, &v, 0.3, Dab::Second, &|_| W::one(b));
            // ribbed, so that it does not flap
            for (i, g) in rows.windows(2).enumerate().skip(1) {
                let (q, p) = (sec(k, g[0].0), sec(k, g[1].0));
                let a = Vec3::new(q.cx, q.y, q.hb - 0.2 * u);
                let e = Vec3::new(p.cx, p.y - 0.1 * u, p.hb - 0.25 * u + (g[1].2 + g[1].1 * 0.94) * u);
                if i < 5 { k.rod(a, e, 0.13 * u, Dab::SecondDark, W::one(b)) }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 14: florist

pub static DAHLIA_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 9.7)], &[(2.5, 3.0), (1.5, 5.2), (0.9, 7.4), (0.8, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(0.8, 12.4), (1.2, 14.6), (2.2, 16.6), (3.0, 17.6)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.12, dab: Dab::ShellDark,
};
pub fn dahlia_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let y = a.y;
    let (px, py) = ((a.x * 2.0 + 100.0).floor() as i32, (y * 2.0).floor() as i32);
    // (a leaf, very faint, wherever the brush was wiped)
    let i = if blots(q, a, 1.6, 2.6, 0xF11) > 0.70 { i.lit(1.3) } else { i };
    // it is in every joint of her, and she has given up
    let soil = match a.part { Part::Leg(_) => (1.0 - (y - 13.6).abs() / 2.4).max(1.0 - (24.8 - y) / 2.4), Part::Arm(_) => ((y - 14.0) / 5.0).max(1.0 - (y - 9.6).abs() / 1.2), Part::Torso => (1.0 - (y - 9.6).abs() / 0.9).max(1.0 - (y - 12.6).abs() / 0.9), _ => 0.0 };
    if soil > 0.0 && blots(q, a, 1.9, 1.5, 0x50) < 0.10 + 0.46 * soil { return Ink::new(Rgb::hex(0x4A3423).lerp(Rgb::hex(0x6A4C34), hash01(q.seed, &[px as i64, py as i64])), Stuff::Cloth) }
    sheen(a, i, 0.9)
}
/// Painted by somebody who used to do pots: with a full brush, wherever there was room for one.
const BLOOM: [&[&[u8; 9]]; 3] = [
    &[b"...pp....", b".pppppp..", b".ppyypp..", b"..pyyp...", b".pppppp..", b"..pp.pp..", b"....s....", b".ll.s.ll.", b"..llsll..", b"....s...."],
    &[b".p.p.p...", b".pppppp..", b".pqppqp..", b"..pppp...", b"...pp....", b"...s.....", b".l.s..l..", b".lls.ll..", b"..lsl....", b"...s....."],
    &[b".pp......", b"pyyp..l..", b"pyyp.ll..", b".pps.l...", b"...ss....", b".ll.s.pp.", b"..llspyyp", b"....spyyp", b"....s.pp.", b"...s....."],
];
fn bloom(k: &mut Kit, c: Vec3, right: Vec3, up: Vec3, which: usize, main: Dab, w: W) {
    let m = BLOOM[which % 3];
    let px = 0.215 * k.k;
    k.cutout(c, right, up, px, (9, m.len() as i32), &|x, y| match m[y as usize][x as usize] { b'p' => Some(main), b'q' => Some(Dab::ShellDark), b'y' => Some(Dab::Joint), b'l' => Some(Dab::Own), b's' => Some(Dab::Own), _ => None }, w);
}
pub fn dahlia(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso => {
            for (i, (c, r, n, d)) in [(0.52f32, 2.5f32, 0usize, Dab::Second), (-0.56, 3.1, 1, Dab::Trim), (2.7, 5.6, 2, Dab::Second), (-0.50, 8.0, 2, Dab::Second), (0.62, 8.2, 1, Dab::Trim), (0.52, 14.4, 0, Dab::Second), (-0.60, 14.0, 1, Dab::Trim), (-2.6, 15.4, 2, Dab::Second), (5.3, 3.6, 0, Dab::Second), (-5.5, 7.0, 1, Dab::Trim), (5.4, 14.8, 2, Dab::Second)].into_iter().enumerate() {
                let hid = if r < 10.0 { k.clad.chest } else { k.clad.hips || k.clad.skirt };
                if hid || !kept(k, 40 + i as i64) {
                    continue;
                }
                let (p, o) = skin(k, c, r);
                let up = (skin(k, c, r - 0.4).0 - skin(k, c, r + 0.4).0).normalize_or(Vec3::Y);
                bloom(k, p + o * 0.10 * u, up.cross(o), up, n, d, if r < 10.0 { CHEST } else { PELVIS });
            }
        }
        // they climb up one arm, and up the other leg
        Seat::ArmL | Seat::ArmR | Seat::LegL | Seat::LegR => {
            let (side, arm) = (k.side(), k.seat.arm());
            let hid = if arm { k.clad.sleeve > 0 } else { k.clad.legs > 0 || k.clad.skirt };
            if hid || arm != (k.l.seat.side() < 0.0) {
                return;
            }
            let at: &[(f32, f32, usize, Dab)] = if arm { &[(5.6, 0.1, 0, Dab::Second), (12.0, 0.0, 1, Dab::Trim), (15.6, 0.0, 2, Dab::Second)] } else { &[(6.0, 0.3, 1, Dab::Trim), (9.0, -0.2, 0, Dab::Second), (15.6, 0.0, 2, Dab::Second), (18.6, 0.1, 1, Dab::Trim)] };
            for (i, (r, f, n, d)) in at.iter().enumerate() {
                if kept(k, 60 + i as i64) {
                    let w = if arm { k.w_arm(*r) } else { k.w_leg(*r) };
                    let c = beside(k, *r, *f, 0.10);
                    let up = (beside(k, r - 0.5, *f, 0.0) - beside(k, r + 0.5, *f, 0.0)).normalize_or(Vec3::Y);
                    bloom(k, c, reads(side), up, *n, *d, w);
                }
            }
        }
        _ => {}
    }
    match k.seat {
        Seat::Head if k.l.grade > 0 => {
            // the flower: seen from behind it is whole; from in front, she is what is in the middle of it
            let hk = k.hk();
            // z, how far out they are rooted, how many, how long, how wide, how far they lean back, and the first of them
            const RING: [(f32, f32, usize, f32, f32, f32, f32); 9] = [(-5.0, 5.9, 15, 2.5, 2.3, -0.55, 0.5), (-3.8, 6.3, 16, 3.4, 2.7, -0.06, 0.0), (-2.0, 6.5, 16, 3.7, 2.9, 0.46, 0.5), (0.0, 6.6, 16, 3.7, 2.9, 0.86, 0.0), (2.2, 6.3, 16, 3.6, 2.9, 1.10, 0.5), (4.3, 5.5, 14, 3.3, 2.7, 1.40, 0.0), (6.0, 4.2, 12, 2.9, 2.4, 1.90, 0.5), (7.1, 2.7, 9, 2.4, 2.0, 2.9, 0.0), (7.8, 1.2, 6, 1.9, 1.6, 5.0, 0.5)];
            let from = k.b.v.len();
            let keep = match k.l.grade { 0 | 1 => 0.22, 2 => 0.62, _ => 1.0 };
            for (n, (z, r, count, long, wide, back, first)) in RING.into_iter().enumerate() {
                for i in 0..count {
                    let t = (i as f32 + first) / count as f32 * TAU;
                    // (none under her chin)
                    let open = match n { 0 => t.cos() > 0.10, 1 => t.cos() > -0.16, 2 => t.cos() > -0.30, 3 => t.cos() > -0.42, 4 => t.cos() > -0.60, _ => true };
                    let h = |j: i64| hash01(k.l.seed as u64 ^ 0xDA41, &[n as i64, i as i64, j]);
                    if !open || h(1) > keep || k.clad.hat && t.cos() > 0.2 && n < 6 {
                        continue;
                    }
                    // (with nothing left for it to stand in, it is stuck in the seams)
                    let (r, z) = if k.l.grade < 2 { (r * 0.86, z * 0.86) } else { (r, z) };
                    let c = k.head(t.sin() * r, 7.8 + t.cos() * r * 0.92, z);
                    let o = Vec3::new(t.sin(), t.cos() + 0.06, back * (0.92 + 0.16 * h(2))).normalize();
                    let up = Vec3::new(-t.sin() * back, -t.cos() * back, 1.0) * if n < 3 { -1.0 } else { 1.0 };
                    let g = 0.92 + 0.16 * h(3);
                    let light = [236.0f32, 255.0, 240.0, 255.0, 238.0, 252.0, 236.0, 220.0, 196.0][n] * g.min(1.0);
                    petal(k, c, o, up, long * (0.94 + 0.14 * h(4)) * hk, wide * hk, 0.20, dyed(1.0 + 3.0 * h(5)) + Vec2::new(h(6) * 24.0, 0.0), [(light * 0.52) as u8, light as u8], HEAD);
                }
            }
            if k.clad.hat { press(k, from) }
        }
        Seat::Torso => {
            if !k.clad.chest && kept(k, 1) {
                // a seedling. It is not a dahlia; she does not know what it is yet
                let g = k.dab(Dab::Own);
                let a = Vec3::new(-k.s.torso(1.6).hw * 0.96, k.s.torso(0.9).y, 0.3 * u);
                let v = [a, a + Vec3::new(-0.2, 0.9, 0.1) * u, a + Vec3::new(0.2, 1.8, -0.2) * u, a + Vec3::new(-0.1, 2.7, -0.4) * u];
                k.hose(&v, 0.11 * u, Dab::Own, &|_| CHEST);
                for (p, d, l) in [(v[2], Vec3::new(1.0, 0.5, -0.4), 1.5f32), (v[2], Vec3::new(-1.0, 0.6, 0.2), 1.3), (v[3], Vec3::new(-0.7, 0.8, -0.7), 1.2), (v[3], Vec3::new(0.6, 1.0, 0.5), 1.0)] {
                    petal(k, p, d, Vec3::Y, l * u, 0.80 * u, 0.16, g, [170, 255], CHEST);
                }
            }
            if !k.clad.hips && !k.clad.skirt && kept(k, 2) {
                // and her secateurs
                let (c, n) = skin(k, -4.7, 14.2);
                let q = facing(Vec3::new(0.12, 1.0, 0.0), n);
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.block(at(0.0, -0.8, 0.34), Vec3::new(1.5, 2.6, 0.62) * u, q, 0.18 * u, Dab::Rust, PELVIS);
                for s in [1.0f32, -1.0] {
                    rail(k, &[at(s * 0.12, 0.4, 0.44), at(s * 0.46, 1.3, 0.50), at(s * 0.40, 2.7, 0.50)], 0.16 * u, Dab::Trim, PELVIS, false);
                }
                k.hub(at(0.0, 0.55, 0.46), n, 0.26 * u, 0.42 * u, 8, Dab::Joint, Dab::Joint, PELVIS);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 15: foundry canteen

pub static EMBER_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 5.2)], &[(2.8, 5.2), (1.0, 5.2), (0.0, 5.2)], &[(3.0, 5.2), (3.0, 9.7)], &[(3.2, 5.2), (6.0, 5.2)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(1.0, 12.4), (1.4, 18.4)], &[(3.0, 12.4), (3.0, 17.8)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 5.0), (6.0, 5.0)], &[(-6.0, 14.4), (6.0, 14.4)]],
    leg: &[&[(-6.0, 5.4), (6.0, 5.4)], &[(0.0, 5.4), (0.0, 11.3)], &[(0.0, 13.6), (0.0, 18.0)]],
    wide: 0.14, dab: Dab::Black,
};
pub fn ember_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x, a.y);
    // how hot it has been there: she stands with her front to it, and holds things out
    let n = tile_value(q.seed ^ 0xE3B, (x + 40.0) / 5.2, y / 5.6, 64) - 0.5;
    let face = |b: f32| (1.0 - x.abs() / 14.0) * b;
    let t = match a.part {
        Part::Torso if y < 10.0 => face(0.55) + 0.36 * (1.0 - (y - 9.0).abs() / 6.0) + n * 0.62,
        Part::Torso => face(0.44) + 0.34 * (1.0 - (y - 12.0) / 5.0).max(-0.3) + n * 0.62,
        Part::Arm(_) => 0.02 + 0.058 * (y - 3.0) + n * 0.50 + 0.10 * (a.fore() / 5.0),
        Part::Leg(_) => face(0.50) + 0.24 * (1.0 - (y - 9.0).abs() / 8.0) + n * 0.60,
        Part::Head | Part::Neck => 0.30 + n * 0.8,
        _ => 0.2,
    };
    let i = Ink { c: temper(t), s: Stuff::Metal, ..i };
    // rivets, a hand apart, along every edge
    let edge = match a.part { Part::Torso => (y - 5.75).abs() < 0.26 || (y - 9.25).abs() < 0.26 || (y - 12.75).abs() < 0.26, Part::Arm(_) => (y - 5.75).abs() < 0.26 || (y - 13.75).abs() < 0.26 || (y - 18.25).abs() < 0.26, Part::Leg(_) => (y - 6.25).abs() < 0.26 || (y - 10.75).abs() < 0.26 || (y - 14.25).abs() < 0.26, _ => false };
    if edge && (x * 2.0 + 80.0).floor() as i32 % 4 == 0 { return Ink { c: Rgb::hex(0xD8D4CC), ..i }.lit(1.0) }
    sheen(a, i, 0.8)
}
pub fn ember_tint(y: f32) -> [u8; 3] {
    let t = ((y - 8.0) / 9.6).clamp(0.0, 1.0);
    let (a, b, c) = (Rgb::hex(0xB43A1A), Rgb::hex(0xF07A24), Rgb::hex(0xFFD860));
    let v = if t < 0.5 { a.mix(b, t * 2.0) } else { b.mix(c, t * 2.0 - 1.0) };
    [v.0, v.1, v.2]
}
pub fn ember(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::ArmL | Seat::ArmR if !k.clad.chest && k.clad.sleeve == 0 => {
            // she would not have lasted a week without them
            let [_, up, ..] = B::arm(k.side());
            let l = k.arm();
            let side = k.side();
            for i in 0..7 {
                if !kept(k, 20 + i) {
                    continue;
                }
                let y = 1.62 - 0.56 * i as f32;
                let r = [1.30f32, 1.78, 2.06, 2.16, 2.12, 1.96, 1.70][i as usize];
                k.hub(l.shoulder + Vec3::new(side * 0.10, y, 0.0) * u, Vec3::new(-side * 0.10, 1.0, 0.0), r * u, 0.20 * u, 12, Dab::JointDark, Dab::Joint, W::one(up));
            }
        }
        Seat::Torso => {
            if !k.clad.chest {
                // tea
                let (c, n) = skin(k, 0.72, 7.6);
                let q = facing(Vec3::Y, Vec3::new(n.x * 0.3, 0.0, -1.0));
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.hub(at(0.0, 0.0, 0.10), q * Vec3::NEG_Z, 0.72 * u, 0.30 * u, 10, Dab::Trim, Dab::Trim, CHEST);
                k.hub(at(0.0, 0.0, 0.62), q * Vec3::NEG_Z, 0.36 * u, 1.1 * u, 8, Dab::Trim, Dab::Trim, CHEST);
                k.cone(at(0.0, 0.20, 1.10), at(0.0, -1.15, 1.22), 0.42 * u, 0.28 * u, 8, Dab::Trim, Dab::Black, CHEST);
                k.rod(at(0.0, 0.2, 1.10), at(0.0, 0.85, 1.04), 0.14 * u, Dab::Joint, CHEST);
                k.block(at(0.0, 0.98, 1.02), Vec3::new(1.5, 0.36, 0.42) * u, q, 0.12 * u, Dab::Own, CHEST);
                // and how much there is
                let (c, n) = skin(k, -0.78, 7.4);
                let q = facing((skin(k, -0.78, 6.4).0 - skin(k, -0.78, 8.4).0).normalize_or(Vec3::Y), n);
                let at = |y: f32, z: f32| c + q * Vec3::new(0.0, y, -z) * u;
                k.hub(at(-0.30, 0.34), q * Vec3::Y, 0.21 * u, 2.2 * u, 8, Dab::Rust, Dab::Rust, CHEST);
                k.hub(at(1.12, 0.34), q * Vec3::Y, 0.21 * u, 0.66 * u, 8, Dab::Glass, Dab::Glass, CHEST);
                for y in [-1.52f32, 1.58] {
                    k.block(at(y, 0.26), Vec3::new(0.78, 0.44, 0.72) * u, q, 0.12 * u, Dab::Trim, CHEST);
                }
                k.stencil("TEA", c + n * 0.06 * u + q * Vec3::new(1.55, 0.5, 0.0) * u, q * Vec3::NEG_X, q * Vec3::Y, 0.62 * u, Dab::Black, CHEST);
            }
            if !k.clad.hips && !k.clad.skirt && kept(k, 1) {
                // six hooks, and somebody has always got the other five
                let (a, b) = (skin(k, 1.0, 13.6), skin(k, 2.3, 13.6));
                rail(k, &[a.0 + a.1 * 0.3 * u, b.0 + b.1 * 0.3 * u], 0.09 * u, Dab::Joint, PELVIS, false);
                for (i, (d, inn)) in [(Dab::Own, Dab::ShellLight), (Dab::ShellLight, Dab::ShellLight)].into_iter().enumerate() {
                    let t = 0.24 + 0.52 * i as f32;
                    let p = a.0.lerp(b.0, t) + a.1.lerp(b.1, t).normalize() * 0.92 * u - Vec3::Y * 1.1 * u;
                    let tilt = Vec3::new(-0.18, 1.0, 0.10).normalize();
                    k.cone(p + tilt * 0.62 * u, p - tilt * 0.62 * u, 0.70 * u, 0.58 * u, 10, d, inn, PELVIS);
                    k.hub(p + tilt * 0.60 * u, tilt, 0.60 * u, 0.12 * u, 10, Dab::Black, Dab::Black, PELVIS);
                    let o = Vec3::new(0.2, 0.0, 1.0).normalize();
                    rail(k, &[p + tilt * 0.40 * u + o * 0.55 * u, p + tilt * 0.36 * u + o * 1.05 * u, p - tilt * 0.26 * u + o * 1.05 * u, p - tilt * 0.36 * u + o * 0.50 * u], 0.10 * u, d, PELVIS, false);
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 16: collects for a chapel

pub static SERAPH_CUTS: Cuts = Cuts {
    // folds, as a mason would cut them
    ribs: &[&[(1.6, 0.9), (1.2, 4.0), (0.70, 6.0), (0.70, 9.7)], &[(2.8, 3.4), (2.0, 6.4), (1.5, 9.7)], &[(3.4, 4.4), (3.1, 9.7)], &[(4.8, 1.2), (5.3, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(0.24, 12.4), (0.30, 19.2)], &[(0.62, 12.4), (0.80, 18.8)], &[(1.1, 12.4), (1.6, 18.3)], &[(1.9, 12.4), (2.6, 17.9)], &[(3.0, 12.4), (3.4, 17.8)], &[(4.2, 12.4), (4.4, 18.2)], &[(5.2, 12.4), (5.2, 18.6)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(1.0, 1.6), (0.6, 8.6)], &[(-0.9, 1.6), (-1.3, 8.6)], &[(2.6, 2.6), (2.2, 8.6)]],
    leg: &[&[(0.0, 1.2), (0.0, 11.3)], &[(1.0, 1.2), (0.9, 11.3)], &[(-1.0, 1.2), (-0.9, 11.3)], &[(2.0, 1.4), (1.8, 11.3)], &[(-2.0, 1.4), (-1.8, 11.3)], &[(3.0, 2.0), (3.0, 11.3)], &[(0.0, 13.6), (0.0, 22.6)], &[(1.2, 13.6), (1.0, 22.6)], &[(-1.2, 13.6), (-1.0, 22.6)], &[(2.4, 13.6), (2.2, 22.6)]],
    wide: 0.13, dab: Dab::SecondDark,
};
pub fn seraph_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x + 60.0, a.y);
    let (lx, ly) = ((x / 3.5).floor(), (y / 3.0 + 0.5 * ((x / 3.5).floor() % 2.0)).floor());
    let leaf = hash01(q.seed ^ 0x1EAF, &[lx as i64, ly as i64]);
    // like any saint in a porch she has been touched for luck, and there the leaf has gone: hands, shoulders, knees, the alms box
    let touch = match a.part {
        Part::Torso => ((1.0 - (a.x.hypot((y - 3.9) * 1.1)) / 3.6).max(0.0) * 0.7).max((1.0 - (y - 16.6).abs() / 3.4).max(0.0) * 0.26 * (a.x.abs() > 5.0) as u8 as f32),
        Part::Arm(_) => ((y - 11.0) / 9.0).max(0.0) * 0.75 + (1.0 - y / 2.6).max(0.0) * 0.34,
        Part::Leg(_) => (1.0 - (y - 13.4).abs() / 3.6).max(0.0) * 0.55 + ((y - 20.0) / 6.0).max(0.0) * 0.40,
        Part::Head => 0.05,
        _ => 0.1,
    };
    let n = blots(q, a, 3.2, 3.0, 0x601D);
    let lim = 0.15 + touch;
    if n < lim { return Ink { c: q.t.second, ..i }.lit((leaf - 0.5) * 0.5) }
    let i = Ink { s: Stuff::Metal, ..i }.lit((leaf - 0.5) * 1.7);
    // the edge of a sheet, where it went over the one before
    if n < lim + 0.05 || (x / 3.5).fract() < 0.15 || ((y / 3.0 + 0.5 * (lx % 2.0)).fract()) < 0.17 { i.lit(1.0) } else { i }
}
pub fn seraph(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head => {
            if !k.clad.hat && kept(k, 1) {
                // for the wavelength that the chapel used to have
                let hk = k.hk();
                let bent = k.l.grade <= 2;
                let at = |k: &Kit, t: f32, r: f32| { let p = k.head(t.sin() * r, 8.8 + t.cos() * r * 0.92, 8.4 - 0.10 * t.cos() * r); if bent { p + Vec3::new(0.4, -0.7, 0.5) * hk * (t.sin() * 1.3).max(0.0) } else { p } };
                const N: usize = 24;
                let v: Vec<Vec3> = (0..N).map(|i| at(k, i as f32 / N as f32 * TAU, 9.0)).collect();
                rail(k, &v, 0.20 * hk, Dab::Trim, HEAD, true);
                let v: Vec<Vec3> = (0..N).map(|i| at(k, i as f32 / N as f32 * TAU, 7.9)).collect();
                rail(k, &v, 0.10 * hk, Dab::Joint, HEAD, true);
                for i in 0..12 {
                    let t = (i as f32 + 0.5) / 12.0 * TAU;
                    let (a, b) = (at(k, t, 7.9), at(k, t, if i % 3 == 1 { 10.6 } else { 9.7 }));
                    k.rod(a, b, 0.11 * hk, Dab::Trim, HEAD);
                }
                for t in [0.0f32, 2.2, -2.2] {
                    let (a, b) = (at(k, t, 7.9), k.head(t.sin() * 4.6, 8.4 + t.cos() * 4.2, 6.2));
                    k.rod(a, b, 0.16 * hk, Dab::Black, HEAD);
                    k.hub(a.lerp(b, 0.35), a - b, 0.42 * hk, 0.6 * hk, 8, Dab::ShellLight, Dab::ShellLight, HEAD);
                }
                let w = [at(k, 2.2, 7.9), k.head(5.4, 0.6, 7.4), k.head(2.4, -0.4, 4.0)];
                k.hose(&w, 0.12 * hk, Dab::Rust, &|_| HEAD);
            }
        }
        Seat::Torso if !k.clad.chest => {
            // pennies, and buttons, and once a note
            let (c, q) = seat(k, 0.0, 2.7, 4.3);
            let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
            k.block(at(0.0, 0.0, 0.10), Vec3::new(2.5, 1.9, 0.30) * u, q, 0.12 * u, Dab::Trim, CHEST);
            k.plate(at(0.0, 0.18, 0.26), Vec3::new(1.55, 0.24, 0.06) * u, q, Dab::Black, CHEST);
            k.stencil("GIVE", at(0.0, -0.48, 0.27), q * Vec3::NEG_X, q * Vec3::Y, 0.42 * u, Dab::SecondDark, CHEST);
            for (x, y) in [(1.0f32, 0.70f32), (-1.0, 0.70), (1.0, -0.70), (-1.0, -0.70)] {
                k.bolt(at(x, y, 0.27), q * Vec3::NEG_Z, 0.11 * u, Dab::JointDark, CHEST);
            }
            // it is emptied on Mondays, by somebody with a key
            let (c, q) = seat(k, 0.0, 6.6, 9.3);
            let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
            let v = [at(-1.35, 1.10, 0.04), at(1.35, 1.10, 0.04), at(1.35, -1.10, 0.04), at(-1.35, -1.10, 0.04)];
            rail(k, &v, 0.075 * u, Dab::SecondDark, CHEST, true);
            for y in [0.62f32, -0.62] {
                k.hub(at(1.42, y, 0.10), q * Vec3::Y, 0.14 * u, 0.50 * u, 6, Dab::Joint, Dab::Joint, CHEST);
            }
            if kept(k, 2) {
                rail(k, &[at(-1.20, 0.02, 0.10), at(-1.20, 0.26, 0.40), at(-1.72, 0.26, 0.40), at(-1.72, 0.02, 0.10)], 0.08 * u, Dab::Joint, CHEST, false);
                k.block(at(-1.46, -0.32, 0.34), Vec3::new(0.86, 0.80, 0.42) * u, q, 0.12 * u, Dab::JointDark, CHEST);
            }
        }
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmL && !k.clad.chest && k.clad.sleeve == 0 => {
            // people stand candles on her. She keeps that shoulder still
            let [_, up, ..] = B::arm(k.side());
            let (l, side, w) = (k.arm(), k.side(), W::one(up));
            let c = l.shoulder + Vec3::new(side * 0.05, 1.10, 0.0) * u;
            k.hub(c, Vec3::Y, 1.10 * u, 0.16 * u, 9, Dab::ShellLight, Dab::Own, w);
            for (x, z, h, lit) in [(0.30f32, -0.42f32, 1.9f32, true), (-0.36, 0.05, 1.25, true), (0.34, 0.55, 0.7, false)] {
                let p = c + Vec3::new(x, 0.0, z) * u;
                k.cone(p + Vec3::Y * h * u, p, 0.26 * u, 0.32 * u, 7, Dab::Own, Dab::Own, w);
                k.cone(p + Vec3::new(0.26, h * 0.94, -0.10) * u, p + Vec3::new(0.30, h * 0.36, -0.12) * u, 0.10 * u, 0.13 * u, 5, Dab::Own, Dab::Own, w);
                k.rod(p + Vec3::Y * h * u, p + Vec3::Y * (h + 0.22) * u, 0.04 * u, Dab::Black, w);
                if lit && k.l.grade > 1 {
                    k.hull(p + Vec3::Y * (h + 0.50) * u, Quat::IDENTITY, &[[0.42 * u, 0.02 * u, 0.02 * u, 0.0, 0.0], [-0.12 * u, 0.15 * u, 0.15 * u, 0.0, 0.0], [-0.34 * u, 0.05 * u, 0.05 * u, 0.0, 0.0]], 0.4, Dab::Glow, &|_| w);
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 17: tram conductor

pub static COBALT_CUTS: Cuts = Cuts {
    ribs: &[&[(3.0, 4.6), (3.0, 9.7)], &[(5.2, 6.0), (6.8, 6.0)], &[(6.0, 6.0), (6.0, 9.7)]],
    hips: &[&[(3.0, 12.4), (3.0, 17.8)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-0.8, 11.2), (0.8, 11.2), (0.8, 15.6), (-0.8, 15.6), (-0.8, 11.2)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(-3.0, 13.6), (-3.0, 24.2)]],
    wide: 0.12, dab: Dab::Black,
};
pub fn cobalt_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let y = a.y;
    let (cream, gold) = (of(q.t.second), of(q.t.trim));
    // blue over cream, a gold line where they meet, and another a hand's breadth inside it: as every car of the corporation is
    let i = match a.part {
        Part::Torso if y < 9.9 => if (7.5..8.0).contains(&y) { gold } else if y > 8.0 { cream } else if (6.5..7.0).contains(&y) { gold.lit(-0.6) } else { i },
        Part::Torso => if y < 13.0 { cream } else if (13.0..13.5).contains(&y) || (17.5..18.0).contains(&y) { gold } else { i },
        Part::Arm(_) => if y > 15.6 { cream } else if (15.0..15.6).contains(&y) || (4.0..4.5).contains(&y) { gold } else { i },
        Part::Leg(_) => if (a.fore().abs() - 1.6).abs() < 0.26 && (2.0..11.0).contains(&y) { gold } else if y > 18.0 { cream } else if (17.4..18.0).contains(&y) { gold } else { i },
        _ => i,
    };
    sheen(a, i, 1.0)
}
/// Where she is going.
pub fn cobalt_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Torso || x >= 52 || y >= 16 {
        return None;
    }
    let s = ["DEPOT", "PARK", "DOCKS", "NIGHT"][(q.l.seed % 4) as usize];
    let n = shell::long(s) * 2;
    let on = written(s, (x - (52 - n) / 2).div_euclid(2), (y - 3).div_euclid(2));
    Some(if on { Ink::new(q.t.glow, Stuff::Lamp) } else if y % 8 == 7 { hx(0x0E0F14) } else { hx(0x1C1E26) })
}
/// What she has in place of a thumb and a finger: it takes out a piece the shape of a star, and leaves the rest of you alone.
pub fn cobalt_punch(k: &mut Kit, wrist: Vec3, long: f32) {
    let [_, _, _, ha, fi, th] = B::arm(k.side());
    let (g, side, fore) = (long / 4.7, k.side(), k.side() * k.made());
    let at = |x: f32, y: f32, z: f32| wrist + Vec3::new(-side * x, -y, -z * fore) * g;
    // the pivot, and the spring that opens it
    k.hub(at(0.05, 1.45, 1.10), Vec3::X, 0.50 * g, 0.86 * g, 10, Dab::JointDark, Dab::Joint, W::one(ha));
    k.coil(at(0.05, 1.8, 0.72), at(0.05, 1.9, 1.5), 0.24 * g, 3.0, 0.09 * g, Dab::Joint, W::one(ha));
    for (z0, z1, z2, w, d) in [(0.70f32, 0.55f32, 0.95f32, W::one(fi), Dab::Joint), (1.55, 1.90, 1.42, W::one(th), Dab::JointDark)] {
        let (a, b, c) = (at(0.05, 1.5, z0), at(0.05, 2.7, z1), at(0.05, 3.9, z2));
        for (p, q, r0, r1) in [(a, b, 0.30f32, 0.26f32), (b, c, 0.28, 0.24)] {
            k.hull((p + q) * 0.5, along(p - q), &[[(p - q).length() * 0.54, 0.34 * g, r0 * g, 0.0, 0.0], [-(p - q).length() * 0.54, 0.32 * g, r1 * g, 0.0, 0.0]], 0.34, d, &|_| w);
        }
        k.block(at(0.05, 4.15, z2 + if z2 < 1.0 { 0.02 } else { -0.02 }), Vec3::new(0.86, 0.72, 0.34) * g, Quat::IDENTITY, 0.10 * g, d, w);
    }
    k.hub(at(0.05, 4.18, 0.78), Vec3::Z, 0.20 * g, 0.40 * g, 6, Dab::Trim, Dab::Black, W::one(fi));
}
pub fn cobalt(k: &mut Kit) {
    let u = k.k;
    if k.seat == Seat::Head && k.l.grade >= 2 {
        tie(k, [0.0, 6.7, 8.8], Vec3::new(0.0, 0.3, 1.0), 1.7, Dab::ShellLight, HEAD);
    }
    if k.seat != Seat::Torso {
        return;
    }
    if !k.clad.chest {
        // the blind: it is wound on by hand, and she cannot see what it says
        let p = |k: &Kit, x: f32, r: f32, z: f32| front(k, x, r, z);
        let (r0, r1) = (1.75f32, 3.65f32);
        let m = |k: &Kit, x: f32, t: f32, z: f32| p(k, x, r0, z).lerp(p(k, x, r1, z), t);
        let v = [m(k, 2.9, 0.0, 0.24), m(k, -2.9, 0.0, 0.24), m(k, -2.9, 1.0, 0.24), m(k, 2.9, 1.0, 0.24)];
        picture(k, v, [0.0, 0.0, 26.0, 8.0], Vec3::NEG_Z, CHEST);
        let up = (v[0] - v[3]).normalize_or(Vec3::Y);
        let q = facing(up, Vec3::NEG_Z);
        for (a, b) in [(v[0], v[1]), (v[3], v[2])] {
            k.block((a + b) * 0.5, Vec3::new((a - b).length() + 0.5 * u, 0.34 * u, 0.56 * u), q, 0.10 * u, Dab::Trim, CHEST);
        }
        for (a, b) in [(v[0], v[3]), (v[1], v[2])] {
            k.block((a + b) * 0.5, Vec3::new(0.34 * u, (a - b).length() + 0.3 * u, 0.56 * u), q, 0.10 * u, Dab::Trim, CHEST);
        }
        k.hub(v[0].lerp(v[3], 0.5) + Vec3::X * 0.42 * u, Vec3::X, 0.34 * u, 0.36 * u, 8, Dab::Joint, Dab::Joint, CHEST);
        // one lamp, in the middle, as they all have
        let (c, n) = skin(k, 0.0, 5.55);
        k.hub(c + n * 0.05 * u, n, 1.16 * u, 0.50 * u, 14, Dab::Trim, Dab::Trim, CHEST);
        k.hub(c + n * 0.28 * u, n, 0.88 * u, 0.20 * u, 12, Dab::Glow, Dab::Glow, CHEST);
        if kept(k, 1) {
            // the pole, tied down: she goes home by the same wire as the last car
            let a = rear(k, 0.0, 2.6, 0.45);
            k.block(a, Vec3::new(2.5, 1.7, 1.0) * u, Quat::IDENTITY, 0.22 * u, Dab::Black, CHEST);
            let b = a + if k.bare[0] { Vec3::new(0.0, 3.4, 1.6) } else { Vec3::new(0.0, 16.8, 5.8) } * u;
            let s = a + Vec3::new(0.0, 0.5, 0.45) * u;
            k.cone(b, s, 0.09 * u, 0.17 * u, 6, Dab::Joint, Dab::Joint, CHEST);
            for x in [0.62f32, -0.62] {
                k.coil(a + Vec3::new(x, 0.3, 0.4) * u, s.lerp(b, 0.16) + Vec3::X * x * 0.35 * u, 0.20 * u, 6.0, 0.08 * u, Dab::Joint, CHEST);
            }
            k.hub(b, Vec3::X, 0.62 * u, 0.32 * u, 10, Dab::Trim, Dab::Trim, CHEST);
            k.hub(b, Vec3::X, 0.40 * u, 0.44 * u, 8, Dab::Black, Dab::Black, CHEST);
        }
    }
    if !k.clad.hips && !k.clad.skirt {
        let (c, n) = skin(k, 0.0, 15.5);
        k.stencil("42", c + n * 0.04 * u + Vec3::new(-0.16, -0.16, 0.0) * u, Vec3::NEG_X, Vec3::Y, 2.3 * u, Dab::Black, PELVIS);
        k.stencil("42", c + n * 0.08 * u, Vec3::NEG_X, Vec3::Y, 2.3 * u, Dab::Trim, PELVIS);
        if kept(k, 2) {
            // pennies, threepences, sixpences, shillings
            let (c, n) = skin(k, 1.72, 14.7);
            let q = facing(Vec3::Y, n);
            let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
            k.block(at(0.0, 0.0, 0.30), Vec3::new(3.0, 2.5, 0.5) * u, q, 0.16 * u, Dab::Own, PELVIS);
            for i in 0..4 {
                let x = -1.02 + 0.68 * i as f32;
                k.hub(at(x, 0.12, 0.72), Vec3::Y, [0.33, 0.28, 0.25, 0.30][i] * u, 2.7 * u, 8, Dab::Joint, Dab::JointDark, PELVIS);
                k.plate(at(x, -1.42, 0.98), Vec3::new(0.34, 0.16, 0.62) * u, q, Dab::JointDark, PELVIS);
            }
        }
    }
}

// ---------------------------------------------------------------- 18: cleans offices at night

pub static NYX_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(1.0, 12.4), (1.8, 16.4), (3.0, 17.6)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-0.7, 10.8), (0.7, 10.8), (0.7, 13.6), (-0.7, 13.6), (-0.7, 10.8)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)], &[(3.0, 13.6), (3.0, 24.2)]],
    wide: 0.12, dab: Dab::Black,
};
pub fn nyx_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (x, y) = (a.x.abs(), a.y);
    let dark = of(q.t.second);
    // a strip that throws back whatever is thrown at it: by day it is only grey
    let strip = |c: f32, along: f32| {
        let d = (c * 2.0).floor() as i32;
        if d.rem_euclid(4) == 0 || d.rem_euclid(4) == 3 { Ink::new(Rgb::hex(0xC8B848), Stuff::Cloth) } else { Ink::new(q.t.trim, Stuff::Cloth).lit(if (along * 2.0).floor() as i32 % 2 == 0 { 0.9 } else { -0.3 }) }
    };
    let i = match a.part {
        // braces, and a belt; and round each arm and leg
        Part::Torso if y < 9.9 && a.face != 1 && a.face != 3 && { let c = if a.face == 0 { x } else { a.b.abs() }; (3.0..5.0).contains(&c) } => { let c = if a.face == 0 { x } else { a.b.abs() }; strip(c - 3.0, y) }
        Part::Torso if (13.0..15.0).contains(&y) => strip(y - 13.0, a.x + 40.0),
        Part::Torso if y > 9.9 => i,
        Part::Arm(_) if (6.0..8.0).contains(&y) => strip(y - 6.0, a.x + 40.0),
        Part::Arm(_) if y > 9.5 => dark,
        Part::Leg(_) if (16.0..18.0).contains(&y) => strip(y - 16.0, a.x + 40.0),
        Part::Leg(_) if y > 12.0 => dark,
        _ => i,
    };
    // from being leant against things while nobody was there
    let rub = match a.part { Part::Torso if a.face == 2 => (1.0 - (y - 2.0).abs() / 2.6).max(1.0 - (y - 17.0).abs() / 2.0), Part::Leg(_) => 1.0 - (y - 14.0).abs() / 2.0, _ => 0.0 };
    if rub > 0.0 && blots(q, a, 3.0, 1.0, 0x9) < 0.20 + 0.22 * rub { return i.lit(1.3) }
    sheen(a, i, 0.35)
}
pub fn nyx(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if k.l.grade >= 2 => tie(k, [-6.7, 0.2, 0.9], Vec3::new(0.28, 0.55, 1.0), 1.75, Dab::Own, W::mix(B::Head, B::LockL2, 0.6)),
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmR && !k.clad.gloves => {
            // it shows her what other people cannot see that they have left
            let l = k.arm();
            let [_, _, _, ha, ..] = l.upper;
            let (g, side) = (l.hand / 4.7, k.side());
            let c = l.wrist + Vec3::new(-side * 0.36, -0.86, 0.0) * g;
            let o = Vec3::X * -side;
            k.hub(c, o, 0.66 * g, 0.26 * g, 10, Dab::JointDark, Dab::JointDark, W::one(ha));
            k.hub(c + o * 0.12 * g, o, 0.50 * g, 0.20 * g, 10, Dab::Glow, Dab::Glow, W::one(ha));
            // (and a lead to it, down the inside of her arm)
            let p = [beside(k, 13.6, 0.6, 0.05), beside(k, 17.0, 1.0, 0.05), beside(k, 19.2, 0.9, 0.02)];
            let [_, _, fo, ..] = B::arm(side);
            k.hose(&p, 0.10 * u, Dab::Black, &|_| W::one(fo));
        }
        Seat::Torso if !k.clad.hips && !k.clad.skirt => {
            if kept(k, 1) {
                // nine floors, and the one for the roof, that she is not supposed to have
                let (c, n) = skin(k, 1.7, 13.9);
                let q = facing(Vec3::Y, n);
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.block(at(0.0, 0.35, 0.22), Vec3::new(0.9, 0.9, 0.36) * u, q, 0.10 * u, Dab::Black, PELVIS);
                let v: Vec<Vec3> = (0..10).map(|i| { let t = i as f32 / 10.0 * TAU; at(t.sin() * 1.0, t.cos() * 1.0 - 0.9, 0.42) }).collect();
                rail(k, &v, 0.10 * u, Dab::Joint, PELVIS, true);
                for i in 0..6 {
                    let t = PI + (i as f32 - 2.5) * 0.34;
                    let p = at(t.sin() * 1.0, t.cos() * 1.0 - 0.9, 0.46 + 0.05 * (i % 2) as f32);
                    let d = rz((i as f32 - 2.5) * -9.0) * Vec3::NEG_Y;
                    let long = [1.5f32, 1.2, 1.7, 1.3, 1.5, 1.1][i];
                    k.hub(p + d * 0.25 * u, n, 0.30 * u, 0.09 * u, 8, if i % 2 == 0 { Dab::Joint } else { Dab::Trim }, Dab::Joint, PELVIS);
                    k.plate(p + d * (0.4 + long * 0.5) * u, Vec3::new(0.15, long, 0.09) * u, along(-d), if i % 2 == 0 { Dab::Joint } else { Dab::Trim }, PELVIS);
                    k.plate(p + d * (0.3 + long) * u + q * Vec3::X * 0.14 * u, Vec3::new(0.30, 0.26, 0.09) * u, along(-d), if i % 2 == 0 { Dab::Joint } else { Dab::Trim }, PELVIS);
                }
            }
            if kept(k, 2) {
                // the yellow one is for telephones
                let (c, n) = skin(k, -4.7, 13.3);
                let p = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, 0.0) * u + n * z * u;
                flap(k, &[(p(0.0, 0.5, 0.05), 0.5 * u), (p(0.1, -0.6, 0.35), 0.95 * u), (p(0.0, -2.2, 0.50), 1.10 * u), (p(0.2, -3.6, 0.52), 0.98 * u)], n, 0.20 * u, [Dab::Own, Dab::Own], &|_| PELVIS);
                flap(k, &[(p(0.7, 0.5, 0.25), 0.4 * u), (p(0.9, -1.0, 0.62), 0.70 * u), (p(1.2, -2.6, 0.70), 0.62 * u)], n, 0.16 * u, [Dab::Own, Dab::Own], &|_| PELVIS);
            }
            if kept(k, 3) {
                // and a bottle of something that ought to have a label
                let (c, n) = skin(k, -1.75, 14.0);
                let q = facing(Vec3::Y, n);
                let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
                k.hub(at(0.0, -0.4, 0.66), Vec3::Y, 0.68 * u, 2.3 * u, 10, Dab::Glass, Dab::Glass, PELVIS);
                k.hub(at(0.0, -0.85, 0.66), Vec3::Y, 0.71 * u, 1.1 * u, 10, Dab::Second, Dab::Second, PELVIS);
                k.plate(at(0.0, -0.2, 1.36), Vec3::new(0.80, 0.70, 0.05) * u, q, Dab::Trim, PELVIS);
                k.hub(at(0.0, 0.92, 0.66), Vec3::Y, 0.30 * u, 0.5 * u, 8, Dab::Trim, Dab::Trim, PELVIS);
                k.block(at(0.0, 1.32, 0.86), Vec3::new(0.46, 0.46, 1.15) * u, q, 0.10 * u, Dab::Trim, PELVIS);
                k.plate(at(0.0, 0.98, 1.24), Vec3::new(0.18, 0.66, 0.16) * u, q * rx(24.0), Dab::Black, PELVIS);
                k.block(at(0.0, 0.10, 0.44), Vec3::new(1.7, 0.42, 1.0) * u, q, 0.10 * u, Dab::Black, PELVIS);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 19: dairy farm

pub static BRONWEN_CUTS: Cuts = Cuts {
    ribs: &[&[(0.0, 0.6), (0.0, 9.7)], &[(2.5, 3.4), (1.8, 5.6), (1.2, 9.7)], &[(3.0, 4.6), (3.0, 9.7)], &[(6.0, 0.6), (6.0, 9.7)]],
    hips: &[&[(1.0, 12.4), (1.6, 15.8), (3.0, 17.6)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-0.8, 11.8), (0.8, 11.8), (0.8, 16.4), (-0.8, 16.4), (-0.8, 11.8)]],
    leg: &[&[(0.0, 1.6), (0.0, 11.3)]],
    wide: 0.12, dab: Dab::Black,
};
pub fn bronwen_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let y = a.y;
    let part = match a.part { Part::Torso => 0.0, Part::Arm(s) => 20.0 + 9.0 * s as f32, Part::Leg(s) => 50.0 + 9.0 * s as f32, _ => 80.0 };
    // no two of them have it in the same places. It is how one tells them apart, across a field
    let n = tile_value(q.seed ^ 0xC0, (a.x + 40.0 + part) / 7.0, (y + part) / 6.4, 64) * 0.90 + tile_value(q.seed ^ 0xC1, (a.x + 40.0) / 2.0, y / 2.0, 64) * 0.10;
    let bare = a.face == 0 && y > 14.0 && a.x.abs() < 5.0 && matches!(a.part, Part::Torso);
    let i = if bare { i } else if n > 0.555 { of(q.t.second).lit(if (a.x * 2.0).floor() as i32 % 3 == 0 { -0.4 } else { 0.2 }) } else if n > 0.54 { of(q.t.second.mix(q.t.shell, 0.45)) } else { i };
    // and this goes over everything, as high as the gate
    let mud = match a.part { Part::Leg(_) => ((y - 6.0) / 9.0).max(0.0), Part::Arm(_) => ((y - 15.0) / 9.0).max(0.0), Part::Torso if a.face == 2 => ((y - 14.0) / 16.0).max(0.0), _ => 0.0 };
    let m = blots(q, a, 1.6, 2.4, 0x3D);
    if m < mud * 0.86 { return Ink::new(Rgb::hex(if m < mud * 0.55 { 0x54402A } else { 0x7A6242 }), Stuff::Cloth).lit(if m < mud * 0.3 { -0.8 } else { 0.0 }) }
    sheen(a, i, 0.5)
}
pub fn bronwen_sheet(q: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Head || x >= 20 || y >= 24 {
        return None;
    }
    let n = format!("{:03}", q.l.seed % 1000);
    let on = written(&n, (x - 4).div_euclid(1), y - 13) || (x - 10).pow(2) + (y - 4).pow(2) < 5;
    Some(if on { hx(0x1C1A18) } else if x == 0 || y == 0 || x == 19 || y == 23 { of(q.t.trim).lit(-1.6) } else { of(q.t.trim) })
}
pub fn bronwen(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Head if kept(k, 1) => {
            // through the ear, with the same pliers
            let hk = k.hk();
            let c = k.head(-8.9, 6.6, -2.6);
            k.hub(c + Vec3::new(0.35, 0.9, 0.1) * hk, Vec3::X, 0.62 * hk, 2.6 * hk, 8, Dab::Trim, Dab::Black, HEAD);
            let (r, up) = (Vec3::new(-0.86, -0.12, 0.50).normalize(), Vec3::new(-0.14, 0.98, 0.0).normalize());
            let m = c + Vec3::new(-0.35, -0.85, 0.0) * hk;
            card(k, m, r, up, (3.1 * hk, 3.7 * hk), [0.0, 0.0, 10.0, 12.0], HEAD);
            let uv = k.dab(Dab::Trim);
            let (x, y) = (r * 1.55 * hk, up * 1.85 * hk);
            let b = x.cross(y).normalize() * -0.10 * hk;
            k.flat([m + x + y + b, m - x + y + b, m - x - y + b, m + x - y + b], [uv; 4], b, HEAD, WHITE);
        }
        Seat::Torso => {
            if !k.clad.chest && kept(k, 2) {
                // they were all given one
                let r = k.s.neck_r;
                let c = throat(k, 0.10);
                k.hull(c, Quat::IDENTITY, &[[0.34 * u, r * 1.22, r * 1.20, 0.0, 0.0], [-0.34 * u, r * 1.40, r * 1.36, 0.0, 0.0]], 0.54, Dab::Rust, &|_| CHEST);
                let b = front(k, 0.0, 1.35, 0.55);
                k.cone(b + Vec3::Y * 0.42 * u, b - Vec3::Y * 0.62 * u, 0.40 * u, 0.72 * u, 6, Dab::Joint, Dab::Black, CHEST);
                k.ball(b - Vec3::Y * 0.72 * u, Vec3::splat(0.22 * u), Dab::JointDark, CHEST);
                k.hub(b + Vec3::Y * 0.52 * u, Vec3::X, 0.20 * u, 0.22 * u, 6, Dab::JointDark, Dab::JointDark, CHEST);
            }
            if !k.clad.chest && !k.clad.hips {
                // baler twine: it holds up most of the farm
                let q = cut(k.s.torso(11.4), 11.4);
                for (y, t) in [(0.30f32, 0.06f32), (-0.24, 0.09)] {
                    k.band(&crate::body::shape::Sec { y: q.y + y * u, ..q }, t * u, 0.32 * u, Dab::Own, W::one(B::Spine));
                }
                let c = Vec3::new(1.2 * u, q.y, -q.hf - 0.30 * u);
                k.block(c, Vec3::new(0.76, 0.80, 0.5) * u, rz(20.0), 0.16 * u, Dab::Own, W::one(B::Spine));
                for (x, l) in [(0.5f32, 3.0f32), (-0.3, 2.3)] {
                    let p = [c, c + Vec3::new(x * 0.5, -l * 0.45, -0.42) * u, c + Vec3::new(x, -l, -0.36) * u];
                    k.hose(&p, 0.12 * u, Dab::Own, &|t| if t < 0.3 { W::one(B::Spine) } else { PELVIS });
                }
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- 20: was a dummy in a fur shop

pub static SABLE_CUTS: Cuts = Cuts {
    // the seams of a dress form, in the thread it was sewn with
    ribs: &[&[(0.0, 0.7), (0.0, 9.7)], &[(1.5, 0.9), (0.92, 4.6), (0.62, 9.7)], &[(3.0, 3.8), (3.0, 9.7)], &[(3.0, 4.6), (1.5, 4.6), (0.0, 4.6)], &[(6.0, 0.7), (6.0, 9.7)], &[(4.6, 1.2), (5.2, 9.7)]],
    hips: &[&[(0.0, 12.4), (0.0, 18.8)], &[(0.62, 12.4), (0.92, 18.6)], &[(3.0, 12.4), (3.0, 17.8)], &[(5.2, 12.4), (4.8, 18.3)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-3.0, 1.6), (-3.0, 8.6)], &[(3.0, 1.6), (3.0, 8.6)]],
    leg: &[&[(0.0, 1.4), (0.0, 11.3)], &[(3.0, 1.4), (3.0, 11.3)], &[(-3.0, 1.4), (-3.0, 11.3)]],
    wide: 0.11, dab: Dab::Trim,
};
pub fn sable_coat(q: &Coat, a: &At, i: Ink) -> Ink {
    let (px, py) = ((a.x * 2.0 + 100.0).floor() as i64, (a.y * 2.0).floor() as i64);
    let h = hash01(q.seed ^ 0xF10C, &[px, py]);
    let wood = Ink::new(q.t.second, Stuff::Timber);
    match a.part {
        // arms and legs she had made later, by somebody who did chairs
        Part::Arm(_) if a.y > 9.5 => if a.y > 18.0 { Ink::new(q.t.joint, Stuff::Metal) } else { wood },
        Part::Leg(_) if a.y > 12.5 => if (13.4..14.0).contains(&a.y) || (23.4..24.0).contains(&a.y) { Ink::new(q.t.joint, Stuff::Metal) } else { wood },
        Part::Neck => wood.lit(0.5),
        Part::Head => wood.lit(-0.6),
        _ => {
            // flock: it is darker brushed one way than the other, and it was always the window side that was brushed
            let nap = tile_value(q.seed ^ 0x4A9, (a.x + 40.0) / 5.0, a.y / 3.4, 64);
            let i = Ink { s: Stuff::Cloth, ..i }.lit((h - 0.5) * 1.1 + if nap > 0.60 { 1.3 } else if nap < 0.34 { -0.9 } else { 0.0 });
            // worn to the back, where coats hung from it
            let bald = match a.part { Part::Torso => (1.0 - a.y / 2.2).max(0.0) * 0.5, Part::Arm(_) => (1.0 - a.y / 2.0).max(0.0) * 0.4, _ => 0.0 };
            if bald > 0.0 && blots(q, a, 1.8, 1.2, 0xF0) < bald { Ink { c: Rgb::hex(0x8A7258), ..i } } else { i }
        }
    }
}
/// Inches, and a label.
pub fn sable_sheet(_: &Coat, seat: Seat, x: i32, y: i32) -> Option<Ink> {
    if seat != Seat::Torso {
        return None;
    }
    if y < 8 {
        // (it runs along: a long mark at every inch and a short one between, and every third has its figure)
        let i = x.rem_euclid(5);
        let on = i == 0 && y < 5 || i == 2 && y < 3;
        let dot = x.rem_euclid(15) == 8 && (4..7).contains(&y) || x.rem_euclid(15) == 9 && (y == 4 || y == 6);
        return Some(Ink::new(Rgb::hex(if on || dot { 0x2A2420 } else if y == 0 || y == 7 { 0xB89620 } else { 0xE2C23C }), Stuff::Cloth));
    }
    if (10..24).contains(&y) && x < 30 {
        let on = written("MARTEN", x - 4, y - 11) || written("38", x - 11, y - 18);
        return Some(Ink::new(Rgb::hex(if on { 0x6A2028 } else if x == 0 || x == 29 || y == 10 || y == 23 { 0xB8A078 } else { 0xE8DCC0 }), Stuff::Cloth));
    }
    None
}
pub fn sable(k: &mut Kit) {
    let u = k.k;
    match k.seat {
        Seat::Torso if !k.clad.chest => {
            // the tape, round her neck and down in front: it is the only thing she has never lent
            for (s, end) in [(1.0f32, 9.4f32), (-1.0, 7.4)] {
                let mut p: Vec<(Vec3, Vec3)> = vec![];
                let r = k.s.neck_r;
                for t in [PI, 2.3, 1.6, 1.05] {
                    p.push((throat(k, 0.10 - 0.12 * (PI - t)) + Vec3::new(s * t.sin() * r * 1.30, 0.0, -t.cos() * r * 1.34), Vec3::Y * 0.62 + Vec3::new(s * t.sin(), 0.0, -t.cos()) * 0.78));
                }
                let n = 7;
                for i in 0..=n {
                    let t = i as f32 / n as f32;
                    let (c, o) = skin(k, -s * (1.05 - 0.55 * t + 0.10 * (t * 5.0).sin()), 1.0 + (end - 1.0) * t);
                    p.push((c + o * (0.12 + 0.10 * t) * u, o));
                }
                let long: f32 = p.windows(2).map(|w| (w[1].0 - w[0].0).length()).sum();
                let (mut gone, half) = (0.0, 0.40 * u);
                let (ox, oy, ..) = kit::sheet(k.seat);
                for w in p.windows(2) {
                    let step = (w[1].0 - w[0].0).length();
                    let d = (w[1].0 - w[0].0).normalize_or(Vec3::NEG_Y);
                    let x = |o: Vec3| d.cross(o).normalize_or(Vec3::X) * half;
                    let (u0, u1) = (gone / long * 58.0, (gone + step) / long * 58.0);
                    gone += step;
                    let uv = |a: f32, b: f32| Vec2::new(ox as f32 + a * 0.5 * 2.0 * 0.5 + 0.1, oy as f32 + b);
                    let (a, b) = (x(w[0].1), x(w[1].1));
                    k.flat([w[0].0 - a, w[0].0 + a, w[1].0 + b, w[1].0 - b], [uv(u0, 0.05), uv(u0, 3.9), uv(u1, 3.9), uv(u1, 0.05)], w[0].1 + w[1].1, CHEST, WHITE);
                }
                let (c, o) = *p.last().expect("it has an end");
                k.plate(c, Vec3::new(0.86, 0.26, 0.14) * u, facing(Vec3::Y, o), Dab::Joint, CHEST);
            }
            // the size she is, and whose she was
            let (c, n) = skin(k, 6.0, 2.6);
            card(k, c + n * 0.06 * u, Vec3::X, Vec3::Y, (3.4 * u, 1.65 * u), [0.0, 5.0, 15.0, 7.0], CHEST);
            // where the pole came out of the top of her, before there was a head
            let r = k.s.neck_r;
            let c = throat(k, 0.0);
            k.lathe(c, Quat::IDENTITY, &[(0.66 * u, r * 0.98), (0.44 * u, r * 1.20), (0.26 * u, r * 1.06), (0.06 * u, r * 1.40), (-0.30 * u, r * 1.44)], 12, Dab::Second, CHEST);
        }
        _ => {}
    }
    match k.seat {
        Seat::Torso if !k.clad.hips && !k.clad.skirt && kept(k, 1) => {
            // reels, and a pair of scissors that nobody else may use for paper
            let (a, b) = (skin(k, -1.35, 13.4), skin(k, -2.35, 13.6));
            for (i, d) in [Dab::Trim, Dab::ShellLight, Dab::Own].into_iter().enumerate() {
                let t = i as f32 * 0.5;
                let n = a.1.lerp(b.1, t).normalize();
                let c = a.0.lerp(b.0, t) + n * 0.62 * u;
                k.hub(c, Vec3::Y, 0.36 * u, 1.05 * u, 8, d, d, PELVIS);
                for y in [0.58f32, -0.58] {
                    k.hub(c + Vec3::Y * y * u, Vec3::Y, 0.52 * u, 0.14 * u, 10, Dab::Second, Dab::Second, PELVIS);
                }
            }
            let (c, n) = skin(k, 1.8, 14.2);
            let q = facing(Vec3::new(0.10, 1.0, 0.0), n);
            let at = |x: f32, y: f32, z: f32| c + q * Vec3::new(x, y, -z) * u;
            for s in [1.0f32, -1.0] {
                k.plate(at(s * 0.12, -1.7, 0.34), Vec3::new(0.24, 2.9, 0.09) * u, q * rz(s * 3.0), Dab::Joint, PELVIS);
                let v: Vec<Vec3> = (0..8).map(|i| { let t = i as f32 / 8.0 * TAU; at(s * 0.52 + t.sin() * 0.42, 0.55 + t.cos() * 0.56, 0.36) }).collect();
                rail(k, &v, 0.10 * u, Dab::Black, PELVIS, true);
            }
            k.hub(at(0.0, -0.25, 0.38), n, 0.18 * u, 0.24 * u, 8, Dab::Trim, Dab::Trim, PELVIS);
        }
        Seat::ArmL | Seat::ArmR if k.l.seat == Seat::ArmR && !k.clad.chest && k.clad.sleeve == 0 => {
            // that shoulder is horsehair yet, and takes pins
            let [_, up, ..] = B::arm(k.side());
            let (l, side, w) = (k.arm(), k.side(), W::one(up));
            let seed = k.l.seed as u64;
            for i in 0..17i64 {
                let h = |j: i64| hash01(seed ^ 0x91, &[i, j]);
                if !kept(k, 30 + i) {
                    continue;
                }
                let (t, e) = (h(1) * TAU, 0.24 + 0.90 * h(2));
                let o = Vec3::new(t.sin() * e.sin() + side * 0.34, e.cos(), t.cos() * e.sin()).normalize();
                let a = l.shoulder + Vec3::new(side * 0.05, 0.10, 0.0) * u + o * 1.30 * u;
                let b = a + o * (0.62 + 0.55 * h(3)) * u;
                k.rod(a, b, 0.035 * u, Dab::Joint, w);
                let d = [Dab::Trim, Dab::Own, Dab::ShellLight, Dab::Glow, Dab::Rust][(h(4) * 5.0) as usize % 5];
                k.plate(b, Vec3::splat(0.24 * u), along(o), d, w);
            }
        }
        _ => {}
    }
}
