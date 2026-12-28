//! Where they are hung up.
//!
//! It stands one floor under the cradle, in the half dark, straight below the hole, and it has its arms up. That is how it waits. The hole
//! opens, there is light in it, and somebody comes down with their feet first; and by then there are five fingers round their head from
//! above, hooked under the jaw. It has them down before the light has gone.
//!
//! It is a breastbone on a mast, with a lantern for a head and two arms that are far too long, and it goes about it like whoever minds the
//! coats at a theatre. It turns them round once to see what they are. It puts them with their back to a board; that has been worn, by now,
//! into the shape of somebody. At its side hang the empties in a row, on a siding of the rail, and it takes one of those: a ring for the
//! neck, a bar behind the shoulders, a cuff at each end. It shuts the ring. It shuts the cuffs. Then it tugs, once, twice, for it checks its
//! own work. It hangs them on the rail, lets go, stops them swinging with the backs of two fingers, and moves a bead along.
//!
//! It is quick and practised, and it is not unkind. It has done forty today.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats
const REACH: u8 = 1;
const BRING: u8 = 2;
const LOOK: u8 = 3;
const BOARD: u8 = 4;
const TAKE: u8 = 5;
const SWAP: u8 = 6;
const COLLAR: u8 = 7;
const CUFF: u8 = 8;
const AGAIN: u8 = 9;
const TUG: u8 = 10;
const WAIT: u8 = 11;
const CARRY: u8 = 12;
const HANG: u8 = 13;
const COUNT: u8 = 14;
const CATCH: u8 = 15;
const FETCH: u8 = 16;
const TURN: u8 = 17;
const SET: u8 = 18;

// ---- the joints
/// what climbs the mast, and what goes down behind when it goes up
const TRUNK: u8 = 1;
const STONE: u8 = 2;
const WHEEL: u8 = 3;
const LUNG: u8 = 4;
/// the arm with the fingers, and those: from the palm out, and from there down and in
const ARM: [u8; 3] = [10, 11, 12];
const NEAR: u8 = 15;
const TIPS: u8 = 20;
/// the arm that takes the yokes, and its two jaws
const ARM2: [u8; 3] = [30, 31, 32];
const JAW: [u8; 2] = [33, 34];
const NECK: [u8; 3] = [40, 41, 42];
const DOOR: [u8; 2] = [43, 44];
/// the yoke it is about: the spine of it, both halves of the ring, both halves of the bar, and what shuts each of the cuffs
const YOKE: u8 = 50;
const RING: [u8; 2] = [51, 52];
const SHUT: [u8; 2] = [53, 54];
const SPINE: u8 = 55;
const BAR: [u8; 2] = [56, 57];
/// What it runs by, that turns on top of it, and the two cheeks of that.
const RUNS: u8 = 58;
const CHEEK: [u8; 2] = [74, 75];
/// and the others in the row
const ROW: u8 = 60;
const OTHERS: usize = 5;
const HIP: [u8; 2] = [70, 71];
const BEAD: u8 = 72;
const JACKET: u8 = 73;

/// Where they come down, the end of the neck; and where that is when they have been hung up, and where heads are put.
const HOLE: Vec3 = Vec3::new(0.0, 196.0, 0.0);
const RAILED: Vec3 = Vec3::new(0.0, 90.0, -62.0);
const BELT: Vec3 = Vec3::new(36.0, 28.0, -62.0);
/// The rail runs at this height, and so does the siding.
const RAIL: f32 = 132.0;
/// The trunk of it, as it is drawn, and where the arms begin in that, are bent, and end.
const HIGH: f32 = 128.0;
const MAST: f32 = 34.0;
const ARMS: [[f32; 3]; 3] = [[13.0, 134.0, 26.0], [33.0, 112.0, -11.6], [24.0, 74.0, -39.4]];
const ARMS2: [[f32; 3]; 3] = [[-13.0, 134.0, 26.0], [-33.0, 112.0, -11.6], [-20.0, 78.0, -43.0]];
const NECKS: [[f32; 3]; 3] = [[0.0, 146.0, 25.0], [9.0, 174.0, 5.0], [-3.0, 150.0, -15.0]];
/// How far down the mast it goes, to put something on the belt.
const LOWEST: f32 = 55.0;
/// The first of the row, where the neck would be: it is always that one that is taken; and how far apart they hang.
const FIRST: Vec3 = Vec3::new(-39.0, 90.0, -32.0);
const APART: f32 = 11.5;
/// Where a wrist is in a yoke as it is drawn, from the end of the neck; and where the spine of it begins, over that.
const CUFFED: Vec3 = Vec3::new(10.6, 5.4, 2.2);
const LOW: f32 = 2.5;
/// How far the arms of the bar are folded down when there is nobody in it, degrees; and so far it has to come down off a rail until it is clear of that.
const FOLD: f32 = 96.0;
const CLEAR: f32 = 10.0;
/// Where the counting frame hangs.
const FRAME: Vec3 = Vec3::new(43.0, 86.0, -2.0);
/// The basket the new ones come out of.
const BASKET: Vec3 = Vec3::new(-40.0, 0.0, 16.0);
/// A finger, in the plane it is bent in: out from the middle of the palm, and along. Its root, its knuckle, its tip.
const FINGER: [[f32; 2]; 3] = [[3.4, 0.6], [12.6, 8.4], [4.0, 18.2]];
const FINGERS: usize = 5;

/// Round something, so many degrees from the front, and so far out and down from it.
fn about(o: [f32; 3], deg: f32, r: f32, y: f32) -> [f32; 3] {
    let (s, c) = deg.to_radians().sin_cos();
    [o[0] + s * r, o[1] - y, o[2] - c * r]
}
fn finger(i: usize) -> f32 {
    36.0 + 72.0 * i as f32
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    // (what holds it up is black, so that one sees what reaches)
    let dark = Skin { bone: if s.tier == 0 { "rust_heavy" } else { "cast_black" }, tint: if s.tier == 0 { hx(0x9A8C80) } else { hx(0xD0CCD4) }, ..k };
    // ---- a foot: a pelvis, set down on the floor and bolted to it
    m.taper([0.0, 0.0, 37.0], [0.0, 6.0, 37.0], [56.0, 30.0], [40.0, 22.0], 0.0, k.plate, k.coat);
    m.taper([0.0, 5.0, 39.0], [0.0, 24.0, 41.0], [22.0, 17.0], [12.0, 11.0], 0.0, dark.bone, dark.tint.scale(0.9));
    for q in LR {
        m.horn(&[[q * 4.0, 20.0, 41.0], [q * 14.0, 27.0, 39.0], [q * 24.0, 24.0, 33.0], [q * 28.0, 13.0, 28.0], [q * 23.0, 4.0, 27.0]], &[4.0, 4.8, 3.8, 3.4, 4.4], 8, dark.bone, dark.tint);
        m.horn(&[[q * 25.0, 22.0, 32.0], [q * 15.0, 15.0, 25.0], [q * 5.0, 14.0, 29.0]], &[2.8, 1.8, 2.4], 6, dark.bone, dark.tint.scale(0.9));
        m.bolts([q * 17.6, 6.0, 29.0], [q * 17.6, 6.0, 45.0], 3, 2.0, [0.0, 1.0, 0.0]);
        // out of the floor, up behind, and into the neck of it
        m.gut(&[[q * 12.0, 3.0, 47.0], [q * 15.0, 40.0, 51.0], [q * 9.0, 84.0, 52.0], [q * 12.0, 126.0, 50.0], [q * 6.0, 160.0, 44.0]], 2.1, if q < 0.0 { k.hose } else { "bio_conduit" }, if q < 0.0 { RUB } else { W });
    }
    // ---- the mast. It is bent as a back is that has bent down and reached up all day
    m.spine([0.0, 20.0, 42.0], [0.0, 96.0, 46.0], 8, 9.0, [0.0, 0.0, 1.0], 2.0, dark.bone, dark.tint);
    m.spine([0.0, 96.0, 46.0], [0.0, 168.0, 42.0], 8, 7.4, [0.0, 0.0, 1.0], -1.6, dark.bone, dark.tint);
    for q in LR {
        m.taper([q * 5.4, 30.0, MAST], [q * 5.4, 169.0, MAST], [1.9, 2.2], [1.9, 2.2], 0.0, "brushed", OILED);
        for y in [31.0f32, 58.0, 86.0, 114.0, 142.0, 166.0] {
            m.horn(&[[q * 5.4, y, MAST + 0.4], [q * 4.0, y, 40.0], [0.0, y + 1.0, 44.0]], &[1.5, 1.2, 2.0], 5, k.joint, W);
        }
    }
    // the wheel its weight goes over, and the chain: it goes up when a stone goes down
    m.joint(WHEEL, [0.0, 171.0, 40.0], |m| m.cog([0.0, 171.0, 40.0], [1.0, 0.0, 0.0], 4.4, 2.4, 9, "steel", W));
    m.horn(&[[-5.0, 171.0, 40.0], [5.0, 171.0, 40.0]], &[1.3], 6, k.joint, W);
    for q in LR {
        m.taper([q * 5.4, 166.0, MAST + 0.6], [q * 4.4, 173.0, 40.0], [2.2, 3.0], [2.0, 2.6], 0.0, k.joint, W);
    }
    m.taper([0.0, 171.0, 49.6], [0.0, 34.0, 50.6], [1.0, 1.0], [1.0, 1.0], 0.0, "chain", W);
    m.horn(&[[0.0, 172.0, 42.0], [0.0, 171.0, 49.6]], &[0.7], 5, k.joint, W);
    m.joint(STONE, [0.0, 62.0, 50.0], |m| {
        m.horn(&[[0.0, 52.0, 50.4], [0.0, 55.0, 50.4], [0.0, 68.0, 50.4], [0.0, 72.0, 50.4], [0.0, 76.0, 50.4]], &[2.6, 4.4, 4.4, 3.0, 1.0], 8, "cast_iron", W);
    });

    board(m, &k);
    siding(m, &dark);
    trunk(m, &k, &dark, on);
    count(m, &dark);

    // ---- what there is besides: a lamp, a drain, and what has come off on the way down and has not been asked for
    m.b(0.0, 0.0, -14.0, 40.0, 1.0, 34.0, "bio_grate");
    for q in LR {
        m.b(q * 20.8, 0.0, -14.0, 1.8, 1.6, 35.8, k.joint);
        m.b(0.0, 0.0, -14.0 + q * 17.8, 43.4, 1.6, 1.8, k.joint);
    }
    m.horn(&[[24.0, 23.0, 33.0], [20.0, 98.0, 35.0]], &[1.5, 1.2], 6, k.joint, W);
    m.horn(&[[20.0, 97.4, 36.0], [20.0, 97.4, 30.6]], &[1.0, 0.9], 5, k.joint, W);
    m.caged([20.0, 92.6, 31.0], 2.6, hx(0xFF5028), on);
    for (x, t, c, turn) in [(-14.0f32, "leather", hx(0x6A4028), 8.0f32), (-7.0, "cloth", hx(0x8A3040), -5.0), (1.0, "leather", hx(0x2A2A30), 14.0), (9.0, "leather", hx(0xC8B090), -3.0)] {
        // (one of each)
        m.r(x, 7.1, 27.5, 3.0, 1.9, 6.8, [0.0, turn, 0.0], t, c);
        m.r(x, 8.6, 29.6, 2.7, 2.4, 2.8, [0.0, turn, 0.0], t, c.scale(0.9));
    }
    if on {
        m.quick(Motion::Fall { by: 170.0, every: 2.9, at: 0.4 }, [9.0, 182.0, -10.0], |m| m.t(9.0, 182.0, -10.0, 0.5, 1.3, 0.5, "asphalt", hx(0x3A2A20)));
    }
}

/// What they are stood against. So many have been that one can see who.
fn board(m: &mut M, k: &Skin) {
    let z = 9.0;
    for q in LR {
        m.taper([q * 9.0, 0.0, 17.0], [q * 10.5, 60.0, 11.4], [4.4, 4.0], [2.8, 2.6], 0.0, k.joint, W);
        m.taper([q * 8.6, 0.0, 6.0], [q * 9.6, 34.0, 10.4], [3.6, 3.4], [2.6, 2.4], 0.0, k.joint, W);
        m.b(q * 9.0, 0.0, 12.0, 5.4, 2.0, 18.0, k.joint);
        // a rim to it, like the rim of a stretcher
        m.horn(&[[q * 10.0, 31.0, z], [q * 13.6, 52.0, z], [q * 14.6, 72.0, z], [q * 13.6, 84.0, z], [q * 7.0, 88.6, z]], &[1.3, 1.5, 1.5, 1.4, 1.2], 6, k.bone, k.tint);
        // and two hooks that hold whoever it is by the hips
        let at = |x: f32, y: f32, z: f32| [q * x, y, z];
        m.joint(HIP[(q > 0.0) as usize], at(14.4, 66.0, 8.6), |m| {
            m.horn(&[at(14.4, 63.8, 8.6), at(14.4, 68.2, 8.6)], &[2.3, 2.1], 7, k.joint, W);
            m.horn(&[at(14.4, 66.0, 8.6), at(14.8, 66.0, 1.6), at(12.0, 65.6, -5.0), at(6.6, 65.2, -7.6), at(3.0, 65.0, -7.4)], &[1.7, 1.6, 1.4, 1.1, 0.5], 6, k.bone, k.tint);
            m.horn(&[at(13.6, 66.0, -0.6), at(10.8, 65.7, -4.0), at(6.8, 65.4, -6.3)], &[1.3, 1.4, 0.9], 5, "leather", hx(0x5A4030));
        });
    }
    m.horn(&[[-10.0, 31.0, z], [10.0, 31.0, z]], &[1.3], 6, k.bone, k.tint);
    m.taper([0.0, 30.6, z], [0.0, 74.0, z], [20.0, 2.6], [28.4, 2.6], 0.0, "dark_planks", hx(0x8A7E74));
    m.taper([0.0, 73.6, z], [0.0, 88.0, z], [28.4, 2.6], [15.0, 2.6], 0.0, "dark_planks", hx(0x8A7E74));
    // where they have worn it: shoulders, a back, two heels. It is almost white in the middle
    let worn = hx(0xF4DCB4);
    let mut shape = |a: [f32; 2], wa: f32, b: [f32; 2], wb: f32, d: f32, c: Rgb| m.decal([[b[0] + wb, b[1], z - d], [a[0] + wa, a[1], z - d], [a[0] - wa, a[1], z - d], [b[0] - wb, b[1], z - d]], "grey_planks", c);
    shape([0.0, 79.0], 8.2, [0.0, 86.0], 5.0, 1.36, worn);
    shape([0.0, 62.0], 5.2, [0.0, 79.0], 7.6, 1.36, worn);
    shape([0.0, 68.0], 2.8, [0.0, 84.0], 3.8, 1.42, hx(0xFFF0D0));
    for q in LR {
        shape([q * 2.6, 36.0], 1.5, [q * 3.0, 62.0], 2.4, 1.36, worn.scale(0.92));
        shape([q * 2.7, 34.0], 1.9, [q * 2.7, 38.0], 2.0, 1.42, hx(0xFFF0D0));
        shape([q * 11.0, 62.0], 1.3, [q * 9.0, 78.0], 1.7, 1.40, worn.scale(0.86));
    }
}

/// The spine of a yoke, from the end of the neck: behind that, over the back of the head, and up to the rail. 0..1
fn along(k: f32) -> Vec3 {
    let (a, p, q, b) = (Vec3::new(0.0, LOW, 8.6), Vec3::new(0.0, 15.5, 11.0), Vec3::new(0.0, 29.1, 1.4), Vec3::new(0.0, 38.5, 0.0));
    let i = 1.0 - k;
    a * i * i * i + p * 3.0 * i * i * k + q * 3.0 * i * k * k + b * k * k * k
}
/// One of those that are worn, just as they go along the rail afterwards (`yoke.rs`): what it runs by, five vertebrae, a ring for the neck, and a bar behind
/// the shoulders with a cuff at each end. `o` is where the neck is. As long as there is nobody in it, it stands open, and has folded its arms down.
/// With joints to it, all of that moves; and the two cheeks of what it runs by open as well, or it could neither be taken off a rail nor hung on one.
fn yoke(m: &mut M, o: Vec3, k: &Skin, moves: bool) {
    let at = |x: f32, y: f32, z: f32| [o.x + x, o.y + y, o.z + z];
    // ---- on the siding it stands across, and has a swivel for that
    let t = |a: f32, y: f32, b: f32| if moves { at(a, y, b) } else { at(b, y, a) };
    let wide = |a: f32, b: f32| if moves { [a, b] } else { [b, a] };
    let cheek = |m: &mut M, q: f32| {
        for a in [-4.0, 4.0] {
            m.round(t(a, 45.3, q * 0.9), t(a, 45.3, q * 3.1), 2.5, 2.5, 7, "brushed", W);
        }
        let ([x, y, z], [w, d]) = (t(0.0, 41.1, q * 3.7), wide(if moves { 12.0 } else { 10.8 }, 1.0));
        m.t(x, y, z, w, 4.6, d, k.plate, k.coat);
        m.taper(t(0.0, 42.6, q * 3.7), t(0.0, 37.8, q * 1.2), wide(8.0, 1.2), wide(3.2, 1.6), 0.0, k.joint, W);
    };
    if moves {
        m.joint(RUNS, at(0.0, 38.5, 0.0), |m| {
            m.taper(at(0.0, 36.8, 0.0), at(0.0, 39.6, 0.0), [3.0, 3.6], [2.4, 2.6], 0.0, k.joint, W);
            for (i, q) in LR.into_iter().enumerate() {
                m.joint(CHEEK[i], at(0.0, 38.2, q * 1.2), |m| cheek(m, q));
            }
        });
    } else {
        for q in LR {
            cheek(m, q);
        }
    }
    let spine = |m: &mut M| for i in 0..5 {
        let c = o + along((i as f32 + 0.5) / 5.0);
        let big = 1.0 - 0.08 * i as f32;
        m.taper([c.x, c.y - 4.8, c.z], [c.x, c.y + 4.2, c.z], [4.8 * big, 4.4 * big], [2.3 * big, 2.2 * big], 0.0, k.bone, k.tint.scale(0.94 + 0.02 * i as f32));
        if i % 2 == 0 {
            m.taper([c.x - 4.8 * big, c.y - 2.6, c.z + 0.8], [c.x + 4.8 * big, c.y - 2.6, c.z + 0.8], [1.6, 1.4], [1.6, 1.4], 0.0, k.bone, k.tint.scale(0.88));
        }
        m.taper([c.x, c.y - 1.4, c.z + 1.2], [c.x, c.y - 5.0, c.z + 5.6 * big], [2.0 * big, 2.2], [0.7, 0.8], 0.0, k.bone, k.tint.scale(0.82));
    };
    if moves { m.joint(SPINE, (o + along(0.0)).into(), spine) } else { spine(m) }
    m.taper(at(0.0, 0.2, 9.0), at(0.0, 0.8, 4.4), [6.4, 3.8], [4.4, 2.8], 0.0, k.plate, k.coat);
    m.horn(&[at(-4.6, 1.0, 9.0), at(4.6, 1.0, 9.0)], &[1.9], 6, k.joint, W);
    // (what tightens it; and whose it is going to be, on a string)
    m.round(at(0.0, 0.4, 8.8), at(0.0, 0.4, 11.4), 0.8, 0.7, 4, "brass", W);
    m.b(o.x, o.y - 1.0, o.z + 11.6, 0.9, 2.8, 0.8, "brass");
    m.taper(at(0.0, -0.6, 9.6), at(0.0, -5.2, 9.9), [3.6, 0.3], [3.6, 0.3], 0.0, "bio_tag", W);
    for (i, q) in LR.into_iter().enumerate() {
        // half a ring, and an arm of the bar with half a cuff on the end of it, and the other half
        let w = CUFFED;
        let root = Vec3::new(q * 2.4, 1.6, 8.6);
        let down = if moves { Quat::IDENTITY } else { Quat::from_rotation_z((-q * FOLD).to_radians()) };
        let arm = |x: f32, y: f32, z: f32| (o + root + down * (Vec3::new(q * x, y, z) - root)).to_array();
        let bar = |m: &mut M| {
            m.horn(&[arm(2.4, 1.6, 8.6), arm(8.0, 0.6, 9.2), arm(12.6, 2.4, 6.4), arm(13.0, 5.6, 3.2)], &[1.3, 1.6, 1.2, 0.8], 4, k.bone, k.tint);
            m.horn(&[arm(13.0, w.y, 3.0), arm(11.6, w.y, 4.6), arm(9.0, w.y, 3.8)], &[0.9, 0.9, 0.7], 4, "brushed", OILED);
            if moves {
                m.joint(SHUT[i], arm(13.0, w.y, 2.4), |m| m.horn(&[arm(13.0, w.y, 2.4), arm(11.4, w.y, -0.2), arm(8.6, w.y, 0.8)], &[0.9, 0.9, 0.4], 4, "brushed", IVORY));
            } else {
                m.horn(&[arm(13.0, w.y, 2.4), arm(15.2, w.y, 0.4), arm(14.4, w.y, -2.6)], &[0.9, 0.9, 0.4], 4, "brushed", IVORY);
            }
        };
        if moves {
            m.joint(BAR[i], (o + root).into(), bar);
            m.joint(RING[i], at(q * 1.6, 0.3, 4.6), |m| m.horn(&[at(q * 1.6, 0.3, 4.6), at(q * 4.6, 0.3, 0.6), at(q * 0.4, 0.2, -4.2)], &[1.2, 1.4, 0.7], 4, "brushed", W));
        } else {
            bar(m);
            m.horn(&[at(q * 1.6, 0.3, 4.6), at(q * 6.2, 0.3, 6.2), at(q * 9.8, 0.2, 2.4)], &[1.2, 1.4, 0.7], 4, "brushed", W);
        }
    }
}

/// The empties, in a row on their siding; at the end of it a jacket on a hanger, that belongs to somebody of the crew; and under them the basket
/// with the new ones.
fn siding(m: &mut M, k: &Skin) {
    let x = FIRST.x;
    // it is a length of the rail: what the wheels run on, what holds that up, and the back of it
    m.t(x, RAIL - 0.9, -1.0, 4.9, 1.8, 82.0, "brushed", W);
    m.t(x, RAIL + 0.6, -1.0, 1.7, 5.8, 81.8, k.joint, W);
    m.t(x, RAIL + 5.9, -1.0, 5.9, 1.9, 82.4, k.plate, k.coat);
    m.t(x, RAIL - 2.0, -42.6, 6.6, 10.6, 1.4, k.plate, k.coat);
    m.horn(&[[-3.0, 152.0, 44.0], [-16.0, 154.0, 42.0], [-30.0, 149.0, 36.0], [x, RAIL + 8.2, 30.0]], &[3.6, 2.6, 2.4, 3.0], 7, k.bone, k.tint);
    m.horn(&[[-20.0, 152.4, 40.6], [-30.0, 150.0, 16.0], [x, RAIL + 8.2, -14.0]], &[1.8, 1.5, 2.0], 6, k.bone, k.tint);
    m.horn(&[[-3.0, 168.0, 42.0], [-20.0, 160.0, 4.0], [x, RAIL + 7.4, -38.0]], &[0.6, 0.5, 0.9], 5, "cable_black", W);
    for i in 0..OTHERS {
        let o = FIRST + Vec3::Z * APART * (i + 1) as f32;
        m.joint(ROW + i as u8, [o.x, RAIL, o.z], |m| yoke(m, o, k, false));
    }
    m.joint(YOKE, FIRST.into(), |m| yoke(m, FIRST, k, true));
    // a real one, of wood, and a jacket on it
    let z = 36.6;
    m.joint(JACKET, [x, RAIL, z], |m| {
        m.horn(&[[x, RAIL + 2.6, z], [x + 1.4, RAIL + 1.8, z], [x + 1.2, RAIL - 1.4, z], [x, RAIL - 4.0, z]], &[0.4], 4, "brushed", W);
        for q in LR {
            m.taper([x, RAIL - 4.0, z], [x + q * 8.4, RAIL - 7.4, z], [1.6, 1.0], [1.4, 0.9], 0.0, "oak_planks", W);
            m.taper([x + q * 7.6, RAIL - 8.0, z], [x + q * 10.6, RAIL - 25.0, z - 0.6], [4.4, 4.0], [3.4, 2.8], 0.0, "cloth_twill", hx(0x4A5A6A));
            m.taper([x + q * 3.6, RAIL - 5.8, z - 2.0], [x + q * 3.8, RAIL - 30.0, z - 2.2], [7.0, 0.9], [7.4, 0.8], 0.0, "cloth_twill", hx(0x4E5E70));
            m.taper([x + q * 3.2, RAIL - 5.2, z + 1.6], [x + q * 3.0, RAIL - 18.0, z + 2.4], [6.6, 0.9], [5.6, 0.9], q * 5.0, "cloth_twill", hx(0x485868));
            m.taper([x + q * 3.0, RAIL - 17.6, z + 2.4], [x + q * 4.2, RAIL - 30.6, z + 1.6], [5.6, 0.9], [7.4, 0.8], q * 5.0, "cloth_twill", hx(0x43525F));
            m.taper([x + q * 2.6, RAIL - 5.0, z - 2.5], [x + q * 1.6, RAIL - 15.0, z - 2.7], [3.0, 0.5], [1.2, 0.4], q * -10.0, "cloth_twill", hx(0x3A4858));
        }
        m.taper([x, RAIL - 5.6, z + 1.0], [x, RAIL - 3.6, z + 0.6], [6.0, 1.6], [4.6, 1.8], 0.0, "cloth_twill", hx(0x3A4858));
        // (a half belt, with a button off)
        m.t(x, RAIL - 18.6, z + 2.9, 6.4, 1.7, 0.5, "cloth_twill", hx(0x3A4858));
        m.b(x + 2.4, RAIL - 18.2, z + 3.2, 0.8, 0.8, 0.4, "brass");
        m.b(x + 4.4, RAIL - 15.0, z - 3.0, 2.6, 1.8, 0.3, "paper");
    });
    // the basket
    let b = BASKET;
    for (dx, dz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.taper([b.x + dx * 11.0, 0.0, b.z + dz * 12.0], [b.x + dx * 12.6, 16.0, b.z + dz * 13.6], [1.4, 1.4], [1.4, 1.4], 0.0, k.joint, W);
    }
    for (y, g) in [(2.0f32, 0.2f32), (8.4, 0.8), (15.2, 1.6)] {
        for q in LR {
            m.b(b.x + q * (11.0 + g), y, b.z, 0.7, 1.4, 24.0 + 2.0 * g, k.joint);
            m.b(b.x, y, b.z + q * (12.0 + g), 22.0 + 2.0 * g, 1.4, 0.7, k.joint);
        }
    }
    m.b(b.x, 0.6, b.z, 22.4, 1.6, 24.4, "rust_plate");
    for i in 0..5 {
        let h = |n: i64| m.s.h(700 + 10 * i + n) - 0.5;
        let (a, y) = (i as f32 * 1.1 + h(0), 4.0 + 2.6 * i as f32);
        let (c, d) = (Vec3::new(b.x + 5.0 * h(1), y, b.z + 6.0 * h(2)), Vec3::new(a.cos(), 0.25 * h(3) + 0.10, a.sin() * 0.9) * 10.4);
        m.horn(&[(c - d).into(), (c + Vec3::Y * 0.8).into(), (c + d).into()], &[1.3, 1.0, 1.3], 5, k.bone, k.tint.scale(0.9));
        let n = d.normalize_or(Vec3::X).cross(Vec3::Y) * 3.0;
        m.horn(&[(c + d).into(), (c + d * 1.12 + n).into(), (c + d * 0.86 + n * 1.5).into()], &[0.8, 0.9, 0.5], 5, "brushed", W);
    }
}

/// What climbs the mast: two blades, collar bones, a breastbone and four pairs of ribs, and something in there that breathes; and on that the
/// arms, and the lantern.
fn trunk(m: &mut M, k: &Skin, dark: &Skin, on: bool) {
    m.joint(TRUNK, [0.0, HIGH, MAST], |m| {
        for y in [112.0f32, 137.0] {
            m.b(0.0, y, MAST - 0.4, 16.0, 5.0, 5.4, k.joint);
            for q in LR {
                m.round([q * 5.4, y + 0.8, MAST - 4.2], [q * 5.4, y + 4.2, MAST - 4.2], 1.6, 1.6, 7, "brass", W);
            }
        }
        m.taper([0.0, 111.0, MAST - 3.0], [0.0, 144.0, MAST - 3.0], [9.0, 3.4], [12.0, 4.0], 0.0, k.plate, k.coat);
        for q in LR {
            m.taper([q * 5.0, 113.0, 36.4], [q * 14.0, 139.0, 32.6], [4.0, 2.4], [13.0, 2.6], q * 14.0, k.plate, k.coat);
            m.horn(&[[q * 1.4, 141.0, 19.0], [q * 7.0, 143.0, 20.0], [q * 12.0, 139.0, 25.0]], &[2.2, 1.7, 2.6], 7, k.bone, k.tint);
            m.horn(&[[q * 13.0, 139.6, 25.4], [q * 13.0, 129.0, 26.6]], &[3.4, 3.0], 8, k.joint, W);
            // what lifts an arm that long
            m.horn(&[[q * 7.0, 116.0, 30.0], [q * 11.0, 121.0, 27.0], [q * 13.0, 130.0, 26.0]], &[1.1, 1.8, 0.9], 6, "bio_sinew", hx(0xB89088));
            m.hose([q * 6.0, 140.0, 33.0], [q * 12.0, 130.0, 30.0], 9.0, 1.1, k.hose, RUB);
        }
        m.horn(&[[0.0, 139.0, 29.0], [0.0, 143.0, 27.6], [0.0, 147.0, 25.4]], &[4.2, 3.0, 2.6], 8, k.joint, W);
        // the breastbone, and what goes round to it
        m.horn(&[[0.0, 142.0, 18.4], [0.0, 134.0, 17.0], [0.0, 122.0, 17.2], [0.0, 113.0, 19.6]], &[2.0, 2.5, 1.9, 0.8], 7, k.bone, k.tint);
        for i in 0..4 {
            let y = 139.0 - 6.4 * i as f32;
            m.rib([0.0, y, 38.0], [13.0, 15.6, 15.0, 11.4][i], [19.0, 21.4, 20.6, 17.0][i], 4.0, 1.7, 8.0, k.bone, k.tint.scale(0.95));
        }
        // what hangs out of it below, and was fixed to something once
        for (x, z, long, t) in [(-6.0f32, 36.0f32, 21.0f32, "cable_black"), (-2.4, 37.0, 27.0, "bio_conduit"), (3.0, 36.6, 17.0, "cable_red"), (6.6, 35.6, 24.0, "windpipe")] {
            let y = 114.0;
            m.horn(&[[x, y, z], [x * 1.3, y - long * 0.4, z + 1.6], [x * 1.1, y - long * 0.8, z + 0.6], [x * 1.4, y - long, z - 0.4]], &[1.0, 0.8, 0.8, 0.7], 5, t, if t == "windpipe" { RUB } else { W });
            m.horn(&[[x * 1.36, y - long * 0.96, z - 0.3], [x * 1.5, y - long - 2.6, z - 0.6]], &[1.1, 0.9], 6, "brass", OILED);
        }
        m.joint(LUNG, [0.0, 126.0, 26.0], |m| m.horn(&[[0.0, 116.0, 26.0], [0.6, 121.0, 25.6], [-0.4, 130.0, 25.6], [0.0, 136.0, 26.0]], &[2.6, 5.6, 5.2, 2.0], 7, "bio_membrane", hx(0x8A6A62)));

        fingers(m, k);
        // ---- the other, that only takes hold of things
        let c = ARMS2[2];
        m.limbed(ARM2, ARMS2, 4.4, k, |m| {
            m.round(c, [c[0], c[1] - 3.4, c[2]], 2.8, 3.4, 8, k.plate, k.coat);
            m.horn(&[[c[0], c[1] - 4.2, c[2] - 2.4], [c[0], c[1] - 4.2, c[2] + 2.4]], &[2.2], 8, k.joint, W);
            for (i, q) in LR.into_iter().enumerate() {
                let at = |x: f32, y: f32| [c[0] + q * x, c[1] - y, c[2]];
                m.joint(JAW[i], at(1.4, 4.4), |m| {
                    m.horn(&[at(1.2, 4.0), at(4.0, 6.6), at(4.0, 9.6), at(1.7, 12.0)], &[1.3, 1.4, 1.2, 0.7], 6, "brushed", OILED);
                    m.taper(at(2.0, 9.4), at(1.4, 12.6), [1.0, 3.4], [0.8, 2.6], 0.0, "rubber", RUB);
                });
            }
        });
        lantern(m, dark, on);
    });
}

/// The hand: a palm no larger than a saucer and five fingers, each as long as a forearm. There is room for a head in it.
fn fingers(m: &mut M, k: &Skin) {
    let c = ARMS[2];
    m.limbed(ARM, ARMS, 4.4, k, |m| {
        m.horn(&[[c[0], c[1] + 0.4, c[2]], [c[0], c[1] - 1.8, c[2]], [c[0], c[1] - 3.4, c[2]]], &[2.6, 3.6, 4.4], 10, k.plate, k.coat);
        m.horn(&[[c[0], c[1] - 3.2, c[2]], [c[0], c[1] - 4.8, c[2]]], &[3.6, 2.2], 10, "leather", hx(0x6A5038));
        let o = [c[0], c[1] - 3.0, c[2]];
        for i in 0..FINGERS {
            let a = finger(i);
            let at = |r: f32, y: f32| about(o, a, r, y);
            let [root, bend, tip] = FINGER;
            m.joint(NEAR + i as u8, at(root[0], root[1]), |m| {
                m.horn(&[at(root[0] - 0.8, root[1] - 0.4), at(root[0] + 1.4, root[1] + 0.6)], &[1.6, 1.4], 6, k.joint, W);
                m.horn(&[at(root[0] + 0.4, root[1]), at(8.2, 2.8), at(11.4, 6.0), at(bend[0], bend[1])], &[1.0, 0.86, 0.80, 0.96], 6, k.bone, k.tint);
                m.horn(&[at(4.0, 2.2), at(8.4, 4.6), at(11.6, 8.0)], &[0.36], 4, "bio_sinew", hx(0xC0A098));
                m.joint(TIPS + i as u8, at(bend[0], bend[1]), |m| {
                    m.horn(&[at(bend[0], bend[1] - 0.6), at(12.5, 12.6), at(10.0, 16.0), at(6.6, 17.8), at(tip[0], tip[1])], &[0.94, 0.80, 0.74, 0.62, 0.34], 6, k.bone, k.tint);
                    // (it has pads, so that it leaves no marks)
                    m.horn(&[at(10.2, 15.0), at(7.2, 16.9), at(4.4, 17.5)], &[0.6, 0.86, 0.5], 5, "leather", hx(0x7A5C40));
                });
            });
        }
    });
}

/// It has a lantern for a head, such as watchmen had, on a neck that has been put together out of what there was.
fn lantern(m: &mut M, k: &Skin, on: bool) {
    let [a, b, c] = NECKS;
    m.joint(NECK[0], a, |m| {
        m.horn(&[[-2.6, a[1], a[2]], [2.6, a[1], a[2]]], &[2.4], 8, k.joint, W);
        m.spine(a, b, 8, 2.8, [0.0, 0.4, 1.0], 1.8, k.bone, k.tint);
        m.joint(NECK[1], b, |m| {
            m.horn(&[[b[0] - 2.4, b[1], b[2]], [b[0] + 2.4, b[1], b[2]]], &[2.0], 8, k.joint, W);
            m.spine(b, c, 7, 2.3, [0.0, 1.0, 0.2], 1.4, k.bone, k.tint);
            m.joint(NECK[2], c, |m| {
                let [x, y, z] = c;
                let ax = [0.0, 0.0, -1.0];
                m.lathe([x, y, z], ax, &[[0.1, -3.4], [3.4, -3.0], [4.8, -1.4], [5.0, 3.4], [5.6, 4.0], [5.6, 5.2]], 12, k.plate, k.coat);
                m.lathe([x, y, z], ax, &[[5.6, 5.2], [4.4, 5.0], [4.0, 4.0]], 12, "brass", OILED);
                // the glass, and what burns behind it
                m.glow = on;
                m.lathe([x, y, z], ax, &[[4.1, 4.0], [2.6, 4.9], [0.0, 5.2]], 12, if on { "lamp_warm" } else { "glass_dark" }, if on { hx(0xE8B878) } else { W });
                m.glow = false;
                for i in 0..3 {
                    m.b(x, y - 2.6 + 2.2 * i as f32, z - 5.6, 7.6, 0.5, 0.4, "steel_dark");
                }
                // its chimney, and slits under the glass, with a little light in them
                m.horn(&[[x, y + 4.2, z + 0.4], [x, y + 6.8, z + 0.6], [x, y + 7.4, z + 0.6], [x, y + 9.4, z + 0.8]], &[2.6, 2.2, 3.2, 1.6], 8, k.plate, k.coat);
                for i in 0..5 {
                    let w = -3.2 + 1.6 * i as f32;
                    if on { m.glow(x + w, y - 6.3, z - 2.8, 0.7, 1.5, 0.5, "lamp_warm", hx(0xC87030)) } else { m.b(x + w, y - 6.3, z - 2.8, 0.7, 1.5, 0.5, "cast_black") }
                }
                m.taper([x, y - 7.0, z - 0.6], [x, y - 4.2, z - 0.4], [6.6, 4.6], [8.0, 5.0], 0.0, k.plate, k.coat);
                // two doors before it, so that it can be put out
                for (i, q) in LR.into_iter().enumerate() {
                    m.joint(DOOR[i], [x + q * 5.4, y, z - 5.6], |m| {
                        m.taper([x + q * 5.4, y, z - 5.9], [x + q * 0.1, y, z - 6.2], [9.4, 0.6], [10.0, 0.6], 90.0, k.plate, k.coat);
                        m.horn(&[[x + q * 5.5, y - 4.0, z - 5.7], [x + q * 5.5, y + 4.0, z - 5.7]], &[0.7], 5, "brass", W);
                    });
                }
            });
        });
    });
}

/// How it knows how many: a counting frame, four wires of eight; and what the others before it scratched into the plate beside that.
fn count(m: &mut M, k: &Skin) {
    let [x, y, z] = FRAME.to_array();
    m.horn(&[[24.0, 23.0, 33.0], [36.0, 40.0, 26.0], [46.0, 60.0, 9.0], [x + 4.0, y - 12.0, z + 2.6], [x + 3.0, y + 2.0, z + 2.0]], &[2.6, 1.8, 1.5, 2.0, 1.6], 6, k.bone, k.tint);
    for q in LR {
        m.t(x + q * 9.4, y - 12.0, z, 1.4, 24.0, 1.8, "dark_planks", W);
        m.t(x, y + q * 11.4 - 0.7, z, 20.0, 1.4, 1.8, "dark_planks", W);
    }
    m.b(x, y - 11.0, z + 1.0, 18.0, 22.0, 0.5, k.joint);
    m.decal([[x + 8.6, y + 10.6, z + 0.7], [x + 8.6, y - 10.6, z + 0.7], [x - 8.6, y - 10.6, z + 0.7], [x - 8.6, y + 10.6, z + 0.7]], "tally", W);
    for row in 0..4 {
        let h = y + 7.8 - 5.2 * row as f32;
        m.b(x, h - 0.15, z, 18.0, 0.3, 0.3, "brushed");
        // (five wires of eight would be forty)
        let gone = [8, 8, 5, 2][row];
        for i in 0..8 {
            let at = if i < gone { x - 7.8 + 1.65 * i as f32 } else { x + 7.8 - 1.65 * (7 - i) as f32 };
            let c = if row % 2 == 0 { hx(0x8A2A20) } else { IVORY };
            if row == 2 && i == gone {
                m.joint(BEAD, [at, h, z], |m| m.t(at, h - 1.2, z, 1.35, 2.4, 2.2, "plastic", c));
            } else {
                m.t(at, h - 1.2, z, 1.35, 2.4, 2.2, "plastic", c);
            }
        }
    }
}

/// Everything it does with whoever comes down. `long` is whether it stands and looks at them for a while.
fn hanging(load: &Cargo, r: &mut Rng, long: bool) -> Vec<Beat> {
    let l = load;
    let who = l.soul && l.awake;
    if l.sort != Sort::Body {
        // small things: caught, looked at, put down
        let mut v = vec![Beat::of(CATCH, r.below(3) as u8, r.range(2.2, 2.8)), Beat::of(FETCH, r.below(3) as u8, r.range(1.8, 2.4))];
        let n = 1 + r.below(if l.soul { 3 } else { 2 }) + if long { 2 } else { 0 };
        let mut was = 9;
        for _ in 0..n {
            let a = (0..8).map(|_| r.below(4) as u8).find(|a| *a != was).unwrap_or(0);
            v.push(Beat::of(TURN, a, r.range(1.5, 2.6) * if long { 1.5 } else { 1.0 }));
            was = a;
        }
        if who && (long || r.chance(0.5)) {
            v.push(Beat::of(WAIT, if long { 3 } else { r.below(3) as u8 }, r.range(1.8, 3.2)));
        }
        v.push(Beat::of(SET, r.below(2) as u8, r.range(3.0, 3.6)).does(Does::Gives(0, 2)).at(0.86));
        v.push(Beat::of(COUNT, 1, r.range(2.6, 3.2)));
        return v;
    }
    let quick = if l.soul { 1.0 } else { 0.8 };
    let mut v = vec![Beat::of(REACH, r.below(3) as u8, r.range(2.4, 3.0) * quick), Beat::of(BRING, r.below(2) as u8, r.range(2.8, 3.5) * quick)];
    if l.soul && r.chance(if who { 0.8 } else { 0.35 }) || long {
        v.push(Beat::of(LOOK, r.below(3) as u8, r.range(1.7, 3.0)));
    }
    v.push(Beat::of(BOARD, r.below(3) as u8, r.range(1.8, 2.3) * quick));
    v.push(Beat::of(TAKE, r.below(3) as u8, r.range(1.3, 1.7)));
    // (that one will not do)
    if r.chance(0.24) {
        v.push(Beat::of(SWAP, r.below(2) as u8, r.range(1.9, 2.4)));
    }
    v.push(Beat::of(COLLAR, r.below(2) as u8, r.range(2.6, 3.1) * quick));
    let mut arms: Vec<u8> = [Seat::ArmL, Seat::ArmR].into_iter().filter(|s| l.has(*s)).map(|s| (s == Seat::ArmR) as u8).collect();
    if arms.len() == 2 && r.chance(0.5) {
        arms.swap(0, 1);
    }
    let mut last = 2;
    for (i, a) in arms.into_iter().enumerate() {
        // (and it knows whether the other one is in already)
        let a = a | if i > 0 { 2 } else { 0 };
        v.push(Beat::of(CUFF, a, r.range(1.9, 2.4) * quick * (1.0 + (l.arm - 17.0).max(0.0) / 50.0)));
        if r.chance(0.2) {
            v.push(Beat::of(AGAIN, a, r.range(1.5, 1.9)));
        }
        last = a & 1;
    }
    // once, twice
    let mut tugs = vec![2u8, last];
    if last != 2 && r.chance(0.6) {
        tugs.push(1 - last);
    }
    tugs.dedup();
    if !l.soul {
        tugs.truncate(1);
    }
    while !tugs.is_empty() {
        let a = tugs.remove(r.below(tugs.len()));
        // (it has to reach across them for one of the two)
        v.push(Beat::of(TUG, a, r.range(1.5, 1.9) * quick * if a == 0 { 1.4 } else { 1.0 }));
    }
    if long {
        // it only looks. It goes out once, and when it burns again it is nearer
        let mut what = vec![0u8, 1, 2, 3];
        let n = 3 + r.below(2);
        for _ in 0..n {
            let a = what.remove(r.below(what.len()));
            v.push(Beat::of(WAIT, a, r.range(3.4, 5.6)));
            if l.soul && r.chance(0.35) {
                v.push(Beat::of(TUG, last, r.range(1.9, 2.3)));
            }
            if what.is_empty() {
                break;
            }
        }
    } else if who && r.chance(0.4) {
        v.push(Beat::of(WAIT, r.below(3) as u8, r.range(1.3, 2.2)));
    }
    v.push(Beat::of(CARRY, r.below(2) as u8, r.range(2.5, 3.1) * quick));
    v.push(Beat::of(HANG, r.below(3) as u8, r.range(3.2, 4.0)).does(Does::Gives(0, 1)).at(0.95));
    v.push(Beat::of(COUNT, 0, r.range(3.4, 4.0)));
    v
}
fn hang_up(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    hanging(load, r, false)
}
fn and_wait(load: &Cargo, r: &mut Rng) -> Vec<Beat> {
    hanging(load, r, true)
}
fn feels(b: &Beat) -> Touch {
    let s = if b.arg & 1 == 0 { Seat::ArmL } else { Seat::ArmR };
    match b.what {
        REACH | CATCH => Touch::Taken,
        BRING | FETCH | CARRY | SET => Touch::Carried,
        LOOK | TURN | WAIT => Touch::Looked,
        BOARD | TAKE | SWAP | TUG => Touch::Held,
        COLLAR => Touch::Fitted(Seat::Torso),
        CUFF | AGAIN => Touch::Fitted(s),
        HANG => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// On the rail, and before the board: with their feet off the ground, whoever they are.
fn railed(l: &Cargo) -> Vec3 {
    RAILED + Vec3::Y * l.lift()
}
/// So far under the rail they are when they come to it: less if their feet would be on the belt.
fn dips(l: &Cargo) -> f32 {
    (railed(l).y - l.drop() - 29.0).clamp(0.0, CLEAR)
}
fn boarded(l: &Cargo) -> Vec3 {
    Vec3::new(0.0, 90.0 + l.lift(), 7.0 - (l.half.z - 0.6).min(11.0))
}
/// Held up before the lantern.
fn shown(l: &Cargo) -> Vec3 {
    Vec3::new(0.0, 110.0 + l.lift() * 0.6, -17.0 - (l.half.z - 5.0).max(0.0))
}
/// How far somebody swings who has just been let go of, in degrees: the first of it is forward.
fn swing(c: &Cue) -> f32 {
    if !c.is(HANG) { return 0.0 }
    let t = (c.k - 0.38) * c.beat.secs;
    if t <= 0.0 { return 0.0 }
    // (and there the backs of two fingers are, and it is over)
    let held = 1.0 - c.from(0.68, 0.82);
    -6.5 * (t * 4.0).sin() * (-0.35 * t).exp() * held
}
/// Where somebody is, and how far they have been turned round, as a share of once.
fn whom(c: &Cue, l: &Cargo) -> (Vec3, f32) {
    let b = c.beat;
    match b.what {
        IDLE => (HOLE, 0.0),
        // (what let them down lets go, and it has them)
        REACH => (HOLE - Vec3::Y * 1.6 * thud(((c.k - 0.80) / 0.20).max(0.0)), 0.0),
        BRING => {
            let (k, t) = (c.from(0.04, 0.92), c.from(0.16, 1.0));
            let from = HOLE - Vec3::Y * 1.6;
            (from.lerp(shown(l), k), 0.5 * t)
        }
        LOOK => (shown(l) + Vec3::new(1.2 * c.sway(0.13, 0.0), 0.8 * c.sway(0.17, 0.2), 0.0), 0.5 + 0.07 * (c.from(0.10, 0.95) * 2.0 * PI).sin() * if b.arg == 1 { -1.0 } else { 1.0 }),
        BOARD => {
            let k = c.from(0.10, 0.64);
            let near = boarded(l) - Vec3::Z * 7.0;
            let on = thud(((c.k - 0.60) / 0.30).clamp(0.0, 1.0));
            (shown(l).lerp(near, k) + Vec3::Z * 7.0 * on, 0.5 + 0.5 * c.from(0.10, 0.62))
        }
        CARRY => {
            // (off the hooks; and then low, for it has to come up round the rail from below)
            let (a, b) = (boarded(l), railed(l) - Vec3::Y * dips(l));
            let k = c.from(0.24, 0.96);
            (Vec3::new(0.0, a.y + 3.0 * c.over(0.10, 0.34, 0.45, 0.80) + (b.y - a.y) * c.from(0.45, 0.95), a.z + (b.z - a.z) * k), 1.0)
        }
        // up; and it shuts round the rail; and they hang
        HANG => (railed(l) + Vec3::Y * (0.9 * (1.0 - thud(((c.k - 0.18) / 0.10).clamp(0.0, 1.0))) - (0.9 + dips(l)) * (1.0 - c.from(0.0, 0.13))), 1.0),
        COUNT => (railed(l), 1.0),
        TUG => {
            // it pulls, and they come along as far as the hooks let them
            let t = c.over(0.38, 0.46, 0.51, 0.58) + 0.8 * c.over(0.62, 0.69, 0.74, 0.82);
            let d = match b.arg { 0 => Vec3::new(-1.3, 0.3, -0.8), 1 => Vec3::new(1.3, 0.3, -0.8), _ => Vec3::new(0.0, 1.7, -0.3) };
            (boarded(l) + d * t, 1.0)
        }
        _ => (boarded(l), 1.0),
    }
}
/// The same, as a place: on the rail they swing about the wheel they hang on.
fn placed(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let (at, turn) = whom(c, l);
    let q = Quat::from_rotation_y(turn * 2.0 * PI);
    let a = swing(c);
    if a == 0.0 {
        return (at, q);
    }
    let (s, over) = (Quat::from_rotation_x(a.to_radians()), Vec3::new(at.x, RAIL + l.lift(), at.z));
    (over + s * (at - over), s * q)
}
/// Where a small thing is, and how it lies in the hand.
fn small(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let b = c.beat;
    let head = l.sort == Sort::Head;
    // so far the palm is under the middle of it, when it lies in it
    let rest = Quat::from_rotation_z(if l.sort == Sort::Limb { 0.5 * PI } else { 0.0 });
    let up = Vec3::new(4.0, 112.0, -12.0);
    let turned = |a: u8, k: f32| -> Quat {
        let w = (k * 2.0 * PI).sin();
        match a { 0 => Quat::from_rotation_y(0.9 * w), 1 => Quat::from_rotation_y(-0.9 * w) * Quat::from_rotation_z(0.12 * w), 2 => Quat::from_rotation_x(0.42 * hump(k)), _ => Quat::from_rotation_y(2.0 * PI * ease(k)) }
    };
    // (it is shown to the lantern: a head with its face to it)
    let face = if head { Quat::from_rotation_y(PI) } else { Quat::IDENTITY };
    match b.what {
        IDLE => (HOLE, Quat::IDENTITY),
        CATCH => (HOLE - Vec3::Y * 1.4 * thud(((c.k - 0.80) / 0.20).max(0.0)), Quat::IDENTITY),
        FETCH => { let k = c.from(0.02, 1.0); ((HOLE - Vec3::Y * 1.4).lerp(up, k), Quat::IDENTITY.slerp(face * rest, c.from(0.04, 0.8))) }
        TURN => (up + Vec3::new(1.0 * c.sway(0.2, 0.0), 1.5 * hump(c.k), 0.0), face * turned(b.arg, c.from(0.05, 0.95)) * rest),
        WAIT => (up + Vec3::Y * 1.0 * c.sway(0.2, 0.0), face * rest),
        SET => {
            let k = c.from(0.0, 0.58);
            let to = set_down(l) + Vec3::Y * (4.6 * (1.0 - c.from(0.66, 0.84)));
            // round by the side of it, and not through the board
            (up.lerp(to, k) + Vec3::new(8.0, 0.0, -14.0) * hump(k), (face * rest).slerp(rest, c.from(0.06, 0.55)))
        }
        _ => (set_down(l), rest),
    }
}
fn set_down(l: &Cargo) -> Vec3 {
    match l.sort { Sort::Head => BELT, Sort::Limb => BELT.with_y(26.0 + l.half.x.min(4.2)), _ => BELT.with_y((26.0 + l.half.y).min(30.4)) }
}
/// So far under the middle of something small the palm is that it lies in.
fn under(l: &Cargo) -> f32 {
    match l.sort { Sort::Head => 1.4, Sort::Limb => l.half.x.max(2.0) + 0.8, _ => l.half.y + 0.8 }
}

/// A hand: where the middle of the palm is, which way the fingers go, which way the gap between two of them looks; and where the tips of them are,
/// out from the middle and along.
#[derive(Clone, Copy)]
struct Hand {
    at: Vec3,
    way: Vec3,
    gap: Vec3,
    tips: [f32; 2],
}
impl Hand {
    fn new(at: Vec3, way: [f32; 3], gap: [f32; 3], tips: [f32; 2]) -> Hand {
        Hand { at, way: Vec3::from(way).normalize_or(Vec3::NEG_Y), gap: Vec3::from(gap).normalize_or(Vec3::NEG_Z), tips }
    }
    /// The same, said from where the tips of the fingers meet.
    fn pinch(at: Vec3, way: [f32; 3], gap: [f32; 3], open: f32) -> Hand {
        let h = Hand::new(at, way, gap, [open, 18.6]);
        Hand { at: at - h.way * 18.6, ..h }
    }
    fn to(self, o: Hand, k: f32) -> Hand {
        if k <= 0.0 { return self }
        // (it turns over on its way, all of a piece)
        let q = self.turn().slerp(o.turn(), k.min(1.0));
        Hand { at: self.at.lerp(o.at, k), way: q * Vec3::NEG_Y, gap: q * Vec3::NEG_Z, tips: [0, 1].map(|i| self.tips[i] + (o.tips[i] - self.tips[i]) * k) }
    }
    fn by(self, d: Vec3) -> Hand {
        Hand { at: self.at + d, ..self }
    }
    fn open(self, r: f32) -> Hand {
        Hand { tips: [r, self.tips[1]], ..self }
    }
    /// The same, with other fingers: there are five of them, and nobody can tell them apart.
    fn round(self, n: u8) -> Hand {
        Hand { gap: Quat::from_axis_angle(self.way, TAU / FINGERS as f32 * n as f32) * self.gap, ..self }
    }
    fn turn(&self) -> Quat {
        both(Vec3::NEG_Y, Vec3::NEG_Z, self.way, self.gap)
    }
}
/// The middle of the palm from the wrist, as both are drawn; and where the two jaws of the other meet.
const PALM: Vec3 = Vec3::new(0.0, -3.0, 0.0);
const BITE: Vec3 = Vec3::new(0.0, -11.4, 0.0);

/// Round a head from above. 0: the fingers are spread flat over the crown of it .. a half: down on every side .. 1: and hooked in under the jaw.
fn crowned(l: &Cargo, at: Vec3, turn: Quat, shut: f32) -> Hand {
    let h = if l.has(Seat::Head) { l.head[0] } else { 3.0 };
    let (flat, wide, jaw) = ([21.0, 2.0], [l.head[1] * 0.5 + 9.5, h + 6.2], [3.1, h + 5.4]);
    let (a, b, k) = if shut < 0.5 { (flat, wide, shut * 2.0) } else { (wide, jaw, shut * 2.0 - 1.0) };
    Hand { at: at + Vec3::Y * (h + 5.0), way: Vec3::NEG_Y, gap: turn * Vec3::NEG_Z, tips: [0, 1].map(|i| a[i] + (b[i] - a[i]) * k) }
}
/// Under something small, with the fingers up round it.
fn bowl(l: &Cargo, at: Vec3, turn: Quat, shut: f32) -> Hand {
    let (wide, high) = match l.sort { Sort::Head => (l.head[1] * 0.5 + 0.9, l.head[0] * 0.72), Sort::Limb => (l.half.z.max(l.half.x) + 1.0, 9.0), _ => (l.half.x.max(l.half.z) * 0.9 + 1.0, l.half.y * 1.5) };
    Hand { at: at - Vec3::Y * under(l), way: Vec3::Y, gap: turn * Vec3::NEG_Z, tips: [wide + 5.0 * (1.0 - shut), high.clamp(6.0, 13.0) + 2.0 * (1.0 - shut)] }
}

/// Where the wrists of somebody are in the yoke, as they have it; and where they hang when nothing holds them.
fn cuffed(l: &Cargo, side: f32) -> Vec3 {
    // (up beside the ears: exactly as they will have it on the rail)
    let out = (l.shoulder[0] + 0.24 * l.arm).max(l.head[1] * 0.5 + 4.4);
    Vec3::new(side * out, (0.42 * l.head[0]).min(l.arm * 0.72 - l.shoulder[1]).max(1.0), 2.2 + 0.04 * l.arm)
}
/// How much of its spine there is room for: whoever is long hangs higher, and the rail does not.
fn drawn_in(l: &Cargo) -> f32 {
    1.0 - l.lift() / 36.0
}
fn hangs(l: &Cargo, side: f32) -> Vec3 {
    Vec3::new(side * (l.shoulder[0] + 0.15 * l.arm), -l.shoulder[1] - 0.95 * l.arm, -0.09 * l.arm)
}
/// On its way from the one to the other: out before them, and up, and back.
fn lifting(l: &Cargo, side: f32, k: f32) -> Vec3 {
    let (a, c) = (hangs(l, side), cuffed(l, side));
    let b = Vec3::new(side * (l.shoulder[0] + 0.40 * l.arm).max(12.0), -l.shoulder[1] - 0.05 * l.arm, -0.85 * l.arm);
    a.lerp(b, k).lerp(b.lerp(c, k), k)
}
/// How far that arm has been brought up, and whether the cuff is shut on it.
fn cuffs(c: &Cue, l: &Cargo, side: usize) -> (f32, f32) {
    let b = c.beat;
    let mine = (b.arg & 1) as usize == side;
    let there = l.has(if side == 0 { Seat::ArmL } else { Seat::ArmR });
    match b.what {
        CUFF if mine => (c.from(0.30, 0.72), thud(((c.k - 0.75) / 0.14).max(0.0))),
        AGAIN if mine => (1.0 - 0.22 * c.over(0.26, 0.44, 0.52, 0.70), 1.0 - c.over(0.16, 0.26, 0.74, 0.84)),
        CUFF | AGAIN if there && b.arg & 2 == 2 => (1.0, 1.0),
        TUG | WAIT | CARRY | HANG | COUNT if there => (1.0, 1.0),
        _ => (0.0, 0.0),
    }
}
/// Which side a beat about an arm is on.
fn side(b: &Beat) -> f32 {
    if b.arg & 1 == 0 { -1.0 } else { 1.0 }
}

/// The hand with the fingers, whatever else goes on.
fn handed(c: &Cue, l: &Cargo) -> Hand {
    let b = c.beat;
    let slow = |hz: f32, late: f32| c.sway(hz, late);
    // it waits with its arms up, open
    let ready = Hand::new(Vec3::new(33.0 + 2.5 * slow(0.07, 0.0), 166.0 + 3.0 * slow(0.09, 0.2), -2.0 + 2.0 * slow(0.05, 0.4)), [-0.62, 1.0, -0.05], [0.0, 0.0, -1.0], [15.5 + 2.5 * slow(0.16, 0.0), 13.5]);
    let (at, turn) = if l.sort == Sort::Body { placed(c, l) } else { small(c, l) };
    // and it rests, near them, with a finger or two on the board
    let by = Hand::new(at + Vec3::new(l.shoulder[0].max(9.0) + 20.0 + 1.5 * slow(0.1, 0.0), 2.0 + 1.5 * slow(0.13, 0.3), -9.0), [-0.30, -0.90, 0.10], [0.0, 0.3, -1.0], [5.5 + 1.2 * slow(0.21, 0.0), 15.0]);
    // (what is on their other side it reaches for round the front of them, and comes back the same way)
    let before = Hand::new(at + Vec3::new(2.0, 1.0, -l.half.z - 33.0), [-0.45, -0.35, 0.80], [-1.0, 0.2, 0.0], [5.5, 17.0]).round(1);
    // (which of the fingers it takes a wrist between: so that from one side to the other it never has to turn right over)
    let fifth = |side: f32| if side < 0.0 { 1 } else { 3 };
    match b.what {
        REACH => {
            // up past them, flat over the crown, and down round it, and shut
            let on = crowned(l, at, turn, 0.5 * c.from(0.52, 0.66) + 0.5 * c.from(0.66, 0.80));
            let over = on.by(Vec3::Y * 7.0);
            let side = Hand::new(at + Vec3::new(l.half.x + 24.0, 10.0, -6.0), [-0.8, 0.5, 0.1], [0.0, -0.5, -1.0], [16.0, 12.0]);
            ready.to(side, c.from(0.0, 0.30)).to(over, c.from(0.22, 0.52)).to(on, c.from(0.46, 0.60))
        }
        BRING | LOOK => crowned(l, at, turn, 1.0),
        BOARD => crowned(l, at, turn, 1.0),
        TAKE | SWAP => crowned(l, at, turn, 1.0),
        // (it holds them by the head until the ring has shut)
        COLLAR => { let on = crowned(l, at, turn, 1.0 - 0.5 * c.from(0.74, 0.81) - 0.5 * c.from(0.80, 0.88)); on.to(on.by(Vec3::new(12.0, 2.0, -22.0)), c.from(0.85, 1.0)) }
        CUFF => {
            let side = side(&b);
            let (k, _) = cuffs(c, l, (b.arg & 1) as usize);
            let wrist = at + lifting(l, side, k);
            // (from outside, or it has a knuckle in their eye)
            let way = [-side * (0.25 + 0.35 * k), -0.55 + 0.35 * k, 0.72];
            let on = Hand::pinch(wrist, way, [side, 0.2, 0.0], 1.5).round(fifth(side));
            // up into it, and shut, and it is held there until that is so
            let near = if side < 0.0 { by.to(before, c.from(0.0, 0.16)) } else { by };
            near.to(on.by(-on.way * 7.0), c.from(if side < 0.0 { 0.10 } else { 0.0 }, 0.26)).to(on, c.from(0.20, 0.29)).to(if side < 0.0 { before } else { on.by(-on.way * 8.0) }, c.from(0.88, 1.0)).open(1.5 + 3.0 * (1.0 - c.from(0.23, 0.30)) + 3.0 * c.from(0.93, 1.0))
        }
        AGAIN => {
            let side = side(&b);
            let (k, _) = cuffs(c, l, (b.arg & 1) as usize);
            let wrist = at + lifting(l, side, k);
            let on = Hand::pinch(wrist, [-side * 0.60, -0.20, 0.72], [side, 0.2, 0.0], 1.5 + 2.0 * (1.0 - c.over(0.08, 0.16, 0.82, 0.94))).round(fifth(side));
            let (near, far) = if side < 0.0 { (before, before) } else { (on.by(-on.way * 8.0), on.by(-on.way * 8.0)) };
            by.to(near, c.from(0.0, 0.10)).to(on, c.from(0.07, 0.19)).to(far, c.from(0.84, 1.0))
        }
        TUG if b.arg < 2 => {
            let side = if b.arg == 0 { -1.0 } else { 1.0 };
            let on = Hand::pinch(at + cuffed(l, side) + Vec3::new(side * 0.8, 0.0, -0.6), [-side * 0.66, -0.22, 0.70], [side, 0.2, 0.0], 1.7 + 2.0 * (1.0 - c.over(0.24, 0.34, 0.82, 0.90))).round(fifth(side));
            let near = if side < 0.0 { before } else { on.by(-on.way * 8.0) };
            by.to(near, c.from(0.0, 0.22)).to(on, c.from(0.16, 0.36)).to(near, c.from(0.82, 1.0))
        }
        CARRY => {
            // it goes along, a hand at their side
            let hip = Hand::pinch(at + Vec3::new(l.half.x.min(13.0) + 2.0, -l.hip[1] * 0.8, 2.0), [-0.55, -0.10, -0.55], [0.0, 1.0, 0.0], 4.0);
            by.to(hip, c.from(0.0, 0.26))
        }
        HANG => {
            let hip = Hand::pinch(at + Vec3::new(l.half.x.min(13.0) + 2.0, -l.hip[1] * 0.8, 2.0), [-0.55, -0.10, -0.55], [0.0, 1.0, 0.0], 4.0);
            let off = Hand::new(railed(l) + Vec3::new(26.0, -14.0, 24.0), [-0.35, -0.30, -0.80], [0.0, 1.0, 0.0], [5.0, 17.0]);
            // two fingers on their back, and they hang still
            let still = Hand::pinch(at + Vec3::new(2.4, -l.hip[1] * 0.55, l.half.z.min(9.0) + 0.6), [-0.20, -0.25, -0.95], [0.0, 1.0, 0.0], 2.6);
            hip.to(off, c.from(0.24, 0.42)).to(still, c.from(0.52, 0.71)).to(off, c.from(0.87, 1.0))
        }
        COUNT => {
            let off = if l.sort == Sort::Body { Hand::new(railed(l) + Vec3::new(26.0, -14.0, 24.0), [-0.35, -0.30, -0.80], [0.0, 1.0, 0.0], [5.0, 17.0]) } else { Hand::new(BELT + Vec3::new(0.0, -0.6, 22.0), [0.0, 1.0, -0.25], [0.0, 0.0, -1.0], [10.0, 12.0]) };
            // one bead
            let (a, z) = if b.arg == 1 { (0.24, 0.70) } else { (0.14, 0.42) };
            let slid = -7.0 * c.from(a + 0.12, a + 0.20);
            let on = Hand::pinch(FRAME + Vec3::new(1.2 + slid, -2.6, -1.6), [0.10, 0.10, 0.95], [0.0, 1.0, 0.0], 1.6);
            off.to(on.by(Vec3::Z * -7.0), c.from(0.0, a)).to(on, c.from(a, a + 0.10)).to(on.by(Vec3::Z * -8.0), c.from(a + 0.22, a + 0.32)).to(ready, c.from(z, 0.98))
        }
        CATCH => {
            let on = bowl(l, if l.sort == Sort::Limb { at - Vec3::Y * (l.half.y - l.half.x) } else { at }, turn, c.from(0.60, 0.80));
            ready.to(on.by(Vec3::new(1.0, -16.0, 0.0)), c.from(0.0, 0.40)).to(on, c.from(0.34, 0.66))
        }
        FETCH if l.sort == Sort::Limb => { let k = c.from(0.04, 0.5); bowl(l, at - Vec3::Y * (l.half.y - l.half.x) * (1.0 - k), Quat::IDENTITY, 1.0) }
        FETCH => bowl(l, at, turn, 1.0),
        TURN => { let h = bowl(l, at, turn, 1.0); Hand { gap: (turn * Vec3::NEG_Z * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::Z), ..h } }
        WAIT if l.sort != Sort::Body => bowl(l, at, turn, 1.0),
        SET => {
            // it lets the hand slip out from under
            let on = bowl(l, at, turn, 1.0 - c.from(0.60, 0.74));
            let flat = Hand { gap: Vec3::new(0.0, 0.0, -1.0), way: Vec3::new(0.0, 1.0, -0.25).normalize(), ..on };
            let out = c.from(0.64, 0.90);
            on.to(flat, c.from(0.30, 0.60)).by(Vec3::new(0.0, 1.0, 22.0) * out)
        }
        IDLE => ready,
        _ => by,
    }
}
/// The yoke: where the neck is that belongs in it, how far the ring is shut; and how much of one there is.
fn fitted(c: &Cue, l: &Cargo) -> (Vec3, f32, f32) {
    let b = c.beat;
    // it comes down off the siding, and is held at the ready, beside them
    let wait = Vec3::new(-31.0, 80.0, -6.0) + Vec3::new(0.0, 0.6 * c.sway(0.3, 0.0), 0.0);
    let off = |down: f32, k: f32| (FIRST - Vec3::Y * CLEAR * down).lerp(wait, k);
    let (at, _) = whom(c, l);
    match b.what {
        TAKE => (off(c.from(0.46, 0.60), c.from(0.58, 1.0)), 0.0, 1.0),
        SWAP => {
            // back with that one, and the next; and they all look the same
            (off(1.0 - c.from(0.22, 0.31) + c.from(0.65, 0.75), 1.0 - c.from(0.0, 0.23) + c.from(0.73, 1.0)), 0.0, 1.0)
        }
        COLLAR => {
            // back, past their ear, round behind them; there it unfolds its arms; and forward
            let neck = boarded(l);
            let over = Vec3::new(-l.half.x - 11.0, neck.y + 15.0, 18.0);
            let behind = Vec3::new(0.0, neck.y, 15.0);
            let k = c.from(0.0, 0.60);
            let p = wait.lerp(over, k).lerp(over.lerp(behind, k), k);
            (p.lerp(neck, c.from(0.52, 0.66)), thud(((c.k - 0.66) / 0.16).max(0.0)), 1.0)
        }
        CUFF | AGAIN | TUG | WAIT if l.sort == Sort::Body => (at, 1.0, 1.0),
        // (from then on it is the one on the rail, and not this)
        HANG => (at, 1.0, 1.0 - ((c.k - b.when) / 0.04).clamp(0.0, 1.0)),
        CARRY => (at, 1.0, 1.0),
        // a new one, out of the basket
        COUNT if b.arg == 0 => {
            let from = at.lerp(BASKET + Vec3::new(3.0, -8.0, 0.0), c.from(0.0, 0.34));
            let k = c.from(0.50, 0.82);
            let (mid, to) = (Vec3::new(-27.0, 56.0, -30.0), FIRST - Vec3::Y * CLEAR);
            (from.lerp(mid, k).lerp(mid.lerp(to, k), k) + Vec3::Y * CLEAR * c.from(0.81, 0.90), 0.0, c.from(0.36, 0.50))
        }
        _ => (FIRST, 0.0, 1.0),
    }
}
/// How far the cheeks are open of what it runs by.
fn cheeks(c: &Cue, l: &Cargo) -> f32 {
    let shut = |a: f32| thud(((c.k - a) / 0.05).clamp(0.0, 1.0));
    match c.beat.what {
        TAKE => c.from(0.40, 0.47),
        SWAP => 1.0 - shut(0.31) + c.from(0.59, 0.65),
        COLLAR | CUFF | AGAIN | TUG | CARRY => 1.0,
        WAIT if l.sort == Sort::Body => 1.0,
        HANG => 1.0 - shut(0.13),
        COUNT if c.beat.arg == 0 => 1.0 - shut(0.90),
        _ => 0.0,
    }
}
/// What the other arm does: where its jaws meet, which way it comes, and how far it is open. (The jaws close from side to side.)
fn gripped(c: &Cue, l: &Cargo) -> Hand {
    let b = c.beat;
    let ready = Hand::new(Vec3::new(-30.0 + 2.0 * c.sway(0.08, 0.5), 176.0 + 3.0 * c.sway(0.075, 0.1), -4.0), [0.55, 1.0, -0.05], [0.0, 0.0, -1.0], [5.0 + 1.0 * c.sway(0.19, 0.2), 0.0]);
    let (at, _, _) = fitted(c, l);
    let (_, turn) = placed(c, l);
    // by the spine of it, high up
    let there = |s: f32| { let p = along(0.52); Vec3::new(p.x, LOW + (p.y - LOW) * s, p.z) };
    let s = if l.sort == Sort::Body && !matches!(b.what, TAKE | SWAP | COLLAR | COUNT) { drawn_in(l) } else if b.what == COLLAR { 1.0 - (1.0 - drawn_in(l)) * c.from(0.66, 0.90) } else { 1.0 };
    let shank = |open: f32| Hand::new(at + turn * there(s), [0.42, -0.46, -0.78], [0.2, 0.8, -0.4], [open, 0.0]);
    let on = shank(1.3);
    // (it lies in wait, over the row)
    let near = Hand::new(FIRST + Vec3::new(13.0, 28.0, 9.0) + Vec3::Y * 1.4 * c.sway(0.11, 0.0), [-0.5, -0.55, -0.6], [0.3, 1.0, -0.3], [4.6, 0.0]);
    match b.what {
        // it is up there too, and does not get in the way; a hand under an elbow, more or less
        REACH if l.sort == Sort::Body => ready.to(Hand::new(HOLE + Vec3::new(-20.0, -12.0, -4.0), [0.85, 0.4, 0.1], [0.0, 0.3, -1.0], [4.0, 0.0]), c.from(0.1, 0.6)),
        BRING => Hand::new(whom(c, l).0 + Vec3::new(-20.0, -12.0, -4.0), [0.85, 0.4, 0.1], [0.0, 0.3, -1.0], [4.0, 0.0]).to(near, c.from(0.35, 1.0)),
        LOOK | BOARD => near,
        TAKE => near.to(shank(4.6).by(Vec3::Z * 7.0), c.from(0.0, 0.26)).to(shank(4.6 - 3.3 * c.from(0.32, 0.42)), c.from(0.22, 0.38)),
        SWAP => { let let_go = c.over(0.38, 0.44, 0.52, 0.60); shank(1.3 + 3.3 * let_go).by(Vec3::Z * 5.0 * let_go) }
        COLLAR | CUFF | AGAIN | TUG | CARRY => on,
        WAIT if l.sort == Sort::Body => on,
        HANG => shank(1.3 + 3.5 * c.from(0.27, 0.36)).to(shank(4.8).by(Vec3::new(-6.0, 5.0, 14.0)), c.from(0.32, 0.48)).to(near, c.from(0.58, 1.0)),
        COUNT if b.arg == 0 => {
            // down into the basket, and up with one
            let dip = Hand::new(BASKET + Vec3::new(3.0, 11.0, 4.0), [0.05, -1.0, -0.15], [0.0, 0.2, -1.0], [4.6 - 3.3 * c.from(0.38, 0.46), 0.0]);
            near.to(dip.by(Vec3::Y * 14.0), c.from(0.0, 0.26)).to(dip, c.from(0.24, 0.36)).to(shank(1.3 + 3.3 * c.from(0.95, 0.99)), c.from(0.46, 0.66))
        }
        CATCH | FETCH | TURN | WAIT | SET | COUNT => ready.to(near, if b.what == CATCH { c.from(0.0, 0.6) } else if b.what == COUNT { 1.0 - c.from(0.4, 1.0) } else { 1.0 }),
        _ => ready,
    }
}
/// How high it has climbed, and which way it has turned at the waist, degrees.
fn climbed(c: &Cue, l: &Cargo) -> (f32, f32) {
    let b = c.beat;
    let breath = 1.2 * c.sway(0.12, 0.0);
    let top = 146.0;
    let work = 126.0 + 0.5 * l.lift();
    match b.what {
        IDLE => (top - 6.0 + 2.0 * c.sway(0.05, 0.0), 5.0 * c.sway(0.037, 0.0)),
        REACH | CATCH => (top - 6.0 + 9.0 * c.from(0.0, 0.5), -8.0 * c.from(0.1, 0.6)),
        BRING | FETCH => (top + 3.0 + (work + 2.0 - top - 3.0) * c.from(0.06, 0.94), -8.0 * (1.0 - c.k)),
        LOOK | TURN => (work + 2.0 + breath, 6.0 * c.sway(0.11, 0.0)),
        TAKE | SWAP => (work + 1.0 + breath, 14.0 * hump(c.k)),
        // (round behind them with it: it makes itself tall)
        COLLAR => (work + 15.0 * c.over(0.0, 0.26, 0.70, 1.0) + breath, 0.0),
        CUFF | AGAIN => (work - 4.0 + breath, if b.arg & 1 == 0 { -13.0 } else { 7.0 } * hump(c.k)),
        CARRY => (work + (112.0 + l.lift() - work) * c.from(0.2, 0.9), 0.0),
        HANG => (112.0 + l.lift(), -9.0 * c.from(0.4, 0.7)),
        // (it is a long way: that shoulder forward)
        SET => (work + 2.0 + (LOWEST - work - 2.0) * c.from(0.0, 0.54), 14.0 * c.from(0.1, 0.5)),
        COUNT if b.arg == 1 => (LOWEST + (top - 6.0 - LOWEST) * c.from(0.3, 1.0), 14.0 * (1.0 - c.from(0.0, 0.3))),
        COUNT => (112.0 + l.lift() * (1.0 - c.from(0.0, 0.2)) - 34.0 * c.over(0.10, 0.36, 0.44, 0.70) + (top - 118.0) * c.from(0.72, 1.0), 16.0 * c.over(0.10, 0.36, 0.5, 0.8)),
        _ => (work + breath, 0.0),
    }
}
/// Where it holds the lantern, what that shines on, and how far the doors of it are open.
fn lit(c: &Cue, l: &Cargo) -> (Vec3, Vec3, f32) {
    let b = c.beat;
    let body = l.sort == Sort::Body;
    let (at, turn) = if body { placed(c, l) } else { small(c, l) };
    let face = at + turn * Vec3::new(0.0, l.head[0] * 0.55, -l.head[1] * 0.4);
    let high = climbed(c, l).0;
    // (forward of where they come down, and lower than their feet will be)
    let rest = Vec3::new(-7.0 + 5.0 * c.sway(0.05, 0.0), high + 1.0 + 2.0 * c.sway(0.08, 0.3), -25.0);
    let up = Vec3::new(4.0 * c.sway(0.04, 0.0), 222.0, -4.0);
    let aside = Vec3::new(-l.half.x - 17.0, high + 16.0, -17.0);
    match b.what {
        IDLE => {
            // it looks up at the hole; and round, if there is somebody; and up again, for it has work
            let near = c.eye.map_or(0.0, |e| 1.0 - ease((((e * Vec3::new(1.0, 0.0, 1.0)).length() - 100.0) / 70.0).clamp(0.0, 1.0)));
            let turn = (near * (0.55 + 0.6 * c.sway(0.06, 0.1))).clamp(0.0, 1.0);
            (rest, up.lerp(c.eye.unwrap_or(up), ease(turn)), 0.55 + 0.45 * turn)
        }
        REACH | CATCH => (rest.lerp(aside, c.from(0.0, 0.5)), up.lerp(face, c.from(0.1, 0.5)), 0.6 + 0.4 * c.from(0.2, 0.5)),
        BRING | FETCH => {
            // (round behind them, and then in: they are turned to it)
            let to = looks_from(l, at);
            (Vec3::new(aside.x + (to.x - aside.x) * c.from(0.55, 0.98), aside.y + (to.y - aside.y) * c.from(0.1, 0.95), aside.z + (to.z - aside.z) * c.from(0.08, 0.60)), face, 1.0)
        }
        LOOK | TURN => (looks_from(l, at) + Vec3::new(5.0 * c.sway(0.21, b.arg as f32 * 0.3), 3.0 * c.sway(0.17, 0.4), -3.5 * hump(c.k)), face, 1.0),
        // (up, and over to the other side of them)
        BOARD => { let k = c.from(0.0, 0.72); (looks_from(l, shown(l)).lerp(boarded(l) + Vec3::new(17.0, 25.0, -13.0), k) + Vec3::new(12.0, 18.0, 0.0) * hump(k), face, 0.8) }
        TAKE | SWAP => (at + Vec3::new(4.0, 29.0, -14.0), FIRST.lerp(face, c.from(0.7, 1.0)) + Vec3::Y * 10.0, 0.8),
        COLLAR => (at + Vec3::new(17.0, 25.0, -13.0), at, 0.9),
        CUFF | AGAIN => { let s = side(&b); (at + Vec3::new(-s * 4.0, 27.0, -17.0), at + lifting(l, s, cuffs(c, l, (b.arg & 1) as usize).0), 0.9) }
        TUG => (at + Vec3::new(10.0, 25.0, -20.0), at.lerp(face, c.from(0.7, 0.95)), 0.9),
        WAIT => {
            let near = face + turn * Vec3::new(3.0, 1.0, -20.0);
            let from = if body { at + Vec3::new(10.0, 25.0, -20.0) } else { looks_from(l, at) };
            match b.arg {
                // from one side, and slowly round to the other
                0 => { let a = 1.1 * (c.from(0.05, 0.95) * 2.0 * PI).sin(); (from.lerp(face + turn * Vec3::new(22.0 * a.sin(), 3.0, -22.0 * a.cos()), c.over(0.0, 0.2, 0.86, 1.0)), face, 1.0) }
                // down to their feet, and up again
                1 => { let k = c.over(0.12, 0.44, 0.52, 0.86); (from + Vec3::new(0.0, -20.0 * k, -4.0 * k), face - Vec3::Y * k * l.drop().min(60.0), 1.0) }
                // close to, and quite still
                2 => (from.lerp(near, c.over(0.05, 0.4, 0.88, 1.0)), face, 1.0),
                // out; and when it burns again it is there
                _ => { let k = c.from(0.36, 0.44); (from.lerp(near + turn * Vec3::Z * 3.0, k * (1.0 - c.from(0.86, 1.0))), face, 1.0 - c.over(0.10, 0.17, 0.60, 0.68)) }
            }
        }
        CARRY => (at + Vec3::new(8.0, 34.0, 12.0 + 6.0 * c.k), at + Vec3::Y * 10.0, 0.9),
        // it steps back, and has a look at it
        HANG => { let k = c.from(0.3, 0.8); (at + Vec3::new(8.0 + 6.0 * k, 34.0 - 8.0 * k, 18.0 + 14.0 * k), at + Vec3::new(0.0, 10.0 - 26.0 * hump((c.k - 0.5) / 0.4), 0.0), 1.0) }
        // (one look at the beads; what the other arm does it need not look at)
        COUNT => { let k = c.from(0.36, 0.9); ((FRAME + Vec3::new(-12.0, 26.0, -12.0)).with_y((high + 14.0).max(FRAME.y + 24.0)).lerp(rest, k), FRAME.lerp(up, k), 0.8) }
        SET => (at + Vec3::new(-14.0, 28.0, 22.0), at + Vec3::Y * 3.0, 0.9),
        _ => (rest, up, 0.7),
    }
}
/// So far off it looks at what it is shown.
fn looks_from(l: &Cargo, at: Vec3) -> Vec3 {
    at + Vec3::new(0.0, l.head[0] * 0.55 + 4.0, 25.0)
}

/// The two angles a finger is bent by, from how it is drawn, so that its tip is so far out and so far along.
fn bent(tip: [f32; 2]) -> [f32; 2] {
    let [r, k, t] = FINGER.map(Vec2::from);
    let (l1, l2) = ((k - r).length(), (t - k).length());
    let d = Vec2::from(tip) - r;
    let l = d.length().clamp((l1 - l2).abs() + 0.3, l1 + l2 - 0.1);
    let angle = |v: Vec2| v.x.atan2(v.y);
    let a = angle(d) + ((l1 * l1 + l * l - l2 * l2) / (2.0 * l1 * l)).clamp(-1.0, 1.0).acos();
    let knuckle = r + Vec2::new(a.sin(), a.cos()) * l1;
    let e = r + d.normalize_or(Vec2::Y) * l - knuckle;
    let (a0, b0) = (angle(k - r), angle(t - k));
    let (a, b) = (a - a0, angle(e) - b0);
    [a.to_degrees(), (b - a).to_degrees()]
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo { soul: false, awake: false, fear: 0.0, ..Cargo::somebody() });
    let b = c.beat;
    // ---- up and down the mast, and round at the waist; and the stone goes the other way
    let (high, waist) = climbed(c, &l);
    j.slide(TRUNK, Vec3::Y * (high - HIGH)).turn(TRUNK, Vec3::Y, waist);
    j.slide(STONE, Vec3::Y * (HIGH - high) * 0.8);
    j.turn(WHEEL, Vec3::X, high * 13.0);
    let pant = 0.5 + 0.5 * c.sway(if b.what == IDLE { 0.19 } else { 0.5 }, 0.0);
    j.size(LUNG, Vec3::new(0.84 + 0.26 * pant, 0.94 + 0.08 * pant, 0.84 + 0.26 * pant));

    // ---- the hand. While somebody is speaking it stops where it is, and that is all
    let h = handed(c, &l);
    let turn = h.turn();
    j.reach(ARM, h.at - turn * PALM, Vec3::new(1.0, 0.2, -0.3));
    j.face(ARM[2], turn, 1.0);
    for i in 0..FINGERS {
        let (s, k) = finger(i).to_radians().sin_cos();
        // (never all five at once)
        let play = 0.5 * c.sway(0.33, i as f32 * 0.21) * if matches!(b.what, IDLE | COUNT) { 1.6 } else { 0.4 };
        let [a, e] = bent([h.tips[0].max(0.4) + play.max(-0.3), h.tips[1]]);
        // out is that way, and down is along: from the one to the other about what is square with both
        let axis = Vec3::new(k, 0.0, s);
        j.turn(NEAR + i as u8, axis, a).turn(TIPS + i as u8, axis, e);
    }

    // ---- the yoke, and what has hold of it
    let (at, ring, much) = fitted(c, &l);
    let (_, turned) = placed(c, &l);
    let worn = matches!(b.what, CUFF | AGAIN | TUG | CARRY | HANG) || b.what == WAIT && l.sort == Sort::Body;
    let hung = Quat::from_rotation_z((1.6 * c.sway(0.21, 0.0)).to_radians());
    // (in the row it swings about its wheel, a little)
    let (at, turn) = if worn { (placed(c, &l).0, turned) } else if matches!(b.what, TAKE | SWAP | COLLAR) || b.what == COUNT && b.arg == 0 { (at, Quat::IDENTITY) } else { (FIRST + Vec3::Y * 42.0 - hung * (Vec3::Y * 42.0), hung) };
    j.slide(YOKE, at - FIRST).face(YOKE, turn, 1.0).size(YOKE, Vec3::splat(much.max(0.02)));
    // (the spine draws itself together for whoever is long, and the bar comes out as far as they need)
    let fits = if worn { 1.0 } else if b.what == COLLAR { c.from(0.66, 0.90) } else { 0.0 };
    let folded = FOLD * if worn { 0.0 } else if b.what == COLLAR { 1.0 - c.from(0.32, 0.55) } else { 1.0 };
    // (as soon as it is off the siding what it runs by turns to the front)
    let across = if worn || b.what == COLLAR { 0.0 } else if matches!(b.what, TAKE | SWAP) || b.what == COUNT && b.arg == 0 { 90.0 * (1.0 - (((at - FIRST).length() - CLEAR - 1.0) / 18.0).clamp(0.0, 1.0)) } else { 90.0 };
    j.slide(RUNS, Vec3::NEG_Y * l.lift() * fits).turn(RUNS, Vec3::Y, across);
    j.size(SPINE, Vec3::new(1.0, 1.0 - (1.0 - drawn_in(&l)) * fits, 1.0));
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(RING[i], Vec3::Y, -q * 74.0 * (1.0 - ring));
        j.slide(BAR[i], (cuffed(&l, q) - Vec3::new(q * CUFFED.x, CUFFED.y, CUFFED.z)) * fits).turn(BAR[i], Vec3::Z, -q * folded);
        j.turn(SHUT[i], Vec3::Y, -q * 96.0 * (1.0 - if worn { cuffs(c, &l, i).1 } else { 0.0 }));
        j.turn(CHEEK[i], Vec3::X, q * 40.0 * cheeks(c, &l));
    }
    let g = gripped(c, &l);
    let turn = both(Vec3::NEG_Y, Vec3::NEG_Z, g.way, g.gap);
    j.reach(ARM2, g.at - turn * BITE, Vec3::new(-1.0, 0.2, -0.3));
    j.face(ARM2[2], turn, 1.0);
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(JAW[i], Vec3::Z, q * ((g.tips[0] - 1.3) / 8.0).clamp(0.0, 0.8).asin().to_degrees());
    }
    // the rest of the row knocks against each other when one is taken or put back
    let knock = match b.what { TAKE => c.over(0.40, 0.46, 0.5, 1.0), SWAP => c.over(0.30, 0.36, 0.4, 0.6) + c.over(0.60, 0.66, 0.7, 1.0), COUNT if b.arg == 0 => c.over(0.90, 0.95, 0.96, 1.0), _ => 0.0 };
    for i in 0..OTHERS {
        let late = i as f32 * 0.13;
        j.turn(ROW + i as u8, Vec3::Z, 1.8 * c.sway(0.19, late) + 5.0 * knock * (c.t * 9.0 + late * 9.0).sin()).turn(ROW + i as u8, Vec3::X, 3.0 * knock * (c.t * 7.0 - late * 11.0).cos());
    }
    j.turn(JACKET, Vec3::X, 1.6 * c.sway(0.11, 0.0) + 2.5 * knock * (c.t * 6.0).sin()).turn(JACKET, Vec3::Y, 5.0 * c.sway(0.05, 0.2));

    // ---- the hooks at the board
    let open = match b.what { BOARD => 1.0 - thud(((c.k - 0.74) / 0.24).max(0.0)), TAKE | SWAP | COLLAR | CUFF | AGAIN | TUG => 0.0, WAIT if l.sort == Sort::Body => 0.0, CARRY => c.from(0.0, 0.14), _ => 1.0 };
    // (how far they have to be open for whoever is behind them)
    let wide = ((l.half.x - 9.0) * 2.6).clamp(-4.0, 34.0) + 0.6 * c.sway(0.3, 0.0);
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(HIP[i], Vec3::Y, -q * (wide + (96.0 - wide) * open));
    }
    let bead = if b.what == COUNT { let a = if b.arg == 1 { 0.24 } else { 0.14 }; c.over(a + 0.12, a + 0.20, 0.90, 1.0) } else { 0.0 };
    j.slide(BEAD, Vec3::X * -3.0 * bead);

    // ---- the lantern
    let (from, to, doors) = lit(c, &l);
    let hush = (c.voice * 1.6).min(1.0) * if b.what == IDLE { 0.0 } else { 1.0 };
    let (at, turned) = if l.sort == Sort::Body { placed(c, &l) } else { small(c, &l) };
    let to = to.lerp(at + turned * Vec3::new(0.0, l.head[0] * 0.55, -5.0), 0.85 * hush);
    // (its neck goes round by the side of whoever is before it: that is what it is so long for)
    let by = match b.what { IDLE | REACH | CATCH => 1.0, BRING | FETCH => 1.0 - c.from(0.25, 1.0), COUNT => c.from(0.3, 0.95), _ => 0.0 };
    let (this, over, that) = (Vec3::new(0.8, 0.9, 0.3), Vec3::new(-0.2, 1.0, -0.4), Vec3::new(-1.0, 0.25, 0.25));
    j.reach(NECK, from, this.lerp(over, by).lerp(over.lerp(that, by), by));
    let d = (to - j.pivot(NECK[2])).normalize_or(Vec3::NEG_Z);
    let look = Quat::from_rotation_y((-d.x).atan2(-d.z)) * Quat::from_rotation_x(d.y.clamp(-1.0, 1.0).asin()) * Quat::from_rotation_z((19.0 * hush + 5.0 * c.sway(0.07, 0.0)).to_radians());
    j.face(NECK[2], look, 1.0);
    let blink = (c.now * 0.17 + c.die(3)).fract();
    let doors = if blink > 0.975 { 0.15 } else { doors };
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(DOOR[i], Vec3::Y, q * -118.0 * doors.clamp(0.0, 1.0));
    }
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    if hand != 0 {
        return None;
    }
    if l.sort != Sort::Body {
        let (at, turn) = small(c, &l);
        return Some(Grip::new(place(at, turn)));
    }
    let (at, turn) = placed(c, &l);
    let mut h = Held::hung();
    let b = c.beat;
    for (i, s) in [Seat::ArmL, Seat::ArmR].into_iter().enumerate().filter(|x| l.has(x.1)) {
        let (up, _) = cuffs(c, &l, i);
        if up > 0.0 || matches!(b.what, CUFF | AGAIN) && (b.arg & 1) as usize == i {
            h.at[i] = Some(lifting(&l, s.side(), up));
        }
    }
    // what hangs is behind: when they are let down, turned, and pushed about
    let round = match b.what { BRING => hump(c.from(0.16, 1.0)), BOARD => hump(c.from(0.10, 0.62)), _ => 0.0 };
    h.sway = match b.what {
        BRING | BOARD => [10.0 * round, 16.0 * round],
        CARRY => [-14.0 * hump(c.from(0.24, 0.96)), 0.0],
        HANG => [1.6 * swing(c), 1.5 * c.sway(0.5, 0.0)],
        _ => [0.0, 0.0],
    };
    h.shake = match b.what { TUG => 0.55 * (c.over(0.38, 0.44, 0.51, 0.58) + c.over(0.62, 0.68, 0.74, 0.83)), BOARD => 0.6 * c.over(0.58, 0.64, 0.70, 0.86), REACH => 0.3 * c.over(0.78, 0.84, 0.88, 1.0), _ => 0.0 };
    h.slack = match b.what { LOOK | WAIT => 0.35, _ => 0.1 };
    Some(Grip { at: place(at, turn), held: h })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    // the light of the hall, for as long as the hole is open
    let hall = match c.beat.what { REACH | CATCH => 1.0, BRING | FETCH => 1.0 - c.from(0.35, 0.62), _ => 0.0 };
    if hall > 0.02 {
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 214.0, 0.0), way: Vec3::X * 130.0, much: 1.2 * hall, hue: 0xFFF2DC });
    }
    let l = c.load.unwrap_or(Cargo::somebody());
    // and its own, if the doors are open
    let blink = (c.now * 0.17 + c.die(3)).fract() > 0.975;
    let doors = if blink { 0.15 } else { lit(c, &l).2.clamp(0.0, 1.0) };
    let lens = j.at(NECK[2]).transform_point3(Vec3::from(NECKS[2]) + Vec3::NEG_Z * 9.0);
    out.push(Fx { what: Stuff::Glow, at: lens, way: Vec3::X * 74.0, much: 0.75 * doors, hue: 0xFFB860 });
    match c.beat.what {
        BOARD if (0.60..0.80).contains(&c.k) => out.push(Fx { what: Stuff::Dust, at: boarded(&l) + Vec3::new(0.0, -14.0, 5.0), way: Vec3::new(0.0, 12.0, -20.0), much: 1.0 - (c.k - 0.60) * 5.0, hue: 0xB0A090 }),
        HANG if (0.15..0.25).contains(&c.k) => out.push(Fx { what: Stuff::Sparks, at: railed(&l) + Vec3::Y * 42.0, way: Vec3::new(0.0, 6.0, -18.0), much: 0.35, hue: 0xFFC070 }),
        _ => {}
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        REACH => &[Heard(0.02, "chain_haul", 0.4), Heard(0.10, "reach", 0.4), Heard(0.76, "clamp", 0.6), Heard(0.82, "strain", 0.4)],
        BRING => &[Heard(0.06, "ratchet", 0.5), Heard(0.40, "iris", 0.3), Heard(0.90, "chain_taut", 0.3)],
        LOOK => &[Heard(0.05, "tick", 0.3), Heard(0.50, "servo", 0.3)],
        BOARD => &[Heard(0.05, "reach", 0.5), Heard(0.62, "bump", 0.8), Heard(0.80, "clamp", 0.6)],
        TAKE => &[Heard(0.10, "reach", 0.4), Heard(0.40, "chain", 0.6), Heard(0.50, "rattle", 0.5)],
        SWAP => &[Heard(0.32, "chain", 0.6), Heard(0.60, "chain", 0.6), Heard(0.66, "rattle", 0.5)],
        COLLAR => &[Heard(0.20, "chain", 0.4), Heard(0.68, "clamp", 0.8), Heard(0.74, "ratchet", 0.5)],
        CUFF => &[Heard(0.16, "reach", 0.4), Heard(0.72, "clamp", 0.7)],
        AGAIN => &[Heard(0.16, "click", 0.5), Heard(0.76, "clamp", 0.7)],
        TUG => &[Heard(0.40, "chain_taut", 0.6), Heard(0.64, "chain_taut", 0.5)],
        WAIT => &[Heard(0.12, "click", 0.3), Heard(0.62, "click", 0.3)],
        CARRY => &[Heard(0.02, "clamp", 0.4), Heard(0.12, "chain_taut", 0.5), Heard(0.30, "reach", 0.5)],
        HANG => &[Heard(0.16, "hook_on", 0.8), Heard(0.30, "click", 0.4), Heard(0.42, "chain", 0.5), Heard(0.72, "pop", 0.2)],
        COUNT => &[Heard(0.26, "bead", 0.6), Heard(0.44, "rattle", 0.4), Heard(0.90, "hook_on", 0.4)],
        CATCH => &[Heard(0.02, "chain_haul", 0.4), Heard(0.70, "pop", 0.4)],
        FETCH => &[Heard(0.06, "ratchet", 0.5), Heard(0.45, "iris", 0.3)],
        TURN => &[Heard(0.10, "tick", 0.3), Heard(0.50, "tick", 0.3)],
        SET => &[Heard(0.05, "reach", 0.4), Heard(0.84, "drop_in", 0.4)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::HANGER,
    draw: frame,
    calls: "the hanger",
    says: "It takes whoever comes down through the ceiling, puts them in a yoke, and hangs them on the rail.",
    ways: &[
        Way { calls: "hang up", says: "Down, against the board, a ring and two cuffs, and on to the rail. It tugs at them to see that they hold.", plan: hang_up },
        Way { calls: "hang up, and wait", says: "The same, but first it holds them there for a good while, and only looks.", plan: and_wait },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("engine_breath", 0.3)),
    places: 0,
    ports: &[Port { at: [0.0, 196.0, 0.0], way: [0.0, -1.0, 0.0] }, Port { at: [0.0, 90.0, -62.0], way: [-1.0, 0.0, 0.0] }, Port { at: [36.0, 28.0, -62.0], way: [-1.0, 0.0, 0.0] }],
    solid: &[[-29.0, 0.0, 24.0, 29.0, 176.0, 55.0], [-15.0, 0.0, 3.0, 15.0, 90.0, 20.0], [-54.0, 0.0, 2.0, -27.0, 17.0, 30.0], [33.0, 56.0, -4.0, 54.0, 98.0, 8.0]],
}];
