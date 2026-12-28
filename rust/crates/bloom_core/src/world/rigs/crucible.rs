//! The pot.
//!
//! It hangs between two legs, in what would be the hips if it were anybody: a belly of brick as large as a room, in a cage of ribs, and it is
//! full of metal that has not been cold since it was lit. Over it there is a lid of six petals. They are blue and purple on the outside, as steel
//! is that has been hot too often. On the inside somebody has gilded them, and pricked them with holes in the pattern of a night sky; and as
//! nobody can see the inside of the lid who is not in the pot, there is no saying whom that was done for.
//!
//! Whatever is not worth selling is let down into it on a chain. Steel is heavier than they are, so they do not go under. They lie on it, and
//! turn round once, slowly. The lens goes round with them.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats
const HANG: u8 = 1;
const OPEN: u8 = 2;
const LOWER: u8 = 3;
const LOOK: u8 = 4;
const WAIT: u8 = 5;
const AGAIN: u8 = 6;
const LAY: u8 = 7;
const DROP: u8 = 8;
const FLOAT: u8 = 9;
const CLING: u8 = 10;
const PUSH: u8 = 11;
const RISE: u8 = 12;
const STIR: u8 = 13;
const SHUT: u8 = 14;
const PART: u8 = 15;
const RAKE: u8 = 16;
const LEAN: u8 = 17;
const RUN: u8 = 18;
const CHOKE: u8 = 19;
const LAST: u8 = 20;
const WIPE: u8 = 21;
const BACK: u8 = 22;
const DRAW: u8 = 23;
const BLOW: u8 = 24;
const PEEP: u8 = 25;
const FLARE: u8 = 26;

// ---- the joints
const POT: u8 = 1;
const MELT: u8 = 2;
const SKIN: u8 = 3;
const RILL: u8 = 4;
const CRUST: u8 = 5;
const PETAL: u8 = 10;
/// what opens each of them: a sleeve on the pot, and a rod that takes hold behind the hinge
const PULL: u8 = 20;
/// what shines through the brick, course by course: red as long as it is only hot, and white over that
const CRACK: u8 = 40;
const BRIGHT: u8 = 45;
const RAMS: u8 = 50;
const PINION: u8 = 54;
const NEEDLE: [u8; 2] = [55, 56];
/// a shoulder, an elbow and a wrist; and what bends the elbow
const ARM: [[u8; 3]; 2] = [[60, 61, 62], [63, 64, 65]];
const BEND: [[u8; 2]; 2] = [[66, 67], [68, 69]];
const HOIST: u8 = 70;
const REEL: u8 = 71;
const CLAW: u8 = 74;
const TINE: u8 = 75;
const RING: u8 = 82;
const ROD: u8 = 83;
const LENS: u8 = 84;
const SHADE: [u8; 2] = [85, 86];
const LUNG: u8 = 90;
const PLATE: u8 = 92;
const PUMP: u8 = 94;
const DAMPER: u8 = 98;
/// what it has poured already
const POOL: u8 = 99;
/// the links of the chain, from the hand upwards
const LINK: u8 = 100;

/// What the pot turns about, and where its lip is as it hangs.
const HIP: Vec3 = Vec3::new(0.0, 88.0, 0.0);
const LIP: Vec3 = Vec3::new(0.0, 120.0, -72.0);
/// The pot from its foot up to its rim, how far out and how high; and down again on the inside.
const BELLY: [[f32; 2]; 8] = [[0.0, 36.0], [18.0, 37.0], [33.0, 43.0], [42.0, 55.0], [47.0, 71.0], [48.0, 88.0], [46.6, 104.0], [45.0, 118.0]];
const HOLLOW: [[f32; 2]; 7] = [[45.0, 118.0], [37.5, 118.5], [38.4, 111.0], [39.5, 98.0], [39.0, 80.0], [32.0, 60.0], [0.0, 49.0]];
/// How bright the brick is inside it, from the rim down.
const GLOWS: [u32; 6] = [0x5A3020, 0x9A3A14, 0xC85A1C, 0xF08A34, 0xFFC060, 0xFFE0A0];
/// The petals: which way each of them lies from the middle, degrees from the front, and how far it goes when it is asked to open.
const WAYS: [f32; 6] = [-30.0, 30.0, 90.0, 150.0, -150.0, -90.0];
const WIDE: [f32; 6] = [138.5, 138.5, 128.0, 98.0, 98.0, 128.0];
/// How long a petal is from its hinge to its tip: how far from the middle, how high, and half as wide as it is there.
const LEAF: [[f32; 3]; 6] = [[44.0, 119.5, 24.6], [36.0, 125.0, 20.2], [26.0, 128.6, 14.6], [15.0, 129.2, 8.3], [6.0, 127.0, 3.2], [0.8, 123.0, 0.3]];
/// The courses of the brick that shines, from so high to so high.
const COURSE: [(f32, f32); 5] = [(44.0, 58.0), (58.0, 71.0), (71.0, 80.0), (95.6, 104.6), (109.0, 117.0)];
/// Where somebody hangs who is handed to it; where the chain comes off its wheel, how many links there are to it, and how far it is from one to the next.
const PORT: Vec3 = Vec3::new(0.0, 186.0, 0.0);
const TOP: Vec3 = Vec3::new(0.0, 204.0, 0.0);
const LINKS: u8 = 16;
const PITCH: f32 = 7.0;
/// Where the metal lands that comes over the lip.
const LAND: Vec3 = Vec3::new(0.0, 64.0, -96.0);
/// What waits there is the ladle's bucket. Where the middle of the crust is that lies in it, and how high it stands when it has been filled.
const BUCKET: Vec3 = Vec3::new(0.0, 39.5, -108.0);
const FILLED: f32 = 49.6;
/// Where what is in there is drawn, for nobody is to see it as long as nothing runs: at the bottom of the pot.
const HID: Vec3 = Vec3::new(0.0, 64.0, 0.0);
/// The two that push: the shoulder, the elbow and the wrist of the right one as it is drawn, and how long the rod is that it has for a hand.
const JOINTS: [[f32; 3]; 3] = [[68.0, 146.0, 36.0], [80.0, 188.0, 30.0], [54.0, 168.0, 0.0]];
const STICK: f32 = 62.0;

/// What a beat has to remember of whoever was in it, when there is nothing of them left to ask: that they were laid down and not dropped; that it was
/// a head; that it was only a thing.
const LAID: u8 = 16;
const HEAD: u8 = 32;
const THING: u8 = 64;

/// How far out something turned is at that height.
fn at_height(line: &[[f32; 2]], y: f32) -> f32 {
    for q in line.windows(2) {
        let (a, b) = (q[0], q[1]);
        if (a[1].min(b[1])..=a[1].max(b[1])).contains(&y) && (b[1] - a[1]).abs() > 1.0 {
            return a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]);
        }
    }
    38.0
}
/// Where a level lies in it that stands so high in the middle and rises so steeply towards the lip: from where to where, along the way it tips.
fn lies(high: f32, tan: f32) -> (f32, f32) {
    // (how high the brick is there, so far from the middle)
    let bed = |r: f32| if r < 32.0 { 49.0 + 11.0 * r / 32.0 } else if r < 39.0 { 60.0 + 20.0 * (r - 32.0) / 7.0 } else { 80.0 + 63.0 * (r - 39.0) };
    let over = |x: f32| high + x * tan - bed(x.abs());
    let mut ends: Option<(f32, f32)> = None;
    for i in 0..100 {
        let x = -39.5 + 0.79 * i as f32;
        let (a, b) = (over(x), over(x + 0.79));
        let at = if a > 0.0 && b > 0.0 { x + 0.79 } else if (a > 0.0) != (b > 0.0) { x + 0.79 * (a / (a - b)).clamp(0.0, 1.0) } else { continue };
        ends = Some((ends.map_or(at, |e| e.0), at));
    }
    ends.unwrap_or((32.0, 32.0))
}
/// From the middle of the pot outwards: which way is out, and which way is along the rim.
fn outward(deg: f32) -> (Vec3, Vec3) {
    let (s, c) = deg.to_radians().sin_cos();
    (Vec3::new(s, 0.0, -c), Vec3::new(c, 0.0, s))
}
/// Everything drawn since `from`, narrower that way: nothing that was ever grown is round.
fn squeezed(m: &mut M, from: usize, at: Vec3, by: Vec3) {
    for q in &mut m.q[from..] {
        q.p = q.p.map(|v| at + (v - at) * by);
        let p = q.p;
        q.n = ((p[1] - p[0]).cross(p[2] - p[1]) + (p[2] - p[1]).cross(p[3] - p[2])).normalize_or(q.n);
    }
}
/// A thin ram, a sleeve and a rod: `M::ram` has more to it than anybody would see at this size, and there are a good many of these.
#[allow(clippy::too_many_arguments)]
fn tendon(m: &mut M, sleeve: u8, rod: u8, a: Vec3, b: Vec3, r: f32, t: &str, c: crate::color::Rgb) {
    let at = |k: f32| a.lerp(b, k).to_array();
    m.joint(sleeve, a.to_array(), |m| {
        m.horn(&[at(-0.03), at(0.10), at(0.52), at(0.60)], &[r * 1.1, r, r, r * 1.3], 6, t, c);
    });
    m.joint(rod, b.to_array(), |m| m.horn(&[at(0.14), at(1.02)], &[r * 0.5], 5, "brushed", W));
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    hearth(m, &k, on);
    hips(m, &k, on);
    hood(m, &k);
    pot(m, &k, on);
    pool(m, on);
    arms(m, &k);
    chain(m, &k);
    lens(m, &k, on);
    lungs(m, &k);
    left_there(m, &k, on);
}

/// What it has poured is in the ladle; but as long as the ladle has not been told so it is this that one sees in there.
fn pool(m: &mut M, on: bool) {
    m.joint(POOL, HID.to_array(), |m| {
        m.glow = on;
        let from = m.q.len();
        m.lathe(HID.to_array(), [0.0, 1.0, 0.0], &[[22.2, -0.5], [12.0, 0.3], [0.0, 0.0]], 12, if on { "melt" } else { "slag" }, W);
        for q in &mut m.q[from..] {
            q.uv = q.p.map(|v| Vec2::new(v.x, v.z) / 32.0);
        }
        m.glow = false;
    });
}

/// What it stands over: a hearth of brick with a mouth to it, and a ring of nozzles.
fn hearth(m: &mut M, k: &Skin, on: bool) {
    m.b(0.0, 0.0, 2.0, 160.0, 2.0, 156.0, "scorched");
    for q in LR {
        m.b(q * 29.0, 2.0, 4.0, 22.0, 20.0, 74.0, "soot_brick");
        m.b(q * 28.0, 22.0, 4.0, 26.0, 3.0, 78.0, "fire_brick");
        // the cheeks of the mouth
        m.taper([q * 16.0, 2.0, -40.0], [q * 14.0, 21.0, -37.0], [9.0, 16.0], [9.0, 12.0], 0.0, "soot_brick", W);
    }
    m.b(0.0, 2.0, 30.0, 38.0, 20.0, 22.0, "soot_brick");
    m.b(0.0, 22.0, 34.0, 36.0, 3.0, 17.0, "fire_brick");
    // an arch over it, stone by stone
    for i in 0..7 {
        let a = (i as f32 / 6.0 - 0.5) * 150.0f32.to_radians();
        let (x, y) = (a.sin() * 14.0, 12.0 + a.cos() * 12.0);
        m.r(x, y, -40.0, 5.6, 7.0, 13.0, [0.0, 0.0, -a.to_degrees()], if i % 3 == 1 { "fire_brick" } else { "soot_brick" }, W);
    }
    m.b(0.0, 2.0, -2.0, 36.0, 7.0, 44.0, if on { "red_hot" } else { "clinker" });
    m.b(0.0, 9.0, 0.0, 36.0, 1.0, 40.0, if on { "ember" } else { "ash" });
    // bars across the mouth, like the lower teeth of something
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 3.4;
        m.horn(&[[x, 2.0, -45.0], [x, 8.0, -46.4], [x * 0.96, 13.0 - (i as f32 - 3.0).abs() * 0.6, -45.0]], &[1.1, 0.9, 0.2], 5, "blued", W);
    }
    m.b(0.0, 1.8, -47.0, 28.0, 2.2, 5.0, k.joint);
    // the ring under the pot, and what comes out of it
    let ring: Vec<[f32; 3]> = (0..=14).map(|i| { let (s, c) = (i as f32 / 14.0 * TAU).sin_cos(); [s * 25.0, 26.5, 2.0 - c * 25.0] }).collect();
    m.horn(&ring, &[2.6], 6, "rust_plate", W);
    for i in 0..8 {
        let (o, _) = outward(i as f32 * 45.0 + 22.5);
        let at = |r: f32, y: f32| [o.x * r, y, 2.0 + o.z * r];
        m.horn(&[at(25.0, 26.5), at(22.0, 30.0), at(17.5, 32.5)], &[1.9, 1.7, 1.2], 6, "blued", W);
        m.b(o.x * 25.0, 22.0, 2.0 + o.z * 25.0, 2.0, 4.0, 2.0, k.joint);
    }
}

/// Two legs, a pair of hips, and the back that holds up what is over it.
fn hips(m: &mut M, k: &Skin, on: bool) {
    for q in LR {
        // a pier of brick, and a foot on it with three toes
        m.b(q * 70.0, 2.0, 6.0, 26.0, 9.0, 54.0, "soot_brick");
        m.b(q * 70.0, 11.0, 6.0, 29.0, 2.0, 57.0, k.plate);
        m.taper([q * 70.0, 12.0, 6.0], [q * 69.0, 24.0, 5.0], [20.0, 26.0], [15.0, 16.0], 0.0, k.plate, k.coat);
        for (dx, dz) in [(-7.0, -20.0), (3.0, -22.0), (2.0, 21.0)] {
            m.horn(&[[q * 70.0 + dx * 0.4, 20.0, 5.0 + dz * 0.3], [q * 70.0 + dx * 0.9, 18.0, 5.0 + dz * 0.75], [q * 70.0 + dx, 13.6, 5.0 + dz]], &[4.4, 3.8, 1.8], 6, k.bone, k.tint);
        }
        // the leg: thick where it goes into the hip, and a thin one behind it
        m.horn(&[[q * 69.0, 20.0, 5.0], [q * 69.0, 28.0, 5.0], [q * 68.0, 42.0, 4.0], [q * 68.0, 58.0, 2.0], [q * 69.0, 70.0, 1.0], [q * 70.0, 80.0, 0.0], [q * 67.0, 90.0, 0.0]], &[9.0, 10.5, 7.4, 7.0, 9.4, 12.0, 10.0], 8, k.bone, k.tint);
        m.horn(&[[q * 78.0, 74.0, 2.0], [q * 80.0, 84.0, 1.0], [q * 77.0, 94.0, 0.0]], &[5.0, 6.4, 4.0], 6, k.bone, k.tint.scale(0.95));
        m.bone([q * 71.0, 13.0, 30.0], [q * 70.0, 88.0, 24.0], 4.2, k.bone, k.tint);
        m.taper([q * 70.0, 32.0, -6.6], [q * 70.0, 66.0, -7.4], [9.0, 4.0], [12.0, 4.0], 0.0, k.plate, k.coat);
        m.bolts([q * 70.0, 36.0, -9.4], [q * 70.0, 62.0, -10.0], 3, 1.6, [0.0, 0.0, -1.0]);
        // the socket
        m.lathe([q * 52.0, HIP.y, 0.0], [q, 0.0, 0.0], &[[9.0, 3.0], [14.0, 2.0], [16.5, 6.0], [16.5, 14.0], [12.0, 20.0], [0.0, 21.0]], 12, k.plate, k.coat);
        // and the wing of the hip over it: from in front, up and round behind to the spine
        let crest = [[q * 66.0, 103.0, -25.0], [q * 74.0, 118.0, -14.0], [q * 80.0, 128.0, 6.0], [q * 78.0, 135.0, 28.0], [q * 62.0, 134.0, 48.0], [q * 38.0, 124.0, 62.0], [q * 12.0, 114.0, 70.0]];
        m.horn(&crest, &[2.6, 4.6, 5.2, 5.0, 4.8, 4.4, 4.0], 7, k.bone, k.tint);
        let root = Vec3::new(q * 68.0, 92.0, 6.0);
        for i in 0..6 {
            let (a, b) = (Vec3::from(crest[i]), Vec3::from(crest[i + 1]));
            let low = |v: Vec3, l: f32| (v.lerp(root, l) + Vec3::new(q * 2.0, 0.0, 0.0)).to_array();
            // (it is thin there, and there is a hole in it, as there is in anybody's)
            let l = if i == 4 { 0.42 } else { 0.86 };
            m.film([a.to_array(), low(a, l), low(b, l), b.to_array()], k.plate, k.coat);
            m.film([a.to_array(), b.to_array(), (b.lerp(root, 0.8) - Vec3::X * q * 2.6).into(), (a.lerp(root, 0.8) - Vec3::X * q * 2.6).into()], k.bone, k.tint.scale(0.8));
        }
        for i in [1, 3, 5] {
            m.horn(&[root.to_array(), Vec3::from(crest[i]).lerp(root, 0.4).to_array(), crest[i]], &[3.4, 2.0, 2.6], 5, k.bone, k.tint);
        }
        // the blade that the arm turns on
        let [x, y, z] = JOINTS[0];
        m.taper([q * 74.0, 130.0, 34.0], [q * x, y - 2.0, z + 2.0], [10.0, 20.0], [9.0, 11.0], 0.0, k.plate, k.coat);
        // what feeds it: out of the floor, up behind the leg
        m.gut(&[[q * 80.0, 2.0, 44.0], [q * 82.0, 40.0, 40.0], [q * 80.0, 84.0, 34.0], [q * 82.0, 120.0, 40.0], [q * 71.0, 145.0, 42.0]], 2.3, k.hose, RUB);
        m.gut(&[[q * 58.0, 2.0, 70.0], [q * 52.0, 40.0, 74.0], [q * 58.0, 90.0, 70.0], [q * 40.0, 120.0, 68.0], [q * 10.0, 140.0, 76.0]], 1.8, "bio_conduit", W);
        // horns, from the hips up to the hood
        m.horn(&[[q * 74.0, 134.0, 40.0], [q * 74.0, 155.0, 46.0], [q * 60.0, 172.0, 40.0], [q * 41.0, 178.4, 25.0], [q * 24.6, 175.6, 8.6]], &[4.6, 4.2, 3.6, 3.0, 2.6], 7, k.bone, k.tint);
    }
    // ---- the back: up from the floor, and bent forward over the pot
    m.taper([0.0, 2.0, 74.0], [0.0, 24.0, 75.0], [40.0, 20.0], [18.0, 14.0], 0.0, k.plate, k.coat);
    m.spine([0.0, 20.0, 72.0], [0.0, 122.0, 71.0], 10, 9.6, [0.0, 0.0, 1.0], 4.0, k.bone, k.tint);
    m.spine([0.0, 120.0, 71.0], [0.0, 175.0, 27.0], 8, 9.0, [0.0, 0.7, 1.0], 10.0, k.bone, k.tint);
    m.taper([0.0, 104.0, 66.0], [0.0, 128.0, 68.0], [30.0, 7.0], [20.0, 6.0], 0.0, k.plate, k.coat);
    // a lamp on the left shoulder, for whoever has to see to the hinge
    m.horn(&[[-64.0, 173.0, 41.0], [-72.0, 184.0, 36.0], [-70.0, 192.0, 30.0], [-64.0, 190.0, 26.0]], &[1.1, 0.9, 0.8, 0.7], 5, k.joint, W);
    m.caged([-64.0, 184.0, 25.0], 3.4, if on { hx(0xFF5020) } else { W }, on);
}

/// What hangs over it: a cage for whoever is let down, a skirt round the foot of that, and the way out for the smoke. One sees them in there.
fn hood(m: &mut M, k: &Skin) {
    let n = 12;
    for i in 0..n {
        let (o, _) = outward(i as f32 * 30.0 + 15.0);
        let at = |r: f32, y: f32| (o * r + Vec3::Y * y).to_array();
        m.horn(&[at(23.6, 179.0), at(21.4, 174.0), at(22.6, 168.0), at(31.0, 159.0), at(34.6, 152.6), at(33.4, 149.6)], &[1.0, 1.8, 1.9, 2.2, 1.8, 0.4], 5, k.bone, k.tint.scale(0.94 + 0.06 * (i % 2) as f32));
    }
    // its rim, like a collar. Over that there is nothing but the head of whoever hangs in it: what comes down the chutes needs the room, and one likes to see
    // their faces
    m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[20.4, 174.2], [24.8, 175.0], [25.8, 177.8], [21.4, 177.4], [20.4, 174.2]], 14, k.plate, k.coat);
    m.lathe([0.0, 166.6, 0.0], [0.0, 1.0, 0.0], &[[22.4, 0.0], [25.8, 0.3], [25.4, 2.4], [22.0, 2.6]], 12, k.joint, W);
    // the skirt: a sheet between every two ribs, or there was. Some have burnt through, and one is new
    for i in 0..12 {
        let (a, b) = (outward(i as f32 * 30.0 + 15.0).0, outward(i as f32 * 30.0 + 45.0).0);
        let at = |o: Vec3, r: f32, y: f32| (o * r + Vec3::Y * y).to_array();
        let (t, c) = match i { 3 => ("rust_plate", W), 7 | 10 => ("blued", W), _ => (k.plate, k.coat.scale(0.9 + 0.03 * (i % 4) as f32)) };
        if !matches!(i, 0 | 5) {
            m.film([at(a, 30.8, 159.4), at(a, 34.4, 153.0), at(b, 34.4, 153.0), at(b, 30.8, 159.4)], t, c);
        }
        if !matches!(i, 5 | 8 | 11) {
            m.film([at(a, 23.0, 169.0), at(a, 30.6, 160.0), at(b, 30.6, 160.0), at(b, 23.0, 169.0)], t, c);
        }
    }
    m.lathe([0.0, 159.0, 0.0], [0.0, 1.0, 0.0], &[[30.0, 0.0], [32.2, 0.0], [32.2, 1.8], [30.0, 1.8]], 12, k.joint, W);
    // two pipes that take away what comes off the fire
    for q in LR {
        m.gut(&[[q * 34.0, 14.0, 44.0], [q * 40.0, 20.0, 66.0], [q * 36.0, 60.0, 78.0], [q * 32.0, 110.0, 80.0], [q * 34.0, 150.0, 78.0], [q * 34.0, 186.0, 76.0]], 6.0, "windpipe", hx(0x70686A));
        m.round([q * 34.0, 184.0, 76.0], [q * 34.0, 194.0, 76.0], 7.4, 8.6, 8, "rust_plate", W);
        m.round([q * 34.0, 60.0, 78.0], [q * 34.6, 66.0, 78.3], 7.2, 7.2, 8, k.joint, W);
        // and one each out of the skirt into those
        m.gut(&[[q * 22.0, 165.0, 12.0], [q * 30.0, 172.0, 34.0], [q * 34.0, 168.0, 58.0], [q * 34.0, 160.0, 74.0]], 3.0, "windpipe", hx(0x70686A));
    }
    // the ring that the lens runs round on
    let ring: Vec<[f32; 3]> = (0..=16).map(|i| { let (s, c) = (i as f32 / 16.0 * TAU).sin_cos(); [s * 30.0, 153.6, c * 30.0] }).collect();
    m.horn(&ring, &[1.1], 5, "brushed", W);
    for i in 0..6 {
        let (o, _) = outward(i as f32 * 60.0 + 15.0);
        m.horn(&[(o * 30.0 + Vec3::Y * 153.6).to_array(), (o * 32.6 + Vec3::Y * 156.4).to_array()], &[0.9], 4, k.joint, W);
    }
}

/// The pot itself, and everything that goes over with it when it tips.
fn pot(m: &mut M, k: &Skin, on: bool) {
    m.joint(POT, HIP.to_array(), |m| {
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &BELLY, 18, "soot_brick", W);
        // (brick, inside, and it shines: less and less, the further it is from what is in there)
        for (i, q) in HOLLOW.windows(2).enumerate() {
            m.glow = on && i > 0;
            m.lathe([0.0; 3], [0.0, 1.0, 0.0], q, 18, "fire_brick", if on { hx(GLOWS[i]) } else { hx(0x8A7060) });
        }
        m.glow = false;
        // ---- the cage
        for i in 0..12 {
            let (o, _) = outward(i as f32 * 30.0 + 15.0);
            let at = |r: f32, y: f32| (o * r + Vec3::Y * y).to_array();
            m.horn(&[at(8.0, 35.0), at(35.0, 41.6), at(45.0, 55.0), at(50.0, 72.0), at(51.0, 90.0), at(48.6, 110.0), at(46.0, 120.0), at(41.0, 121.6)], &[2.6, 3.3, 3.2, 2.9, 2.7, 2.4, 2.2, 1.2], 5, k.bone, k.tint.scale(0.92 + 0.08 * (i % 3) as f32));
        }
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.0, 30.0], [7.0, 31.4], [11.0, 35.0], [10.0, 38.4]], 9, k.joint, W);
        for (y, r) in [(60.0, 45.6), (104.6, 48.2)] {
            m.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[r - 2.0, 0.0], [r + 1.4, 0.6], [r + 1.4, 3.8], [r - 2.0, 4.4]], 18, k.joint, W);
        }
        // the girdle it hangs by
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[48.0, 80.0], [53.0, 82.0], [54.0, 88.0], [53.0, 94.0], [48.0, 96.0]], 18, k.plate, k.coat);
        for q in LR {
            m.round([q * 50.0, HIP.y, 0.0], [q * 58.0, HIP.y, 0.0], 13.0, 9.0, 9, k.plate, k.coat);
            m.lathe([q * 62.0, HIP.y, 0.0], [q, 0.0, 0.0], &[[5.0, -8.6], [11.0, 0.0], [5.0, 8.6]], 9, "brushed", OILED);
            m.round([q * 66.0, HIP.y, 0.0], [q * 83.0, HIP.y, 0.0], 4.6, 4.2, 7, "brushed", W);
        }
        // ---- on the left of it half a wheel with teeth, by which it is turned
        let x = -79.0;
        let rim = |a: f32, r: f32| [x, HIP.y - a.to_radians().cos() * r, a.to_radians().sin() * r];
        m.horn(&(0..=8).map(|i| rim(-64.0 + i as f32 * 15.75, 26.0)).collect::<Vec<_>>(), &[2.6], 4, k.joint, W);
        for a in [-60.0, -20.0, 20.0, 58.0] {
            m.taper(rim(a, 4.0), rim(a, 25.0), [3.0, 8.0], [3.0, 5.0], 0.0, k.plate, k.coat);
        }
        for i in 0..15 {
            m.taper(rim(-64.0 + i as f32 * 9.0, 26.6), rim(-64.0 + i as f32 * 9.0, 31.0), [4.2, 2.8], [3.8, 1.6], 0.0, "brass", OILED);
        }
        // ---- the lower lip of it: a chin of steel, a jaw on either side of that, and brick between them
        for (i, w) in [(0, 27.0), (1, 23.0), (2, 19.0), (3, 15.0)] {
            // (each of them laps over the one behind it)
            let at = |d: f32, up: f32| [0.0, 90.0 + d * 0.72 + up, -50.0 - d * 0.70 + up * 0.8];
            let d = i as f32 * 8.4;
            m.taper(at(d, 0.0), at(d + 11.0, 2.2), [w, 5.0], [w - 5.0, 3.0], 0.0, k.plate, k.coat.scale(1.0 - 0.06 * i as f32));
        }
        m.horn(&[[0.0, 97.0, -40.0], [0.0, 106.0, -56.0], [0.0, 114.0, -70.0]], &[11.0, 8.0, 4.0], 6, "soot_brick", W);
        for q in LR {
            m.horn(&[[q * 20.0, 100.0, -39.0], [q * 16.0, 113.0, -48.0], [q * 12.0, 120.0, -60.0], [q * 7.6, 122.2, -69.0], [q * 3.6, 120.0, -73.0]], &[6.0, 5.6, 4.4, 3.0, 1.6], 6, k.bone, k.tint);
            m.taper([q * 12.0, 109.0, -38.0], [q * 7.6, 118.0, -72.0], [5.0, 12.0], [3.0, 7.0], 0.0, "fire_brick", if on { hx(0xE8A070) } else { W });
        }
        m.glow = on;
        m.film([[-10.0, 112.6, -35.0], [-6.6, 118.8, -71.4], [6.6, 118.8, -71.4], [10.0, 112.6, -35.0]], "fire_brick", if on { hx(0xD05818) } else { hx(0x8A7060) });
        m.glow = false;
        m.taper([-6.4, 118.2, -72.4], [6.4, 118.2, -72.4], [3.0, 3.0], [3.0, 3.0], 0.0, "blued", W);
        m.joint(RILL, [0.0, 113.6, -34.0], |m| {
            m.glow = on;
            m.film([[-6.6, 113.8, -34.0], [-4.6, 120.0, -72.4], [4.6, 120.0, -72.4], [6.6, 113.8, -34.0]], "melt", W);
            m.film([[-4.6, 120.0, -72.4], [-4.2, 116.6, -74.9], [4.2, 116.6, -74.9], [4.6, 120.0, -72.4]], "melt", W);
            m.glow = false;
        });
        // what has run over it, and set there
        for (x, l) in [(-5.4, 6.0), (-2.6, 9.0), (0.6, 5.0), (3.0, 7.6), (5.6, 4.4)] {
            m.taper([x, 118.0, -73.4], [x * 1.04, 118.0 - l, -73.0], [2.6, 2.2], [0.5, 0.5], 0.0, "clinker", W);
        }
        m.joint(CRUST, [0.0, 119.0, -64.0], |m| {
            m.taper([-1.0, 118.0, -56.0], [0.6, 120.0, -73.0], [11.0, 3.6], [8.0, 3.0], 0.0, "slag", W);
            m.taper([-4.0, 119.4, -62.0], [-3.0, 122.4, -68.0], [5.0, 2.4], [3.0, 1.6], 0.0, "slag", W);
            m.taper([3.0, 119.0, -58.0], [4.0, 121.6, -64.0], [4.4, 2.2], [2.6, 1.6], 0.0, "clinker", W);
        });
        for i in 0..12 {
            let (o, t) = outward(i as f32 * 30.0 + 24.0 * m.s.h(60 + i));
            if o.z < -0.94 { continue }
            let a = o * 41.5 + Vec3::Y * 118.0;
            m.taper((a - t * 5.0).into(), (a + t * 5.0 + Vec3::Y * 0.8).into(), [6.0, 3.0], [4.4, 2.0 + 2.0 * m.s.h(80 + i)], 0.0, if i % 3 == 0 { "clinker" } else { "slag" }, W);
        }
        // ---- what shines out between the bricks: cracks from the foot of it to the rim, and one sees by them how high it stands
        let look = m.s.clone();
        for (tier, (y0, y1)) in COURSE.into_iter().enumerate() {
            let mid = (y0 + y1) * 0.5;
            for (id, wide, off, t) in [(CRACK, 1.5, 0.34, "red_hot"), (BRIGHT, 0.7, 0.56, "melt")] {
                m.joint(id + tier as u8, [0.0, mid, 0.0], |m| {
                    m.glow = on;
                    for i in 0..12 {
                        // (no two of them run the same way, and each goes on in the next course where it stopped in this)
                        let bend = |y: f32| (look.h(100 + i * 7 + (y * 0.5) as i64) - 0.5) * 9.0;
                        let at = |y: f32, w: f32| { let (o, t) = outward(i as f32 * 30.0 + bend(y)); (o * (at_height(&BELLY, y) + off) + Vec3::Y * y + t * w).to_array() };
                        for (lo, hi, wl, wh) in [(y0, mid, wide * 0.7, wide), (mid, y1, wide, wide * 0.7)] {
                            m.decal([at(hi, wh), at(lo, wl), at(lo, -wl), at(hi, -wh)], t, W);
                        }
                    }
                    m.glow = false;
                });
            }
        }
        // ---- and what is in it
        m.joint(MELT, [0.0, 91.0, 0.0], |m| {
            m.joint(SKIN, [0.0, 91.0, 0.0], |m| {
                m.glow = on;
                let from = m.q.len();
                m.lathe([0.0, 91.0, 0.0], [0.0, 1.0, 0.0], &[[40.0, -0.6], [27.0, 0.4], [14.0, -0.3], [0.0, 0.3]], 12, if on { "melt" } else { "slag" }, W);
                // (one picture over all of it, for it has no rings)
                for q in &mut m.q[from..] {
                    q.uv = q.p.map(|v| Vec2::new(v.x, v.z) / 40.0);
                }
                m.glow = false;
                for i in 0..8 {
                    let (o, t) = outward(i as f32 * 45.0 + 30.0 * m.s.h(140 + i));
                    let a = o * (31.0 + 5.0 * m.s.h(150 + i)) + Vec3::Y * 91.2;
                    let w = 4.0 + 5.0 * m.s.h(160 + i);
                    m.taper((a - t * w).into(), (a + t * w * 0.8).into(), [5.0, 1.4], [2.6, 1.0], 0.0, "slag", W);
                }
            });
        });
        for i in 0..6 {
            petal(m, k, i, on);
        }
    });
    // ---- what tips it: two rams behind, and a small wheel that goes in the half of a large one
    for (i, q) in LR.into_iter().enumerate() {
        m.ram(RAMS + i as u8 * 2, RAMS + 1 + i as u8 * 2, [q * 25.0, 8.0, 64.0], [q * 23.0, 84.0, 47.0], 4.6, k.joint, W);
        m.b(q * 25.0, 2.0, 64.0, 13.0, 5.0, 12.0, k.plate);
        m.horn(&[[q * 25.0 - 6.0, 8.0, 64.0], [q * 25.0 + 6.0, 8.0, 64.0]], &[2.4], 6, "brushed", W);
    }
    let o = [-79.0, HIP.y - 24.6, 24.6];
    m.joint(PINION, o, |m| m.cog(o, [1.0, 0.0, 0.0], 6.4, 5.0, 9, "brass", OILED));
    m.round([-84.0, o[1], o[2]], [-66.0, o[1], o[2]], 2.2, 2.2, 6, "brushed", W);
    m.taper([-72.0, o[1] - 8.0, o[2] + 2.0], [-72.0, o[1] + 6.0, o[2] + 1.0], [7.0, 12.0], [6.0, 8.0], 0.0, k.joint, W);
}

/// One of the six. It lies over the pot, with its tip in the middle, and it goes up and out about its foot.
fn petal(m: &mut M, k: &Skin, i: usize, on: bool) {
    let (o, t) = outward(WAYS[i]);
    let at = |r: f32, w: f32, y: f32| o * r + t * w + Vec3::Y * y;
    let foot = at(44.6, 0.0, 119.0);
    m.joint(PETAL + i as u8, foot.to_array(), |m| {
        // across it there are three points at each of its stations, and the one in the middle is highest
        let row = |j: usize, low: f32| { let [r, y, w] = LEAF[j]; let up = [0.0, 1.8, 2.2, 1.8, 0.9, 0.0][j]; [at(r, -w, y - low), at(r, 0.0, y + up - low), at(r, w, y - low)] };
        let (mut out, mut into, mut edge) = (vec![], vec![], vec![]);
        for j in 0..5 {
            let (a, b, c, d) = (row(j, 0.0), row(j + 1, 0.0), row(j, 1.3), row(j + 1, 1.3));
            for h in 0..2 {
                out.push(([b[h], b[h + 1], a[h + 1], a[h]], j as f32 * 9.0));
                into.push(([d[h + 1], d[h], c[h], c[h + 1]], j as f32 * 9.0));
            }
            edge.push(([a[0], c[0], d[0], b[0]], 0.0));
            edge.push(([b[2], d[2], c[2], a[2]], 0.0));
        }
        let (c, h) = (at(26.0, 0.0, 126.0), Vec3::new(14.0, 3.0, 20.0));
        let turn = Quat::from_rotation_y(-WAYS[i].to_radians());
        m.faces(c, h, turn, "blued", W, out);
        m.faces(c, h, turn, if on { "gold" } else { "brass" }, W, into);
        m.faces(c, h, turn, k.joint, W, edge);
        // a rib down the middle of it, and veins from there to the edge
        let mid = |j: usize| { let [r, y, _] = LEAF[j]; at(r, 0.0, y + [0.6, 2.2, 2.6, 2.2, 1.2, 0.2][j]) };
        m.horn(&(0..6).map(|j| mid(j).to_array()).collect::<Vec<_>>(), &[2.4, 2.0, 1.7, 1.3, 0.9, 0.3], 5, k.bone, k.tint);
        let brim = |z: f32, q: f32| { let (j, u) = ((z as usize).min(4), z - (z as usize).min(4) as f32); let ([r0, y0, w0], [r1, y1, w1]) = (LEAF[j], LEAF[j + 1]); at(r0 + (r1 - r0) * u, q * (w0 + (w1 - w0) * u), y0 + (y1 - y0) * u) };
        for q in LR {
            for (j, z) in [(0usize, 0.8), (1, 1.9), (2, 2.9)] {
                m.taper(mid(j).to_array(), (brim(z, q) + Vec3::Y * 0.5).to_array(), [2.2, 2.0], [0.7, 0.8], 0.0, k.bone, k.tint.scale(0.92));
            }
            // and lashes, that go between those of the next
            for n in 0..5 {
                let a = brim(0.35 + n as f32 * 0.82, q);
                let long = 5.0 - 0.6 * n as f32;
                let tip = a + t * q * long + Vec3::Y * long * 0.9 - o * long * 0.4;
                m.film([(a + o * 0.7).into(), (a - o * 0.7).into(), (tip - o * 0.1).into(), (tip + o * 0.1).into()], "brushed", IVORY);
            }
            m.taper((foot + t * q * 3.4 - o * 1.0).into(), (foot + t * q * 2.6 + o * 8.4 + Vec3::Y * 5.6).into(), [2.0, 4.6], [1.8, 2.8], 0.0, k.joint, W);
        }
        m.horn(&[(foot - t * 15.0).to_array(), (foot + t * 15.0).to_array()], &[2.5], 6, k.joint, W);
        // ---- the holes in it. From outside there is light in them; from inside, whatever anybody who looks up there takes it for
        for n in 0..11 {
            let h = |x: i64| m.s.h(200 + i as i64 * 40 + n * 3 + x);
            let (z, w) = (0.3 + 3.5 * h(0), (h(1) - 0.5) * 1.5);
            let (j, u, q) = (z as usize, z.fract(), if w < 0.0 { 0 } else { 2 });
            let (a, b) = (row(j, 0.0), row(j + 1, 0.0));
            let on_it = |u: f32, w: f32| a[1].lerp(a[q], w).lerp(b[1].lerp(b[q], w), u);
            let c = on_it(u, w.abs());
            let (x, z) = ((b[1] - a[1]).normalize_or(o), (a[q] - a[1]).normalize_or(t));
            let up = x.cross(z) * x.cross(z).y.signum();
            let big = if n % 4 == 0 { 0.95 } else { 0.5 };
            m.glow = on;
            for (high, flip) in [(0.14, 1.0), (-1.5, -1.0)] {
                let (c, z) = (c + up * high, z * flip * x.cross(z).y.signum());
                m.decal([(c - x * big - z * big).into(), (c + x * big - z * big).into(), (c + x * big + z * big).into(), (c - x * big + z * big).into()], if on { "lamp_white" } else { "cast_black" }, if on { hx(0xFFE2A0) } else { W });
            }
            m.glow = false;
        }
    });
    tendon(m, PULL + i as u8 * 2, PULL + 1 + i as u8 * 2, at(51.4, 0.0, 95.0), at(52.2, 0.0, 124.0), 1.9, k.joint, W);
}

/// Two long arms. What they have for hands is a fork, and a rake.
fn arms(m: &mut M, k: &Skin) {
    for (i, q) in LR.into_iter().enumerate() {
        let [a, b, c] = JOINTS.map(|p| Vec3::new(q * p[0], p[1], p[2]));
        let across = (b - a).cross(c - b).normalize_or(Vec3::Z);
        let pin = |m: &mut M, p: Vec3, r: f32, w: f32, t: &str| m.round((p - across * w).into(), (p + across * w).into(), r, r, 7, t, W);
        m.joint(ARM[i][0], a.into(), |m| {
            pin(m, a, 5.0, 4.6, k.joint);
            pin(m, a, 2.0, 5.6, "brushed");
            let at = |k: f32| a.lerp(b, k).to_array();
            m.horn(&[at(0.0), at(0.16), at(0.4), at(0.8), at(1.0)], &[3.6, 4.8, 3.4, 2.7, 3.6], 6, k.bone, k.tint);
            let out = across.cross((b - a).normalize_or(Vec3::Y)) * q;
            m.taper((a.lerp(b, 0.14) - out * 3.0).into(), (a.lerp(b, 0.78) - out * 2.4).into(), [6.6, 2.4], [4.0, 1.8], 0.0, k.plate, k.coat);
            m.hose((a + across * 4.0).into(), (b + across * 3.4).into(), 4.0, 1.2, k.hose, RUB);
            m.joint(ARM[i][1], b.into(), |m| {
                pin(m, b, 4.0, 4.0, k.joint);
                pin(m, b, 1.7, 5.0, "brass");
                let at = |k: f32| b.lerp(c, k).to_array();
                m.horn(&[at(0.0), at(0.14), at(0.34), at(0.86), at(1.0)], &[3.0, 3.8, 2.4, 1.9, 2.6], 6, k.bone, k.tint);
                m.hose((b - across * 3.4).into(), (c - across * 2.0).into(), 3.6, 1.0, k.hose, RUB);
                m.joint(ARM[i][2], c.into(), |m| {
                    let at = |d: f32| [c.x, c.y - d, c.z];
                    m.round(at(-2.4), at(5.0), 3.4, 2.4, 7, k.plate, k.coat);
                    m.horn(&[at(3.0), at(STICK - 9.0)], &[1.5, 1.1], 6, "blued", W);
                    m.round(at(6.0), at(13.0), 2.2, 2.0, 7, "leather", W);
                    if i == 0 {
                        // two prongs, bent a little inwards, so that nothing slips off
                        for z in LR {
                            m.horn(&[at(STICK - 10.0), [c.x + z * 4.2, c.y - STICK + 7.0, c.z], [c.x + z * 4.6, c.y - STICK + 2.0, c.z], [c.x + z * 3.4, c.y - STICK - 1.0, c.z]], &[1.3, 1.2, 1.0, 0.4], 5, "blued", W);
                        }
                    } else {
                        m.taper([c.x - 7.0, c.y - STICK + 1.0, c.z], [c.x + 7.0, c.y - STICK + 1.0, c.z], [1.4, 6.4], [1.4, 6.4], 0.0, "blued", W);
                        m.taper(at(STICK - 12.0), at(STICK - 2.0), [1.8, 1.8], [8.0, 1.8], 0.0, "blued", W);
                    }
                });
            });
        });
        let [p, r] = bent(q);
        tendon(m, BEND[i][0], BEND[i][1], p, r, 1.9, k.joint, W);
    }
}
/// The two ends of what bends the elbow of one of them, on the upper length and on the lower, as they are drawn.
fn bent(q: f32) -> [Vec3; 2] {
    let [a, b, c] = JOINTS.map(|p| Vec3::new(q * p[0], p[1], p[2]));
    let into = (a.lerp(c, 0.5) - b).normalize_or(Vec3::NEG_Y);
    [a.lerp(b, 0.12) + into * 5.0, b.lerp(c, 0.42) + into * 2.6]
}

/// What lets them down: a wheel on the end of the back, a chain that goes over it, and a hand with six fingers.
fn chain(m: &mut M, k: &Skin) {
    // an arch from the one side of the hood to the other, high enough for whatever comes down the chutes to come in under it
    let arch = [[-23.4, 173.0, 3.6], [-27.0, 187.0, 4.6], [-25.0, 200.0, 4.4], [-16.0, 207.0, 3.8], [0.0, 207.4, 3.8], [16.0, 207.0, 3.8], [25.0, 200.0, 4.4], [27.0, 187.0, 4.6], [23.4, 173.0, 3.6]];
    m.horn(&arch, &[2.6, 3.0, 2.6, 2.2, 1.9, 2.2, 2.6, 3.0, 2.6], 6, k.bone, k.tint);
    // a wheel hangs in the middle of it, and another at its shoulder; and what winds the chain in is on the outside, where nothing falls on it
    for (x, y, r) in [(-3.6, 203.4, 3.2), (-27.6, 200.6, 3.2)] {
        m.round([x, y, -1.5], [x, y, 1.5], r, r, 8, "blued", W);
        m.round([x, y, -2.4], [x, y, 5.6], 1.1, 1.1, 5, "brushed", W);
    }
    m.chain([-4.0, 206.8, 0.0], [-27.0, 204.0, 0.0], 3.6, OILED);
    m.chain([-30.8, 200.0, 0.0], [-34.2, 184.0, 0.0], 3.6, OILED);
    m.taper([-26.0, 176.0, 8.4], [-30.6, 184.6, 8.4], [9.0, 3.0], [6.0, 3.0], 0.0, k.joint, W);
    m.round([-30.0, 183.0, -7.0], [-30.0, 183.0, 10.4], 1.7, 1.7, 6, "brushed", W);
    m.joint(REEL, [-30.0, 183.0, 0.0], |m| {
        m.round([-30.0, 183.0, -5.4], [-30.0, 183.0, 5.4], 4.2, 4.2, 9, "blued", W);
        m.cog([-30.0, 183.0, -6.8], [0.0, 0.0, 1.0], 5.6, 2.2, 8, "brass", OILED);
    });
    let low = |d: f32| [TOP.x, TOP.y - d, TOP.z];
    let long = LINKS as f32 * PITCH;
    m.joint(HOIST, TOP.to_array(), |m| {
        for n in 0..LINKS {
            let d = long - (n as f32 + 0.5) * PITCH;
            m.joint(LINK + n, low(d), |m| {
                // (each stands across the one before it)
                let (u, v) = if n % 2 == 0 { (Vec3::X, Vec3::Z) } else { (Vec3::Z, Vec3::X) };
                let o = Vec3::from(low(d));
                let w = |i: Vec3| if v == Vec3::Z { [i.x, i.y] } else { [i.y, i.x] };
                for q in LR {
                    m.taper((o + u * q * 1.9 - Vec3::Y * 4.2).into(), (o + u * q * 1.9 + Vec3::Y * 4.2).into(), w(Vec3::new(1.2, 1.4, 0.0)), w(Vec3::new(1.2, 1.4, 0.0)), 0.0, "brushed", OILED);
                    m.taper((o - u * 1.9 + Vec3::Y * q * 4.0).into(), (o + u * 1.9 + Vec3::Y * q * 4.0).into(), [1.3, 1.3], [1.3, 1.3], 0.0, "brushed", W);
                }
            });
        }
        let hub = low(long);
        m.joint(CLAW, hub, |m| {
            let at = |r: f32, y: f32, o: Vec3| (Vec3::from(hub) + o * r + Vec3::Y * y).to_array();
            m.round(at(0.0, 2.6, Vec3::X), at(0.0, -1.6, Vec3::X), 3.0, 4.6, 8, k.plate, k.coat);
            m.round(at(0.0, 4.6, Vec3::X), at(0.0, 2.0, Vec3::X), 1.6, 2.4, 6, "brass", W);
            for i in 0..6 {
                let (o, t) = outward(i as f32 * 60.0);
                m.joint(TINE + i as u8, at(4.0, -1.0, o), |m| {
                    m.horn(&[at(3.4, -0.8, o), at(8.2, -4.0, o), at(8.6, -9.4, o), at(3.4, -16.6, o)], &[1.3, 1.4, 1.1, 0.3], 5, "brushed", OILED);
                    m.horn(&[(Vec3::from(at(4.0, -1.0, o)) - t * 1.7).to_array(), (Vec3::from(at(4.0, -1.0, o)) + t * 1.7).to_array()], &[1.2], 5, k.joint, W);
                });
            }
        });
    });
}

/// What it looks with. It runs round on a ring under the hood, so that there is no side from which it cannot look into the pot, or out.
fn lens(m: &mut M, k: &Skin, on: bool) {
    m.joint(RING, [0.0, 153.6, 0.0], |m| {
        m.b(0.0, 150.6, -30.0, 9.0, 6.0, 5.4, k.joint);
        for q in LR {
            m.round([q * 3.4, 155.0, -33.4], [q * 3.4, 155.0, -26.8], 1.7, 1.7, 7, "brass", W);
        }
        m.joint(ROD, [0.0, 150.0, -30.0], |m| {
            m.horn(&[[0.0, 172.0, -30.0], [0.0, 146.0, -30.0]], &[0.9], 6, "brushed", W);
            m.horn(&[[1.6, 150.0, -29.0], [2.6, 147.0, -27.6], [1.2, 144.0, -27.0]], &[0.6], 5, "cable_black", W);
            m.joint(LENS, [0.0, 144.0, -30.0], |m| {
                let [x, y, z] = [0.0, 144.0, -30.0];
                m.horn(&[[x - 4.4, y, z], [x + 4.4, y, z]], &[1.8], 7, "brass", W);
                m.round([x, y, z + 6.0], [x, y, z - 2.0], 2.8, 4.4, 9, k.plate, k.coat);
                m.round([x, y, z - 2.0], [x, y, z - 5.0], 5.4, 5.0, 10, "brass", OILED);
                m.pic(x, y - 4.0, z - 5.3, 8.0, 8.0, [0.0; 3], "lens", W);
                m.round([x + 4.0, y + 3.6, z + 4.0], [x + 4.0, y + 3.6, z - 4.4], 1.0, 1.4, 6, k.joint, W);
                if on { m.glow(x + 4.0, y + 2.9, z - 5.0, 1.5, 1.5, 0.4, "lamp_white", k.eye) }
                for (i, q) in LR.into_iter().enumerate() {
                    m.joint(SHADE[i], [x, y + q * 4.6, z - 5.0], |m| m.taper([x, y + q * 5.4, z - 4.6], [x, y + q * 1.4, z - 6.6], [10.4, 1.0], [8.0, 0.7], 0.0, k.joint, W));
                }
            });
        });
    });
}

/// Two bellows that hang in front of the legs. They were made after something, and nobody needs to be told after what.
fn lungs(m: &mut M, k: &Skin) {
    let wind = hx(0x7A6660);
    for (i, q) in LR.into_iter().enumerate() {
        let (x, z) = (q * 67.0, -43.0);
        // what they hang from; and what they breathe through
        m.horn(&[[q * 68.0, 104.0, -22.0], [q * 68.0, 105.0, -34.0], [x, 98.0, z]], &[3.4, 3.2, 2.8], 6, k.bone, k.tint);
        m.round([x, 98.0, z], [x, 89.0, z], 3.4, 5.0, 8, k.joint, W);
        m.gut(&[[x, 93.0, z + 2.0], [q * 56.0, 88.0, -48.0], [q * 50.0, 66.0, -51.0], [q * 48.0, 36.0, -47.0], [q * 42.0, 18.0, -34.0], [q * 38.0, 15.0, -26.0]], 3.4, "windpipe", hx(0x8A8488));
        // a small pair of ribs over each, that it swells between
        for s in LR {
            m.horn(&[[x + q * 1.0, 95.0, z - 3.0 * s], [x + q * 4.0 + 6.0 * s, 84.0, z - 11.0], [x + q * 4.0 + 9.0 * s, 66.0, z - 14.0], [x + q * 3.0 + 7.0 * s, 48.0, z - 12.0]], &[1.3, 1.4, 1.2, 0.4], 5, k.bone, k.tint);
        }
        m.joint(LUNG + i as u8, [x, 91.0, z], |m| {
            // in folds; narrow at the top, and broad where it rests on what works it; and a small one that lies against it on the inner side
            let from = m.q.len();
            let n = 11;
            let line: Vec<[f32; 3]> = (0..=n).map(|j| { let u = j as f32 / n as f32; [x + q * 3.0 * (u * PI).sin(), 91.0 - 52.0 * u, z] }).collect();
            let wide: Vec<f32> = (0..=n).map(|j| { let u = j as f32 / n as f32; (4.0 + 12.4 * (u * 1.9).min(1.0).powf(0.7) * (1.0 - 0.45 * (u - 0.72).max(0.0) * 2.0)) + if j % 2 == 0 { -1.4 } else { 1.2 } }).collect();
            m.horn(&line, &wide, 8, "leather", wind);
            squeezed(m, from, Vec3::new(x, 91.0, z), Vec3::new(1.0, 1.0, 0.84));
            let from = m.q.len();
            m.horn(&(0..=6).map(|j| { let u = j as f32 / 6.0; [x - q * (7.0 + 5.0 * (u * PI).sin()), 82.0 - 32.0 * u, z + 1.0] }).collect::<Vec<_>>(), &[2.4, 5.6, 5.4, 7.8, 6.6, 6.8, 2.6], 6, "leather", wind.scale(0.84));
            squeezed(m, from, Vec3::new(x, 91.0, z), Vec3::new(1.0, 1.0, 0.9));
        });
        m.joint(PLATE + i as u8, [x, 38.0, z], |m| {
            m.round([x + q * 0.6, 40.0, z], [x, 36.0, z], 9.4, 10.4, 9, k.plate, k.coat);
        });
        m.ram(PUMP + i as u8 * 2, PUMP + 1 + i as u8 * 2, [x, 6.0, z], [x, 37.0, z], 3.4, k.joint, W);
        m.b(x, 2.0, z, 18.0, 5.0, 16.0, "soot_brick");
    }
}

/// Which way the two glasses on the right leg look: to whoever stands at the mouth of the hearth.
const SEEN: Vec3 = Vec3::new(-0.35, 0.0, -1.0);
/// A round glass with figures on it, and a needle on a joint of its own that points straight up as it is drawn.
fn glass(m: &mut M, at: [f32; 3], r: f32, id: u8) {
    let (o, w) = (Vec3::from(at), SEEN.normalize());
    let x = Vec3::Y.cross(w);
    let on = |a: f32, b: f32, d: f32| (o + x * a * r + Vec3::Y * b * r + w * d * r).to_array();
    m.round(on(0.0, 0.0, -0.4), on(0.0, 0.0, 0.12), r * 1.14, r * 1.06, 10, "brass", OILED);
    m.decal([on(-0.86, 0.86, 0.16), on(-0.86, -0.86, 0.16), on(0.86, -0.86, 0.16), on(0.86, 0.86, 0.16)], "dial", W);
    m.joint(id, on(0.0, 0.0, 0.26), |m| m.taper(on(0.0, -0.2, 0.26), on(0.0, 0.78, 0.26), [r * 0.13, r * 0.06], [r * 0.05, r * 0.05], 0.0, "red_lacquer", W));
}

/// What does not belong to it.
fn left_there(m: &mut M, k: &Skin, on: bool) {
    // two glasses on the right leg: how hot it is, and how high it stands
    glass(m, [56.0, 118.0, -30.0], 5.4, NEEDLE[0]);
    glass(m, [58.0, 106.0, -30.0], 3.4, NEEDLE[1]);
    m.taper([58.0, 98.0, -26.0], [57.0, 124.0, -27.0], [5.0, 3.0], [4.0, 3.0], 0.0, k.joint, W);
    m.horn(&[[60.0, 102.0, -26.0], [66.0, 104.0, -24.0]], &[2.0], 6, k.joint, W);
    // the pan that the slag goes into
    m.lathe([-26.0, 0.0, -64.0], [0.0, 1.0, 0.0], &[[0.0, 1.0], [11.0, 1.4], [14.0, 8.0], [12.6, 8.0], [10.0, 3.0], [0.0, 2.6]], 10, "rust_heavy", W);
    for i in 0..5 {
        let (o, _) = outward(i as f32 * 72.0 + 20.0);
        m.taper([-26.0 + o.x * 5.0, 4.4, -64.0 + o.z * 5.0], [-26.0 + o.x * 2.0, 7.0 + 4.0 * m.s.h(300 + i), -64.0 + o.z * 3.0], [9.0, 8.0], [3.0, 4.0], i as f32 * 40.0, if on && i % 2 == 0 { "slag" } else { "clinker" }, W);
    }
    let j = [34.0, 150.0, 78.0];
    m.joint(DAMPER, j, |m| m.horn(&[[34.0, 150.0, 78.0], [44.0, 154.0, 78.0], [48.0, 153.0, 78.0]], &[1.6, 1.2, 2.0], 5, k.joint, W));
    // ---- on the shoulder of the hearth, where it is warm, a tray with six cups. Whoever rakes out the ash puts into it what does not melt, by colour
    let (x, y, z) = (30.0, 25.0, -24.0);
    m.b(x, y, z, 19.6, 1.0, 13.4, "steel_dark");
    for i in 0..6usize {
        let (cx, cz) = (x + (i as f32 % 3.0 - 1.0) * 6.2, z + (i / 3) as f32 * 6.2 - 3.1);
        m.lathe([cx, y + 1.0, cz], [0.0, 1.0, 0.0], &[[2.0, 0.0], [2.9, 1.7], [2.5, 1.7], [1.8, 0.4], [0.0, 0.4]], 7, "rust_plate", W);
        for n in 0..[3, 2, 3, 1, 0, 2][i] {
            // (they all look the same way: somebody has turned them)
            let a = n as f32 * 2.1 + i as f32 * 0.8;
            let o = Vec3::new(cx + a.cos() * 1.15, y + 2.4, cz + a.sin() * 1.15);
            let w = Vec3::new(-0.1, 0.8, -0.6).normalize();
            m.round((o - w * 1.0).into(), (o + w * 0.75).into(), 1.05, 0.95, 6, "wax", hx(0xE8E8E0));
            let (r, u) = (Vec3::X * 0.86, w.cross(Vec3::X) * 0.86);
            m.decal([(o + w * 0.82 + r - u).into(), (o + w * 0.82 + r + u).into(), (o + w * 0.82 - r + u).into(), (o + w * 0.82 - r - u).into()], "lens", [hx(0x90C0FF), hx(0xA0E0A0), hx(0xE0B080)][i % 3]);
        }
    }
    // an apron on a hook on the left leg, and a pair of tongs that somebody has put down on the hearth and forgotten: they are bent to a hand
    m.horn(&[[-64.0, 58.0, -1.0], [-59.0, 60.0, -11.0], [-59.0, 62.0, -12.0]], &[0.9, 0.7, 0.5], 5, "brushed", W);
    m.film([[-54.6, 60.0, -11.6], [-52.6, 33.0, -14.4], [-65.4, 31.0, -13.0], [-63.4, 60.0, -11.6]], "apron", W);
    m.film([[-57.0, 61.6, -11.4], [-56.0, 59.0, -11.7], [-62.0, 59.0, -11.7], [-61.0, 61.6, -11.4]], "leather", hx(0x9A8070));
    for q in LR {
        m.horn(&[[-22.0 + q * 2.2, 26.0, -8.0], [-26.0 + q * 0.4, 26.4, -19.0], [-29.0 - q * 1.6, 26.0, -26.0], [-31.0 - q * 0.4, 25.8, -31.0]], &[0.8, 1.0, 0.8, 0.5], 5, "blued", W);
    }
    // and how many there have been, in chalk, on the pier; it is full, and somebody has begun again beside it
    for (x, w) in [(-66.0, 13.0), (-78.0, 6.5)] {
        m.decal([[x - w * 0.5, 10.4, -21.3], [x - w * 0.5, 2.8, -21.3], [x + w * 0.5, 2.8, -21.3], [x + w * 0.5, 10.4, -21.3]].map(|p| [p[0], p[1], p[2]]), "tally", hx(0xB0A090));
    }
}

// ---------------------------------------------------------------------------------------- what it does

fn melt(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let who = matches!(l.sort, Sort::Body | Sort::Head);
    let sort = match l.sort { Sort::Body => 0, Sort::Head => HEAD, _ => THING };
    let mut v = vec![];
    if who && l.soul {
        let watched = l.awake;
        let sort = sort | LAID;
        v.push(Beat::new(HANG, r.range(1.4, 2.4)));
        v.push(Beat::of(OPEN, r.below(6) as u8, r.range(2.4, 3.2)));
        v.push(Beat::new(LOWER, r.range(2.6, 3.6)));
        if r.chance(if watched { 0.95 } else { 0.4 }) {
            v.push(Beat::of(LOOK, r.below(3) as u8, r.range(2.0, 4.0)));
        }
        if watched && r.chance(0.4) {
            // (up again a little way, as if it had thought better of it)
            v.push(Beat::of(AGAIN, r.below(2) as u8, r.range(2.4, 3.4)));
        }
        if watched && r.chance(0.65) {
            v.push(Beat::new(WAIT, r.range(1.2, 2.8)));
        }
        v.push(Beat::new(LAY, r.range(3.0, 4.0)));
        v.push(Beat::of(FLOAT, r.below(2) as u8 | sort, r.range(5.5, 8.0)));
        let mut held = 0;
        if watched && l.sort == Sort::Body && (l.has(Seat::ArmL) || l.has(Seat::ArmR)) && r.chance(0.6) {
            v.push(Beat::of(CLING, sort, r.range(2.4, 3.8)));
            held = 4;
        }
        let first = r.below(3) as u8;
        if r.chance(if watched { 0.6 } else { 0.25 }) {
            v.push(Beat::of(PUSH, first | held | sort, r.range(1.7, 2.4)));
            v.push(Beat::of(RISE, sort, r.range(1.2, 2.2)));
            held = 0;
        }
        v.push(Beat::of(PUSH, 8 | first | held | sort, r.range(2.4, 3.2)).does(Does::Melts).at(0.86));
        v.push(Beat::of(STIR, r.below(2) as u8 | sort, r.range(1.8, 2.8)));
        v.push(Beat::of(SHUT, sort, r.range(2.4, 3.2)));
    } else {
        // nobody is in there: it is not laid down, it is let go
        v.push(Beat::of(OPEN, r.below(6) as u8, r.range(1.5, 2.0)));
        v.push(Beat::of(DROP, r.below(3) as u8 | sort, r.range(1.5, 1.9)));
        v.push(Beat::of(FLOAT, r.below(2) as u8 | sort, r.range(2.4, 4.0)));
        if r.chance(0.35) {
            v.push(Beat::of(PUSH, r.below(3) as u8 | sort, r.range(0.9, 1.3)));
            v.push(Beat::of(RISE, sort, r.range(0.8, 1.2)));
        }
        v.push(Beat::of(PUSH, 8 | r.below(3) as u8 | sort, r.range(1.2, 1.7)).does(Does::Melts).at(0.86));
        if r.chance(0.5) {
            v.push(Beat::of(STIR, r.below(2) as u8 | sort, r.range(1.4, 2.0)));
        }
        v.push(Beat::of(SHUT, sort, r.range(2.3, 2.8)));
    }
    v
}
fn pour(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let mut v = vec![Beat::of(PART, r.below(2) as u8, r.range(2.0, 2.8))];
    for _ in 0..1 + r.below(3) {
        v.push(Beat::of(RAKE, r.below(2) as u8, r.range(2.7, 3.5)));
    }
    v.push(Beat::new(LEAN, r.range(3.0, 4.0)).does(Does::Copies(1)).at(0.80));
    if r.chance(0.45) {
        v.push(Beat::of(RUN, 0, r.range(2.0, 3.4)));
        v.push(Beat::of(CHOKE, r.below(2) as u8, r.range(2.6, 3.4)));
    }
    v.push(Beat::of(RUN, 1, r.range(4.0, 6.5)));
    v.push(Beat::new(LAST, r.range(1.8, 2.6)));
    if r.chance(0.7) {
        v.push(Beat::new(WIPE, r.range(2.8, 3.6)));
    }
    // (the ladle may have it when there is nothing over it any more that it could knock against)
    v.push(Beat::new(BACK, r.range(2.6, 3.4)).does(Does::Gives(1, 1)).at(0.92));
    v.push(Beat::of(SHUT, 1, r.range(2.0, 2.6)).does(Does::Gives(0, 2)).at(0.95));
    v
}
fn stoke(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    let mut v = vec![];
    let n = 4 + r.below(4);
    for i in 0..n {
        v.push(Beat::of(DRAW, i as u8, r.range(1.0, 1.7)));
        v.push(Beat::of(BLOW, i as u8, r.range(0.9, 1.4)));
        if i > 0 && r.chance(0.3) {
            v.push(Beat::of(PEEP, r.below(4) as u8, r.range(1.8, 2.8)));
        }
    }
    v.push(Beat::of(DRAW, 8, r.range(2.0, 2.6)));
    v.push(Beat::of(FLARE, r.below(4) as u8, r.range(2.0, 2.8)));
    v.push(Beat::of(SHUT, 1, r.range(1.8, 2.4)).does(Does::Gives(0, 2)).at(0.95));
    v
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        HANG => Touch::Taken,
        OPEN | PART => Touch::Pressed,
        LOWER | AGAIN => Touch::Carried,
        LOOK => Touch::Looked,
        WAIT => Touch::Waits,
        LAY | FLOAT | RISE | DROP => Touch::Burnt,
        CLING => Touch::Held,
        PUSH => Touch::Burnt,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// How hot it is: what it says it is, and what has been blown into it in the meantime.
fn hot(c: &Cue) -> f32 {
    let b = &c.beat;
    let blown = match b.what {
        DRAW => 0.06 * b.arg.min(8) as f32,
        BLOW => 0.06 * b.arg.min(8) as f32 + 0.22 * hump(c.k) + 0.06 * c.k,
        PEEP => 0.3,
        FLARE => 0.5 + 0.5 * hump(c.k.powf(0.6)),
        _ => 0.0,
    };
    (0.35 + 0.5 * c.heat + blown).min(1.25)
}
/// How much of what it is going to pour has run out of it.
fn poured(c: &Cue) -> f32 {
    let again = c.was.what == CHOKE;
    match c.beat.what {
        LEAN => 0.05 * c.from(c.beat.when, 1.0),
        RUN if c.beat.arg == 0 => 0.05 + 0.38 * c.k,
        CHOKE => 0.43 + 0.07 * c.k,
        RUN => { let a = if again { 0.50 } else { 0.05 }; a + (0.96 - a) * c.k }
        LAST => 0.96 + 0.04 * c.from(0.0, 0.6),
        WIPE | BACK => 1.0,
        _ => 0.0,
    }
}
/// How full it is. In the books whatever it pours is taken from it at one stroke, as soon as there is metal in its other hand; here it sinks for as long as
/// it runs.
fn fill(c: &Cue) -> f32 {
    let left = c.full.clamp(0.0, 1.0);
    if !c.has(1) {
        return left;
    }
    // (they take three quarters of what there is, and never more than so much: this is what there was)
    let was = if left < 0.4 / 3.0 { left * 4.0 } else { left + 0.4 };
    was + (left - was) * poured(c)
}
/// How high the metal stands in it when it is upright: there is always some left.
fn level(c: &Cue) -> f32 {
    80.0 + 30.0 * fill(c).min(1.0)
}
/// So many degrees it has to lean for what is in it to come to the lip.
fn enough(c: &Cue) -> f32 {
    ((LIP.y - level(c)) / -LIP.z).atan().to_degrees()
}
fn tilt(c: &Cue) -> f32 {
    let full = enough(c) + 4.0;
    let rest = 0.45 * c.sway(0.07, 0.0);
    match c.beat.what {
        // it leans back first, as anybody does who is to lift something
        LEAN => rest - 3.5 * c.over(0.0, 0.16, 0.18, 0.34) + (full - rest) * c.from(0.20, 1.0),
        RUN => full + 0.35 * c.sway(0.4, 0.0) + if c.beat.arg == 1 { 1.5 * c.k } else { 0.0 },
        CHOKE => full + 2.4 * c.over(0.1, 0.3, 0.7, 1.0) * (c.since() * 9.0).sin(),
        LAST => full + 1.5 - (9.0 + 1.5) * c.from(0.0, 0.4) + 3.0 * hump(c.from(0.5, 0.9)),
        WIPE => full - 9.0 + 0.4 * c.sway(0.3, 0.0),
        BACK => { let k = c.k; (full - 9.0) * (1.0 - c.from(0.0, 0.62)) - 3.0 * hump(((k - 0.6) / 0.22).clamp(0.0, 1.0)) + 1.6 * hump(((k - 0.8) / 0.2).clamp(0.0, 1.0)) + rest * c.from(0.6, 1.0) }
        _ => rest,
    }
}
/// How far each of the petals is open, 0..1.
fn open(c: &Cue, i: usize) -> f32 {
    let b = &c.beat;
    let front = i < 2;
    // (when there is nothing to do they stir a little, as things do that are asleep; and for whoever comes close the two in front part, and
    // the light falls on them)
    let near = c.eye.map_or(0.0, |e| ease((1.0 - (Vec3::new(e.x, 0.0, e.z).length() - 110.0) / 90.0).clamp(0.0, 1.0)));
    let asleep = 0.025 + 0.02 * c.sway(0.11, i as f32 * 0.17) + if front { 0.10 * near } else { 0.0 };
    let turn = |n: usize| ((i + 6 - n % 6) % 6) as f32;
    // one after another, from whichever is first; thrown open, and they swing
    let thrown = |a: f32, step: f32, long: f32, n: usize| thud(((c.k - a - step * turn(n)) / long).clamp(0.0, 1.0));
    let part = [0.86, 0.86, 0.42, 0.0, 0.0, 0.42][i];
    let wide = 1.0 + 0.012 * c.sway(0.5, i as f32 * 0.21);
    match b.what {
        // (the two in front do not swing so far beyond it: that is where the ladle goes by)
        OPEN => { let k = thrown(0.20, 0.055, 0.42, b.arg as usize); asleep.max(if front { k - 0.5 * (k - 1.0).max(0.0) } else { k }) }
        LOWER | LOOK | WAIT | AGAIN | LAY | DROP | FLOAT | CLING | PUSH | RISE | STIR => wide,
        SHUT if !upper(c) => { let k = c.from(0.16 + 0.05 * i as f32, 0.70 + 0.05 * i as f32); 1.0 + (asleep - 1.0) * k }
        SHUT => { let was = if c.was.what == FLARE { 0.16 } else { part }; was + (asleep - was) * c.from(0.1, 0.8) }
        PART => asleep + (part - asleep) * thrown(0.12, 0.05, 0.5, 0).clamp(0.0, 1.2),
        RAKE | LEAN | RUN | CHOKE | LAST | WIPE | BACK => part * wide,
        DRAW => asleep * 0.4,
        BLOW => asleep * 0.4 + 0.10 * hump(c.k) * (0.6 + 0.4 * (c.t * 23.0 + i as f32).sin()),
        PEEP => if i == b.arg as usize % 4 { 0.5 * c.over(0.1, 0.35, 0.75, 0.95) } else { asleep * 0.4 },
        FLARE => 0.16 * c.from(0.05, 0.2) + 0.10 * hump(c.k) * (c.t * 27.0 + i as f32 * 1.7).sin(),
        _ => asleep,
    }
}

/// What sort of thing it is, or was.
fn sort(c: &Cue, l: &Cargo) -> Sort {
    let a = c.beat.arg;
    match c.beat.what {
        PUSH | STIR | SHUT if l.sort == Sort::Metal && !upper(c) => if a & THING != 0 { Sort::Metal } else if a & HEAD != 0 { Sort::Head } else { Sort::Body },
        _ => l.sort,
    }
}
/// Is it about something that has nothing to do with whoever hangs there?
fn upper(c: &Cue) -> bool {
    matches!(c.beat.what, PART | RAKE | LEAN | RUN | CHOKE | LAST | WIPE | BACK | DRAW | BLOW | PEEP | FLARE) || c.is(SHUT) && c.beat.arg == 1
}
/// How far below where it is held the lowest of it is.
fn deep(c: &Cue, l: &Cargo) -> f32 {
    match sort(c, l) { Sort::Body => l.drop(), Sort::Head => 0.0, _ => l.half.y.min(14.0) }
}
/// How far somebody has drawn up their knees: whoever is long, because there is no room, and whoever is on, because it is hot.
fn folded(c: &Cue, l: &Cargo) -> f32 {
    if sort(c, l) != Sort::Body {
        return 0.0;
    }
    let tall = ((l.drop() - 60.0) / 26.0).clamp(0.0, 0.75);
    let from = match c.beat.what { HANG => c.from(0.0, 0.3), OPEN if !l.soul => c.from(0.0, 0.3), IDLE => 0.0, _ => 1.0 };
    let shy = if l.awake { 0.30 + 0.16 * c.sway(0.31, 0.2) } else { 0.0 } * l.fear;
    let up = match c.beat.what { LOWER => c.from(0.4, 1.0), LOOK | AGAIN | WAIT => 1.0, LAY => 1.0 - c.from(0.1, 0.5), _ => 0.0 };
    tall * from + shy * up * (1.0 - tall)
}
/// Whoever is in it: where the end of their neck is (or the middle of whatever it is), and how they are turned. Nobody softens this from one beat to
/// the next, so each of them has to end where the next begins.
#[derive(Clone, Copy)]
struct Whom {
    at: Vec3,
    turn: Quat,
}
impl Whom {
    fn to(self, o: Whom, k: f32) -> Whom {
        Whom { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k) }
    }
}
/// How fast a thing falls, texels and seconds.
const FALLS: f32 = 313.0;
fn whom(c: &Cue, l: &Cargo) -> Whom {
    let s = level(c);
    let b = &c.beat;
    let (body, head) = (sort(c, l) == Sort::Body, sort(c, l) == Sort::Head);
    let d = deep(c, l);
    let still = |at: Vec3| Whom { at, turn: Quat::IDENTITY };
    // the face before the lens, or the soles a hand's breadth over the metal, whichever is higher
    let face = (s + d + 4.0).clamp(142.0, PORT.y);
    // (and so long as they are folded up they are that much shorter)
    let brink = s + d * (1.0 - 0.42 * folded(c, l)) + 2.4;
    // lying: the middle of them in the middle of the pot
    let back = if body { (d * (1.0 - 0.45 * ((d - 60.0) / 26.0).clamp(0.0, 0.75)) - l.head[0]) * 0.5 } else { 3.0 };
    let lain = if body { 90.0 } else if head { 58.0 } else { 12.0f32 };
    let float = if body { 2.4 } else if head { 1.0 } else { d * 0.35 };
    let bob = 0.5 * c.sway(0.45, 0.0) + 0.3 * c.sway(0.31, 0.3);
    let lies = |round: f32, low: f32| {
        let q = Quat::from_rotation_y(round) * Quat::from_rotation_x((lain + 2.0 * c.sway(0.27, 0.1)).to_radians()) * Quat::from_rotation_z((3.0 * c.sway(0.19, 0.6)).to_radians());
        let m = Quat::from_rotation_y(round) * Vec3::Z * back;
        Whom { at: Vec3::new(m.x, s + float + bob - low, m.z), turn: q }
    };
    // so far under they are when nobody sees them any more; and so far when it has only tried
    let sunk = if body { 18.0 } else if head { 19.0 } else { d * 1.6 + 6.0 };
    let tried = sunk - 8.0;
    let hangs = PORT + Vec3::Y * 0.4 * c.sway(0.4, 0.0);
    match b.what {
        IDLE => still(PORT),
        HANG => still(PORT.lerp(hangs, c.from(0.0, 0.3))),
        OPEN => still(if l.soul { hangs } else { PORT.lerp(hangs, c.from(0.0, 0.3)) }),
        LOWER => still(hangs.lerp(Vec3::Y * face, c.from(0.0, 1.0))),
        LOOK => still(Vec3::Y * (face + 0.7 * c.sway(0.5, 0.0) * hump(c.k))),
        AGAIN => still(Vec3::Y * (face + (PORT.y - face).min(15.0) * hump(c.k))),
        WAIT => still(Vec3::Y * (face + (brink - face) * c.from(0.0, 0.5) + 0.8 * c.sway(0.8, 0.0) * hump(c.k))),
        LAY => {
            // the soles first, and they go out along it; and the head is put down last
            let from = if c.was.what == WAIT { brink } else { face };
            let k = c.from(0.06, 0.92);
            let a = k * lain.to_radians();
            let high = if body { (from - s) * (1.0 - c.from(0.0, 0.4)) + (d * a.cos() + float) * c.from(0.0, 0.4) } else { from - s + (float - from + s) * k };
            Whom { at: Vec3::new(0.0, s + high, back * if body { a.sin() } else { k }), turn: Quat::from_rotation_x(a) }.to(lies(0.0, 0.0), c.from(0.6, 1.0))
        }
        DROP => {
            // it is let go, and it falls, and stands on it for a moment; it is as if it had been dropped on a floor. Then it goes over backwards
            let t = (c.since() - 0.26).max(0.0);
            let stands = s + d + 1.0;
            let hit = (2.0 * (PORT.y - stands).max(1.0) / FALLS).sqrt();
            let k = ((t - hit) / (b.secs - 0.26 - hit).max(0.2)).clamp(0.0, 1.0);
            if t < hit {
                return Whom { at: hangs.lerp(PORT, c.from(0.0, 0.1)) - Vec3::Y * 0.5 * FALLS * t * t, turn: Quat::from_rotation_x((8.0 * t / hit).to_radians()) };
            }
            let a = (8.0 + (lain - 8.0) * ease(k.powf(1.3))).to_radians();
            let high = if body { d * a.cos() / 8.0f32.to_radians().cos() + 1.0 - 9.0 * hump((k * 1.6).min(1.0)) } else { d + 1.0 - 6.0 * hump((k * 2.2).min(1.0)) };
            Whom { at: Vec3::new(0.0, s + high, back * a.sin()), turn: Quat::from_rotation_x(a) }.to(lies(0.0, 0.0), ease(((k - 0.5) * 2.0).max(0.0)))
        }
        // round once. It is slow to begin, and slow to leave off
        FLOAT => lies(if b.arg & 1 == 0 { 1.0 } else { -1.0 } * TAU * ease(c.k), 1.6 * c.k),
        CLING => lies(0.14 * c.sway(0.2, 0.0) * hump(c.k), 1.6 + 1.0 * c.sway(0.33, 0.0) * hump(c.k)),
        PUSH if b.arg & 8 == 0 => lies(0.0, 1.6 + (tried - 1.6) * c.from(0.30, 0.95)),
        PUSH => lies(0.0, 1.6 + (sunk - 1.6) * c.from(0.26, 0.92)),
        RISE => lies(0.0, tried - (tried - 1.6) * thud(c.from(0.1, 1.0))),
        STIR | SHUT if !upper(c) => lies(0.0, sunk),
        // and as long as it is about something else they are kept up there, out of the way of the lid
        _ => still(PORT + Vec3::Y * aside(c)),
    }
}
/// How much higher they are held while the pot goes over under their feet.
fn aside(c: &Cue) -> f32 {
    match c.beat.what { PART => 10.0 * c.from(0.2, 0.9), RAKE | LEAN | RUN | CHOKE | LAST | WIPE | BACK => 10.0, SHUT if c.was.what != FLARE => 10.0 * (1.0 - c.from(0.0, 0.7)), _ => 0.0 }
}

fn pose(c: &Cue, j: &mut Joints) {
    let b = c.beat;
    let busy = !c.is(IDLE);
    let hot = hot(c);
    // (and when something in it is stuck it shudders, all of it)
    let a = tilt(c) + 0.5 * c.jam * (c.now * 23.0).sin();
    // ---- the pot, and what is in it, which stays level whatever the pot does
    j.turn(POT, Vec3::X, -a);
    let tan = a.to_radians().tan();
    let high = level(c).min(LIP.y + LIP.z * tan + 1.6);
    let (rear, front) = lies(high, tan);
    let (mid, half) = ((front + rear) * 0.5, (front - rear) * 0.5 + 1.4);
    let y = (high + mid * tan).clamp(50.0, 117.0);
    let side = ((at_height(&HOLLOW, y) + 1.4).powi(2) - mid * mid).max(60.0).sqrt();
    j.slide(MELT, Vec3::new(0.0, high + mid * tan - 91.0 + 0.4 * c.sway(0.3, 0.0), -mid)).turn(MELT, Vec3::X, a);
    j.size(MELT, Vec3::new(side / 40.0, 1.0, half / a.to_radians().cos() / 40.0));
    j.turn(SKIN, Vec3::Y, c.t * if busy { 5.0 } else { 2.0 });
    let runs = match b.what { LEAN => c.from(0.68, 0.84), RUN => 1.0, CHOKE => 1.0 - 0.75 * c.over(0.0, 0.15, 0.7, 0.9), LAST => 1.0 - 0.9 * c.from(0.1, 0.7), _ => 0.0 };
    j.size(RILL, if runs < 0.02 { Vec3::splat(0.01) } else { Vec3::new(0.3 + 0.7 * runs, 1.0, (runs * 1.4).min(1.0)) });
    // the crust on its lip: pulled off, and there is another by and by
    let raked = match b.what { LEAN | RUN | CHOKE | LAST | WIPE => 1.0, BACK => 1.0 - c.from(0.6, 1.0), _ => 0.0 };
    let gone = c.is(RAKE);
    j.size(CRUST, Vec3::splat(if gone { 1.0 } else { (1.0 - raked).max(0.02) }));
    if gone {
        // (it hangs over the edge, and goes, and is a while in the air. What lies in the pan then is not this any more)
        let now = c.since();
        let k = ease(((now - 0.75) / 0.5).clamp(0.0, 1.0));
        let t = (now - 1.25).max(0.0);
        let fall = (0.5 * FALLS * t * t).min(110.0);
        let home = ease(((now - 2.1) / (b.secs - 2.1)).clamp(0.0, 1.0));
        j.slide(CRUST, Vec3::new(-9.0 * k - 18.0 * t.min(0.84), 2.0 * hump(k) - fall, -9.0 * k + 7.0 * t.min(0.84)) * (1.0 - home)).turn(CRUST, Vec3::X, 70.0 * k + 150.0 * t.min(0.84));
        if fall > 96.0 { j.size(CRUST, Vec3::splat((1.0 - (fall - 96.0) / 13.0).max(0.02))); }
    }

    // what has run out of it already: a spot on the crust in there, and then a pond, and that rises
    let ran = poured(c);
    let there = match b.what { LEAN => c.from(b.when + 0.04, 1.0), RUN | CHOKE | LAST | WIPE | BACK => 1.0, _ => 0.0 };
    let wide = (ran * 2.2).min(1.0).sqrt() * there;
    j.slide(POOL, Vec3::new(BUCKET.x, BUCKET.y + (FILLED - BUCKET.y) * ran, BUCKET.z) - HID).turn(POOL, Vec3::Y, c.t * 6.0);
    j.size(POOL, if wide < 0.02 { Vec3::splat(0.01) } else { Vec3::new(wide, 1.0, wide) });

    // ---- the lid
    for (i, deg) in WAYS.into_iter().enumerate() {
        let (o, t) = outward(deg);
        let id = i as u8;
        j.turn(PETAL + id, -t, WIDE[i] * open(c, i));
        // what draws it over: from the girdle to the back of its hinge
        let (p, q) = (o * 51.4 + Vec3::Y * 95.0, o * 52.2 + Vec3::Y * 124.0);
        let (from, to) = (j.point(POT, p.into()), j.point(PETAL + id, q.into()));
        j.ram(PULL + id * 2, PULL + 1 + id * 2, q - p, from, to);
    }
    // ---- what shines through it
    for (i, (y0, y1)) in COURSE.into_iter().enumerate() {
        let y = (y0 + y1) * 0.5;
        let there = ease(((level(c) + 7.0 - y) / 9.0).clamp(0.0, 1.0));
        let flick = 0.0012 * (c.now * 7.0 + i as f32 * 2.0).sin();
        let s = 0.965 + 0.035 * there + flick * there;
        j.size(CRACK + i as u8, Vec3::new(s, 1.0, s));
        // (the fire is under it, and so it gets white from below)
        let white = there * ease(((hot - 0.22 - 0.12 * i as f32) / 0.22).clamp(0.0, 1.0));
        let s = 0.965 + 0.035 * white + flick * white;
        j.size(BRIGHT + i as u8, Vec3::new(s, 1.0, s));
    }
    // ---- what turns it
    for (i, q) in LR.into_iter().enumerate() {
        let to = j.point(POT, [q * 23.0, 84.0, 47.0]);
        j.ram(RAMS + i as u8 * 2, RAMS + 1 + i as u8 * 2, Vec3::new(q * -2.0, 76.0, -17.0), Vec3::new(q * 25.0, 8.0, 64.0), to);
    }
    j.turn(PINION, Vec3::X, a * 4.3);
    j.turn(NEEDLE[0], SEEN, -120.0 + 220.0 * (hot / 1.25) + 2.0 * (c.now * 9.0).sin() * hot);
    j.turn(NEEDLE[1], SEEN, -120.0 + 240.0 * fill(c));
    j.turn(DAMPER, Vec3::X, 50.0 * (hot - 0.5) + 4.0 * c.sway(0.2, 0.0));

    // ---- the lungs
    for (i, q) in LR.into_iter().enumerate() {
        let late = i as f32 * 0.5;
        // how much there is in them, 0..1; and one of them is always a little behind the other
        let air = match b.what {
            DRAW => 0.1 + 0.9 * c.from(0.06 * i as f32, 0.90),
            BLOW => 1.0 - 0.9 * c.from(0.04 * i as f32, 0.60),
            FLARE => 1.1 - 1.0 * c.from(0.0, 0.5) + 0.06 * (c.t * 31.0).sin() * hump(c.k),
            _ => 0.55 + 0.22 * c.sway(if busy { 0.26 } else { 0.12 }, late),
        };
        let long = 0.66 + 0.42 * air;
        j.size(LUNG + i as u8, Vec3::new(0.82 + 0.28 * air, long, 0.82 + 0.28 * air));
        let low = 91.0 - 52.0 * long;
        j.slide(PLATE + i as u8, Vec3::Y * (low - 39.0));
        let x = q * 67.0;
        j.ram(PUMP + i as u8 * 2, PUMP + 1 + i as u8 * 2, Vec3::Y, Vec3::new(x, 6.0, -43.0), Vec3::new(x, low - 2.0, -43.0));
    }

    // ---- the chain, and the hand on it
    // (when it has been run together with the rest there may be nobody left to ask, and the beat still knows what it was)
    let l = c.load.or_else(|| (matches!(b.what, PUSH | STIR | SHUT) && !upper(c)).then(|| Cargo { sort: Sort::Metal, soul: false, awake: false, ..Cargo::somebody() }));
    let w = l.map(|l| whom(c, &l));
    // how high over what it holds the hand has to be, and how far its fingers go round that
    let (over, round) = l.map_or((15.0, 4.0), |l| match sort(c, &l) { Sort::Body | Sort::Head => (l.head[0] + 2.4, l.head[1] * 0.5), Sort::Limb => (l.half.y + 1.0, 3.0), _ => (l.half.y + 4.0, l.half.x.max(l.half.z)) });
    let hub_of = |w: &Whom| w.at + w.turn * Vec3::Y * over;
    let up = Vec3::new(0.0, 196.0, 0.0);
    // (and as long as it has nothing to hold it is shut)
    let away = (up + Vec3::Y * 1.2 * c.sway(0.1, 0.0), Quat::IDENTITY, 1.0);
    let (hub, tip, grip) = match (&w, b.what) {
        (None, _) | (_, STIR | CLING | PUSH | RISE) => away,
        // it has nothing to do with what is only poured
        _ if upper(c) && l.is_some_and(|l| l.sort == Sort::Metal) => away,
        // and whoever has been kept up there is let go before they are fetched
        (Some(w), SHUT) if upper(c) => { let k = c.from(0.74, 0.94); (hub_of(w).lerp(away.0, k), Quat::IDENTITY, 1.0 - 0.8 * k) }
        (_, SHUT) if !upper(c) => away,
        (Some(w), LAY) => (hub_of(w), w.turn, 1.0 - c.from(0.90, 0.98)),
        (_, FLOAT) if b.arg & LAID != 0 => {
            // (it lets them go, and stays a moment, and goes up)
            let was = whom(&Cue { beat: Beat { what: LAY, ..b }, was: b, k: 1.0, ..*c }, &l.unwrap_or(Cargo::somebody()));
            let k = c.from(0.06, 0.40);
            ((was.at + was.turn * Vec3::Y * (over + 5.0 * c.from(0.0, 0.1))).lerp(away.0, k), was.turn.slerp(Quat::IDENTITY, c.from(0.05, 0.3)), c.from(0.3, 0.7))
        }
        (_, FLOAT) => away,
        (Some(_), DROP) => (PORT + Vec3::Y * (over + (up.y - PORT.y - over) * c.from(0.12, 0.6)), Quat::IDENTITY, 1.0 - 0.8 * c.from(0.0, 0.16)),
        (Some(w), _) => (hub_of(w), Quat::IDENTITY, 1.0),
    };
    let far = (TOP - hub).length();
    j.aim(HOIST, Vec3::NEG_Y, hub, 1.0);
    let long = LINKS as f32 * PITCH;
    for n in 0..LINKS {
        // what has gone over the wheel is not to be seen any more
        let d = far - (n as f32 + 0.5) * PITCH;
        j.slide(LINK + n, Vec3::NEG_Y * (d.max(0.0) - (long - (n as f32 + 0.5) * PITCH)));
        j.size(LINK + n, Vec3::splat((d / 4.0 + 0.5).clamp(0.01, 1.0)));
    }
    j.slide(CLAW, Vec3::NEG_Y * (far - long));
    j.turn(REEL, Vec3::Z, far * 13.0);
    j.face(CLAW, tip, 1.0);
    for i in 0..6 {
        let (_, t) = outward(i as f32 * 60.0);
        // (as they are drawn they are eight out, and shut to three)
        let want = (round + 1.0).min(14.0);
        let shut = -((want - 8.4) / 9.0).clamp(-0.75, 0.9).asin().to_degrees();
        j.turn(TINE + i as u8, t, shut * grip - 34.0 * (1.0 - grip) + 1.4 * c.sway(0.6, i as f32 * 0.37));
    }

    // ---- the lens: round on its ring to whoever there is to look at, and down to them
    let deg = |v: Vec3| v.x.atan2(-v.z).to_degrees();
    let laid = b.arg & LAID != 0;
    let metal = Vec3::Y * level(c);
    let (round, drop, onto) = match (&w, b.what) {
        (Some(w), HANG | OPEN) => (8.0 * c.sway(0.2, 0.0), 0.0, w.at + Vec3::Y * 4.0),
        (Some(w), LOWER) => (8.0 * c.sway(0.2, 0.0), 0.0, w.at + Vec3::Y * 5.0),
        (Some(w), LOOK | WAIT | AGAIN) => {
            // before the face; and a little to this side of it, and to that
            let k = (c.k * TAU * (0.5 + 0.5 * b.arg.min(2) as f32)).sin() * hump(c.k).min(0.5) * 2.0;
            (if b.what == LOOK { 34.0 * k } else { 8.0 * c.sway(0.2, 0.0) }, -2.0 - 4.0 * hump(c.k), w.at + Vec3::Y * 6.0 + Vec3::NEG_Z * 4.0)
        }
        // round behind them while they are laid down, and there it is when their head is
        (Some(w), LAY) => (180.0 * c.from(0.15, 0.95), 14.0 * c.from(0.4, 1.0), w.at + w.turn * Vec3::Y * 6.0),
        (Some(w), FLOAT) if laid => (180.0 - if b.arg & 1 == 0 { 360.0 } else { -360.0 } * ease(c.k), 14.0 + 5.0 * hump(c.k), w.at + w.turn * Vec3::Y * 6.0),
        (Some(w), CLING | PUSH | RISE) if laid => (180.0 + 5.0 * c.sway(0.15, 0.0) * hump(c.k), 14.0 + 3.0 * hump(c.k), w.at + w.turn * Vec3::Y * 6.0),
        (_, STIR) if laid => (180.0 * (1.0 - c.from(0.1, 1.0)), 14.0 * (1.0 - c.from(0.0, 0.8)), metal),
        (_, STIR | DROP | FLOAT | PUSH | RISE) => (24.0 * c.sway(0.12, 0.0), 0.0, metal),
        (_, RAKE | LEAN | RUN | CHOKE | LAST | WIPE | BACK | PART) => (20.0 * c.sway(0.09, 0.1), 0.0, j.point(POT, LIP.to_array())),
        (_, DRAW | BLOW | FLARE) => (16.0 * c.sway(0.07, 0.3), 2.0, metal),
        // (and then it has time again, and goes round to whoever there is)
        (_, SHUT) => c.eye.map_or((0.0, 0.0, metal), |e| { let k = c.from(0.2, 1.0); let a = deg(e); (a * k * (1.0 - ease(((a.abs() - 110.0) / 65.0).clamp(0.0, 1.0))), 0.0, metal.lerp(e, k)) }),
        (_, PEEP) => (WAYS[b.arg as usize % 4], 8.0 * c.over(0.2, 0.4, 0.7, 0.9), metal),
        _ => match c.eye {
            Some(e) => (deg(e), 1.5 * c.sway(0.1, 0.0), e),
            None => { let a = 70.0 * c.sway(0.021, 0.0) + 30.0 * c.sway(0.057, 0.4); (a, 1.5 * c.sway(0.1, 0.0), outward(a).0 * 200.0 + Vec3::Y * 60.0) }
        },
    };
    j.turn(RING, Vec3::Y, -round);
    j.slide(ROD, Vec3::NEG_Y * drop);
    // (it only nods: the ring sees to it that whatever it looks at is before it, or right behind)
    let d = Quat::from_rotation_y(round.to_radians()) * (onto - j.pivot(LENS));
    j.turn(LENS, Vec3::X, d.y.atan2(-d.z).to_degrees());
    // (when they say something it puts its head on one side)
    j.turn(LENS, Vec3::Z, 16.0 * c.voice + 5.0 * c.sway(0.09, 0.2));
    let blink = (c.now * 0.27 + c.die(3)).fract();
    let lid = if blink > 0.96 { 1.0 } else if matches!(b.what, LOOK | WAIT | CLING) { 0.0 } else { 0.45 + 0.1 * hot };
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(SHADE[i], Vec3::X, q * (38.0 * (1.0 - lid) - 8.0 * lid));
    }

    // ---- the two that push
    for (i, q) in LR.into_iter().enumerate() {
        let (tip, from) = stick(c, i, w.as_ref(), l.as_ref(), j);
        let d = (tip - from).normalize_or(Vec3::NEG_Y);
        j.reach(ARM[i], tip - d * STICK, Vec3::new(q * 0.2, 1.0, 0.1));
        // (the prongs lie along the rim, and the blade of the rake across the way it is drawn)
        j.face(ARM[i][2], both(Vec3::NEG_Y, Vec3::X, d, if i == 0 { Vec3::X } else { Vec3::new(1.0, 0.0, 0.2) }), 1.0);
        let [p, r] = bent(q);
        let (from, to) = (j.point(ARM[i][0], p.into()), j.point(ARM[i][1], r.into()));
        j.ram(BEND[i][0], BEND[i][1], r - p, from, to);
    }
}
/// Where the end of one of the rods is, and from about where it comes.
fn stick(c: &Cue, i: usize, w: Option<&Whom>, l: Option<&Cargo>, j: &Joints) -> (Vec3, Vec3) {
    let q = LR[i];
    let b = &c.beat;
    // folded, with the ends of the rods on the rim before it, as somebody waits who has their hands on a table; and one of them taps
    let tap = 2.4 * ((c.t * 0.9 + i as f32 * 0.5).fract() * 9.0).min(1.0).mul_add(-PI, PI).sin().max(0.0) * ((c.t * 0.13 + i as f32 * 0.5).sin() > 0.55) as i32 as f32;
    let rest = (Vec3::new(q * 25.0, 124.0 + tap, -36.0), Vec3::new(q * 44.0, 152.0, 4.0));
    // up, out of the way of the lid
    let away = (Vec3::new(q * (64.0 + 2.0 * c.sway(0.13, i as f32 * 0.4)), 194.0 + 3.0 * c.sway(0.1, i as f32 * 0.3), -44.0), Vec3::new(q * 53.0, 152.0, 2.0));
    let mix = |a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k));
    // over the edge, between two petals, and down
    let over = |t: Vec3| (t, t + Vec3::new(q * 28.0, 40.0, 17.0));
    let s = level(c);
    let hover = |t: Vec3| over(t + Vec3::Y * (12.0 + 2.0 * c.sway(0.4, i as f32 * 0.5)));
    // the breast, and the knees; of a head, the brow
    let on_it = |w: &Whom| {
        let l = l.copied().unwrap_or(Cargo::somebody());
        match sort(c, &l) {
            Sort::Body => w.at + w.turn * Vec3::new(q * 2.0, if i == 0 { -8.0 } else { -l.hip[1] - 6.0 }, -5.0),
            Sort::Head => w.at + w.turn * Vec3::new(q * 1.6, l.head[0] * if i == 0 { 0.72 } else { 0.4 }, -l.head[1] * 0.5),
            _ => w.at + Vec3::new(q * 3.0, deep(c, &l) * 0.9, 0.0),
        }
    };
    match (b.what, w) {
        (OPEN | PART, _) => mix(rest, away, c.from(0.0, 0.24)),
        (HANG, _) => mix(rest, (rest.0 + Vec3::Y * 4.0, rest.1), hump(c.k)),
        (LOWER | LOOK | WAIT | AGAIN | LAY | DROP, _) => away,
        (FLOAT, Some(_)) => mix(away, hover(Vec3::new(q * 8.0, s + 14.0, 6.0)), c.from(0.34 + 0.10 * i as f32, 0.94)),
        (CLING, Some(w)) => {
            // the fork is laid on their breast, quite lightly; and they take hold of it
            let near = hover(Vec3::new(q * 8.0, s + 14.0, 6.0));
            if i == 0 { mix(near, over(on_it(w) + Vec3::Y * (1.0 + 1.2 * c.sway(0.33, 0.0))), c.from(0.05, 0.3)) } else { near }
        }
        (PUSH, Some(w)) => {
            let first = b.arg & 3;
            let mine = first == 2 || first as usize == i;
            let from = if b.arg & 4 != 0 && i == 0 { over(on_it(w) + Vec3::Y) } else { hover(Vec3::new(q * 8.0, s + 14.0, 6.0)) };
            let late = if mine { 0.0 } else { 0.22 };
            mix(from, over(on_it(w) + Vec3::Y * 0.4), c.from(0.04 + late, 0.26 + late))
        }
        (RISE, Some(w)) => mix(over(on_it(w)), hover(Vec3::new(q * 8.0, s + 14.0, 6.0)), c.from(0.0, 0.5)),
        (STIR, _) => {
            let a = c.t * 2.6 * if b.arg & 1 == 0 { 1.0 } else { -1.0 } + i as f32 * PI;
            let k = c.over(0.0, 0.2, 0.75, 1.0);
            let t = Vec3::new(a.cos() * 13.0, s - 5.0, a.sin() * 13.0);
            mix(hover(Vec3::new(q * 10.0, s + 14.0, 6.0)), (t, t + Vec3::new(q * 24.0, 42.0, 15.0)), k)
        }
        (SHUT, _) if !upper(c) => if c.k < 0.6 { mix(hover(Vec3::new(q * 10.0, s + 14.0, 6.0)), away, c.from(0.0, 0.42)) } else { mix(away, rest, c.from(0.74, 1.0)) },
        (SHUT, _) => if c.was.what == FLARE { rest } else { mix(away, rest, c.from(0.7, 1.0)) },
        (RAKE, _) if i == 1 => {
            // onto the lip with it, and drawn over the edge; a little shake, and back
            let lip = |z: f32, up: f32| j.point(POT, [-2.0, 122.0 + up, z]);
            let come = ease((c.since() / 0.7).min(1.0));
            let pull = ease(((c.since() - 0.75) / 0.5).clamp(0.0, 1.0));
            let t = lip(-50.0 - 27.0 * pull, 5.0 * (1.0 - come) - 1.0 * pull) + Vec3::X * -9.0 * pull;
            let on = (t, t + Vec3::new(26.0, 14.0, 40.0));
            let k = come * (1.0 - ease(((c.since() - 1.5) / (b.secs - 1.6)).clamp(0.0, 1.0)));
            mix(away, on, k)
        }
        (CHOKE, _) if i == b.arg as usize % 2 => {
            let t = j.point(POT, [q * 1.0, 121.0, -64.0]) + Vec3::new(0.0, 1.4 * (c.since() * 11.0).sin(), 3.0 * (c.since() * 7.0).sin());
            mix(away, (t, t + Vec3::new(q * 24.0, 25.0, 40.0)), c.over(0.0, 0.32, 0.68, 1.0))
        }
        (WIPE, _) if i == 1 => {
            // along the lip, from one side to the other and back again, as one wipes a mouth
            let t = j.point(POT, [5.0 * (c.from(0.28, 0.74) * TAU).cos(), 121.6, -72.0]);
            mix(away, (t, t + Vec3::new(24.0, 25.0, 40.0)), c.over(0.0, 0.3, 0.7, 1.0))
        }
        (RAKE | LEAN | RUN | CHOKE | LAST | WIPE | BACK, _) => away,
        _ => rest,
    }
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    match hand {
        0 => {
            let w = whom(c, &l);
            let mut h = Held::hung();
            h.curl = folded(c, &l);
            h.laid = match c.beat.what { LAY => c.from(0.2, 0.9), DROP => c.from(0.5, 1.0), FLOAT | CLING | PUSH | RISE => 1.0, _ => 0.0 };
            if h.laid > 0.5 && l.drop() > 60.0 {
                h.curl = h.curl.max(0.7 * h.laid);
            }
            h.shake = match c.beat.what { LAY => 0.8 * c.over(0.1, 0.3, 0.8, 1.0), FLOAT => 0.35 * (1.0 - c.k), CLING => 0.25, PUSH => 0.5 * (1.0 - c.k), _ => 0.0 };
            h.slack = match c.beat.what { FLOAT => 0.6 * c.k, CLING => 0.2, PUSH if c.beat.arg & 4 == 0 => 0.7 + 0.3 * c.k, PUSH => 0.4 + 0.6 * c.from(0.6, 1.0), RISE => 0.9, _ => 0.0 };
            // they have hold of the fork, and keep hold of it
            let has = match c.beat.what { CLING => c.k > 0.34, PUSH => c.beat.arg & 4 != 0 && c.k < 0.8, _ => false };
            if has && l.sort == Sort::Body {
                let back = place(w.at, w.turn).inverse();
                let (a, b) = (j.pivot(ARM[0][2]), j.at(ARM[0][2]).transform_point3(Vec3::new(-JOINTS[2][0], JOINTS[2][1] - STICK, JOINTS[2][2])));
                let on = |d: f32| b + (a - b).normalize_or(Vec3::Y) * d;
                for (i, d) in [(0usize, 7.0), (1, 10.5)] {
                    if l.has(Seat::LIMBS[i]) {
                        h.at[i] = Some(back.transform_point3(on(d)));
                    }
                }
            }
            if l.sort == Sort::Metal {
                // it is in there with the rest; and what is only to be poured is not here at all
                h.size = Vec3::splat(if upper(c) || c.is(PUSH) && c.done() || matches!(c.beat.what, STIR | SHUT) { 0.03 } else { 0.6 });
            }
            Some(Grip { at: place(w.at, w.turn), held: h })
        }
        1 => {
            let k = match c.beat.what { LEAN if c.done() => ((c.k - c.beat.when) * c.beat.secs / 0.45).clamp(0.0, 1.0), RUN | CHOKE | LAST | WIPE | BACK => 1.0, _ => return None };
            let lip = j.point(POT, LIP.to_array());
            Some(Grip { held: Held { size: Vec3::splat(0.25), ..Held::hung() }, ..Grip::new(place(stream(lip, LAND, k), Quat::IDENTITY)) })
        }
        _ => None,
    }
}
/// Where the metal is that has gone so far from the lip to where it lands: forward as fast as it came, and down faster and faster.
fn stream(lip: Vec3, to: Vec3, k: f32) -> Vec3 {
    Vec3::new(lip.x + (to.x - lip.x) * k, lip.y + (to.y - lip.y) * k * k, lip.z + (to.z - lip.z) * k)
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let hot = hot(c);
    let b = &c.beat;
    let s = level(c);
    let flick = 0.88 + 0.08 * (c.now * 13.0).sin() + 0.04 * (c.now * 31.0).sin();
    let lid = (0..6).map(|i| open(c, i)).sum::<f32>() / 6.0;
    // ---- the fire under it
    out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 16.0, -46.0), way: Vec3::X * (90.0 + 60.0 * hot), much: (0.55 + 0.6 * hot) * flick, hue: 0xFF7A28 });
    out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 30.0, 4.0), way: Vec3::X * 110.0, much: (0.4 + 0.5 * hot) * flick, hue: 0xFF6A20 });
    for i in 0..8 {
        let (o, _) = outward(i as f32 * 45.0 + 22.5);
        out.push(Fx { what: Stuff::Flame, at: Vec3::new(o.x * 16.5, 33.0, 2.0 + o.z * 16.5), way: Vec3::new(o.x * 9.0, 7.0 + 9.0 * hot, o.z * 9.0), much: 0.16 + 0.34 * hot, hue: if hot > 0.95 { 0xB8D0FF } else { 0xFF9A3C } });
    }
    // (and out between the two petals in front, when they part a little for somebody, and it falls on them, and is warm)
    let parted = open(c, 0).min(0.2) * 5.0;
    if c.is(IDLE) && parted > 0.3 {
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 130.0, -62.0), way: Vec3::X * 150.0, much: 1.3 * parted * flick, hue: 0xFFC878 });
        out.push(Fx { what: Stuff::Embers, at: Vec3::new(0.0, 124.0, -40.0), way: Vec3::new(0.0, 26.0, -14.0), much: 0.25 * parted, hue: 0xFFC060 });
    }
    // ---- and what comes out of the top of it
    let mouth = j.point(POT, [0.0, 122.0, 0.0]);
    out.push(Fx { what: Stuff::Glow, at: mouth + Vec3::Y * 6.0, way: Vec3::X * (70.0 + 190.0 * lid), much: (0.18 + 1.5 * lid) * (0.75 + 0.4 * hot) * flick, hue: 0xFFC070 });
    out.push(Fx { what: Stuff::Embers, at: Vec3::new(0.0, s + 14.0, 0.0), way: Vec3::Y * (40.0 + 40.0 * lid), much: 0.06 + 0.5 * lid * (0.6 + 0.5 * hot), hue: 0xFFB050 });
    out.push(Fx { what: Stuff::Smoke, at: Vec3::new(0.0, 166.0, 0.0), way: Vec3::new(4.0, 46.0, 0.0), much: 0.35 + 0.5 * lid, hue: 0x8A6A58 });
    for q in LR {
        out.push(Fx { what: Stuff::Smoke, at: Vec3::new(q * 34.0, 195.0, 76.0), way: Vec3::new(2.0, 40.0, 4.0), much: 0.3 + 0.5 * hot, hue: 0x6A5A52 });
    }
    if b.what == OPEN && c.k > 0.2 || b.what == PART && c.k > 0.12 {
        // it comes out like a blow
        let k = 1.0 - c.from(0.3, 0.8);
        out.push(Fx { what: Stuff::Flame, at: Vec3::new(0.0, 116.0, 0.0), way: Vec3::Y * 40.0, much: 1.2 * k, hue: 0xFFB050 });
        out.push(Fx { what: Stuff::Embers, at: Vec3::new(0.0, 118.0, 0.0), way: Vec3::Y * 90.0, much: 1.4 * k, hue: 0xFFD080 });
    }
    let burnt = |at: Vec3, much: f32, out: &mut Vec<Fx>| {
        out.push(Fx { what: Stuff::Flame, at, way: Vec3::Y * 16.0, much, hue: 0xFFC060 });
        out.push(Fx { what: Stuff::Embers, at, way: Vec3::Y * 44.0, much: much * 0.8, hue: 0xFFE0A0 });
        out.push(Fx { what: Stuff::Smoke, at: at + Vec3::Y * 10.0, way: Vec3::Y * 54.0, much: much * 0.7, hue: 0x5A5048 });
    };
    if let Some(l) = c.load {
        let w = whom(c, &l);
        let along = w.turn * Vec3::NEG_Y;
        match b.what {
            LAY if c.k > 0.12 => for d in [0.35, 0.7, 1.0] { let q = w.at + along * deep(c, &l) * d; if q.y < s + 7.0 { burnt(Vec3::new(q.x, s + 2.0, q.z), 0.5, out) } },
            FLOAT | CLING | RISE => for d in [0.1, 0.5, 0.9] { let q = w.at + along * deep(c, &l) * d; burnt(Vec3::new(q.x, s + 2.0, q.z), 0.34, out) },
            PUSH if c.k > 0.3 => burnt(Vec3::new(w.at.x, s + 2.0, w.at.z), 0.9 * hump((c.k - 0.3) / 0.7), out),
            DROP if c.k > 0.45 => {
                let k = hump((c.k - 0.45) / 0.45);
                burnt(Vec3::new(0.0, s + 2.0, 0.0), 1.2 * k, out);
                out.push(Fx { what: Stuff::Sparks, at: Vec3::new(0.0, s + 4.0, 0.0), way: Vec3::Y * 70.0, much: 1.4 * k, hue: 0xFFD080 });
            }
            _ => {}
        }
    }
    let lip = j.point(POT, [0.0, 120.0, -73.4]);
    let land = Vec3::new(LAND.x, BUCKET.y + (FILLED - BUCKET.y) * poured(c), LAND.z);
    let runs = match b.what { LEAN => c.from(b.when - 0.02, 1.0), RUN => 1.0, CHOKE => 0.25 + 0.75 * (1.0 - c.over(0.0, 0.15, 0.7, 0.9)), LAST => 0.7 * (1.0 - c.from(0.1, 0.75)), _ => 0.0 };
    if runs > 0.02 {
        let far = if c.is(LEAN) { ((c.k - b.when) * b.secs / 0.45).clamp(0.0, 1.0) } else { 1.0 };
        for i in 0..4 {
            let (p, q) = (stream(lip, land, i as f32 / 4.0 * far), stream(lip, land, (i + 1) as f32 / 4.0 * far));
            out.push(Fx { what: Stuff::Molten, at: p, way: q - p, much: 0.9 * runs * (0.94 + 0.06 * (c.now * 17.0).sin()), hue: 0xFFB648 });
        }
        if far > 0.95 {
            out.push(Fx { what: Stuff::Sparks, at: land + Vec3::Y * 2.0, way: Vec3::new(0.0, 44.0, -20.0), much: 1.1 * runs, hue: 0xFFC870 });
            out.push(Fx { what: Stuff::Glow, at: land + Vec3::Y * 14.0, way: Vec3::X * 190.0, much: 1.2 * runs * flick, hue: 0xFFB050 });
        }
    }
    if b.what == RAKE {
        let now = c.since();
        if (0.7..1.7).contains(&now) {
            out.push(Fx { what: Stuff::Sparks, at: lip, way: Vec3::new(-24.0, 6.0, -20.0), much: 0.9 * hump(now - 0.7), hue: 0xFFA040 });
        }
        if (2.06..2.7).contains(&now) {
            // it goes into the pan, and breaks
            out.push(Fx { what: Stuff::Sparks, at: Vec3::new(-26.0, 8.0, -64.0), way: Vec3::Y * 44.0, much: 1.5 * (2.7 - now) / 0.64, hue: 0xFF9A38 });
            out.push(Fx { what: Stuff::Glow, at: Vec3::new(-26.0, 14.0, -66.0), way: Vec3::X * 80.0, much: 1.2 * (2.7 - now) / 0.64, hue: 0xFF8A30 });
        }
    }
    if matches!(b.what, WIPE | CHOKE) {
        out.push(Fx { what: Stuff::Sparks, at: lip, way: Vec3::new(0.0, 8.0, -26.0), much: 0.5 * hump(c.k), hue: 0xFFC060 });
    }
    if matches!(b.what, BLOW | FLARE) {
        let k = hump(c.k);
        for deg in WAYS {
            let (o, _) = outward(deg + 30.0);
            out.push(Fx { what: Stuff::Flame, at: o * 40.0 + Vec3::Y * 121.0, way: o * 16.0 + Vec3::Y * if c.is(FLARE) { 40.0 } else { 14.0 }, much: k * if c.is(FLARE) { 0.9 } else { 0.35 }, hue: 0xFFD890 });
        }
        out.push(Fx { what: Stuff::Sparks, at: Vec3::new(0.0, 14.0, -48.0), way: Vec3::new(0.0, 12.0, -46.0), much: 0.8 * k, hue: 0xFFA040 });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        HANG => &[Heard(0.05, "chain", 0.5), Heard(0.5, "groan", 0.4)],
        OPEN => &[Heard(0.18, "hatch", 0.8), Heard(0.30, "flare", 0.9), Heard(0.62, "clamp", 0.4)],
        LOWER => &[Heard(0.02, "chain", 0.6), Heard(0.5, "chain", 0.5)],
        LOOK => &[Heard(0.05, "servo", 0.3), Heard(0.4, "aperture", 0.4)],
        AGAIN => &[Heard(0.05, "chain", 0.5), Heard(0.55, "chain", 0.5)],
        LAY => &[Heard(0.10, "quench_hiss", 0.6), Heard(0.92, "clamp", 0.3)],
        DROP => &[Heard(0.08, "clamp", 0.6), Heard(0.58, "drop_in", 0.9), Heard(0.60, "flare", 0.7)],
        FLOAT => &[Heard(0.05, "chain", 0.4), Heard(0.5, "bubbles", 0.3)],
        CLING => &[Heard(0.3, "metal", 0.25)],
        PUSH => &[Heard(0.04, "servo", 0.4), Heard(0.40, "quench_hiss", 0.5)],
        RISE => &[Heard(0.10, "bubbles", 0.4)],
        STIR => &[Heard(0.15, "metal", 0.4), Heard(0.6, "metal", 0.3)],
        SHUT => &[Heard(0.15, "groan", 0.5), Heard(0.78, "hatch", 0.8)],
        PART => &[Heard(0.12, "hatch", 0.7), Heard(0.25, "flare", 0.6)],
        RAKE => &[Heard(0.28, "screech", 0.5), Heard(0.80, "gravel", 0.6)],
        LEAN => &[Heard(0.02, "strain", 0.6), Heard(0.18, "press_groan", 0.7), Heard(0.80, "metal_pour", 0.9)],
        RUN => &[Heard(0.02, "metal_pour", 0.9), Heard(0.5, "metal_pour", 0.8)],
        CHOKE => &[Heard(0.10, "bubbles", 0.5), Heard(0.4, "metal", 0.6)],
        LAST => &[Heard(0.05, "hydraulic", 0.5)],
        WIPE => &[Heard(0.3, "screech", 0.25)],
        BACK => &[Heard(0.02, "hydraulic", 0.6), Heard(0.62, "press_groan", 0.6)],
        DRAW => &[Heard(0.02, "breath", 0.8)],
        BLOW => &[Heard(0.02, "gasp", 0.4), Heard(0.10, "flare", 0.4)],
        FLARE => &[Heard(0.02, "gasp", 0.5), Heard(0.08, "flare", 1.0), Heard(0.5, "flare", 0.6)],
        PEEP => &[Heard(0.1, "hatch", 0.4), Heard(0.4, "aperture", 0.3)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::CRUCIBLE,
    draw: frame,
    calls: "the crucible",
    says: "It has not been cold since it was lit. What cannot be sold goes in at the top.",
    ways: &[
        Way { calls: "melt", says: "Whatever hangs over it is let down, and is metal afterwards.", plan: melt },
        Way { calls: "pour", says: "It leans forward and gives the ladle what it has.", plan: pour },
        Way { calls: "stoke", says: "It takes some deep breaths. It gets lighter.", plan: stoke },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("furnace_roar", 0.6)),
    places: 0,
    ports: &[Port { at: [0.0, 186.0, 0.0], way: [0.0, -1.0, 0.0] }, Port { at: [0.0, 64.0, -96.0], way: [0.0, 0.0, -1.0] }, Port { at: [0.0, 186.0, 0.0], way: [0.0, 1.0, 0.0] }],
    solid: &[[-84.0, 0.0, -24.0, -56.0, 130.0, 36.0], [56.0, 0.0, -24.0, 84.0, 130.0, 36.0], [-40.0, 0.0, -50.0, 40.0, 40.0, 46.0], [-60.0, 0.0, 46.0, 60.0, 130.0, 86.0], [-80.0, 0.0, -58.0, -50.0, 96.0, -24.0], [50.0, 0.0, -58.0, 80.0, 96.0, -24.0]],
}];
