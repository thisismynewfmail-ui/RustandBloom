//! The proof. What has been made of somebody is really used here, once, by somebody who is nobody: with the numbers it is going to have in the street, and with whatever she who is in it says to that. It is the inside of a
//! throat, ribs and all, and one looks into it from the side. Out of its roof hangs a fist of iron that holds what is tried; at the far end a plate stands before a box of sand; along the back a stair of eleven steps goes up
//! to nowhere, and in its flank are five doors, each larger than the last; on hooks hang four coats, and a lamp on a cord. In the middle, on a long neck, whoever is in charge of it: the Proofmaster, who is deaf, and reads
//! off their faces how loud it was.
//!
//! There are two of them. One has a lane more than ten metres long ([`Spec::long`]); the other is no wider than any box, and can be made dark. They are one drawing: everything is measured from where the table stands
//! ([`shift`]). The one who tries things is the Customer (`customer.rs`). What happens, option by option, is in `proof_score.rs`.
//!
//! `Job::kind`: what it is. `Job::much`: what she would do when it comes to whoever has ordered her: 1 she would, -1 she would not; otherwise it is thrown, by how she takes things. `Job::at`: for `names`, where whoever she is
//! asked for hangs just now. `out.1`: the belt behind, for what has nobody in it and nobody has ordered ([`with::GOODS`]).

use super::cradle::{self, fine};
use super::customer;
use super::*;
use crate::arm::{Make as Manner, Size, Tool};
use crate::dice::stir;
use crate::kit::{F, P3};
use crate::paint::{Rgba, Stuff, Weave};
use crate::rig::{Reach, Spot, Way};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "proof",
    name: "the proof",
    sort: Sort::Station,
    room: [6.9, 5.6, 5.8],
    options: &[
        Choice { id: "picture", name: "Whoever has ordered it", about: "Five shots into plate; and then a coat, with somebody's likeness on it. Would she?", takes: takes::BODY },
        Choice { id: "far", name: "Who is that?", about: "Over there, on fourteen, by the lamp. She says who it is, and what they are doing.", takes: takes::BODY },
        Choice { id: "plate", name: "What it holds", about: "One shot from eight paces. The dent is left in.", takes: takes::BODY },
        Choice { id: "strike", name: "Eleven strokes", about: "The last three with nobody holding on.", takes: takes::BODY },
        Choice { id: "stair", name: "Up and down", about: "Eleven steps with a stone in one shoe. On the fifth it slips.", takes: takes::BODY },
        Choice { id: "locks", name: "Five doors", about: "It opens those it knows. The fifth is the wrong one.", takes: takes::BODY },
        Choice { id: "dark", name: "It gets dark", about: "A thimble has been lost. She finds it; and behind it stands somebody.", takes: takes::BODY },
        Choice { id: "names", name: "Where is she?", about: "It is asked for somebody, and turns, slower and slower, and stands still.", takes: takes::BODY },
    ],
    build,
    habit,
    score: super::proof_score::score,
    view: [2.3, 0.0, 6.0, 7.4],
};
/// What else there is to be known of a job here, beside what every table says ([`cradle::with`]).
pub mod with {
    /// nobody is in it and nobody has ordered it: when it has been tried it goes out by the belt behind (`out.1`)
    pub const GOODS: u32 = 64;
}

// ------------------------------------------------------------------------------------------------ where everything is

/// Half as wide as it is.
pub fn half(s: &Spec) -> f32 {
    if s.long > 10.0 { 6.70 } else { 3.45 }
}
/// So far to the fire the table stands, and all that is round it: the long one has its lane on the other side.
pub fn shift(s: &Spec) -> f32 {
    if s.long > 10.0 { 3.10 } else { 0.0 }
}
/// Where the plate stands, at the end of the lane.
pub fn end(s: &Spec) -> f32 {
    -half(s) + 0.42
}
/// The line along which is shot: how high, and how far behind the table.
pub const LANE: [f32; 2] = [1.40, 0.62];
/// The root of the fist, in the roof; how long it is; how large its hand; and where that hangs by itself. (From here on everything is measured from the middle of the table, but on the floor and at the wall.)
pub const PALATE: P3 = [1.25, 4.30, 0.30];
pub const REACH: Size = Size { upper: 1.96, fore: 1.86, heft: 0.155 };
pub const HAND: f32 = 0.40;
pub const HANGS: P3 = [1.42, 2.02, -0.30];
/// The stair: the edge of its first step, how high and deep a step is, how many, from where to where it goes in depth.
pub const STAIR: [f32; 3] = [0.36, 0.180, 0.246];
pub const STEPS: usize = 11;
pub const FLIGHT: [f32; 2] = [1.36, 2.06];
/// The five doors: the middle of each, and how high it is.
pub const DOORS: [[f32; 2]; 5] = [[-0.42, 0.54], [-0.90, 0.84], [-1.38, 1.14], [-1.86, 1.48], [-2.36, 1.82]];
pub const WIDE: f32 = 0.40;
/// Where the Customer stands by itself, and how: to the table.
pub const CUSTOMER: P3 = [2.18, 0.0, 0.42];
pub const YAW: f32 = 38.0;
/// The hooks with the four coats; the lamp on its cord; the post with the plate on which a compass is laid; the stone, and the iron in which a shaft is held that nobody holds; the post with a ring.
pub const COATS: [P3; 4] = [[0.72, 1.92, 2.42], [1.16, 1.92, 2.42], [1.62, 1.92, 2.42], [2.06, 1.92, 2.42]];
pub const LAMP: P3 = [-0.42, 2.82, 0.36];
pub const DIAL: P3 = [1.40, 1.02, 0.18];
pub const STONE: P3 = [-0.02, 0.46, 0.74];
pub const CLEVIS: P3 = [0.50, 0.80, 0.65];
/// How far apart the jaws of that iron are when nothing is between them (half of it).
pub const JAW: f32 = 0.150;
/// The thimble that is always lost: on the third step.
pub const THIMBLE: P3 = [-0.255, 0.552, 1.50];
/// Where the Proofmaster has his head by himself.
pub const PERCH: P3 = [0.34, 2.40, 0.16];

/// The blind of iron before whoever is to look out into the hall: from where to where, how high its roller is, and how far it comes down.
pub const BLIND: [f32; 4] = [-0.26, 1.34, 3.62, 1.72];
/// The gun of the house, on a post at the fire end: how far it is from the wall there, and how far its muzzle is before it.
pub const GUN: [f32; 2] = [0.46, 0.62];
/// How far under its rail the coat hangs when it is let down, and how far up it is drawn.
pub const LOW: f32 = 1.30;
pub const UP: f32 = 1.16;

/// The top of a step (from 0): its middle, in the machine's room.
pub fn tread(s: &Spec, i: usize) -> Vec3 {
    let i = i.min(STEPS - 1);
    Vec3::new(shift(s) + STAIR[0] - STAIR[2] * (i as f32 + 0.5), STAIR[1] * (i as f32 + 1.0), (FLIGHT[0] + FLIGHT[1]) * 0.5)
}

struct Dress { bone: Stuff, brass: Stuff, iron: Stuff, wall: Stuff, black: bool }
fn dress(s: &Spec) -> Dress {
    if s.house == 1 { Dress { bone: S::BLACK_IRON.rust(0.06, 5.0), brass: S::STEEL.rust(0.03, 4.0), iron: S::BLACK_IRON.rust(0.05, 7.0), wall: S::SOOTED, black: true } }
    else { Dress { bone: S::BONE.rust(0.09, 7.0), brass: S::BRASS.rust(0.05, 4.0), iron: S::BLACK_IRON.rust(0.10, 7.0).run(0.4), wall: S::SOOTED, black: false } }
}
const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
const LODEN: [u32; 6] = [0x1A1712, 0x2A251E, 0x3D362C, 0x534A3D, 0x6B6151, 0x877C69];
const CLOTHS: [[u32; 6]; 4] = [LODEN, [0x131820, 0x1F2733, 0x2F3A4A, 0x425063, 0x59687D, 0x76869B], [0x1C1012, 0x2E1A1C, 0x43282A, 0x5B3A3B, 0x755150, 0x916E6B], [0x141414, 0x202021, 0x303032, 0x434346, 0x59595D, 0x737378]];
fn cloth(i: usize) -> Stuff {
    Stuff::new(CLOTHS[i % 4], Weave::Cast).run(0.1).polish(0.03).grain(0.5).edge(0.4)
}

// ------------------------------------------------------------------------------------------------ what it looks like

fn build(k: &mut Bench, s: &Spec) {
    let w = dress(s);
    let (h, o, e) = (half(s), shift(s), end(s));
    idle::build(k);
    // (first of all, for whatever rides on it)
    cradle::build_at(k, s, [o, 0.0, -0.90]);
    customer::build(k, s, [o + CUSTOMER[0], CUSTOMER[1], CUSTOMER[2]]);
    k.block([o + CUSTOMER[0], 0.0, CUSTOMER[2]], [0.5, 1.9, 0.5]);
    k.stand([0.0, 0.0, 0.05], [h * 2.0 - 0.06, 0.018, 5.50], S::PLATE_DARK.rust(0.10, 8.0));
    k.stand([o, 0.0, -0.90], [2.36, 0.026, 1.70], cradle::felt(w.black));
    // ---- the wall behind, with three folds in it, as there are in a throat
    k.cube([0.0, 2.55, 2.74], [h * 2.0 - 0.04, 5.10, 0.10], w.wall);
    k.block([0.0, 0.0, 2.72], [h * 2.0, 5.0, 0.16]);
    for (i, y) in [0.62f32, 2.46, 4.12].into_iter().enumerate() {
        let n = (h * 2.0 / 1.1).round() as usize;
        let v: Vec<(Vec3, f32)> = (0..=n).map(|j| { let x = -h + 0.1 + (h * 2.0 - 0.2) * j as f32 / n as f32; (V(x, y + 0.05 * stir(j as f32 * 0.9, i as u64 + 4), 2.62), 0.075 + 0.02 * stir(j as f32 * 1.3, i as u64 + 9)) }).collect();
        k.gut(&v, 7, if w.black { S::HOSE } else { S::GULLET });
    }
    ribs(k, &w, h);
    stair(k, s, &w);
    target(k, &w, e, h);
    k.moved([o, 0.0, 0.0], |k| {
        years(k, &w);
        hooks(k, &w);
        small(k, &w);
        lamp(k, &w);
        fist(k, &w);
        // (nothing to be seen: how far whatever can be opened is open, along x, 0 to 1: for whoever draws an umbrella)
        k.bone("open", [0.0, 1.0, 1.0]);
    });
    gun(k, &w, h);
    if h > 5.0 { coat(k, &w, s); blind(k, &w, o); }
    master(k, s, &w);
    k.socket("out.1", [0.0, 0.9, 2.7], [0.0, 0.0, 1.0]);
    let far = if h > 5.0 { 3.0 } else { 0.0 };
    k.socket("in", [cradle::GATE[0] + far, cradle::GATE[1], cradle::GATE[2]], [-1.0, 0.0, 0.0]);
    k.socket("out.0", [cradle::AWAY[0] - far, cradle::AWAY[1], cradle::AWAY[2]], [-1.0, 0.0, 0.0]);
}
/// Ribs, out of the wall over the roof and down again in front, where they end in the air. One of them has been replaced by what there was.
fn ribs(k: &mut Bench, w: &Dress, h: f32) {
    let n = (h * 2.0 / 1.42).round() as usize;
    for i in 0..n {
        let x = -h + 0.42 + (h * 2.0 - 0.84) * i as f32 / (n - 1) as f32;
        let lean = 0.10 * stir(i as f32 * 1.7, 21);
        if i + 2 == n {
            // a goalpost: white, with the paint gone where the ball has gone, and a bit of net
            let m = S::ENAMEL.rust(0.16, 4.0).dyed(0xE8E6DC, 0.5);
            k.tube([x, 0.0, 2.46], [x, 4.86, 2.46], 0.060, 10, m);
            k.tube([x, 4.80, 2.50], [x, 4.80, -1.95], 0.060, 10, m);
            k.gut(&[(V(x, 4.10, 2.46), 0.026), (V(x, 4.55, 1.95), 0.022), (V(x, 4.80, 1.62), 0.026)], 6, S::IRON);
            k.quad([V(x + 0.01, 4.76, 1.30), V(x + 0.02, 3.98, 1.52), V(x + 0.05, 3.90, 2.34), V(x + 0.01, 4.76, 2.42)], None, S::NETTING);
            for z in [2.46f32] { k.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.16, 0.05], [0.09, 0.09]], 10, w.iron); }
            continue;
        }
        k.gut(&[(V(x, 0.0, 2.50), 0.150), (V(x, 0.16, 2.52), 0.098), (V(x + lean * 0.4, 1.50, 2.62), 0.082), (V(x + lean, 3.40, 2.46), 0.092), (V(x + lean, 4.62, 1.72), 0.100), (V(x + lean, 5.12, 0.35), 0.088), (V(x + lean, 5.02, -1.10), 0.070), (V(x + lean * 1.6, 4.52, -2.05), 0.046), (V(x + lean * 1.9, 4.02, -2.36), 0.016)], 8, w.bone);
        k.lathe([x, 0.0, 2.50], [0.0, 1.0, 0.0], &[[0.20, 0.0], [0.20, 0.045], [0.13, 0.08]], 9, w.iron);
        // (what moves them, if they are ever moved)
        k.gut(&[(V(x + 0.09, 3.10, 2.50), 0.010), (V(x + 0.11 + lean, 4.55, 1.90), 0.024), (V(x + 0.07 + lean, 5.20, 0.40), 0.010)], 5, S::SINEW_DARK);
    }
    // the ridge of the roof, from end to end
    k.tube([-h + 0.05, 5.20, 0.62], [h - 0.05, 5.20, 0.62], 0.060, 8, w.iron);
}
/// Eleven steps, that go nowhere: a landing, a rail along the wall; and in the flank of it five doors, each with a lock of its own.
fn stair(k: &mut Bench, s: &Spec, w: &Dress) {
    let o = shift(s);
    let mid = (FLIGHT[0] + FLIGHT[1]) * 0.5;
    let deep = FLIGHT[1] - FLIGHT[0];
    let tread_ = if w.black { S::TREAD } else { S::TREAD.rust(0.10, 6.0) };
    for i in 0..STEPS {
        let c = tread(s, i);
        k.cube([c.x, c.y - 0.022, mid], [STAIR[2] + 0.02, 0.044, deep], tread_).band(F::Front, 0.0, 9.0, S::HAZARD);
        k.cube([c.x + STAIR[2] * 0.5 - 0.012, c.y - STAIR[1] * 0.5 - 0.02, mid], [0.020, STAIR[1], deep - 0.04], w.iron);
        // (the fifth is worn, and it is wet)
        if i == 4 { k.cube([c.x, c.y + 0.0015, mid - 0.04], [STAIR[2] - 0.05, 0.003, 0.40], S::OIL.lit(1.4)); }
    }
    let top = tread(s, STEPS - 1);
    let x1 = top.x - STAIR[2] * 0.5;
    k.cube([x1 - 0.28, top.y - 0.022, mid], [0.58, 0.044, deep], tread_).band(F::Sides, 0.0, 9.0, S::HAZARD);
    // ---- what carries it: two bones behind, a girder on the slant, a post under the landing
    let foot = V(o + STAIR[0] + 0.02, 0.0, 0.0);
    k.beam([foot.x, 0.06, FLIGHT[1] - 0.05], [x1, top.y - 0.10, FLIGHT[1] - 0.05], 0.05, 0.12, w.iron);
    k.beam([foot.x, 0.06, FLIGHT[0] + 0.045], [x1, top.y - 0.10, FLIGHT[0] + 0.045], 0.05, 0.12, w.iron);
    k.gut(&[(V(x1 - 0.50, 0.0, mid + 0.18), 0.115), (V(x1 - 0.50, 0.14, mid + 0.18), 0.070), (V(x1 - 0.46, 1.10, mid + 0.14), 0.056), (V(x1 - 0.48, top.y - 0.04, mid + 0.10), 0.085)], 8, w.bone);
    k.block([(foot.x + x1) * 0.5, 0.0, mid], [(foot.x - x1).abs(), 0.9, deep]);
    // ---- a rail, on the side where nobody falls; it ends in a hand that points on
    let rail: Vec<Vec3> = [foot + V(0.10, 0.92, FLIGHT[1] - 0.02), foot + V(-0.06, 1.04, FLIGHT[1] - 0.02), V(x1, top.y + 0.94, FLIGHT[1] - 0.02), V(x1 - 0.55, top.y + 0.94, FLIGHT[1] - 0.02)].to_vec();
    k.pipe(&rail.iter().map(|v| (*v).into()).collect::<Vec<P3>>(), 0.024, 8, w.brass);
    for i in [0usize, 3, 6, 9] { let c = tread(s, i); k.tube([c.x, c.y - 0.01, FLIGHT[1] - 0.02], [c.x, c.y + 0.90, FLIGHT[1] - 0.02], 0.014, 6, w.iron); }
    k.tube([x1 - 0.50, top.y, FLIGHT[1] - 0.02], [x1 - 0.50, top.y + 0.94, FLIGHT[1] - 0.02], 0.014, 6, w.iron);
    // ---- the flank, and in it five frames
    let z = FLIGHT[0];
    for (j, [x, high]) in DOORS.into_iter().enumerate() {
        let x = o + x;
        // (dark behind them; but behind the last there is light, and paper on the wall)
        let room = if j == 4 { if w.black { S::ENAMEL_RED.lit(0.5) } else { S::ENAMEL.dyed(0xB88A5A, 0.5) } } else { S::OIL.lit(0.7) };
        k.cube([x, 0.10 + high * 0.5, z + 0.36], [WIDE + 0.02, high, 0.02], room);
        for q in [-1.0f32, 1.0] { k.cube([x + q * (WIDE * 0.5 + 0.018), 0.10 + high * 0.5, z + 0.17], [0.036, high + 0.03, 0.36], if q > 0.0 { w.iron } else { w.iron }).band(F::Front, 0.0, 9.0, w.brass); }
        k.cube([x, 0.10 + high + 0.018, z + 0.17], [WIDE + 0.07, 0.036, 0.36], w.iron).band(F::Front, 0.0, 9.0, w.brass);
        k.cube([x, 0.05, z + 0.17], [WIDE + 0.07, 0.10, 0.36], w.iron);
        let m = [S::ENAMEL_GREEN.rust(0.05, 4.0), S::HIDE.weave(Weave::Brushed).lit(1.15), S::ENAMEL_RED.rust(0.04, 4.0), S::ENAMEL.dyed(0x6E86A0, 0.6).rust(0.05, 4.0), S::HIDE.weave(Weave::Brushed).lit(0.70)][j];
        k.part(&format!("leaf{j}"), [x + WIDE * 0.5, 0.10, z + 0.012], |k| {
            k.cube([-WIDE * 0.5, high * 0.5, 0.0], [WIDE - 0.010, high - 0.012, 0.030], m).panel(F::Front, 0.05).sign(F::Front, ["7", "19", "4", "31", "12"][j], 1, 0xE0D4A8);
            // (a plate with a hole in it, where a key goes; and a knob)
            let y = lock(j) - 0.10;
            k.cube([-WIDE + 0.050, y, -0.018], [0.040, 0.085, 0.006], w.brass);
            k.cube([-WIDE + 0.050, y - 0.012, -0.0225], [0.010, 0.022, 0.003], S::OIL);
            k.lathe([-WIDE + 0.050, y + 0.028, -0.020], [0.0, 0.0, -1.0], &[[0.007, 0.0], [0.008, 0.016], [0.017, 0.022], [0.012, 0.034]], 7, w.brass);
        });
    }
    k.part("glow.table", [o + DOORS[4][0], 0.95, z + 0.18], |k| { k.cube([0.0, 0.42, 0.14], [0.10, 0.10, 0.02], if w.black { S::LAMP_COLD } else { S::LAMP_AMBER }); k.lamp([0.0, 0.10, -0.02], [1.0, 0.72, 0.38], 2.6); });
}
/// How high over the floor the lock of a door is.
pub fn lock(j: usize) -> f32 {
    0.10 + (DOORS[j][1] * 0.70).min(0.96)
}
/// A sheet of plate in a frame on two feet, that has been shot at for years; and behind it a box of sand. Of the five holes that are going to be in it none is there yet.
fn target(k: &mut Bench, w: &Dress, e: f32, h: f32) {
    let z = LANE[1];
    let x = -h + 0.16;
    k.cube([x + 0.02, 0.75, z], [0.30, 1.50, 1.30], S::HIDE.weave(Weave::Brushed).lit(0.8)).band(F::Sides, 0.0, 0.05, w.iron);
    k.cube([x + 0.02, 1.505, z], [0.26, 0.03, 1.24], S::RUSTED.dyed(0xB09468, 0.8));
    k.block([x, 0.0, z], [0.4, 1.6, 1.3]);
    for q in [-0.52f32, 0.52] { k.beam([e, 0.0, z + q], [e, 2.20, z + q], 0.05, 0.06, w.iron); k.beam([e - 0.20, 0.03, z + q], [e + 0.26, 0.03, z + q], 0.06, 0.06, w.iron); }
    k.beam([e, 2.18, z - 0.55], [e, 2.18, z + 0.55], 0.06, 0.05, w.iron);
    k.part("sheet", [e + 0.015, 2.14, z], |k| {
        for q in [-0.38f32, 0.38] { k.tube([0.0, 0.03, q], [0.0, -0.08, q], 0.010, 5, S::STEEL); }
        k.cube([0.0, -0.76, 0.0], [0.030, 1.38, 0.94], S::PLATE.rust(0.16, 9.0)).draw(F::R, |t, d| {
            // (old holes, and a figure in chalk: as large as life, and it has no face)
            let (chalk, hole): (Rgba, Rgba) = ([206, 204, 196, 255], [12, 11, 12, 255]);
            let c = t.w / 2;
            for i in 0..40 { let a = i as f32 / 40.0 * TAU; t.put(c + (a.cos() * 3.0).round() as i32, 7 + (a.sin() * 4.0).round() as i32, chalk); }
            for y in 12..t.h - 2 { let r = if y < 16 { 3 + (y - 12) } else { 7 - (y - 16) / 9 }; t.put(c - r, y, chalk); t.put(c + r, y, chalk); }
            for _ in 0..17 { let (x, y) = (d.int(2, t.w - 3), d.int(3, t.h - 3)); t.put(x, y, hole); }
        });
        for i in 0..5 {
            let (y, q) = HOLES[i];
            k.part(&format!("hole{i}"), [0.018, y, q], |k| { k.lathe([0.0; 3], [1.0, 0.0, 0.0], &[[0.030, 0.0], [0.024, 0.006], [0.012, 0.002]], 8, S::BLADE); k.tube([0.0; 3], [0.006, 0.0, 0.0], 0.012, 7, S::OIL); });
        }
        // and what is left on it of something that has been stopped
        k.part("dent", [0.018, -0.74, 0.0], |k| { k.lathe([0.0; 3], [1.0, 0.0, 0.0], &[[0.060, 0.0], [0.046, 0.004], [0.020, 0.001]], 9, S::BLADE.lit(0.9)); });
    });
}
/// Five shots, and one hand would cover them: how far under the upper edge of the sheet, and how far aside.
pub const HOLES: [(f32, f32); 5] = [(-0.735, 0.010), (-0.700, -0.045), (-0.775, -0.030), (-0.725, 0.055), (-0.765, 0.030)];

/// On nails, as high as nobody reaches: the first plate of every year.
fn years(k: &mut Bench, w: &Dress) {
    for i in 0..8 {
        let (x, y) = (2.02 - 0.58 * i as f32, 3.56 + 0.06 * stir(i as f32 * 2.3, 5));
        k.tube([x, y + 0.20, 2.60], [x, y + 0.20, 2.70], 0.010, 5, S::STEEL);
        let m = [S::SHELL, S::PLATE_RUST, S::ENAMEL_GREEN, S::SHELL.dyed(0x8FB0C8, 0.6), S::WARNING, S::SHELL.dyed(0x7A3A44, 0.7), S::STEEL, S::SHELL.lit(0.8)][i].rust(0.10, 4.0);
        k.loft(&[([x, y + 0.20, 2.62], [0.20, 0.05], 2.6), ([x, y + 0.10, 2.58], [0.34, 0.12], 2.6), ([x, y - 0.06, 2.57], [0.31, 0.13], 2.5), ([x, y - 0.20, 2.60], [0.24, 0.08], 2.6)], [0.0, -1.0, 0.0], 9, m);
        k.lathe([x + 0.05 * stir(i as f32 * 1.9, 8), y + 0.02, 2.512], [0.0, 0.0, -1.0], &[[0.030, 0.0], [0.020, -0.012], [0.004, -0.018]], 7, S::OIL);
        k.cube([x, y - 0.30, 2.66], [0.16, 0.07, 0.012], w.brass).draw(F::Front, |t, _| t.write(0, 0, "8", 1, [30, 26, 20, 255]));
    }
}
/// Four hooks, four coats. One of them is not only a coat.
fn hooks(k: &mut Bench, w: &Dress) {
    k.beam([COATS[0][0] - 0.24, COATS[0][1] + 0.03, 2.60], [COATS[3][0] + 0.24, COATS[0][1] + 0.03, 2.60], 0.07, 0.05, S::HIDE.weave(Weave::Brushed).lit(0.9));
    for x in [COATS[0][0] - 0.20, COATS[3][0] + 0.20] { k.tube([x, COATS[0][1] + 0.03, 2.60], [x, COATS[0][1] + 0.03, 2.72], 0.020, 6, w.iron); }
    for (i, c) in COATS.into_iter().enumerate() {
        k.gut(&[(V(c[0], c[1] + 0.03, 2.57), 0.012), (V(c[0], c[1] + 0.01, 2.47), 0.011), (V(c[0], c[1] + 0.05, 2.41), 0.012)], 6, w.brass);
        k.part(&format!("coat{i}"), c, |k| {
            let m = cloth(i);
            let ring = |y: f32, a: f32, b: f32, f: f32| -> Vec<Vec3> { (0..12).map(|j| { let t = j as f32 / 12.0 * TAU; let q = 1.0 + f * if j % 2 == 0 { 1.0 } else { -1.0 }; V(t.cos() * a * q, y, t.sin() * b * q) }).collect() };
            k.skin(&[ring(0.02, 0.03, 0.03, 0.0), ring(-0.05, 0.12, 0.06, 0.02), ring(-0.14, 0.20, 0.09, 0.03), ring(-0.50, 0.18, 0.10, 0.06), ring(-1.00, 0.21, 0.12, 0.10), ring(-1.34 - 0.05 * (i % 2) as f32, 0.23, 0.13, 0.13)], [true, false], m);
            for q in [-1.0f32, 1.0] { k.gut(&[(V(q * 0.17, -0.12, 0.0), 0.058), (V(q * 0.235, -0.42, -0.01), 0.052), (V(q * 0.245, -0.74, -0.03), 0.046)], 7, m); }
            for j in 0..3 { k.lathe([0.02, -0.30 - 0.20 * j as f32, -0.105 - 0.008 * j as f32], [0.0, 0.0, -1.0], &[[0.014, 0.0], [0.014, 0.006], [0.004, 0.009]], 6, S::BONE.lit(0.6)); }
        });
    }
    // ---- whoever is behind the third: a hat, an egg under it, two shoes. One sees them only when one knows
    k.part("somebody", [COATS[2][0], 0.0, COATS[2][2] + 0.02], |k| {
        k.loft(&[([0.0, 1.86, 0.0], [0.06, 0.07], 2.0), ([0.0, 1.90, 0.0], [0.15, 0.17], 2.0), ([0.0, 1.99, 0.0], [0.18, 0.21], 2.0), ([0.0, 2.07, 0.0], [0.13, 0.15], 2.0)], [0.0, 1.0, 0.0], 12, S::STEEL.weave(Weave::Cast).rust(0.0, 3.0).polish(1.0).lit(0.75));
        k.lathe([0.0, 2.02, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.17, 0.004], [0.17, 0.014], [0.108, 0.018], [0.100, 0.10], [0.0, 0.11]], 12, cloth(3));
        for x in [-0.09f32, 0.09] {
            k.gut(&[(V(x, 0.62, 0.0), 0.054), (V(x, 0.10, 0.0), 0.052)], 7, cloth(3).lit(0.8));
            k.loft(&[([x, 0.030, 0.06], [0.080, 0.05], 2.8), ([x, 0.040, 0.0], [0.090, 0.07], 2.8), ([x, 0.028, -0.10], [0.095, 0.05], 2.8), ([x, 0.020, -0.16], [0.070, 0.03], 2.6)], [0.0, 0.0, -1.0], 7, S::OIL.lit(1.2));
        }
        k.tube([0.0, 1.70, 0.0], [0.0, 1.88, 0.0], 0.05, 8, cloth(3));
    });
}
/// What else is needed: a post with a brass plate on which a needle can be watched; a block of stone, and an iron that holds a shaft; a post with a ring; a thimble.
fn small(k: &mut Bench, w: &Dress) {
    // ---- the post
    let p = DIAL;
    k.lathe([p[0], 0.0, p[2]], [0.0, 1.0, 0.0], &[[0.15, 0.0], [0.15, 0.03], [0.06, 0.06]], 10, w.iron);
    k.gut(&[(V(p[0], 0.04, p[2]), 0.034), (V(p[0] + 0.01, 0.50, p[2]), 0.024), (V(p[0], p[1] - 0.04, p[2]), 0.036)], 7, w.bone);
    k.lathe([p[0], p[1] - 0.030, p[2]], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.17, 0.012], [0.175, 0.024], [0.165, 0.030]], 20, w.brass);
    // (round its rim, where others have the points of the compass, there are strokes, one for each of a hundred and twenty places)
    for i in 0..24 { let a = i as f32 / 24.0 * TAU; k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(a), V(p[0], p[1] + 0.0006, p[2])), |k| { k.cube([0.0, 0.0, -0.150], [0.004, 0.002, if i % 6 == 0 { 0.026 } else { 0.014 }], S::OIL); }); }
    k.part("plate", [p[0], p[1], p[2]], |k| { k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.125, 0.0], [0.125, 0.006], [0.118, 0.008]], 18, S::STEEL); k.cube([0.0, 0.0075, -0.110], [0.010, 0.003, 0.022], S::ENAMEL_RED); });
    // ---- the stone, and the iron before it
    let q = STONE;
    k.hull([[q[0] - 0.24, 0.0, q[2] - 0.20], [q[0] + 0.22, 0.0, q[2] - 0.22], [q[0] + 0.24, 0.0, q[2] + 0.19], [q[0] - 0.22, 0.0, q[2] + 0.20], [q[0] - 0.20, q[1], q[2] - 0.17], [q[0] + 0.17, q[1] - 0.03, q[2] - 0.18], [q[0] + 0.19, q[1] + 0.01, q[2] + 0.15], [q[0] - 0.18, q[1] - 0.02, q[2] + 0.16]], S::FIREBRICK.weave(Weave::Cast).dyed(0x8A8880, 0.9));
    k.block([q[0], 0.0, q[2]], [0.5, 0.46, 0.44]);
    let c = CLEVIS;
    k.lathe([c[0], 0.0, c[2]], [0.0, 1.0, 0.0], &[[0.20, 0.0], [0.20, 0.04], [0.09, 0.08]], 10, w.iron);
    k.gut(&[(V(c[0], 0.05, c[2]), 0.066), (V(c[0] + 0.03, 0.36, c[2]), 0.044), (V(c[0], c[1] - 0.15, c[2]), 0.070)], 8, w.bone);
    k.cube([c[0], c[1] - 0.135, c[2]], [0.13, 0.05, 0.38], w.iron);
    k.block([c[0], 0.0, c[2]], [0.24, 0.80, 0.30]);
    // (two jaws, that come together about whatever is between them; and a screw through both)
    for (n, z) in [("jaw.a", -1.0f32), ("jaw.b", 1.0)] {
        k.part(n, [c[0], c[1] - 0.11, c[2] + z * JAW], |k| {
            k.cube([0.0, 0.115, 0.012 * z], [0.11, 0.23, 0.024], w.iron);
            k.cube([0.0, 0.115, -0.004 * z], [0.09, 0.10, 0.012], S::HIDE.lit(0.8));
            k.lathe([0.0, 0.12, 0.024 * z], [0.0, 0.0, z], &[[0.026, 0.0], [0.026, 0.02], [0.012, 0.03], [0.012, 0.07]], 7, S::STEEL);
        });
    }
    // ---- a thimble, and nobody knows whose
    k.part("thimble", THIMBLE, |k| { k.lathe([0.0, -0.012, 0.0], [0.0, 1.0, 0.0], &[[0.0115, 0.0], [0.0118, 0.003], [0.0100, 0.020], [0.0060, 0.026], [0.0, 0.027]], 9, S::BRASS.lit(1.35)); });
    // (a cup, to be held out)
    k.part("cup", [STONE[0] + 0.06, STONE[1] + 0.035, STONE[2]], |k| { k.lathe([0.0, -0.045, 0.0], [0.0, 1.0, 0.0], &[[0.026, 0.0], [0.034, 0.012], [0.042, 0.090], [0.036, 0.090], [0.028, 0.016]], 11, S::ENAMEL.rust(0.0, 3.0).lit(1.05)); k.gut(&[(V(0.036, 0.028, 0.0), 0.006), (V(0.062, 0.018, 0.0), 0.006), (V(0.056, -0.018, 0.0), 0.006), (V(0.032, -0.022, 0.0), 0.005)], 5, S::ENAMEL.rust(0.0, 3.0)); });
}
/// One lamp on a cord, such as every kitchen has; where a throat has something else hanging.
fn lamp(k: &mut Bench, w: &Dress) {
    let l = LAMP;
    k.lathe([l[0], 5.12, l[2]], [0.0, -1.0, 0.0], &[[0.07, 0.0], [0.07, 0.03], [0.02, 0.06]], 8, w.brass);
    k.gut(&[(V(l[0], 5.12, l[2]), 0.02), (V(l[0], 5.20, 0.62), 0.02)], 5, w.iron);
    k.part("lamp", [l[0], 5.06, l[2]], |k| {
        let d = 5.06 - l[1];
        k.tube([0.0; 3], [0.0, -d + 0.08, 0.0], 0.008, 5, S::HOSE);
        k.lathe([0.0, -d + 0.10, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.034, 0.030], [0.160, 0.110], [0.170, 0.150]], 14, if w.black { S::BLACK_IRON } else { S::ENAMEL_GREEN });
        k.lathe([0.0, -d + 0.02, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.045, 0.030], [0.040, 0.064], [0.0, 0.080]], 8, if w.black { S::LAMP_COLD } else { S::LAMP_AMBER });
        k.lamp([0.0, -d - 0.16, 0.0], if w.black { [0.66, 0.84, 1.0] } else { [1.0, 0.80, 0.50] }, 6.5);
        // (a cord to pull, with an acorn at its end)
        k.tube([0.13, -d - 0.04, 0.0], [0.13, -d - 0.34, 0.0], 0.0035, 4, S::HIDE);
        k.lathe([0.13, -d - 0.33, 0.0], [0.0, -1.0, 0.0], &[[0.005, 0.0], [0.013, 0.010], [0.010, 0.030], [0.0, 0.036]], 6, S::HIDE.lit(1.3));
    });
}
/// The fist: out of the roof, on a plate with eight bolts.
fn fist(k: &mut Bench, w: &Dress) {
    let p = PALATE;
    k.lathe([p[0], 5.16, p[2]], [0.0, -1.0, 0.0], &[[0.30, 0.0], [0.30, 0.06], [0.22, 0.10], [0.20, 0.62], [0.26, 0.70], [0.26, 0.86]], 12, w.iron);
    for i in 0..8 { let a = i as f32 / 8.0 * TAU; k.bolt([p[0] + a.cos() * 0.26, 5.10, p[2] + a.sin() * 0.26], [0.0, -1.0, 0.0], 0.026, S::STEEL); }
    k.gut(&[(V(p[0] + 0.12, 5.10, p[2] + 0.18), 0.030), (V(p[0] + 0.34, 4.72, p[2] + 0.34), 0.046), (V(p[0] + 0.20, 4.42, p[2] + 0.16), 0.030)], 6, S::SINEW);
    let a = k.arm("fist", p, [180.0, 0.0, 0.0], REACH, if w.black { Manner::Mill } else { Manner::Bone }, Tool::Hand(HAND));
    let foot = k.rest_of(k.arms[a].foot).inverse();
    k.at_home(a, foot.transform_point3(V(HANGS[0] + k.spot([0.0; 3]).x, HANGS[1], HANGS[2])).into(), foot.transform_vector3(V(-0.20, -0.96, -0.20)).into());
}
/// A coat on a hanger, on a trolley that runs along the lane: two sleeves that can be lifted; and pinned to it, where a face would be, a likeness. As long as nobody wants it it is drawn up under the roof, at the far end.
fn coat(k: &mut Bench, w: &Dress, s: &Spec) {
    let (o, e) = (shift(s), end(s));
    let y = 3.30;
    k.tube([e + 0.15, y, LANE[1] - 0.16], [o + 1.10, y, LANE[1] - 0.16], 0.022, 7, S::STEEL);
    for x in [e + 0.20, (e + o + 1.1) * 0.5, o + 1.05] { k.gut(&[(V(x, y, LANE[1] - 0.16), 0.022), (V(x, y + 0.30, LANE[1] + 0.10), 0.020), (V(x, 5.18, 0.62), 0.030)], 6, w.bone); }
    let q = k.part("target", [e + 0.62, y, LANE[1] - 0.16], |k| {
        for x in [-0.09f32, 0.09] { k.tube([x, 0.045, -0.030], [x, 0.045, 0.030], 0.030, 8, w.brass); }
        k.cube([0.0, -0.035, 0.0], [0.26, 0.05, 0.05], w.iron);
        // (a drum, and it is let down from that)
        k.tube([0.0, -0.09, -0.05], [0.0, -0.09, 0.05], 0.045, 8, S::COIL);
        // (and over a little wheel at the end of an arm, so that it hangs in the middle of the lane)
        k.beam([0.0, -0.050, 0.020], [0.0, -0.062, 0.168], 0.016, 0.022, w.iron);
        k.tube([0.0, -0.062, 0.152], [0.0, -0.108, 0.158], 0.008, 5, w.iron);
        k.lathe([-0.009, -0.112, 0.160], [1.0, 0.0, 0.0], &[[0.010, 0.0], [0.024, 0.002], [0.018, 0.009], [0.024, 0.016], [0.010, 0.018]], 9, w.brass);
    });
    let q = k.on(q, |k| k.bone("sway", [0.0, -0.12, 0.16]));
    k.on(q, |k| k.part("cord", [0.0; 3], |k| { k.tube([0.0; 3], [0.0, -LOW, 0.0], 0.007, 5, S::STEEL); }));
    let hung = k.on(q, |k| k.part("hung", [0.0, -LOW, 0.0], |k| {
        let m = cloth(1);
        k.tube([0.0, 0.0, 0.0], [0.0, -0.30, 0.0], 0.007, 5, S::STEEL);
        // (it hangs square to the lane: whoever aims has all of it before them)
        k.gut(&[(V(0.0, -0.40, -0.24), 0.012), (V(0.0, -0.32, -0.10), 0.014), (V(0.0, -0.29, 0.0), 0.016), (V(0.0, -0.32, 0.10), 0.014), (V(0.0, -0.40, 0.24), 0.012)], 6, S::HIDE.lit(1.2));
        let ring = |y: f32, a: f32, b: f32, f: f32| -> Vec<Vec3> { (0..14).map(|j| { let t = j as f32 / 14.0 * TAU; let q = 1.0 + f * if j % 2 == 0 { 1.0 } else { -1.0 }; V(t.cos() * a * q, y, t.sin() * b * q) }).collect() };
        k.skin(&[ring(-0.31, 0.04, 0.05, 0.0), ring(-0.35, 0.075, 0.15, 0.01), ring(-0.44, 0.110, 0.235, 0.02), ring(-0.80, 0.115, 0.205, 0.04), ring(-1.25, 0.145, 0.235, 0.07), ring(-1.58, 0.160, 0.260, 0.09)], [true, false], m);
        for j in 0..3 { k.lathe([0.112 + 0.003 * j as f32, -0.62 - 0.17 * j as f32, 0.015], [1.0, 0.0, 0.0], &[[0.015, 0.0], [0.015, 0.006], [0.005, 0.009]], 7, S::BONE.lit(0.6)); }
        // the likeness of whoever has ordered her: whoever can draws it (`likeness`). It is clipped to the wire, above and below
        for y in [-0.012f32, -0.225] { k.tube([-0.004, y, 0.0], [0.072, y, 0.0], 0.005, 5, S::STEEL); }
        k.cube([0.075, -0.115, 0.0], [0.010, 0.32, 0.26], S::HIDE.lit(1.3));
        fine(k, [V(0.0815, 0.035, 0.12), V(0.0815, -0.265, 0.12), V(0.0815, -0.265, -0.12), V(0.0815, 0.035, -0.12)], Vec3::X, 24, 30, S::SHELL, |t| {
            let (paper, ink): (Rgba, Rgba) = ([206, 200, 184, 255], [48, 46, 50, 255]);
            for y in 0..t.h { for x in 0..t.w { t.put(x, y, paper); } }
            for y in 5..20 { for x in 7..17 { let (a, b) = (x as f32 - 11.5, (y as f32 - 12.0) * 0.72); if a * a + b * b < 25.0 { t.put(x, y, if (x + y) % 2 == 0 && y < 9 { ink } else { [158, 150, 138, 255] }); } } }
            for x in 4..20 { for y in 22 + (x - 12i32).abs() / 4..30 { t.put(x, y, ink); } }
        });
        for z in [-0.09f32, 0.09] { k.tube([0.080, 0.022, z], [0.092, 0.022, z], 0.007, 5, S::ENAMEL_RED); }
        k.socket("likeness", [0.084, -0.115, 0.0], [1.0, 0.0, 0.0]);
        k.part("shot", [0.118, -0.74, 0.03], |k| { k.lathe([0.0; 3], [1.0, 0.0, 0.0], &[[0.028, 0.0], [0.018, 0.004], [0.0, 0.002]], 8, S::OIL); });
    }));
    k.on(hung, |k| for (n, z) in [("sleeve.a", 1.0f32), ("sleeve.b", -1.0)] {
        k.part(n, [0.0, -0.42, z * 0.215], |k| { k.gut(&[(V(0.0, 0.02, 0.0), 0.062), (V(0.01, -0.30, z * 0.03), 0.054), (V(0.03, -0.62, z * 0.03), 0.046)], 8, cloth(1)); k.lathe([0.031, -0.60, z * 0.03], [0.05, -1.0, 0.0], &[[0.030, 0.0], [0.030, 0.05]], 8, S::SHELL.lit(0.9)); });
    });
}
/// The gun of the house: a barrel on a post, that looks along the lane, for whatever has to be shot at; and a lanyard.
fn gun(k: &mut Bench, w: &Dress, h: f32) {
    let (x, z, y) = (h - GUN[0], LANE[1], LANE[0]);
    k.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.24, 0.05], [0.10, 0.10]], 10, w.iron);
    k.gut(&[(V(x, 0.06, z), 0.070), (V(x + 0.02, 0.70, z), 0.050), (V(x, y - 0.14, z), 0.076)], 8, w.bone);
    for q in [-0.075f32, 0.075] { k.cube([x, y - 0.03, z + q], [0.11, 0.22, 0.022], w.iron); }
    k.tube([x, y, z - 0.10], [x, y, z + 0.10], 0.018, 8, S::STEEL);
    k.part("gun", [x, y, z], |k| {
        // (it looks to -x: a breech, a jacket with ribs, a muzzle that has been hot)
        k.lathe([0.24, 0.0, 0.0], [-1.0, 0.0, 0.0], &[[0.030, 0.0], [0.062, 0.02], [0.066, 0.20], [0.052, 0.24], [0.044, 0.30], [0.050, 0.34], [0.040, 0.38], [0.036, 0.76], [0.046, 0.78], [0.046, 0.84], [0.024, 0.86], [0.020, 0.78]], 12, S::BLACK_IRON.polish(0.6));
        for i in 0..5 { k.lathe([-0.16 - 0.055 * i as f32, 0.0, 0.0], [-1.0, 0.0, 0.0], &[[0.038, 0.0], [0.050, 0.006], [0.050, 0.016], [0.038, 0.022]], 10, S::BLACK_IRON); }
        k.cube([0.12, 0.070, 0.0], [0.10, 0.030, 0.040], w.brass);
        k.socket("muzzle", [-0.62, 0.0, 0.0], [-1.0, 0.0, 0.0]);
        k.part("hammer", [0.20, 0.055, 0.0], |k| { k.cube([0.0, 0.050, 0.0], [0.026, 0.100, 0.022], S::STEEL); k.lathe([0.0, 0.10, -0.022], [0.0, 0.0, 1.0], &[[0.016, 0.0], [0.016, 0.044]], 6, S::STEEL); });
    });
    // (its lanyard, as long as anybody's who does not want to stand beside it)
    k.part("lanyard", [x + 0.16, y - 0.05, z - 0.03], |k| { k.gut(&[(V(0.0, 0.0, 0.0), 0.006), (V(0.02, -0.16, -0.05), 0.005), (V(0.01, -0.34, -0.06), 0.006)], 4, S::HIDE); k.lathe([0.01, -0.34, -0.06], [0.0, -1.0, 0.0], &[[0.006, 0.0], [0.016, 0.012], [0.014, 0.036], [0.0, 0.044]], 7, S::ENAMEL_RED); });
}
/// A blind of iron before one half of it: whoever is to look out into the hall looks at it first.
fn blind(k: &mut Bench, w: &Dress, o: f32) {
    let [a, b, y, long] = BLIND;
    let (a, b, z) = (o + a, o + b, -2.18);
    k.tube([a - 0.06, y, z], [b + 0.06, y, z], 0.030, 8, w.iron);
    k.part("roller", [(a + b) * 0.5, y, z], |k| { k.tube([-(b - a) * 0.5, 0.0, 0.0], [(b - a) * 0.5, 0.0, 0.0], 0.085, 10, S::PLATE_DARK.rust(0.10, 5.0)); });
    for x in [a - 0.05, b + 0.05] {
        k.cube([x, y, z], [0.05, 0.26, 0.22], w.iron);
        k.gut(&[(V(x, y + 0.10, z), 0.030), (V(x, y + 0.62, z + 0.30), 0.026), (V(x, 5.10, 0.10), 0.034), (V(x, 5.19, 0.60), 0.040)], 6, w.bone);
        // (a groove in which it runs)
        k.cube([x, y - long * 0.5 - 0.10, z], [0.034, long + 0.06, 0.05], w.iron);
    }
    k.part("slats", [(a + b) * 0.5, y - 0.06, z], |k| {
        let n = 13;
        for i in 0..n {
            let y = -long * (i as f32 + 0.5) / n as f32;
            k.cube([0.0, y, if i % 2 == 0 { -0.006 } else { 0.006 }], [b - a, long / n as f32 - 0.004, 0.020], S::PLATE_DARK.rust(0.12, 7.0)).band(F::Front, 0.0, 3.0, S::PLATE_RUST);
        }
    });
    k.part("hem", [(a + b) * 0.5, y - 0.06 - long, z], |k| { k.cube([0.0, -0.02, 0.0], [b - a + 0.03, 0.05, 0.045], w.iron).band(F::Front, 0.0, 9.0, S::HAZARD); });
}
/// The Proofmaster: a long neck out of the roof, a head; and hung round it a brass dial, on which he writes down how loud it was. (He cannot hear it. He looks at whoever can.)
fn master(k: &mut Bench, s: &Spec, w: &Dress) {
    let o = shift(s);
    k.lathe([o + 0.36, 5.16, 1.30], [0.0, -1.0, 0.0], &[[0.20, 0.0], [0.20, 0.05], [0.13, 0.10], [0.13, 0.20]], 10, w.iron);
    k.gut(&[(V(o + 0.36, 5.14, 1.30), 0.05), (V(o + 0.36, 5.20, 0.62), 0.05)], 6, w.iron);
    let n = k.arm("neck", [o + 0.36, 4.98, 1.30], [180.0, 0.0, 0.0], Size { upper: 1.50, fore: 1.50, heft: 0.155 }, Manner::Spine, Tool::Bare(0.10));
    k.shortest.push(n);
    let tool = k.arms[n].tool;
    let bone = w.bone;
    k.on(tool, |k| {
        let q = k.bone_r("collar", [0.0, -0.16, 0.0], [0.0, 0.0, 180.0]);
        k.on(q, |k| {
            k.gut(&[(V(0.0, -0.21, 0.0), 0.046), (V(0.0, -0.14, 0.0), 0.050)], 7, bone);
            throat::made(k, 0, [0.0; 3], s.house, true, [true, false]);
            // the dial, on a chain, where others have a tie
            k.gut(&[(V(-0.075, -0.075, -0.030), 0.004), (V(-0.050, -0.150, -0.085), 0.004), (V(0.0, -0.185, -0.105), 0.005), (V(0.050, -0.150, -0.085), 0.004), (V(0.075, -0.075, -0.030), 0.004)], 4, w.brass);
            k.dial("loud", [0.0, -0.262, -0.085], [0.0, 0.10, -1.0], 0.082);
        });
    });
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// The angle of the dial for so loud: 0 nothing, 1 as loud as there is.
pub fn loud(v: f32) -> f32 {
    -118.0 + 252.0 * v.clamp(0.0, 1.05)
}
pub fn lamp_of(rig: &Rig, part: &str) -> usize {
    let b = rig.bone(part);
    rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0)
}
/// How somebody's head on that neck is held, by itself: over the table and a little behind it, looking down.
pub fn perch(o: f32) -> (Vec3, Vec3) {
    (V(o + PERCH[0], PERCH[1], PERCH[2]), V(o - 0.30, 0.95, -0.95))
}
const REHEARSAL: f32 = super::cradle::beats(14.0);

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (o, seed, c) = (shift(sp), n.seed as u64, n.clock);
    throat::alive(rig, p, n, 0);
    idle::knows(rig, p, n, [[o - 1.4, 1.1, -1.4], [o + 2.0, 2.4, 0.2]]);
    cradle::habit(rig, p, n);
    customer::habit(rig, p, n, YAW);
    let b = |x: &str| rig.bone(x);
    for x in ["hole0", "hole1", "hole2", "hole3", "hole4", "dent", "cup"] { p.grow[b(x) as usize] = Vec3::splat(GONE); }
    // ---- the lamp swings a little, as if somebody had just gone past it
    p.turn(b("lamp"), Vec3::X, 1.1 * (c * 1.55).sin() * (0.5 + 0.5 * stir(c * 0.09, seed ^ 3)));
    p.turn(b("lamp"), Vec3::Z, 0.9 * (c * 1.55 + 1.1).sin() * (0.5 + 0.5 * stir(c * 0.07, seed ^ 4)));
    let l = lamp_of(rig, "lamp");
    p.lamp[l] = 0.92 + 0.08 * stir(c * 2.0, seed ^ 5);
    let l = lamp_of(rig, "glow.table");
    p.lamp[l] = 0.0;
    // ---- four coats, and a draught
    for i in 0..4 { p.turn(b(&format!("coat{i}")), Vec3::Z, stir(c * 0.23 + 3.0 * i as f32, seed ^ 6) * 1.8); }
    p.turn(b("sheet"), Vec3::Z, stir(c * 0.4, seed ^ 7) * 0.5);
    // ---- the coat for shooting at is drawn up out of the way; the blind is rolled up
    if rig.has("hung").is_some() {
        p.slide(b("hung"), Vec3::Y * UP);
        p.grow[b("cord") as usize] = Vec3::new(1.0, 1.0 - UP / LOW, 1.0);
        p.turn(b("sway"), Vec3::Z, stir(c * 0.21, seed ^ 19) * 1.2);
        p.grow[b("slats") as usize] = Vec3::new(1.0, 0.02, 1.0);
        p.slide(b("hem"), Vec3::Y * BLIND[3] * 0.98);
        p.grow[b("shot") as usize] = Vec3::splat(GONE);
    }
    p.turn(b("loud"), Vec3::Z, loud(0.0) + stir(c * 1.7, seed ^ 8) * 1.4);
    p.turn(b("plate"), Vec3::Y, stir(c * 0.06, seed ^ 9) * 60.0);
    p.slide(b("jaw.a"), Vec3::NEG_Z * 0.004 * stir(c * 0.3, seed ^ 20));
    // ---- he hangs over the table and looks at whoever comes; the fist hangs, and opens and shuts once in a while, as hands do that have nothing to hold
    let near = since(n.clocks.near, 1.2, 2.0) * idle(n);
    let (at, to) = perch(o);
    let q = V(stir(c * 0.23, seed ^ 11) * 0.10, stir(c * 0.31, seed ^ 12) * 0.06, stir(c * 0.19, seed ^ 13) * 0.08);
    let you = n.eyes.unwrap_or(V(0.0, 1.6, -4.0));
    let at = at + q + (V(you.x.clamp(o - 1.5, o + 1.9), 2.05, -0.55) - at) * near;
    let (up, roll) = super::pickup::looks(at, to.lerp(you, near) + q * 4.0, 0.7);
    let (s, w) = (Spot::At(at - up * 0.06), Way::Dir(up));
    p.reach[rig.arm("neck")] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll, open: 0.0, shake: Vec3::ZERO });
    let a = V(stir(c * 0.17, seed ^ 14) * 0.05, stir(c * 0.21, seed ^ 15) * 0.05, stir(c * 0.15, seed ^ 16) * 0.05);
    let (s, w) = (Spot::At(V(o + HANGS[0], HANGS[1], HANGS[2]) + a), Way::Dir(V(-0.20, -0.96, -0.20).normalize()));
    p.reach[rig.arm("fist")] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: stir(c * 0.13, seed ^ 17) * 12.0, open: 0.30 + 0.25 * stir(c * 0.29, seed ^ 18), shake: Vec3::ZERO });
    cradle::practises(rig, sp, p, n, MAKE.id, REHEARSAL, &[], &|s, i| super::proof_score::rehearses(s, rig, sp, i));
}

#[path = "proof_says.rs"]
mod says;
pub use says::LINES;
