//! What brings things up again.
//!
//! It goes through all of the floors, one length of it to a floor, and where one ends the next begins. It is a gullet: ribs, and between the ribs rings of
//! something red that is not cable, a backbone behind, and up the middle an endless chain that is a backbone as well, only that this one climbs. Every two metres there is a cup on it, with
//! two hooks under it, and four arms that have opened by the time they are at one's knees, and fold round whatever has been put in there by the time they are at one's face. The rings
//! do what rings of that sort do. They give a little before whatever is coming, and shut behind it, one after another, all the way up.
//!
//! Down there it goes to the fire, and here it goes up; and there is somebody in there now and then who has thought that that must be better.

use super::shapes::{Skin, OILED, RUB};
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the joints: the four that go up, and what hangs on them
const CUP: [u8; 4] = [1, 2, 3, 4];
/// by the cup, and then behind and before, left and right; and in each of them an elbow
const ARM: [[[u8; 2]; 4]; 4] = [[[10, 11], [12, 13], [14, 15], [16, 17]], [[18, 19], [20, 21], [22, 23], [24, 25]], [[26, 27], [28, 29], [30, 31], [32, 33]], [[34, 35], [36, 37], [38, 39], [40, 41]]];
const HOOKS: [u8; 4] = [42, 43, 44, 45];
const CHAIN: u8 = 46;
const RING0: u8 = 50;
const RINGS: usize = 16;

/// How high it is, and how fast it goes; from one cup to the next, and from one link to the next (as many of those as go into the one go into the other).
const HIGH: f32 = 256.0;
const FAST: f32 = 20.0;
const APART: f32 = 64.0;
const LINK: f32 = APART / 12.0;
/// How far forward they stand, and where the chain runs.
const NECK: f32 = -14.0;
const BACK: f32 = 13.0;

/// How high that one of the four is. Whatever stands in it goes by the same sum.
fn at(c: &Cue, i: usize) -> f32 {
    (c.t * FAST + APART * i as f32).rem_euclid(HIGH)
}
/// As it is drawn.
fn drawn(i: usize) -> f32 {
    32.0 + APART * i as f32
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    let hide = if s.tier == 0 { "rust_plate" } else { "bio_plate" };
    // ---- round it a frame, and black plates on that, one over the next
    for q in LR {
        for (z, r) in [(-34.6f32, 2.5f32), (34.0, 3.0)] {
            // (as thick below as above, or one would see where it begins)
            let v: Vec<[f32; 3]> = (0..=8).map(|i| [q * (35.0 - 0.8 * (i % 2) as f32), i as f32 * 32.0, z]).collect();
            m.horn(&v, &(0..=8).map(|i| if i % 2 == 0 { r } else { r * 0.66 }).collect::<Vec<_>>(), 6, k.bone, k.tint);
        }
        for i in 0..8 {
            let y = i as f32 * 32.0;
            let t = k.coat.scale(0.92 + 0.1 * s.h(20 + i as i64));
            for z in [-15.0f32, 15.0] {
                m.taper([q * 35.4, y - 0.2, z], [q * 34.0, y + 33.0, z], [2.0, 30.4], [1.4, 29.6], 0.0, hide, t);
            }
            m.taper([q * 15.6, y + 0.2, 35.4], [q * 15.4, y + 33.0, 34.0], [31.0, 2.0], [30.0, 1.4], 0.0, hide, t);
            // the ribs show through
            let (y, r) = (y + 16.0, if i % 2 == 0 { 2.0 } else { 1.5 });
            m.horn(&[[q * 34.6, y - 3.0, -33.0], [q * 36.0, y + 1.0, -14.0], [q * 36.2, y + 2.0, 6.0], [q * 34.8, y, 33.0]], &[r * 0.8, r, r, r * 1.2], 5, k.bone, k.tint.scale(0.94));
            m.taper([q * 0.6, y - 7.0, 34.0], [q * 0.6, y - 10.0, 37.8], [4.6, 5.0], [1.2, 1.6], 0.0, k.bone, k.tint.scale(0.92));
        }
        m.horn(&(0..=8).map(|i| [q * 36.2, i as f32 * 32.0, 19.0 + 3.0 * (i as f32 * std::f32::consts::FRAC_PI_2).sin()]).collect::<Vec<_>>(), &[1.6], 5, k.hose, RUB);
    }

    // ---- in front it has cheeks, and lips to them, that run from floor to floor
    for q in LR {
        for i in 0..8 {
            let y = i as f32 * 32.0 + 16.0;
            m.taper([q * 29.6, y - 16.2, -32.4], [q * 29.0, y + 17.0, -30.2], [11.4, 2.4], [10.6, 1.6], 0.0, hide, k.coat.scale(0.96 + 0.08 * s.h(60 + i as i64)));
        }
        let v: Vec<[f32; 3]> = (0..=16).map(|i| [q * (23.4 - 1.3 * (i % 2) as f32), i as f32 * 16.0, -28.6 + 0.8 * (i % 2) as f32]).collect();
        m.horn(&v, &(0..=16).map(|i| if i % 2 == 0 { 3.0 } else { 4.4 }).collect::<Vec<_>>(), 7, "cable_black", hx(0xC0B0B0));
    }

    // ---- inside, a windpipe with one side cut away
    let wall = |a: f32, y: f32| { let (s, c) = a.to_radians().sin_cos(); Vec3::new(s * 33.4, y, 1.0 + c * 32.4) };
    let mut v = vec![];
    for i in 0..10 {
        let (a, b) = (-140.0 + i as f32 * 28.0, -112.0 + i as f32 * 28.0);
        for n in 0..4 {
            let (y0, y1) = (n as f32 * 64.0, n as f32 * 64.0 + 64.0);
            // (one sees it from within)
            v.push(([wall(b, y1), wall(b, y0), wall(a, y0), wall(a, y1)], 0.0));
        }
    }
    m.faces(Vec3::new(0.0, 128.0, 1.0), Vec3::new(33.0, 127.0, 32.0), Quat::IDENTITY, "windpipe", hx(0x9A8A88), v);
    // what runs up in it, and comes out of the top where it went in at the foot
    for (n, (a, r, t)) in [(62.0f32, 2.0f32, "bio_conduit"), (92.0, 1.5, "cable_black"), (-58.0, 1.7, "cable_red"), (-84.0, 2.1, "bio_conduit"), (-108.0, 1.3, "cable_black")].into_iter().enumerate() {
        let pts: Vec<[f32; 3]> = (0..=8).map(|i| { let w = wall(a + 9.0 * (i as f32 * std::f32::consts::FRAC_PI_2 + n as f32).sin(), 0.0); [w.x * 0.92, i as f32 * 32.0, 1.0 + (w.z - 1.0) * 0.92] }).collect();
        m.horn(&pts, &[r], 5, t, W);
    }

    // ---- the backbone that stays where it is
    for i in 0..16 {
        let y = i as f32 * 16.0 + 8.0;
        let t = k.tint.scale(0.93 + 0.1 * s.h(40 + i as i64));
        m.taper([0.0, y - 6.8, 29.0], [0.0, y + 5.8, 29.0], [12.0, 9.0], [10.0, 7.6], 0.0, k.bone, t);
        for q in LR {
            m.taper([q * 4.0, y + 1.0, 28.6], [q * 13.0, y - 2.6, 26.4], [5.4, 4.6], [1.8, 1.8], 0.0, k.bone, t.scale(0.95));
        }
        m.taper([0.0, y + 1.6, 25.4], [0.0, y - 1.4, 20.4], [3.6, 5.0], [1.6, 2.4], 0.0, k.bone, t.scale(1.05));
    }
    m.horn(&[[0.0, 0.0, 28.4], [0.0, 128.0, 28.4], [0.0, 256.0, 28.4]], &[3.0], 5, "rubber", RUB);

    // ---- ribs. They come round from it, and do not meet
    for i in 0..8 {
        let y = i as f32 * 32.0 + 22.0;
        m.rib([0.0, y, 30.0], 33.0, 62.0, 10.0, 2.7, 34.0, k.bone, k.tint.scale(0.96 + 0.04 * (i % 2) as f32));
        for q in LR {
            // and where they pass the wall they are let into it
            m.round([q * 30.6, y - 2.0, 2.0], [q * 35.6, y - 2.0, 2.0], 3.4, 3.0, 6, k.joint, W);
        }
    }
    // ---- between them, small lamps, that are for whoever has to reach in there
    for i in 0..4 {
        for q in LR {
            let (y, a) = (i as f32 * 64.0 + if q > 0.0 { 38.0 } else { 6.0 }, q * 126.0);
            let w = wall(a, y);
            let (x, z) = (w.x * 0.93, 1.0 + (w.z - 1.0) * 0.93);
            m.r(x, y, z, 3.0, 5.4, 2.0, [0.0, -a - 180.0, 0.0], "steel_dark", W);
            m.glow = on;
            m.r(x * 0.97, y, z * 0.97, 1.8, 3.8, 1.8, [0.0, -a - 180.0, 0.0], if !on { "glass_dark" } else if k.kuro { "lamp_white" } else { "lamp_warm" }, if !on { W } else if k.kuro { hx(0x60B8D8) } else { hx(0xF08A50) });
            m.glow = false;
        }
    }

    // there is an arm in some of them that nobody has got out. It is holding on to the lip
    if s.h(77) < 0.45 {
        let (q, y) = (if s.h(78) < 0.5 { -1.0 } else { 1.0 }, 54.0 + 64.0 * (s.h(79) * 3.0).floor());
        let at = |a: f32, b: f32, c: f32| [q * a, y + b, c];
        let c = [hx(0xD8D0C0), hx(0xA88870), hx(0x8A929C)][(s.h(80) * 3.0) as usize % 3];
        m.horn(&[at(29.0, -17.0, -8.0), at(25.6, -11.0, -15.0), at(21.0, -4.0, -22.0), at(18.6, -1.0, -25.0)], &[2.0, 1.9, 1.4, 1.5], 6, "porcelain", c);
        m.taper(at(18.6, -2.0, -25.0), at(17.6, 1.0, -28.6), [3.0, 4.6], [2.0, 5.6], 0.0, "porcelain", c);
        for f in 0..4 {
            let d = (f as f32 - 1.5) * 1.5;
            m.horn(&[at(17.8, 1.0 + d, -28.0), at(18.4, 1.4 + d, -32.6), at(21.6, 1.2 + d, -34.0), at(25.0 - 0.5 * d.abs(), 0.8 + d, -33.4)], &[0.85, 0.8, 0.7, 0.45], 5, "porcelain", c.scale(0.96));
        }
        m.horn(&[at(18.4, 2.0, -26.4), at(17.0, 5.0, -28.0), at(17.6, 7.4, -30.4)], &[0.9, 0.8, 0.5], 5, "porcelain", c);
    }

    // ---- the rings
    for i in 0..RINGS {
        let y = i as f32 * 16.0 + 8.0;
        m.joint(RING0 + i as u8, [0.0, y, 3.0], |m| {
            let ring: Vec<[f32; 3]> = (0..=10).map(|n| { let a = (-152.0 + n as f32 * 30.4f32).to_radians(); [a.sin() * 26.6, y - 2.4 * (a.cos() * 0.5 - 0.5).abs(), 3.0 + a.cos() * 25.0] }).collect();
            m.horn(&ring, &[0.9, 2.2, 3.2, 3.9, 4.2, 4.4, 4.2, 3.9, 3.2, 2.2, 0.9], 6, "cable_red", if i % 2 == 0 { hx(0xE0B0A8) } else { hx(0xC09890) });
        });
    }

    // ---- the one that climbs
    m.joint(CHAIN, [0.0, 0.0, BACK], |m| {
        for i in 0..=48 {
            let y = i as f32 * LINK;
            m.taper([0.0, y + 0.1, BACK], [0.0, y + 5.2, BACK], [5.2, 3.6], [4.0, 3.0], 0.0, "cast_iron", W);
            m.taper([-5.0, y + 1.6, BACK + 0.4], [5.0, y + 1.6, BACK + 0.4], [1.5, 1.4], [1.5, 1.4], 0.0, "brushed", OILED);
        }
    });
    for i in 0..4 {
        cup(m, &k, i, on);
    }
    // it is wet
    if on {
        m.quick(Motion::Fall { by: 60.0, every: 2.9, at: 0.3 }, [15.0, 98.0, -16.0], |m| m.t(15.0, 97.0, -16.0, 0.5, 1.4, 0.5, "asphalt", hx(0x5A2A24)));
        m.quick(Motion::Fall { by: 60.0, every: 4.3, at: 0.0 }, [-17.0, 194.0, -12.0], |m| m.t(-17.0, 193.0, -12.0, 0.5, 1.4, 0.5, "asphalt", hx(0x5A2A24)));
    }
}

/// One of the four: a neck out from the chain, a cup, four arms, two hooks.
fn cup(m: &mut M, k: &Skin, i: usize, on: bool) {
    let y = drawn(i);
    m.joint(CUP[i], [0.0, y - 4.0, BACK], |m| {
        m.horn(&[[0.0, y - 3.0, BACK - 1.0], [0.0, y - 8.6, 5.0], [0.0, y - 10.4, -5.0], [0.0, y - 4.6, NECK]], &[3.0, 2.0, 1.8, 2.6], 6, k.bone, k.tint);
        m.taper([-4.6, y - 4.0, BACK - 1.6], [4.6, y - 4.0, BACK - 1.6], [5.4, 2.6], [5.4, 2.6], 0.0, k.plate, k.coat);
        m.round([0.0, y - 5.0, NECK], [0.0, y - 0.3, NECK], 2.8, 4.4, 8, k.joint, W);
        m.mat(0.0, y - 0.2, NECK, 5.0, 5.0, 0.0, "copper", W);
        // (it lights them from below)
        if on {
            m.glow(0.0, y - 3.4, NECK - 3.9, 2.0, 1.3, 0.8, "lamp_white", k.eye);
        } else {
            m.b(0.0, y - 3.4, NECK - 3.9, 2.0, 1.3, 0.8, "glass_dark");
        }
        m.horn(&[[1.4, y - 3.0, BACK - 3.0], [3.0, y - 12.0, 4.0], [1.6, y - 12.6, -6.0], [0.6, y - 5.4, NECK + 2.0]], &[0.8], 4, k.hose, RUB);
        for (n, q) in LR.into_iter().enumerate() {
            // from behind, and over the ears
            let (a, b) = ([q * 2.4, y - 9.4, -1.0], [q * 13.0, y - 3.0, -4.0]);
            m.joint(ARM[i][n][0], a, |m| {
                m.horn(&[a, [q * 8.6, y - 8.6, -2.4], b], &[1.7, 1.2, 1.5], 5, k.bone, k.tint.scale(1.05));
                m.joint(ARM[i][n][1], b, |m| {
                    m.horn(&[[b[0], b[1], b[2] + 1.3], [b[0], b[1], b[2] - 1.3]], &[1.7], 6, "brass", OILED);
                    m.horn(&[b, [q * 13.4, y + 4.0, -7.0], [q * 11.0, y + 10.0, -11.0], [q * 7.4, y + 12.6, -15.0]], &[1.3, 1.1, 0.8, 0.3], 5, k.bone, k.tint.scale(1.08));
                    m.r(q * 10.4, y + 9.6, -11.0, 1.0, 3.4, 2.2, [0.0, 0.0, q * 32.0], "leather", hx(0xB09880));
                });
            });
            // from in front, and under the chin
            let (a, b) = ([q * 2.2, y - 9.6, -8.0], [q * 11.6, y - 7.0, -16.0]);
            m.joint(ARM[i][2 + n][0], a, |m| {
                m.horn(&[a, [q * 7.0, y - 10.0, -11.0], b], &[1.6, 1.1, 1.4], 5, k.bone, k.tint.scale(1.05));
                m.joint(ARM[i][2 + n][1], b, |m| {
                    m.round([b[0], b[1] - 1.4, b[2]], [b[0], b[1] + 1.4, b[2]], 1.6, 1.6, 6, "brass", OILED);
                    m.horn(&[b, [q * 11.2, y - 2.6, -21.6], [q * 7.0, y + 0.6, -24.8], [q * 2.4, y + 1.6, -25.2]], &[1.2, 1.0, 0.75, 0.3], 5, k.bone, k.tint.scale(1.08));
                });
            });
        }
        // two hooks, for what has no neck
        m.joint(HOOKS[i], [0.0, y - 9.0, -7.0], |m| {
            m.horn(&[[-6.6, y - 10.8, -7.0], [6.6, y - 10.8, -7.0]], &[1.0], 5, k.joint, W);
            for q in LR {
                m.links(q * 5.6, y - 17.0, -7.0, 6.4);
                m.horn(&[[q * 5.6, y - 16.6, -7.0], [q * 5.6, y - 21.0, -7.2], [q * 5.6, y - 24.4, -9.6], [q * 5.6, y - 23.0, -12.4], [q * 5.6, y - 19.4, -12.8]], &[0.7, 0.9, 0.9, 0.7, 0.15], 5, "brushed", OILED);
            }
        });
    });
}

/// 0 .. 1 .. 0 about a place in a round of 64: `x` from it, `w` to either side.
fn swell(x: f32, w: f32) -> f32 {
    let d = (x + APART * 0.5).rem_euclid(APART) - APART * 0.5;
    ease((1.0 - d.abs() / w).clamp(0.0, 1.0))
}

fn pose(c: &Cue, j: &mut Joints) {
    j.slide(CHAIN, Vec3::Y * ((c.t * FAST).rem_euclid(LINK) - LINK));
    // ---- the rings give before whatever is coming, and shut behind it, and lift a little when they do
    let on = (c.t * FAST).rem_euclid(APART);
    for i in 0..RINGS {
        let y = i as f32 * 16.0 + 8.0;
        let ahead = y - on;
        let (wide, shut) = (swell(ahead - 5.0, 20.0), swell(ahead + 20.0, 15.0));
        // (and they are never quite slack)
        let live = 0.012 * (c.t * 1.9 + i as f32 * 0.8).sin();
        let k = 1.0 + 0.05 * wide - 0.31 * shut + live;
        j.size(RING0 + i as u8, Vec3::new(k, 1.0 + 0.22 * shut, k + 0.03 * shut)).slide(RING0 + i as u8, Vec3::Y * 3.4 * shut);
    }
    // ---- the four
    for i in 0..4 {
        let y = at(c, i);
        let sits = c.seats[i];
        // at the seam between two floors it is drawn in to the chain and shut like a bud: so it is the same above and below. (Not with somebody in it.)
        let edge = y.min(HIGH - y);
        let bud = if sits.here { 0.0 } else { 1.0 - ease(((edge - 5.0) / 19.0).clamp(0.0, 1.0)) };
        j.slide(CUP[i], Vec3::Y * (y - drawn(i))).size(CUP[i], Vec3::splat(1.0 - 0.80 * bud));
        // it has them by the time it is as high as a belt, and lets go under the ceiling
        let mut held = ease(((y - 26.0) / 26.0).clamp(0.0, 1.0)) * (1.0 - ease(((y - 206.0) / 20.0).clamp(0.0, 1.0)));
        // when an empty one goes by somebody who stands near, at the height of their face, it opens again
        let offers = c.eye.map_or(0.0, |e| (1.0 - ease((((e - Vec3::new(0.0, e.y, NECK)).length() - 100.0) / 60.0).clamp(0.0, 1.0))) * ease((1.0 - (y - e.y + 6.0).abs() / 34.0).clamp(0.0, 1.0))) * if sits.here { 0.0 } else { 1.0 };
        held *= 1.0 - 0.9 * offers;
        let grip = held + if sits.here { 0.10 * sits.fear * (c.t * 7.0 + i as f32).sin().max(0.0) } else { 0.0 };
        let open = (1.0 - grip) * (1.0 - bud);
        for (n, q) in LR.into_iter().enumerate() {
            let own = 2.0 * c.sway(0.23, i as f32 * 0.31 + n as f32 * 0.5);
            let [a, b] = ARM[i][n];
            j.turn(a, Vec3::Z, -q * (34.0 * open + own)).turn(b, Vec3::Z, -q * (30.0 * open - 26.0 * bud + own));
            let [a, b] = ARM[i][2 + n];
            // (the front ones are held out, palm up)
            j.turn(a, Vec3::Y, -q * (42.0 * open - 20.0 * offers + own)).turn(b, Vec3::Y, -q * (46.0 * open + 12.0 * offers - own)).turn(b, Vec3::X, -16.0 * offers);
        }
        let sway = 5.0 * (c.t * 1.7 + i as f32 * 1.9).sin();
        j.turn(HOOKS[i], Vec3::X, sway).turn(HOOKS[i], Vec3::Z, 3.0 * (c.t * 1.3 + i as f32).sin());
    }
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    (hand < 4).then(|| Grip::new(place(Vec3::new(0.0, at(c, hand as usize), NECK), Quat::IDENTITY)))
}

fn fx(c: &Cue, _: &Joints, out: &mut Vec<Fx>) {
    // something down there is warm
    let pulse = 0.5 + 0.5 * (c.t * FAST / APART * std::f32::consts::TAU).sin();
    for y in [58.0f32, 186.0] {
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, y, -4.0), way: Vec3::X * 96.0, much: 0.34 + 0.12 * pulse, hue: 0xFF7A50 });
    }
    // and it breathes out, whenever one of them goes by
    let on = (c.t * FAST).rem_euclid(APART);
    if on < 9.0 {
        out.push(Fx { what: Stuff::Steam, at: Vec3::new(0.0, 74.0, -20.0), way: Vec3::new(0.0, 26.0, -14.0), much: 0.5 * (1.0 - on / 9.0), hue: 0xD8D0C8 });
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::THROAT,
    draw: frame,
    calls: "the throat",
    says: "What is still wanted goes up in it, floor by floor. It never stops.",
    ways: &[],
    pose,
    hold,
    fx,
    feels: unfelt,
    heard: unheard,
    hum: Some(("chain_run", 0.5)),
    places: 4,
    ports: &[],
    solid: &[[-38.0, 0.0, -38.0, -30.0, 256.0, 38.0], [30.0, 0.0, -38.0, 38.0, 256.0, 38.0], [-30.0, 0.0, -30.0, 30.0, 256.0, 38.0]],
}];
