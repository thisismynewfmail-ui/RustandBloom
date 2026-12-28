//! What goes along under them.
//!
//! Three metres of belt, and then another three. It is made of plates, each with its lip over the next, like the back of something that rolls itself up
//! when it is touched; and it stands on six legs, with the knees outward. It carries what has been taken off whoever hangs in front, past the feet of whoever
//! hangs behind.
//!
//! Now and then it puts a foot down somewhere else. It draws one in, if somebody stands too near to it. That is not in the drawings, and it has been
//! written up as wear. And in some lengths of it there is something that has got in between two plates and stays there, and goes round, and comes by again:
//! a rag, a wire, somebody's hair. In one or two of them it is a hand. Whoever that was had taken hold.

use super::shapes::{Skin, IVORY, OILED};
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the joints
const TOP: u8 = 1;
const BACK: u8 = 2;
const ROLL: u8 = 3;
const LEG: u8 = 8;
const CAUGHT: u8 = 15;
const BLADE: u8 = 16;

const LONG: f32 = 96.0;
const HIGH: f32 = 26.0;
/// How fast it goes, and from one plate to the next: that goes into the length of it without a rest, or there would be a seam.
const FAST: f32 = 14.0;
const STEP: f32 = 6.0;
/// Where the side that comes back runs, under the other.
const LOW: f32 = 11.0;
const FEET: [f32; 3] = [-33.0, -1.0, 31.0];

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let n = (LONG / STEP) as usize;
    let own = |i: i64| s.h(3100 + i);
    let (dark, bare) = if s.tier == 0 { ("rust_plate", "rust_heavy") } else { ("steel_dark", "cast_iron") };
    // ---- the plates: a lip at the back of each, that stands a little over the one behind it, and the sides turned up. (There is no telling one from another:
    // they go as far as the next one's place, and begin again)
    let edge = [[14.0f32, 1.5f32], [11.4, 0.0], [-11.4, 0.0], [-14.0, 1.5]];
    let (shell, tint) = if k.kuro { ("bio_plate", hx(0xE0E0F0)) } else { (dark, k.coat) };
    m.joint(TOP, [0.0, HIGH, 0.0], |m| {
        let at = |x: f32, y: f32, q: [f32; 2]| Vec3::new(x, y + q[1], q[0]);
        let v = (0..n).map(|i| -LONG * 0.5 + STEP * i as f32).flat_map(|x| edge.windows(2).flat_map(move |w| {
            // (from the lip forward, and under the next; and the lip itself)
            [([at(x, HIGH + 0.2, w[0]), at(x + STEP + 0.8, HIGH - 0.9, w[0]), at(x + STEP + 0.8, HIGH - 0.9, w[1]), at(x, HIGH + 0.2, w[1])], 3.0), ([at(x, HIGH + 0.2, w[1]), at(x, HIGH - 1.1, w[1]), at(x, HIGH - 1.1, w[0]), at(x, HIGH + 0.2, w[0])], 14.6)]
        }));
        m.faces(Vec3::new(0.0, HIGH, 0.0), Vec3::new(LONG * 0.5, 0.8, 14.0), Quat::IDENTITY, shell, tint, v);
    });
    m.joint(BACK, [0.0, LOW, 0.0], |m| {
        let v = (0..n).map(|i| -LONG * 0.5 + STEP * i as f32).map(|x| ([Vec3::new(x + STEP + 0.5, LOW - 0.5, 13.6), Vec3::new(x, LOW + 0.7, 13.6), Vec3::new(x, LOW + 0.7, -13.6), Vec3::new(x + STEP + 0.5, LOW - 0.5, -13.6)], 3.0));
        m.faces(Vec3::new(0.0, LOW, 0.0), Vec3::new(LONG * 0.5, 0.6, 13.6), Quat::IDENTITY, shell, tint.scale(0.86), v);
    });
    // ---- what it runs on
    for i in 0..4u8 {
        let x = -36.0 + 24.0 * i as f32;
        m.joint(ROLL + i, [x, 22.2, 0.0], |m| m.round([x, 22.2, -15.4], [x, 22.2, 15.4], 2.9, 2.9, 6, bare, W));
    }
    for q in LR {
        // ---- the sides of it: a rail that goes through, and flaps hung on that like the edge of a shell
        m.b(0.0, 16.4, q * 14.6, LONG, 3.4, 1.8, k.joint);
        m.t(0.0, 27.0, q * 16.8, LONG, 1.6, 1.8, k.plate, k.coat);
        for i in 0..4 {
            let x = -36.0 + 24.0 * i as f32;
            m.taper([x, 28.0, q * 16.6], [x, 19.4 - 1.8 * (i % 2) as f32, q * 18.4], [23.0, 1.4], [15.0, 0.9], if q > 0.0 { 0.0 } else { 180.0 }, k.plate, k.coat.scale(0.9 + 0.06 * (i % 2) as f32));
        }
        for x in [-24.0, 24.0] {
            m.taper([x, 27.6, q * 17.4], [x, 32.8, q * 18.4], [3.4, 1.8], [2.0, 1.2], 0.0, k.bone, k.tint);
        }
        m.round([-LONG * 0.5, 32.8, q * 18.4], [LONG * 0.5, 32.8, q * 18.4], 0.9, 0.9, 5, "brushed", OILED);
        // ---- three legs to each side, with the knees out
        for (i, x) in FEET.into_iter().enumerate() {
            let x = x + if q > 0.0 { 4.0 } else { 0.0 };
            m.joint(LEG + i as u8 + if q > 0.0 { 3 } else { 0 }, [x, 17.6, q * 14.0], |m| {
                m.horn(&[[x, 18.0, q * 13.4], [x + 0.8, 13.4, q * 18.6], [x + 0.2, 8.4, q * 17.8], [x - 0.6, 0.0, q * 15.4]], &[2.4, 2.3, 1.3, 1.0], 4, k.bone, k.tint);
                m.taper([x - 0.6, 0.0, q * 15.0], [x - 0.6, 1.4, q * 15.4], [4.0, 4.6], [1.8, 2.2], 0.0, k.joint, W);
            });
        }
    }
    // ---- under it a tray, for what runs out of them; and what else has come down
    for x in [-31.4, 32.4] {
        m.b(x, 1.0, 0.0, 2.2, 1.3, 30.4, bare);
    }
    m.b(0.0, 2.4, 0.0, LONG, 0.9, 24.0, "scorched");
    m.t(0.0, 3.3, 0.0, LONG, 0.24, 18.0 + 3.0 * own(1), "asphalt", hx(0x3A2C28));
    for q in LR {
        m.b(0.0, 2.2, q * 12.4, LONG, 3.4, 0.9, dark);
    }
    for i in 0..4 {
        let (x, z, a) = (-38.0 + 22.0 * i as f32 + 10.0 * own(10 + i), 14.0 * (own(20 + i) - 0.5), 360.0 * own(30 + i));
        match (own(40 + i) * 7.0) as u8 {
            0 => m.r(x, 4.0, z, 3.6, 1.0, 1.0, [0.0, a, 0.0], "brass", W),
            1 => m.round([x, 3.4, z], [x + 0.3, 4.4, z], 1.4, 1.4, 6, "steel", W),
            2 => m.r(x, 3.7, z, 4.6, 0.3, 2.8, [4.0, a, 0.0], "bio_tag", W),
            // (it fitted somebody)
            3 => { let (s, c) = a.to_radians().sin_cos(); m.horn(&[[x, 4.1, z], [x + c * 2.4, 4.5, z + s * 2.4], [x + c * 4.4, 3.9, z + s * 4.4]], &[0.75, 0.7, 0.45], 5, "cast_bone", IVORY) }
            4 => { m.round([x, 3.4, z], [x, 5.4, z], 1.3, 1.1, 6, "plaster_white", W); m.t(x, 5.4, z - 0.1, 1.2, 0.24, 1.2, "glass_dark", W) }
            5 => m.gut(&[[x - 4.0, 3.7, z], [x, 4.2, z + 2.4], [x + 3.0, 3.7, z - 1.0], [x + 6.0, 3.8, z + 1.4]], 0.35, "copper", W),
            _ => {}
        }
    }
    // ---- a blade against the side that comes back, with a weight on the arm of it
    m.b(-14.0, 6.0, 15.4, 2.2, 11.0, 1.6, k.joint);
    m.joint(BLADE, [-14.0, 7.4, 0.0], |m| {
        m.taper([-14.0, 6.6, 0.0], [-12.4, LOW - 0.6, 0.0], [1.6, 26.0], [0.5, 27.0], 0.0, "brushed", OILED);
        m.round([-14.0, 7.0, -15.4], [-14.0, 7.0, 15.6], 0.9, 0.9, 5, bare, W);
        m.taper([-14.0, 7.0, -15.0], [-22.0, 5.4, -15.0], [1.3, 1.0], [1.3, 1.0], 0.0, bare, W);
        m.b(-22.0, 3.0, -15.0, 3.4, 4.0, 2.6, k.plate);
    });
    if f > 0.5 {
        m.quick(Motion::Fall { by: 5.0, every: 2.9, at: own(2) }, [-12.6, 9.0, 4.0], |m| m.t(-12.6, 8.4, 4.0, 0.5, 1.0, 0.5, "asphalt", hx(0x3A2A20)));
    }
    // ---- and what has got in between two of the plates
    let o = [0.0, HIGH + 0.4, 7.0];
    m.joint(CAUGHT, o, |m| {
        let [x, y, z] = o;
        match (own(3) * 11.0) as u8 {
            0 => {
                // four fingers under the lip of the one in front, a thumb, and what comes out behind
                m.taper([x - 5.4, y + 1.1, z], [x - 0.8, y + 1.5, z], [1.9, 3.6], [1.7, 4.8], 0.0, "cast_bone", IVORY);
                for i in 0..4 {
                    let z = z - 1.95 + 1.3 * i as f32;
                    let l = [3.0, 3.6, 3.5, 2.7][i];
                    m.horn(&[[x - 1.2, y + 1.6, z], [x + l * 0.5, y + 2.0, z], [x + l, y - 0.8, z]], &[0.68, 0.66, 0.5], 4, "cast_bone", IVORY);
                }
                m.horn(&[[x - 3.6, y + 1.2, z + 2.0], [x - 1.6, y + 0.9, z + 3.7], [x + 0.6, y + 0.2, z + 3.4]], &[0.8, 0.7, 0.45], 4, "cast_bone", IVORY);
                m.round([x - 6.6, y + 1.0, z], [x - 5.0, y + 1.1, z], 1.5, 1.7, 6, "steel_dark", W);
                for (i, t) in ["copper", "cable_red", "rubber"].into_iter().enumerate() {
                    let d = i as f32 - 1.0;
                    m.horn(&[[x - 6.4, y + 1.0, z + d * 0.7], [x - 9.0, y + 0.8 + 0.5 * d.abs(), z + d * 1.6], [x - 11.4 - d, y + 0.2, z + d * 1.2 + 0.8]], &[0.3], 3, t, W);
                }
            }
            1 | 2 => for i in 0..7 {
                // somebody's hair
                let j = |k: i64| own(200 + i * 4 + k) - 0.5;
                m.horn(&[[x + 1.0, y - 0.4, z + j(0) * 3.0], [x - 3.0, y + 0.5 + j(1), z + j(0) * 5.0], [x - 9.0 - 4.0 * j(2), y + 0.1, z + j(3) * 9.0]], &[0.36, 0.3, 0.12], 3, "cloth_rib", hx([0xC8A050, 0x8A3A20, 0x3A2C28][(own(4) * 3.0) as usize % 3]));
            },
            3 | 4 => {
                m.film([[x + 1.0, y, z - 3.0], [x - 5.0, y + 0.9, z - 2.4], [x - 5.6, y + 0.6, z + 2.6], [x + 1.0, y, z + 2.2]], "cloth_twill", m.s.cloth);
                m.film([[x - 5.0, y + 0.9, z - 2.4], [x - 9.0, y + 0.1, z - 3.6], [x - 8.0, y + 0.3, z + 1.0], [x - 5.6, y + 0.6, z + 2.6]], "cloth_twill", m.s.cloth.scale(0.8));
            }
            5 | 6 => m.gut(&[[x + 1.0, y - 0.4, z], [x - 3.0, y + 1.6, z + 1.0], [x - 6.0, y + 0.3, z - 2.0], [x - 9.0, y + 0.8, z + 0.6]], 0.36, "cable_red", W),
            _ => {}
        }
    });
}

fn pose(c: &Cue, j: &mut Joints) {
    let went = c.t * FAST;
    let on = went.rem_euclid(STEP);
    j.slide(TOP, Vec3::X * on);
    j.slide(BACK, Vec3::X * -on);
    for i in 0..4u8 {
        j.turn(ROLL + i, Vec3::Z, -(went / 2.9).to_degrees().rem_euclid(360.0) + 17.0 * i as f32);
    }
    // ---- along the top, over the end of it, and back underneath with its head down
    let far = (went + 31.0).rem_euclid(LONG * 2.0);
    let (at, over) = if far < LONG { (far, 0.0) } else { (2.0 * LONG - far, 1.0) };
    // (it takes it the last two texels to go under, and the first two to come up)
    let d = at.min(LONG - at);
    let mid = if d < 2.0 { 0.5 * (1.0 - ease(d / 2.0)) } else { 0.0 };
    let k: f32 = if over > 0.5 { 1.0 - mid } else { mid };
    j.slide(CAUGHT, Vec3::new(at - LONG * 0.5, (LOW - 1.6 - HIGH) * k, 0.0));
    // (it goes over forwards at the one end, and at the other)
    let round = if over > 0.5 { if at > LONG * 0.5 { 180.0 * (1.0 - mid) } else { 180.0 * (1.0 + mid) } } else if at > LONG * 0.5 { 180.0 * mid } else { 360.0 - 180.0 * mid };
    j.turn(CAUGHT, Vec3::Z, -round);
    // ---- the blade gives a little for each of them
    j.turn(BLADE, Vec3::Z, 2.2 * (1.0 - on / STEP).powi(3) - 0.8);
    // ---- and it stands from one leg on the other
    for i in 0..6u8 {
        let (q, x) = (if i > 2 { 1.0 } else { -1.0 }, FEET[(i % 3) as usize]);
        let k = (c.now * 0.043 + [0.0, 0.41, 0.17, 0.66, 0.83, 0.55][i as usize]).fract();
        let lift = hump((k * 14.0).min(1.0));
        let near = c.eye.map_or(0.0, |e| 1.0 - ((Vec3::new(e.x - x, 0.0, e.z - q * 16.0).length() - 14.0) / 26.0).clamp(0.0, 1.0));
        // (in under it, and up by as much as it takes not to scrape)
        j.turn(LEG + i, Vec3::X, q * (4.0 * lift + 14.0 * ease(near)));
        j.turn(LEG + i, Vec3::Z, 4.5 * hump(((k - 0.03) * 12.0).clamp(0.0, 1.0)) + 0.5 * c.sway(0.11, i as f32 * 0.17));
        j.slide(LEG + i, Vec3::Y * (1.3 * lift + 0.4 * ease(near)));
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::BELT_LINE,
    draw: frame,
    calls: "the belt",
    says: "It carries what has been taken off. It goes slowly enough to see what that is.",
    ways: &[],
    pose,
    hold: no_hold,
    fx: no_fx,
    feels: unfelt,
    heard: unheard,
    hum: Some(("belt_run", 0.3)),
    places: 0,
    ports: &[],
    solid: &[[-48.0, 0.0, -20.0, 48.0, 28.0, 20.0]],
}];
