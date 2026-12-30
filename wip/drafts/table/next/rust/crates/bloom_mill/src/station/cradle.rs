//! The table for two: what whoever is to become something rides on, from the Knife Edge up the right wall to the little doors. At its street end a neck of seven vertebrae with a brass
//! cup, and in that is her head; at its fire end an iron chair, and on that sits what she was; and between them a table with green cloth, on which comes to lie what she is going to be. Nine
//! leads run from the one through the table into the other, and as long as they are in, the hands over there do what she wants.
//!
//! Seven ribs rise out of the keel and meet over it in a ring, like two hands laid together, as long as it travels. When it has been set down they fall open, and cross before it and behind it
//! like the legs of a trestle.
//!
//! A machine that works over such a table has one of its own (parts called `cradle.*`), as those that take whole people have a dock: [`build`] first of all in `build`, for what
//! a hand goes to has to be made before the hand; [`habit`] in the habit; and in the score [`Table::comes`] first and [`Table::goes`] last. The one on the way is not drawn meanwhile. It comes in at [`GATE`], stands about [`AT`], and leaves at [`AWAY`]; how long it
//! takes for that is always the same ([`COMES`], [`GOES`]), so that whoever writes a score can count from the moment at which it stands.
//!
//! x: the street is at -, the fire at +; the hall, from where one looks on, at -z. All places in here are measured from the floor under the middle of it.

use super::*;
use crate::body::{Held, Part, FINGERS, J, THUMB, WRIST};
use crate::dice::stir;
use crate::kit::{Cast, Id, F, P3};
use crate::paint::{Ramp, Rgba, Stuff, Tile, Weave};
use crate::rig::{Cord, Join, Spot, Way};
use crate::score::{Deed, Dof, Ease, Hand, Limb, Share, What};
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MAKE: Make = Make {
    id: "cradle",
    name: "the table for two",
    sort: Sort::Carrier,
    room: [1.8, 1.0, 2.1],
    options: &[
        Choice { id: "stands", name: "Stands", about: "Open, and somebody at it who sees who is sitting opposite.", takes: takes::BODY | takes::HEAD | takes::TRUNK },
        Choice { id: "rides", name: "Rides", about: "Shut, on its rail. She looks back.", takes: takes::BODY | takes::HEAD | takes::TRUNK },
        Choice { id: "covered", name: "Covered", about: "A cloth over the cup: she has been put off first.", takes: takes::BODY | takes::HEAD },
        Choice { id: "veiled", name: "Veiled", about: "A cloth over the chair. One sees two feet.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "empty", name: "Empty", about: "Laid for the next one.", takes: takes::NOTHING },
    ],
    build: alone,
    habit: lives_alone,
    score,
    view: [0.92, 14.0, 7.0, 3.6],
};

// ------------------------------------------------------------------------------------------------ where, and how long

/// A beat of the scores, and so many of them in seconds: everything heavy is written to it. (In a great house a beat is a little longer, and every job is drawn out to fit: `pulse.rs`.)
pub const BEAT: f32 = crate::score::BEAT;
pub const fn beats(n: f32) -> f32 {
    n * BEAT
}
/// Where the middle of it stands in a machine, where it comes in and where it leaves: the last two on the rail, which it hangs so far under.
pub const AT: P3 = [0.0, 0.0, -0.90];
pub const GATE: P3 = [2.6, dock::RAIL, -2.9];
pub const AWAY: P3 = [-2.6, dock::RAIL, -2.9];
pub const UNDER: f32 = 3.05;
/// From the second in which it comes in until it stands open; and from the second in which it shuts until it is out: always so long, however slowly the rest is taken.
pub const COMES: f32 = beats(8.0);
pub const GOES: f32 = beats(4.0);
/// The rim of the cup, which is where a neck ends; the middle of the cloth and how high it lies; and what is too large for it hangs behind it on these.
pub const CUP: P3 = [-0.70, 1.16, 0.0];
pub const FELT: P3 = [-0.17, 0.787, 0.0];
pub const HOOKS: [P3; 2] = [[-0.06, 1.50, 0.70], [-0.06, 1.10, 0.70]];
/// The chair, and where one gets to by itself with its seat ([`Sitting`]).
pub const CHAIR: P3 = [0.52, 0.16, 0.0];
const STOOL: f32 = 0.33;
/// What the ribs meet in: over the heavier end, or it would hang askew.
const RING: P3 = [0.28, 2.06, 0.0];
/// How far it goes up to be the lamp over the cloth, where the machine has none.
const HANGS: f32 = 0.85;
/// The ribs: where each comes out of the keel, where it bends, and where its tip comes to stand on the floor when it has fallen open. Two before the table, so that one sees who sits there; four
/// behind it; and the last one behind the chair, where it is one of its legs. (Where they bend is lower than the cloth: once it stands open there is nothing over the table.)
const RIBS: [[P3; 3]; 7] = [
    [[-0.52, 0.12, -0.36], [-0.60, 0.72, -0.52], [0.88, 0.015, -0.68]],
    [[0.56, 0.12, -0.36], [0.67, 0.70, -0.51], [-0.60, 0.015, -0.64]],
    [[-0.54, 0.12, 0.36], [-0.60, 0.74, 0.50], [0.80, 0.015, 0.74]],
    [[-0.20, 0.12, 0.38], [-0.24, 0.72, 0.54], [1.00, 0.015, 0.62]],
    [[0.24, 0.12, 0.38], [0.26, 0.74, 0.54], [-0.98, 0.015, 0.70]],
    [[0.56, 0.12, 0.36], [0.66, 0.71, 0.50], [-0.62, 0.015, 0.60]],
    [[0.80, 0.20, 0.00], [0.95, 1.10, 0.02], [1.05, 0.040, -0.03]],
];
/// What is made of people here, by the word it goes by in the books: `Job::kind` is a place in this list, counted from 1, and nought if nobody has said. It is saved with a job that is going on:
/// new ones at the end.
pub const WARES: [&str; 23] = [
    "hound", "burden", "scout", "orderly", "post", "shellback", "brolly", "hindsight", "doorward", "nightwatch", "journeyman", "wireless", "roadster", "backbone", "sidearm", "longeye", "helve",
    "lantern", "lodestar", "valuer", "latchkey", "stitch", "stick",
];
pub fn ware(kind: u8) -> &'static str {
    (kind as usize).checked_sub(1).and_then(|i| WARES.get(i)).copied().unwrap_or("")
}
pub fn kind_of(ware: &str) -> u8 {
    WARES.iter().position(|w| *w == ware).map_or(0, |i| i as u8 + 1)
}

/// What comes or goes at a machine besides the work, where the house has a way for it: bits of `Job::many`.
pub mod with {
    /// she need not be asked any more: at the end her head is lifted into the cup of the river that waits before the machine (`out.2`)
    pub const HEAD_OFF: u32 = 1;
    /// nothing more is wanted of what sits on the chair, and it goes by the flap behind (`out.1`)
    pub const REST_OFF: u32 = 2;
    /// at this table there is nobody yet: first of all somebody is taken off the river
    pub const HEAD_ON: u32 = 4;
    /// whoever was in the head is in the thing now, and it leaves empty (`out.2`)
    pub const BLANK_OFF: u32 = 8;
    /// both their arms are wanted, though one makes a thing by itself: two hands to a table. (Otherwise the right one is meant, and the left where there is no other.)
    pub const BOTH: u32 = 16;
    /// the left one is meant, though there is a right one
    pub const LEFT: u32 = 32;
    /// nobody sits on the chair yet: a trunk that is nobody's comes in by the flap (`in.2`) before anything else, sitting, and is set down there. (`Job::has` says what there is then)
    pub const TRUNK_ON: u32 = 64;
}

/// How what is made of somebody lies on the cloth while nobody is at work on it, so that every machine puts it down where the next one looks for it: where the joint is that its limb begins at
/// (from the floor under the middle of the table), how it is turned (the limb goes along its -y), how much of the limb it is, and how that is bent, in degrees: elbow, wrist, fingers, thumb. Of
/// two hands the second is the first one's fellow. (The bends are those of 73, 5.3: the game writes them on the page of the thing.)
#[derive(Clone, Copy, Debug)]
pub struct Lies { pub at: P3, pub turn: Quat, pub share: Share, pub bend: [f32; 4], pub hands: u8 }
/// How far down an arm (its upper part so long, and its lower) that joint is: a drawing of the finished thing has its origin at the shoulder, whatever of the arm there is in it, and is laid so far back.
pub fn below_the_shoulder(kind: u8, upper: f32, fore: f32) -> f32 {
    let l = lies(kind);
    if l.hands == 0 { return 0.0; }
    match l.share { Share::Lower => upper, Share::Hand => upper + fore, _ => 0.0 }
}
/// How a thing of that kind lies there. (A drawing that has no limb in it has its origin where whoever has it on them has theirs, or in its own middle.)
pub fn lies(kind: u8) -> Lies {
    // (a limb that lies along the table, its hand to the street and its palm up; the same on its side)
    let along = Quat::from_rotation_z(-FRAC_PI_2);
    let side = Quat::from_rotation_x(FRAC_PI_2) * along;
    let y = FELT[1] + 0.035;
    let l = |at: P3, turn: Quat, share: Share, bend: [f32; 4], hands: u8| Lies { at, turn, share, bend, hands };
    match ware(kind) {
        "sidearm" => l([-0.02, y + 0.02, 0.0], side, Share::Lower, [0.0, 78.0, 84.0, 58.0], 1),
        "longeye" => l([0.10, y + 0.01, 0.0], along, Share::All, [0.0, 0.0, 12.0, 30.0], 1),
        // (the shoulders at the street, where the crank is, and the hands round the collar before whoever sits there; the right arm at the wall)
        "roadster" => l([-0.45, y + 0.02, 0.045], Quat::from_mat3(&Mat3::from_cols(Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y)), Share::All, [4.0, 12.0, 80.0, 55.0], 2),
        // (its two blades stand out to both sides)
        "helve" => l([0.12, y + 0.08, 0.0], along, Share::All, [0.0, 0.0, 88.0, 60.0], 1),
        "latchkey" => l([-0.10, y, 0.0], along, Share::Hand, [0.0, 0.0, 10.0, 40.0], 1),
        "stitch" => l([-0.17, y + 0.10, 0.0], Quat::from_rotation_z(-0.35), Share::Hand, [0.0, -35.0, 48.0, 46.0], 1),
        "stick" => l([0.12, y, 0.0], along, Share::All, [0.0, -62.0, 30.0, 25.0], 1),
        // (shut, and from corner to corner: from the hand to the tip it is longer than the cloth, and must not end in whoever sits there)
        "brolly" => l([-0.36, y + 0.02, 0.31], Quat::from_rotation_arc(Vec3::NEG_Y, Vec3::new(-0.56, 0.0, 0.83).normalize()), Share::Hand, [0.0, 90.0, 30.0, 25.0], 1),
        // (their wrists are bent by twenty, and its foot is to lie flat)
        "lantern" => l([-0.17, y + 0.05, 0.0], Quat::from_rotation_z(160f32.to_radians()), Share::Hand, [0.0, 20.0, 35.0, 20.0], 2),
        "doorward" => l([-0.02, y, 0.0], along, Share::Lower, [0.0, 0.0, 40.0, 40.0], 1),
        "nightwatch" => l([0.10, y, 0.0], side, Share::All, [35.0, 0.0, 84.0, 60.0], 1),
        "wireless" => l([0.10, y, 0.0], side, Share::All, [30.0, 25.0, 50.0, 45.0], 1),
        "journeyman" => l([0.10, y, -0.08], side, Share::All, [80.0, 0.0, 60.0, 50.0], 2),
        "burden" => l([-0.10, y, -0.10], along, Share::Hand, [0.0, 0.0, 60.0, 40.0], 2),
        // (on its straps, the plate up; the two pairs of cuffs hang over the edges before and behind)
        "shellback" => l([-0.17, y + 0.16, 0.0], Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2), Share::All, [0.0; 4], 0),
        // (from corner to corner, for it is longer than the table is wide, and its end is not to lie under her chin)
        "backbone" => l([0.21, y + 0.01, -0.37], Quat::from_rotation_arc(Vec3::NEG_Y, Vec3::new(-0.56, 0.0, 0.83).normalize()), Share::All, [0.0; 4], 0),
        // (her eyes to whoever is in the cup)
        "hindsight" => l([-0.17, y + 0.08, 0.0], Quat::from_rotation_y(-FRAC_PI_2), Share::All, [0.0; 4], 0),
        "valuer" => l([-0.17, y + 0.08, 0.0], Quat::IDENTITY, Share::All, [0.0; 4], 0),
        "lodestar" => l([-0.17, y - 0.013, 0.0], Quat::IDENTITY, Share::All, [0.0; 4], 0),
        _ => l([-0.17, y, 0.0], Quat::IDENTITY, Share::All, [0.0; 4], 0),
    }
}

/// The way the rail takes through a machine, for whoever lays it: from the gate to over the place where it stands, and out again.
pub fn way_in(at: P3) -> [P3; 3] {
    [GATE, [GATE[0], GATE[1], at[2]], [at[0] + RING[0], GATE[1], at[2]]]
}
pub fn way_out(at: P3) -> [P3; 3] {
    [[at[0] + RING[0], GATE[1], at[2]], [AWAY[0], AWAY[1], at[2]], AWAY]
}

/// How somebody sits at it who is so tall: the bottom of their spine, wrists, knees and ankles (theirs left and right), and how far the seat of the chair has been moved for them, along x and up.
/// Whoever is very large has no chair, and sits on the keel.
#[derive(Clone, Copy, Debug)]
pub struct Sitting { pub seat: Vec3, pub wrists: [Vec3; 2], pub knees: [Vec3; 2], pub ankles: [Vec3; 2], pub stool: [f32; 2], pub chair: bool }
pub fn sits(tall: f32) -> Sitting {
    let k = tall.clamp(0.7, 3.2) / 1.65;
    // (their shoulders come to be a hand's breadth over the cloth, whoever they are; and whoever has short arms sits nearer)
    let y = (0.950 - 0.381 * k).clamp(0.24, 0.62);
    let x = if k < 1.0 { CHAIR[0] - (1.0 - k) * 0.30 } else { CHAIR[0] + (k - 1.0) * 0.12 };
    let hand = (x - 0.40 * k).max(0.125).min(0.165);
    let side = |v: Vec3| [Vec3::new(v.x, v.y, v.z), Vec3::new(v.x, v.y, -v.z)];
    let foot = (x - 0.36 * k).max(-0.02);
    Sitting {
        seat: Vec3::new(x, y, 0.0),
        wrists: side(Vec3::new(hand, FELT[1] + 0.028 * k, 0.145)),
        knees: side(Vec3::new(x - 0.37 * k, y + 0.02 * k, 0.058 * k)),
        ankles: side(Vec3::new(foot, REST + 0.081 * k, 0.060 * k.max(0.8))),
        stool: [x - CHAIR[0], y - 0.085 * k - 0.16 - STOOL],
        chair: tall < 2.45,
    }
}
/// Where the table ends, on their side.
const EDGE: f32 = 0.19;
/// How high what their feet stand on is.
const REST: f32 = 0.185;
/// Whoever sits there looks to the street, and she in her cup to the fire.
pub fn faces_street() -> Quat {
    Quat::from_rotation_y(FRAC_PI_2)
}
pub fn faces_fire() -> Quat {
    Quat::from_rotation_y(-FRAC_PI_2)
}
/// How somebody is held who is on it while it goes from one machine to the next, in its own room: for whoever draws the way. `has`: what there is of them (a head, if it is in the cup, counts);
/// `sees`: what she looks at, back along the road or at whoever comes past.
pub fn on_the_way(tall: f32, has: u8, fight: f32, sees: Option<Vec3>) -> Held {
    let q = sits(tall);
    let mut h = Held { seat: Affine3A::from_rotation_translation(faces_street(), q.seat), sits: 1.0, floor: Some(REST), fight, sees, ..Default::default() };
    for i in 0..2 {
        h.pins.push(([J::WristL, J::WristR][i], q.wrists[i], 1.0));
        h.pins.push(([J::AnkleL, J::AnkleR][i], q.ankles[i], 1.0));
        h.pins.push(([J::KneeL, J::KneeR][i], q.knees[i], 0.8));
        h.palm[i] = Some((Vec3::NEG_Y, 1.0));
        h.bent[i] = LIES;
    }
    if has & Part::Head.bit() != 0 { h.apart = Some(Affine3A::from_rotation_translation(faces_fire(), CUP.into())); }
    h
}
/// How a hand lies on the cloth.
const LIES: [Option<f32>; 4] = [None, Some(-9.0), Some(9.0), Some(12.0)];

// ------------------------------------------------------------------------------------------------ what it looks like

const GREEN: Ramp = [0x14201A, 0x1E3127, 0x2B4637, 0x3B5D49, 0x4F7560, 0x6C917A];
const GREY: Ramp = [0x17181C, 0x232529, 0x33363C, 0x464A52, 0x5C616A, 0x7A808A];
const DRAB: Ramp = [0x1C1D1A, 0x2B2D28, 0x3D4038, 0x52564B, 0x6A6F61, 0x868B7C];
const INK: Ramp = [0x0E1012, 0x17191D, 0x22262B, 0x30353B, 0x40464D, 0x575E66];
/// Billiard cloth: it drinks the light.
pub fn felt(black: bool) -> Stuff {
    Stuff::new(if black { GREY } else { GREEN }, Weave::Cast).run(0.0).polish(0.02).edge(0.3).grain(0.7)
}
/// What it is covered with: the cloth one throws over a cage at night.
fn drape(black: bool) -> Stuff {
    Stuff::new(if black { INK } else { DRAB }, Weave::Cast).run(0.1).polish(0.02).edge(0.5).grain(0.55)
}
/// The nine leads: every one has a colour, so that one knows which of them it was.
pub fn lead(i: usize) -> Stuff {
    let plain = |r: Ramp| Stuff::new(r, Weave::Cast).run(0.0).polish(0.4).grain(0.3).edge(0.3);
    [
        plain([0x3A0E0C, 0x5E1712, 0x8A241B, 0xB23628, 0xD25340, 0xEE8A74]), plain([0x141416, 0x1E1E21, 0x2B2B2F, 0x3A3A3F, 0x4D4D53, 0x6A6A71]), plain([0x5A4A1A, 0x7E6821, 0xA6892B, 0xC9A83A, 0xE2C55C, 0xF4E093]),
        plain([0x6E6A62, 0x8E897F, 0xADA79B, 0xC6C1B4, 0xDBD6CA, 0xEEEBE2]), S::COPPER_PIPE, plain([0x12304A, 0x1C4666, 0x2A6088, 0x3D7CA8, 0x5E9BC4, 0x94C2DE]),
        plain([0x17351F, 0x22502E, 0x316D40, 0x458A55, 0x64A673, 0x96C8A1]), S::SINEW, plain([0x4A2410, 0x6E3717, 0x964D20, 0xB9662D, 0xD48747, 0xEDB37C]),
    ][i % 9]
}

/// A small picture, painted finer than the rest: four corners (left above, left below, right below, right above, for whoever looks at it from `out`), so many squares wide and high.
pub(super) fn fine(k: &mut Bench, c: [Vec3; 4], out: Vec3, w: i32, h: i32, m: Stuff, paint: impl FnOnce(&mut Tile)) {
    k.quad(c, Some(out), m);
    if k.dry { return; }
    let f = *k.faces.last().expect("it has just been made");
    let mut t = Tile::blank(w, h, m);
    paint(&mut t);
    k.tiles[f.tile as usize] = t;
    let (w, h) = (w as f32, h as f32);
    k.faces.last_mut().expect("it is still there").uv = [[0.0, 0.0], [0.0, h], [w, h], [w, 0.0]].map(|q| q.into());
}

/// By itself, for the way and for looking at.
fn alone(k: &mut Bench, s: &Spec) {
    make(k, s, [0.0; 3]);
}
/// Put one into a machine that works over it, about [`AT`]. Call it first of all: a hand can go only to what was made before it.
pub fn build(k: &mut Bench, s: &Spec) {
    build_at(k, s, AT);
    k.socket("in", GATE, [-1.0, 0.0, 0.0]);
    k.socket("out.0", AWAY, [-1.0, 0.0, 0.0]);
}
/// The same somewhere else, and without its two gates: for a machine to which it comes another way.
pub fn build_at(k: &mut Bench, s: &Spec, at: P3) {
    // (four hollows in the floor, one for each of its points: it always stands in the same place)
    for x in [-0.55f32, 0.55] { for z in [-0.36f32, 0.36] { k.lathe([at[0] + x, 0.0, at[2] + z], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.075, 0.010], [0.030, 0.014]], 8, S::IRON); } }
    make(k, s, at);
}

fn make(k: &mut Bench, s: &Spec, at: P3) {
    let black = s.house == 1;
    // (all of it is small, and rust begins at edges: as these stuffs come there would be nothing else to be seen of it)
    let bone = if black { S::BLACK_IRON.rust(0.06, 5.0) } else { S::BONE.rust(0.05, 5.0) };
    let brass = if black { S::STEEL } else { S::BRASS.rust(0.06, 4.0) };
    let cloth = felt(black);
    let on = |p: P3| [at[0] + p[0], at[1] + p[1], at[2] + p[2]];
    // ---- what it hangs from: a trolley with a drum in it, and two wires
    let trolley = k.part("cradle.trolley", on([RING[0], UNDER, 0.0]), |k| {
        k.cube([0.0, -0.17, 0.0], [0.44, 0.20, 0.10], S::IRON).panel(F::Sides, 0.03);
        for z in [-0.10f32, 0.10] { k.cube([0.0, -0.07, z], [0.40, 0.25, 0.030], S::IRON); k.cube([0.0, -0.175, z * 0.75], [0.34, 0.05, 0.06], S::IRON); }
        for (x, z) in [(-0.13f32, -0.075f32), (0.13, -0.075), (-0.13, 0.075), (0.13, 0.075)] { k.tube([x, 0.015, z - 0.018], [x, 0.015, z + 0.018], 0.055, 8, S::STEEL); }
        k.tube([-0.15, -0.31, 0.0], [0.15, -0.31, 0.0], 0.060, 8, S::COIL);
        for x in [-0.16f32, 0.16] { k.tube([x - 0.012, -0.31, 0.0], [x + 0.012, -0.31, 0.0], 0.095, 9, brass); }
    });
    // ---- the ring the ribs meet in, and the one lamp there is, in the middle of it
    let ring = k.part("cradle.ring", on(RING), |k| {
        let round: Vec<P3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; [a.cos() * 0.092, 0.0, a.sin() * 0.092] }).collect();
        k.pipe(&round, 0.016, 6, S::STEEL);
        for x in [-0.092f32, 0.092] { k.gut(&[(Vec3::new(x, 0.0, 0.0), 0.012), (Vec3::new(x * 1.15, 0.10, 0.0), 0.012), (Vec3::new(x * 0.9, 0.18, 0.0), 0.014)], 5, S::IRON); }
        k.beam([-0.11, 0.175, 0.0], [0.11, 0.175, 0.0], 0.035, 0.030, S::HAZARD);
        k.tube([0.0, 0.17, 0.0], [0.0, 0.0, 0.0], 0.008, 5, S::HOSE);
        k.lathe([0.0, 0.012, 0.0], [0.0, -1.0, 0.0], &[[0.018, 0.0], [0.055, 0.018], [0.060, 0.030]], 9, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
        k.lathe([0.0, -0.012, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.038, 0.026], [0.012, 0.050]], 7, if black { S::LAMP_COLD } else { S::LAMP_AMBER.dyed(0xFFE2B4, 0.7).lit(1.2) });
        k.lamp([0.0, -0.10, 0.0], if black { [0.62, 0.82, 1.0] } else { [1.0, 0.74, 0.42] }, 3.4);
    });
    for (n, x) in [("cradle.wire.a", -0.10f32), ("cradle.wire.b", 0.10)] {
        k.strand(n, (trolley, [x, -0.36, 0.0], [0.0, -1.0, 0.0]), (ring, [x, 0.18, 0.0], [0.0, 1.0, 0.0]), WIRE, 1, 0.0085, 4, false, [0.0, 0.0, 0.0], S::STEEL);
    }
    let root = k.bone("cradle", on([0.0; 3]));
    k.on(root, |k| body(k, s, bone, brass, cloth));
}
/// How long the two wires are when it hangs from its rail: as long as they were made. When it is let down they are drawn longer.
const WIRE: f32 = UNDER - 0.36 - RING[1] - 0.18;

/// The table itself, on the part that is all of it.
fn body(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff, cloth: Stuff) {
    let black = s.house == 1;
    let dark = S::BLACK_IRON.rust(0.08, 6.0).run(0.2);
    // ---- the keel, on four brass points
    k.loft(&[([-0.90, 0.250, 0.0], [0.045, 0.055], 2.4), ([-0.76, 0.160, 0.0], [0.15, 0.11], 2.8), ([-0.36, 0.110, 0.0], [0.27, 0.13], 3.2), ([0.36, 0.110, 0.0], [0.27, 0.13], 3.2), ([0.76, 0.160, 0.0], [0.15, 0.11], 2.8), ([0.90, 0.250, 0.0], [0.045, 0.055], 2.4)], [1.0, 0.0, 0.0], 8, dark);
    for x in [-0.55f32, 0.55] {
        k.gut(&[(Vec3::new(x, 0.092, -0.40), 0.030), (Vec3::new(x, 0.112, -0.18), 0.045), (Vec3::new(x, 0.112, 0.18), 0.045), (Vec3::new(x, 0.092, 0.40), 0.030)], 6, dark);
        for z in [-0.36f32, 0.36] { k.lathe([x, 0.078, z], [0.0, -1.0, 0.0], &[[0.026, -0.02], [0.034, 0.006], [0.030, 0.026], [0.004, 0.070]], 7, brass); }
    }
    k.gut(&[(Vec3::new(0.02, 0.10, -0.40), 0.026), (Vec3::new(0.02, 0.10, 0.0), 0.040), (Vec3::new(0.0, 0.10, 0.40), 0.026)], 6, dark);
    // ---- the ribs
    for (i, [foot, bend, _]) in RIBS.into_iter().enumerate() {
        let (a, b) = (Vec3::from(foot), Vec3::from(bend));
        // (one was broken once, and what it was mended with is copper)
        let m = if i == 4 { if black { S::PLATE_RUST } else { S::COPPER_PIPE } } else { bone };
        let q = k.part(&format!("cradle.rib{i}"), foot, |k| {
            let to = b - a;
            let out = Vec3::new(to.x * 0.25, 0.0, if i == 6 { 0.0 } else { foot[2].signum() * 0.055 }) + if i == 6 { Vec3::X * 0.05 } else { Vec3::ZERO };
            k.gut(&[(Vec3::new(0.0, -0.03, 0.0), 0.040), (to * 0.12, 0.034), (to * 0.45 + out, 0.025), (to * 0.85 + out * 0.4, 0.027), (to, 0.031)], 6, bone);
            k.tube((to - Vec3::X * 0.030).into(), (to + Vec3::X * 0.030).into(), 0.021, 6, S::STEEL);
        });
        // its upper half turns about an axis of its own: so far, and its tip is on the floor
        let (axis, _) = fall(i);
        let tip = ring_at(i) - b;
        k.on(q, |k| k.within(Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, axis), b - a), |k| {
            let t = k.bone(&format!("cradle.tip{i}"), [0.0; 3]);
            let back = Quat::from_rotation_arc(Vec3::Z, axis).inverse();
            k.on(t, |k| {
                let p = |u: f32, o: f32| back * (tip * u + bulge(i) * o);
                k.gut(&[(p(0.0, 0.0), 0.029), (p(0.22, 0.05), 0.023), (p(0.55, 0.085), 0.021), (p(0.84, 0.05), 0.016), (p(1.0, 0.0), 0.006)], 6, m);
                if m != bone { k.gut(&[(p(0.70, 0.075), 0.022), (p(0.84, 0.05), 0.017), (p(1.0, 0.0), 0.006)], 6, bone); }
                k.gut(&[(p(0.04, 0.05), 0.005), (p(0.40, 0.125), 0.010), (p(0.80, 0.085), 0.004)], 4, S::SINEW);
            });
        }));
    }
    // ---- the table: a leg of bone with three claws, a top with cloth, a groove for the leads
    k.gut(&[(Vec3::new(-0.17, 0.12, 0.0), 0.075), (Vec3::new(-0.16, 0.26, 0.0), 0.043), (Vec3::new(-0.18, 0.50, 0.0), 0.037), (Vec3::new(-0.17, 0.68, 0.0), 0.060)], 7, bone);
    for (x, z) in [(-0.24f32, 0.18f32), (-0.22, -0.20), (0.25, -0.02)] { k.gut(&[(Vec3::new(-0.17, 0.58, 0.0), 0.030), (Vec3::new(-0.17 + x * 0.55, 0.66, z * 0.55), 0.027), (Vec3::new(-0.17 + x, 0.745, z), 0.017)], 5, bone); }
    k.cube([-0.17, 0.762, 0.0], [0.72, 0.036, 0.68], dark).band(F::Sides, 0.0, 0.031, brass);
    k.cube([-0.17, 0.770, 0.0], [0.66, 0.032, 0.62], cloth);
    k.cube([-0.17, 0.7715, 0.0], [0.70, 0.032, 0.088], S::PLATE_DARK).clad(F::Top, S::OIL);
    for (x, z) in [(-0.515f32, -0.325f32), (0.175, -0.325), (-0.515, 0.325), (0.175, 0.325)] { k.lathe([x, 0.775, z], [0.0, 1.0, 0.0], &[[0.016, 0.0], [0.018, 0.008], [0.004, 0.018]], 6, brass); }
    // the zinc at its edge: number, road, name. (Whoever can write writes on it: `cradle.zinc`)
    let z = |x: f32, y: f32| Vec3::new(-0.17 + x, 0.722 + y, -0.346 - y * 0.12);
    k.cube([-0.17, 0.722, -0.340], [0.36, 0.080, 0.010], S::STEEL);
    let (n, road) = (k.dice.int(1004, 8931), ["KENNELS", "PLATE", "PARLOUR", "MEWS", "PROOF", "LAMPS", "GLOVES"][k.dice.below(7)]);
    fine(k, [z(0.17, 0.036), z(0.17, -0.036), z(-0.17, -0.036), z(-0.17, 0.036)], Vec3::NEG_Z, 68, 14, S::STEEL.rust(0.05, 6.0), |t| {
        let ink: Rgba = [28, 26, 26, 255];
        for x in 1..t.w - 1 { t.put(x, 1, ink); t.put(x, t.h - 2, ink); }
        t.write(3, 4, &n.to_string(), 1, ink);
        t.write(t.w - 3 - road.len() as i32 * 4, 4, road, 1, if black { [170, 26, 18, 255] } else { ink });
    });
    k.socket("cradle.zinc", [-0.17, 0.722, -0.350], [0.0, 0.0, -1.0]);
    k.socket("cradle.felt", [FELT[0], FELT[1], FELT[2]], [0.0, 1.0, 0.0]);
    // ---- behind it, for what is too large for the cloth: a stem, and two hooks
    k.gut(&[(Vec3::new(-0.04, 0.10, 0.16), 0.034), (Vec3::new(-0.05, 0.20, 0.52), 0.028), (Vec3::new(-0.06, 0.62, 0.80), 0.025), (Vec3::new(-0.06, 1.10, 0.80), 0.022), (Vec3::new(-0.06, 1.60, 0.78), 0.016)], 6, dark);
    for (i, h) in HOOKS.into_iter().enumerate() {
        let c = Vec3::from(h);
        k.gut(&[(c + Vec3::new(0.0, 0.06, 0.09), 0.015), (c + Vec3::new(0.0, -0.02, 0.06), 0.016), (c + Vec3::new(0.0, -0.035, 0.0), 0.015), (c + Vec3::new(0.0, 0.0, -0.045), 0.012), (c + Vec3::new(0.0, 0.045, -0.050), 0.005)], 6, S::STEEL);
        k.socket(&format!("cradle.hook{i}"), h, [0.0, 1.0, 0.0]);
    }
    neck(k, bone, brass, black);
    chair(k, bone, brass, black);
    leads(k, black);
    cloths(k, black);
    if black { card(k); }
    // ---- the sheet: whoever it is, from the side, as what they are going to be
    k.part("cradle.sheet", [-0.27, 0.789, -0.17], |k| {
        let q = Quat::from_rotation_y(0.12);
        let c = |x: f32, z: f32| q * Vec3::new(x, 0.0, z);
        // (the right way up for whoever sits on the chair)
        fine(k, [c(-0.105, 0.075), c(0.105, 0.075), c(0.105, -0.075), c(-0.105, -0.075)], Vec3::Y, 30, 42, S::SHELL, sheet);
    });
}
/// In the black house nobody asks aloud: a card stands up at the edge of the cloth. (Whoever can write puts the words on it that are said elsewhere: `cradle.words`)
fn card(k: &mut Bench) {
    k.part_r("cradle.card", [-0.40, 0.790, 0.300], [0.0, -38.0, 0.0], |k| {
        k.cube([0.0, 0.0, 0.052], [0.20, 0.006, 0.110], S::STEEL);
        let c = |x: f32, z: f32| Vec3::new(x, -0.0045, z);
        // (it lies on its face, and is read when it stands)
        fine(k, [c(0.095, 0.103), c(0.095, 0.002), c(-0.095, 0.002), c(-0.095, 0.103)], Vec3::NEG_Y, 40, 21, S::SHELL, |t| {
            let (paper, ink, red): (Rgba, Rgba, Rgba) = ([206, 202, 192, 255], [22, 22, 26, 255], [156, 22, 18, 255]);
            for y in 0..t.h { for x in 0..t.w { let e = x == 0 || y == 0 || x == t.w - 1 || y == t.h - 1; t.put(x, y, if e { ink } else { paper }); } }
            t.write(9, 4, "PLEASE", 1, red);
            for (y, w) in [(12, 26), (15, 30), (18, 14)] { for x in 0..w { if x % 7 != 6 { t.put(5 + x, y, ink); } } }
        });
        k.socket("cradle.words", [0.0, -0.006, 0.052], [0.0, -1.0, 0.0]);
    });
}
/// How the upper half of a rib falls: about which axis, and so many degrees, until its tip is on the floor.
fn fall(i: usize) -> (Vec3, f32) {
    let b = Vec3::from(RIBS[i][1]);
    let (up, down) = ((ring_at(i) - b).normalize(), (Vec3::from(RIBS[i][2]) - b).normalize());
    if i == 6 { return ((up + down).normalize(), 180.0); }
    (up.cross(down).normalize(), up.dot(down).clamp(-1.0, 1.0).acos().to_degrees())
}
/// Where the tip of a rib is in the ring.
fn ring_at(i: usize) -> Vec3 {
    let e = Vec3::from(RIBS[i][1]) - Vec3::from(RING);
    let a = e.z.atan2(e.x);
    Vec3::from(RING) + Vec3::new(a.cos() * 0.062, 0.03, a.sin() * 0.062)
}
fn bulge(i: usize) -> Vec3 {
    let b = Vec3::from(RIBS[i][1]);
    if i == 6 { Vec3::new(0.7, 0.6, 0.0) } else { Vec3::new(b.x * 0.5, 0.5, b.z.signum()).normalize() }
}

/// Seven vertebrae, and a brass cup on them.
fn neck(k: &mut Bench, bone: Stuff, brass: Stuff, black: bool) {
    let one = throat::vertebra(k, bone);
    let line = [Vec3::new(-0.800, 0.24, 0.0), Vec3::new(-0.845, 0.44, 0.0), Vec3::new(-0.800, 0.70, 0.0), Vec3::new(-0.725, 0.90, 0.0), Vec3::new(CUP[0], 1.06, 0.0)];
    let soft = crate::shapes::curve(&line, 5);
    let long: f32 = soft.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let put = |k: &mut Bench, one: &Cast, i: usize, from: Vec3| {
        let (c, d) = crate::shapes::along(&soft, long * (i as f32 + 0.5) / 7.0);
        let w = 0.205 - 0.010 * i as f32;
        // (its spurs look to the street)
        let z = (Vec3::NEG_X - d * d.dot(Vec3::NEG_X)).normalize();
        k.put(one, Affine3A::from_mat3_translation(Mat3::from_cols(d.cross(z), d, z) * Mat3::from_diagonal(Vec3::new(w, long / 7.0 * 1.06, w)), c - from));
    };
    let sinew = |k: &mut Bench, a: usize, b: usize, from: Vec3, z: f32| {
        let v: Vec<(Vec3, f32)> = (0..5).map(|i| { let u = (a as f32 + (b - a) as f32 * i as f32 / 4.0) / 7.0; let (c, d) = crate::shapes::along(&soft, long * u); let x = (Vec3::X - d * d.x).normalize(); (c + x * 0.070 + Vec3::Z * z - from, if i == 0 || i == 4 { 0.006 } else { 0.013 }) }).collect();
        k.gut(&v, 5, S::SINEW_DARK);
    };
    let foot = Vec3::new(-0.80, 0.24, 0.0);
    let q = k.part("cradle.neck", foot.into(), |k| {
        k.lathe([0.0, -0.09, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.105, 0.045], [0.085, 0.085]], 9, S::BLACK_IRON.rust(0.05, 5.0));
        for i in 0..4 { put(k, &one, i, foot); }
        for z in [-0.045f32, 0.045] { sinew(k, 0, 4, foot, z); }
    });
    let (mid, _) = crate::shapes::along(&soft, long * 4.0 / 7.0);
    k.on(q, |k| k.part("cradle.nod", (mid - foot).into(), |k| {
        for i in 4..7 { put(k, &one, i, mid); }
        for z in [-0.040f32, 0.040] { sinew(k, 4, 7, mid, z); }
        let c = Vec3::from(CUP) - mid;
        k.lathe((c - Vec3::Y * 0.125).into(), [0.0, 1.0, 0.0], &[[0.044, 0.0], [0.052, 0.018], [0.040, 0.034], [0.078, 0.060], [0.112, 0.096], [0.118, 0.125], [0.104, 0.125], [0.080, 0.088]], 12, brass);
        // two claws that keep it from being shaken off, at the corners of the jaw
        for z in [-1.0f32, 1.0] { k.gut(&[(c + Vec3::new(-0.055, -0.055, z * 0.085), 0.012), (c + Vec3::new(-0.090, 0.010, z * 0.135), 0.012), (c + Vec3::new(-0.070, 0.085, z * 0.165), 0.007), (c + Vec3::new(-0.040, 0.120, z * 0.158), 0.003)], 5, bone); }
        k.cube((c + Vec3::new(0.108, -0.028, 0.0)).into(), [0.016, 0.034, 0.075], if black { S::PLATE_DARK } else { S::ENAMEL });
        k.socket("cradle.cup", c.into(), [0.0, 1.0, 0.0]);
        // what holds a neck in it: a quarter turn
        k.part("cradle.lock", (c - Vec3::Y * 0.010).into(), |k| {
            k.lathe([0.0, -0.014, 0.0], [0.0, 1.0, 0.0], &[[0.116, 0.0], [0.128, 0.006], [0.128, 0.022], [0.112, 0.030]], 12, S::STEEL);
            for i in 0..4 { let a = i as f32 / 4.0 * TAU + 0.5; k.cube_r([a.cos() * 0.130, 0.0, a.sin() * 0.130], [0.030, 0.020, 0.040], [0.0, -a.to_degrees(), 0.0], S::STEEL); }
        });
    }));
}

/// An iron chair on a screw, like the stool before a piano.
fn chair(k: &mut Bench, bone: Stuff, brass: Stuff, black: bool) {
    let hide = if black { S::RUBBER } else { S::HIDE };
    let iron = S::BLACK_IRON.rust(0.05, 5.0).run(0.2);
    k.lathe([CHAIR[0], 0.10, 0.0], [0.0, 1.0, 0.0], &[[0.13, 0.0], [0.125, 0.035], [0.070, 0.060]], 9, S::BLACK_IRON.rust(0.05, 5.0));
    let turns = k.bone("cradle.chair", CHAIR);
    k.on(turns, |k| {
        k.lathe([0.0, -0.005, 0.0], [0.0, 1.0, 0.0], &[[0.060, 0.0], [0.055, 0.040], [0.040, 0.10]], 8, S::IRON);
        k.part("cradle.seat", [0.0, STOOL, 0.0], |k| {
            // (the screw it goes up and down by)
            k.tube([0.0, -0.34, 0.0], [0.0, -0.02, 0.0], 0.024, 6, S::ROD);
            k.lathe([0.0, -0.045, 0.0], [0.0, 1.0, 0.0], &[[0.050, 0.0], [0.17, 0.022], [0.195, 0.030], [0.195, 0.045]], 12, iron).clad(F::Top, hide);
            // a back of two hoops and a slat, lower than what leans on it
            for z in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(0.12, -0.015, z * 0.13), 0.012), (Vec3::new(0.185, 0.14, z * 0.145), 0.012), (Vec3::new(0.215, 0.30, z * 0.115), 0.012), (Vec3::new(0.222, 0.375, z * 0.045), 0.012), (Vec3::new(0.222, 0.385, 0.0), 0.012)], 6, iron); }
            k.gut(&[(Vec3::new(0.150, -0.01, 0.0), 0.014), (Vec3::new(0.190, 0.16, 0.0), 0.024), (Vec3::new(0.220, 0.37, 0.0), 0.012)], 6, bone);
            for z in [-0.135f32, 0.135] { k.bolt([0.188, 0.15, z], [-1.0, 0.0, 0.0], 0.010, brass); }
        });
    });
    // ---- what their feet stand on, side by side, and a strap over them
    k.cube([0.15, 0.176, 0.0], [0.30, 0.018, 0.27], hide);
    k.part("cradle.loop", [0.105, 0.188, 0.135], |k| {
        k.gut(&[(Vec3::new(0.0, -0.004, 0.0), 0.007), (Vec3::new(0.0, 0.055, -0.030), 0.010), (Vec3::new(0.0, 0.070, -0.135), 0.010), (Vec3::new(0.0, 0.055, -0.240), 0.010), (Vec3::new(0.0, -0.004, -0.270), 0.007)], 5, S::HIDE);
        k.cube([0.0, 0.048, -0.245], [0.030, 0.024, 0.012], brass);
    });
    // ---- and one over each wrist
    for (n, z) in [("cradle.strap.l", 1.0f32), ("cradle.strap.r", -1.0)] {
        k.part(n, [0.145, 0.786, z * (0.145 + 0.050)], |k| {
            k.gut(&[(Vec3::ZERO, 0.007), (Vec3::new(0.0, 0.052, -z * 0.012), 0.011), (Vec3::new(0.0, 0.066, -z * 0.050), 0.012), (Vec3::new(0.0, 0.052, -z * 0.088), 0.011), (Vec3::new(0.0, 0.0, -z * 0.100), 0.007)], 5, S::HIDE);
            k.cube([0.0, 0.040, -z * 0.095], [0.026, 0.022, 0.012], brass);
        });
    }
}

/// So many pieces to a strand of leads, from the cup to the cloth and from the cloth to the other neck; and how long they are.
const A: (usize, f32) = (3, 0.44);
const B: (usize, f32) = (4, 0.56);
/// The leads: three by three, because so many of them would cost too much otherwise; in every strand each goes its own way.
fn leads(k: &mut Bench, black: bool) {
    let brass = if black { S::STEEL } else { S::BRASS };
    let root = k.now();
    let nod = k.bones.iter().rposition(|b| b.name == "cradle.nod").expect("it has been made") as Id;
    // the collar on what she was, with nine holes for them: it rides on that neck, wherever that is
    let collar = k.part("cradle.collar", [0.50, 1.02, 0.0], |k| {
        k.lathe([0.0, -0.014, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.004], [0.072, 0.0], [0.082, 0.008], [0.082, 0.026], [0.070, 0.036], [0.046, 0.034], [0.030, 0.016]], 12, S::STEEL);
        for i in 0..9 { let a = i as f32 / 9.0 * TAU; k.tube([a.sin() * 0.058, 0.026, -a.cos() * 0.058], [a.sin() * 0.058, 0.046, -a.cos() * 0.058], 0.008, 5, brass); }
    });
    let c = { let mut x = Affine3A::IDENTITY; let mut b = nod; while b != root { x = k.bones[b as usize].rest * x; b = k.bones[b as usize].on; } x.inverse().transform_point3(CUP.into()) };
    for i in 0..3 {
        let z = [-0.030f32, 0.0, 0.030][i];
        let m = [lead(i * 3), lead(i * 3 + 1), lead(i * 3 + 2)];
        strand(k, &format!("cradle.lead.a{i}"), (nod, c + Vec3::new(0.030, -0.100, z * 1.5), Vec3::new(0.55, -0.8, 0.0)), (root, Vec3::new(-0.505, 0.794, z), Vec3::new(-0.8, 0.35 + 0.1 * i as f32, z * 2.0)), A.1 + 0.03 * i as f32, A.0, 0.0085, m, i as u64);
        let a = (i as f32 - 1.0) * 0.9;
        strand(k, &format!("cradle.lead.b{i}"), (root, Vec3::new(0.165, 0.794, z), Vec3::new(0.8, 0.30 + 0.1 * i as f32, 0.0)), (collar, Vec3::new(a.sin() * 0.058, 0.040, -a.cos() * 0.058), Vec3::new(a.sin() * 0.55, 0.55, -a.cos() * 0.9)), B.1 - 0.06 + 0.05 * i as f32, B.0, 0.0095, m, 7 + i as u64);
    }
    // and where they lie in the groove
    k.part("cradle.laid", [0.0, 0.7885, 0.0], |k| for i in 0..9 {
        let z = -0.036 + 0.009 * i as f32;
        k.beam([-0.515, 0.0015, z], [0.175, 0.0015, z + 0.0015 * ((i * 5 % 3) as f32 - 1.0)], 0.0065, 0.005, lead([0, 3, 6, 1, 4, 7, 2, 5, 8][i]));
    });
}
/// Three leads that go the same way, loosely, from one place to another: so many pieces, and so thick each.
#[allow(clippy::too_many_arguments)]
pub fn strand(k: &mut Bench, name: &str, a: (Id, Vec3, Vec3), b: (Id, Vec3, Vec3), long: f32, links: usize, r: f32, m: [Stuff; 3], seed: u64) {
    let l = long / links as f32;
    let ids: Vec<Id> = (0..links).map(|i| k.free_bone(format!("{name}.{i}"))).collect();
    let off = |j: usize, at: f32| { let a = j as f32 / 3.0 * TAU + stir(at * 1.3, seed * 7 + j as u64) * 1.5; let far = r * (1.45 + 0.75 * stir(at * 0.9, seed * 11 + j as u64)); Vec3::new(a.cos() * far, 0.0, a.sin() * far) };
    for (i, q) in ids.iter().enumerate() {
        k.on(*q, |k| for (j, m) in m.iter().enumerate() { k.gut(&[(off(j, i as f32) - Vec3::Y * l * 0.54, r * 0.62), (off(j, i as f32 + 0.5), r * 0.62), (off(j, i as f32 + 1.0) + Vec3::Y * l * 0.54, r * 0.62)], 4, *m); });
    }
    k.joins.push(Join::Cord(Cord { links: ids, a, b, long, stiff: 0.75, hang: 0.9, chain: false, live: 0.003 }));
}

/// What is thrown over the one, and over the other.
fn cloths(k: &mut Bench, black: bool) {
    let m = drape(black);
    let round = |c: Vec3, wide: [f32; 2], folds: f32, seed: u64| -> Vec<Vec3> {
        (0..14).map(|i| { let a = i as f32 / 14.0 * TAU; let f = 1.0 + folds * (if i % 2 == 0 { 1.0 } else { -1.0 }) + folds * 0.7 * stir(i as f32 * 0.8, seed); c + Vec3::new(a.cos() * wide[0] * f, 0.0, a.sin() * wide[1] * f) }).collect()
    };
    // over a hoop, so that it touches nobody
    k.part("cradle.cloth.cup", CUP, |k| {
        let v = |y: f32, r: f32, f: f32, q: u64| round(Vec3::new(0.0, y, 0.0), [r, r], f, q);
        k.skin(&[v(0.560, 0.030, 0.0, 1), v(0.545, 0.150, 0.01, 1), v(0.480, 0.270, 0.03, 1), v(0.300, 0.325, 0.05, 1), v(0.080, 0.345, 0.075, 2), v(-0.140, 0.365, 0.11, 3), v(-0.230, 0.350, 0.14, 4)], [true, false], m);
        k.lathe([0.0, 0.555, 0.0], [0.0, 1.0, 0.0], &[[0.026, 0.0], [0.030, 0.014], [0.010, 0.030], [0.018, 0.046], [0.004, 0.060]], 7, if black { S::STEEL } else { S::BRASS });
    });
    // over the chair, and whoever sits on it: down to their shins
    k.part("cradle.cloth.chair", CHAIR, |k| {
        let v = |x: f32, y: f32, a: f32, b: f32, f: f32, q: u64| round(Vec3::new(x, y, 0.0), [a, b], f, q);
        k.skin(&[v(0.0, 0.930, 0.040, 0.05, 0.0, 5), v(0.0, 0.915, 0.105, 0.12, 0.01, 5), v(-0.01, 0.830, 0.150, 0.255, 0.02, 5), v(-0.03, 0.640, 0.240, 0.300, 0.04, 6), v(-0.12, 0.470, 0.380, 0.300, 0.05, 6), v(-0.14, 0.300, 0.430, 0.305, 0.07, 7), v(-0.12, 0.120, 0.440, 0.325, 0.11, 8)], [true, false], m);
    });
}
/// The Tailor's copy: a body drawn from the side in two inks, dotted lines, a number. (Whoever knows who it is draws another over it.)
fn sheet(t: &mut Tile) {
    let paper: [Rgba; 2] = [[150, 176, 148, 255], [138, 165, 138, 255]];
    for y in 0..t.h { for x in 0..t.w { let e = x == 0 || y == 0 || x == t.w - 1 || y == t.h - 1; t.put(x, y, if e { [96, 122, 100, 255] } else { paper[((x * 7 + y * 13) % 11 == 0) as usize] }); } }
    let (ink, red): (Rgba, Rgba) = ([34, 44, 40, 255], [150, 44, 34, 255]);
    let mut line = |a: (i32, i32), b: (i32, i32), c: Rgba, every: i32| { let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1); for i in 0..=n { if every > 0 && i % every == every - 1 { continue; } t.put(a.0 + (b.0 - a.0) * i / n, a.1 + (b.1 - a.1) * i / n, c); } };
    line((3, 4), (17, 4), ink, 0);
    line((3, 6), (12, 6), ink, 3);
    for (a, b) in [((13, 11), (18, 11)), ((18, 11), (18, 16)), ((18, 16), (13, 16)), ((13, 16), (13, 11)), ((15, 17), (15, 26)), ((15, 18), (9, 21)), ((9, 21), (5, 20)), ((15, 26), (9, 27)), ((9, 27), (9, 33))] { line(a, b, ink, 0); }
    for (a, b) in [((20, 13), (27, 13)), ((19, 24), (27, 24)), ((4, 35), (26, 35))] { line(a, b, red, 2); }
    line((3, 38), (22, 38), ink, 4);
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// Call it in a machine's habit. With nothing going on in the machine there is no table in it; and of all that is only there sometimes nothing is there.
pub fn habit(rig: &Rig, p: &mut Pose, n: &Now) {
    lives(rig, p, n);
    if n.t.is_none() {
        for b in ["cradle", "cradle.ring", "cradle.trolley"] { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
        if let Some(l) = lamp_on(rig, "cradle.ring") { p.lamp[l] = 0.0; }
        for l in ["cradle.over", "cradle.idle"].into_iter().filter_map(|b| lamp_on(rig, b)) { p.lamp[l] *= LOW + 0.05 * stir(n.clock * 5.0, n.seed as u64 ^ 11); }
    }
}
/// What a machine at the table practises by itself, one thing after another (`act`, each so many seconds long), over a habit that has said how everything is at rest. It takes breath first: where one table
/// comes after the other there is no time for such things. When there is work it lets go of what it is at within a second; but whatever is `heavy` (a door, a wheel) takes its time over that, and over
/// beginning again. (In the score those are [`cradle::heavy`].)
#[allow(clippy::too_many_arguments)]
pub fn practises(rig: &Rig, s: &Spec, p: &mut Pose, n: &Now, id: &str, secs: f32, heavy: &[&str], act: &dyn Fn(&mut Score, u64)) {
    let mut m = *n;
    // (`empty` below nought: somebody is in it, and so many seconds, and one, there had been nobody before: `Now::clocks`)
    match n.t {
        Some(_) => if n.clocks.empty < -1.0 && -1.0 - n.clocks.empty < BREATH { return },
        None if n.clocks.empty >= 0.0 => { if n.clocks.empty < BREATH { return } m.clocks.empty -= BREATH; }
        None => {}
    }
    let still = p.clone();
    porter_idle::plays(rig, s, p, &m, id, secs, act, &|_| {});
    if heavy.is_empty() { return; }
    // ---- how far what is heavy has got away from it, or into it; and to what: where it stood when there was work, and where it is going to stand once it has caught up. For if that went on turning
    // meanwhile, there would be a moment at which the other way round is the shorter one
    let (far, run) = match n.t {
        Some(t) => (1.0 - since(t, WEIGHS, 1.0), n.run - t),
        None if m.clocks.empty >= 0.0 => (since(m.clocks.empty, WEIGHS, 1.0), n.run + (WEIGHS - m.clocks.empty).max(0.0)),
        None => (1.0, n.run),
    };
    if far <= 0.0 || far >= 1.0 && n.t.is_none() { return; }
    let mut q = still.clone();
    idle::acts(rig, s, &mut q, &Now { run, ..m }, id, secs, act);
    for b in heavy { let i = rig.bone(b) as usize; p.turn[i] = still.turn[i].slerp(q.turn[i], far); }
}
/// A hand of the machine's comes round an arm of theirs that runs `along` where it takes it: this turns it so that the arm lies across its palm, its fingers on the side of the hall. (Where it goes is
/// for whoever calls it, and so is how far it shuts: [`GRIP`].)
pub fn round_an_arm(s: &mut Score, rig: &Rig, h: &Hand, long: f32, there: Vec3, way: Vec3, along: Vec3) {
    let way = way.normalize_or(Vec3::NEG_Y);
    let deg = crate::phrases::across_palm(rig, h.arm, there, way, along, Vec3::NEG_Z);
    // (never the long way round)
    let was = s.rolled_to(h.arm);
    s.point(h, Way::Dir(way), long);
    s.roll(h, deg + 360.0 * ((was - deg) / 360.0).round(), long, Ease::Soft);
}
/// So far open is a hand of the machine's that has an arm in it: shut further, its fingers would meet in the middle of it.
pub const GRIP: f32 = 0.34;
/// How long what is heavy takes to come home when there is work, in seconds; and how long it is quiet after a table has gone, before it begins to practise.
const WEIGHS: f32 = 4.0;
const BREATH: f32 = 3.0;
/// Such a part belongs to the score as every other that is [`Score::mine`]; but it is let come home first. In the end it has to stand as it stood.
pub fn heavy(s: &mut Score, b: Id) {
    s.over_from(b, 0.0, WEIGHS + 0.2);
}
/// How low the lamp of a machine burns while nobody sits there.
const LOW: f32 = 0.50;
/// A shade on a cord, for a machine that has no light of its own; and it is for the machine to see that there is something for the cord to hang from, and that it hangs in nobody's way. It burns low as long as there
/// is no table. `works`: this is the one that the work is done by, and it is lit as the table is opened, while the table's own goes up and out of the way ([`Table::comes`]), and the other way round when it goes ([`Table::goes`]).
/// Otherwise it goes out for that long, and the table's own stays over the cloth. So there is never more than one alight.
pub fn lamp(k: &mut Bench, s: &Spec, at: P3, cord: f32, reach: f32, works: bool) {
    let black = s.house == 1;
    k.tube([at[0], at[1] + 0.045, at[2]], [at[0], at[1] + cord, at[2]], 0.009, 5, S::HOSE);
    k.part(if works { "cradle.over" } else { "cradle.idle" }, at, |k| {
        k.lathe([0.0, 0.055, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.032, 0.028], [0.126, 0.086], [0.138, 0.118]], 11, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
        k.lathe([0.0, -0.030, 0.0], [0.0, -1.0, 0.0], &[[0.034, 0.0], [0.046, 0.032], [0.014, 0.060]], 8, if black { S::LAMP_COLD } else { S::LAMP_AMBER.dyed(0xFFE2B4, 0.7).lit(1.2) });
        k.lamp([0.0, -0.15, 0.0], if black { [0.62, 0.82, 1.0] } else { [1.0, 0.76, 0.45] }, reach);
    });
}
/// Which lamp of the machine is on such a part.
pub(super) fn lamp_on(rig: &Rig, part: &str) -> Option<usize> {
    let r = rig.has(part)?;
    rig.lamps.iter().position(|l| l.bone == r)
}
fn lives_alone(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    lives(rig, p, n);
    // (on its way it hangs back, and swings after: about the rail)
    let (a, b) = (n.lean[0].to_radians(), n.lean[1].to_radians());
    for (q, high) in [("cradle", 0.0), ("cradle.ring", RING[1])] {
        let q = rig.bone(q);
        p.turn(q, Vec3::Z, n.lean[0]);
        p.turn(q, Vec3::X, n.lean[1]);
        let far = UNDER - high;
        p.slide(q, Vec3::new(a.sin() * far, far * (1.0 - a.cos() * b.cos()), -b.sin() * far));
    }
}
fn lives(rig: &Rig, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    for b in ["cradle.cloth.cup", "cradle.cloth.chair"] { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
    // the neck she stands on gives a little, as anything does on seven vertebrae
    p.turn(rig.bone("cradle.neck"), Vec3::Z, stir(n.clock * 0.31, s ^ 3) * 0.9);
    p.turn(rig.bone("cradle.nod"), Vec3::Z, stir(n.clock * 0.42, s ^ 5) * 1.6);
    p.turn(rig.bone("cradle.nod"), Vec3::X, stir(n.clock * 0.37, s ^ 7) * 1.4);
    if let Some(l) = lamp_on(rig, "cradle.ring") { p.lamp[l] *= 0.92 + 0.08 * stir(n.clock * 6.0, s ^ 9); }
}

// ------------------------------------------------------------------------------------------------ in a score

/// Its parts, by number, and where whoever is at it is.
#[derive(Clone, Copy, Debug)]
pub struct Table {
    pub root: Id,
    pub ring: Id,
    pub trolley: Id,
    pub neck: Id,
    pub nod: Id,
    pub lock: Id,
    pub chair: Id,
    pub stool: Id,
    pub collar: Id,
    pub laid: Id,
    pub sheet: Id,
    /// over their wrists, theirs left and right; and over their feet
    pub straps: [Id; 2],
    pub loops: Id,
    pub cup_cloth: Id,
    pub chair_cloth: Id,
    /// the machine has nothing to work by: the table's own lamp stays over the cloth
    pub lit: bool,
    ribs: [Id; 7],
    tips: [Id; 7],
    /// where its middle stands in this machine
    pub at: Vec3,
    pub sits: Sitting,
    /// is there a head for the cup, a trunk for the chair, an arm to the left, to the right?
    pub she: bool,
    pub trunk: bool,
    pub arms: [bool; 2],
    /// how she takes it
    pub temper: Temper,
    /// which stop on its road this is, counted on through the street floor, as the job has it (nought: it does not say): what [`Deed::Serve`] says when the thing is so far
    pub stop: u8,
    tall: f32,
}
impl Table {
    pub fn of(rig: &Rig, j: &Job) -> Table {
        let b = |n: &str| rig.bone(n);
        let has = |p: Part| j.has & p.bit() != 0;
        Table {
            root: b("cradle"), ring: b("cradle.ring"), trolley: b("cradle.trolley"), neck: b("cradle.neck"), nod: b("cradle.nod"), lock: b("cradle.lock"), chair: b("cradle.chair"), stool: b("cradle.seat"),
            collar: b("cradle.collar"), laid: b("cradle.laid"), sheet: b("cradle.sheet"), straps: [b("cradle.strap.l"), b("cradle.strap.r")], loops: b("cradle.loop"), cup_cloth: b("cradle.cloth.cup"), chair_cloth: b("cradle.cloth.chair"),
            // (the small one under somebody's chin does not count)
            lit: rig.lamps.iter().all(|l| l.reach < 2.5 || ["cradle.ring", "cradle.idle"].iter().any(|n| rig.has(n) == Some(l.bone))),
            ribs: std::array::from_fn(|i| b(&format!("cradle.rib{i}"))), tips: std::array::from_fn(|i| b(&format!("cradle.tip{i}"))),
            at: rig.bones[b("cradle") as usize].rest.translation.into(), sits: sits(j.tall), she: has(Part::Head), trunk: has(Part::Torso), arms: [has(Part::Torso) && has(Part::ArmL), has(Part::Torso) && has(Part::ArmR)],
            temper: j.temper(crate::dice::Dice::new(j.seed ^ 0x7E3).f()), stop: j.place, tall: j.tall,
        }
    }
    /// The same table, as if she were there or not, and what she was. (For whatever asks after them: while she is whole, or somewhere else, there is nobody in the cup.)
    pub fn with(&self, she: bool, trunk: bool) -> Table {
        Table { she, trunk, ..*self }
    }
    /// A place on it, measured from the floor under its middle.
    pub fn on(&self, p: P3) -> Spot {
        Spot::On(self.root, p.into())
    }
    /// The same in the room of the machine, as long as it stands.
    pub fn there(&self, p: P3) -> Vec3 {
        self.at + Vec3::from(p)
    }
    /// The end of her neck; between her eyes; and where whoever sits over there had theirs.
    pub fn cup(&self, rig: &Rig) -> Spot {
        rig.at("cradle.cup")
    }
    pub fn face(&self, rig: &Rig) -> Spot {
        rig.at("cradle.cup").off([0.21, 0.24, 0.0])
    }
    pub fn over_there(&self) -> Spot {
        Spot::limb(J::Neck, [0.0, 0.10, -0.02])
    }
    /// Where a wrist of theirs lies on the cloth: 0 their left, which is the one at the wall, 1 their right.
    pub fn wrist(&self, side: usize) -> Spot {
        Spot::On(self.root, self.sits.wrists[side])
    }
    pub fn k(&self) -> f32 {
        self.tall / 1.65
    }

    /// Everybody in their places, from the first moment on: she in the cup, what she was on the chair, its hands under the straps; and everything on the table as it has to be for that. For a score
    /// to which it does not come: one that finds it there. (`comes` does it by itself.)
    pub fn sets(&self, s: &mut Score, rig: &Rig, j: &Job) {
        let leads = self.she && self.trunk;
        // ---- what is only there if somebody is
        s.set(self.stool, Dof::X, self.sits.stool[0]);
        s.set(self.stool, Dof::Y, self.sits.stool[1]);
        if !self.sits.chair { s.set(self.chair, Dof::Size, GONE - 1.0); }
        self.leads(s, rig, 0.0, 0.0, leads);
        s.set(self.collar, Dof::Size, if self.trunk { 0.0 } else { GONE - 1.0 });
        s.set(self.loops, Dof::Size, if self.trunk && j.has & (Part::LegL.bit() | Part::LegR.bit()) != 0 { 0.0 } else { GONE - 1.0 });
        for i in 0..2 { if !self.arms[i] { s.set(self.straps[i], Dof::RX, OPEN[i]); } }
        // ---- what she was
        if self.trunk {
            s.seat(0, 0.0, 0.0, self.on(self.sits.seat.into()), faces_street(), Ease::Line);
            s.sits(0, 0.0, 0.0, 1.0, Ease::Line);
            s.floor(0, 0.0, Some(self.on([0.15, REST, 0.0])));
            for i in 0..2 {
                self.lies(s, i, 0.0, 0.0);
                s.pin(0, [J::AnkleL, J::AnkleR][i], 0.0, 0.0, Spot::On(self.root, self.sits.ankles[i]), 1.0, Ease::Line);
                s.pin(0, [J::KneeL, J::KneeR][i], 0.0, 0.0, Spot::On(self.root, self.sits.knees[i]), 0.8, Ease::Line);
            }
            s.rides(rig, self.collar, 0.0, 0.0, Spot::limb(J::Neck, [0.0, 0.004, 0.0]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        } else { s.pin(0, J::Chest, 0.0, 0.0, self.on([0.5, 0.9, 0.0]), 0.0, Ease::Line); }
        // ---- and she herself
        if self.she { s.parted(0, 0.0, 0.0, self.cup(rig), faces_fire(), Ease::Line, [0.0; 3]); }
        s.fight(0, 0.0, 0.1, if j.awake && self.she { 0.10 + 0.5 * j.fight } else { 0.0 });
        if !(j.awake && self.she) { for p in Part::ALL { if p != Part::Head { s.numbs(0, p, 0.0, true); } } }
    }
    /// A hand of theirs lies on the cloth again, its palm down, and the strap over it.
    pub fn lies(&self, s: &mut Score, side: usize, t: f32, long: f32) -> f32 {
        if !self.arms[side] { return t; }
        s.pin(0, [J::WristL, J::WristR][side], t, long, self.wrist(side), 1.0, Ease::Soft);
        s.palm(0, side, t, long, Some(Vec3::NEG_Y));
        for (j, v) in [(WRIST, LIES[1]), (FINGERS, LIES[2]), (THUMB, LIES[3])] { s.bends(Limb::On(0, side), j, t, long, v, Ease::Soft); }
        self.strap(s, side, t + long * 0.8, 0.25, true)
    }
    /// She sees who is sitting there: her eyes go wide, her lips part and nothing comes, and it is a while before she blinks. `long`: until her face is her own again.
    pub fn sees_who_it_is(&self, s: &mut Score, t: f32, long: f32) -> f32 {
        if !self.she { return t; }
        s.sees(0, t, Some(self.over_there()));
        let first = s.dice.below(2);
        for (n, e) in [first, 1 - first].into_iter().enumerate() {
            s.lid(0, e, t + 0.12 + 0.05 * n as f32, 0.22, Some(1.2));
            // (then one after the other, slowly, as if they had to be asked)
            s.lid(0, e, t + long * 0.62 + 0.10 * n as f32, 0.30, Some(0.15));
            s.lid(0, e, t + long * 0.62 + 0.55, 0.35, Some(1.1));
            s.lid(0, e, t + long, 0.4, None);
        }
        s.smile(0, t, 0.4, Some(-0.45));
        s.lips(0, t + 0.3, 0.5, Some(0.40));
        s.lips(0, t + long * 0.45, 0.6, Some(0.12));
        s.smile(0, t + long, 0.6, None);
        s.lips(0, t + long, 0.4, None);
        s.cue(t + 0.1, What::Dread(0.5));
        t + long
    }
    /// How far whoever sits there has to lean over the table so that the wrist of that arm gets to a place on it (measured as the table is), in degrees from upright; and where their chest is then.
    pub fn leans(&self, side: usize, to: Vec3) -> (f32, Vec3) {
        let k = self.k();
        let x = if side == 0 { 0.206 * k } else { -0.206 * k };
        let root = |deg: f32| { let (s, c) = deg.to_radians().sin_cos(); self.sits.seat + Vec3::new(-s * 0.381 * k, c * 0.381 * k, x) };
        let mut deg = 0.0f32;
        while deg < 48.0 && root(deg).distance(to) > 0.435 * k { deg += 1.0; }
        let (s, c) = deg.to_radians().sin_cos();
        (deg, self.sits.seat + Vec3::new(-s * 0.262 * k, c * 0.262 * k, 0.0))
    }
    /// How far up their elbows have to be while they lean over so far, so that no arm of theirs that lies on the cloth goes through the edge of the table ([`Score::elbows`]).
    pub(super) fn elbows_up(&self, deg: f32) -> f32 {
        let k = self.k();
        let b = crate::body::Build::of(self.tall);
        let (u, f) = (b.long(J::ShoulderR, J::ElbowR), b.long(J::ElbowR, J::WristR));
        let (sn, c) = deg.to_radians().sin_cos();
        // (the one at the wall is the same, the other way round)
        let (root, up, back) = (self.sits.seat + Vec3::new(-sn * 0.381 * k, c * 0.381 * k, 0.206 * k), Vec3::new(-sn, c, 0.0), Vec3::new(c, sn, 0.0));
        let wrist = self.sits.wrists[0];
        let over = |far: f32| {
            let (e, w) = crate::body::two(root, wrist, u, f, back + Vec3::Z * (0.4 + 0.5 * far) + up * (1.5 * far - 0.2));
            // (where the forearm comes in over the edge; or the elbow itself, if that is over the cloth)
            let p = if e.x > EDGE { w.lerp(e, ((EDGE - w.x) / (e.x - w.x).max(1e-3)).clamp(0.0, 1.0)) } else { e };
            p.y > FELT[1] + 0.030 * k || p.z.abs() > 0.40
        };
        (0..=20).map(|i| i as f32 * 0.05).find(|i| over(*i)).unwrap_or(1.0)
    }
    /// Which way an elbow of theirs goes (0 the left one) while they lean over so far.
    pub(super) fn elbow_goes(&self, side: usize, deg: f32) -> Vec3 {
        let (far, (sn, c)) = (self.elbows_up(deg), deg.to_radians().sin_cos());
        Vec3::new(c, sn, 0.0) + Vec3::Z * if side == 0 { 0.4 + 0.5 * far } else { -0.4 - 0.5 * far } + Vec3::new(-sn, c, 0.0) * (1.5 * far - 0.2)
    }
    /// They lean over so far, or sit up again (0).
    pub fn leans_over(&self, s: &mut Score, t: f32, long: f32, deg: f32) -> f32 {
        if !self.trunk { return t; }
        let k = self.k();
        let (sn, c) = deg.to_radians().sin_cos();
        s.elbows(0, t, long, self.elbows_up(deg), Ease::Soft);
        s.pin(0, J::Chest, t, long, self.on((self.sits.seat + Vec3::new(-sn * 0.262 * k, c * 0.262 * k, 0.0)).into()), 1.0, Ease::Soft)
    }
    /// A hand of theirs goes to a place over the table, off the cloth and from under its strap, and they lean after it as far as they have to. `at`: where the wrist is to be, measured as the
    /// table is. Says when it is there.
    pub fn reaches(&self, s: &mut Score, side: usize, t: f32, long: f32, at: Vec3, e: Ease) -> f32 {
        if !self.arms[side] { return t; }
        self.strap(s, side, t - 0.25, 0.25, false);
        let (deg, _) = self.leans(side, at);
        self.leans_over(s, t, long * 1.1, deg);
        s.pin(0, [J::WristL, J::WristR][side], t, long, Spot::On(self.root, at), 1.0, e)
    }
    /// The strap over a wrist is laid over it, or thrown back.
    pub fn strap(&self, s: &mut Score, side: usize, t: f32, long: f32, shut: bool) -> f32 {
        let to = if shut { 0.0 } else { OPEN[side] };
        if t <= 0.0 { s.set(self.straps[side], Dof::RX, to); return t; }
        s.sound(t + if shut { long } else { 0.0 }, if shut { "arm.mill.strap" } else { "arm.mill.unclip" }, Spot::On(self.straps[side], Vec3::Y * 0.05), 0.35, 1.2);
        s.go(self.straps[side], Dof::RX, t, long, to, if shut { Ease::Soft } else { Ease::Snap })
    }
    /// The nine leads lie there, or do not: all of them, from the one neck to the other.
    pub fn leads(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, there: bool) {
        self.leads_to_her(s, rig, t, long, there);
        self.leads_over_there(s, rig, t, long, there);
        s.shown(self.laid, t, long, there);
    }
    /// Only those between the cup and the cloth; only those between the cloth and the chair.
    pub fn leads_to_her(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, there: bool) {
        for i in 0..3 { for l in 0..A.0 { s.shown(rig.bone(&format!("cradle.lead.a{i}.{l}")), t, long, there); } }
    }
    pub fn leads_over_there(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, there: bool) {
        for i in 0..3 { for l in 0..B.0 { s.shown(rig.bone(&format!("cradle.lead.b{i}.{l}")), t, long, there); } }
    }
    /// The chair is turned with whoever sits on it: 0 to the table, -90 their back to the wall and their face to the hall, 90 the other way round.
    pub fn turns(&self, s: &mut Score, t: f32, long: f32, deg: f32) -> f32 {
        s.sound(t, "arm.mill.turn", Spot::On(self.chair, Vec3::Y * 0.3), 0.4, 0.9);
        s.go(self.chair, Dof::RY, t, long, deg, Ease::Soft)
    }

    // ------------------------------------------------------------- what may go wrong in between (`cradle_asks::goes_wrong` chooses)

    /// The lamp that burns over the cloth while the table stands, if it is one of those that belong to it.
    pub fn alight(&self, rig: &Rig) -> Option<usize> {
        lamp_on(rig, if self.lit { "cradle.ring" } else { "cradle.over" })
    }
    /// The light goes down to a thread, comes, goes; and for as long as it is away everybody in the hall listens.
    pub fn gutters(&self, s: &mut Score, rig: &Rig, t: f32, lamp: Option<usize>) {
        let Some(l) = lamp.or_else(|| self.alight(rig)) else { return };
        let at = self.on([-0.17, 1.60, 0.0]);
        let dark = s.dice.range(0.40, 0.85);
        for (a, long, v) in [(0.0, 0.05, 0.12), (0.13, 0.04, 0.80), (0.24, 0.05, 0.03), (0.24 + dark, 0.05, 1.10), (0.38 + dark, 0.06, 0.40), (0.52 + dark, 0.35, 1.0)] { s.lamp(l, t + a, long, v); }
        s.sound(t, "arm.mill.crackle", at, 0.35, 0.9);
        s.sound(t + 0.24 + dark, "arm.mill.relay", at, 0.35, 1.0);
        s.cue(t + 0.3, What::Dread(0.15));
        if self.she { for e in 0..2 { s.lid(0, e, t + 0.30, 0.12, Some(1.25)); s.lid(0, e, t + 1.5 + 0.08 * e as f32, 0.35, None); } }
    }
    /// A hand comes out from under its strap, goes up to where she used to be, and feels for her: beside, and over it, and round the rim. Then it lies down again.
    pub fn feels(&self, s: &mut Score, side: usize, t: f32) {
        let (k, x, w) = (self.k(), if side == 0 { -1.0f32 } else { 1.0 }, [J::WristL, J::WristR][side]);
        let near = |a: f32, b: f32, c: f32| Spot::limb(J::Neck, [a * x * k, b * k, c * k]);
        let l = Limb::On(0, side);
        self.strap(s, side, t, 0.12, false);
        s.palm(0, side, t + 0.1, 0.8, Some(Vec3::new(0.0, 0.0, x)));
        for (j, v) in [(WRIST, 6.0), (FINGERS, 10.0), (THUMB, 8.0)] { s.bends(l, j, t + 0.1, 0.6, Some(v), Ease::Soft); }
        s.pin(0, w, t + 0.12, 0.95, near(0.19, 0.08, -0.05), 1.0, Ease::Soft);
        // (it goes right through where she was)
        s.pin(0, w, t + 1.20, 0.42, near(0.06, 0.15, -0.07), 1.0, Ease::Stalk);
        s.pin(0, w, t + 1.75, 0.40, near(0.15, 0.17, -0.01), 1.0, Ease::Soft);
        s.pin(0, w, t + 2.30, 0.55, near(0.125, 0.015, -0.065), 1.0, Ease::Soft);
        s.bends(l, FINGERS, t + 2.60, 0.3, Some(46.0), Ease::Soft);
        s.sound(t + 2.85, "arm.mill.tap3", near(0.05, 0.0, -0.04), 0.22, 1.5);
        s.sees(0, t + 0.7, Some(self.over_there()));
        self.lies(s, side, t + 3.75, 1.15);
    }
    /// Where a hand of theirs can take hold of their other arm, whose wrist is held there while they lean over so far (all of it as the table is measured); if it can.
    pub fn within(&self, side: usize, wrist: Vec3, leans: f32) -> Option<Vec3> {
        let k = self.k();
        let (sn, c) = leans.to_radians().sin_cos();
        // (their left is at the wall)
        let shoulder = |i: usize| self.sits.seat + Vec3::new(-sn * 0.381 * k, c * 0.381 * k, if i == 0 { 0.206 * k } else { -0.206 * k });
        let up = (shoulder(1 - side) - wrist).normalize_or(Vec3::X);
        [0.07f32, 0.10, 0.13, 0.16].into_iter().map(|o| wrist + up * o * k + Vec3::Y * 0.045 * k).find(|p| p.distance(shoulder(side)) < 0.440 * k)
    }
    /// One hand comes out from under its strap and holds on to the other arm, as one holds on to somebody who is being taken away; until its fingers let go, one after another.
    pub fn holds_on(&self, s: &mut Score, side: usize, t: f32, wrist: Vec3, leans: f32) {
        let Some(at) = self.within(side, wrist, leans) else { return };
        let (l, w) = (Limb::On(0, side), [J::WristL, J::WristR][side]);
        self.strap(s, side, t, 0.12, false);
        s.pin(0, w, t + 0.12, 0.55, Spot::On(self.root, at + Vec3::Y * 0.10), 1.0, Ease::Soft);
        s.pin(0, w, t + 0.68, 0.16, Spot::On(self.root, at), 1.0, Ease::Hit);
        s.palm(0, side, t + 0.12, 0.5, Some(Vec3::NEG_Y));
        s.bends(l, FINGERS, t + 0.15, 0.4, Some(4.0), Ease::Soft);
        s.shuts(l, t + 0.80, 0.16, 62.0, 44.0, Ease::Hit);
        s.sound(t + 0.86, "arm.mill.grasp", Spot::On(self.root, at), 0.40, 1.25);
        s.cue(t + 0.9, What::Hurt(0.1));
        // (it pulls. Nobody is holding anything that would give)
        for i in 0..3 { let u = t + 1.25 + 0.42 * i as f32; s.pin(0, w, u, 0.09, Spot::On(self.root, at + Vec3::new(0.014, 0.010, 0.0)), 1.0, Ease::Out); s.pin(0, w, u + 0.11, 0.18, Spot::On(self.root, at), 1.0, Ease::Soft); }
        s.sees(0, t + 0.5, Some(Spot::On(self.root, at)));
        for (i, v) in [48.0f32, 30.0, 12.0].into_iter().enumerate() { s.bends(l, FINGERS, t + 2.55 + 0.30 * i as f32, 0.12, Some(v), Ease::Snap); s.sound(t + 2.60 + 0.30 * i as f32, "arm.mill.finger", Spot::On(self.root, at), 0.18, 1.0 + 0.1 * i as f32); }
        self.lies(s, side, t + 3.45, 0.75);
    }
    /// The lock under her cup slips, and she nods, as if she had dropped off; and is wound up again, a tooth at a time.
    pub fn nods(&self, s: &mut Score, rig: &Rig, t: f32) {
        let deg = s.dice.range(17.0, 25.0);
        s.go(self.nod, Dof::RZ, t, 0.20, -deg, Ease::Drop);
        s.sound(t, "arm.mill.slip", self.cup(rig), 0.45, 1.1);
        s.sound(t + 0.19, "arm.mill.joint", self.cup(rig), 0.30, 1.3);
        for e in 0..2 { s.lid(0, e, t + 0.14, 0.10, Some(1.25)); s.lid(0, e, t + 1.3, 0.4, None); }
        for i in 0..4 {
            let u = t + 1.15 + s.dice.range(0.40, 0.46) * i as f32;
            s.go(self.nod, Dof::RZ, u, 0.13, -deg * (1.0 - (i + 1) as f32 / 4.0), Ease::Snap);
            s.sound(u + 0.05, "arm.mill.pawl", self.cup(rig), 0.30, 0.95 + 0.06 * i as f32);
        }
    }
    /// Their heels on the rest, one and the other, and the strap over them has to put up with it.
    pub fn drums(&self, s: &mut Score, t: f32, has: u8) {
        let feet: Vec<usize> = [Part::LegL, Part::LegR].iter().enumerate().filter(|(_, p)| has & p.bit() != 0).map(|(i, _)| i).collect();
        let mut u = t;
        let mut i = s.dice.below(2);
        while u < t + 1.9 {
            let f = feet[i % feet.len()];
            let (j, at) = ([J::AnkleL, J::AnkleR][f], self.sits.ankles[f]);
            let (high, loud) = (s.dice.range(0.025, 0.055), s.dice.range(0.22, 0.40));
            s.pin(0, j, u, 0.08, Spot::On(self.root, at + Vec3::Y * high), 1.0, Ease::Out);
            s.pin(0, j, u + 0.09, 0.06, Spot::On(self.root, at), 1.0, Ease::Hit);
            s.sound(u + 0.14, "arm.mill.sole", Spot::On(self.root, at), loud, 1.0);
            u += s.dice.range(0.17, 0.34);
            i += 1;
        }
    }
    /// One of the nine arcs at the collar: everything over there shuts at once, and she knows nothing of it.
    pub fn arcs(&self, s: &mut Score, t: f32, g: super::cradle_asks::Gap) {
        let neck = Spot::limb(J::Neck, [0.0, 0.02, -0.03]);
        s.fx(t, 0.28, crate::score::Fx::Crackle, neck, [0.0, 1.0, 0.0], 0.9);
        s.sound(t, "arm.mill.spark", neck, 0.45, 1.0);
        s.cue(t, What::Hurt(0.15));
        for side in 0..2 {
            if !(g.hands[side] && self.arms[side]) { continue; }
            let l = Limb::On(0, side);
            for (j, v) in [(FINGERS, 88.0), (THUMB, 55.0)] { s.bends(l, j, t, 0.06, Some(v), Ease::Hit); }
            for (j, v) in [(FINGERS, LIES[2]), (THUMB, LIES[3])] { s.bends(l, j, t + 0.45, 0.8, v, Ease::Soft); }
        }
        if g.trunk { self.leans_over(s, t, 0.07, g.leans - 8.0); self.leans_over(s, t + 0.16, 1.0, g.leans); }
        if self.she { for e in 0..2 { s.lid(0, e, t + 0.05, 0.05, Some(0.10)); s.lid(0, e, t + 0.24, 0.10, Some(1.25)); s.lid(0, e, t + 1.2, 0.35, None); } }
    }
    /// It goes over forwards, slowly, as whatever is not thought of does; and then she thinks of it, and it sits up straighter than before.
    pub fn lolls(&self, s: &mut Score, t: f32, leans: f32) {
        let far = s.dice.range(14.0, 20.0);
        self.leans_over(s, t, 1.7, leans + far);
        s.sound(t + 0.9, "arm.mill.lean", Spot::limb(J::Chest, [0.0; 3]), 0.28, 1.2);
        s.sees(0, t + 2.1, Some(self.over_there()));
        self.leans_over(s, t + 2.7, 0.35, leans - 4.0);
        s.sound(t + 2.75, "arm.mill.jolted", Spot::limb(J::Chest, [0.0; 3]), 0.35, 1.2);
        self.leans_over(s, t + 3.2, 0.7, leans);
    }

    /// It comes in at the gate with whoever is at it, is let down on its four points, and falls open. The first thing in a score. Says when it stands: always [`COMES`].
    pub fn comes(&self, s: &mut Score, rig: &Rig, j: &Job) -> f32 {
        self.sets(s, rig, j);
        let stands = self.travels(s, rig, &way_in(self.at.into()));
        // ---- she looks back along the way she has come; and then at what is being done here
        if j.awake && self.she {
            let back = self.at + Vec3::new(3.2, 2.4, -2.0);
            s.sees(0, 0.0, Some(Spot::At(back)));
            let look = s.dice.range(2.6, 4.2);
            s.sees(0, beats(look), Some(self.over_there()));
        }
        stands
    }
    /// The same for one with nobody at it, by whichever way it comes (`way`: where its trolley is, on the rail): laid, and waiting. Whoever is put at it is put there by the machine.
    pub fn comes_empty(&self, s: &mut Score, rig: &Rig, way: &[P3; 3]) -> f32 {
        self.laid_for(s, rig);
        self.travels(s, rig, way)
    }
    /// Laid for somebody who is not there yet: no leads, no collar, its straps thrown back.
    pub fn laid_for(&self, s: &mut Score, rig: &Rig) {
        s.set(self.stool, Dof::X, self.sits.stool[0]);
        s.set(self.stool, Dof::Y, self.sits.stool[1]);
        if !self.sits.chair { s.set(self.chair, Dof::Size, GONE - 1.0); }
        self.leads(s, rig, 0.0, 0.0, false);
        for b in [self.collar, self.loops] { s.set(b, Dof::Size, GONE - 1.0); }
        for i in 0..2 { s.set(self.straps[i], Dof::RX, OPEN[i]); }
    }
    /// Along a rail, down on its four points, and open. Says when it stands: always [`COMES`].
    pub fn travels(&self, s: &mut Score, rig: &Rig, way: &[P3; 3]) -> f32 {
        s.shown(self.sheet, 0.0, 0.0, false);
        self.shines(s, rig, 0.0, 0.01, false);
        // (there is time enough until it is here: nothing snatches its hands away from what it was at. But it has to be through with that before the habit has let go of it: [`idle`])
        for a in 0..rig.arms.len() { s.leaves(a, 0.86); }
        let at = self.at;
        // ---- along the rail, round the corner; and on the last of it down
        let way = crate::track::Track::new(&way.map(Vec3::from), 1.0, false);
        let along = beats(4.0);
        const N: usize = 16;
        let place = |u: f32| { let (p, _) = way.at(way.long() * Ease::Soft.at(u)); Vec3::new(p.x - RING[0], 0.0, p.z) };
        let high = |t: f32| { let u = ((t - beats(2.2)) / beats(2.8)).clamp(0.0, 1.0); (GATE[1] - UNDER) * (1.0 - Ease::Soft.at(u)) };
        for i in 0..=N {
            let (t, dt) = (along * i as f32 / N as f32, along / N as f32);
            let d = place(i as f32 / N as f32) - at;
            for b in [self.root, self.ring, self.trolley] { for (o, v) in [(Dof::X, d.x), (Dof::Z, d.z)] { if i == 0 { s.set(b, o, v) } else { s.go(b, o, t - dt, dt, v, Ease::Line); } } }
        }
        const M: usize = 12;
        let stretch = |y: f32| (WIRE + (GATE[1] - UNDER) - y) / WIRE - 1.0;
        let wires = [rig.bone("cradle.wire.a.0"), rig.bone("cradle.wire.b.0")];
        s.set(self.root, Dof::Y, high(0.0));
        s.set(self.ring, Dof::Y, high(0.0));
        // (the trolley is up there: it was made as high over it as it hangs)
        s.set(self.trolley, Dof::Y, GATE[1] - UNDER);
        for w in wires { s.set(w, Dof::Long, stretch(high(0.0))); }
        for i in 1..=M {
            let (a, dt) = (beats(2.2) + beats(2.8) * (i - 1) as f32 / M as f32, beats(2.8) / M as f32);
            let y = high(a + dt);
            for b in [self.root, self.ring] { s.go(b, Dof::Y, a, dt, y, Ease::Line); }
            for w in wires { s.go(w, Dof::Long, a, dt, stretch(y), Ease::Line); }
        }
        s.hum_to(0.0, along, "arm.on.mill.rail", Spot::On(self.trolley, Vec3::ZERO), [0.45, 0.25], [1.05, 0.8]);
        s.hum_to(beats(2.2), beats(2.8), "arm.on.mill.winch", Spot::On(self.trolley, Vec3::ZERO), [0.35, 0.3], [1.1, 0.8]);
        // ---- four points, one after the other, and it stands
        let down = beats(5.0);
        for (i, (x, z)) in [(0.55f32, -0.36f32), (-0.55, 0.36), (0.55, 0.36), (-0.55, -0.36)].into_iter().enumerate() { s.sound(down + 0.05 * i as f32, "arm.mill.pin", self.on([x, 0.0, z]), if i == 0 { 0.6 } else { 0.35 }, 0.95 + 0.06 * i as f32); }
        s.cue(down, What::Jolt(0.05));
        self.opens(s, rig, down + 0.10, beats(8.0) - down - 0.10);
        COMES
    }
    /// Which lamp is alight: on the way the table's own; and when it stands (`stands`) that of the machine, if it has one to work by.
    fn shines(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, stands: bool) {
        if let Some(l) = lamp_on(rig, "cradle.ring") { s.lamp(l, t, long, if stands && !self.lit { 0.0 } else { 1.0 }); }
        if let Some(l) = lamp_on(rig, "cradle.over") { s.lamp(l, t, long, if stands { 1.0 } else { LOW }); }
        if let Some(l) = lamp_on(rig, "cradle.idle") { s.lamp(l, t, long, if stands { 0.0 } else { LOW }); }
    }
    /// The ribs let go of the ring, and fall open one after another; the ring goes up with its lamp. Where a machine has a light of its own to work by, the trolley goes on ahead, and there is nothing over the table
    /// but the machine; and where there is none, it draws back by an arm's length only, and is the light that is worked by.
    pub fn opens(&self, s: &mut Score, rig: &Rig, t: f32, long: f32) -> f32 {
        let mut order = [0usize, 1, 2, 3, 4, 5, 6];
        s.dice.shuffle(&mut order);
        s.sound(t, "arm.mill.unhook", Spot::On(self.ring, Vec3::ZERO), 0.5, 1.0);
        let one = long * 0.42;
        for (n, i) in order.into_iter().enumerate() {
            let t0 = t + (long - one - 0.12) * n as f32 / 6.0;
            let (_, deg) = fall(i);
            // (as a finger falls that nobody holds any more; and its tip jumps once)
            let e = s.go(self.tips[i], Dof::RZ, t0, one, deg, Ease::Drop);
            let e = s.go(self.tips[i], Dof::RZ, e, 0.07, deg - 3.0, Ease::Out);
            s.go(self.tips[i], Dof::RZ, e, 0.06, deg, Ease::In);
            let give = if i == 6 { 0.0 } else { RIBS[i][0][2].signum() * 2.5 };
            s.go(self.ribs[i], Dof::RX, t0 + one * 0.7, 0.2, give, Ease::Soft);
            s.go(self.ribs[i], Dof::RX, t0 + one + 0.1, 0.3, give * 0.4, Ease::Soft);
            s.sound(t0 + one, "arm.mill.knuckle", self.on(RIBS[i][2]), 0.45, 0.85 + 0.05 * n as f32);
        }
        let wires = [rig.bone("cradle.wire.a.0"), rig.bone("cradle.wire.b.0")];
        let up = GATE[1] - UNDER;
        // (so high, and so far along the rail by which it is going to leave)
        let (high, ahead) = if self.lit { (HANGS, [0.0, -0.72]) } else { (up + 0.35, [AWAY[0] + 0.55 - RING[0] - self.at.x, AWAY[2] + 0.9 - self.at.z]) };
        s.go(self.ring, Dof::Y, t + 0.15, long * 0.95, high, Ease::Soft);
        for w in wires { s.go(w, Dof::Long, t + 0.15, long * 0.95, (WIRE + up - high) / WIRE - 1.0, Ease::Soft); }
        self.shines(s, rig, t + 0.15, long * 0.8, true);
        for b in [self.trolley, self.ring] { s.go(b, Dof::X, t + long * 0.75, beats(3.0), ahead[0], Ease::Soft); s.go(b, Dof::Z, t + long * 0.75 + beats(1.6), beats(1.6), ahead[1], Ease::Soft); }
        t + long
    }
    /// The ring comes back over it, the ribs rise and meet in it; it is drawn up, and away. The last thing in a score, [`GOES`] long. Says when it is over.
    pub fn goes(&self, s: &mut Score, rig: &Rig, t: f32) -> f32 {
        self.goes_by(s, rig, t, &way_out(self.at.into()))
    }
    /// The same by another way (`way`: where its trolley is, on the rail), for a machine that is wider than others.
    pub fn goes_by(&self, s: &mut Score, rig: &Rig, t: f32, way: &[P3; 3]) -> f32 {
        self.is_drawn_up(s, rig, t, Deed::Pass(0), way)
    }
    /// The same with nobody at it.
    pub fn goes_empty(&self, s: &mut Score, rig: &Rig, t: f32) -> f32 {
        self.is_drawn_up(s, rig, t, Deed::Frame(0), &way_out(self.at.into()))
    }
    fn is_drawn_up(&self, s: &mut Score, rig: &Rig, t: f32, deed: Deed, way: &[P3; 3]) -> f32 {
        let t = crate::pulse::on_beat(t);
        let wires = [rig.bone("cradle.wire.a.0"), rig.bone("cradle.wire.b.0")];
        let up = GATE[1] - UNDER;
        // ---- the ring is over it before they rise (it set out while the last of the work was being done)
        let back = t - beats(1.5);
        for b in [self.trolley, self.ring] { s.go(b, Dof::Z, back, beats(1.0), 0.0, Ease::Soft); s.go(b, Dof::X, back, beats(1.4), 0.0, Ease::Soft); }
        s.go(self.ring, Dof::Y, back + beats(0.5), beats(1.7), 0.0, Ease::Soft);
        for w in wires { s.go(w, Dof::Long, back + beats(0.5), beats(1.7), (WIRE + up) / WIRE - 1.0, Ease::Soft); }
        self.shines(s, rig, back + beats(0.8), 0.8, false);
        let mut order = [0usize, 1, 2, 3, 4, 5, 6];
        s.dice.shuffle(&mut order);
        for (n, i) in order.into_iter().enumerate() {
            let t0 = t - beats(0.4) + beats(0.7) * n as f32 / 6.0;
            s.go(self.tips[i], Dof::RZ, t0, beats(1.1), 0.0, Ease::Soft);
            s.go(self.ribs[i], Dof::RX, t0, beats(0.9), 0.0, Ease::Soft);
            s.sound(t0 + beats(1.1), "arm.mill.finger", Spot::On(self.ring, Vec3::ZERO), 0.35, 0.9 + 0.04 * n as f32);
        }
        // ---- up, and out over the edge
        let lifts = t + beats(1.5);
        s.sound(lifts, "arm.mill.hook_home", Spot::On(self.ring, Vec3::ZERO), 0.6, 0.95);
        const M: usize = 10;
        let secs = beats(1.6);
        for i in 1..=M {
            let (a, dt) = (lifts + secs * (i - 1) as f32 / M as f32, secs / M as f32);
            let y = up * Ease::Soft.at(i as f32 / M as f32);
            for b in [self.root, self.ring] { s.go(b, Dof::Y, a, dt, y, Ease::Line); }
            for w in wires { s.go(w, Dof::Long, a, dt, (WIRE + up - y) / WIRE - 1.0, Ease::Line); }
        }
        s.hum_to(lifts, secs, "arm.on.mill.winch", Spot::On(self.trolley, Vec3::ZERO), [0.35, 0.3], [0.8, 1.15]);
        let way = crate::track::Track::new(&way.map(Vec3::from), 1.0, false);
        let (go, end) = (lifts + beats(0.75), t + GOES);
        const N: usize = 12;
        for i in 1..=N {
            let (a, dt) = (go + (end - go) * (i - 1) as f32 / N as f32, (end - go) / N as f32);
            let u = i as f32 / N as f32;
            // (it is still going when it is out: the way takes it on)
            let (p, _) = way.at(way.long() * u * u * (1.6 - 0.6 * u));
            let d = Vec3::new(p.x - RING[0], 0.0, p.z) - self.at;
            for b in [self.root, self.ring, self.trolley] { s.go(b, Dof::X, a, dt, d.x, Ease::Line); s.go(b, Dof::Z, a, dt, d.z, Ease::Line); }
        }
        s.hum_to(go, end - go, "arm.on.mill.rail", Spot::On(self.trolley, Vec3::ZERO), [0.2, 0.45], [0.8, 1.05]);
        s.deed(end, deed);
        s.end(end + 0.05);
        end + 0.05
    }
}
/// So far a strap over a wrist is thrown back, theirs left and right.
const OPEN: [f32; 2] = [118.0, -118.0];

// ------------------------------------------------------------------------------------------------ by itself

/// It goes round every so many seconds, and nobody sees where: whoever is at it looks across.
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let empty = j.option == 4;
    let j = &Job { has: if empty { 0 } else if j.option == 3 { j.has & !1 } else { j.has }, awake: j.awake && !matches!(j.option, 2 | 3), ..*j };
    let q = Table::of(rig, j);
    q.sets(&mut s, rig, j);
    let rides = j.option == 1;
    if !rides {
        // ---- open, on the floor; the ring over it with its lamp, as over any table
        for i in 0..7 { s.set(q.tips[i], Dof::RZ, fall(i).1); if i < 6 { s.set(q.ribs[i], Dof::RX, RIBS[i][0][2].signum()); } }
        s.set(q.ring, Dof::Y, 0.18);
        for w in ["cradle.wire.a.0", "cradle.wire.b.0"] { s.set(rig.bone(w), Dof::Long, (WIRE - 0.18) / WIRE - 1.0); }
    }
    s.shown(q.sheet, 0.0, 0.0, !rides && q.she);
    if j.option == 2 { s.shown(q.cup_cloth, 0.0, 0.0, true); s.mine(q.cup_cloth); }
    if j.option == 3 { s.shown(q.chair_cloth, 0.0, 0.0, true); s.mine(q.chair_cloth); }
    if q.she && j.awake {
        // ---- what she looks at, one thing after another: always back to that
        let mut t = 0.0;
        if j.option == 0 { let long = s.dice.range(5.0, 9.0); t = q.sees_who_it_is(&mut s, 0.4, long); }
        while t < 60.0 {
            let at = if rides { *s.dice.pick(&[Spot::at([4.0, 1.6, 0.0]), Spot::at([3.0, 0.6, 0.4]), q.over_there()]) } else { match s.dice.weighted(&[5.0, 2.0, 1.2, 0.8]) { 0 => q.over_there(), 1 => Spot::On(q.root, q.sits.wrists[s.dice.below(2)]), 2 => Spot::at([0.6, 1.5, -3.0]), _ => Spot::On(q.sheet, Vec3::ZERO) } };
            s.sees(0, t, Some(at));
            t += s.dice.range(1.6, 5.5);
        }
        // ---- and now and then she tries one of the hands over there, a finger's breadth, to see whether it is so
        let mut t = s.dice.range(1.5, 4.0);
        while t < 57.0 {
            let side = s.dice.below(2);
            if q.arms[side] {
                let f = s.dice.range(18.0, 46.0);
                s.bends(Limb::On(0, side), FINGERS, t, 0.35, Some(f), Ease::Soft);
                s.bends(Limb::On(0, side), FINGERS, t + 0.9, 0.6, LIES[2], Ease::Soft);
            }
            t += s.dice.range(3.0, 9.0);
        }
    }
    s.end(60.0);
    s.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever sits at it has their hands on the cloth and their feet on the rest, however tall they are, as far as arms and legs go.
    #[test]
    fn everybody_reaches_the_cloth() {
        for tall in [0.95f32, 1.2, 1.4, 1.65, 1.8, 2.0, 2.4, 3.0] {
            let h = on_the_way(tall, 63, 0.0, None);
            let f = crate::body::Figure::new(tall);
            let b = f.pose(&h, 0.0);
            for (j, at, w) in &h.pins {
                if *w < 1.0 { continue; }
                let far = b.pos(*j).distance(*at);
                assert!(far < 0.05 || tall < 1.3 && matches!(j, J::AnkleL | J::AnkleR), "{tall}: {j:?} is {far:.2} from where it is held");
            }
            let head = f.head_of(&h, 0.0).expect("she is in the cup");
            assert!(head.pos(J::Face).x > head.pos(J::Head).x && b.pos(J::Neck).x > 0.2, "{tall}: she does not look at what she was");
        }
    }

    /// Whoever works at it: every machine that has the table in it. What is asked of them below is asked of a new one as well; but not as long as only its shell stands there, and it has hardly
    /// anything to say yet.
    fn at_it() -> impl Iterator<Item = &'static Make> {
        ALL.iter().filter(|m| m.id != MAKE.id && lines(m.id).len() >= 40 && m.bones(&Spec { long: 6.0, ..Default::default() }).bones.iter().any(|b| b.name == "cradle"))
    }
    /// Every job there is at the table, with so many people to each; the last of them has nothing to be done to them there.
    fn every_job(runs: u64, mut look: impl FnMut(&Make, &Rig, &Job, &Score, &str)) {
        for m in at_it() {
            for house in 0..2u8 {
                let spec = Spec { long: 6.0, house, variant: house };
                let rig = m.bones(&spec);
                for o in 0..=m.options.len() {
                    for n in 0..runs {
                        let mut j = crate::check::somebody(o as u8, n).1;
                        if o == m.options.len() { j.option = 255; }
                        // (and what is being made is not always the same)
                        let of: &[&str] = match m.id { "fitting" => &["hound", "burden", "scout", "orderly", "post"], "crossing" => &["sidearm", "longeye", "lantern", "hindsight", "lodestar", "valuer"], _ => &[] };
                        if n % 3 == 1 && !of.is_empty() { j.kind = kind_of(of[(n / 3) as usize % of.len()]); }
                        let s = (m.score)(&rig, &spec, &j);
                        look(m, &rig, &j, &s, &format!("{} {}, house {house}, {n}, who has {:06b}", m.id, m.options.get(o).map_or("nothing", |c| c.id), j.has));
                    }
                }
            }
        }
    }
    /// What has come off somebody goes on to something else, or out of the house, or stays with them, and none of that twice; the eleven go over one after the other; it is said once how far the thing is
    /// by then; and after that the table leaves, with somebody at it or without.
    #[test]
    fn what_happens_at_the_table_is_said_once_and_in_its_order() {
        let mut bad = vec![];
        every_job(16, |m, _, j, s, name| {
            let mut say = |t: f32, what: String| if bad.len() < 40 { bad.push(format!("{name}: at {t:.2} {what}")) };
            let (mut has, mut off, mut done) = (j.has, vec![], vec![]);
            let (mut beads, mut served, mut left) = (vec![], 0, vec![]);
            for c in &s.cues {
                let What::Deed(d) = c.what else { continue };
                if c.t > s.long + 0.001 { say(c.t, format!("{d:?} comes after the end")); }
                if left.iter().any(|q| matches!(q, Deed::Pass(0) | Deed::Frame(0))) && matches!(d, Deed::Off(..) | Deed::Loose(..) | Deed::Fit(_) | Deed::Bead(_) | Deed::Serve(_)) { say(c.t, format!("{d:?} comes when they have gone")); }
                match d {
                    Deed::Loose(p, k) => { if has & p.bit() == 0 { say(c.t, format!("their {p:?} is loosened, and they have none")); } if off.contains(&k) { say(c.t, format!("the {k}. is loosened, and it is off")); } }
                    Deed::Off(p, k) => {
                        if has & p.bit() == 0 { say(c.t, format!("their {p:?} comes off, and they have none")); }
                        has &= !p.bit();
                        if off.contains(&k) || done.contains(&k) { say(c.t, format!("the {k}. comes off twice")); }
                        off.push(k);
                    }
                    Deed::Fit(k) | Deed::Out(k, _) => {
                        if done.contains(&k) { say(c.t, format!("{d:?}, and it is gone already")); }
                        done.push(k);
                    }
                    Deed::Bead(n) => beads.push(n),
                    Deed::Serve(_) => { served += 1; if !matches!(m.id, "round") && left.len() > 0 { say(c.t, "it is served when the table has gone".into()); } }
                    Deed::Pass(_) | Deed::Frame(_) => { if left.contains(&d) { say(c.t, format!("{d:?} twice")); } left.push(d); }
                    _ => {}
                }
            }
            // (one after the other, there or back. Of one it is known that it is kept)
            let gaps = beads.windows(2).filter(|w| w[1] != w[0] + 1 && w[0] != w[1] + 1).count();
            if gaps > (m.option("but") == Some(j.option)) as usize || beads.len() > 11 { say(0.0, format!("the eleven go over like this: {beads:?}")); }
            if served > 1 { say(s.long, format!("it is served {served} times")); }
            // (one table; and at the ushers the frame as well, but where somebody comes back on a table and gets up again)
            if left.len() != if m.id == "usher" && m.option("again") != Some(j.option) { 2 } else { 1 } { say(s.long, format!("what leaves is {left:?}")); }
        });
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// Whatever a score says that somebody says there is a line for; and there is none that nobody ever says.
    #[test]
    fn whoever_is_asked_at_the_table_has_something_to_say() {
        use std::collections::BTreeSet;
        let mut asked: BTreeSet<(&str, String, &str)> = BTreeSet::new();
        every_job(40, |m, _, _, s, _| for c in &s.cues { if let What::Say(who, about) = c.what { asked.insert((m.id, format!("{who:?}"), about)); } });
        let mut bad = vec![];
        for m in at_it() {
            let there: BTreeSet<(&str, String, &str)> = lines(m.id).iter().map(|l| (m.id, format!("{:?}", l.who), l.about)).collect();
            bad.extend(asked.iter().filter(|a| a.0 == m.id && !there.contains(a)).map(|a| format!("{}: {} has nothing to say about {:?}", a.0, a.1, a.2)));
            bad.extend(there.iter().filter(|a| !asked.contains(a)).map(|a| format!("{}: nobody ever says what {} has to say about {:?}", a.0, a.1, a.2)));
            assert!(lines(m.id).len() >= 90, "{} has only {} lines", m.id, lines(m.id).len());
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// Four who are given the same differ: in which hand, in what goes wrong, in how long it takes, or in the order of it.
    #[test]
    fn no_two_at_the_table_are_treated_alike() {
        let mut bad = vec![];
        for m in at_it() {
            let spec = Spec { long: 6.0, ..Default::default() };
            let rig = m.bones(&spec);
            for o in 0..m.options.len() {
                // (what is heard and what happens, and when, to a twentieth of a second)
                let of = |seed: u64| -> Vec<(i32, String)> {
                    let j = Job { option: o as u8, seed, has: 63, tall: 1.65, awake: true, fight: 0.4, ..Default::default() };
                    (m.score)(&rig, &spec, &j).cues.iter().map(|c| ((c.t * 20.0) as i32, match c.what { What::Sound(n, ..) => n.to_string(), w => format!("{w:?}") })).collect()
                };
                let v: Vec<_> = (0..4).map(of).collect();
                for a in 0..4 { for b in 0..a {
                    let same = v[a].iter().filter(|q| v[b].contains(q)).count() as f32 / v[a].len().max(1) as f32;
                    if same > 0.93 { bad.push(format!("{} {}: {a} and {b} are the same to {:.0} in a hundred", m.id, m.options[o].id, same * 100.0)); }
                } }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// Which beat one stands there for: the twenty-seventh, as at every table along that wall; but where what is done takes longer, or is over sooner.
    fn moment(m: &Make, option: u8) -> Option<f32> {
        Some(match (m.id, m.options.get(option as usize)?.id) {
            ("usher", "slow") => 43.0,
            ("usher", "brisk") => 12.0,
            ("usher", "back") => 19.0,
            ("usher", "again") => 18.0,
            // (at the lamp it is the sixth of the eleven)
            ("crossing", "home") => 27.0,
            ("crossing", "dark") => 22.0,
            ("crossing", _) => 32.0,
            // (her own comes after two others)
            ("fitting", "try") => 79.0,
            ("round", "load") => 30.0,
            // (nobody is asked anything there: the stamp, the last of five blows, the first of two screws)
            ("graver", "once") => 16.0,
            ("graver", "number") => 8.0,
            ("graver", "blank") => 4.0,
            // (and here there is none: that is what it is about)
            ("round", "tire") => return None,
            // (and these four are through sooner)
            ("harp", "true") => 24.0,
            ("saddler", "net") => 22.0,
            ("rasp", "foot") => 26.0,
            ("last", "spare") => 19.0,
            _ => 27.0,
        })
    }
    /// The second for which one stands there: something strikes then, or it is seen to be dreadful.
    #[test]
    fn at_the_twenty_seventh_beat_something_strikes() {
        let mut bad = vec![];
        every_job(6, |m, _, j, s, name| {
            let Some(beat) = moment(m, j.option) else { return };
            let t = COMES + beats(beat);
            // (who has nothing to hold with is let off)
            if j.has & (Part::ArmL.bit() | Part::ArmR.bit()) == 0 && m.id == "clasp" { return; }
            // (nor is anybody dreadful in the wheel who sleeps)
            if !j.awake && m.id == "round" { return; }
            if !s.cues.iter().any(|c| (c.t - t).abs() < 0.09 && matches!(c.what, What::Sound(..) | What::Deed(_) | What::Jolt(_) | What::Dread(_))) { bad.push(name.to_string()); }
        });
        assert!(bad.is_empty(), "nothing happens on the beat:\n{}", bad.join("\n"));
    }
    /// With everybody there might be, in both houses, at every moment: some minutes.
    #[test]
    #[ignore]
    fn nothing_is_wrong_at_the_table_whoever_sits_at_it() {
        let bad: Vec<String> = at_it().chain([&MAKE]).flat_map(|m| crate::check::everybody(m, 6).into_iter().map(move |b| format!("{}: {b}", m.id))).collect();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
