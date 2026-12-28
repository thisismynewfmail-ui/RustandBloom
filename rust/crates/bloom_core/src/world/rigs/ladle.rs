//! The bucket that goes over one's head.
//!
//! Under the ceiling, as long as the hall, there is a back with ribs to it, and in the ribs there are two rails. Something runs on them that has two
//! chains, and on the chains hangs a bucket of fire. It is a jaw more than a bucket: somebody has set the bricks round its rim on end, one beside the
//! other, and nobody has ever thought of a reason for that. It fetches what the crucible has to give, and takes it down to the wheel. It spills. There
//! is a line on the floor of what it has spilt, and whoever is wise walks beside that line.
//!
//! At home it has a bed of brick with embers in it, before the crucible, and there it waits with its mouth held out, as they do who are used to being fed.
//! It is as well to know how it stands there: the crucible is behind the rails, at the end where it takes hold, and its lip hangs over the bucket; the
//! wheel is behind them too, at the other end; and people are before them.
//!
//! There is a cabin to it, with a seat, and levers, and a lamp. The levers move. There is a pair of gloves on them. If there is somebody in its way it
//! stops over them, and comes down a little, and one can hear it boil.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::droid::Seat;
use crate::rng::{hash01, Rng};
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// ---- the beats
const TAKE: u8 = 1;
const LIFT: u8 = 2;
const GO: u8 = 3;
const PAUSE: u8 = 4;
const JERK: u8 = 5;
const STEADY: u8 = 6;
const TIP: u8 = 7;
const DRAIN: u8 = 8;
const RIGHT: u8 = 9;
const BACK: u8 = 10;
const DOWN: u8 = 11;

// ---- the joints
const CRAB: u8 = 1;
const WHEEL: u8 = 2;
const DRUM: u8 = 6;
const SMALL: u8 = 7;
const SWING: u8 = 8;
const YAW: u8 = 9;
const BUCKET: u8 = 10;
const MELT: u8 = 11;
const SKIN: u8 = 12;
const RILL: u8 = 13;
const CRUST: u8 = 14;
/// what shines through the shell as long as there is something in it, from below: three courses
const CRACK: u8 = 15;
/// the three chains: which way each of them hangs; and their links, from below
const CHAIN: [u8; 3] = [20, 21, 22];
/// what they hang from: a star that turns, under something that goes across; the wheel that turns the one, and the ram that pushes the other
const SLED: u8 = 23;
const STAR: u8 = 24;
const PINION: u8 = 25;
const PUSH: [u8; 2] = [26, 27];
const LINK: [u8; 3] = [30, 45, 60];
const LINKS: [u8; 3] = [10, 10, 19];
const LEVER: u8 = 85;
const LAMP: [u8; 2] = [88, 89];
const DOOR: u8 = 90;
const COAT: u8 = 91;
const BEACON: u8 = 92;
const LOOP: u8 = 95;

/// How far it is from one link to the next.
const PITCH: f32 = 9.0;
/// How high the rails are, and how far apart.
const RAIL: f32 = 196.0;
const WIDE: f32 = 42.0;
/// Where the chains come out of the star, against the middle of that: two on either side, and the third behind.
const FROM: [Vec3; 3] = [Vec3::new(0.0, 183.0, -24.0), Vec3::new(0.0, 183.0, 24.0), Vec3::new(-33.0, 183.0, 0.0)];
/// The bucket hangs by two pins. All of it is said from the middle between those: here they are as it is drawn.
const PIN: Vec3 = Vec3::new(0.0, 55.0, 0.0);
/// How high over them the metal stands, where the lip is, where the third chain takes hold, and how high the yoke is.
const STANDS: f32 = 3.0;
const LIP: Vec3 = Vec3::new(35.0, 13.0, 0.0);
const TAIL: Vec3 = Vec3::new(-32.0, -37.0, 0.0);
const YOKE: f32 = 50.0;
const SHELL: [[f32; 2]; 8] = [[0.0, -41.0], [18.0, -41.0], [21.0, -38.0], [24.5, -16.0], [27.0, 13.0], [29.4, 13.0], [29.4, 15.6], [24.0, 15.6]];
const HOLLOW: [[f32; 2]; 6] = [[24.0, 15.6], [23.6, 8.0], [22.6, 2.0], [20.0, -20.0], [15.0, -34.0], [0.0, -36.0]];
/// How high the courses of it are that shine, from the pins.
const COURSE: [(f32, f32); 3] = [(-37.0, -26.0), (-26.0, -14.0), (-14.0, -4.0)];
const GLOWS: [u32; 5] = [0x9A3A14, 0xD8601E, 0xF89A40, 0xFFC868, 0xFFE0A0];

/// Where it takes the metal, and where it gives it; how high the pins are when it waits, and when it goes over somebody.
const IN: Vec3 = Vec3::new(-120.0, 64.0, 0.0);
const OUT: Vec3 = Vec3::new(120.0, 84.0, 0.0);
const LOW: f32 = 46.6;
const HIGH: f32 = 119.0;
/// How far it keeps out of the way of the crucible, whose lip hangs over it there.
const ASIDE: f32 = 12.0;
/// How high over the place it pours into the lip is when it begins to tip.
const ABOVE: f32 = 48.0;

/// One link of a chain, on a joint of its own.
fn link(m: &mut M, id: u8, at: Vec3, n: u8, big: f32) {
    m.joint(id, at.to_array(), |m| {
        let (u, w) = if n.is_multiple_of(2) { (Vec3::X, [big * 0.62, big * 0.8]) } else { (Vec3::Z, [big * 0.8, big * 0.62]) };
        for q in LR {
            m.taper((at + u * q * big - Vec3::Y * PITCH * 0.56).into(), (at + u * q * big + Vec3::Y * PITCH * 0.56).into(), w, w, 0.0, "brushed", OILED);
            m.taper((at - u * big + Vec3::Y * q * PITCH * 0.54).into(), (at + u * big + Vec3::Y * q * PITCH * 0.54).into(), [big * 0.7, big * 0.7], [big * 0.7, big * 0.7], 0.0, "brushed", W);
        }
    });
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    track(m, &k, on);
    m.joint(CRAB, [0.0, RAIL, 0.0], |m| {
        crab(m, &k, on);
        cabin(m, &k, on);
        m.ram(PUSH[0], PUSH[1], RAM[0].to_array(), RAM[1].to_array(), 1.8, k.joint, W);
        m.joint(SLED, [0.0, 191.5, 0.0], |m| {
            sled(m, &k);
            m.joint(STAR, [0.0, 184.0, 0.0], |m| {
                star(m, &k);
                for i in 0..3 {
                    let long = LINKS[i] as f32 * PITCH;
                    m.joint(CHAIN[i], FROM[i].to_array(), |m| {
                        for n in 0..LINKS[i] {
                            link(m, LINK[i] + n, FROM[i] - Vec3::Y * (long - (n as f32 + 0.5) * PITCH), n, if i == 2 { 1.7 } else { 2.5 });
                        }
                    });
                }
                m.joint(SWING, [0.0, FROM[0].y, 0.0], |m| {
                    m.joint(YAW, PIN.to_array(), |m| {
                        yoke(m, &k);
                        m.joint(BUCKET, PIN.to_array(), |m| bucket(m, &k, on));
                    });
                });
            });
        });
    });
}
/// What pushes the carriage across: from the truck on the far side to its edge.
const RAM: [Vec3; 2] = [Vec3::new(0.0, 193.0, 37.0), Vec3::new(0.0, 193.0, 17.0)];

/// A carriage that hangs on the two beams by four claws, and can go a little to the side on them.
fn sled(m: &mut M, k: &Skin) {
    let y = 191.6;
    m.taper([-19.0, y, 0.0], [19.0, y, 0.0], [4.0, 24.0], [4.0, 24.0], 0.0, k.plate, k.coat);
    for x in LR {
        m.taper([x * 18.0, y, -18.0], [x * 18.0, y, 18.0], [10.0, 3.6], [10.0, 3.6], 0.0, k.joint, W);
        for z in LR {
            // a claw on either side of the beam, and a wheel in each that runs on the edge of it
            m.horn(&[[x * 23.4, y - 1.0, z * 12.0], [x * 23.8, y + 5.0, z * 12.0], [x * 22.6, y + 9.6, z * 12.0], [x * 20.4, y + 11.6, z * 12.0]], &[2.0, 1.7, 1.4, 0.5], 4, k.bone, k.tint);
            m.round([x * 21.8, y + 3.4, z * 6.6], [x * 24.4, y + 3.4, z * 6.6], 2.6, 2.6, 6, "brushed", W);
        }
    }
    m.lathe([0.0, 186.6, 0.0], [0.0, 1.0, 0.0], &[[9.0, 0.0], [13.0, 0.6], [13.6, 3.4], [11.0, 4.0]], 10, k.joint, W);
    // what turns the ring: a motor on end, and a small wheel under it
    let o = [14.4, 0.0, 14.4];
    m.round([o[0], 189.4, o[2]], [o[0], 195.6, o[2]], 3.8, 3.2, 8, "greeble_dark", W);
    m.gut(&[[o[0], 195.0, o[2]], [10.0, 199.0, 19.0], [2.0, 198.0, 24.0], [-6.0, 196.0, 30.0]], 0.9, "cable_red", W);
    m.joint(PINION, [o[0], 187.6, o[2]], |m| m.cog([o[0], 187.6, o[2]], [0.0, 1.0, 0.0], 3.4, 2.6, 8, "brass", OILED));
}
/// Three arms on a ring with teeth, and at the end of each a mouth that a chain comes out of.
fn star(m: &mut M, k: &Skin) {
    m.lathe([0.0, 181.0, 0.0], [0.0, 1.0, 0.0], &[[0.0, 0.0], [7.0, 0.4], [11.0, 2.4], [11.6, 5.4]], 10, k.plate, k.coat);
    m.cog([0.0, 187.6, 0.0], [0.0, 1.0, 0.0], 15.0, 2.2, 17, "brass", OILED);
    for (i, p) in FROM.into_iter().enumerate() {
        let out = Vec3::new(p.x, 0.0, p.z).normalize();
        let o = Vec3::new(p.x, 184.0, p.z);
        m.bone((out * 8.0 + Vec3::Y * 184.0).into(), (o - out * 2.0).into(), 2.8, k.bone, k.tint);
        let wide = if i == 2 { 6.0 } else { 8.0 };
        m.taper([p.x, 180.6, p.z], [p.x, 187.0, p.z], [wide, wide], [wide * 0.72, wide * 0.72], 0.0, k.plate, k.coat);
        m.b(p.x, 179.6, p.z, wide + 1.0, 1.4, wide + 1.0, k.joint);
        // (a rib from each of them to the next, so that they do not give)
        let n = FROM[(i + 1) % 3];
        if i != 0 { m.horn(&[[p.x, 183.0, p.z], [(p.x + n.x) * 0.36, 182.0, (p.z + n.z) * 0.36], [n.x, 183.0, n.z]], &[1.1, 1.4, 1.1], 4, k.bone, k.tint.scale(0.92)); }
    }
}

/// How far out the wire is on which the cable runs.
const WIRE: f32 = -57.4;
/// A back along the ceiling, and ribs that come down from it and hold two rails.
fn track(m: &mut M, k: &Skin, on: bool) {
    m.spine([-157.0, 219.0, 0.0], [157.0, 219.0, 0.0], 22, 6.6, [0.0, -1.0, 0.0], 0.0, k.bone, k.tint.scale(0.9));
    for i in 0..9 {
        let x = (i as f32 - 4.0) * 37.0;
        // (one of them has been cut through, and mended with a plate)
        for q in LR {
            m.horn(&[[x, 219.0, q * 3.0], [x + 1.0, 221.0, q * 17.0], [x + 1.6, 218.0, q * 33.0], [x + 1.0, 210.0, q * 46.0], [x, 200.0, q * 49.0], [x, 192.0, q * 45.0]], &[2.4, 3.2, 3.1, 2.8, 2.6, 1.6], 5, k.bone, k.tint);
            if i == 3 && q > 0.0 {
                m.taper([x + 1.8, 215.5, q * 37.0], [x + 1.4, 207.0, q * 47.4], [7.6, 7.4], [7.2, 7.0], 0.0, "rust_plate", W);
            }
        }
    }
    for q in LR {
        let z = q * WIDE;
        m.b(0.0, RAIL - 8.0, z, 316.0, 1.8, 8.0, k.plate);
        m.b(0.0, RAIL - 6.2, z, 316.0, 5.0, 2.4, k.plate);
        m.b(0.0, RAIL - 1.2, z, 316.0, 1.2, 4.6, "brushed");
        for i in 0..17 {
            m.taper([(i as f32 - 8.0) * 18.5, RAIL - 6.4, z + q * 1.0], [(i as f32 - 8.0) * 18.5, RAIL - 1.0, z + q * 1.0], [1.2, 3.4], [1.2, 2.0], 0.0, k.joint, W);
        }
        for e in LR {
            // where it comes to an end, and what it runs up against if nobody stops it
            m.taper([e * 157.0, RAIL - 9.0, z], [e * 157.0, RAIL + 12.0, z], [3.4, 10.0], [3.4, 8.0], 0.0, k.plate, k.coat);
            m.round([e * 155.4, RAIL + 6.0, z], [e * 149.0, RAIL + 6.0, z], 2.4, 2.4, 7, "ribbed", W);
            m.round([e * 149.0, RAIL + 6.0, z], [e * 147.0, RAIL + 6.0, z], 3.4, 3.2, 8, "rubber", RUB);
            m.b(e * 158.0, RAIL - 5.0, 0.0, 3.0, 8.0, 88.0, k.joint);
        }
        // what runs along it (on the one side only as far as the crucible, that would have it down)
        let from = if q > 0.0 { 8 } else { 0 };
        let line: Vec<[f32; 3]> = (from..=17).map(|i| [(i as f32 - 8.5) * 18.2, RAIL - 10.4 - 2.6 * ((i % 2) as f32), q * (WIDE + 7.4)]).collect();
        m.horn(&line, &[1.5], 5, if q > 0.0 { k.hose } else { "bio_conduit" }, W);
        for i in from / 2..8 {
            let x = (i as f32 - 3.5) * 36.4;
            m.taper([x, RAIL - 7.4, q * (WIDE + 3.0)], [x, RAIL - 12.6, q * (WIDE + 7.4)], [1.6, 0.8], [2.0, 4.2], 0.0, k.joint, W);
        }
    }
    // a wire for the cable that goes along with it
    m.horn(&[[-156.0, RAIL + 9.0, WIRE], [156.0, RAIL + 9.0, WIRE]], &[0.5], 4, "brushed", W);
    for x in [-155.0f32, 155.0] {
        m.horn(&[[x, RAIL + 9.0, WIRE - 1.0], [x * 1.01, RAIL + 9.0, -42.0]], &[1.2], 5, k.joint, W);
    }
    for i in 0..7 {
        // (loops of it, that are drawn out and pushed together)
        let x = -155.0 + i as f32 * 20.0;
        let a = [x, RAIL + 9.0, WIRE];
        m.joint(LOOP + i, a, |m| {
            let at = |a: f32, y: f32, z: f32| [x + a, RAIL + y, WIRE - z];
            m.horn(&[at(0.0, 8.6, 0.0), at(1.2, -1.0, 0.2), at(5.0, -9.0, 0.4), at(10.0, -11.4, 0.5), at(15.0, -9.0, 0.4), at(18.8, -1.0, 0.2), at(20.0, 8.6, 0.0)], &[1.5], 5, "cable_black", W);
        });
    }
    bed_of_it(m, k, on);
    // ---- and on the floor, what it has lost on the way
    let look = m.s.clone();
    for i in 1..13 {
        let h = |n: i64| look.h(40 + i * 5 + n);
        let (x, z, r) = (-128.0 + i as f32 * 17.5 + 8.0 * h(0), (h(1) - 0.5) * 24.0, 3.0 + 5.0 * h(2));
        let (hot, from) = (on && h(4) > 0.45, m.q.len());
        // (it has run a little way, and set)
        m.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[r, 0.0], [r * 0.78, 0.7], [r * 0.3, 0.5 + 0.7 * h(3)], [0.0, 0.8]], 7, if hot { "slag" } else { "clinker" }, W);
        for q in &mut m.q[from..] {
            q.p = q.p.map(|v| Vec3::new(x + (v.x - x) * (1.0 + 0.7 * h(3)), v.y, z + (v.z - z) * (0.7 + 0.5 * h(1)) + (v.x - x) * 0.3 * (h(0) - 0.5)));
            q.uv = q.p.map(|v| Vec2::new(v.x, v.z) / 32.0);
        }
        if h(3) > 0.4 {
            m.lathe([x + r * 1.5, 0.0, z + r * (h(1) - 0.3) * 2.0], [0.0, 1.0, 0.0], &[[1.8, 0.0], [1.0, 0.6], [0.0, 0.6]], 5, "clinker", W);
        }
    }
}

/// Where it comes down when it is at home: a ring of brick with embers in it, and four horns that lead it in, one of them longer than the others. It has
/// come down there so often that each of them has been worn thin on the inside.
fn bed_of_it(m: &mut M, k: &Skin, on: bool) {
    let o = Vec3::new(IN.x, 0.0, -ASIDE);
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[30.0, 0.0], [29.4, 3.0], [25.6, 3.6], [24.4, 1.0]], 14, "soot_brick", W);
    m.glow = on;
    let from = m.q.len();
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[24.6, 1.0], [12.0, 0.5], [0.0, 0.4]], 10, if on { "ember" } else { "ash" }, if on { hx(0xB86038) } else { W });
    for q in &mut m.q[from..] {
        q.uv = q.p.map(|v| Vec2::new(v.x, v.z) / 32.0);
    }
    m.glow = false;
    for i in 0..4 {
        let (s, c) = ((i as f32 + 0.5) * TAU / 4.0).sin_cos();
        let (at, tall) = (|r: f32, y: f32| (o + Vec3::new(c * r, y, s * r)).to_array(), if i == 2 { 1.5 } else { 1.0 });
        m.horn(&[at(28.4, 1.0), at(27.8, 7.0), at(29.4, 13.0 * tall), at(33.6, 18.0 * tall)], &[3.6, 2.7, 2.1, 0.7], 6, k.bone, k.tint);
        m.taper(at(30.0, 0.7), at(29.4, 5.0), [8.0, 8.0], [5.4, 5.4], (i as f32 + 0.5) * -90.0, k.joint, W);
    }
}

/// What runs on the rails: four wheels, a drum for the two chains and a small one for the third.
fn crab(m: &mut M, k: &Skin, on: bool) {
    let y = RAIL;
    for q in LR {
        // a truck on either side, with its wheels in it
        m.taper([-30.0, y + 7.0, q * WIDE], [30.0, y + 7.0, q * WIDE], [8.6, 6.0], [8.6, 6.0], 0.0, k.plate, k.coat);
        m.bolts([-22.0, y + 7.0, q * (WIDE + 3.2)], [22.0, y + 7.0, q * (WIDE + 3.2)], 4, 1.5, [0.0, 0.0, q]);
        for (n, e) in LR.into_iter().enumerate() {
            let o = [e * 21.0, y + 5.4, q * WIDE];
            m.joint(WHEEL + n as u8 + if q > 0.0 { 2 } else { 0 }, o, |m| {
                m.lathe([o[0], o[1], o[2] - 1.4], [0.0, 0.0, 1.0], &[[0.0, -2.6], [5.4, -2.6], [5.4, 3.4], [7.0, 3.4], [7.0, 5.0], [0.0, 5.0]], 10, "steel", W);
                m.taper([o[0] - 3.0, o[1], o[2] - 4.4], [o[0] + 3.0, o[1], o[2] - 4.4], [1.4, 1.0], [1.4, 1.0], 0.0, k.joint, W);
            });
            // brushes that take the current, and a guard that pushes away whatever lies on the rail (before the cabin, where there is one)
            let e = if e > 0.0 && q < 0.0 { 2.14 } else { e };
            m.taper([e * 31.0, y + 5.0, q * WIDE], [e * 31.0 + e.signum() * 4.0, y + 0.6, q * WIDE], [6.0, 7.0], [2.0, 8.0], 0.0, "hazard", W);
        }
    }
    for x in [-18.0, 18.0] {
        m.taper([x, y + 4.0, -WIDE], [x, y + 4.0, WIDE], [7.0, 8.0], [7.0, 8.0], 0.0, k.plate, k.coat);
    }
    m.spine([-14.0, y + 9.0, -34.0], [-14.0, y + 9.0, 34.0], 7, 4.4, [0.0, 1.0, 0.0], 0.0, k.bone, k.tint);
    // the drum, and the wheel that turns it
    for q in LR {
        m.taper([8.0, y - 2.0, q * 35.0], [8.0, y + 11.0, q * 35.0], [12.0, 3.4], [7.0, 3.0], 0.0, k.joint, W);
    }
    m.joint(DRUM, [8.0, y + 5.0, 0.0], |m| {
        m.horn(&[[8.0, y + 5.0, -33.0], [8.0, y + 5.0, 33.0]], &[6.4], 10, "ribbed", W);
        m.horn(&[[8.0, y + 5.0, -36.6], [8.0, y + 5.0, 36.6]], &[2.0], 6, "brushed", W);
        m.cog([8.0, y + 5.0, 0.0], [0.0, 0.0, 1.0], 8.2, 4.0, 13, "brass", OILED);
    });
    m.joint(SMALL, [-33.0, y + 2.0, 0.0], |m| {
        m.horn(&[[-33.0, y + 2.0, -8.0], [-33.0, y + 2.0, 8.0]], &[5.0], 9, "ribbed", W);
        m.cog([-33.0, y + 2.0, 9.4], [0.0, 0.0, 1.0], 6.0, 2.4, 10, "brass", OILED);
    });
    for q in LR {
        m.taper([-20.0, y + 5.0, q * 12.0], [-36.0, y + 2.0, q * 12.0], [6.0, 3.0], [5.0, 3.0], 0.0, k.joint, W);
    }
    // what drives it, in a case that has been open for years
    m.round([22.0, y + 9.0, -14.0], [22.0, y + 9.0, 10.0], 5.6, 5.6, 9, "greeble_dark", W);
    m.round([22.0, y + 9.0, 10.0], [22.0, y + 9.0, 15.0], 6.4, 5.0, 9, k.joint, W);
    m.gut(&[[22.0, y + 13.0, -8.0], [14.0, y + 14.0, -16.0], [-4.0, y + 12.0, -20.0], [-20.0, y + 10.0, -14.0], [-32.0, y + 7.0, -8.0]], 1.2, k.hose, RUB);
    m.gut(&[[24.0, y + 4.0, 12.0], [29.0, y - 2.0, 18.0], [27.0, y - 5.0, 25.0], [12.0, y - 2.0, 31.0]], 1.0, "cable_red", W);
    m.horn(&[[-10.0, y + 9.0, -WIDE], [-10.0, y + 12.0, -50.0], [-10.0, y + 9.4, WIRE]], &[1.4, 1.1, 1.6], 5, k.joint, W);
    // a light that goes round when it goes over somebody
    let x = 19.0;
    m.taper([x - 6.0, y + 9.6, -39.0], [x + 1.0, y + 9.8, -34.0], [6.0, 1.6], [7.0, 1.6], 0.0, k.joint, W);
    m.round([x, y + 9.6, -34.0], [x, y + 12.4, -34.0], 3.4, 3.0, 8, k.joint, W);
    m.joint(BEACON, [x, y + 12.0, -34.0], |m| {
        if on { m.glow(x, y + 12.0, -34.0, 3.4, 3.6, 3.4, "lamp_warm", hx(0xFF9030)) } else { m.b(x, y + 12.0, -34.0, 3.4, 3.6, 3.4, "glass_dark") }
        m.b(x, y + 12.0, -36.2, 4.4, 4.2, 0.8, k.joint);
    });
    // names, on a wire under it. They ring a little when it moves
    m.horn(&[[-16.0, y - 0.4, 36.0], [0.0, y - 3.0, 36.4], [16.0, y - 0.4, 36.0]], &[0.4], 4, "brushed", W);
    for i in 0..9 {
        let x = (i as f32 - 4.0) * 3.4;
        let top = y - 3.0 + x.abs() * 0.1625;
        m.r(x, top - 1.7, 36.4, 2.0, 3.6, 0.3, [0.0, 12.0 * m.s.h(i), 16.0 * (m.s.h(i + 20) - 0.5)], if i % 4 == 1 { "brass" } else { "brushed" }, W);
    }
}

/// Where the middle of the cabin is, against what it hangs from: on the side people are on, and ahead of the bucket.
const SITS: Vec3 = Vec3::new(47.0, 146.0, -44.0);
/// A seat, and levers, and windows: hung beside the bucket, for somebody to look down from, and not at what they carry but at whoever is about. There is
/// nobody in it.
fn cabin(m: &mut M, k: &Skin, on: bool) {
    let (cx, mid) = (SITS.x, SITS.z);
    let (lo, hi, z0, z1) = (122.0, 170.0, mid - 11.0, mid + 11.0);
    // it hangs by four long bones, two on this side of the rail and two on that
    m.taper([26.0, RAIL + 7.0, mid], [cx + 17.0, RAIL + 7.0, mid], [7.0, 24.0], [5.0, 22.0], 0.0, k.plate, k.coat);
    for x in LR {
        for z in [z0 + 1.0, z1 - 1.0] {
            m.bone([cx + x * 12.0, RAIL + 8.0, z], [cx + x * 13.6, hi - 1.0, z], 1.9, k.bone, k.tint);
            m.horn(&[[cx + x * 14.6, hi, z], [cx + x * 15.6, 150.0, z + (z - mid) * 0.05], [cx + x * 13.0, lo, z]], &[1.5, 1.8, 1.5], 5, k.bone, k.tint);
        }
        // glass at the sides, and one of the panes is out
        if x > 0.0 { m.film([[cx + 14.8, 164.0, z0 + 2.0], [cx + 15.0, 142.0, z0 + 2.0], [cx + 15.0, 142.0, z1 - 2.0], [cx + 14.8, 164.0, z1 - 2.0]], "glass_frost", hx(0x9A8A70)) }
        m.film([[cx + x * 14.6, 142.0, z0 + 1.0], [cx + x * 13.0, lo + 1.0, z0 + 1.0], [cx + x * 13.0, lo + 1.0, z1 - 1.0], [cx + x * 14.6, 142.0, z1 - 1.0]], k.plate, k.coat);
        m.b(cx + x * 14.9, 141.0, mid, 1.4, 1.8, z1 - z0 - 2.0, k.joint);
    }
    // its roof, and its floor
    m.taper([cx, hi - 1.0, mid], [cx, hi + 4.0, mid], [32.0, 24.0], [22.0, 15.0], 0.0, k.plate, k.coat);
    m.taper([cx, lo - 2.0, mid], [cx, lo + 1.0, mid], [22.0, 17.0], [28.0, 23.0], 0.0, k.plate, k.coat);
    m.b(cx, lo + 1.0, mid, 25.0, 0.8, 20.0, "tread_plate");
    // in front: a shield as high as somebody's breast, scorched; behind: a wall
    m.film([[cx - 14.0, 146.0, z0 + 0.6], [cx - 12.8, lo, z0 + 0.6], [cx + 12.8, lo, z0 + 0.6], [cx + 14.0, 146.0, z0 + 0.6]], "scorched", W);
    m.b(cx, 146.0, z0 + 0.8, 29.0, 1.8, 1.8, k.joint);
    for x in [-5.0, 5.0] {
        m.horn(&[[cx + x, 147.0, z0 + 0.8], [cx + x * 1.1, 158.0, z0 - 0.4], [cx + x, hi, z0 + 0.8]], &[0.9], 4, k.joint, W);
    }
    m.film([[cx + 14.0, 152.0, z1 - 0.6], [cx + 12.8, lo, z1 - 0.6], [cx - 12.8, lo, z1 - 0.6], [cx - 14.0, 152.0, z1 - 0.6]], k.plate, k.coat);
    m.film([[cx + 14.0, 167.0, z1 - 0.8], [cx + 14.0, 152.0, z1 - 0.8], [cx - 14.0, 152.0, z1 - 0.8], [cx - 14.0, 167.0, z1 - 0.8]], "glass_frost", hx(0x8A7A60));
    m.b(cx, 151.0, z1 - 0.6, 29.0, 1.8, 1.8, k.joint);
    // and ribs round the back of it, from the one side to the other
    for (i, y) in [129.0f32, 139.0, 158.0].into_iter().enumerate() {
        let w = [15.0, 16.4, 16.0][i];
        m.horn(&[[cx - w, y + 1.0, mid + 2.0], [cx - w * 0.92, y, z1 + 0.6], [cx - w * 0.5, y - 1.4, z1 + 2.6], [cx, y - 2.0, z1 + 3.2], [cx + w * 0.5, y - 1.4, z1 + 2.6], [cx + w * 0.92, y, z1 + 0.6], [cx + w, y + 1.0, mid + 2.0]], &[0.8, 1.5, 1.5, 1.7, 1.5, 1.5, 0.8], 5, k.bone, k.tint);
    }
    m.taper([cx, lo - 1.0, z1 + 2.4], [cx, 164.0, z1 + 2.2], [2.6, 2.4], [2.0, 2.0], 0.0, k.bone, k.tint.scale(0.9));
    // a seat, worn through; and the belt across it is done up
    let sx = cx + 1.0;
    m.b(sx, lo + 1.8, mid + 3.0, 4.0, 9.0, 4.0, k.joint);
    m.taper([sx, lo + 10.6, mid + 2.6], [sx, lo + 13.0, mid + 2.6], [13.0, 10.0], [12.0, 9.0], 0.0, "leather", hx(0xA89488));
    m.taper([sx, lo + 13.0, mid + 7.4], [sx, lo + 31.0, mid + 8.4], [12.0, 2.6], [9.0, 2.0], 0.0, "leather", hx(0xA89488));
    m.horn(&[[sx - 6.4, lo + 13.6, mid + 6.0], [sx - 4.0, lo + 17.0, mid - 1.6], [sx + 4.0, lo + 17.0, mid - 1.6], [sx + 6.4, lo + 13.6, mid + 6.0]], &[0.8], 4, "sackcloth", hx(0x8A7A60));
    m.b(sx, lo + 15.8, mid - 2.4, 2.2, 2.2, 1.0, "brass");
    // the levers, each with its glove
    m.taper([cx, lo + 1.8, mid - 6.6], [cx, lo + 20.0, mid - 6.6], [18.0, 4.0], [18.0, 5.0], 0.0, "greeble_dark", W);
    for i in 0..3u8 {
        let a = Vec3::new(cx + i as f32 * 7.0 - 7.0, lo + 20.0, mid - 6.6);
        m.joint(LEVER + i, a.to_array(), |m| {
            m.horn(&[a.to_array(), (a + Vec3::new(0.0, 9.0, 1.0)).to_array()], &[0.7, 0.6], 5, "brushed", W);
            if i == 1 { return m.round((a + Vec3::new(0.0, 8.6, 1.0)).into(), (a + Vec3::new(0.0, 11.0, 1.2)).into(), 1.4, 1.1, 6, "red_lacquer", W) }
            // a hand's worth of leather round the knob: four fingers in front, a thumb behind, and a cuff that stands open
            let c = a + Vec3::new(0.0, 9.6, 1.2);
            m.taper((c - Vec3::Z * 1.6).into(), (c + Vec3::new(0.0, 0.6, 2.4)).into(), [4.0, 3.0], [3.4, 2.6], 0.0, "leather", W);
            for n in 0..4 {
                let f = c + Vec3::new((n as f32 - 1.5) * 0.98, 0.9, -1.4);
                m.horn(&[f.to_array(), (f + Vec3::new(0.0, 0.2, -1.5)).to_array(), (f + Vec3::new(0.0, -1.8, -1.6)).to_array()], &[0.58, 0.56, 0.5], 4, "leather", hx(0xE8D8D0));
            }
            m.horn(&[(c + Vec3::new(0.0, 0.6, 2.0)).to_array(), (c + Vec3::new(0.0, 1.6, 5.0)).to_array(), (c + Vec3::new(0.0, 2.0, 7.4)).to_array()], &[1.5, 1.6, 2.2], 6, "leather", hx(0xD0C0B8));
        });
    }
    // a lamp over the seat, and a coat on a hook behind it
    if on { m.glow(sx, hi - 3.4, mid + 1.0, 6.0, 2.6, 4.0, "lamp_warm", W) } else { m.b(sx, hi - 3.4, mid + 1.0, 6.0, 2.6, 4.0, "glass_dark") }
    let h = [cx - 10.0, 163.0, z1 - 2.0];
    m.horn(&[[cx - 10.0, 164.0, z1 - 0.4], h], &[0.6], 4, "brass", W);
    m.joint(COAT, h, |m| {
        m.taper([h[0], 163.4, h[2]], [h[0], 142.0, h[2] - 1.4], [3.4, 1.6], [8.4, 4.0], 0.0, "cloth_twill", hx(0x4A4038));
        m.taper([h[0] + 2.2, 160.6, h[2]], [h[0] + 4.4, 146.0, h[2] - 1.0], [2.6, 1.6], [2.2, 1.8], 0.0, "cloth_twill", hx(0x443A34));
    });
    // a door that does not shut, on the side one climbs in by
    let h = [cx - 15.2, 142.0, z1 - 1.6];
    m.joint(DOOR, h, |m| {
        m.film([[cx - 15.6, 164.0, z1 - 1.6], [cx - 14.2, lo + 2.0, z1 - 1.6], [cx - 14.2, lo + 2.0, z0 + 2.0], [cx - 15.6, 164.0, z0 + 2.0]], k.plate, k.coat.scale(0.9));
        m.b(cx - 15.8, 141.0, z0 + 4.0, 1.4, 3.0, 1.0, "brass");
    });
    // ---- the lamp under it, that is for looking at whoever is down there
    let o = Vec3::new(cx, lo - 9.0, z0 + 3.0);
    m.joint(LAMP[0], (o + Vec3::Y * 6.0).to_array(), |m| {
        m.round((o + Vec3::Y * 8.0).into(), (o + Vec3::Y * 3.0).into(), 2.0, 1.6, 7, k.joint, W);
        for q in LR {
            m.taper((o + Vec3::new(q * 1.0, 3.6, 0.0)).into(), (o + Vec3::X * q * 5.4).into(), [1.2, 2.0], [1.2, 1.8], 0.0, k.joint, W);
        }
        m.joint(LAMP[1], o.to_array(), |m| {
            m.lathe(o.to_array(), [0.0, 0.0, -1.0], &[[0.0, -5.6], [3.4, -4.6], [5.4, 0.0], [6.0, 4.0], [5.0, 4.0], [4.4, 1.0]], 9, k.plate, k.coat);
            m.horn(&[(o - Vec3::X * 6.4).to_array(), (o + Vec3::X * 6.4).to_array()], &[1.0], 5, "brass", W);
            m.glow = on;
            m.round((o - Vec3::Z * 1.0).into(), (o - Vec3::Z * 2.4).into(), 4.4, 4.2, 8, if on { "lamp_white" } else { "glass_dark" }, if on { hx(0xFFF0D0) } else { W });
            m.glow = false;
        });
    });
}

/// What the two chains take hold of: a pair of collar bones, and two long arms that end in a hook. The bucket lies in the hooks by its pins.
fn yoke(m: &mut M, k: &Skin) {
    let at = |x: f32, y: f32, z: f32| [x, PIN.y + y, z];
    m.horn(&[at(0.0, YOKE - 3.0, -36.0), at(0.0, YOKE + 1.0, -26.0), at(0.0, YOKE - 2.0, -10.0), at(0.0, YOKE - 4.0, 0.0), at(0.0, YOKE - 2.0, 10.0), at(0.0, YOKE + 1.0, 26.0), at(0.0, YOKE - 3.0, 36.0)], &[3.0, 4.8, 3.2, 3.8, 3.2, 4.8, 3.0], 7, k.bone, k.tint);
    m.taper(at(0.0, YOKE - 9.0, 0.0), at(0.0, YOKE + 3.0, 0.0), [9.0, 9.0], [7.0, 12.0], 0.0, k.plate, k.coat);
    m.bolts(at(-4.6, YOKE - 3.0, -3.4), at(-4.6, YOKE - 3.0, 3.4), 2, 1.5, [-1.0, 0.0, 0.0]);
    for q in LR {
        m.round(at(-3.0, YOKE + 5.0, q * 24.0), at(3.0, YOKE + 5.0, q * 24.0), 3.0, 3.0, 8, k.joint, W);
        let z = q * 34.0;
        m.horn(&[at(0.0, YOKE - 1.0, z), at(-0.6, YOKE - 12.0, z + q * 1.0), at(-1.0, 26.0, z + q * 1.2), at(-1.0, 12.0, z), at(-4.4, 5.0, z), at(-6.4, -2.0, z), at(-3.0, -8.4, z), at(3.4, -7.6, z), at(6.2, -1.0, z), at(5.4, 4.0, z)], &[4.2, 3.4, 2.7, 3.2, 3.2, 3.2, 3.2, 2.9, 2.2, 0.8], 6, k.bone, k.tint);
        // a plate along the outside of the arm, and how many times it has gone, scratched into that
        m.taper(at(-0.6, YOKE - 9.0, z + q * 3.4), at(-1.0, 18.0, z + q * 3.4), [7.0, 2.0], [5.0, 1.6], 0.0, k.plate, k.coat);
    }
}

/// The bucket, said from its pins.
fn bucket(m: &mut M, k: &Skin, on: bool) {
    let at = |x: f32, y: f32, z: f32| [x, PIN.y + y, z];
    m.lathe(PIN.to_array(), [0.0, 1.0, 0.0], &SHELL, 16, "scorched", W);
    for (i, q) in HOLLOW.windows(2).enumerate() {
        m.glow = on;
        m.lathe(PIN.to_array(), [0.0, 1.0, 0.0], q, 16, "fire_brick", if on { hx(GLOWS[i]) } else { hx(0x8A7060) });
    }
    m.glow = false;
    for (y, r) in [(-33.0, 22.0), (-13.0, 25.2)] {
        m.lathe(at(0.0, y, 0.0), [0.0, 1.0, 0.0], &[[r - 1.6, 0.0], [r + 1.0, 0.3], [r + 1.2, 3.0], [r - 1.2, 3.4]], 16, k.joint, W);
    }
    // the belt that the pins are in
    m.lathe(PIN.to_array(), [0.0, 1.0, 0.0], &[[25.4, -5.0], [28.6, -4.0], [28.8, 4.0], [26.0, 5.0]], 16, k.plate, k.coat);
    for q in LR {
        m.round(at(0.0, 0.0, q * 27.0), at(0.0, 0.0, q * 30.6), 8.0, 6.4, 9, k.plate, k.coat);
        m.round(at(0.0, 0.0, q * 30.0), at(0.0, 0.0, q * 37.0), 3.6, 3.6, 8, "brushed", OILED);
        m.round(at(0.0, 0.0, q * 36.2), at(0.0, 0.0, q * 37.7), 4.6, 4.0, 8, k.joint, W);
    }
    // cracks in it, that shine while there is metal behind them
    let look = m.s.clone();
    for (n, (y0, y1)) in COURSE.into_iter().enumerate() {
        m.joint(CRACK + n as u8, at(0.0, (y0 + y1) * 0.5, 0.0), |m| {
            m.glow = on;
            for i in 0..8 {
                let bend = |y: f32| (look.h(300 + i * 11 + (y * 0.5) as i64) - 0.5) * 0.42;
                let on_it = |y: f32, w: f32| { let a = i as f32 * TAU / 8.0 + bend(y); let r = 21.0 + (y + 38.0) * 0.16 + 0.5; let (s, c) = a.sin_cos(); at(c * r - s * w, y, s * r + c * w) };
                let mid = (y0 + y1) * 0.5;
                for (lo, hi, a, b) in [(y0, mid, 0.5, 1.2), (mid, y1, 1.2, 0.6)] {
                    m.decal([on_it(hi, -b), on_it(lo, -a), on_it(lo, a), on_it(hi, b)], "melt", W);
                }
            }
            m.glow = false;
        });
    }
    // ribs, up from under it
    for i in 0..8 {
        let a = (i as f32 + 0.5) * TAU / 8.0;
        let (s, c) = a.sin_cos();
        let r = |r: f32, y: f32| at(c * r, y, s * r);
        m.horn(&[r(6.0, -42.6), r(18.0, -43.0), r(23.4, -36.0), r(27.0, -14.0), r(29.4, 6.0), r(30.4, 13.0)], &[1.4, 2.2, 2.2, 2.0, 1.7, 0.8], 5, k.bone, k.tint.scale(0.92 + 0.08 * (i % 2) as f32));
    }
    // ---- the bricks round the rim. Each has been let in on end. A few are out
    let look = m.s.clone();
    for i in 0..19 {
        let a = (i as f32 + 1.9) / 21.8 * TAU;
        if matches!(i, 6 | 13) { continue }
        let (s, c) = a.sin_cos();
        let h = |n: i64| look.h(200 + i * 3 + n);
        let (tall, out) = (5.0 + 3.4 * h(0), 0.8 * (h(1) - 0.5));
        m.taper(at(c * 26.2, 14.4, s * 26.2), at(c * (26.0 + out), 15.4 + tall, s * (26.0 + out)), [6.4, 5.2], [4.6, 3.4], -a.to_degrees() + 90.0, if i % 5 == 2 { "clinker" } else { "fire_brick" }, if on { hx(0xF0C8A0) } else { hx(0xC0B0A0) });
    }
    // the lip: two jaws and what lies between them
    for q in LR {
        m.horn(&[at(19.0, 13.0, q * 17.0), at(26.0, 14.0, q * 12.6), at(32.0, 15.4, q * 8.0), at(37.0, 14.6, q * 4.2)], &[4.0, 4.0, 3.0, 1.4], 6, k.bone, k.tint);
    }
    m.taper(at(23.0, 6.6, 0.0), at(35.0, 11.4, 0.0), [7.0, 21.0], [2.4, 9.0], 0.0, k.plate, k.coat);
    m.glow = on;
    m.film([at(22.0, 12.0, -8.4), at(22.0, 12.0, 8.4), at(35.4, 13.2, 3.8), at(35.4, 13.2, -3.8)], "fire_brick", if on { hx(0xE06A20) } else { hx(0x8A7060) });
    m.joint(RILL, at(20.0, 12.0, 0.0), |m| {
        m.film([at(20.0, 12.4, -6.4), at(20.0, 12.4, 6.4), at(35.6, 13.8, 3.0), at(35.6, 13.8, -3.0)], "melt", W);
        m.film([at(35.6, 13.8, -3.0), at(35.6, 13.8, 3.0), at(37.0, 10.4, 2.6), at(37.0, 10.4, -2.6)], "melt", W);
    });
    m.glow = false;
    for (z, l) in [(-3.4, 13.0), (-0.6, 21.0), (2.4, 9.0)] {
        // what has run down it on that side
        m.taper(at(35.0, 11.0, z), at(35.0 - l * 0.55, 11.0 - l, z * 1.3), [2.2, 2.6], [1.0, 1.0], 0.0, if on { "slag" } else { "clinker" }, W);
    }
    // where the third chain takes hold; a plate over a hole that was burnt in it; and a number
    m.taper(at(-19.0, -39.0, 0.0), at(TAIL.x + 2.0, TAIL.y, 0.0), [5.0, 9.0], [3.0, 5.0], 0.0, k.joint, W);
    m.lathe([TAIL.x, PIN.y + TAIL.y, -1.4], [0.0, 0.0, 1.0], &[[1.6, 0.0], [3.6, 0.0], [3.6, 2.8], [1.6, 2.8]], 8, "brushed", W);
    let (o, w) = (Vec3::new(0.42, 0.0, -0.9).normalize(), Vec3::new(0.9, 0.0, 0.42).normalize());
    let on_it = |x: f32, y: f32, r: f32| (PIN + o * r + w * x + Vec3::Y * y).to_array();
    m.taper(on_it(0.0, -28.0, 22.6), on_it(0.0, -16.0, 24.6), [15.0, 3.4], [16.0, 3.4], -25.0, "rust_plate", W);
    m.bolts(on_it(-6.0, -18.0, 26.2), on_it(6.0, -18.0, 26.2), 3, 1.3, o.to_array());
    // on the underside, where nobody sees it who is not right under it, somebody has kept count
    m.decal([at(-9.0, -41.4, 9.0), at(9.0, -41.4, 9.0), at(9.0, -41.4, -9.0), at(-9.0, -41.4, -9.0)], "tally", IVORY);
    // ---- what is in it: metal; and when that is gone, what is left of it, with a skin on it
    m.joint(MELT, at(0.0, STANDS, 0.0), |m| {
        m.joint(SKIN, at(0.0, STANDS, 0.0), |m| {
            m.glow = on;
            let from = m.q.len();
            m.lathe(at(0.0, STANDS, 0.0), [0.0, 1.0, 0.0], &[[23.6, -0.4], [14.0, 0.3], [0.0, 0.0]], 12, if on { "melt" } else { "slag" }, W);
            for q in &mut m.q[from..] {
                q.uv = q.p.map(|v| Vec2::new(v.x, v.z) / 32.0);
            }
            m.glow = false;
            for i in 0..5 {
                let (s, c) = (i as f32 * 1.3).sin_cos();
                let (a, t) = (Vec3::new(c * 17.0, PIN.y + STANDS + 0.2, s * 17.0), Vec3::new(-s, 0.0, c));
                m.taper((a - t * 4.0).into(), (a + t * 3.4).into(), [4.6, 1.2], [2.4, 0.8], 0.0, "slag", W);
            }
        });
    });
    m.joint(CRUST, at(0.0, -9.0, 0.0), |m| {
        let from = m.q.len();
        m.lathe(at(0.0, -9.0, 0.0), [0.0, 1.0, 0.0], &[[21.8, 2.4], [15.0, 0.6], [7.0, -1.2], [0.0, 0.4]], 10, "slag", W);
        for q in &mut m.q[from..] {
            q.uv = q.p.map(|v| Vec2::new(v.x, v.z) / 32.0);
        }
        for (x, z, w) in [(-7.0, 5.0, 8.0), (6.0, -7.0, 6.0), (9.0, 8.0, 5.0)] {
            m.taper(at(x, -9.4, z), at(x * 0.9, -5.0, z), [w * 1.4, w], [w * 0.5, w * 0.5], 30.0 * x, "clinker", W);
        }
    });
}

// ---------------------------------------------------------------------------------------- what it does

/// The places it may stop at, and the two ends of its way. (A beat has only a byte to say from where to where in.)
const HOME: u8 = 0;
const THERE: u8 = 15;
/// How far along each of them is: none of them before it is past the crucible.
fn place_of(i: u8) -> f32 {
    match i { HOME => IN.x, THERE => OUT.x - LIP.x, i => -24.0 + 12.0 * i as f32 }
}
/// How long it takes from the one to the other: so many texels a second, and it is never in a hurry.
fn long(from: u8, to: u8) -> f32 {
    1.5 + (place_of(to) - place_of(from)) / 44.0
}

fn carrying(l: &Cargo, r: &mut Rng, slow: f32) -> Vec<Beat> {
    let k = 1.0 + 0.7 * slow;
    let mut v = vec![Beat::new(TAKE, r.range(1.8, 2.6)), Beat::new(LIFT, r.range(3.0, 4.0) * k)];
    let mut at = HOME;
    let mut next = 1 + r.below(4) as u8;
    for n in 0..if slow > 0.5 { 2 + r.below(2) } else { 1 + r.below(2) } {
        v.push(Beat::of(GO, at << 4 | next, long(at, next) * r.range(0.95, 1.2) * k));
        // (what is only a shell nobody has to be shown)
        let shell = !l.soul && matches!(l.sort, Sort::Body | Sort::Head);
        if !shell && (n == 0 || r.chance(0.7)) || shell && r.chance(0.25) {
            v.push(Beat::of(PAUSE, next << 4 | r.below(3) as u8, r.range(2.2, 4.4) * k * if l.soul { 1.3 } else { 1.0 }));
        }
        if r.chance(0.35) {
            v.push(Beat::of(JERK, next << 4 | r.below(2) as u8, r.range(1.4, 2.0)));
        }
        at = next;
        next += 2 + r.below(2) as u8;
        if next > 8 { break }
    }
    v.push(Beat::of(GO, at << 4 | THERE, long(at, THERE) * r.range(0.95, 1.2) * k));
    v.push(Beat::new(STEADY, r.range(1.4, 2.4) * k));
    v.push(Beat::new(TIP, r.range(3.6, 4.6) * k).does(Does::Gives(0, 1)).at(0.60));
    v.push(Beat::of(DRAIN, 1 + r.below(3) as u8, r.range(1.8, 3.0)));
    v.push(Beat::new(RIGHT, r.range(2.2, 2.8)));
    v.push(Beat::new(BACK, r.range(5.0, 6.4)));
    v.push(Beat::new(DOWN, r.range(2.8, 3.6)));
    v
}
fn carry(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    carrying(l, r, 0.0)
}
fn slowly(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    carrying(l, r, 1.0)
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        TAKE => Touch::Taken,
        LIFT | GO | STEADY => Touch::Carried,
        PAUSE => Touch::Waits,
        JERK => Touch::Held,
        TIP if b.when >= 0.0 => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// How much whoever looks on is in its way: 1 right under it, and nothing a few steps aside.
fn under(c: &Cue) -> (f32, Vec3) {
    c.eye.map_or((0.0, Vec3::ZERO), |e| {
        let aside = 1.0 - ((e.z.abs() - 44.0) / 46.0).clamp(0.0, 1.0);
        let along = 1.0 - ((e.x - 20.0).abs() - 54.0).clamp(0.0, 40.0) / 40.0;
        (ease(aside) * ease(along), e)
    })
}
/// How far along its way one of its places is. Where it was going to stop anyhow, unless there is somebody to stop over.
fn stop(c: &Cue, i: u8) -> f32 {
    let at = place_of(i);
    if matches!(i, HOME | THERE) {
        return at;
    }
    let (k, e) = under(c);
    at + (e.x.clamp(-14.0, 66.0) - at) * k
}
/// How all of it hangs: where what it runs on is, where the pins are, how far it swings, turns and has tipped.
struct Hangs {
    x: f32,
    pin: f32,
    swing: f32,
    yaw: f32,
    tip: f32,
}
impl Hangs {
    /// As long as it is under the lip of the crucible, or beside it, there is a way it has to hang there; and past it there is not.
    fn near(&self) -> f32 {
        1.0 - ease(((self.x + 48.0) / 32.0).clamp(0.0, 1.0))
    }
    /// So far to the side: the carriage goes across.
    fn aside(&self) -> f32 {
        ASIDE * self.near()
    }
    /// And so far round: down there it holds its mouth out to whoever feeds it, and has its arms to either side; and it goes up past that lip with a
    /// shoulder first. The star turns it.
    fn round(&self) -> f32 {
        -(45.0 + 35.0 * ease(((72.0 - self.pin) / 22.0).clamp(0.0, 1.0))) * self.near()
    }
}
/// It swings, and less and less.
fn dies(t: f32, much: f32, every: f32, long: f32) -> f32 {
    much * (t * TAU / every).sin() * (-t / long).exp()
}
/// How far it has tipped: it takes hold, and leans, and leans, and then it goes.
fn tipped(k: f32) -> f32 {
    82.0 * ease(((k - 0.06) / 0.72).clamp(0.0, 1.0)).powf(0.9)
}
/// While it pours the lip is where it is, and everything else goes round that.
fn round_the_lip(tip: f32, above: f32) -> (f32, f32) {
    let v = Quat::from_rotation_z(-tip.to_radians()) * LIP;
    (OUT.x - v.x, OUT.y + above - v.y)
}
fn hangs(c: &Cue) -> Hangs {
    let b = &c.beat;
    let t = c.since();
    let breath = 0.5 * c.sway(0.21, 0.0);
    // (turning on its chains: a little to this side and to that; and as far round to whoever is there as it can, with its mouth where it has to be)
    let idly = 7.0 * c.sway(0.031, 0.0) + 4.0 * c.sway(0.083, 0.3);
    let free = Hangs { x: IN.x, pin: LOW, swing: 0.0, yaw: idly, tip: 0.0 };
    match b.what {
        IDLE => {
            let yaw = c.eye.map_or(idly, |e| { let d = e - Vec3::new(IN.x, 0.0, 0.0); let near = ease(1.0 - ((d.length() - 60.0) / 120.0).clamp(0.0, 1.0)); idly * (1.0 - 0.7 * near) + (d.x * 0.3).clamp(-24.0, 11.0) * near });
            Hangs { pin: LOW + breath, swing: 0.5 * c.sway(0.34, 0.1), yaw, ..free }
        }
        // it has been filled, and it is as if it only noticed now how heavy it is; and then the chains are drawn taut, one after the other
        TAKE => Hangs { pin: LOW - 0.9 * c.from(0.0, 0.2) + 0.5 * dies(t, 1.0, 0.7, 0.5), swing: 0.5 * c.sway(0.34, 0.1), yaw: idly * (1.0 - c.from(0.0, 0.8)), ..free },
        LIFT => {
            let taut = c.from(0.0, 0.14);
            Hangs { pin: LOW - 0.9 + taut * 0.8 + (HIGH - LOW + 0.1) * c.from(0.12, 1.0), swing: 1.0 * c.sway(0.36, 0.0) * c.from(0.2, 0.6), yaw: 3.0 * c.sway(0.1, 0.0) * c.from(0.0, 0.5), ..free }
        }
        GO => {
            let (from, to) = (stop(c, b.arg >> 4), stop(c, b.arg & 15));
            // it hangs back when what it hangs from sets off, and goes on when that stops
            let hard = ((to - from) / (b.secs * b.secs) * 1.15).clamp(-9.0, 9.0);
            Hangs { x: from + (to - from) * ease(c.k), pin: HIGH + breath, swing: -hard * (c.k * TAU).sin() + 1.2 * c.sway(0.36, 0.0) * hump(c.k), yaw: 3.0 * c.sway(0.1, 0.0), tip: 0.0 }
        }
        PAUSE => {
            // over somebody. It comes down to see, and leans a little to that side
            let low = c.over(0.12, 0.42, 0.72, 0.98);
            let turn = [-1.0, 1.0, 0.4][(b.arg & 3).min(2) as usize];
            Hangs { x: stop(c, b.arg >> 4), pin: HIGH + breath * (1.0 - low) - (9.0 + 4.0 * under(c).0) * low, swing: dies(t, 5.0, 2.5, 1.6), yaw: 3.0 * c.sway(0.1, 0.0) + 24.0 * turn * low, tip: 7.0 * c.over(0.3, 0.5, 0.66, 0.85) }
        }
        JERK => {
            // something in it catches. What is in the bucket goes on for a moment by itself
            let kick = dies(t, 3.2, 0.34, 0.30) + dies((t - 0.7).max(0.0), 2.2, 0.30, 0.26);
            Hangs { x: stop(c, b.arg >> 4) + kick, pin: HIGH + breath - 1.6 * (dies(t, 1.0, 0.34, 0.3)).abs(), swing: dies(t, 6.4, 1.6, 0.9), yaw: 3.0 * c.sway(0.1, 0.0) + dies(t, 5.0, 0.9, 0.6), tip: 0.0 }
        }
        STEADY => { let (x, y) = round_the_lip(0.0, ABOVE); Hangs { x, pin: HIGH + (y - HIGH) * c.from(0.3, 1.0) + breath * (1.0 - c.k), swing: dies(t, 4.6, 2.5, 0.9) * (1.0 - c.from(0.5, 1.0)), yaw: 3.0 * c.sway(0.1, 0.0) * (1.0 - c.from(0.0, 0.8)), tip: 0.0 } }
        // (it comes lower while it leans, and not before: the bottom of it goes down on the other side, and there is the wheel)
        TIP => { let a = tipped(c.k); let (x, y) = round_the_lip(a, ABOVE * (1.0 - c.from(0.10, 0.70))); Hangs { x, pin: y, swing: 0.0, yaw: 0.0, tip: a } }
        DRAIN => {
            // shaken, as one shakes a cup
            let a = tipped(1.0) + 7.0 * c.from(0.0, 0.3);
            let n = b.arg.max(1) as f32;
            let knock = hump(((c.k * n).fract() * 3.0).min(1.0)) * (c.k < 0.96) as i32 as f32;
            let (x, y) = round_the_lip(a - 9.0 * knock, 2.0 * knock);
            Hangs { x, pin: y, swing: 0.0, yaw: 0.0, tip: a - 9.0 * knock }
        }
        RIGHT => { let a = (tipped(1.0) + 7.0) * (1.0 - c.from(0.0, 0.9)); let (x, y) = round_the_lip(a, ABOVE * c.from(0.05, 0.8)); Hangs { x, pin: y, swing: 0.0, yaw: 0.0, tip: a } }
        BACK => {
            // it is light now, and goes home at a trot
            let (from, y) = round_the_lip(0.0, ABOVE);
            let hard = ((IN.x - from) / (b.secs * b.secs) * 1.2).clamp(-12.0, 12.0);
            Hangs { x: from + (IN.x - from) * ease(c.k), pin: y + (HIGH - 6.0 - y) * c.from(0.0, 0.3), swing: -hard * (c.k * TAU).sin() + 2.0 * c.sway(0.4, 0.0) * hump(c.k), yaw: 8.0 * c.sway(0.14, 0.0) * hump(c.k), tip: 0.0 }
        }
        DOWN => Hangs { pin: HIGH - 6.0 + (LOW - HIGH + 6.0) * c.from(0.08, 0.95), swing: dies(t, -7.0, 2.2, 1.5) * (1.0 - c.from(0.6, 1.0)), yaw: idly * c.from(0.2, 1.0), ..free },
        _ => free,
    }
}
/// Is there anything in it that runs?
fn metal(c: &Cue) -> f32 {
    // (once it has been given away there is no load any more, and there is still metal in the air)
    let is = c.load.map_or(c.is(TIP) && c.done(), |l| l.sort == Sort::Metal) as i32 as f32;
    match c.beat.what { TAKE | LIFT | GO | PAUSE | JERK | STEADY | TIP => is, _ => 0.0 }
}
/// How high the brick is inside it, so far from the middle.
fn bed(r: f32) -> f32 {
    for q in HOLLOW.windows(2) {
        let (a, b) = (q[1], q[0]);
        if (a[0]..=b[0]).contains(&r) {
            return a[1] + (b[1] - a[1]) * (r - a[0]) / (b[0] - a[0]).max(1e-3);
        }
    }
    HOLLOW[0][1]
}
/// Where a level lies in it that stands so high in the middle and rises so steeply to the lip: from where to where, along the way it tips. The last of it is in
/// the corner, and when that is out as well it is said to be there still.
fn lies(high: f32, tan: f32) -> (f32, f32) {
    let over = |x: f32| high + x * tan - bed(x.abs());
    let mut ends: Option<(f32, f32)> = None;
    for i in 0..96 {
        let x = -24.0 + 0.5 * i as f32;
        let (a, b) = (over(x), over(x + 0.5));
        let at = if a > 0.0 && b > 0.0 { x + 0.5 } else if (a > 0.0) != (b > 0.0) { x + 0.5 * (a / (a - b)).clamp(0.0, 1.0) } else { continue };
        ends = Some((ends.map_or(at, |e| e.0), at));
    }
    ends.unwrap_or((HOLLOW[4][0], HOLLOW[4][0]))
}

fn pose(c: &Cue, j: &mut Joints) {
    let b = c.beat;
    let h = hangs(c);
    let full = metal(c);
    // ---- along the rails, and what turns because of that
    j.slide(CRAB, Vec3::X * (h.x + 1.1 * c.jam * (c.now * 21.0).sin()));
    for i in 0..4 {
        j.turn(WHEEL + i, Vec3::Z, -(h.x / 5.4).to_degrees());
    }
    j.slide(SLED, Vec3::NEG_Z * h.aside()).turn(STAR, Vec3::Y, h.round()).turn(PINION, Vec3::Y, -4.4 * h.round());
    j.ram(PUSH[0], PUSH[1], RAM[1] - RAM[0], j.point(CRAB, RAM[0].into()), j.point(SLED, RAM[1].into()));
    let wound = PIN.y - h.pin;
    j.turn(DRUM, Vec3::Z, (wound / 6.4).to_degrees()).turn(SMALL, Vec3::Z, ((wound - h.tip * 0.7) / 5.0).to_degrees());
    let far = h.x + 146.0;
    for i in 0..7 {
        let wide = (far / 7.0).max(2.0);
        let deep = (46.0f32 * 46.0 - (wide * 0.94).powi(2)).max(9.0).sqrt() * 0.5;
        j.slide(LOOP + i, Vec3::X * (i as f32 * (wide - 20.0))).size(LOOP + i, Vec3::new(wide / 20.0, deep / 20.0, 1.0));
        j.turn(LOOP + i, Vec3::X, 5.0 * c.sway(0.3, i as f32 * 0.23));
    }

    // ---- the bucket: it swings from where the chains come out, and turns, and tips on its pins
    // (it swings along the rails, whichever way it is turned)
    let back = Quat::from_rotation_y(-h.round().to_radians());
    j.turn(SWING, back * Vec3::Z, h.swing).turn(SWING, Vec3::X, 0.7 * c.sway(0.29, 0.2));
    j.slide(YAW, Vec3::Y * (h.pin - PIN.y)).turn(YAW, Vec3::Y, h.yaw);
    j.turn(BUCKET, Vec3::Z, -h.tip + 0.8 * c.sway(0.23, 0.4));
    // what is in it stays level, and goes to the lip, and is less and less
    let lean = h.tip.clamp(0.0, 74.0).to_radians();
    let high = STANDS.min(LIP.y - LIP.x * lean.tan() + 1.0);
    let (rear, front) = lies(high, lean.tan());
    let (mid, half) = ((front + rear) * 0.5, (front - rear) * 0.5);
    let left = full * ease((half / 9.0).clamp(0.0, 1.0));
    let slop = if c.is(JERK) { dies(c.since(), 9.0, 0.8, 0.6) } else { -1.4 * h.swing + 1.2 * c.sway(0.5, 0.0) };
    // (and the last of it lies where it lay)
    let on = (high + mid * lean.tan()).max(bed(mid.abs()));
    j.slide(MELT, Vec3::new(mid, on - STANDS + 0.3 * c.sway(0.4, 0.0), 0.0)).turn(MELT, Vec3::Z, h.tip + slop);
    j.size(MELT, Vec3::new((half + 0.6) / lean.cos() / 23.6, 1.0, (half + 1.0).min(23.4) / 23.6 * (1.0 + 0.25 * (lean * 2.0).sin())) * left.max(0.02));
    j.turn(SKIN, Vec3::Y, c.t * 7.0);
    let runs = if c.is(TIP) { full * c.over(0.22, 0.34, 0.66, 0.90) } else { 0.0 };
    j.size(RILL, if runs < 0.03 { Vec3::splat(0.01) } else { Vec3::new((runs * 1.6).min(1.0), 1.0, 0.3 + 0.7 * runs) });
    for i in 0..3 {
        // (from below upwards, as it fills; and out of step with one another)
        let k = full * (0.9 + 0.1 * c.sway(0.7, i as f32 * 0.3)) * ease((left * 3.0 - i as f32 * 0.6).clamp(0.0, 1.0));
        let s = 0.93 + 0.07 * k;
        j.size(CRACK + i, Vec3::new(s, 1.0, s));
    }
    let old = match b.what { IDLE | DOWN | BACK | RIGHT => 1.0, DRAIN => c.from(0.2, 0.9), TAKE => 1.0 - c.from(0.0, 0.2), _ => if full > 0.0 { 0.0 } else { 1.0 } };
    j.size(CRUST, Vec3::new(0.02 + 0.98 * old, 1.0, 0.02 + 0.98 * old)).slide(CRUST, Vec3::Y * (4.0 * (1.0 - old) + 0.6 * c.sway(0.16, 0.0)));

    // ---- the chains. Each is as long as it has to be, and what is over is on the drum
    let ends = [j.point(YAW, [0.0, PIN.y + YOKE + 5.0, -24.0]), j.point(YAW, [0.0, PIN.y + YOKE + 5.0, 24.0]), j.point(BUCKET, (PIN + TAIL + Vec3::Y * 2.4).into())];
    for i in 0..3 {
        let from = j.point(STAR, FROM[i].into());
        let far = (ends[i] - from).length();
        j.aim(CHAIN[i], Vec3::NEG_Y, ends[i], 1.0);
        let long = LINKS[i] as f32 * PITCH;
        for n in 0..LINKS[i] {
            let down = (n as f32 + 0.5) * PITCH;
            let d = far - down;
            j.slide(LINK[i] + n, Vec3::NEG_Y * (d.max(0.0) - (long - down)));
            j.size(LINK[i] + n, Vec3::splat((d / 5.0 + 0.4).clamp(0.01, 1.0)));
        }
    }

    // ---- the cabin. Whatever it does, there is a lever for that
    let moves = match b.what { GO => hump(c.k).min(0.4) * 2.5, BACK => -hump(c.k).min(0.4) * 2.5, JERK => (c.since() * 14.0).sin() * (1.0 - c.k), _ => 0.0 };
    let lifts = match b.what { LIFT => c.over(0.02, 0.1, 0.9, 1.0), DOWN | STEADY => -c.over(0.02, 0.1, 0.9, 1.0), PAUSE => -0.6 * c.over(0.1, 0.2, 0.4, 0.5) + 0.6 * c.over(0.65, 0.75, 0.9, 1.0), _ => 0.0 };
    let tips = match b.what { TIP => c.over(0.02, 0.1, 0.8, 0.95), DRAIN => 0.6 * (c.k * b.arg as f32 * TAU).sin(), RIGHT => -c.over(0.02, 0.1, 0.8, 0.95), PAUSE => 0.4 * c.over(0.28, 0.36, 0.7, 0.85), _ => 0.0 };
    for (i, k) in [moves, tips, lifts].into_iter().enumerate() {
        // (they are never quite still. It is as if somebody had their hands on them, and waited)
        j.turn(LEVER + i as u8, Vec3::X, -26.0 * k + 2.0 * c.sway(0.17, i as f32 * 0.4)).turn(LEVER + i as u8, Vec3::Z, 2.0 * c.sway(0.11, i as f32 * 0.3));
    }
    j.turn(DOOR, Vec3::Y, 16.0 + 9.0 * c.sway(0.12, 0.0) + 2.4 * h.swing);
    j.turn(COAT, Vec3::Z, 1.6 * h.swing + 1.5 * c.sway(0.2, 0.2));
    j.turn(BEACON, Vec3::Y, c.t * if matches!(b.what, IDLE) { 0.0 } else { 260.0 });
    // and the lamp: on whoever is nearest; or down there, before it, where it is going
    let (near, eye) = (c.eye.is_some(), c.eye.unwrap_or(Vec3::ZERO));
    let ahead = Vec3::new(h.x + 40.0 * moves + 16.0 * c.sway(0.05, 0.0), 0.0, 8.0 * c.sway(0.07, 0.4));
    let onto = if near && matches!(b.what, IDLE | PAUSE | GO | LIFT) { eye } else if matches!(b.what, TIP | DRAIN) { OUT - Vec3::Y * 20.0 } else { ahead };
    // (and if it is somebody that it carries, and they say something, it turns round to them)
    let onto = if c.load.is_some_and(|l| l.soul) { onto.lerp(j.point(BUCKET, (PIN + Vec3::Y * 18.0).into()), c.voice.clamp(0.0, 1.0)) } else { onto };
    let d = onto - j.pivot(LAMP[1]);
    // (it looks out from under the cabin, over its own edge, wherever that is)
    j.turn(LAMP[0], Vec3::Y, (-d.x).atan2(-d.z).to_degrees());
    j.turn(LAMP[1], Vec3::X, d.y.atan2(d.x.hypot(d.z).max(1.0)).to_degrees());
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    if hand > 0 {
        return None;
    }
    let at = |p: Vec3| j.point(BUCKET, (PIN + p).into());
    let b = &c.beat;
    // metal is level with itself. Whoever else is put into it kneels in there, close to the edge, and looks over the bricks; a head stands on what is
    // left at the bottom, and so does a thing
    let broad = ((l.shoulder[0] - 7.0) / 4.0).clamp(0.0, 1.0);
    let mid = match l.sort {
        Sort::Metal => Vec3::Y * STANDS,
        // (and whoever fills it sits in the middle of it, and there is no edge within reach)
        Sort::Body => Vec3::new(0.0, 15.0 + 4.0 * broad, -8.0 * (1.0 - broad)),
        Sort::Head => Vec3::new(0.0, -5.0, 0.0),
        _ => Vec3::new(0.0, -7.0 + l.half.y.min(12.0), 0.0),
    };
    let x = j.grip(YAW).matrix3.x_axis;
    let q = Quat::from_rotation_y((-x.z).atan2(x.x));
    let (p, turn) = match b.what {
        TAKE => { let k = ease(((c.since() - 0.2) / 0.8).clamp(0.0, 1.0)); (IN.lerp(at(mid), k), Quat::IDENTITY.slerp(q, k)) }
        TIP => {
            // to the lip, and over it
            let k = c.from(0.20, 0.52);
            let p = at(mid.lerp(LIP, k)).lerp(OUT, c.from(0.44, 0.56));
            (p, q.slerp(Quat::from_mat3a(&j.at(BUCKET).matrix3).normalize(), if l.sort == Sort::Metal { 0.0 } else { k }))
        }
        IDLE => (IN, Quat::IDENTITY),
        DRAIN | RIGHT | BACK | DOWN => (OUT, q),
        _ => (at(mid), q),
    };
    let mut h = Held::hung();
    match l.sort {
        Sort::Metal => h.size = Vec3::new(1.0, 0.3, 1.0) * if c.is(TIP) { 1.0 - 0.7 * c.from(0.3, 0.6) } else { 1.0 },
        Sort::Body => {
            h.curl = if c.is(TAKE) { c.from(0.0, 0.3) } else if c.is(TIP) { 1.0 - 0.6 * c.from(0.4, 0.7) } else { 1.0 };
            h.slack = if l.awake { 0.2 } else { 1.0 };
            for (i, s) in Seat::LIMBS.into_iter().enumerate().take(2) {
                // and they have hold of the edge
                if l.has(s) && l.awake && broad < 0.5 && matches!(b.what, LIFT | GO | PAUSE | JERK | STEADY) {
                    h.at[i] = Some(Vec3::new(s.side() * 9.0, 2.4, -14.6));
                }
            }
        }
        _ => {}
    }
    Some(Grip { at: place(p, turn), held: h })
}

/// When it was over that place, as a share of the beat: `ease`, the other way about.
fn when(y: f32) -> f32 {
    0.5 - ((1.0 - 2.0 * y.clamp(0.0, 1.0)).asin() / 3.0).sin()
}
fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let b = &c.beat;
    let full = metal(c);
    let h = hangs(c);
    let flick = 0.9 + 0.07 * (c.now * 12.0).sin() + 0.03 * (c.now * 29.0).sin();
    let top = j.point(BUCKET, (PIN + Vec3::Y * 6.0).into());
    out.push(Fx { what: Stuff::Glow, at: top + Vec3::Y * 8.0, way: Vec3::X * (80.0 + 130.0 * full), much: (0.35 + 1.1 * full) * flick, hue: 0xFFB458 });
    out.push(Fx { what: Stuff::Embers, at: top, way: Vec3::Y * 52.0, much: 0.05 + 0.5 * full, hue: 0xFFB050 });
    if full > 0.3 {
        for i in 0..5 {
            // small ones, that run about on it
            let a = i as f32 * 1.26 + c.now * 0.5 + (c.now * 0.9 + i as f32).sin();
            let r = 9.0 + 10.0 * (c.now * 0.37 + i as f32 * 1.7).sin().abs();
            out.push(Fx { what: Stuff::Flame, at: j.point(BUCKET, (PIN + Vec3::new(a.cos() * r, 5.0, a.sin() * r)).into()), way: Vec3::Y * 17.0, much: 0.4 * full, hue: 0xFFB050 });
        }
    }
    out.push(Fx { what: Stuff::Smoke, at: top + Vec3::Y * 10.0, way: Vec3::new(-0.6 * h.swing, 60.0, 0.0), much: 0.12 + 0.4 * full, hue: 0x6A5448 });
    // the lamp under the cabin
    let lamp = j.pivot(LAMP[1]);
    let ray = j.at(LAMP[1]).transform_vector3(Vec3::NEG_Z);
    out.push(Fx { what: Stuff::Glow, at: lamp + ray * 60.0, way: Vec3::X * 74.0, much: 0.45, hue: 0xFFF0D0 });
    if full > 0.5 {
        // they run down it, like water down somebody who has come out of a bath
        for i in 0..3 {
            let a = i as f32 * 2.1 + (c.t * 0.7 + i as f32 * 0.37).floor() * 1.9;
            let k = (c.t * 0.7 + i as f32 * 0.37).fract();
            let at = j.point(BUCKET, (PIN + Vec3::new(a.cos() * 28.0, 12.0 - 46.0 * k, a.sin() * 28.0)).into());
            out.push(Fx { what: Stuff::Sparks, at, way: Vec3::new(a.cos() * 5.0, -26.0, a.sin() * 5.0), much: 0.35 * (1.0 - k * 0.6), hue: 0xFFB850 });
        }
    }
    let lip = j.point(BUCKET, (PIN + LIP).into());
    let spill = match b.what { PAUSE => c.over(0.46, 0.5, 0.6, 0.66), JERK => (1.0 - c.since() / 0.7).max(0.0), _ => 0.0 } * full;
    if spill > 0.02 {
        // a thread of it, from there to the floor
        out.push(Fx { what: Stuff::Molten, at: lip, way: Vec3::NEG_Y * (lip.y - 1.0), much: 0.22 * spill, hue: 0xFFC060 });
        out.push(Fx { what: Stuff::Sparks, at: Vec3::new(lip.x, 2.0, lip.z), way: Vec3::Y * 34.0, much: 1.2 * spill, hue: 0xFFC870 });
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(lip.x, 8.0, lip.z), way: Vec3::X * 90.0, much: 0.9 * spill, hue: 0xFFA848 });
    }
    if c.is(TIP) && full > 0.5 {
        let runs = c.over(0.24, 0.34, 0.70, 0.94);
        if runs > 0.02 {
            // (into the bowl, and not on the edge of it)
            let end = Vec3::new(OUT.x + 1.0, OUT.y - 17.0, 0.0);
            out.push(Fx { what: Stuff::Molten, at: lip, way: end - lip, much: 0.2 + 0.7 * runs, hue: 0xFFB648 });
            out.push(Fx { what: Stuff::Sparks, at: end, way: Vec3::new(8.0, 30.0, 0.0), much: 1.2 * runs, hue: 0xFFC870 });
            out.push(Fx { what: Stuff::Glow, at: end + Vec3::Y * 8.0, way: Vec3::X * 170.0, much: 1.1 * runs * flick, hue: 0xFFB050 });
        }
    }
    if c.is(DRAIN) {
        let knock = hump(((c.k * b.arg.max(1) as f32).fract() * 3.0).min(1.0));
        out.push(Fx { what: Stuff::Sparks, at: lip, way: Vec3::NEG_Y * 30.0, much: 0.8 * knock, hue: 0xFFB050 });
    }
    // ---- where it has passed there is a line of small fires. Each burns for as long as there is anything in it
    let mut burns = |x: f32, i: i64, age: f32| {
        let strong = (1.0 - age / (3.0 + 5.0 * hash01(i as u64, &[5]))).clamp(0.0, 1.0) * (age * 4.0).min(1.0);
        if strong > 0.02 {
            let at = Vec3::new(x, 0.5, 18.0 * (hash01(i as u64, &[6]) - 0.5));
            out.push(Fx { what: Stuff::Flame, at, way: Vec3::Y * (6.0 + 9.0 * strong), much: 0.34 * strong, hue: 0xFF9A3C });
            if i % 3 == 0 {
                out.push(Fx { what: Stuff::Glow, at: at + Vec3::Y * 5.0, way: Vec3::X * 40.0, much: 0.5 * strong, hue: 0xFF8A30 });
            }
        }
    };
    let trail = |g: &Beat, till: f32, more: f32, burns: &mut dyn FnMut(f32, i64, f32)| {
        let (from, to) = (stop(c, g.arg >> 4), stop(c, g.arg & 15));
        for i in 0..14i64 {
            let x = -122.0 + 16.0 * i as f32;
            let y = (x - from) / (to - from).max(1.0);
            // (not everywhere; and never twice at the same places)
            if (0.02..0.98).contains(&y) && c.die(40 + i) < 0.62 && when(y) < till {
                burns(x + 9.0 * c.die(60 + i), i, (till - when(y)) * g.secs + more);
            }
        }
    };
    if full > 0.5 || matches!(b.what, DRAIN) {
        if c.is(GO) {
            trail(b, c.k, 0.0, &mut burns);
        } else if c.was.what == GO {
            trail(&c.was, 1.0, c.since(), &mut burns);
        }
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        TAKE => &[Heard(0.05, "chain", 0.4), Heard(0.34, "chain_taut", 0.8), Heard(0.5, "bubbles", 0.3)],
        LIFT => &[Heard(0.02, "chain_taut", 0.8), Heard(0.12, "groan", 0.6), Heard(0.5, "ratchet", 0.5), Heard(0.94, "clamp", 0.6)],
        GO => &[Heard(0.02, "klaxon", 0.35), Heard(0.04, "trolley", 0.7), Heard(0.5, "trolley", 0.6), Heard(0.92, "clash", 0.4)],
        PAUSE => &[Heard(0.02, "chain", 0.4), Heard(0.20, "ratchet", 0.3), Heard(0.50, "metal_pour", 0.2), Heard(0.56, "quench_hiss", 0.35)],
        JERK => &[Heard(0.01, "clash", 0.9), Heard(0.08, "chain_taut", 0.7), Heard(0.4, "clash", 0.6)],
        STEADY => &[Heard(0.05, "chain", 0.4), Heard(0.4, "ratchet", 0.4)],
        TIP => &[Heard(0.04, "chain_taut", 0.6), Heard(0.10, "ratchet", 0.6), Heard(0.26, "metal_pour", 0.9), Heard(0.5, "groan", 0.5)],
        DRAIN => &[Heard(0.12, "clash", 0.7), Heard(0.62, "clash", 0.5)],
        RIGHT => &[Heard(0.05, "ratchet", 0.5), Heard(0.86, "clash", 0.5)],
        BACK => &[Heard(0.02, "trolley", 0.7), Heard(0.4, "trolley", 0.7), Heard(0.8, "trolley", 0.6), Heard(0.98, "clash", 0.5)],
        DOWN => &[Heard(0.05, "ratchet", 0.5), Heard(0.5, "chain", 0.4), Heard(0.96, "bump", 0.5)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::LADLE,
    draw: frame,
    calls: "the ladle",
    says: "A bucket of fire on two chains. It knows its way, and it does not go round anybody.",
    ways: &[
        Way { calls: "carry", says: "From the crucible to the wheel. If there is somebody under it, it stops to look.", plan: carry },
        Way { calls: "carry slowly", says: "The same, and there is less spilt. It stops more often.", plan: slowly },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("winch", 0.5)),
    places: 0,
    ports: &[Port { at: [-120.0, 64.0, 0.0], way: [1.0, 0.0, 0.0] }, Port { at: [120.0, 84.0, 0.0], way: [0.6, -0.8, 0.0] }],
    solid: &[[-160.0, 186.0, -50.0, 160.0, 216.0, -36.0], [-160.0, 186.0, 36.0, 160.0, 216.0, 50.0], [-151.0, 0.0, -43.0, -89.0, 30.0, 19.0]],
}];
