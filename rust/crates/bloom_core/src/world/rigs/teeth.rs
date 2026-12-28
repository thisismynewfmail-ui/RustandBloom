//! A bowl of bright steel, and at the bottom of it two shafts that turn towards each other.
//!
//! It is bright because of what has slid down it. On each of the shafts are fourteen discs with three hooks to a disc, and they are not fast; nothing in
//! there needs to be fast. What has been taken hold of does not come up again. If something will not go they stop, and turn back a quarter, and take it once more.
//!
//! It has no eyes. Four arms sit round the rim of it with their boards laid on the edge, and when something is brought they feel it all over, and then they
//! know how large it is, and that is all they wanted to know: it goes in with the feet first, or the head, as it comes. And it has an ear. That bends down to
//! whoever is speaking, and everything stops, and it listens until they have quite finished. Then it goes on where it was.
//!
//! Its gearbox is a heart: two halves of cast iron, that part a little with every beat, and one sees that it is red in there.

use super::shapes::{Skin, OILED, RUB};
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the beats
const WAKE: u8 = 1;
const FEEL: u8 = 2;
const TURN: u8 = 3;
const DROP: u8 = 4;
const FOOT: u8 = 5;
const LISTEN: u8 = 6;
const GRIND: u8 = 7;
const STICK: u8 = 8;
const PRESS: u8 = 9;
const PRISE: u8 = 10;
const THROUGH: u8 = 11;
const CLEAR: u8 = 12;
const SPILL: u8 = 13;
const FOLD: u8 = 14;
const BACK: u8 = 15;
const LIFT: u8 = 16;

// ---- the joints
const SHAFT: [u8; 2] = [1, 2];
const HEART: [u8; 2] = [3, 4];
const VEIN: u8 = 5;
const PINION: u8 = 9;
/// the four on the rim: shoulder, knee, and the board
const FEELER: [[u8; 3]; 4] = [[10, 11, 12], [13, 14, 15], [16, 17, 18], [19, 20, 21]];
const EAR: [u8; 3] = [30, 31, 32];
const SKIN: u8 = 33;
const CHUTE: u8 = 34;
const LEVER: u8 = 35;
const CURTAIN: u8 = 40;

/// The rim, and the line between the shafts where whatever comes down is taken hold of.
const RIM: f32 = 74.0;
const NIP: Vec3 = Vec3::new(0.0, 47.0, 0.0);
/// The shafts: how high they lie, and how far each is from the middle.
const HIGH: f32 = 40.0;
const APART: f32 = 10.5;
/// Where they are let go from.
const HUNG: Vec3 = Vec3::new(0.0, 132.0, 0.0);
/// How long a length of an arm is; where the ear begins, bends and ends; where the heart hangs.
const LIMB: f32 = 42.0;
const STEM: Vec3 = Vec3::new(-35.0, 100.0, 47.0);
const BEND: Vec3 = Vec3::new(-39.0, 147.0, 35.0);
const BELL: Vec3 = Vec3::new(-25.0, 129.0, 33.0);
const BEATS: Vec3 = Vec3::new(36.0, 101.0, 37.0);

/// Where each of the four is fixed to the rim, where its board lies when there is nothing for it to do, and which way its knee is up. There is one to each
/// corner, but for the one behind the heart, which had to make room.
const SOCKET: [Vec3; 4] = [Vec3::new(-55.0, 78.0, -32.0), Vec3::new(55.0, 78.0, -32.0), Vec3::new(-55.0, 78.0, 32.0), Vec3::new(3.0, 78.0, 36.0)];
const RESTS: [Vec3; 4] = [Vec3::new(-41.0, 81.0, -28.0), Vec3::new(41.0, 81.0, -28.0), Vec3::new(-41.0, 81.0, 28.0), Vec3::new(-10.0, 81.0, 28.4)];
const KNEES: [Vec3; 4] = [Vec3::new(-0.20, 0.95, -0.28), Vec3::new(0.20, 0.95, -0.28), Vec3::new(-0.20, 0.95, 0.26), Vec3::new(0.10, 0.96, 0.24)];
/// How far forward or back the wall of the bowl is, so high up.
fn wall(y: f32) -> f32 {
    26.0 + (y - 48.0) * 0.18
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    under(m, &k, on);
    bowl(m, &k);
    shafts(m, &k);
    chute(m, &k);
    heart(m, &k, on);
    ear(m, &k);
    for i in 0..4 {
        feeler(m, &k, i);
    }
    left_there(m, &k, on);
}

/// Four feet, the box the shafts lie in, and the ribs that hold up the bowl.
fn under(m: &mut M, k: &Skin, on: bool) {
    m.b(0.0, 0.0, 0.0, 96.0, 2.0, 62.0, if k.tier == 0 { "rust_plate" } else { "scorched" });
    for q in LR {
        for z in LR {
            // a haunch, and three toes to it
            m.horn(&[[q * 55.0, 5.0, z * 36.0], [q * 57.0, 15.0, z * 37.0], [q * 54.0, 30.0, z * 33.0], [q * 50.0, 49.0, z * 29.0]], &[4.4, 7.2, 5.6, 4.6], 8, k.bone, k.tint);
            for a in [-0.6f32, 0.0, 0.6] {
                let (n, c) = (q * 0.5 + a * 0.9, z * 0.85 - a.abs() * z * 0.25);
                m.horn(&[[q * 55.0, 5.4, z * 36.0], [q * 55.0 + n * 7.0, 4.4, z * 36.0 + c * 7.0], [q * 55.0 + n * 11.0, 0.4, z * 36.0 + c * 11.0]], &[3.6, 2.8, 0.6], 6, k.bone, k.tint.scale(0.95));
            }
        }
        // the ends of the box, and what the shafts turn in
        m.taper([q * 48.6, 15.0, 0.0], [q * 48.6, 53.0, 0.0], [4.0, 54.0], [4.0, 58.0], 0.0, k.plate, k.coat);
        for z in LR {
            m.round([q * 49.0, HIGH, z * APART], [q * 53.0, HIGH, z * APART], 9.4, 8.4, 10, k.joint, W);
        }
        m.taper([q * 51.6, 17.0, -24.0], [q * 51.6, 51.0, -26.0], [2.6, 3.4], [2.2, 3.0], 0.0, k.joint, W);
        m.taper([q * 51.6, 17.0, 24.0], [q * 51.6, 51.0, 26.0], [2.6, 3.4], [2.2, 3.0], 0.0, k.joint, W);
        // beams along it, over and under
        m.b(0.0, 46.4, q * 29.6, 100.0, 4.4, 5.0, k.joint);
        m.b(0.0, 14.0, q * 30.4, 98.0, 4.4, 5.6, k.joint);
        // and what falls, falls on these
        m.r(q * 33.0, 19.7, 0.0, 30.8, 0.6, 56.0, [0.0, 0.0, q * 24.2], "brushed", hx(0xC8C0B8));
    }
    m.b(0.0, 18.0, 28.6, 97.0, 29.0, 2.0, "cast_black");
    for i in 0..6 {
        // ---- in front they are far enough apart to see the hooks go by; behind it is only what keeps the wall straight
        let x = [-44.0f32, -29.0, -14.5, 14.5, 29.0, 44.0][i];
        m.horn(&[[x * 0.96, 16.0, -32.0], [x * 0.98, 27.0, -37.6], [x, 42.0, -39.6], [x * 1.02, 60.0, -37.8], [x * 1.04, 75.0, -33.6]], &[2.7, 2.5, 2.5, 2.2, 1.8], 6, k.bone, k.tint.scale(0.93 + 0.02 * i as f32));
        m.taper([x, 18.0, 30.4], [x, 48.0, 30.8], [3.0, 3.6], [3.0, 3.0], 0.0, k.joint, W);
        m.taper([x, 50.0, 30.0], [x * 1.03, 74.0, 34.0], [3.4, 3.0], [2.2, 2.0], 0.0, k.bone, k.tint.scale(0.9));
    }
    // a breastbone across them
    m.horn(&[[-47.0, 52.0, -38.0], [-30.0, 53.0, -40.4], [0.0, 54.0, -41.4], [30.0, 53.0, -40.4], [47.0, 52.0, -38.0]], &[2.4, 2.8, 3.2, 2.8, 2.4], 6, k.bone, k.tint);
    m.b(0.0, 20.0, -31.0, 34.0, 5.0, 3.0, k.joint);
    if on {
        // something burns in there, under the shafts, and is never put out
        m.glow(-30.0, 19.4, 20.0, 7.0, 2.4, 3.0, "lamp_warm", hx(0xFF9040));
        m.glow(30.0, 19.4, 20.0, 7.0, 2.4, 3.0, "lamp_warm", hx(0xFF9040));
    }
}

/// The bowl: four walls of plates laid over one another, a rim, and between the discs the combs that nothing can hold on to.
fn bowl(m: &mut M, k: &Skin) {
    let bright = [hx(0xF0EAE4), hx(0xE0DAD4), hx(0xFFFAF4), hx(0xD4CEC8), hx(0xECE4DC), hx(0xE6E0DA)];
    for q in LR {
        for i in 0..5 {
            let x = (i as f32 - 2.0) * 19.4;
            let lap = if i % 2 == 0 { 0.0 } else { 0.5 };
            // (bright below, where most of it comes past, and less so higher up)
            m.taper([x * 0.96, 46.0, q * (wall(46.0) + lap)], [x * 1.0, 64.0, q * (wall(64.0) + lap)], [19.4, 1.8], [20.0, 1.8], 0.0, "brushed", bright[(i + (q > 0.0) as usize * 2) % 6]);
            m.taper([x * 1.0, 63.4, q * (wall(63.4) + lap + 0.5)], [x * 1.03, RIM - 0.4, q * (wall(RIM) + lap + 0.5)], [20.0, 1.8], [20.6, 1.8], 0.0, if k.tier == 0 { "rust_plate" } else { "steel" }, bright[(i + 3) % 6].scale(0.86));
        }
        for i in 0..3 {
            let z = (i as f32 - 1.0) * 18.0;
            m.taper([q * 46.8, 46.0, z * 0.98], [q * 50.4, RIM - 0.4, z * 1.12], [1.8, 18.6], [1.8, 21.0], 0.0, "brushed", bright[(i + 1) % 6].scale(0.95));
        }
        // the rim: a pipe all the way round, worn to the metal wherever anybody ever had hold of it
        m.horn(&[[-51.0, RIM - 0.6, q * 32.0], [-17.0, RIM, q * 32.2], [17.0, RIM, q * 32.2], [51.0, RIM - 0.6, q * 32.0]], &[2.3], 7, k.joint, W);
        m.horn(&[[q * 51.2, RIM - 0.6, -32.0], [q * 51.6, RIM - 0.6, 0.0], [q * 51.2, RIM - 0.6, 32.0]], &[2.3], 7, k.joint, W);
        m.horn(&[[q * 6.0, RIM, -32.2], [q * 14.5, RIM, -32.2]], &[2.45], 7, "brushed", hx(0xFFF8F0));
        // ---- combs: from the wall in between the discs, as far as the shaft
        for i in 0..13 {
            let x = (i as f32 - 6.0) * 6.5 + q * 1.62;
            m.taper([x, 47.0, q * 26.6], [x, 41.4, q * 17.4], [3.0, 3.4], [2.6, 1.4], 0.0, k.joint, W);
        }
    }
    // ---- where somebody has slid down it, with grease on their hands. It has been wiped, but not there
    for (n, (x, y, l, lean, q)) in [(-9.0f32, 74.0f32, 15.0f32, 1.4f32, -1.0f32), (10.5, 73.0, 21.0, -0.8, -1.0), (-19.0, 73.0, 17.0, 1.8, 1.0), (-8.0, 71.0, 12.0, 0.6, 1.0), (22.0, 72.0, 22.0, -1.6, 1.0)].into_iter().enumerate() {
        for f in 0..4 {
            let (x, d) = (x + f as f32 * 1.4 - 2.0, [0.86, 1.0, 0.95, 0.7][(f + n) % 4]);
            let top = y - [1.0, 0.0, 0.3, 1.4][f];
            // (just inside the plates, which are not all of a height)
            let z = |y: f32| q * (wall(y) - if y > 63.4 { 0.9 } else { 1.2 });
            m.taper([x, top, z(top)], [x + lean * d, 63.0, z(63.6)], [1.0, 0.5], [0.8, 0.5], 0.0, "asphalt", hx(0x4C443C));
            m.taper([x + lean * d, 63.4, z(63.0)], [x + lean * 1.6 * d, 63.0 - (l - 9.0) * d, z(56.0)], [0.8, 0.5], [0.3, 0.4], 0.0, "asphalt", hx(0x4C443C));
        }
    }
    // ---- a hand that is still holding on. Nobody has taken it off
    let shell = hx(0xD8D0C4);
    let o = Vec3::new(-33.0, RIM + 1.6, 32.0);
    let at = |x: f32, y: f32, z: f32| [o.x + x, o.y + y, o.z + z];
    m.taper(at(0.4, -3.0, 4.6), at(0.0, 1.4, 1.4), [2.6, 2.2], [4.6, 1.9], 0.0, "ceramic", shell);
    for f in 0..4 {
        let x = f as f32 * 1.25 - 1.9;
        m.horn(&[at(x, 1.7, 1.4), at(x * 1.1, 2.0, -1.4), at(x * 1.12, 0.2, -3.2), at(x * 1.1, -2.2, -2.9)], &[0.72, 0.66, 0.6, 0.42], 5, "ceramic", shell.scale(0.98 - 0.03 * f as f32));
    }
    m.horn(&[at(2.4, 0.6, 2.2), at(3.8, -0.6, 0.4), at(3.4, -2.6, -1.0)], &[0.8, 0.66, 0.45], 5, "ceramic", shell);
    m.horn(&[at(0.4, -2.6, 4.4), at(0.9, -5.6, 5.4), at(0.2, -8.2, 5.0)], &[0.5, 0.4, 0.3], 4, "cable_red", W);
    m.horn(&[at(-0.2, -2.6, 4.7), at(-0.8, -4.8, 5.8), at(-1.6, -5.6, 5.2)], &[0.4, 0.3, 0.3], 4, "cable_black", W);
}

/// The two of them: a core as thick as a body, fourteen discs on it, each a little further round than the last, and at the one end a wheel that takes the other along.
fn shafts(m: &mut M, k: &Skin) {
    for (i, q) in LR.into_iter().enumerate() {
        let o = Vec3::new(0.0, HIGH, q * APART);
        m.joint(SHAFT[i], o.into(), |m| {
            m.round([-49.0, o.y, o.z], [58.0, o.y, o.z], 6.0, 6.0, 9, "cast_iron", OILED);
            for n in 0..14 {
                let x = (n as f32 - 6.5) * 6.5 - q * 1.62;
                hooked(m, Vec3::new(x, o.y, o.z), n as f32 * 25.7 + i as f32 * 40.0, -q, n);
            }
            m.cog([55.6, o.y, o.z], [1.0, 0.0, 0.0], 9.7, 4.0, 18, if k.tier == 0 { "rust_plate" } else { "steel" }, OILED);
            m.bolts([57.8, o.y + 3.4, o.z], [57.8, o.y - 3.4, o.z], 2, 1.6, [1.0, 0.0, 0.0]);
        });
    }
}
/// A disc with three hooks: it goes out slowly, a third of the way round, and back in all at once under the tip. `way` is which way round it goes.
fn hooked(m: &mut M, o: Vec3, turn: f32, way: f32, n: usize) {
    const LINE: [[f32; 2]; 4] = [[0.0, 11.4], [50.0, 13.0], [98.0, 17.0], [107.0, 12.0]];
    const THICK: f32 = 1.4;
    let ring: Vec<Vec3> = (0..12).map(|i| {
        let [a, r] = LINE[i % 4];
        let (s, c) = (way * (a + (i / 4) as f32 * 120.0) + turn).to_radians().sin_cos();
        Vec3::new(0.0, c * r, s * r)
    }).collect();
    let (l, r) = (o - Vec3::X * THICK, o + Vec3::X * THICK);
    // (every face the way round that it is seen from outside)
    let out = |p: [Vec3; 4], n: Vec3| if (p[1] - p[0]).cross(p[2] - p[1]).dot(n) < 0.0 { ([p[3], p[2], p[1], p[0]], 0.0) } else { (p, 0.0) };
    let half = Vec3::new(THICK, 12.0, 12.0);
    let edge: Vec<_> = (0..12).map(|i| { let (a, b) = (ring[i], ring[(i + 1) % 12]); let e = b - a; out([l + a, r + a, r + b, l + b], Vec3::new(0.0, e.z, -e.y) * way) }).collect();
    m.faces(o, half, Quat::IDENTITY, "brushed", hx([0xE8E0D8, 0xF4ECE4, 0xD8D0C8][n % 3]), edge);
    let sides: Vec<_> = (0..6).flat_map(|i| [(l, Vec3::NEG_X), (r, Vec3::X)].map(|(c, w)| out([c, c + ring[i * 2], c + ring[i * 2 + 1], c + ring[(i * 2 + 2) % 12]], w))).collect();
    m.faces(o, half, Quat::IDENTITY, "cast_iron", hx(0xC8B8A8), sides);
}

/// What is left runs out on this. It shakes, and it is never quite empty.
fn chute(m: &mut M, k: &Skin) {
    for q in LR {
        m.b(q * 15.6, 6.0, -34.0, 3.0, 4.0, 40.0, k.joint);
        for z in [-18.0f32, -50.0] {
            m.round([q * 15.6, 9.6, z], [q * 15.6, 13.0, z], 1.7, 1.7, 7, "rubber", RUB.scale(1.6));
        }
        m.b(q * 15.6, 0.0, -50.0, 4.0, 6.0, 5.0, k.joint);
    }
    m.joint(CHUTE, [0.0, 14.0, -30.0], |m| {
        m.taper([0.0, 14.2, 20.0], [0.0, 13.0, -56.0], [40.0, 1.6], [25.0, 1.6], 0.0, "brushed", hx(0xE0D8D0));
        for q in LR {
            m.taper([q * 20.0, 16.6, 20.0], [q * 12.6, 15.8, -56.0], [1.6, 7.0], [1.6, 6.4], 0.0, "brushed", hx(0xC8C0B8));
            m.horn(&[[q * 20.0, 20.2, 20.0], [q * 12.7, 19.0, -56.4]], &[1.1], 6, k.joint, W);
        }
        // (what has stayed on it: a little of everybody)
        m.taper([0.0, 15.6, 16.0], [0.0, 14.4, -36.0], [34.0, 3.6], [22.0, 2.0], 0.0, "shreds", W);
        for n in 0..12 {
            let h = |i: i64| m.s.h(5100 + n * 7 + i);
            let (x, z, a, b) = ((h(0) - 0.5) * 18.0, -36.0 - h(1) * 15.0, h(2), h(3));
            m.r(x, 14.6 - (z + 36.0) * -0.02, z, 1.4 + 1.6 * a, 0.9 + 0.7 * b, 1.2 + 1.4 * b, [a * 40.0, b * 360.0, a * 30.0 - 15.0], ["ceramic", "brushed", "plastic"][n as usize % 3], hx([0xE8E0D0, 0x6AA8B0, 0xC05848, 0xE0B860, 0x4A6A92, 0xF0F0F0, 0xB07888][n as usize % 7]));
        }
        m.b(0.0, 9.6, -44.0, 26.0, 3.0, 4.0, "steel_dark");
        m.round([-6.0, 9.4, -24.0], [6.0, 9.4, -24.0], 3.4, 3.4, 8, "greeble_dark", W);
    });
    for i in 0..5 {
        let x = (i as f32 - 2.0) * 6.6;
        m.joint(CURTAIN + i as u8, [x, 26.0, -34.0], |m| {
            m.taper([x, 26.4, -34.0], [x, 16.4 + (i % 2) as f32, -33.8], [6.3, 1.0], [6.0, 0.7], 0.0, "strips", hx([0x7A6E66, 0x685E58, 0x8A7C72][i % 3]));
        });
    }
}

/// The heart, in a cage: what turns it all. It is fed with oil, and that is why there is always some on the floor.
fn heart(m: &mut M, k: &Skin, on: bool) {
    let [x, y, z] = BEATS.to_array();
    // ---- what it hangs on, and the ribs round it
    m.spine([x + 10.0, 10.0, 51.0], [x, 136.0, 51.0], 11, 6.4, [0.0, 0.0, 1.0], 0.0, k.bone, k.tint);
    m.bar([x + 10.0, 4.0, 52.0], [x, 138.0, 52.0], 1.6, "steel_dark", W);
    m.taper([x + 10.0, 1.4, 48.0], [x + 10.0, 13.0, 50.0], [24.0, 18.0], [11.0, 9.0], 0.0, k.plate, k.coat);
    for i in 0..5 {
        let y = 84.0 + i as f32 * 9.6;
        let (w, d) = ([15.0, 18.6, 20.0, 18.8, 14.0][i], [28.0, 33.0, 35.0, 33.0, 26.0][i]);
        m.rib([x + 1.0, y + 5.0, 52.0], w, d, 6.0 - i as f32, 1.9, 60.0, k.bone, k.tint.scale(0.92 + 0.02 * i as f32));
    }
    m.horn(&[[x - 1.0, y + 9.0, 51.0], [x, y + 6.0, z + 6.0]], &[2.6, 3.4], 6, k.bone, k.tint);
    // ---- two halves, bolted, and a spring at every bolt
    if on {
        m.glow(x, y - 11.0, z, 3.4, 22.0, 13.0, "red_hot", W);
    } else {
        m.b(x, y - 11.0, z, 3.4, 22.0, 13.0, "clinker");
    }
    for (i, q) in LR.into_iter().enumerate() {
        m.joint(HEART[i], [x, y, z], |m| {
            let at = |a: f32, b: f32, c: f32| [x + q * a, y + b, z + c];
            m.lathe([x + q * 0.8, y, z], [q, 0.0, 0.0], &[[13.6, 0.0], [13.4, 1.8], [11.0, 5.2], [7.0, 8.0], [2.4, 9.4], [0.2, 9.5]], 12, "cast_iron", hx(0xE8B4A4));
            m.lathe([x + q * 0.6, y - 10.4, z - 1.0], [q * 0.8, -0.6, -0.1], &[[8.8, -3.6], [8.2, 1.2], [5.8, 5.4], [2.4, 8.0], [0.2, 8.4]], 9, "cast_iron", hx(0xE0A898));
            m.lathe([x + q * 0.8, y, z], [q, 0.0, 0.0], &[[15.0, 0.0], [15.0, 1.7], [12.8, 1.7]], 12, "steel_dark", W);
            for a in [-140.0f32, -60.0, 10.0, 70.0, 130.0] {
                let (s, c) = a.to_radians().sin_cos();
                m.bolts(at(2.0, c * 14.2, s * 14.2), at(2.0, c * 14.2, s * 14.2), 1, 1.7, [q, 0.0, 0.0]);
            }
            // what runs over the outside of it
            m.horn(&[at(3.4, 10.6, -7.0), at(7.8, 4.0, -8.8), at(8.0, -4.8, -7.6), at(5.4, -14.0, -6.0)], &[1.4, 1.2, 1.0, 0.6], 5, "copper", W);
            m.horn(&[at(7.8, 3.4, -8.2), at(10.2, 0.0, -2.8), at(9.0, -6.0, 1.6)], &[1.0, 0.8, 0.5], 5, "copper", W);
        });
    }
    // ---- in and out of the top of it: over in an arch, and down to where the oil is wanted
    m.horn(&[[x - 3.4, y + 10.0, z], [x - 4.4, y + 21.0, z - 1.0], [x + 1.0, y + 28.6, z], [x + 8.0, y + 27.0, z + 3.0], [x + 14.0, y + 15.0, z + 7.0], [x + 17.0, y - 10.0, z + 8.0], [x + 19.0, 62.0, 35.0], [x + 19.0, 50.0, 23.0]], &[4.2, 4.0, 3.7, 3.5, 3.2, 3.0, 2.8, 2.8], 7, k.hose, RUB);
    m.horn(&[[x + 3.8, y + 10.0, z + 1.0], [x + 4.4, y + 18.0, z + 2.0], [x - 4.0, y + 24.0, z + 7.0], [x - 16.0, y + 20.0, z + 12.0], [x - 34.0, y + 6.0, z + 14.0], [x - 52.0, y - 10.0, z + 14.0], [STEM.x - 1.0, 60.0, 52.0]], &[3.2, 3.0, 2.8, 2.6, 2.5, 2.5, 2.5], 6, "cable_red", W);
    for p in [[x - 34.0, y + 6.0, z + 14.0], [x - 52.0, y - 10.0, z + 14.0]] {
        m.round([p[0] - 1.2, p[1] - 1.0, p[2]], [p[0] + 1.2, p[1] + 1.0, p[2]], 3.5, 3.5, 7, k.joint, W);
    }
    m.horn(&[[x - 5.6, y - 15.0, z - 2.0], [x - 8.0, y - 28.0, z - 2.0], [x - 8.0, y - 40.0, z - 4.0], [x - 10.0, 52.0, 31.6]], &[2.2], 6, "copper", W);
    // (and one sees it go through them: four places where they give)
    for (i, p) in [[x + 1.6, y + 28.4, z], [x + 14.8, y + 11.0, z + 7.2], [x + 17.6, y - 14.0, z + 7.4], [x + 19.0, 56.0, 29.0]].into_iter().enumerate() {
        m.joint(VEIN + i as u8, p, |m| {
            let w = [Vec3::new(1.0, 0.1, 0.2), Vec3::new(-0.2, 1.0, 0.0), Vec3::new(-0.06, 1.0, 0.1), Vec3::new(0.0, 0.7, 0.7)][i].normalize();
            let o = Vec3::from(p);
            let at = |d: f32| (o + w * d).to_array();
            m.horn(&[at(-4.6), at(-2.2), at(0.0), at(2.2), at(4.6)], &[3.1, 4.3, 4.8, 4.3, 3.1], 7, "leather", hx(0xB06858));
        });
    }
    // ---- a wheel of its own, that takes hold of the other two
    m.horn(&[[x + 8.0, y - 14.0, z - 2.0], [x + 14.0, 72.0, 28.0], [x + 17.0, 58.0, 24.0]], &[3.4, 3.6, 5.0], 7, k.joint, W);
    m.joint(PINION, [55.6, 56.4, 23.6], |m| {
        m.cog([55.6, 56.4, 23.6], [1.0, 0.0, 0.0], 9.1, 3.6, 18, "brass", OILED);
        m.round([48.0, 56.4, 23.6], [60.0, 56.4, 23.6], 2.0, 2.0, 7, "brushed", W);
    });
    m.taper([50.0, 44.0, 30.0], [51.6, 60.0, 24.0], [4.0, 9.0], [4.0, 7.0], 0.0, k.plate, k.coat);
}

/// What it hears with: a windpipe as thick as a leg, that comes up behind, and on the end of it a trumpet. The skin in there is stretched like that of a drum.
fn ear(m: &mut M, k: &Skin) {
    let [a, b, c] = [STEM.to_array(), BEND.to_array(), BELL.to_array()];
    m.horn(&[[-44.0, 3.0, 44.0], [-47.0, 20.0, 49.0], [-45.0, 45.0, 52.0], [-39.0, 72.0, 51.0], [a[0], a[1] - 2.0, a[2]]], &[6.4, 5.8, 5.4, 5.0, 4.6], 8, k.hose, RUB);
    m.round([-44.0, 0.0, 44.0], [-44.0, 5.0, 44.0], 8.4, 7.4, 9, k.joint, W);
    m.horn(&[[-30.0, 48.0, 32.0], [-34.0, 66.0, 40.0], [-37.0, 84.0, 48.0]], &[3.4, 2.4, 3.0], 6, k.bone, k.tint);
    m.round([a[0], a[1] - 5.0, a[2]], [a[0], a[1] - 1.0, a[2]], 6.4, 5.8, 9, k.joint, W);
    m.joint(EAR[0], a, |m| {
        let v = |t: f32, o: f32| { let p = STEM.lerp(BEND, t); [p.x - o, p.y, p.z + o * 0.8] };
        m.horn(&[v(0.0, 0.0), v(0.2, 0.8), v(0.4, 1.4), v(0.6, 1.4), v(0.8, 0.8), v(1.0, 0.0)], &[4.6, 4.4, 4.2, 4.1, 4.0, 4.2], 8, k.hose, RUB);
        for t in [0.12f32, 0.5, 0.88] {
            let (p, q) = (Vec3::from(v(t - 0.02, 0.9)), Vec3::from(v(t + 0.02, 0.9)));
            m.round(p.into(), q.into(), 5.0, 5.0, 8, k.joint, W);
        }
        m.horn(&[[a[0] + 4.8, a[1] + 3.0, a[2] + 1.0], [a[0] + 4.0, a[1] + 24.0, a[2] - 5.0], [b[0] + 5.0, b[1] - 4.0, b[2] + 1.0]], &[1.0], 5, "copper", W);
        m.joint(EAR[1], b, |m| {
            m.round([b[0] - 4.0, b[1], b[2]], [b[0] + 4.0, b[1], b[2]], 5.0, 5.0, 9, k.joint, W);
            let v = |t: f32| BEND.lerp(BELL, t).to_array();
            m.horn(&[v(0.0), v(0.3), v(0.65), v(1.0)], &[4.1, 3.8, 3.5, 3.2], 8, k.hose, RUB);
            m.joint(EAR[2], c, |m| {
                // (it opens straight down, as it is drawn)
                let [x, y, z] = c;
                m.lathe([x, y, z], [0.0, -1.0, 0.0], &[[3.0, -2.4], [3.6, 0.0], [4.0, 4.0], [5.4, 8.0], [8.4, 11.6], [12.6, 13.6], [12.8, 14.2], [11.8, 14.0], [7.8, 11.8], [4.8, 8.4], [3.4, 4.4]], 12, if k.tier == 0 { "rust_plate" } else { "brass" }, OILED);
                for n in 0..6 {
                    let (s, q) = (n as f32 / 6.0 * std::f32::consts::TAU).sin_cos();
                    m.horn(&[[x + s * 4.6, y - 4.6, z + q * 4.6], [x + s * 7.0, y - 10.2, z + q * 7.0], [x + s * 12.4, y - 13.6, z + q * 12.4]], &[0.7, 0.6, 0.7], 4, k.bone, k.tint);
                }
                m.joint(SKIN, [x, y - 7.6, z], |m| m.round([x, y - 7.4, z], [x, y - 8.0, z], 5.0, 5.0, 10, "leather", hx(0xE8B8A0)));
            });
        });
    });
}

/// One of the four on the rim. It sits there with its knee up; the board at the end of it has been worn hollow. As it is drawn that lies flat, looking down.
fn feeler(m: &mut M, k: &Skin, i: usize) {
    let [a, b, c] = FEELER[i];
    let (p, r, up) = (SOCKET[i], RESTS[i], KNEES[i].normalize());
    let (x, z) = (KNEES[i].x.signum(), KNEES[i].z.signum());
    let mid = (p + r) * 0.5;
    let up = (up - (r - p).normalize() * up.dot((r - p).normalize())).normalize();
    let q = mid + up * (LIMB * LIMB - (p - r).length_squared() * 0.25).sqrt();
    let at = |a: Vec3, b: Vec3, t: f32, o: Vec3| (a.lerp(b, t) + o).to_array();
    // a cup on the outside of the rim for it to turn in
    m.taper([p.x, 52.0, p.z * 0.92], [p.x, 66.0, p.z], [5.0, 6.0], [7.0, 8.0], 0.0, k.joint, W);
    m.taper([p.x, 65.0, p.z], [p.x, 76.4, p.z], [7.0, 8.0], [9.4, 9.0], 0.0, k.bone, k.tint);
    m.joint(a, p.into(), |m| {
        m.horn(&[(p - Vec3::Z * 4.0).into(), (p + Vec3::Z * 4.0).into()], &[4.4], 8, k.joint, W);
        let bow = Vec3::new(x * 2.6, 0.0, z * 1.4);
        m.horn(&[p.into(), at(p, q, 0.12, Vec3::ZERO), at(p, q, 0.4, bow), at(p, q, 0.72, bow * 0.7), at(p, q, 0.94, Vec3::ZERO), q.into()], &[3.4, 3.8, 2.4, 2.2, 3.0, 2.6], 6, k.bone, k.tint);
        m.horn(&[at(p, q, 0.14, bow * 1.8), at(p, q, 0.44, bow * 2.6), at(p, q, 0.86, bow * 1.6)], &[0.9], 5, "copper", W);
        m.joint(b, q.into(), |m| {
            m.horn(&[(q - Vec3::Z * 3.2).into(), (q + Vec3::Z * 3.2).into()], &[2.9], 8, k.joint, W);
            m.horn(&[(q - Vec3::Z * 3.9).into(), (q + Vec3::Z * 3.9).into()], &[1.3], 6, "brass", W);
            // (a spur over the knee, as they have)
            m.horn(&[(q + up * 1.0).into(), (q + up * 5.4 + Vec3::new(x * 2.6, 0.0, 0.0)).into()], &[1.7, 0.3], 5, k.bone, k.tint);
            let bow = Vec3::new(x * 1.8, 0.0, z * 1.0);
            m.horn(&[q.into(), at(q, r, 0.1, Vec3::ZERO), at(q, r, 0.45, bow), at(q, r, 0.8, bow * 0.6), r.into()], &[2.4, 2.8, 1.7, 1.5, 1.9], 6, k.bone, k.tint.scale(1.04));
            m.horn(&[at(q, r, 0.1, bow * 1.6), at(q, r, 0.5, bow * 2.2), at(q, r, 0.94, bow * 0.9)], &[0.8], 5, k.hose, RUB);
            m.joint(c, r.into(), |m| {
                let [x, y, z] = r.to_array();
                m.horn(&[[x - 2.4, y, z], [x + 2.4, y, z]], &[1.9], 7, k.joint, W);
                m.taper([x, y - 0.6, z], [x, y - 2.4, z], [4.0, 5.0], [7.4, 9.4], 0.0, k.joint, W);
                for s in LR {
                    m.b(x + s * 2.1, y - 4.2, z, 4.0, 1.8, 13.0, if k.tier < 3 { "grey_planks" } else { "teak_planks" });
                    m.b(x, y - 3.7, z + s * 4.2, 8.8, 2.0, 1.5, "steel_dark");
                }
                m.b(x, y - 4.45, z, 6.0, 0.5, 6.4, "leather");
            });
        });
    });
}

/// Whatever somebody has hung on it, or left there.
fn left_there(m: &mut M, k: &Skin, on: bool) {
    // how fast: five notches, and the last of them has been used the most
    let (x, y, z) = (-55.0, 60.0, -18.0);
    m.taper([x, 40.0, z], [x, 52.0, z], [4.0, 5.0], [3.0, 10.0], 0.0, k.joint, W);
    m.round([x - 1.4, y, z], [x + 1.4, y, z], 9.0, 9.0, 14, "steel_dark", W);
    for i in 0..5 {
        let a = (-70.0 + i as f32 * 35.0f32).to_radians();
        let at = |r: f32| [x - 1.6, y + a.cos() * r, z + a.sin() * r];
        m.bar(at(5.4), at(8.4), if i == 0 { 1.4 } else { 0.8 }, if i == 0 { "brushed" } else { "brass" }, if i == 0 { hx(0xFFF8F0) } else { OILED });
    }
    m.joint(LEVER, [x - 2.4, y, z], |m| {
        m.taper([x - 2.6, y, z], [x - 3.4, y + 13.0, z], [1.4, 2.0], [1.0, 1.4], 0.0, "brushed", W);
        m.round([x - 3.4, y + 12.4, z], [x - 3.6, y + 16.4, z], 1.5, 1.7, 7, "leather", hx(0xA05040));
        m.round([x - 1.6, y, z], [x - 3.6, y, z], 1.9, 1.6, 7, "brass", W);
    });
    // a pole with a hook to it, for whatever will not go; and what it has brought up
    let pole = |t: f32| Vec3::new(-63.0, 0.9, 10.0).lerp(Vec3::new(-52.9, 88.0, 20.0), t).to_array();
    m.taper(pole(0.0), pole(1.0), [1.5, 1.5], [1.5, 1.5], 45.0, "grey_planks", W);
    m.taper(pole(0.94), [-52.2, 94.0, 20.8], [1.9, 1.9], [1.4, 1.4], 45.0, "brushed", OILED);
    m.taper([-52.6, 93.6, 20.7], [-48.6, 95.4, 21.8], [1.3, 1.2], [1.0, 1.0], 0.0, "brushed", W);
    m.taper([-49.0, 95.6, 21.7], [-47.4, 91.4, 22.2], [1.2, 1.0], [0.3, 0.3], 0.0, "brushed", W);
    m.lathe([-60.0, 0.0, -2.0], [0.0, 1.0, 0.0], &[[4.4, 0.0], [5.6, 9.0], [5.2, 9.0], [4.6, 7.0], [0.2, 7.0]], 9, "steel", W);
    m.r(-60.6, 9.2, -1.0, 2.2, 7.0, 1.8, [24.0, 20.0, -14.0], "ceramic", hx(0xB87C6A));
    m.r(-58.2, 8.4, -4.0, 2.0, 5.0, 2.0, [-20.0, 0.0, 24.0], "shreds", W);
    m.r(-61.6, 8.0, -4.4, 2.6, 4.0, 2.4, [10.0, 40.0, 0.0], "crushed", W);
    // gloves, on the rim, where the hands of whoever wears them would be
    for (i, (z, c)) in [(7.6f32, 0xD8B080u32), (15.8, 0xB89060)].into_iter().enumerate() {
        let (lie, q) = ([-0.9f32, 0.5][i], [1.0f32, -1.0][i]);
        m.taper([-56.4, 69.6, z + lie], [-53.6, RIM + 2.0, z], [1.2, 4.6], [1.4, 3.8], 0.0, "leather", hx(c));
        for (n, l) in [3.6f32, 4.6, 4.9, 4.2].into_iter().enumerate() {
            let d = (n as f32 - 1.5) * 1.16;
            m.taper([-57.1 + 0.2 * n as f32, 70.0 - l, z + lie * 1.6 + d * 1.1], [-56.4, 70.4, z + lie + d], [0.9, 0.9], [1.1, 1.05], 0.0, "leather", hx(c).scale(0.94 + 0.03 * n as f32));
        }
        m.taper([-57.0, 69.0, z + lie + q * 3.8], [-55.8, 72.2, z + lie + q * 1.6], [0.9, 0.9], [1.2, 1.2], 0.0, "leather", hx(c).scale(0.9));
    }
    // a lamp, that looks down into it
    m.horn(&[[-24.0, 74.0, 35.0], [-24.0, 96.0, 38.0], [-23.0, 104.0, 30.0], [-22.0, 102.0, 22.0]], &[1.5, 1.2, 1.1, 1.0], 6, k.bone, k.tint);
    m.lathe([-22.0, 101.0, 21.6], [0.0, -0.94, -0.34], &[[0.4, -1.0], [2.0, 0.0], [5.0, 4.8], [4.6, 4.8], [1.6, 0.6]], 9, k.plate, k.coat);
    if on { m.glow(-22.0, 96.8, 20.2, 3.6, 1.4, 3.6, "lamp_white", if k.kuro { hx(0xC8F0FF) } else { hx(0xFFE8C8) }) } else { m.b(-22.0, 96.8, 20.2, 3.6, 1.4, 3.6, "glass_dark") }
    if on {
        m.quick(Motion::Fall { by: 40.0, every: 2.9, at: 0.1 }, [57.0, 46.0, 22.0], |m| m.t(57.0, 46.0, 22.0, 0.5, 1.2, 0.5, "asphalt", hx(0x3A2A20)));
    }
    m.t(57.0, 0.0, 21.0, 11.0, 0.3, 9.0, "asphalt", hx(0x5A4A40));
}

// ---------------------------------------------------------------------------------------- what it does

/// How they go in: with the feet first, the head first, or lying across; and whatever has neither end to it.
const FEET: u8 = 0;
const HEAD: u8 = 1;
const FLAT: u8 = 2;
const LUMP: u8 = 3;
/// That is said in every beat, and with it from how far to how far: there are seven steps to it.
fn into(how: u8, a: u8, b: u8) -> u8 {
    how << 6 | a << 3 | b
}
fn of(arg: u8) -> (u8, f32, f32) {
    (arg >> 6, (arg >> 3 & 7) as f32, (arg & 7) as f32)
}
/// Is there somebody who can get hold of the rim?
fn clings(l: &Cargo) -> bool {
    l.sort == Sort::Body && l.soul && l.awake && (l.has(Seat::ArmL) || l.has(Seat::ArmR))
}

/// Down to gravel. `slow` is by how much the shafts have been set back: whoever did that had a reason.
fn shredding(l: &Cargo, r: &mut Rng, slow: f32) -> Vec<Beat> {
    if l.sort == Sort::Metal {
        return vec![];
    }
    let on = l.soul && l.awake;
    let body = l.sort == Sort::Body;
    let long = if on { 1.0 } else { 0.8 };
    let mut v = vec![Beat::of(WAKE, r.below(3) as u8, r.range(2.6, 3.6))];
    if l.sort != Sort::Loose && r.chance(if on { 0.9 } else { 0.5 }) {
        v.push(Beat::of(FEEL, r.below(4) as u8, r.range(2.4, 3.6) * long));
    }
    // (it does not mind which end. Whoever has nothing to hold on with is thrown in as they come)
    let how = if !body { LUMP } else if r.chance(if clings(l) { 0.25 } else { 0.4 }) { HEAD } else if !clings(l) && r.chance(0.5) { FLAT } else { FEET };
    if how == HEAD {
        v.push(Beat::of(TURN, into(how, 0, 0), r.range(3.0, 3.8)));
    }
    v.push(Beat::of(DROP, into(how, 0, 0), r.range(1.8, 2.3)));
    if l.sort == Sort::Loose {
        // what comes out of the jaw is small enough already. It goes round once and is smaller
        let half = 2 + r.below(3) as u8;
        v.push(Beat::of(GRIND, into(how, 0, half), r.range(2.0, 2.8) * slow).does(Does::Bites).at(0.5));
        if r.chance(0.5) {
            v.push(Beat::of(STICK, into(how, half, half), r.range(1.6, 2.2)));
        }
        v.push(Beat::of(THROUGH, into(how, half, 7), r.range(2.0, 2.6)).does(Does::Shreds).at(GONE));
    } else {
        v.push(Beat::of(FOOT, into(how, 0, 1), r.range(1.5, 2.1)).does(Does::Bites).at(0.42));
        if on {
            v.push(Beat::of(LISTEN, into(how, 1, 1), r.range(3.0, 4.8)));
        }
        let small = !body || !(l.has(Seat::LegL) || l.has(Seat::LegR) || l.has(Seat::ArmL) || l.has(Seat::ArmR));
        let mut at = 1u8;
        let mut heard = false;
        while at < 6 {
            let to = (at + if small || r.chance(0.35) { 2 } else { 1 }).min(6);
            if r.chance(0.26) {
                v.push(Beat::of(STICK, into(how, at, at), r.range(1.8, 2.6)));
            }
            // hands are only in the way
            if how == FEET && clings(l) && at < 4 && r.chance(0.6) {
                v.push(Beat::of(PRISE, into(how, at, at), r.range(1.8, 2.8)));
            }
            let what = if body && r.chance(0.45) { PRESS } else { GRIND };
            v.push(Beat::of(what, into(how, at, to), r.range(2.2, 3.0) * slow * if what == PRESS { 1.25 } else { 1.0 }).does(Does::Bites).at(0.5));
            at = to;
            if on && !heard && at < 6 && r.chance(0.5) {
                heard = true;
                v.push(Beat::of(LISTEN, into(how, at, at), r.range(2.8, 4.0)));
            }
        }
        v.push(Beat::of(THROUGH, into(how, at, 7), r.range(2.4, 3.2) * slow.sqrt()).does(Does::Shreds).at(GONE));
    }
    v.push(Beat::of(CLEAR, r.below(3) as u8, r.range(2.4, 3.2)));
    v.push(Beat::of(SPILL, r.below(2) as u8, r.range(2.8, 3.6)).does(Does::Gives(0, 1)).at(0.74));
    v.push(Beat::of(FOLD, r.below(2) as u8, r.range(2.8, 3.8)));
    v
}
fn all_of_it(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    shredding(l, r, 1.0)
}
fn crawling(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    shredding(l, r, 4.0)
}
/// A little way in, and out again: the shafts run backwards, and the four of them lift out what they have.
fn backwards(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if matches!(l.sort, Sort::Loose | Sort::Metal) {
        return vec![];
    }
    let on = l.soul && l.awake;
    let how = if l.sort == Sort::Body { FEET } else { LUMP };
    let mut v = vec![Beat::of(WAKE, r.below(3) as u8, r.range(2.6, 3.4))];
    if r.chance(if on { 0.8 } else { 0.4 }) {
        v.push(Beat::of(FEEL, r.below(4) as u8, r.range(2.2, 3.2)));
    }
    v.push(Beat::of(DROP, into(how, 0, 0), r.range(1.8, 2.2)));
    v.push(Beat::of(FOOT, into(how, 0, 1), r.range(1.6, 2.2)).does(Does::Bites).at(0.42));
    if r.chance(if on { 0.8 } else { 0.3 }) {
        v.push(Beat::of(LISTEN, into(how, 1, 1), r.range(2.8, 4.0)));
    }
    if r.chance(0.4) {
        v.push(Beat::of(STICK, into(how, 1, 1), r.range(1.8, 2.4)));
    }
    v.push(Beat::of(BACK, into(how, 1, 0), r.range(2.2, 3.0)));
    v.push(Beat::of(LIFT, into(how, 0, 0), r.range(3.8, 4.8)).does(Does::Gives(0, 0)).at(0.76));
    v.push(Beat::of(FOLD, r.below(2) as u8, r.range(2.8, 3.6)));
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        WAKE => Touch::Waits,
        FEEL | PRISE => Touch::Held,
        TURN | LIFT => Touch::Carried,
        DROP => Touch::Taken,
        FOOT | GRIND | STICK | BACK => Touch::Bitten,
        LISTEN => Touch::Looked,
        PRESS | THROUGH => Touch::Pressed,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// How far through the last of it there is nothing left.
const GONE: f32 = 0.60;
/// How far somebody leans who has their feet between the shafts and their hands on the rim.
const LEAN: f32 = 0.52;
/// How fast the shafts go when nobody has asked for them, degrees a second. (When they work it is once round to a beat: whatever it is at, they end where they began.)
const SLOW: f32 = 6.0;

fn soft(k: f32, a: f32, b: f32) -> f32 {
    ease(((k - a) / (b - a)).clamp(0.0, 1.0))
}
/// Three tugs, one to a hook.
fn tugs(k: f32) -> f32 {
    let x = k.clamp(0.0, 1.0) * 3.0;
    (x.floor() + soft(x.fract(), 0.10, 0.62)).min(3.0) / 3.0
}
/// How far round the shaft in front is, degrees; the other goes the other way.
fn round(c: &Cue) -> f32 {
    let k = c.k;
    let judder = |a: f32, b: f32| 2.4 * (c.since() * 43.0).sin() * soft(k, a, a + 0.06) * (1.0 - soft(k, b - 0.06, b));
    let idle = |t: f32| ((SLOW as f64 * t as f64).rem_euclid(360.0)) as f32;
    let t = c.t - c.since();
    match c.beat.what {
        IDLE => idle(c.t),
        // up to speed, from wherever they were; and down again
        WAKE => { let a = idle(t); a + (360.0 - a + if a > 160.0 { 360.0 } else { 0.0 }) * (0.35 * k + 0.65 * k * k) }
        FOLD => { let b = idle(t + c.beat.secs); (b + if b < 200.0 { 360.0 } else { 0.0 }) * (1.0 - (1.0 - k) * (1.0 - k)) }
        // it has a foot; and then it stops
        FOOT => 360.0 * (1.0 - (1.0 - (k / 0.62).min(1.0)).powi(2)) + judder(0.40, 0.68),
        LISTEN => 0.5 * c.sway(0.4, 0.0) * hump(k),
        // so far, and no further; back a quarter; and again
        STICK => 64.0 * soft(k, 0.0, 0.26) + judder(0.18, 0.46) - 90.0 * soft(k, 0.48, 0.68) + 26.0 * soft(k, 0.82, 1.0),
        GRIND | PRESS | THROUGH => 360.0 * (0.45 * k + 0.55 * tugs((k * 1.02 - 0.02).max(0.0))),
        CLEAR => 1080.0 * (0.5 * k + 0.5 * ease(k)),
        SPILL => 360.0 * (1.0 - (1.0 - k) * (1.0 - k)),
        BACK => -360.0 * ease(k),
        LIFT => 0.0,
        _ => 360.0 * k,
    }
}
/// The heart: twice, close together, and a rest. It goes by what there is for it to do, and it is very quiet when it listens.
fn beat_of(c: &Cue, late: f32) -> f32 {
    let hz = match c.beat.what { IDLE => 0.62, LISTEN => 0.5, GRIND | PRESS | STICK | THROUGH => 1.5, FOOT | BACK | CLEAR => 1.3, _ => 1.0 };
    let x = (c.t * hz - late).rem_euclid(1.0);
    hump(x / 0.20) + 0.6 * hump((x - 0.26) / 0.18)
}

/// How much of whoever it is there is still over the shafts, from the one end of them to the other: their length, for whatever goes by that.
fn taken(l: &Cargo, how: u8, level: f32, die: f32) -> (Vec3, Quat) {
    let s = level / 7.0;
    let long = l.drop();
    match how {
        FEET => {
            let (a, r) = (LEAN * (1.0 - s * s), long * (1.0 - s) - 9.0 * s);
            (NIP + Vec3::new(0.0, a.cos(), -a.sin()) * r, Quat::from_rotation_x(-a))
        }
        HEAD => {
            // (what is up in the air is the other end)
            let a = 0.16 + 0.10 * die;
            let d = Vec3::new(0.0, a.cos(), -a.sin());
            let head = if l.has(Seat::Head) { l.head[0] + 0.5 } else { 1.0 };
            (NIP + d * (head * (1.0 - s) - (long + 4.0) * s), Quat::from_rotation_x(-a) * Quat::from_rotation_z(std::f32::consts::PI))
        }
        FLAT => {
            let q = if die > 0.5 { 1.0 } else { -1.0 };
            let y = NIP.y + 9.0 + l.half.z - (15.0 + l.half.z * 2.0) * s;
            (Vec3::new(q * (long * 0.5 - 5.0), y, 1.0), both(Vec3::Y, Vec3::NEG_Z, Vec3::new(q, 0.03, 0.10), Vec3::Y))
        }
        _ => {
            // (in the end all of them are in the same place, and the same thing)
            let (from, to) = (match l.sort { Sort::Head => NIP.y + 1.0, Sort::Loose => NIP.y + 7.0, _ => NIP.y + l.half.y * 0.86 }, NIP.y - 13.0);
            let q = if l.sort == Sort::Loose { Quat::IDENTITY } else { turned(10.0 * (die - 0.5), 70.0 * (die - 0.5), 26.0 * (die - 0.3)) };
            (Vec3::new(5.0 * (die - 0.5), from + (to - from) * s, 0.0), q)
        }
    }
}
/// Where they are at any moment of it, and how they are turned.
fn whom(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let (how, a, b) = of(c.beat.arg);
    let die = c.die(21);
    let long = l.drop();
    // half way down them, and so high that they can be turned over there
    let mid = HUNG - Vec3::Y * long * 0.5;
    let high = Vec3::Y * mid.y.max(NIP.y + l.head[0] + 6.0 + long * 0.5);
    let over = |k: f32| { let q = Quat::from_rotation_z(-std::f32::consts::PI * k); (mid.lerp(high, k) + q * Vec3::Y * long * 0.5, q) };
    match c.beat.what {
        IDLE | WAKE => (HUNG, Quat::IDENTITY),
        // they turn a little, whichever way they are pushed
        FEEL => (HUNG, Quat::from_rotation_y(0.34 * (c.k * std::f32::consts::TAU).sin() * hump(c.k))),
        TURN => over(c.from(0.20, 0.90)),
        DROP => {
            let (at, turn) = if how == HEAD { over(1.0) } else { (HUNG, Quat::IDENTITY) };
            let (to, lies) = taken(l, how, 0.0, die);
            // they stand for a moment, those who come down on their feet, and then they see where the edge is
            let stand = if how == FEET { NIP + Vec3::Y * long } else { to };
            let s = (c.since() - 0.22 * c.beat.secs).max(0.0);
            let y = at.y - 157.0 * s * s;
            let fell = ((at.y - stand.y).max(0.0) / 157.0).sqrt();
            let down = (s / fell.max(0.05)).min(1.0);
            let y = if s < fell { y } else { stand.y - 1.4 * (-7.0 * (s - fell)).exp() * ((s - fell) * 26.0).sin() };
            let tips = if how == FEET { c.from(0.58, 0.96) } else { ease(down) };
            // (about their feet)
            let turn = turn.slerp(lies, tips);
            if how == FEET { (Vec3::new(0.0, y - long, 0.0) + turn * Vec3::Y * long, turn) } else { (Vec3::new(at.x + (to.x - at.x) * tips, y, at.z + (to.z - at.z) * tips), turn) }
        }
        LIFT => {
            let ((p, q), k) = (taken(l, how, 0.0, die), c.from(0.24, 0.73));
            (p.lerp(HUNG, k), q.slerp(Quat::IDENTITY, c.from(0.20, 0.62)))
        }
        FOLD if c.way == 2 => (HUNG, Quat::IDENTITY),
        FOOT => taken(l, how, a + (b - a) * thud((c.k - 0.30) / 0.22), die),
        GRIND | PRESS => taken(l, how, a + (b - a) * tugs(c.k), die),
        THROUGH => taken(l, how, a + (b - a) * soft(c.k, 0.02, GONE - 0.02), die),
        BACK => taken(l, how, a + (b - a) * c.from(0.10, 0.90), die),
        STICK => { let (p, q) = taken(l, how, b, die); (p + Vec3::Y * 2.6 * c.over(0.48, 0.66, 0.80, 0.98), q) }
        _ => taken(l, how, b, die),
    }
}
/// Where their hand goes: to the rim, for as long as it is within reach; and then it is still held out to it.
fn clutch(l: &Cargo, at: Vec3, turn: Quat, q: f32) -> Vec3 {
    let root = at + turn * Vec3::new(q * l.shoulder[0], -l.shoulder[1], 0.0);
    let rim = Vec3::new(q * (l.shoulder[0] + 1.6).max(8.6), RIM + 3.0, -31.4);
    root + (rim - root).clamp_length_max(l.arm * 0.96)
}
fn hand_at(c: &Cue, l: &Cargo, i: usize) -> Option<Vec3> {
    let s = Seat::LIMBS[i];
    let (how, _, b) = of(c.beat.arg);
    if !clings(l) || !l.has(s) || how != FEET {
        return None;
    }
    let q = s.side();
    let (at, turn) = whom(c, l);
    let rim = clutch(l, at, turn, q);
    // (up against the wall, where it has been pushed off to)
    let off = at + turn * Vec3::new(q * (l.shoulder[0] + 2.0), -l.shoulder[1] - l.arm * 0.5, -l.arm * 0.6);
    match c.beat.what {
        DROP if c.k > 0.58 => Some((at + turn * Vec3::new(q * (l.shoulder[0] + 3.0), l.arm * 0.2, -l.arm * 0.7)).lerp(rim, c.from(0.62 + 0.1 * i as f32, 0.90))),
        FOOT | LISTEN | GRIND | PRESS | STICK | THROUGH | BACK => Some(rim),
        PRISE if i == b as usize & 1 => Some(rim.lerp(off, c.over(0.40, 0.56, 0.80, 0.98))),
        PRISE => Some(rim),
        LIFT if c.k < 0.3 => Some(rim.lerp(off, c.from(0.0, 0.3))),
        _ => None,
    }
}

/// Where a board is laid on, and which way it pushes.
#[derive(Clone, Copy)]
struct Pad {
    at: Vec3,
    way: Vec3,
}
impl Pad {
    fn to(self, o: Pad, k: f32) -> Pad {
        Pad { at: self.at.lerp(o.at, k), way: self.way.lerp(o.way, k).normalize_or(o.way) }
    }
}
/// From the wrist to the underside of the board.
const BOARD: f32 = 4.7;

fn feelers(c: &Cue, l: &Cargo, i: usize) -> Pad {
    let k = c.k;
    let rest = Pad { at: RESTS[i] - Vec3::Y * BOARD, way: Vec3::NEG_Y };
    let out = Vec3::new(SOCKET[i].x, 0.0, SOCKET[i].z).normalize();
    // held over it, looking down and in
    let ready = Pad { at: Vec3::new([-19.0, 19.0, -23.0, 4.0][i], 106.0 + 2.0 * c.sway(0.19, i as f32 * 0.27), [-25.0, -25.0, 24.0, 29.0][i]), way: (Vec3::NEG_Y - out * 0.7 + Vec3::X * 0.1 * c.sway(0.23, i as f32 * 0.4)).normalize() };
    let (at, turn) = whom(c, l);
    let (how, _, b) = of(c.beat.arg);
    let body = matches!(l.sort, Sort::Body);
    // which of them it is the turn of, one after another
    let due = |every: f32| { let x = c.since() / every + i as f32 * 0.25; hump(((x - x.floor()) - 0.1) / 0.55) };
    let lying = |x: f32, up: f32| Pad { at: at + turn * Vec3::new(x, -l.hip[1] * 0.55, -l.half.z) + Vec3::Y * up, way: Vec3::NEG_Y };
    match c.beat.what {
        IDLE => {
            // it sits still. Now and then one of them is lifted, and put down, twice. Whichever is nearest to whoever has come to look is held out to them
            let x = c.t / 6.5 + i as f32 * 0.25;
            let mine = (x.floor() as i64).rem_euclid(3) == 0;
            let tap = if mine { hump((x.fract() - 0.1) / 0.16) + 0.7 * hump((x.fract() - 0.30) / 0.12) } else { 0.0 };
            let eye = c.eye.unwrap_or(Vec3::NEG_Z * 900.0);
            let flat = Vec3::new(1.0, 0.0, 1.0);
            let near = soft((eye * flat).normalize_or_zero().dot(out), 0.50, 0.76) * (1.0 - soft((eye * flat).length(), 150.0, 260.0));
            let to = ((eye - SOCKET[i]) * flat).normalize_or(out);
            let at = SOCKET[i] + to * 27.0 + Vec3::Y * (5.0 + 2.6 * c.sway(0.17, 0.3));
            // (but never over the way where the others come past)
            let at = Vec3::new(at.x, at.y, if SOCKET[i].z < 0.0 { at.z.min(-27.0) } else { at.z.max(27.0) });
            let held = Pad { at, way: (to * 60.0 + Vec3::Y * (eye.y - SOCKET[i].y - 5.0).clamp(-24.0, 24.0)).normalize_or(out) };
            Pad { at: rest.at + Vec3::Y * 5.0 * tap + Vec3::Y * 0.25 * c.sway(0.31, i as f32 * 0.2), ..rest }.to(held, near)
        }
        WAKE => rest.to(ready, soft(k, 0.10 + 0.12 * i as f32, 0.55 + 0.12 * i as f32)),
        FEEL => {
            // up and down the whole length of them, from four sides. One of them comes to the face, and stays there a while
            let long = l.long().min(HUNG.y - 78.0);
            let y = -long * (0.5 - 0.44 * ((k * (1.0 + 0.25 * i as f32) + 0.23 * i as f32) * std::f32::consts::TAU).cos());
            let wide = if !body { l.half.x.min(9.0) } else if y > -l.hip[1] { l.shoulder[0] + 3.0 } else { l.hip[0] + 4.0 };
            let side = Vec3::new(out.x * wide, y, out.z * (l.half.z + 1.0).max(5.0));
            let touch = Pad { at: at + side + out * (2.4 - 2.4 * hump((k * 3.0 + i as f32 * 0.3).fract())), way: -out };
            let face = Pad { at: at + turn * Vec3::new(-l.head[1] * 0.42, l.head[0] * 0.55, -l.head[1] * 0.46), way: Vec3::new(0.62, -0.10, 0.78) };
            let to = if i == (c.beat.arg & 1) as usize && l.has(Seat::Head) { touch.to(if i == 1 { Pad { at: Vec3::new(-face.at.x, face.at.y, face.at.z), way: Vec3::new(-0.62, -0.10, 0.78) } } else { face }, c.over(0.40, 0.56, 0.78, 0.90)) } else { touch };
            ready.to(to, c.over(0.04 + 0.04 * i as f32, 0.22 + 0.04 * i as f32, 0.86, 1.0))
        }
        TURN => {
            // two of them have hold of the middle, in front and behind. The others turn
            let mid = at - turn * Vec3::Y * l.drop() * 0.5;
            let on = c.over(0.02, 0.18, 0.92, 1.0);
            let hub = |z: f32| Pad { at: mid + Vec3::Z * z * (l.half.z + 0.6), way: Vec3::Z * -z };
            let end = |s: f32| { let r = turn * Vec3::Y * s * (l.drop() * 0.5 - 2.0); Pad { at: mid + r + turn * Vec3::X * -s * if s > 0.0 { l.shoulder[0].max(6.0) + 1.0 } else { l.hip[0] + 4.0 }, way: turn * Vec3::X * s } };
            let to = match i { 0 => hub(-1.0), 3 => hub(1.0), 1 => end(1.0), _ => end(-1.0) };
            ready.to(to, if i == 1 { on * c.from(0.24, 0.42) } else if i == 2 { on * (1.0 - c.from(0.62, 0.80)) } else { on })
        }
        PRESS if how == FEET => {
            // on the shoulders with two of them, on the head and the back with the others. They take turns, as with dough
            let up = turn * Vec3::Y;
            let s = Vec3::new(if i & 1 == 0 { -1.0 } else { 1.0 }, 0.0, 0.0) * l.shoulder[0];
            let on = match i {
                0 | 1 => Pad { at: at + turn * (s * (1.0 + 4.0 / l.shoulder[0]) - Vec3::Y * (l.shoulder[1] - 3.0)), way: -up },
                2 => Pad { at: at + turn * Vec3::new(-2.6, -l.shoulder[1] - 5.0, l.half.z + 0.6), way: (turn * Vec3::NEG_Z - up * 0.7).normalize() },
                _ => Pad { at: at + up * if l.has(Seat::Head) { l.head[0] + 0.6 } else { 0.6 }, way: -up },
            };
            let lifted = Pad { at: on.at - on.way * (1.0 + 6.0 * (1.0 - due(1.5))), ..on };
            ready.to(lifted, c.over(0.0, 0.24, 0.76, 1.0))
        }
        PRESS => {
            // and whatever else sticks up
            let on = match how {
                HEAD => { let d = turn * Vec3::NEG_Y; Pad { at: at + d * l.drop() + Vec3::new(if i & 1 == 0 { -3.4 } else { 3.4 }, 0.0, if i & 2 == 0 { -3.0 } else { 3.0 }), way: -d } }
                FLAT => lying([-9.0, 9.0, -3.0, 4.0][i], 0.6),
                _ => Pad { at: at + Vec3::new(if i & 1 == 0 { -2.0 } else { 2.0 }, l.half.y, 0.0), way: Vec3::NEG_Y },
            };
            let lifted = Pad { at: on.at - on.way * (1.0 + 6.0 * (1.0 - due(1.5))), ..on };
            ready.to(lifted, c.over(0.0, 0.24, 0.76, 1.0))
        }
        PRISE if i == b as usize & 1 => {
            // along the rim with the edge of it, under the fingers, one after another
            let q = if i == 0 { -1.0 } else { 1.0 };
            let x = q * ((l.shoulder[0] + 1.6).max(8.6) + 12.0 - 13.0 * c.from(0.24, 0.62));
            let edge = Pad { at: Vec3::new(x, RIM + 2.6 + 3.0 * c.from(0.44, 0.62), -32.4), way: Vec3::new(q * -0.72, -0.30, 0.62).normalize() };
            ready.to(edge, c.over(0.02, 0.22, 0.72, 0.96))
        }
        CLEAR => {
            // down the walls with it, so that nothing is wasted
            let z = if SOCKET[i].z > 0.0 { 1.0 } else { -1.0 };
            let x = RESTS[i].x * (1.0 - 0.75 * hump(c.from(0.12, 0.92)));
            let y = 72.0 - 12.0 * (0.5 - 0.5 * (c.from(0.10, 0.92) * std::f32::consts::TAU * 2.0).cos());
            ready.to(Pad { at: Vec3::new(x, y, z * (wall(y) - 1.6)), way: Vec3::new(0.0, -0.3, z) }, c.over(0.0, 0.22, 0.78, 1.0))
        }
        LIFT => {
            // under the arms, as one lifts a child; and a hand at the back
            let s = if i & 1 == 0 { -1.0 } else { 1.0 };
            let on = if !body {
                Pad { at: at + out * (l.half.x + 0.4), way: -out }
            } else {
                match i {
                    0 | 1 => Pad { at: at + turn * Vec3::new(s * (l.shoulder[0] + 3.4), -l.shoulder[1] - 4.6, -1.0), way: Vec3::new(-s * 0.30, 1.0, 0.10).normalize() },
                    2 => Pad { at: at + turn * Vec3::new(-2.0, -l.hip[1] * 0.7, l.half.z + 0.6), way: Vec3::new(0.2, 0.2, -1.0).normalize() },
                    _ => Pad { at: at + turn * Vec3::new(2.0, -l.hip[1] * 0.3, l.half.z + 0.6), way: Vec3::new(0.0, 0.0, -1.0) },
                }
            };
            ready.to(on, c.over(0.0, 0.22, 0.79, 0.92)).to(rest, c.from(0.92, 1.0) * 0.4)
        }
        SPILL => ready.to(rest, soft(k, 0.10 * i as f32, 0.55 + 0.10 * i as f32)),
        FOLD if c.way == 2 => ready.to(rest, 0.4 + 0.6 * soft(k, 0.08 * i as f32, 0.50 + 0.10 * i as f32)),
        FOLD => rest,
        _ => ready,
    }
}

/// Where the ear is, and what it is held to.
fn listens(c: &Cue, l: &Cargo) -> (Vec3, Vec3) {
    let (at, turn) = whom(c, l);
    let mouth = if matches!(l.sort, Sort::Body | Sort::Head) { at + turn * Vec3::new(0.0, l.head[0] * 0.36, -l.head[1] * 0.5) } else { at };
    let sway = Vec3::new(2.0 * c.sway(0.09, 0.0), 1.6 * c.sway(0.12, 0.3), 0.0);
    let away = Vec3::new(-26.0, 127.0, 37.0) + sway;
    let over = Vec3::new(-25.0, 125.0, 27.0) + sway;
    let there = c.eye.unwrap_or(Vec3::new(60.0 * c.sway(0.05, 0.0), 60.0, -140.0));
    match c.beat.what {
        IDLE => (away, there),
        WAKE => (away.lerp(over, c.from(0.1, 0.8)), there.lerp(mouth, c.from(0.0, 0.5))),
        LISTEN => {
            // right down to them, a little from one side, and it waits
            let by = Vec3::new(-19.0, if mouth.y < 66.0 { 23.0 } else { 14.0 }, if mouth.y < 66.0 { 6.0 } else { 11.0 });
            let k = c.over(0.0, 0.36, 0.70, 1.0);
            (over.lerp(mouth + by + Vec3::Y * 0.8 * c.sway(0.3, 0.0), k), mouth)
        }
        // what is in the air when it has done is dust, and that it breathes in
        CLEAR => (over.lerp(Vec3::new(-8.0, 100.0, 9.0), c.over(0.05, 0.4, 0.80, 1.0)), Vec3::new(0.0, 48.0, 0.0)),
        SPILL => (over.lerp(away, c.from(0.0, 1.0)), Vec3::new(0.0, 48.0, 0.0).lerp(there, c.from(0.1, 0.8))),
        FOLD if c.way == 2 => (over.lerp(away, c.from(0.0, 0.6)), mouth.lerp(there, c.from(0.0, 0.6))),
        FOLD => (away, there),
        _ => (over, mouth),
    }
}
/// How far the chute has come out.
fn runs_out(c: &Cue) -> f32 {
    match c.beat.what { SPILL => 16.0 * c.over(0.10, 0.50, 0.84, 1.0), _ => 0.0 }
}

fn pose(c: &Cue, j: &mut Joints) {
    let nobody = Cargo { has: 0, awake: false, soul: false, sort: Sort::Loose, ..Cargo::somebody() };
    let l = c.load.unwrap_or(nobody);
    let b = c.beat;
    // ---- the shafts, and the wheel that drives them
    let a = round(c);
    j.turn(SHAFT[0], Vec3::X, a).turn(SHAFT[1], Vec3::X, 10.0 - a);
    j.turn(PINION, Vec3::X, a + 5.0);
    // ---- the heart, and what goes out from it
    let s = beat_of(c, 0.0);
    let hard = match b.what { GRIND | PRESS | STICK | THROUGH | FOOT => 1.0, IDLE | LISTEN => 0.55, _ => 0.75 };
    for (i, q) in LR.into_iter().enumerate() {
        j.slide(HEART[i], Vec3::X * q * (0.3 + 2.0 * s * hard)).size(HEART[i], Vec3::ONE * (1.0 + 0.045 * s * hard));
    }
    for i in 0..4 {
        let g = 0.86 + 0.42 * beat_of(c, 0.10 + 0.09 * i as f32) * hard;
        j.size(VEIN + i as u8, Vec3::new(g, 0.9 + 0.1 * g, g));
    }
    // ---- the four
    for i in 0..4 {
        let p = feelers(c, &l, i);
        let [x, y, z] = FEELER[i];
        j.reach([x, y, z], p.at - p.way * BOARD, KNEES[i]);
        j.face(z, Quat::from_rotation_arc(Vec3::NEG_Y, p.way), 1.0);
    }
    // ---- the ear
    let (from, onto) = listens(c, &l);
    j.reach(EAR, from, Vec3::new(-0.35, 1.0, 0.15));
    let way = (onto - j.pivot(EAR[2])).normalize_or(Vec3::NEG_Y);
    j.face(EAR[2], Quat::from_rotation_arc(Vec3::NEG_Y, way), 1.0);
    j.slide(SKIN, Vec3::Y * (0.10 * c.sway(0.9, 0.0) + 0.7 * c.voice.clamp(0.0, 1.0) * (c.now * 83.0).sin()));
    // ---- the chute shakes when there is anything on it
    let shakes = match b.what { GRIND | PRESS | THROUGH => 0.25, CLEAR => 0.8, SPILL => 0.8 * (1.0 - c.from(0.70, 0.9)), _ => 0.0 };
    j.slide(CHUTE, Vec3::new(0.0, shakes * (c.t * 71.0).sin() * 0.5, -runs_out(c) + shakes * (c.t * 71.0).cos()));
    for i in 0..5 {
        let up = match b.what { SPILL => 40.0 * c.over(0.12, 0.26, 0.44, 0.60), _ => 0.0 };
        j.turn(CURTAIN + i as u8, Vec3::X, up + 1.4 * c.sway(0.4, i as f32 * 0.23) + shakes * 3.0 * (c.t * 23.0 + i as f32).sin());
    }
    // ---- and how fast it has been told to be
    let set = match c.way { 1 => -70.0, 2 => -35.0, _ => 35.0 };
    let set = match b.what { IDLE => 0.0, WAKE => set * c.from(0.02, 0.20), FOLD => set * (1.0 - c.from(0.6, 0.9)), _ => set };
    j.turn(LEVER, Vec3::X, set);
}

/// How large a heap there is of what is left, halves.
fn heap(l: &Cargo) -> Vec3 {
    Vec3::new(9.4, 4.0, 8.0) * (l.kilos / 62.0).cbrt().clamp(0.55, 1.35)
}
/// Where on the chute something lies: that goes with it.
const LIES: Vec3 = Vec3::new(0.0, 22.0, -50.0);

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    if hand > 0 {
        return None;
    }
    let (how, ..) = of(c.beat.arg);
    let (at, turn) = whom(c, &l);
    let here = place(at, turn);
    let fine = |b: u8| matches!(b, CLEAR | SPILL) || b == FOLD && c.way != 2;
    if l.sort == Sort::Loose && (fine(c.beat.what) || c.is(THROUGH) && c.done()) {
        // ---- it falls through to the chute, and along that it goes out
        let under = Vec3::new(0.0, 25.0, -8.0);
        let bed = j.point(CHUTE, LIES.to_array());
        let at = match c.beat.what {
            THROUGH => at.lerp(under, c.from(GONE, 1.0)),
            CLEAR => under.lerp(j.point(CHUTE, [0.0, 21.0, -26.0]), c.from(0.1, 1.0)),
            _ => j.point(CHUTE, [0.0, 21.0, -26.0]).lerp(bed, c.from(0.06, 0.62).max(if c.is(FOLD) { 1.0 } else { 0.0 })),
        };
        return Some(Grip { at: place(at, Quat::IDENTITY), held: Held { size: heap(&l) / l.half.max(Vec3::splat(0.5)), ..Held::default() } });
    }
    let mut h = Held::hung();
    if l.sort == Sort::Loose {
        h.size = heap(&l) / l.half.max(Vec3::splat(0.5));
    }
    if l.sort == Sort::Body {
        let back = here.inverse();
        for (i, at) in h.at.iter_mut().take(2).enumerate() {
            *at = hand_at(c, &l, i).map(|p| back.transform_point3(p));
        }
        let s = of(c.beat.arg).2;
        let kicks = l.soul && l.awake && !matches!(c.beat.what, IDLE | WAKE | FEEL | LIFT | FOLD);
        for (i, q) in LR.into_iter().enumerate() {
            let straight = Vec3::new(q * (l.hip[0] + 0.8), -l.hip[1] - l.leg * 0.97, -0.6);
            h.at[2 + i] = match how {
                // up in the air. They kick for as long as there is anybody to kick
                HEAD if c.is(TURN) => Some(straight),
                HEAD if !matches!(c.beat.what, IDLE | WAKE | FEEL) => {
                    let kick = if kicks { (1.0 - s / 7.0) * if c.is(LISTEN) { 0.35 } else { 1.0 } } else { 0.0 };
                    let x = (c.t * 5.3 + i as f32 * 2.6).sin();
                    Some(straight + Vec3::new(q * 1.6 * kick, 5.0 * kick * (0.5 + 0.5 * x), -8.0 * kick * x))
                }
                FEET if matches!(c.beat.what, FOOT | LISTEN | GRIND | PRESS | PRISE | STICK | THROUGH) => Some(straight),
                _ => None,
            };
        }
        h.laid = if how == FLAT && !matches!(c.beat.what, WAKE | FEEL) { if c.is(DROP) { c.from(0.3, 0.6) } else { 1.0 } } else { 0.0 };
        h.slack = if !l.soul || !l.awake { 1.0 } else { 0.0 };
        if how == HEAD && kicks {
            // (and as soon as the head is through there is nobody any more who could)
            h.slack = soft(s, 2.0, 4.0);
        }
    }
    h.shake = match c.beat.what {
        FOOT => 0.8 * hump((c.k - 0.28) / 0.4),
        GRIND | PRESS => 0.22 + 0.4 * hump((c.k * 3.0).fract()),
        THROUGH => 0.6,
        STICK => 0.7 * c.over(0.16, 0.24, 0.42, 0.50),
        BACK => 0.3,
        _ => 0.0,
    };
    Some(Grip { at: here, held: h })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let mut add = |what: Stuff, at: Vec3, way: Vec3, much: f32, hue: u32| if much > 0.02 { out.push(Fx { what, at, way, much, hue }) };
    let b = c.beat;
    let s = beat_of(c, 0.0);
    // ---- the lamp over it, what burns under it, and the heart
    add(Stuff::Glow, Vec3::new(-20.0, 90.0, 15.0), Vec3::X * 105.0, 1.0, 0xFFE8C8);
    add(Stuff::Glow, Vec3::new(0.0, 25.0, 2.0), Vec3::X * 74.0, 0.7 + 0.1 * c.sway(1.7, 0.0), 0xFF8A3C);
    add(Stuff::Glow, BEATS + Vec3::new(0.0, 0.0, -12.0), Vec3::X * 60.0, 0.35 + 0.55 * s, 0xFF4A28);
    // ---- what the hooks bring up: a little of whoever it is
    let bites = match b.what { FOOT => hump((c.k - 0.28) / 0.3), GRIND | PRESS => 0.25 + 0.75 * hump(((c.k * 3.0).fract() - 0.1) / 0.6), THROUGH if c.k < 0.75 => 1.0, CLEAR => 0.4 * (1.0 - c.k), _ => 0.0 };
    for (i, hue) in [0xE8E0D0, 0x6AA8B0, 0xC05848].into_iter().enumerate() {
        add(Stuff::Shards, NIP + Vec3::new((i as f32 - 1.0) * 5.0, 3.0, 0.0), Vec3::new((i as f32 - 1.0) * 14.0, 26.0, -6.0 + 6.0 * i as f32), bites, hue);
    }
    add(Stuff::Sparks, NIP + Vec3::Y * 2.0, Vec3::new(10.0 * c.sway(3.1, 0.0), 24.0, -12.0), 0.7 * bites * (c.t * 9.0).sin().max(0.0), 0xFFC880);
    add(Stuff::Dust, NIP + Vec3::Y * 6.0, Vec3::new(-6.0, 26.0, 10.0), 0.5 * bites, 0xA89C90);
    if c.is(STICK) {
        // it groans, and smokes at the wheels
        let hard = c.over(0.16, 0.26, 0.44, 0.52);
        add(Stuff::Smoke, Vec3::new(56.0, 50.0, 4.0), Vec3::new(8.0, 30.0, 0.0), hard, 0x6A6460);
        add(Stuff::Sparks, Vec3::new(57.0, 41.0, 0.0), Vec3::new(20.0, 12.0, -16.0), hard, 0xFFB060);
    }
    if c.is(CLEAR) {
        // up, and in at the ear
        let mouth = j.point(EAR[2], [BELL.x, BELL.y - 12.0, BELL.z]);
        let from = NIP + Vec3::Y * 8.0;
        add(Stuff::Dust, from, mouth - from, 1.2 * c.over(0.2, 0.4, 0.8, 0.95), 0xB0A498);
    }
    if matches!(b.what, SPILL) {
        add(Stuff::Dust, j.point(CHUTE, [0.0, 20.0, -44.0]), Vec3::new(0.0, 9.0, -14.0), 0.6 * c.over(0.1, 0.3, 0.7, 0.9), 0xA89C90);
        add(Stuff::Shards, j.point(CHUTE, [0.0, 17.0, -56.0]), Vec3::new(0.0, -14.0, -8.0), c.over(0.4, 0.6, 0.8, 0.95), 0xD8D0C4);
    }
    // ---- it loses a little at every beat
    add(Stuff::Drip, Vec3::new(55.0, 46.0, 24.0), Vec3::NEG_Y * 40.0, 0.12 + 0.3 * s, 0x1A1210);
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        WAKE => &[Heard(0.02, "ratchet", 0.5), Heard(0.08, "clamp", 0.6), Heard(0.14, "pulse", 0.6), Heard(0.40, "servo", 0.4), Heard(0.60, "pulse", 0.6)],
        FEEL => &[Heard(0.06, "servo", 0.4), Heard(0.26, "cloth", 0.4), Heard(0.50, "cloth", 0.4), Heard(0.74, "tick", 0.4)],
        TURN => &[Heard(0.10, "clamp", 0.5), Heard(0.20, "hydraulic", 0.6), Heard(0.60, "strain", 0.4)],
        DROP => &[Heard(0.22, "hook_on", 0.7), Heard(0.52, "thud", 0.8), Heard(0.54, "metal", 0.6), Heard(0.80, "bump", 0.5)],
        FOOT => &[Heard(0.30, "deep_crunch", 0.9), Heard(0.34, "chain_taut", 0.7), Heard(0.66, "ratchet", 0.5)],
        LISTEN => &[Heard(0.05, "servo", 0.3), Heard(0.20, "pulse", 0.5), Heard(0.45, "pulse", 0.5), Heard(0.70, "pulse", 0.5), Heard(0.97, "clamp", 0.6)],
        GRIND => &[Heard(0.04, "crunch", 0.8), Heard(0.37, "deep_crunch", 0.8), Heard(0.70, "crunch", 0.8), Heard(0.80, "gravel", 0.5)],
        PRESS => &[Heard(0.10, "thud", 0.4), Heard(0.20, "crunch", 0.8), Heard(0.40, "deep_crunch", 0.9), Heard(0.56, "thud", 0.4), Heard(0.72, "crunch", 0.8)],
        PRISE => &[Heard(0.10, "servo", 0.4), Heard(0.30, "cloth", 0.5), Heard(0.50, "screech", 0.4)],
        STICK => &[Heard(0.16, "strain", 0.9), Heard(0.34, "groan", 0.8), Heard(0.47, "ratchet", 0.8), Heard(0.84, "clamp", 0.6)],
        THROUGH => &[Heard(0.05, "crunch", 0.8), Heard(0.25, "shell_crack", 0.9), Heard(GONE, "deep_crunch", 0.9), Heard(0.70, "gravel", 0.8)],
        CLEAR => &[Heard(0.05, "gravel", 0.8), Heard(0.20, "screech", 0.3), Heard(0.35, "breath", 0.8), Heard(0.60, "rattle", 0.5)],
        SPILL => &[Heard(0.08, "rattle", 0.7), Heard(0.30, "gravel", 0.8), Heard(0.70, "gravel", 0.7)],
        BACK => &[Heard(0.02, "clamp", 0.7), Heard(0.10, "ratchet", 0.8), Heard(0.50, "ratchet", 0.7), Heard(0.80, "strain", 0.5)],
        LIFT => &[Heard(0.05, "servo", 0.5), Heard(0.18, "clamp", 0.5), Heard(0.24, "hydraulic", 0.6), Heard(0.78, "hook_on", 0.7)],
        FOLD => &[Heard(0.05, "groan", 0.3), Heard(0.20, "servo", 0.4), Heard(0.50, "bump", 0.4), Heard(0.60, "bump", 0.4), Heard(0.90, "pulse", 0.4)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::TEETH,
    draw: frame,
    calls: "the teeth",
    says: "Two shafts with hooks on them, that turn towards each other. It cannot see what it is given. It feels it all over, and it listens.",
    ways: &[
        Way { calls: "shred", says: "Down to gravel, whichever end goes in first.", plan: all_of_it },
        Way { calls: "crawl", says: "The same at a quarter of the speed. The notch for it is the brightest of the five.", plan: crawling },
        Way { calls: "reverse", says: "It gives back what it has, if it has only just been given it.", plan: backwards },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("grinder", 0.5)),
    places: 0,
    ports: &[Port { at: [0.0, 132.0, 0.0], way: [0.0, -1.0, 0.0] }, Port { at: [0.0, 22.0, -66.0], way: [0.0, 0.0, -1.0] }],
    solid: &[[-58.0, 0.0, -40.0, 58.0, 74.0, 40.0], [-54.0, 74.0, 24.0, -28.0, 152.0, 56.0], [16.0, 74.0, 20.0, 60.0, 140.0, 58.0], [-17.0, 0.0, -56.0, 17.0, 20.0, -40.0]],
}];
