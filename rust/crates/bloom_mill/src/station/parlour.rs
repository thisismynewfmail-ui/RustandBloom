//! The show house. A stage that turns, as theatres have them, with four rooms on it that are in no house: a doorstep with rain, a garden with a moon on a wire, a workshop, a passage with a clock and wallpaper to the edge.
//! Behind the wallpaper stand iron ribs; and the moon is the lid of a pan. Whoever has been put into a piece of furniture is tried in the room it is meant for, by the Customer (`customer.rs`), who calls nine times with nine hats,
//! hands her a pair of handcuffs, turns her down. What happens then is what she does: it is thrown when the job begins, out of how she takes things, whom she likes, and how firmly she is held (`parlour_score.rs`).
//!
//! The table stands at the gate side of it, beside the stage (it comes along the front, and turns in there: [`way_in`]). An arm of iron takes her off it and puts her into the room at the side, and with that the stage goes round by
//! a quarter. From then on she is in the room: the four of them stand there as parts of this machine (`fixture.rs`), each with a neck of its own (1 the door, 2 the garden, 3 the bench, 4 the shelf), and her head is on that one, and
//! her arm where such a one has an arm (`door.hand.0` ..). What comes by in the garden (a fox, something with too many legs, somebody's coat) is carried round on arms of iron from the post in the middle, over the scenery, and waits
//! at the back. A wheel of hats hangs over the door. The Housekeeper looks on from the other side, over the Customer's place, and writes down.

use super::cradle;
use super::customer;
use super::fixture::{self, Kind};
use super::*;
use crate::arm::{Make as Manner, Size, Tool};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{Rgba, Stuff, Weave};
use crate::rig::{Reach, Spot, Way};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "parlour",
    name: "the show house",
    sort: Sort::Station,
    room: [6.9, 5.6, 5.4],
    options: &[
        Choice { id: "step", name: "At the door", about: "It rings nine times, with nine hats. Then it is night, and somebody is at the lock.", takes: takes::BODY },
        Choice { id: "garden", name: "In the garden", about: "Dusk, a fox, nothing, and then something with too many legs. From which side?", takes: takes::BODY },
        Choice { id: "bench", name: "At the bench", about: "Good wood, bad wood, a cup, a pair of handcuffs. What she pushes back over the edge is written down.", takes: takes::BODY },
        Choice { id: "shelf", name: "On the shelf", about: "She reads out what is laid before her; and then somebody turns her down.", takes: takes::BODY },
        Choice { id: "burglar", name: "Once more", about: "As at the door; and when she thinks that it is over it comes again.", takes: takes::BODY },
    ],
    build,
    habit,
    score: super::parlour_score::score,
    view: [1.75, 0.0, 8.0, 7.6],
};

// ------------------------------------------------------------------------------------------------ where everything is

/// The middle of the stage, on its boards; and how far it is from there to its edge.
pub const STAGE: P3 = [0.80, 0.16, 0.20];
pub const R: f32 = 2.15;
/// Where the table stands: beside it, at the street.
pub const TABLE: P3 = [-2.25, 0.0, -1.45];
/// The four rooms, as they come one after another when it goes round: which of the four stands in it, what its parts are called, and where its foot is, from the middle of the stage, the room looking to -z.
pub const ROOMS: [(Kind, &str, P3); 4] = [
    (Kind::Door, "door.", [0.50, 0.98, -1.175]),
    (Kind::Garden, "garden.", [0.0, 0.0, -1.16]),
    (Kind::Bench, "bench.", [0.0, 0.0, -1.01]),
    (Kind::Shelf, "shelf.", [0.12, 1.00, -1.14]),
];
/// So far a sheet lies back that she is given to read, in degrees.
pub const SLOPE: f32 = 47.0;
/// Where the Customer waits, and how it stands.
pub const CUSTOMER: P3 = [2.86, 0.0, -1.96];
pub const YAW: f32 = 34.0;
/// The arm that carries: its foot in the roof, where its hand hangs by itself, how large that is.
pub const ROOT: P3 = [-1.55, 4.30, 0.10];
pub const HANGS: P3 = [-1.28, 2.62, -0.62];
pub const HAND: f32 = 0.36;
/// The Housekeeper's head when nothing is asked of her.
pub const PERCH: P3 = [2.42, 2.52, -1.06];
/// Her neck comes out of the ribs there.
pub const NECK: P3 = [2.86, 4.84, -0.20];
/// Where whoever calls at the door stands, from the middle of the stage, when the door is before the hall.
pub const CALLS: P3 = [0.04, 0.0, -1.70];
/// The pull of the bell there; the hole of the lock, under her hand; and the wire that somebody tries it with, by night.
pub const PULL: P3 = [0.265, 1.180, -1.040];
pub const HOLE: P3 = [0.098, 1.010, -1.012];
/// The wheel of hats: where its middle hangs while nobody calls, and how far out the hats are. It has nine places; the first is for the hat the Customer has on when it comes.
pub const HATS: P3 = [STAGE[0] + CALLS[0], 3.86, STAGE[2] + CALLS[2] - PEG];
pub const PEG: f32 = 0.36;
/// The brim of a hat hangs so far under the wheel.
pub const UNDER: f32 = 0.27;
const BRIMS: [f32; 9] = [0.142, 0.165, 0.150, 0.190, 0.128, 0.205, 0.158, 0.178, 0.132];
/// What goes by in the garden: how far out, and where each of them waits, in degrees round the post (nought is before the hall, the back is 180, and on the fire's side it is more than that). The one with the legs goes round
/// outside the others: it may come from either side.
pub const BY: [f32; 3] = [1.62, 1.96, 1.62];
pub const WAITS: [(&str, f32); 3] = [("run.fox", 148.0), ("run.beast", 180.0), ("run.coat", 212.0)];
/// The crank with which it is all turned, beside the Customer's place; the dish with four things on it, and what that stands on.
pub const CRANK: P3 = [3.10, 0.98, -1.22];
pub const DISH: P3 = [3.12, 0.92, -2.34];
/// The four things lie on the dish like that, a quarter of the way round from one to the next.
pub fn on_dish(i: usize) -> Vec3 {
    let a = (90.0 * i as f32).to_radians();
    V(a.sin() * 0.095, 0.030, -a.cos() * 0.095)
}
/// Five boards, that make a box and are made one again and again: how they lean in the rack at the end of her bench, and how they are when it is one. Measured from the foot of the bench.
pub const BOARDS: usize = 5;
pub fn racked(i: usize) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_z(-0.16) * Quat::from_rotation_y(TAU * 0.25), V(-0.610 + 0.024 * i as f32, 0.860 + 0.090, -0.040))
}
pub fn boxed(i: usize) -> Affine3A {
    let c = V(-0.270, 0.860, -0.150);
    match i {
        0 => Affine3A::from_rotation_translation(Quat::from_rotation_x(TAU * 0.25), c + V(0.0, 0.010, 0.0)),
        1 | 2 => Affine3A::from_translation(c + V(0.0, 0.090, if i == 1 { 0.064 } else { -0.064 })),
        _ => Affine3A::from_rotation_translation(Quat::from_rotation_y(TAU * 0.25), c + V(if i == 3 { -0.100 } else { 0.100 }, 0.090, 0.0)),
    }
}

/// The way of the table, for whoever lays the rail: along the front, and in at the far end; and out again.
pub fn way_in() -> [P3; 3] {
    let over = cradle::way_in(TABLE)[2];
    [cradle::GATE, [over[0], over[1], cradle::GATE[2]], over]
}
pub fn way_out() -> [P3; 3] {
    let over = cradle::way_out(TABLE)[0];
    [over, [over[0], over[1], cradle::AWAY[2]], cradle::AWAY]
}

/// How far the stage has gone round when that room is before the hall, in degrees.
pub fn front(i: usize) -> f32 {
    -90.0 * i as f32
}
/// A place in a room, in the machine's own, when that room is before the hall.
pub fn at(p: Vec3) -> Vec3 {
    Vec3::from(STAGE) + p
}

struct Dress { bone: Stuff, brass: Stuff, iron: Stuff, wood: Stuff, paper: Stuff, brick: Stuff, black: bool }
fn dress(s: &Spec) -> Dress {
    if s.house == 1 { Dress { bone: S::BLACK_IRON.rust(0.05, 5.0), brass: S::STEEL.rust(0.03, 4.0), iron: S::BLACK_IRON.rust(0.05, 7.0), wood: S::HIDE.weave(Weave::Brushed).lit(0.42), paper: S::ENAMEL_RED.lit(0.34), brick: S::SOOTED, black: true } }
    else { Dress { bone: S::BONE.rust(0.08, 7.0), brass: S::BRASS.rust(0.05, 4.0), iron: S::BLACK_IRON.rust(0.10, 7.0).run(0.4), wood: S::HIDE.weave(Weave::Brushed).lit(1.0), paper: S::ENAMEL.dyed(0xA87C46, 0.62).rust(0.04, 5.0), brick: S::FIREBRICK.lit(0.72), black: false } }
}
const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
const LAWN: Stuff = Stuff::new([0x10190E, 0x1A2816, 0x263A1F, 0x344D2A, 0x456237, 0x5A7A48], Weave::Cast).run(0.0).polish(0.02).grain(0.9).edge(0.2);
const DUSK: Stuff = Stuff::new([0x0D1118, 0x151B26, 0x1F2836, 0x2B3748, 0x3A495D, 0x4E6076], Weave::Cast).run(0.0).polish(0.02).grain(0.3).edge(0.2);
fn felt(r: [u32; 6]) -> Stuff {
    Stuff::new(r, Weave::Cast).run(0.05).polish(0.03).grain(0.45).edge(0.4)
}

// ------------------------------------------------------------------------------------------------ what it looks like

fn build(k: &mut Bench, s: &Spec) {
    let w = dress(s);
    idle::build(k);
    // (first of all, for whatever rides on it)
    cradle::build_at(k, s, TABLE);
    // (and what rides on a thing is made after it: the Customer's own hat hangs on the wheel for a while, and the other eight go on its head)
    let wheel = wheel(k, &w);
    customer::build(k, s, CUSTOMER);
    hats(k, wheel);
    k.block([CUSTOMER[0], 0.0, CUSTOMER[2]], [0.5, 1.9, 0.5]);
    k.stand([0.0, 0.0, 0.0], [6.84, 0.018, 5.34], S::PLATE_DARK.rust(0.10, 8.0));
    k.stand([TABLE[0], 0.0, TABLE[2]], [2.20, 0.026, 1.70], cradle::felt(w.black));
    ribs(k, &w);
    // ---- what the stage goes round on: a ring, nine rollers, a motor that is too small for it
    let c = Vec3::from(STAGE);
    k.lathe([c.x, 0.0, c.z], [0.0, 1.0, 0.0], &[[R - 0.10, 0.0], [R - 0.10, 0.045], [R - 0.20, 0.045], [R - 0.20, 0.0]], 28, w.iron);
    for i in 0..9 { let a = TAU * i as f32 / 9.0; let p = c + V(a.cos() * (R - 0.15), -0.085, a.sin() * (R - 0.15)); k.tube([p.x - a.cos() * 0.05, p.y, p.z - a.sin() * 0.05], [p.x + a.cos() * 0.05, p.y, p.z + a.sin() * 0.05], 0.032, 7, S::STEEL); }
    k.stand([c.x + R + 0.16, 0.0, c.z + 0.85], [0.26, 0.24, 0.34], w.iron);
    k.lathe([c.x + R + 0.03, 0.10, c.z + 0.85], [-1.0, 0.0, 0.0], &[[0.05, 0.0], [0.085, 0.01], [0.085, 0.05], [0.05, 0.06]], 10, S::RUBBER);
    k.block([c.x, 0.0, c.z + 0.6], [R * 1.5, 1.8, R * 1.2]);
    let stage = k.bone("stage", STAGE);
    k.on(stage, |k| {
        k.lathe([0.0, -0.055, 0.0], [0.0, 1.0, 0.0], &[[R - 0.02, 0.0], [R, 0.010], [R, 0.045], [R - 0.012, 0.055]], 32, w.wood).clad(F::Top, w.wood.lit(0.9));
        flats(k, &w);
        for i in 0..4 {
            let q = Quat::from_rotation_y((90.0 * i as f32).to_radians());
            k.within(Affine3A::from_quat(q), |k| { match i { 0 => doorstep(k, &w), 1 => garden(k, &w), 2 => workshop(k, &w), _ => passage(k, &w) } });
        }
    });
    // ---- the four, each in its room
    k.on(stage, |k| for (i, (of, pre, p)) in ROOMS.into_iter().enumerate() {
        let q = Quat::from_rotation_y((90.0 * i as f32).to_radians()) * Vec3::from(p);
        fixture::stands(k, s, of, pre, i + 1, q.into(), 90.0 * i as f32);
    });
    // (and on the bench of the third what a box is made of: they ride on that, and are made after it)
    k.on(stage, |k| k.within(Affine3A::from_quat(Quat::from_rotation_y(PI)), boards));
    roundabout(k, &w);
    footlights(k, &w);
    beside(k, &w);
    arm(k, &w);
    housekeeper(k, s, &w);
    k.socket("out.1", [-1.4, 0.6, 2.62], [0.0, 0.0, 1.0]);
    k.cube([-1.4, 0.55, 2.63], [0.62, 0.74, 0.06], w.iron).band(F::Front, 0.0, 9.0, w.brass);
    for x in [-1.60f32, -1.20] { k.quad([V(x + 0.19, 0.88, 2.595), V(x + 0.19, 0.22, 2.60), V(x - 0.19, 0.22, 2.60), V(x - 0.19, 0.88, 2.595)], Some(Vec3::NEG_Z), S::RUBBER); }
}
/// Behind all that wallpaper: iron ribs, out of the floor and over it, and a ridge from which things hang.
fn ribs(k: &mut Bench, w: &Dress) {
    k.cube([0.0, 2.50, 2.60], [6.84, 5.0, 0.08], S::SOOTED);
    k.block([0.0, 0.0, 2.6], [6.84, 5.0, 0.12]);
    for i in 0..6 {
        let x = -3.05 + 1.22 * i as f32;
        k.gut(&[(V(x, 0.0, 2.42), 0.130), (V(x, 0.15, 2.44), 0.080), (V(x + 0.05, 1.80, 2.52), 0.064), (V(x + 0.02, 3.60, 2.36), 0.072), (V(x, 4.62, 1.62), 0.078), (V(x, 5.02, 0.30), 0.070), (V(x - 0.04, 4.92, -0.95), 0.050), (V(x - 0.10, 4.40, -1.78), 0.018)], 8, w.iron);
        k.lathe([x, 0.0, 2.42], [0.0, 1.0, 0.0], &[[0.18, 0.0], [0.18, 0.04], [0.12, 0.07]], 9, w.iron);
    }
    k.tube([-3.35, 5.06, 0.45], [3.35, 5.06, 0.45], 0.055, 8, w.iron);
}
/// Two walls of canvas that cross in the middle, painted on both sides, each side for the room that sees it; they fall away towards the edge.
fn flats(k: &mut Bench, w: &Dress) {
    for i in 0..4 {
        // (between the room `i` and the next: from the middle outwards)
        let a = (90.0 * i as f32 + 45.0).to_radians();
        let d = V(-a.sin(), 0.0, -a.cos());
        let side = Vec3::Y.cross(d);
        let (r0, r1) = (0.06, 1.40);
        let (p, q) = (d * r0, d * r1);
        let far = 0.014;
        let high = [2.62f32, 1.84];
        // (it is seen from this side by the one, from that by the other)
        for (g, room) in [(1.0f32, (i + 1) % 4), (-1.0, i)] {
            let o = side * far * g;
            let m = match room { 0 => w.brick, 1 => DUSK, 2 => w.wood.lit(0.62), _ => w.paper };
            k.quad([p + o + V(0.0, high[0], 0.0), p + o, q + o, q + o + V(0.0, high[1], 0.0)], Some(side * g), m);
        }
        k.beam((q + V(0.0, 0.0, 0.0)).into(), (q + V(0.0, high[1] + 0.02, 0.0)).into(), 0.045, 0.045, w.wood);
        k.beam((p + V(0.0, high[0], 0.0)).into(), (q + V(0.0, high[1], 0.0)).into(), 0.04, 0.05, w.wood);
    }
}
/// A doorstep: a front of brick as wide as a cupboard, a door with nothing behind it, two steps, a roof of tin as large as a tea tray; and it rains on that.
fn doorstep(k: &mut Bench, w: &Dress) {
    let z = -1.00;
    let (top, wide) = (2.36, 0.94);
    // the front, round the door
    let (l, r, h) = (-0.66f32, 0.14f32, 2.02f32);
    k.cube([(r + wide) * 0.5, top * 0.5, z + 0.04], [wide - r, top, 0.08], w.brick);
    k.cube([(l - wide) * 0.5, top * 0.5, z + 0.04], [wide + l, top, 0.08], w.brick);
    k.cube([(l + r) * 0.5, (top + h) * 0.5, z + 0.04], [r - l, top - h, 0.08], w.brick);
    for x in [l - 0.02, r + 0.02] { k.cube([x, h * 0.5, z - 0.005], [0.05, h, 0.11], w.wood.lit(0.7)); }
    k.cube([(l + r) * 0.5, h + 0.02, z - 0.005], [r - l + 0.09, 0.05, 0.11], w.wood.lit(0.7));
    for x in [-0.70f32, 0.70] { k.beam([x, 1.6, z + 0.08], [x * 0.5, 0.06, z + 0.62], 0.05, 0.05, w.wood); }
    k.part("leaf", [l, 0.0, z + 0.015], |k| {
        k.cube([(r - l) * 0.5, h * 0.5, 0.0], [r - l - 0.012, h - 0.012, 0.045], if w.black { S::ENAMEL_RED.lit(0.55) } else { S::ENAMEL_GREEN.rust(0.05, 5.0) }).panel(F::Front, 0.07).sign(F::Front, "9", 1, 0xE0D4A8);
        k.cube([(r - l) * 0.5, 0.92, -0.026], [0.26, 0.055, 0.010], w.brass);
    });
    k.stand([-0.14, 0.0, -1.165], [0.94, 0.110, 0.31], S::FIREBRICK.weave(Weave::Cast).dyed(0x8A8880, 0.9));
    k.cube([-0.26, 0.114, -1.17], [0.60, 0.010, 0.24], S::HIDE.lit(0.6)).draw(F::Top, |t, _| { for y in 0..t.h { for x in 0..t.w { if (x + y) % 2 == 0 { t.put(x, y, [30, 24, 18, 255]); } } } });
    // the roof over the step (she has a hood of her own), and a gutter that is full
    for x in [-0.80f32, 0.06] { k.gut(&[(V(x, 1.96, z - 0.01), 0.018), (V(x, 2.06, z - 0.16), 0.016), (V(x, 2.20, z - 0.25), 0.014)], 5, w.iron); }
    k.quad([V(0.14, 2.34, z), V(0.14, 2.20, z - 0.28), V(-0.90, 2.20, z - 0.28), V(-0.90, 2.34, z)], Some(V(0.0, 0.9, -0.3)), S::PLATE.rust(0.10, 5.0));
    k.quad([V(0.14, 2.33, z), V(-0.90, 2.33, z), V(-0.90, 2.19, z - 0.28), V(0.14, 2.19, z - 0.28)], Some(V(0.0, -0.9, 0.3)), S::SOOTED);
    k.pipe(&[[0.16, 2.185, z - 0.295], [-0.92, 2.185, z - 0.295]], 0.022, 6, w.iron);
    // the pull of a bell, and a wire from that to nowhere
    let p = Vec3::from(PULL);
    k.gut(&[(V(p.x, p.y + 0.16, z), 0.010), (V(p.x, p.y + 0.165, p.z), 0.010), (V(p.x, p.y + 0.13, p.z), 0.008)], 5, w.brass);
    k.part("pull", (p + V(0.0, 0.130, 0.0)).into(), |k| { k.gut(&[(V(0.0, 0.0, 0.0), 0.004), (V(0.0, -0.11, 0.0), 0.004)], 4, S::STEEL); k.lathe([0.0, -0.105, 0.0], [0.0, -1.0, 0.0], &[[0.006, 0.0], [0.016, 0.010], [0.021, 0.026], [0.012, 0.042], [0.0, 0.045]], 7, w.brass); });
    // the lock: a plate of brass, and a hole in it
    let h = Vec3::from(HOLE);
    k.cube([h.x, h.y + 0.012, h.z + 0.006], [0.050, 0.110, 0.008], w.brass);
    k.lathe([h.x, h.y, h.z + 0.002], [0.0, 0.0, -1.0], &[[0.010, 0.0], [0.008, 0.002], [0.0, 0.001]], 7, S::OIL);
}
/// Somebody's coat, as if somebody were in it.
fn coat_on_a_stand(k: &mut Bench, w: &Dress) {
    let m = felt([0x131820, 0x1F2733, 0x2F3A4A, 0x425063, 0x59687D, 0x76869B]);
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.16, 0.02], [0.03, 0.05], [0.018, 0.08], [0.016, 1.52], [0.030, 1.54], [0.0, 1.56]], 9, w.iron);
    let ring = |y: f32, a: f32, b: f32, f: f32| -> Vec<Vec3> { (0..12).map(|j| { let t = j as f32 / 12.0 * TAU; let q = 1.0 + f * if j % 2 == 0 { 1.0 } else { -1.0 }; V(t.cos() * a * q, y, t.sin() * b * q) }).collect() };
    k.skin(&[ring(1.46, 0.05, 0.05, 0.0), ring(1.41, 0.15, 0.08, 0.01), ring(1.32, 0.225, 0.105, 0.02), ring(0.95, 0.195, 0.105, 0.04), ring(0.50, 0.235, 0.125, 0.06), ring(0.20, 0.255, 0.135, 0.07)], [true, false], m);
    for q in [-1.0f32, 1.0] { k.gut(&[(V(q * 0.20, 1.35, 0.0), 0.060), (V(q * 0.265, 1.06, -0.01), 0.053), (V(q * 0.275, 0.76, -0.03), 0.046)], 7, m); }
    for j in 0..3 { k.lathe([0.02, 1.14 - 0.17 * j as f32, -0.112 - 0.004 * j as f32], [0.0, 0.0, -1.0], &[[0.015, 0.0], [0.015, 0.006], [0.005, 0.009]], 7, S::BONE.lit(0.6)); }
}
/// A garden: a lawn of cloth, two paths, a hedge that is painted; a rail round the edge of it, on which things come by; and the lid of a pan on a wire.
fn garden(k: &mut Bench, w: &Dress) {
    let n = 7;
    let ring = |r: f32| -> Vec<Vec3> { (0..=n).map(|i| { let a = (-43.0 + 86.0 * i as f32 / n as f32).to_radians(); V(a.sin() * r, 0.004, -a.cos() * r) }).collect() };
    let (a, b) = (ring(0.20), ring(R - 0.06));
    for i in 0..n { k.quad([a[i], b[i], b[i + 1], a[i + 1]], Some(Vec3::Y), LAWN); }
    k.quad([V(0.16, 0.008, -0.5), V(0.24, 0.008, -2.05), V(-0.24, 0.008, -2.05), V(-0.16, 0.008, -0.5)], Some(Vec3::Y), S::RUSTED.dyed(0xA08C64, 0.7).lit(0.6));
    // (a hedge, out of plywood)
    let v: Vec<Vec3> = (0..=10).map(|i| V(0.62 - 0.124 * i as f32, 0.74 + 0.09 * stir(i as f32 * 1.7, 5), -0.70)).collect();
    for q in v.windows(2) { k.quad([q[0], q[0].with_y(0.0), q[1].with_y(0.0), q[1]], Some(Vec3::NEG_Z), LAWN.lit(0.7)); }
    for x in [-0.46f32, 0.38] { k.beam([x, 0.62, -0.68], [x, 0.02, -0.38], 0.03, 0.03, w.wood); }
    // (a wire that has been drawn before the lawn, and nobody has ever tripped over)
    for x in [-0.95f32, 0.0, 0.95] { k.tube([x, 0.0, -1.44 + 0.40 * x.abs()], [x, 0.17, -1.44 + 0.40 * x.abs()], 0.008, 4, w.iron); }
    k.pipe(&[[-0.95, 0.155, -1.06], [0.0, 0.150, -1.44], [0.95, 0.155, -1.06]], 0.004, 4, S::STEEL);
    // ---- the moon
    k.part("moon", [0.44, 2.20, -0.78], |k| { k.lathe([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], &[[0.215, 0.0], [0.220, 0.010], [0.200, 0.020], [0.120, 0.040], [0.0, 0.048]], 18, S::ENAMEL.rust(0.02, 4.0).lit(1.15)); k.lathe([0.0, 0.0, -0.046], [0.0, 0.0, -1.0], &[[0.016, 0.0], [0.014, 0.020], [0.030, 0.026], [0.026, 0.044], [0.0, 0.048]], 8, S::OIL.lit(1.6)); });
    // (over a little wheel at the end of an iron, that is clear of whatever goes round over it)
    k.part("moon.wire", [0.44, 2.41 + MOON_WIRE, -0.776], |k| { k.tube([0.0; 3], [0.0, -MOON_WIRE + 0.01, 0.0], 0.003, 4, S::STEEL); });
    k.beam([0.44, 2.672, -0.80], [0.03, 2.672, -0.06], 0.022, 0.030, w.iron);
    k.lathe([0.425, 2.655, -0.776], [1.0, 0.0, 0.0], &[[0.012, 0.0], [0.020, 0.004], [0.015, 0.012], [0.020, 0.020], [0.012, 0.024]], 9, w.brass);
}
/// What comes by, each on an arm of its own round the post in the middle: out over the scenery, and down. (Its little wheels run on the boards.)
fn roundabout(k: &mut Bench, w: &Dress) {
    let c = Vec3::from(STAGE);
    k.lathe([c.x, c.y, c.z], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.075, 2.70], [0.115, 2.72], [0.115, 3.12], [0.060, 3.15], [0.0, 3.17]], 9, w.iron);
    // one arm: its collar on the post at that height, out, and down to so high over the boards
    let arm = |k: &mut Bench, r: f32, y: f32, low: f32| {
        k.lathe([0.0, y - 0.045, 0.0], [0.0, 1.0, 0.0], &[[0.120, 0.0], [0.150, 0.010], [0.150, 0.080], [0.120, 0.090]], 10, w.brass);
        k.gut(&[(V(0.0, y, -0.14), 0.036), (V(0.0, y + 0.10, -r * 0.45), 0.030), (V(0.0, y + 0.05, -r + 0.34), 0.024), (V(0.0, y - 0.14, -r + 0.07), 0.022), (V(0.0, y - 0.50, -r), 0.020), (V(0.0, low, -r), 0.018)], 6, w.iron);
        for x in [-0.09f32, 0.09] { k.lathe([x, 0.032, -r - 0.010], [0.0, 0.0, 1.0], &[[0.012, 0.0], [0.030, 0.002], [0.030, 0.018], [0.012, 0.020]], 8, S::RUBBER); }
    };
    k.part("run.fox", c.into(), |k| {
        arm(k, BY[0], 2.79, 0.30);
        k.moved([0.0, 0.0, -BY[0]], |k| {
            let m = felt([0x2E1408, 0x4A2210, 0x6B3418, 0x8C4922, 0xAA6232, 0xC98250]);
            k.gut(&[(V(-0.34, 0.25, 0.0), 0.018), (V(-0.20, 0.26, 0.0), 0.052), (V(0.0, 0.27, 0.0), 0.066), (V(0.16, 0.29, 0.0), 0.058), (V(0.25, 0.35, 0.0), 0.046), (V(0.29, 0.355, 0.0), 0.034), (V(0.36, 0.325, 0.0), 0.010)], 7, m);
            k.gut(&[(V(-0.20, 0.27, 0.0), 0.020), (V(-0.40, 0.21, 0.0), 0.050), (V(-0.56, 0.23, 0.0), 0.034), (V(-0.64, 0.25, 0.0), 0.006)], 6, m);
            for (i, x) in [-0.17f32, -0.10, 0.10, 0.17].into_iter().enumerate() { let q = if i % 2 == 0 { 0.018 } else { -0.018 }; k.gut(&[(V(x, 0.24, q), 0.020), (V(x + 0.03, 0.13, q), 0.013), (V(x + 0.01, 0.045, q), 0.009)], 4, m); }
            for z in [-0.020f32, 0.020] { k.gut(&[(V(0.245, 0.385, z), 0.014), (V(0.240, 0.440, z * 1.6), 0.002)], 4, m); k.lathe([0.300, 0.368, z * 1.3], [0.4, 0.1, z.signum()], &[[0.006, 0.0], [0.0, 0.006]], 5, S::LAMP_AMBER); }
            k.cube([0.0, 0.052, 0.0], [0.24, 0.018, 0.03], w.iron);
        });
    });
    k.part("run.beast", c.into(), |k| {
        arm(k, BY[1], 2.89, 0.95);
        k.moved([0.0, 0.0, -BY[1]], |k| {
            let m = S::BLACK_IRON.rust(0.2, 5.0);
            k.cube([0.0, 0.052, 0.0], [0.24, 0.018, 0.03], w.iron);
            k.tube([0.0, 0.06, 0.0], [0.0, 0.80, 0.0], 0.014, 5, w.iron);
            k.gut(&[(V(-0.44, 0.66, 0.0), 0.022), (V(-0.24, 0.86, 0.0), 0.105), (V(0.04, 0.95, 0.0), 0.140), (V(0.28, 0.88, 0.0), 0.104), (V(0.44, 0.74, 0.0), 0.066), (V(0.55, 0.62, 0.0), 0.016)], 8, m);
            for z in [-0.040f32, 0.040] { k.lathe([0.475, 0.735, z], [0.7, 0.2, z.signum() * 0.5], &[[0.016, 0.0], [0.020, 0.012], [0.0, 0.020]], 6, S::LAMP_RED); }
            // (more legs than it need have: in four bundles, that go by turns)
            for g in 0..4 { let x = -0.25 + 0.165 * g as f32; k.part(&format!("legs{g}"), [x, 0.84, 0.0], |k| for z in [-1.0f32, 1.0] { k.gut(&[(V(0.0, 0.0, z * 0.05), 0.030), (V(0.05, 0.17, z * 0.155), 0.021), (V(0.03, -0.28, z * 0.190), 0.017), (V(-0.03, -0.72, z * 0.130), 0.005)], 5, m); }); }
        });
    });
    k.part("run.coat", c.into(), |k| {
        arm(k, BY[2], 2.99, 1.66);
        // (it hangs there by its collar, and swings; it looks outwards, unless it has a reason to look elsewhere)
        k.part("caller", [0.0, 1.70, -BY[2]], |k| {
            k.gut(&[(V(0.0, 0.0, 0.0), 0.018), (V(0.0, -0.12, 0.0), 0.012), (V(0.0, -0.20, 0.0), 0.010)], 5, w.iron);
            k.moved([0.0, -1.70, 0.0], |k| coat_on_a_stand(k, w));
        });
    });
}
/// A workshop: tools on a wall that nobody has used, each with its shape painted behind it.
fn workshop(k: &mut Bench, w: &Dress) {
    for i in 0..5 {
        let x = 0.50 - 0.25 * i as f32;
        let y = 1.62 + 0.05 * stir(i as f32 * 1.9, 3);
        k.cube([x, 2.06, -0.60], [0.02, 0.02, 0.05], w.iron);
        match i % 3 { 0 => { k.gut(&[(V(x, y + 0.36, -0.62), 0.014), (V(x, y, -0.62), 0.016)], 5, S::HIDE); k.cube([x, y + 0.38, -0.62], [0.13, 0.045, 0.04], S::STEEL); } 1 => { k.quad([V(x + 0.06, y + 0.36, -0.62), V(x + 0.02, y - 0.10, -0.62), V(x - 0.05, y - 0.10, -0.62), V(x - 0.06, y + 0.36, -0.62)], Some(Vec3::NEG_Z), S::STEEL); k.cube([x, y + 0.40, -0.62], [0.12, 0.08, 0.03], S::HIDE); } _ => { k.pipe(&[[x - 0.05, y + 0.02, -0.62], [x, y + 0.38, -0.62], [x + 0.05, y + 0.02, -0.62]], 0.012, 5, S::STEEL); } }
    }
    k.cube([0.0, 1.78, -0.585], [1.12, 0.70, 0.02], w.wood.lit(0.8));
    // (a rack at the end of the bench, for five boards)
    let f = Vec3::from(ROOMS[2].2);
    k.cube([f.x - 0.640, 0.872, f.z - 0.060], [0.200, 0.022, 0.160], w.iron);
    for x in [-0.735f32, -0.552] { k.cube([f.x + x, 0.915, f.z - 0.060], [0.010, 0.080, 0.150], w.iron); }
}
/// Five boards in their rack, for a box.
fn boards(k: &mut Bench) {
    let f = Vec3::from(ROOMS[2].2);
    for i in 0..BOARDS {
        let (_, q, p) = racked(i).to_scale_rotation_translation();
        let b = k.within(Affine3A::from_rotation_translation(q, f + p), |k| k.bone(&format!("board{i}"), [0.0; 3]));
        k.on(b, |k| { k.cube([0.0; 3], if i == 0 { [0.212, 0.140, 0.014] } else if i < 3 { [0.212, 0.150, 0.014] } else { [0.114, 0.150, 0.014] }, S::HIDE.weave(Weave::Brushed).lit(1.30 + 0.12 * (i % 3) as f32)); });
    }
}
/// A passage: wallpaper, up to where the canvas ends; a clock; a shelf; a strip of carpet.
fn passage(k: &mut Bench, w: &Dress) {
    let z = -0.96;
    k.cube([0.0, 1.16, z + 0.03], [1.84, 2.32, 0.05], w.paper).draw(F::Front, |t, _| { let q: Rgba = if w.black { [70, 14, 12, 255] } else { [112, 74, 36, 255] }; for y in 0..t.h - 14 { for x in 0..t.w { let (a, b) = ((x + (y / 8) % 2 * 4) % 8, y % 8); if (a - 3).abs() + (b - 3).abs() == 2 || (a == 3 && b == 3) { t.put(x, y, q); } } } for x in 0..t.w { t.put(x, t.h - 14, [40, 26, 14, 255]); } });
    for x in [-0.74f32, 0.74] { k.beam([x, 1.9, z + 0.06], [x * 0.6, 0.04, z + 0.62], 0.045, 0.045, w.wood); }
    k.cube([0.0, 0.07, z - 0.006], [1.84, 0.14, 0.03], w.wood.lit(0.7));
    k.quad([V(0.80, 0.006, -1.08), V(0.95, 0.006, -1.78), V(-0.95, 0.006, -1.78), V(-0.80, 0.006, -1.08)], Some(Vec3::Y), S::ENAMEL_RED.lit(0.45));
    // the shelf, on two brackets
    let (_, _, p) = ROOMS[3];
    k.cube([p[0], p[1] - 0.018, p[2]], [0.76, 0.036, 0.36], w.wood);
    for x in [-0.30f32, 0.30] { k.gut(&[(V(p[0] + x, p[1] - 0.04, z - 0.32), 0.012), (V(p[0] + x, p[1] - 0.10, z - 0.10), 0.013), (V(p[0] + x, p[1] - 0.30, z), 0.014)], 5, w.iron); }
    // the clock: it says five past nine, whatever it is
    let c = V(-0.62, 1.86, z - 0.02);
    k.cube([c.x, c.y - 0.18, c.z], [0.24, 0.72, 0.10], w.wood.lit(0.8));
    k.lathe([c.x, c.y, c.z - 0.050], [0.0, 0.0, -1.0], &[[0.105, 0.0], [0.105, 0.012], [0.092, 0.018], [0.090, 0.010]], 14, w.brass);
    cradle::fine(k, [c + V(0.088, 0.088, -0.0615), c + V(0.088, -0.088, -0.0615), c + V(-0.088, -0.088, -0.0615), c + V(-0.088, 0.088, -0.0615)], Vec3::NEG_Z, 28, 28, S::ENAMEL, |t| {
        for y in 0..t.h { for x in 0..t.w { let (a, b) = (x as f32 - 13.5, y as f32 - 13.5); t.put(x, y, if a * a + b * b > 13.6 * 13.6 { [96, 70, 34, 255] } else { [226, 218, 196, 255] }); } }
        for i in 0..12 { let a = i as f32 / 12.0 * TAU; for r in 10..13 { t.put((13.5 + a.sin() * r as f32).round() as i32, (13.5 - a.cos() * r as f32).round() as i32, [40, 34, 30, 255]); } }
        for r in 0..7 { t.put(13 - r, 13, [30, 24, 20, 255]); }
        for r in 0..10 { t.put((13.5 + 0.5 * r as f32).round() as i32, (13.5 - 0.87 * r as f32).round() as i32, [30, 24, 20, 255]); }
    });
    k.part("pendulum", [c.x, c.y - 0.12, c.z - 0.062], |k| { k.tube([0.0; 3], [0.0, -0.26, 0.0], 0.004, 4, w.brass); k.lathe([0.0, -0.28, 0.0], [0.0, 0.0, -1.0], &[[0.0, -0.004], [0.036, 0.0], [0.030, 0.008], [0.0, 0.010]], 10, w.brass); });
    // (two wires at the edge of the shelf, low enough that whoever looks on sees her lips; and on them a sheet, to be read from behind)
    for x in [-0.050f32, 0.050] { k.gut(&[(V(p[0] + 0.10 + x, p[1] - 0.018, p[2] - 0.170), 0.0045), (V(p[0] + 0.10 + x, p[1] - 0.060, p[2] - 0.212), 0.0045), (V(p[0] + 0.10 + x, p[1] - 0.052, p[2] - 0.226), 0.0045), (V(p[0] + 0.10 + x, p[1] + 0.022, p[2] - 0.302), 0.0035)], 5, w.brass); }
    k.tube([p[0] + 0.025, p[1] - 0.056, p[2] - 0.218], [p[0] + 0.175, p[1] - 0.056, p[2] - 0.218], 0.0045, 5, w.brass);
    k.part("sheet", [p[0] + 0.10, p[1] - 0.050, p[2] - 0.216], |k| { k.turned([0.0; 3], [-SLOPE, 0.0, 0.0], |k| { k.cube([0.0, 0.075, 0.0], [0.150, 0.150, 0.003], S::SHELL.lit(1.1)).draw(F::Back, |t, d| { for y in 1..t.h - 1 { for x in 1..t.w - 1 { if d.chance(0.6) { t.put(x, y, [90, 84, 80, 255]); } } } }); }); });
}
/// Along its edge, before the hall: five shells, and in each a light that only the one who stands there can see.
fn footlights(k: &mut Bench, w: &Dress) {
    let c = Vec3::from(STAGE);
    for i in 0..5 {
        let a = (-52.0 + 26.0 * i as f32).to_radians();
        let p = c + V(a.sin() * (R + 0.13), -0.16, -a.cos() * (R + 0.13));
        k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(-a), p), |k| {
            k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.050, 0.015], [0.014, 0.022], [0.012, 0.07]], 7, w.iron);
            for j in 0..5 { let b = |j: usize| { let q = (-70.0 + 28.0 * j as f32).to_radians(); V(q.sin() * 0.105, 0.075 + q.cos() * 0.115, -0.030) }; k.quad([b(j), V(0.0, 0.060, 0.012), V(0.0, 0.060, 0.012), b(j + 1)], None, w.brass); }
            k.lathe([0.0, 0.095, 0.0], [0.0, 1.0, 0.2], &[[0.018, 0.0], [0.022, 0.014], [0.0, 0.034]], 6, if w.black { S::LAMP_COLD } else { S::LAMP_AMBER });
        });
    }
    // (one lamp for all of it: it hangs over the front of whichever room there is, and is what makes day and night there)
    let l = c + V(-0.92, 3.42, -1.50);
    k.gut(&[(V(l.x, 5.06, 0.45), 0.030), (V(l.x, 5.02, -0.35), 0.024), (V(l.x, 4.66, l.z + 0.30), 0.017), (l + V(0.0, 0.14, 0.0), 0.018)], 7, w.iron);
    k.part("sun", l.into(), |k| { k.lathe([0.0, 0.16, 0.0], [0.0, -1.0, 0.35], &[[0.030, 0.0], [0.080, 0.03], [0.190, 0.14], [0.200, 0.18]], 13, w.iron); k.lathe([0.0, 0.03, 0.035], [0.0, -1.0, 0.35], &[[0.050, 0.0], [0.074, 0.04], [0.050, 0.08], [0.0, 0.092]], 9, if w.black { S::LAMP_COLD } else { S::LAMP_AMBER }); k.lamp([0.0, -0.10, 0.05], if w.black { [1.05, 1.24, 1.46] } else { [1.0, 0.82, 0.56] }, if w.black { 8.5 } else { 7.0 }); });
}
/// A wheel with nine places, and a hat on eight of them. No two of them are the same; and none of them has ever been anybody's. It comes down on a wire over whoever stands at the door.
fn wheel(k: &mut Bench, w: &Dress) -> Id {
    let h = Vec3::from(HATS);
    // (across between two ribs: a beam, and on that the drum)
    k.tube([h.x - 0.55, 4.46, h.z + 0.12], [h.x + 1.10, 4.46, h.z + 0.12], 0.030, 6, w.iron);
    k.lathe([h.x - 0.14, 4.40, h.z], [1.0, 0.0, 0.0], &[[0.05, 0.0], [0.105, 0.005], [0.105, 0.03], [0.07, 0.04], [0.07, 0.24], [0.105, 0.25], [0.105, 0.275], [0.05, 0.28]], 11, w.iron);
    k.part("hats.wire", [h.x, 4.34, h.z], |k| { k.tube([0.0; 3], [0.0, h.y - 4.34, 0.0], 0.007, 4, S::STEEL); });
    k.part("hats", HATS, |k| {
        k.lathe([0.0, -0.05, 0.0], [0.0, 1.0, 0.0], &[[0.0, -0.03], [0.034, 0.0], [0.048, 0.03], [0.034, 0.07], [0.012, 0.09]], 10, w.brass);
        k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[PEG - 0.010, 0.0], [PEG + 0.006, 0.0], [PEG + 0.006, 0.014], [PEG - 0.010, 0.014]], 27, w.iron);
        for i in 0..9 {
            let p = peg(i);
            let out = p.with_y(0.0).normalize();
            let side = Vec3::Y.cross(out);
            k.tube((out * 0.030 + V(0.0, -0.022, 0.0)).into(), (p + V(0.0, UNDER - 0.022, 0.0)).into(), 0.008, 5, w.brass);
            // (two wires, that take hold of the brim on either side)
            let r = BRIMS[i] + 0.004;
            for q in [-1.0f32, 1.0] { k.gut(&[(p + V(0.0, UNDER - 0.022, 0.0), 0.006), (p + side * q * r * 0.8 + V(0.0, UNDER - 0.060, 0.0), 0.004), (p + side * q * r + V(0.0, 0.060, 0.0), 0.0035), (p + side * q * r + V(0.0, 0.002, 0.0), 0.004)], 4, S::STEEL); }
        }
    })
}
/// The eight of them, each in its place.
fn hats(k: &mut Bench, wheel: Id) {
    k.on(wheel, |k| for i in 1..9 {
        k.part(&format!("hat{i}"), peg(i).into(), |k| {
            let m = felt([[0x17130F, 0x241E19, 0x342C25, 0x463C33, 0x5B4F44, 0x776A5C], [0x1C1012, 0x2E1A1C, 0x43282A, 0x5B3A3B, 0x755150, 0x916E6B], [0x131820, 0x1F2733, 0x2F3A4A, 0x425063, 0x59687D, 0x76869B], [0x4A3D22, 0x685833, 0x887549, 0xA69262, 0xC2AF80, 0xDCCDA2], [0x101510, 0x1B241B, 0x2A372A, 0x3C4D3B, 0x52664F, 0x6D8368]][i % 5]);
            // (its brim is at nought, as on a head)
            let (high, top) = [(0.13f32, 0.098f32), (0.115, 0.090), (0.190, 0.098), (0.105, 0.080), (0.120, 0.106), (0.085, 0.092), (0.135, 0.070), (0.150, 0.094), (0.075, 0.110)][i];
            let brim = BRIMS[i];
            k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.100, 0.0], [brim, 0.004], [brim, 0.012], [0.110, 0.016], [0.106, high * 0.6], [top, high], [0.0, high + 0.008]], 13, m);
            k.lathe([0.0, 0.017, 0.0], [0.0, 1.0, 0.0], &[[0.1115, 0.0], [0.1090, 0.030]], 13, felt([0x0B0B0D, 0x131316, 0x1D1D21, 0x292A2F, 0x383A40, 0x4F5158]).polish(0.3));
        });
    });
}
/// Where the brim of the hat on the `i`-th place is, from the middle of the wheel. (The first hangs over whoever calls when the wheel has not gone round yet: it looks to the door.)
pub fn peg(i: usize) -> Vec3 {
    let a = TAU * i as f32 / 9.0;
    V(a.sin() * PEG, -UNDER, a.cos() * PEG)
}
/// Beside the stage, where the Customer waits: a crank on a post, and on another a dish with four things on it.
fn beside(k: &mut Bench, w: &Dress) {
    let c = Vec3::from(CRANK);
    k.lathe([c.x + 0.06, 0.0, c.z], [0.0, 1.0, 0.0], &[[0.13, 0.0], [0.13, 0.02], [0.045, 0.05], [0.032, 0.10], [0.032, c.y - 0.08], [0.060, c.y - 0.06], [0.060, c.y + 0.06], [0.0, c.y + 0.08]], 9, w.iron);
    k.part("crank", CRANK, |k| {
        k.lathe([0.02, 0.0, 0.0], [-1.0, 0.0, 0.0], &[[0.016, 0.0], [0.034, 0.010], [0.034, 0.034], [0.0, 0.040]], 9, w.brass);
        k.beam([-0.004, 0.0, 0.0], [-0.004, -0.170, 0.0], 0.030, 0.014, w.iron);
        k.lathe([-0.004, -0.170, 0.0], [-1.0, 0.0, 0.0], &[[0.012, 0.0], [0.020, 0.012], [0.023, 0.060], [0.018, 0.105], [0.0, 0.112]], 8, w.wood);
    });
    // (and a bit of bent wire, on a nail in that post: nobody has ever asked what it is for)
    k.part("wire", [c.x + 0.06, 0.84, c.z - 0.040], |k| { k.gut(&[(V(0.0, 0.0, 0.0), 0.0035), (V(0.0, -0.075, 0.0), 0.0030), (V(0.0, -0.135, 0.0), 0.0026), (V(0.008, -0.150, 0.0), 0.0024)], 4, S::STEEL.lit(1.3)); });
    k.tube([c.x + 0.06, 0.840, c.z - 0.030], [c.x + 0.06, 0.846, c.z - 0.052], 0.004, 4, w.iron);
    // (a wire in a pipe goes from there under the stage)
    k.pipe(&[[c.x + 0.06, 0.05, c.z + 0.05], [c.x + 0.02, 0.03, c.z + 0.60], [STAGE[0] + R - 0.05, 0.03, c.z + 0.95]], 0.018, 5, w.iron);
    let d = Vec3::from(DISH);
    k.lathe([d.x, 0.0, d.z], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.16, 0.02], [0.05, 0.05], [0.022, 0.10], [0.020, d.y - 0.05], [0.070, d.y - 0.02], [0.074, d.y], [0.0, d.y]], 10, w.wood.lit(0.8));
    k.part("dish", DISH, |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.0, 0.0], [0.120, 0.002], [0.192, 0.012], [0.196, 0.030], [0.188, 0.030], [0.182, 0.018], [0.118, 0.010], [0.0, 0.010]], 18, w.brass);
        for a in [45.0f32, 135.0] { let q = a.to_radians(); k.beam([q.sin() * 0.175, 0.020, q.cos() * 0.175], [-q.sin() * 0.175, 0.020, -q.cos() * 0.175], 0.006, 0.022, w.brass); }
    });
    for i in 0..4 {
        let p = d + on_dish(i);
        k.part(&format!("offer{i}"), p.into(), |k| match i {
            0 => { k.cube([0.0, 0.0, 0.0], [0.150, 0.028, 0.046], S::HIDE.weave(Weave::Brushed).lit(1.6)); }
            1 => { k.hull([[-0.075, -0.014, -0.024], [0.070, -0.014, -0.020], [0.075, -0.014, 0.024], [-0.070, -0.014, 0.020], [-0.070, 0.012, -0.018], [0.036, 0.018, -0.022], [0.054, 0.008, 0.018], [-0.075, 0.016, 0.022]], S::HIDE.rust(0.3, 5.0).lit(0.9)); k.lathe([0.010, 0.012, 0.002], [0.0, 1.0, 0.0], &[[0.010, 0.0], [0.006, 0.004]], 6, S::OIL); }
            2 => { k.lathe([0.0, -0.014, 0.0], [0.0, 1.0, 0.0], &[[0.024, 0.0], [0.034, 0.010], [0.041, 0.074], [0.036, 0.074], [0.028, 0.014], [0.0, 0.012]], 11, S::ENAMEL.rust(0.0, 3.0)); k.gut(&[(V(0.036, 0.046, 0.0), 0.0045), (V(0.060, 0.040, 0.0), 0.0045), (V(0.058, 0.014, 0.0), 0.0045), (V(0.032, 0.008, 0.0), 0.0045)], 5, S::ENAMEL.rust(0.0, 3.0)); }
            _ => for x in [-0.046f32, 0.046] { let v: Vec<P3> = (0..=9).map(|i| { let a = TAU * i as f32 / 9.0; [x + a.cos() * 0.036, -0.007, a.sin() * 0.036] }).collect(); k.pipe(&v, 0.0065, 5, S::STEEL); k.cube([x * 0.35, -0.007, 0.0], [0.034, 0.007, 0.010], S::STEEL); },
        });
    }
}
/// What carries her over.
fn arm(k: &mut Bench, w: &Dress) {
    let p = ROOT;
    k.lathe([p[0], 5.02, p[2]], [0.0, -1.0, 0.0], &[[0.26, 0.0], [0.26, 0.05], [0.19, 0.09], [0.17, 0.52], [0.22, 0.60], [0.22, 0.72]], 11, w.iron);
    k.gut(&[(V(p[0], 5.00, p[2]), 0.06), (V(p[0], 5.06, 0.45), 0.05)], 6, w.iron);
    let a = k.arm("hand", p, [180.0, 0.0, 0.0], Size { upper: 1.98, fore: 1.90, heft: 0.140 }, if w.black { Manner::Mill } else { Manner::Bone }, Tool::Hand(HAND));
    let foot = k.rest_of(k.arms[a].foot).inverse();
    k.at_home(a, foot.transform_point3(HANGS.into()).into(), foot.transform_vector3(V(0.10, -0.98, -0.10)).into());
}
/// The Housekeeper: a long neck out of the ribs; a bunch of keys, for which there are no locks.
fn housekeeper(k: &mut Bench, s: &Spec, w: &Dress) {
    let r = Vec3::from(NECK);
    k.tube([1.80, 4.93, r.z], [3.10, 4.93, r.z], 0.040, 7, w.iron);
    k.lathe([r.x, 4.98, r.z], [0.0, -1.0, 0.0], &[[0.18, 0.0], [0.18, 0.05], [0.12, 0.10], [0.12, 0.16]], 10, w.iron);
    let n = k.arm("neck", NECK, [180.0, 0.0, 0.0], Size { upper: 1.62, fore: 1.60, heft: 0.150 }, Manner::Spine, Tool::Bare(0.10));
    k.shortest.push(n);
    let tool = k.arms[n].tool;
    let (bone, brass) = (w.bone, w.brass);
    k.on(tool, |k| {
        let q = k.bone_r("collar", [0.0, -0.16, 0.0], [0.0, 0.0, 180.0]);
        k.on(q, |k| {
            k.gut(&[(V(0.0, -0.21, 0.0), 0.046), (V(0.0, -0.14, 0.0), 0.050)], 7, bone);
            throat::made(k, 0, [0.0; 3], s.house, true, [true, false]);
            k.part("keys", [0.0, -0.150, -0.090], |k| {
                let v: Vec<P3> = (0..=8).map(|i| { let a = TAU * i as f32 / 8.0; [a.cos() * 0.046, -0.046 + a.sin() * 0.046, 0.0] }).collect();
                k.pipe(&v, 0.004, 4, S::STEEL);
                for i in 0..5 { let a = -0.9 + 0.45 * i as f32; let (x, y) = (a.sin() * 0.046, -0.046 - a.cos() * 0.046); k.gut(&[(V(x, y, 0.0), 0.004), (V(x * 1.5, y - 0.085, 0.004 * i as f32), 0.004)], 4, if i % 2 == 0 { brass } else { S::STEEL }); k.cube([x * 1.45 + 0.008, y - 0.078, 0.004 * i as f32], [0.014, 0.016, 0.003], S::STEEL); }
            });
        });
    });
}

// ------------------------------------------------------------------------------------------------ what it does by itself

pub fn sun(rig: &Rig) -> usize {
    let b = rig.bone("sun");
    rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0)
}
/// What she looks at from there.
pub const GAZE: P3 = [-0.4, 1.2, -4.6];
const REHEARSAL: f32 = cradle::beats(14.0);
/// How far the moon comes up, and how long the wire is on which it hangs when it is up.
pub const MOON: f32 = 0.95;
pub const MOON_WIRE: f32 = 0.24;
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (c, seed) = (n.clock, n.seed as u64);
    throat::alive(rig, p, n, 0);
    idle::knows(rig, p, n, [[-1.2, 1.2, -1.2], [1.6, 2.6, 0.2]]);
    cradle::habit(rig, p, n);
    customer::habit(rig, p, n, YAW);
    let b = |x: &str| rig.bone(x);
    for (of, pre, _) in ROOMS { fixture::waits(rig, p, of, pre); }
    p.grow[b("sheet") as usize] = Vec3::splat(GONE);
    // ---- the moon is down, whatever goes by in the garden waits at the back, the door stirs in the draught; a clock goes
    p.slide(b("moon"), Vec3::NEG_Y * MOON);
    p.grow[b("moon.wire") as usize] = Vec3::new(1.0, 1.0 + MOON / MOON_WIRE, 1.0);
    p.turn(b("moon"), Vec3::Z, 3.0 * (c * 0.9).sin());
    for (n, deg) in WAITS { p.turn(b(n), Vec3::Y, -deg); }
    p.turn(b("caller"), Vec3::Z, 1.6 * stir(c * 0.5, seed ^ 21));
    p.turn(b("pendulum"), Vec3::Z, 8.0 * (c * TAU / 2.2).sin());
    p.turn(b("leaf"), Vec3::Y, 0.8 * stir(c * 0.3, seed ^ 2));
    p.turn(b("hats"), Vec3::Z, 0.8 * stir(c * 0.4, seed ^ 22));
    let l = sun(rig);
    p.lamp[l] = 0.72 + 0.04 * stir(c * 1.7, seed ^ 3);
    p.turn(b("keys"), Vec3::X, 4.0 * stir(c * 0.8, seed ^ 4));
    // ---- she; and the arm
    let near = since(n.clocks.near, 1.2, 2.0) * idle(n);
    let q = V(stir(c * 0.23, seed ^ 11) * 0.10, stir(c * 0.31, seed ^ 12) * 0.06, stir(c * 0.19, seed ^ 13) * 0.08);
    let you = n.eyes.unwrap_or(V(0.0, 1.6, -4.0));
    let at = Vec3::from(PERCH) + q;
    let at = at + (V(you.x.clamp(-1.6, 0.6), 2.30, -0.90) - at) * near;
    let (up, roll) = super::pickup::looks(at, (Vec3::from(GAZE) + q * 6.0).lerp(you, near), 0.6);
    let (s, w) = (Spot::At(at - up * 0.06), Way::Dir(up));
    p.reach[rig.arm("neck")] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll, open: 0.0, shake: Vec3::ZERO });
    let a = V(stir(c * 0.17, seed ^ 14), stir(c * 0.21, seed ^ 15), stir(c * 0.15, seed ^ 16)) * 0.05;
    let (s, w) = (Spot::At(Vec3::from(HANGS) + a), Way::Dir(V(0.10, -0.98, -0.10).normalize()));
    p.reach[rig.arm("hand")] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: stir(c * 0.13, seed ^ 17) * 10.0, open: 0.30 + 0.2 * stir(c * 0.29, seed ^ 18), shake: Vec3::ZERO });
    cradle::practises(rig, sp, p, n, MAKE.id, REHEARSAL, &super::parlour_score::HEAVY, &|s, i| super::parlour_score::rehearses(s, rig, i));
}
#[path = "parlour_says.rs"]
mod says;
pub use says::LINES;
