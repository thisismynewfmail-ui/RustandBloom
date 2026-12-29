//! The bearer. A pot as big as a room on two ropes, held at the hips by a wishbone, with fire standing on it and a beard of slag; over it a bridge, a crab with a hump, and a cab with one window
//! from which somebody looks down who knows how many are in every pot, and says so to nobody. (-47, on a bridge of its own; runs it: staff, the Kettleman, in the cab: careful to the
//! point of fear.)
//!
<<<<<<< TREE
//! Its origin is on the floor where it is filled: under the end of the furnace's runner (`out.0` there). That is where it hangs when it has nothing to do, its rim at 2.05. The house lays two
//! rails along z at a height of [`rails`]: one at x = [`RAIL`], to its right, the other `Spec::long` to the left of that (sockets `rail.l`, `rail.r`). `Job::at`: what it goes to: the rim of a mould, the cup of the book, the edge
//! of the pit, the end of the Line. `Now::state`: how full it is.
=======
//! Its origin is on the floor where it is filled, in the middle between the rails: there the tongue of the furnace's runner comes down over its rim, and there it hangs when it has nothing to do, its rim
//! at 2.05. The rails (`foundry::runway`) it brings itself, as far as it goes. `Job::at`: what it goes to: the cup of the cast, the cup of the book, the middle of the pit, the end of the Line; what lies
//! beyond its rails it comes as near to as it can. It turns its lip to whatever it pours into. `Now::state`: how full it is.
>>>>>>> DRAFT
//!
//! `in`: where it is filled; `out.0`: `cast`; `out.1`: `book`, to which it is drawn up in a cup on a chain; `out.2`: the pit.
//! What it does (`Deed`): `pour`: `Serve(0)`; `likeness`: `Serve(1)`; `dump`: `Serve(2)`; `over`: `Serve(3)`.

use super::foundry::*;
use super::*;
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::{Cord, Join, Spot};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What, BEAT};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "ladle",
    name: "the bearer",
    sort: Sort::Station,
    room: [9.0, 4.0, 16.0],
    options: &[
        Choice { id: "pour", name: "Pour", about: "Up, across, and twelve times over the wheel.", takes: takes::LOAD },
        Choice { id: "likeness", name: "For the book", about: "A cup is let down on a chain. A thread as thick as a finger.", takes: takes::LOAD },
        Choice { id: "dump", name: "Dump", about: "What is left, down into the pit under the netting. It lights the roof.", takes: takes::LOAD },
        Choice { id: "over", name: "Past the end of the Line", about: "Slowly, and tipped by two degrees.", takes: takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [4.2, 24.0, 4.0, 15.0],
};

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Voice::Staff, "bells", Temper::Any, "Three strokes. Backs to it, please. All of you."),
    l(Voice::Staff, "bells", Temper::Exact, "Six tonnes one. I have told nobody how many that is."),
    l(Voice::Staff, "bells", Temper::Soft, "I am coming over. Please don't stand there. Please don't anybody stand there."),
    l(Voice::Staff, "under", Temper::Any, "I can wait. I do not go over anybody."),
    l(Voice::Staff, "under", Temper::Sour, "You with the barrow. Out from under."),
    l(Voice::Staff, "under", Temper::Soft, "There is somebody under me. There is somebody under me."),
    l(Voice::Staff, "pour", Temper::Any, "Twelve. I count them. Don't talk to me until twelve."),
    l(Voice::Staff, "pour", Temper::Exact, "Forty kilos to a mould, and a breath between."),
    l(Voice::Staff, "spilt", Temper::Any, "That is on the floor. That is somebody, on the floor. Sand!"),
    l(Voice::Staff, "spilt", Temper::Soft, "Oh no. No, no. Fetch the sand."),
    l(Voice::Staff, "empty", Temper::Any, "That was all of them."),
    l(Voice::Staff, "empty", Temper::Soft, "Twelve. I said good night to every one."),
    l(Voice::Staff, "back", Temper::Any, "It feels heavier when it is empty. I can't explain it."),
    l(Voice::Staff, "thread", Temper::Any, "Nobody breathe."),
    l(Voice::Staff, "thread", Temper::Exact, "As thick as a finger, it says here. It does not say whose."),
    l(Voice::Staff, "frozen", Temper::Any, "It has stopped. It does that when it knows somebody."),
    l(Voice::Staff, "frozen", Temper::Sour, "Frozen. Come on. Come on."),
    l(Voice::Staff, "dump", Temper::Any, "Turn round. You don't want to see who hangs up there."),
    l(Voice::Staff, "dump", Temper::Exact, "Slag. There is nobody in slag. I have asked."),
    l(Voice::Staff, "over", Temper::Any, "I was told to go past. I am only going past."),
    l(Voice::Staff, "over", Temper::Sour, "Two degrees, it says. It does not say what for."),
    l(Voice::Staff, "stops", Temper::Any, "I am not allowed to stop here. I stop here every time."),
    l(Voice::Staff, "stops", Temper::Fond, "Warm enough?"),
    l(Voice::Watcher, "past", Temper::Any, "Don't look up until it is past."),
    l(Voice::Watcher, "past", Temper::Talks, "One used to take one's hat off. Now one only stands."),
    l(Voice::Watcher, "likeness", Temper::Any, "It goes in like a thread into a needle. Look. No, don't."),
    l(Voice::Watcher, "roof", Temper::Any, "There are people up there."),
    l(Voice::Watcher, "roof", Temper::Talks, "I never knew that it went up so far. I wish that I did not."),
    l(Voice::Watcher, "gone by", Temper::Any, "It was quite pleasant, the warmth. That is what I can't forgive."),
    l(Voice::Watcher, "gone by", Temper::Numb, "It knew us. One could feel that."),
];

<<<<<<< TREE
/// How high the rails lie on which its bridge runs.
pub fn rails(_: &Spec) -> f32 {
    13.9
}
/// Where they lie: so far to its right hand (-x), for the furnace stands at one side of the hall; and `Spec::long` from there to its left.
pub const RAIL: f32 = -2.1;
=======
>>>>>>> DRAFT
/// How high the top of the wishbone rests, and how far below that the pot has its hips.
const REST: f32 = 3.30;
const HIPS: f32 = 1.95;
/// The lip, from the hips; the hole in its foot.
const LIP: P3 = [0.0, 0.72, -1.20];
const FOOT: f32 = -1.06;
/// How far out the lake reaches, how high it stands in a full pot, and how much lower when there is nothing in it.
const WIDE: f32 = 0.86;
const LEVEL: f32 = 0.46;
const DEEP: f32 = 1.25;
const RUN: usize = 12;
const THREAD: usize = 12;
const FLOOD: usize = 8;
/// The cup for the book: how high its rim is when it has been let down, and where it hangs otherwise.
const CUP: f32 = 2.30;
const AWAY: f32 = 13.0;
/// How far along the hall it may go, from where it rests: before it there is the moon, behind it a wall.
fn along(s: &Spec) -> [f32; 2] {
    if s.house == 1 { [-6.4, 5.6] } else { [-8.0, 6.6] }
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let high = rails(s);
    // ------------------------------------------------------------------ what it runs on, and the cab: a helmet of plate with one window, a sheet of copper under it, a bell
<<<<<<< TREE
    let (crab, hoist) = crane(k, s, high, long, RAIL + long * 0.5, REST, 0.95, |k| {
=======
    if black { runway(k, s, -5.0, 6.6, &[-3.3, 1.3, 4.4]); } else { runway(k, s, -6.0, 8.0, &[-4.1, 0.9, 5.7]); }
    let (crab, hoist) = crane(k, s, REST, 0.95, |k| {
>>>>>>> DRAFT
        // (it hangs out over the front of the bridge on two arms, so that one sees straight down)
        k.both(|k| { k.gut(&[(v(0.60, 1.20, -0.90), 0.10), (v(0.66, 1.42, -1.55), 0.095), (v(0.62, 1.08, -2.10), 0.085), (v(0.50, 0.58, -2.24), 0.07)], 7, bone); });
        k.loft(&[([0.0, 0.62, -2.20], [0.70, 0.70], 2.8), ([0.0, 0.36, -2.22], [1.22, 1.12], 2.9), ([0.0, -0.45, -2.26], [1.34, 1.24], 3.2), ([0.0, -0.98, -2.24], [1.18, 1.06], 3.2), ([0.0, -1.16, -2.22], [0.70, 0.64], 2.8)], [0.0, 1.0, 0.0], 12, S::PLATE_DARK);
        // the window: he leans out of it, so it is let into a frame like an eye socket
        let rim: Vec<(Vec3, f32)> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; (v(a.sin() * 0.47, -0.22 + a.cos() * 0.36, -2.88 + 0.04 * (a * 2.0).cos()), 0.065) }).collect();
        k.gut(&rim, 6, bone);
        k.part("glow.cab", [0.0, -0.20, -2.90], |k| { k.lathe([0.0, 0.0, 0.10], [0.0, 0.0, -1.0], &[[0.45, 0.0], [0.42, 0.04], [0.0, 0.05]], 12, S::LAMP_AMBER.lit(0.75)); k.lamp([0.0, 0.0, -0.10], [1.0, 0.66, 0.30], 4.0); });
        for x in [-0.22f32, 0.0, 0.22] { k.beam([x, -0.54, -2.93], [x, 0.10, -2.93], 0.022, 0.022, S::IRON); }
        k.sheet([-0.78, -1.02, -2.98], [1.56, 0.0, 0.0], [0.0, -0.30, 1.35], S::COPPER);
        k.both(|k| { k.beam([0.70, -0.92, -2.86], [0.74, -1.06, -2.92], 0.04, 0.04, S::IRON); k.beam([0.55, -1.02, -1.80], [0.74, -1.28, -1.68], 0.04, 0.04, S::IRON); });
        k.socket("cab", [0.0, -0.62, -2.24], [0.0, 0.0, -1.0]);
        k.part("bell", [0.66, -1.05, -2.10], |k| { k.lathe([0.0, 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.03, 0.0], [0.09, 0.05], [0.13, 0.20], [0.20, 0.28]], 9, S::BRASS); k.tube([0.0, -0.20, 0.0], [0.0, -0.32, 0.0], 0.03, 6, S::IRON); });
        k.beam([0.50, -0.96, -2.10], [0.70, -0.96, -2.10], 0.04, 0.04, S::IRON);
        // (what the tail chain is fast to goes round with the pot)
        k.bone("slew", [0.0; 3]);
    }, |k| {
        // ------------------------------------------------------------------ the block the ropes run through; on a pin under it a beam in warning colours, and the wishbone
        k.cube([0.0, 0.20, 0.0], [0.44, 0.56, 0.24], S::BLACK_IRON).panel(F::Sides, 0.05);
        for x in [-0.13f32, 0.13] { k.tube([x - 0.05, 0.28, 0.0], [x + 0.05, 0.28, 0.0], 0.24, 12, S::STEEL); }
        k.tube([0.0, -0.06, 0.0], [0.0, -0.16, 0.0], 0.20, 10, S::STEEL);
        k.part("swivel", [0.0; 3], |k| {
            k.beam([-1.05, -0.40, 0.0], [1.05, -0.40, 0.0], 0.22, 0.30, S::HAZARD);
            k.both(|k| {
                k.gut(&[(v(0.0, 0.02, 0.0), 0.20), (v(0.34, -0.10, 0.0), 0.17), (v(0.86, -0.42, 0.02), 0.145), (v(1.26, -0.98, 0.04), 0.135), (v(1.39, -1.52, 0.03), 0.135), (v(1.34, -HIPS - 0.10, 0.02), 0.15), (v(1.26, -HIPS - 0.24, -0.05), 0.11), (v(1.18, -HIPS - 0.22, -0.20), 0.05)], 9, bone);
                k.tendons([0.10, -0.16, -0.08], [0.92, -0.50, -0.12], [1.30, -1.20, -0.10], 3, 0.030, S::SINEW_DARK);
            });
            k.spine(&[[-0.80, -0.36, 0.20], [0.0, 0.10, 0.24], [0.80, -0.36, 0.20]], [0.0, 0.3, 1.0], 0.20, 0.20, bone);
            pot(k, bone);
            // what stands on it
            k.part("glow.under", [0.0, -HIPS + 0.40, -1.42], |k| k.lamp([0.0; 3], [1.0, 0.42, 0.10], 7.5));
        });
    });
    let id = |k: &Bench, n: &str| k.bones.iter().position(|b| b.name == n).unwrap_or(0) as Id;
    let (pot, slew, bridge) = (id(k, "pot"), id(k, "slew"), id(k, "bridge"));
    // ------------------------------------------------------------------ ropes, the chain that tips it, and the long loop of cable that feeds the crab
    for (i, x) in [-0.20f32, 0.20].into_iter().enumerate() { k.cable(&format!("rope{i}"), (crab, [x * 1.5, DRUM + 0.18, 0.0]), (hoist, [x, 0.36, 0.0]), high + DRUM - REST, 0.038, S::BLACK_IRON); taut(k); }
    k.chain("tail", (slew, [0.0, DRUM - 0.05, 0.72]), (pot, [0.0, FOOT - 0.05, 0.80]), high + DRUM - REST + HIPS + 0.9, 0.10, S::IRON);
    taut(k);
<<<<<<< TREE
    let bridge = k.bones.iter().position(|b| b.name == "bridge").unwrap_or(0) as Id;
    slack(k, "feed", (bridge, [RAIL + long - 0.5, 0.72, 1.32], [-0.6, -0.8, 0.0]), (crab, [0.70, 1.20, 1.10], [0.6, -0.5, 0.2]), long * 0.80, 0.055, 26, S::HOSE);
=======
    let h = apart(s);
    slack(k, "feed", (bridge, [h - 0.4, 0.72, 1.32], [-0.6, -0.8, 0.0]), (crab, [0.70, 1.20, 1.10], [0.6, -0.5, 0.2]), h * 1.75, 0.055, 22, S::HOSE);
>>>>>>> DRAFT
    // ------------------------------------------------------------------ what runs out of it: over the lip, and through the hole in its foot; a drop, and the star it leaves
    k.on(pot, |k| { stream(k, "run", [0.0, LIP[1] + 0.03, LIP[2] - 0.08], [0.0, 0.10, -1.0], [0.0, 0.4, -2.2], RUN, 0.082, S::MOLTEN); });
    k.on(pot, |k| { flood(k, "flood", [0.0, LIP[1] - 0.02, LIP[2] + 0.10], [0.0, -1.4, -2.2]); });
    k.on(pot, |k| { stream(k, "thread", [0.0, FOOT - 0.08, 0.0], [0.0, -1.0, 0.0], [0.0, 0.1, 0.0], THREAD, 0.026, S::MOLTEN); });
    k.part("drip", [0.0, REST - HIPS + 0.62, -1.27], |k| { k.lathe([0.0, 0.06, 0.0], [0.0, -1.0, 0.0], &[[0.008, 0.0], [0.028, 0.06], [0.034, 0.10], [0.014, 0.13]], 6, S::MOLTEN); });
    k.part("star", [0.0, 0.012, -1.27], |k| { let q: Vec<[f32; 2]> = (0..14).map(|i| { let a = i as f32 / 14.0 * TAU; let r = if i % 2 == 0 { 0.17 + 0.05 * ((i * 5) % 7) as f32 / 7.0 } else { 0.06 }; [a.cos() * r, a.sin() * r] }).collect(); k.turned([0.0; 3], [90.0, 0.0, 0.0], |k| { k.plate([0.0; 3], &q, 0.016, S::BLACK_IRON); }); });
    k.stand([0.0, 0.0, -1.27], [0.5, 0.006, 0.5], S::SOOTED);
    // ------------------------------------------------------------------ the cup that is let down from the book: a skull-cap of brick at the end of a long bent bone, that reaches under the pot from the
    // side; on a chain that comes out of the dark
    let top = k.bone("cup.top", [0.0, AWAY + 2.6, -1.78]);
    let cup = k.part("cup", [0.0, AWAY, 0.0], |k| {
        k.vessel([0.0, -0.27, 0.0], &[[0.08, 0.0], [0.16, 0.07], [0.20, 0.20], [0.215, 0.27]], 0.035, 11, S::SOOTED, S::FIREBRICK.lit(0.9));
        k.gut(&[(v(0.0, 1.50, -1.78), 0.045), (v(0.0, 1.05, -1.84), 0.070), (v(0.0, 0.42, -1.74), 0.075), (v(0.0, -0.12, -1.30), 0.080), (v(0.0, -0.36, -0.66), 0.070), (v(0.0, -0.36, -0.10), 0.060)], 7, bone);
        for i in 0..4 { let a = i as f32 / 4.0 * TAU + 0.4; let q = |r: f32, y: f32| v(a.sin() * r, y, a.cos() * r); k.gut(&[(q(0.03, -0.37), 0.034), (q(0.17, -0.27), 0.028), (q(0.245, -0.08), 0.024), (q(0.225, 0.07), 0.010)], 5, bone); }
        k.tendons([0.0, 1.00, -1.80], [-0.16, -0.22, -0.30], [0.16, -0.22, -0.30], 2, 0.016, S::SINEW_DARK);
        k.tube([0.0, 1.46, -1.78], [0.0, 1.60, -1.78], 0.055, 8, S::STEEL);
        k.part("cup.lake", [0.0, -0.07, 0.0], |k| { k.lid(&Bench::round(Vec3::ZERO, Vec3::Y, 0.17, 9), Vec3::Y, S::MOLTEN); });
    });
    k.chain("cup.chain", (top, [0.0; 3]), (cup, [0.0, 1.58, -1.78]), AWAY - CUP + 1.0, 0.085, S::IRON);
    taut(k);
    // ------------------------------------------------------------------ where it hangs: a ring of brick on the floor, black with what has missed it
    shell(k, [0.0, 0.0, 0.0], &[[1.45, 0.0], [1.42, 0.10], [1.06, 0.12], [1.02, 0.0]], 16, S::FIREBRICK);
    k.socket("in", [0.0, REST - HIPS + 0.74, 0.0], [0.0, -1.0, 0.0]);
    k.socket("out.0", [0.0, 1.0, -1.4], [0.0, -1.0, 0.0]);
    k.socket("out.1", [0.0, 0.3, 0.0], [0.0, -1.0, 0.0]);
    k.socket("out.2", [0.0, 0.8, -1.4], [0.0, -1.0, 0.0]);
}
/// The pot, that turns about its hips; the lake in it, the stopper.
fn pot(k: &mut Bench, bone: Stuff) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let pot = k.part("pot", [0.0, -HIPS, 0.0], |k| {
        k.vessel([0.0, FOOT, 0.0], &[[0.70, 0.0], [0.84, 0.22], [0.96, 0.92], [1.00, 1.40], [1.05, 1.76]], 0.14, 16, S::SOOTED.rust(0.16, 12.0), S::FIREBRICK.soot(-0.2).lit(1.1));
        // (hoops, and ribs that go up under them, as if it had been a chest before)
        for (y, r) in [(-0.76f32, 0.89f32), (-0.05, 0.99), (0.52, 1.04)] { shell(k, [0.0, y, 0.0], &[[r - 0.05, 0.0], [r + 0.045, 0.02], [r + 0.045, 0.11], [r - 0.05, 0.13]], 16, S::BLACK_IRON); }
        k.ring([0.0, 0.0, 0.0], 12, 0.0, |k, i| { if i % 6 == 3 { return; } k.gut(&[(v(0.0, -0.98, -0.78), 0.030), (v(0.0, -0.55, -0.97), 0.046), (v(0.0, 0.10, -1.06), 0.042), (v(0.0, 0.62, -1.10), 0.026)], 5, bone); });
        // hips: knuckles that the wishbone has hold of
        k.both(|k| { k.lathe([0.92, 0.0, 0.0], [1.0, 0.0, 0.0], &[[0.30, 0.0], [0.26, 0.10], [0.15, 0.16], [0.14, 0.36], [0.21, 0.40], [0.22, 0.50], [0.12, 0.56]], 10, S::STEEL); });
        // the lip, and what has run over it: a beard
        k.hull([[-0.26, 0.42, -0.92], [0.26, 0.42, -0.92], [0.13, 0.62, -1.26], [-0.13, 0.62, -1.26], [-0.34, 0.74, -0.90], [0.34, 0.74, -0.90], [0.18, 0.74, -1.30], [-0.18, 0.74, -1.30]], S::SOOTED);
        k.sheet([-0.14, 0.752, -1.28], [0.28, 0.0, 0.0], [0.0, 0.0, 0.42], S::EMBER.lit(0.8));
        for i in 0..11 { let x = (i as f32 - 5.0) * 0.085; let l = [0.20, 0.46, 0.30, 0.74, 0.52, 0.94, 0.60, 0.36, 0.66, 0.28, 0.16][i]; let z = -1.24 + x.abs() * 0.75; k.gut(&[(v(x, 0.64, z), 0.050), (v(x * 1.02, 0.60 - l * 0.45, z + 0.05), 0.042), (v(x, 0.62 - l, z + 0.11), 0.010)], 5, if i % 4 == 3 { S::EMBER.lit(0.55) } else { S::BLACK_IRON }); }
        // how many: he writes it on it, and wipes it off again
        k.cube([0.50, 0.16, -0.86], [0.30, 0.24, 0.05], S::PLATE_DARK).draw(F::Front, |t, _| t.write(1, 1, "11", 1, [222, 214, 196, 255]));
        // a ring at its foot, for the tail chain
        k.gut(&[(v(-0.16, FOOT + 0.10, 0.62), 0.035), (v(-0.12, FOOT - 0.06, 0.80), 0.040), (v(0.12, FOOT - 0.06, 0.80), 0.040), (v(0.16, FOOT + 0.10, 0.62), 0.035)], 6, S::STEEL);
        k.lathe([0.0, FOOT + 0.02, 0.0], [0.0, -1.0, 0.0], &[[0.20, 0.0], [0.17, 0.06], [0.07, 0.10]], 9, S::FIREBRICK);
    });
    k.on(pot, |k| {
        // the lake in it, with a skin that cracks. (It lies on its back: its own up goes towards the lip, and its front is what one sees of it; so it can be drawn out as long as the pot is tipped.)
        let lake = k.part_r("lake", [0.0, LEVEL, 0.0], [-90.0, 0.0, 0.0], |k| {
            k.lid(&Bench::round(Vec3::ZERO, Vec3::Z, WIDE, 16), Vec3::Z, S::MOLTEN);
            k.lamp([0.0, 0.1, 0.22], [1.0, 0.47, 0.13], 11.0);
        });
        k.on(lake, |k| for i in 0..4 { let (x, y, r) = [(-0.34f32, 0.18f32, 0.34f32), (0.36, -0.22, 0.38), (0.10, 0.46, 0.24), (-0.25, -0.44, 0.26)][i]; k.part(&format!("crust{i}"), [x, y, 0.012], |k| { k.lathe([0.0, 0.0, -0.02], [0.0, 0.0, 1.0], &[[r * 0.85, 0.0], [r, 0.02], [r * 0.7, 0.045]], 7, S::BLACK_IRON.lit(0.9)); }); });
        // what stands on the lip while it runs
        k.part("brim", [0.0, 0.770, -1.08], |k| { k.hull([[-0.20, -0.02, 0.22], [0.20, -0.02, 0.22], [0.12, -0.03, -0.24], [-0.12, -0.03, -0.24], [-0.16, 0.03, 0.22], [0.16, 0.03, 0.22], [0.09, 0.02, -0.24], [-0.09, 0.02, -0.24]], S::MOLTEN); });
        // a stopper on a tongue of bone, that comes over the rim
        k.part("stopper", [0.0, 0.0, 0.0], |k| {
            k.gut(&[(v(0.98, 0.30, 0.52), 0.050), (v(1.02, 0.96, 0.54), 0.060), (v(0.66, 1.30, 0.34), 0.065), (v(0.16, 1.26, 0.08), 0.060), (v(0.0, 1.10, 0.0), 0.055)], 7, bone);
            k.tube([0.0, 1.14, 0.0], [0.0, FOOT + 0.18, 0.0], 0.055, 8, S::FIREBRICK);
        });
    });
}
/// All of it at once: no stream any more, but a rag of metal as wide as the lip, in lumps, with holes in it.
fn flood(k: &mut Bench, name: &str, from: P3, to: P3) {
    let top = k.bone(&format!("{name}.top"), from);
    let foot = k.on(crate::kit::BASE, |k| k.bone(&format!("{name}.foot"), to));
    let l = (k.rest_of(top).translation - k.rest_of(foot).translation).length() / FLOOD as f32;
    let links: Vec<Id> = (0..FLOOD).map(|i| {
        let q = k.free_bone(format!("{name}.{i}"));
        k.on(q, |k| {
            let ring = |y: f32, w: f32, d: f32, t: f32| -> Vec<Vec3> { (0..8).map(|j| { let a = j as f32 / 8.0 * TAU; let r = 1.0 + 0.28 * (a * 3.0 + t).sin(); Vec3::new(a.sin() * w * r, y, a.cos() * d * r) }).collect() };
            let t = i as f32 * 1.7;
            let w = 0.22 + 0.06 * (i % 3) as f32;
            k.skin(&[ring(-l * 0.80, w * 0.75, 0.10, t), ring(-l * 0.30, w * 1.15, 0.16, t + 0.8), ring(l * 0.25, w * 0.85, 0.12, t + 1.9), ring(l * 0.80, w * 1.05, 0.15, t + 2.6)], [true, true], S::MOLTEN);
            for (x, y, r) in [(w * 1.5, -l * 0.35, 0.050f32), (-w * 1.6, l * 0.15, 0.065), (w * 1.35, l * 0.55, 0.040)] { k.lathe([x, y + r, 0.02 * (i % 4) as f32], [0.0, -1.0, 0.0], &[[r * 0.2, 0.0], [r, r * 0.9], [r * 0.3, r * 2.6]], 5, S::MOLTEN); }
        });
        q
    }).collect();
    k.joins.push(Join::Cord(Cord { links, a: (top, Vec3::ZERO, Vec3::new(0.0, 0.05, -1.0)), b: (foot, Vec3::ZERO, Vec3::Y), long: 0.0, stiff: 2.2, hang: 0.0, chain: false, live: 0.03 }));
}

struct Parts {
    c: Crane, swivel: Id, slew: Id, pot: Id, lake: Id, brim: Id, crust: [Id; 4], stopper: Id, bell: Id, drip: Id, star: Id, cup: Id, cup_top: Id, cup_lake: Id, run: Stream, thread: Stream, flood: Stream,
    fire: usize, under: usize, cab: usize,
}
impl Parts {
    fn of(rig: &Rig) -> Parts {
        let b = |n: &str| rig.bone(n);
        Parts {
            c: Crane::of(rig), swivel: b("swivel"), slew: b("slew"), pot: b("pot"), lake: b("lake"), brim: b("brim"), crust: std::array::from_fn(|i| rig.bone(&format!("crust{i}"))), stopper: b("stopper"), bell: b("bell"), drip: b("drip"),
            star: b("star"), cup: b("cup"), cup_top: b("cup.top"), cup_lake: b("cup.lake"), run: Stream::of(rig, "run", RUN), thread: Stream::of(rig, "thread", THREAD), flood: Stream::of(rig, "flood", FLOOD), fire: lamp_on(rig, "lake"), under: lamp_on(rig, "glow.under"),
            cab: lamp_on(rig, "glow.cab"),
        }
    }
}

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let q = Parts::of(rig);
    let (s, c) = (n.seed as u64, n.clock);
    let own = 1.0 - n.t.map_or(0.0, |t| ease(t / 1.0));
    let near = since(n.clocks.near, 0.9, 3.0) * own;
    let full = n.state.clamp(0.0, 1.0);
    // ---- it hangs, and is never quite still; the wishbone knocks
    p.turn(q.c.swing, Vec3::Z, 0.35 * stir(c * 0.21, s) + 0.12 * (c * 0.93).sin());
    p.turn(q.c.swing, Vec3::X, 0.35 * stir(c * 0.19, s ^ 2) + 0.12 * (c * 0.93 + 1.0).cos());
    p.slide(q.c.crab, Vec3::X * 0.05 * stir(c * 0.06, s ^ 3));
    // ---- somebody stands under it, or near enough: it is drawn up out of their way, and turns its lip from them
    let e = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -4.0));
    let away = (e.x.atan2(e.z).to_degrees() - 180.0 * e.x.signum()).abs();
    let turn = 42.0 * near * if e.x > 0.0 { -1.0 } else { 1.0 } * (1.0 - ease((180.0 - away - 60.0) / 60.0)) + 3.0 * stir(c * 0.10, s ^ 12);
    for b in [q.swivel, q.slew] { p.turn(b, Vec3::Y, turn); }
    p.slide(q.c.hoist, Vec3::Y * 0.55 * near);
    p.turn(q.pot, Vec3::X, 5.5 * near + 0.5 * stir(c * 0.4, s ^ 4));
    // ---- the lake, as high as there is of it; its skin drifts, and cracks, and heals
    p.slide(q.lake, Vec3::Z * (-DEEP * (1.0 - full) + 0.006 * (c * 1.7).sin()));
    let narrow = 1.0 - 0.20 * (1.0 - full);
    p.grow[q.lake as usize] = Vec3::new(narrow, narrow, 1.0);
    p.turn(q.lake, Vec3::X, -5.5 * near);
    for (i, b) in q.crust.into_iter().enumerate() {
        let k = s ^ (10 + i as u64);
        p.slide(b, Vec3::new(0.10 * stir(c * 0.13, k), 0.10 * stir(c * 0.12, k ^ 5), 0.0));
        p.turn(b, Vec3::Z, 50.0 * stir(c * 0.05, k ^ 9));
        let crack = hump((c * 0.11 + i as f32 * 0.25).rem_euclid(1.0) * 9.0, 1.0, 1.0);
        p.grow[b as usize] *= Vec3::new(1.15 - 0.45 * crack, 1.15 - 0.40 * crack, 1.0);
        p.heat(b, 0.30 + 0.40 * crack);
    }
    // ---- light, that goes with it
    let hot = 0.16 + 0.84 * full;
    p.lamp[q.fire] = hot * (0.62 + 0.10 * stir(c * 5.0, s ^ 5) + 0.05 * stir(c * 11.0, s ^ 6));
    p.lamp[q.under] = hot * 0.30;
    p.lamp[q.cab] = 0.55 + 0.05 * stir(c * 1.0, s ^ 7) + 0.6 * near;
    // ---- a drop: it hangs, it falls, it lies there as a star and goes out
    let x = (c + s as f32 % 6.0).rem_euclid(7.0);
    let fall = (x - 4.4).max(0.0);
    let down = (4.905 * fall * fall).min(1.94);
    let drips = full > 0.02 && near < 0.05 && own > 0.95;
    p.grow[q.drip as usize] = Vec3::splat(if down < 1.93 && drips { (x / 4.2).clamp(0.05, 1.0) } else { GONE });
    p.slide(q.drip, Vec3::NEG_Y * down);
    let lies = ((x - 5.03).rem_euclid(7.0)) / 7.0;
    p.heat(q.star, if full > 0.02 { 0.9 * (1.0 - ease(lies * 1.3)) } else { 0.0 });
    p.grow[q.star as usize] = Vec3::splat(if full > 0.02 { ease(lies * 60.0).max(0.02) * (1.0 - 0.4 * ease(lies * 1.1)) } else { GONE });
    q.run.dry(p);
    q.thread.dry(p);
    q.flood.dry(p);
    for b in [q.brim, q.cup_lake] { p.grow[b as usize] = Vec3::splat(GONE); }
    p.turn(q.bell, Vec3::X, 2.0 * stir(c * 0.7, s ^ 8) + 16.0 * (c * 9.0).sin() * hump(n.clocks.near, 0.7, 0.7) * own);
    idle::acts(rig, sp, p, n, "ladle", 13.0, &|s, i| passes_time(s, &q, i));
}
/// Between two loads: somebody up there cannot leave it alone.
fn passes_time(s: &mut Score, q: &Parts, i: u64) {
    let t = s.dice.range(0.8, 4.0);
    let e = Ease::Soft;
    match (i + s.dice.below(2) as u64) % 5 {
        0 => {
            // the stopper: is it still loose?
            let mut t = t;
            for k in 0..s.dice.int(2, 3) {
                let up = s.dice.range(0.05, 0.12);
                s.go(q.stopper, Dof::Y, t, 0.5, up, Ease::Stalk);
                s.go(q.stopper, Dof::Y, t + 0.7, 0.14, 0.0, Ease::Hit);
                s.sound(t + 0.84, "arm.mill.peg", Spot::On(q.stopper, Vec3::Y), 0.4, 0.8 + 0.06 * k as f32);
                t += s.dice.range(1.0, 1.9);
            }
        }
        1 => {
            // the pot is rocked by its tail, as one rocks a cup to see what is in it
            let a = s.dice.range(2.5, 4.5);
            let mut t = t;
            for d in [-a, a * 0.7, -a * 0.4, 0.0] { s.go(q.lake, Dof::RX, t, 1.1, -d, e); t = s.go(q.pot, Dof::RX, t, 1.1, d, e); }
            s.sound(t - 3.3, "arm.mill.bail", Spot::On(q.pot, Vec3::ZERO), 0.35, 0.9);
            s.sound(t - 1.1, "arm.mill.bail", Spot::On(q.pot, Vec3::ZERO), 0.25, 1.05);
        }
        2 => {
            // the brake lets go of a hand's breadth of rope, and takes it back
            let y = -s.dice.range(0.06, 0.12);
            s.go(q.c.hoist, Dof::Y, t, 0.16, y, Ease::Hit);
            s.sound(t + 0.16, "arm.mill.strain", Spot::On(q.c.crab, Vec3::Y * DRUM), 0.4, 0.7);
            for k in 0..3 { let a = 0.5 / (k + 1) as f32; s.go(q.c.swing, Dof::RZ, t + 0.16 + 0.4 * k as f32, 0.4, if k % 2 == 0 { a } else { -a }, e); }
            s.go(q.c.swing, Dof::RZ, t + 1.4, 0.5, 0.0, e);
            let up = t + s.dice.range(1.6, 3.0);
            s.hum(up, 1.2, "arm.on.mill.hoistmotor", Spot::On(q.c.crab, Vec3::ZERO), 0.25, 0.9);
            s.go(q.c.hoist, Dof::Y, up, 1.2, 0.0, Ease::Notch(3));
        }
        3 => {
            // he looks out, and leans on the cord of the bell; nobody was meant
            s.lamp(q.cab, t, 0.5, 0.45);
            s.lamp(q.cab, t + 3.2, 0.7, 1.0);
            s.go(q.bell, Dof::RX, t + 0.9, 0.12, 14.0, Ease::Hit);
            for (k, d) in [-8.0f32, 5.0, -2.5, 0.0].into_iter().enumerate() { s.go(q.bell, Dof::RX, t + 1.05 + 0.4 * k as f32, 0.4, d, e); }
            s.sound(t + 1.0, "arm.mill.bell", Spot::On(q.bell, Vec3::ZERO), 0.18, 1.1);
        }
        _ => {
            // it is turned a little on its pin, one way and then the other: so that it does not grow fast
            let a = s.dice.sign() * s.dice.range(9.0, 16.0);
            for b in [q.swivel, q.slew] { s.go(b, Dof::RY, t, 2.2, a, Ease::Oil); s.go(b, Dof::RY, t + 3.0, 2.6, 0.0, Ease::Oil); }
            s.sound(t + 0.2, "arm.mill.lean", Spot::On(q.swivel, Vec3::ZERO), 0.4, 0.8);
        }
    }
}

// ------------------------------------------------------------------------------------------------ what it does

/// Where a place on the pot is, with its hips at nought, when it is tipped by so many degrees (lip down).
fn tipped(p: P3, deg: f32) -> Vec3 {
    Quat::from_rotation_x(-deg.to_radians()) * Vec3::from(p)
}
/// Where the lake lies when it stands at the lip of a pot that is tipped so far: how far towards the lip and how far up from where it rests, how long it is then and how wide, in shares of what it is when
/// the pot stands upright.
fn brims(deg: f32) -> [f32; 4] {
    let (s, c) = deg.clamp(1.0, 82.0).to_radians().sin_cos();
    // (from the lip level back to the wall behind, or down to its floor)
    let d = (1.78 / c).min(1.62 / s);
    let (y, z) = (0.70 - 0.5 * d * s, -0.90 + 0.5 * d * c);
    let r = 0.60 + 0.30 * (y + 0.92) / 1.62;
    [-z, y - LEVEL, d * 0.5 / WIDE, ((r * r - z * z).max(0.12).sqrt() + 0.05) / WIDE]
}
/// As far as it can go.
fn within(sp: &Spec, x: f32, z: f32) -> (f32, f32) {
    let (r, [a, b]) = (reach(sp), along(sp));
    (x.clamp(-r, r), z.clamp(a, b))
}
/// What it goes to, if whoever asks has said.
fn goal(j: &Job, else_: P3) -> Vec3 {
    if j.at.length() > 0.3 { j.at } else { else_.into() }
}
/// How high the hips have to hang so that nobody's hat is touched on the way; and how high they can be drawn at all.
fn lifts(sp: &Spec) -> [f32; 2] {
    let most = rails(sp) + DRUM - 0.9 - HIPS;
    [most.min(5.2), most]
}
/// A way as it is for a pot that has been turned on its pin by so much.
fn way(yaw: f32, v: P3) -> P3 {
    (Quat::from_rotation_y(yaw) * Vec3::from(v)).into()
}
impl Parts {
    /// What is in it when it sets out, and what it may move from here on.
    fn begins(&self, s: &mut Score, full: f32) {
        // (it is filled up to where it has to be, however much there was in it)
        s.over_from(self.lake, 0.0, 2.4);
        for b in [self.pot, self.drip, self.star, self.stopper, self.bell, self.swivel, self.slew, self.brim, self.cup_lake, self.c.swing, self.c.crab, self.c.hoist].into_iter().chain(self.crust) { s.mine(b); }
        s.lamp_from(self.fire, 0.0, 2.4);
        for l in [self.under, self.cab] { s.mine_lamp(l); }
        s.set(self.lake, Dof::Z, -DEEP * (1.0 - full));
        for b in [self.drip, self.star, self.brim, self.cup_lake] { s.set(b, Dof::Size, -1.0); }
        s.lamp(self.fire, 0.0, 0.001, 0.75);
        s.lamp(self.under, 0.0, 0.001, 0.30);
        s.lamp(self.cab, 0.0, 0.001, 0.75);
        for b in self.crust { s.go(b, Dof::Heat, 0.0, 0.01, 0.4, Ease::Line); }
    }
    /// The pot is tipped by so many degrees; the lake stays level.
    fn tips(&self, s: &mut Score, t: f32, secs: f32, deg: f32, e: Ease) -> f32 {
        s.go(self.lake, Dof::RX, t, secs, deg, e);
        s.go(self.pot, Dof::RX, t, secs, -deg, e)
    }
    /// And comes to the lip: it is as long as the pot is deep, and the less there is left the nearer it lies to the lip.
    fn comes_to_the_lip(&self, s: &mut Score, t: f32, secs: f32, deg: f32, e: Ease) {
        let [y, z, long, wide] = brims(deg);
        for (d, v) in [(Dof::Y, y), (Dof::Z, z), (Dof::Long, long - 1.0), (Dof::Wide, wide - 1.0)] { s.go(self.lake, d, t, secs, v, e); }
        // (its skin is pushed together, and goes up at the edges)
        for (i, b) in self.crust.into_iter().enumerate() { s.go(b, Dof::Wide, t, secs, -0.35 - 0.10 * (i % 3) as f32, e); s.go(b, Dof::Y, t, secs, -0.18, e); }
    }
    /// The last of it has run out; and it is upright again, with a red skin on its floor.
    fn is_empty(&self, s: &mut Score, t: f32) {
        s.go(self.lake, Dof::Size, t, 0.7, -1.0, Ease::In);
        for (d, v) in [(Dof::Y, 0.0), (Dof::Z, -DEEP), (Dof::Long, 0.0), (Dof::Wide, 0.0)] { s.go(self.lake, d, t + 0.75, 0.05, v, Ease::Line); }
        s.go(self.lake, Dof::Size, t + 2.4, 0.4, -0.22, Ease::Soft);
        for b in self.crust { s.go(b, Dof::Y, t + 0.75, 0.05, 0.0, Ease::Line); s.go(b, Dof::Wide, t + 0.75, 0.05, 0.1, Ease::Line); }
        s.lamp(self.fire, t - 1.0, 2.0, 0.22);
    }
    /// It is turned on its pin until its lip looks that way.
    fn turns(&self, s: &mut Score, t: f32, secs: f32, yaw: f32) {
        for b in [self.swivel, self.slew] { s.go(b, Dof::RY, t, secs, yaw.to_degrees(), Ease::Oil); }
    }
    /// Three strokes of the bell, and everybody turns their back.
    fn tolls(&self, s: &mut Score, t: f32) -> f32 {
        for i in 0..3 { let a = t + i as f32 * BEAT * 0.5; s.go(self.bell, Dof::RX, a, 0.14, 24.0, Ease::Hit); s.go(self.bell, Dof::RX, a + 0.14, 0.30, -8.0, Ease::Soft); }
        s.sound(t + 0.12, "arm.mill.threebells", Spot::On(self.bell, Vec3::ZERO), 0.9, 1.0);
        s.go(self.bell, Dof::RX, t + 2.0, 0.8, 0.0, Ease::Soft);
        t + BEAT * 1.5
    }
    /// Fire stands at the lip and drops fall, all the time that it is full and under way.
    fn spits(&self, s: &mut Score, t: f32, end: f32, much: f32) {
        let lip = Spot::On(self.pot, Vec3::new(0.0, LIP[1] + 0.05, -0.9));
        s.fx(t, end - t, Fx::Embers, Spot::On(self.pot, Vec3::new(0.0, 0.9, 0.0)), [0.0, 1.0, 0.0], 2.2 * much);
        s.fx(t, end - t, Fx::Fire, Spot::On(self.pot, Vec3::new(0.0, 0.70, -0.25)), [0.0, 1.0, 0.0], 0.9 * much);
        s.hum(t, end - t, "arm.on.mill.bath", lip, 0.6 * much, 1.0);
        let mut q = t + s.dice.range(0.4, 1.5);
        while q < end {
            let x = s.dice.sign();
            s.fx(q, 0.35, Fx::Slag, lip.off([0.4 * x, 0.0, 0.2]), [x, 0.8, -0.7], 2.4 * much);
            s.fx(q, 0.6, Fx::Fire, lip, [0.2 * x, 1.0, -0.4], 1.5 * much);
            s.sound(q, "arm.mill.spit", lip, 0.6, s.dice.clone().range(0.8, 1.2));
            q += s.dice.range(1.3, 4.2);
        }
    }
    /// Metal runs over the lip, from `t` to `end`, so thick, down to a place that is `high` below the lip.
    #[allow(clippy::too_many_arguments)]
    fn runs(&self, s: &mut Score, t: f32, end: f32, high: f32, thick: f32, yaw: f32) -> f32 {
        let d = self.run.runs(s, t, end, high, thick);
        let foot = Spot::On(self.run.foot, Vec3::ZERO);
        s.go(self.brim, Dof::Size, t - 0.12, 0.14, 0.0, Ease::Out);
        s.go(self.brim, Dof::Wide, t - 0.12, 0.14, (thick - 1.0).max(-0.6), Ease::Out);
        s.go(self.brim, Dof::Size, end, 0.25, -1.0, Ease::In);
        s.fx(t, end - t, Fx::Pour, Spot::On(self.run.top, Vec3::ZERO), way(yaw, [0.0, -0.4, -1.0]), 0.7 * thick);
        s.fx(d, end - t, Fx::Slag, foot, [0.0, 1.0, 0.0], 1.4 * thick);
        s.fx(d, end - t, Fx::Embers, foot, [0.0, 1.0, 0.0], 2.4 * thick);
        s.lamp(self.under, t, 0.12, 1.0);
        s.lamp(self.under, end, 0.5, 0.35);
        d
    }
}
<<<<<<< TREE
/// What it goes to, if whoever asks has said; and never nearer than it can swing.
fn goal(j: &Job, sp: &Spec, else_: P3) -> Vec3 {
    let v = if j.at.length() > 0.3 { j.at } else { else_.into() };
    Vec3::new(v.x.clamp(RAIL + 1.0, RAIL + sp.long.max(9.0) - 1.0), v.y, v.z)
}
=======
>>>>>>> DRAFT

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Parts::of(rig);
    q.begins(&mut s, 1.0);
    match j.option {
        0 => pour(&mut s, sp, &q, j),
        1 => likeness(&mut s, sp, &q, j),
        2 => dump(&mut s, sp, &q, j),
        _ => over(&mut s, sp, &q, j),
    }
    s.done()
}

/// Off with it: the bell, up out of the ring, a look, and across, turning its lip as it comes. Says when it hangs still over there.
#[allow(clippy::too_many_arguments)]
fn sets_out(s: &mut Score, sp: &Spec, q: &Parts, j: &Job, x: f32, z: f32, hips: f32, yaw: f32) -> f32 {
    let rest = REST - HIPS;
    let hurry = 1.0 - 0.25 * j.cruel;
    let t = q.tolls(s, 0.3);
    s.say(0.8, Voice::Staff, "bells");
    let long = lifts(sp)[0].max(hips) - rest;
    let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Notch(2)]);
    let t = q.c.hoists(s, t + 0.2, (long / 1.1).max(1.2), long, e);
    // (he waits until it hangs still; he always waits)
    let t = t + 0.5 + s.dice.range(0.0, 1.2);
    let speed = 1.35 * hurry * s.dice.range(0.85, 1.15);
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft]);
    s.say(t + 0.6, Voice::Watcher, "past");
    let from = t;
    let t = match s.dice.below(4) {
        // straight; along first and then across; or round by the side where nobody stands
        0 => q.c.goes(s, t, x, z, speed, e),
        1 => { let a = q.c.goes(s, t, x, 0.0, speed, e); q.c.goes(s, a + 0.4, x, z, speed, e) }
        2 => { let a = q.c.goes(s, t, 0.0, z, speed, e); q.c.goes(s, a + 0.4, x, z, speed, e) }
        // it stops in the middle of the hall: there is somebody under it. It hangs there until there is not
        _ => {
            let a = q.c.goes(s, t, x * 0.45, z * 0.45, speed, Ease::Oil);
            s.say(a + 0.3, Voice::Staff, "under");
            s.go(q.bell, Dof::RX, a + 0.4, 0.12, 24.0, Ease::Hit);
            s.go(q.bell, Dof::RX, a + 0.55, 0.5, 0.0, Ease::Soft);
            s.sound(a + 0.5, "arm.mill.bell", Spot::On(q.bell, Vec3::ZERO), 0.8, 1.05);
            let a = a + 2.2 + s.dice.range(0.0, 1.4);
            q.c.goes(s, a, x, z, speed, Ease::Oil)
        }
    };
    if yaw.abs() > 0.02 { q.turns(s, from + 0.8, (t - from - 0.6).max(1.6 + yaw.abs()), yaw); }
    t.max(from + 2.4 + yaw.abs()) + 1.0 + s.dice.range(0.4, 1.6)
}
/// Home again, empty: more slowly than it went. Says when it hangs in its ring.
fn comes_home(s: &mut Score, sp: &Spec, q: &Parts, t: f32) -> f32 {
    let up = lifts(sp)[0] - (REST - HIPS);
    let t = q.c.hoists(s, t, 1.6, up, Ease::Oil);
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft]);
    let from = t + 0.3;
    let t = q.c.goes(s, from, 0.0, 0.0, 1.0, e);
    let turned = s.now(q.swivel, Dof::RY, from).abs() > 1.0;
    if turned { q.turns(s, from + 0.4, (t - from).max(2.6), 0.0); }
    let t = if turned { t.max(from + 3.0) } else { t };
    s.say(t - 1.0, Voice::Staff, "back");
    let t = q.c.hoists(s, t + 1.0, (up / 0.9).max(1.0), 0.0, Ease::Oil);
    s.sound(t, "arm.mill.bail", Spot::On(q.pot, Vec3::ZERO), 0.7, 1.0);
    t
}

/// Up, across, and twelve times over the wheel, on the beat.
fn pour(s: &mut Score, sp: &Spec, q: &Parts, j: &Job) {
<<<<<<< TREE
    let to = goal(j, sp, [3.0, 0.9, -2.2]);
=======
    let to = goal(j, [2.5, 1.2, -2.7]);
>>>>>>> DRAFT
    let mut kicks = vec![];
    // how high it is poured from: near and careful, or from as high as a man, so that it can be seen
    let high = s.dice.range(0.45, 0.80) + 0.8 * j.cruel;
    let (from, last) = (18.0f32, 76.0f32);
    // (the lip looks away from where it has come from; and it stays over the cup however far the pot is tipped, for the pot goes up as the lip goes down)
    let yaw = (-to.x).atan2(-to.z);
    let ahead = |deg: f32| Quat::from_rotation_y(yaw) * (tipped(LIP, deg) + Vec3::NEG_Z * 0.20);
    let at = |deg: f32| { let o = ahead(deg); let (x, z) = within(sp, to.x - o.x, to.z - o.z); [x, z, (to.y + high - o.y).min(lifts(sp)[1])] };
    let [x, z, hips] = at(from);
    // (who cannot get that far pours as near to it as it can; and what is there then is the floor)
    let short = (Vec3::new(x, 0.0, z) + ahead(from).with_y(0.0)).distance(to.with_y(0.0));
    let falls = if short > 0.5 { 0.15 } else { to.y };
    let t = sets_out(s, sp, q, j, x, z, hips, yaw);
    let t = q.c.hoists(s, t, 1.8, hips - (REST - HIPS), Ease::Oil);
    q.spits(s, 0.5, t, 1.0);
    let foot = Vec3::new(x, 0.0, z) + ahead(from);
    for (d, v) in [(Dof::X, foot.x), (Dof::Y, falls - 0.45), (Dof::Z, foot.z + 2.2)] { s.set(q.run.foot, d, v); }
    s.say(t + 0.2, Voice::Staff, "pour");
    let mut t = ((t + 0.8) / BEAT).ceil() * BEAT;
    let missed = if s.dice.chance(0.35) { s.dice.int(3, 9) } else { 99 };
    // the skin has to be broken before it runs: with a knock at the lip, or it is only waited for
    if s.dice.chance(0.4) { let a = q.tips(s, t, BEAT, from - 6.0, Ease::Oil); s.sound(a, "arm.mill.set", Spot::On(q.pot, Vec3::from(LIP)), 0.6, 1.0); s.fx(a, 0.5, Fx::Slag, Spot::On(q.run.top, Vec3::ZERO), way(yaw, [0.0, 0.3, -1.0]), 4.0); kicks.push((a, [0.0, 0.20])); t = a + BEAT; }
    s.sound(t, "arm.mill.ladle_tip", Spot::On(q.pot, Vec3::ZERO), 0.8, 1.0);
    for i in 0..12 {
        let k = i as f32 / 11.0;
        let deg = from + (last - from) * k;
        let [x, z, hips] = at(deg);
        let secs = BEAT * 0.55;
        s.go(q.c.crab, Dof::X, t, secs, x, Ease::Oil);
        s.go(q.c.bridge, Dof::Z, t, secs, z, Ease::Oil);
        s.go(q.c.hoist, Dof::Y, t, secs, hips - (REST - HIPS), Ease::Oil);
        q.comes_to_the_lip(s, t, secs, deg, Ease::Oil);
        let a = q.tips(s, t, secs, deg, Ease::Oil);
        let long = BEAT * 2.0 * s.dice.range(0.92, 1.0);
        q.runs(s, a - 0.10, a + long, high + to.y - falls, 1.10 - 0.30 * k, yaw);
        s.sound(a - 0.05, "arm.mill.lip", Spot::On(q.run.top, Vec3::ZERO), 0.45, s.dice.clone().range(0.9, 1.1));
        if i as i32 == missed {
            // (one has gone beside it: it runs on over the floor)
            let at = Spot::At(Vec3::new(foot.x + 0.3, falls + 0.05, foot.z - 0.25));
            s.fx(a + 0.5, 1.8, Fx::Slag, at, [0.7, 0.4, -1.0], 5.0);
            s.fx(a + 0.6, 2.0, Fx::Fire, at, [0.0, 1.0, 0.0], 1.2);
            s.sound(a + 0.6, "arm.mill.slag", at, 0.9, 1.0);
            s.say(a + 1.0, Voice::Staff, "spilt");
        }
        // back by so much that it does not run, and wait for the next
        t = q.tips(s, a + long, BEAT * 0.35, deg - 11.0, Ease::Out) + BEAT * 0.10;
        if i == 5 { s.deed(a + long, Deed::Serve(0)); }
        if i == 11 { q.is_empty(s, a + long - 0.7); }
    }
    s.say(t, Voice::Staff, "empty");
    let t = q.tips(s, t + 0.3, 2.0, 0.0, Ease::Oil);
    kicks.push((t - 1.0, [0.0, -0.25]));
    let home = comes_home(s, sp, q, t + 0.3);
    s.sound(home - 0.4, "arm.mill.clip", Spot::On(q.pot, Vec3::ZERO), 0.7, 1.0);
    q.c.swings(s, &kicks, home, 0.62);
    s.end(home + 0.6);
}

/// A cup no wider than two hands is let down on a chain; and a thread as thick as a finger, out of the hole in the pot's foot, runs into it. It hangs over it like somebody threading a needle.
fn likeness(s: &mut Score, sp: &Spec, q: &Parts, j: &Job) {
<<<<<<< TREE
    let to = goal(j, sp, [2.6, 1.6, -1.8]);
=======
    let to = goal(j, [2.4, 0.0, -2.4]);
    let (x, z) = within(sp, to.x, to.z);
>>>>>>> DRAFT
    let mut kicks = vec![];
    let high = s.dice.range(0.35, 0.7) + 0.5 * j.cruel;
    let hips = (CUP + high - FOOT + 0.08).min(lifts(sp)[1]);
    // ---- the cup: out of the dark, link by link, long before anybody has come to fill it
    for (d, v) in [(Dof::X, x), (Dof::Z, z)] { for b in [q.cup, q.cup_top] { s.set(b, d, v); } }
    let e = *s.dice.pick(&[Ease::Oil, Ease::Notch(6), Ease::Notch(3)]);
    s.go(q.cup, Dof::Y, 0.6, 6.5, CUP - AWAY, e);
    s.hum(0.6, 6.5, "arm.on.mill.chainrun", Spot::On(q.cup, Vec3::new(0.0, 1.6, -1.8)), 0.35, 1.5);
    for (i, d) in [3.0f32, -2.2, 1.4, -0.8, 0.0].into_iter().enumerate() { s.go(q.cup, Dof::RX, 7.1 + 0.8 * i as f32, 0.8, d, Ease::Soft); }
    let (hx, hz) = (x, z);
    let t = sets_out(s, sp, q, j, hx, hz, hips.max(lifts(sp)[0]), 0.0);
    q.spits(s, 0.5, t, 0.8);
    // ---- down, a hand's breadth beside it; a look; over it
    let (ox, oz) = (s.dice.range(-0.22, 0.22), s.dice.range(-0.22, 0.22));
    let a = q.c.goes(s, t, hx + ox, hz + oz, 0.4, Ease::Soft);
    let a = q.c.hoists(s, a, 2.0, hips - (REST - HIPS), Ease::Oil);
    s.say(a, Voice::Staff, "thread");
    let a = q.c.goes(s, a + 0.8, hx - ox * 0.3, hz - oz * 0.3, 0.25, Ease::Stalk);
    let a = q.c.goes(s, a + 0.5, hx, hz, 0.2, Ease::Soft);
    for (d, v) in [(Dof::X, x), (Dof::Y, CUP - 0.18 - 0.1), (Dof::Z, z)] { s.set(q.thread.foot, d, v); }
    // ---- the stopper is lifted, no more than it has to be
    let mut t = a + 1.4;
    let start = t;
    let mut left = 19.0 + 4.0 * s.dice.f();
    let mut full = 1.0f32;
    let freezes = s.dice.chance(0.45);
    let mut first = true;
    s.go(q.cup_lake, Dof::Size, t + 0.8, 1.5, 0.0, Ease::Out);
    while left > 0.5 {
        let long = if freezes && first { left * s.dice.range(0.35, 0.6) } else { left };
        first = false;
        s.go(q.stopper, Dof::Y, t, 0.35, 0.16, Ease::Snap);
        s.sound(t, "arm.mill.unplug", Spot::On(q.stopper, Vec3::Y), 0.5, 0.8);
        let d = q.thread.runs(s, t + 0.2, t + long, high, 1.0);
        s.fx(d, long - 0.2, Fx::Slag, Spot::On(q.thread.foot, Vec3::ZERO), [0.0, 1.0, 0.0], 0.45);
        s.fx(d, long, Fx::Embers, Spot::On(q.thread.foot, Vec3::ZERO), [0.0, 1.0, 0.0], 1.0);
        s.hum(t + 0.2, long, "arm.on.mill.pour", Spot::On(q.thread.foot, Vec3::ZERO), 0.35, 1.6);
        s.lamp(q.under, t + 0.2, 0.2, 0.7);
        full -= 0.35 * long / 21.0;
        s.go(q.lake, Dof::Z, t, long, -DEEP * (1.0 - full), Ease::Line);
        t += long;
        s.lamp(q.under, t, 0.4, 0.3);
        left -= long;
        s.go(q.stopper, Dof::Y, t, 0.20, 0.0, Ease::Hit);
        s.sound(t + 0.2, "arm.mill.peg", Spot::On(q.stopper, Vec3::Y), 0.6, 0.8);
        if left > 0.5 {
            // (it has frozen in its throat: the tongue knocks, and knocks, and he looks at it)
            s.say(t + 0.3, Voice::Staff, "frozen");
            t += 0.7;
            for _ in 0..s.dice.int(3, 5) { s.go(q.stopper, Dof::Y, t, 0.16, 0.22, Ease::Out); s.go(q.stopper, Dof::Y, t + 0.18, 0.12, 0.0, Ease::Hit); s.sound(t + 0.30, "arm.mill.peg", Spot::On(q.stopper, Vec3::Y), 0.8, 0.9); kicks.push((t + 0.3, [0.03, 0.03])); t += s.dice.range(0.40, 0.75); }
        }
    }
    // (the cup grows heavy: it sinks by a finger, and is brought back)
    s.go(q.cup, Dof::Y, start + 1.0, 14.0, CUP - AWAY - 0.05, Ease::Notch(3));
    s.deed(t, Deed::Serve(1));
    s.say(t + 0.5, Voice::Watcher, "likeness");
    // ---- up with the pot; and up with the cup, into the dark, a small red eye that gets smaller
    let home = comes_home(s, sp, q, t + 1.6);
    s.go(q.cup, Dof::Y, t + 2.6, 7.5, 0.0, Ease::Oil);
    s.hum(t + 2.6, 7.5, "arm.on.mill.chainrun", Spot::On(q.cup, Vec3::new(0.0, 1.6, -1.8)), 0.4, 1.3);
    s.fx(t + 2.0, 8.0, Fx::Embers, Spot::On(q.cup_lake, Vec3::Y * 0.1), [0.0, 1.0, 0.0], 0.8);
    s.go(q.cup_lake, Dof::Size, t + 10.0, 0.05, -1.0, Ease::Line);
    s.lamp(q.fire, home - 4.0, 4.0, 0.55);
    s.sound(home - 0.4, "arm.mill.clip", Spot::On(q.pot, Vec3::ZERO), 0.7, 1.0);
    q.c.swings(s, &kicks, home, 0.80);
    s.end(home.max(t + 10.2) + 0.6);
}

/// What is left, all at once, down into the pit under the netting; and the roof can be seen, and who hangs under it.
fn dump(s: &mut Score, sp: &Spec, q: &Parts, j: &Job) {
<<<<<<< TREE
    let to = goal(j, sp, [2.4, 0.4, -2.6]);
=======
    let to = goal(j, [0.4, 0.0, -4.2]);
>>>>>>> DRAFT
    let mut kicks = vec![];
    let most = lifts(sp)[1];
    let yaw = (-to.x).atan2(-to.z);
    // (so high that its foot goes over the netting)
    let hips = (to.y + 5.2).clamp(3.0, most);
    let lip = Quat::from_rotation_y(yaw) * tipped(LIP, 96.0);
    let (x, z) = within(sp, to.x - lip.x * 1.6, to.z - lip.z * 1.6);
    let t = sets_out(s, sp, q, j, x, z, hips, yaw);
    let t = q.c.hoists(s, t, 1.4, hips - (REST - HIPS), Ease::Oil);
    s.set(q.lake, Dof::Z, -DEEP * 0.22);
    q.spits(s, 0.5, t, 0.8);
    s.say(t, Voice::Staff, "dump");
    let fall = hips - to.y + 0.6;
    for (d, v) in [(Dof::X, x + lip.x), (Dof::Y, to.y - 1.6 + 1.4), (Dof::Z, z + lip.z - 0.25 + 2.2)] { s.set(q.flood.foot, d, v); }
    // ---- a little first, so that it knows the way; or all of it, at once
    let mut t = t + 0.9;
    if s.dice.chance(0.5) { q.comes_to_the_lip(s, t, 1.3, 34.0, Ease::Oil); let a = q.tips(s, t, 1.3, 34.0, Ease::Oil); s.sound(t, "arm.mill.ladle_tip", Spot::On(q.pot, Vec3::ZERO), 0.8, 1.0); q.flood.runs(s, a - 0.2, a + 0.9, fall, 0.35); q.tips(s, a + 0.8, 0.5, 24.0, Ease::Out); t = a + 1.9; }
    let e = *s.dice.pick(&[Ease::Oil, Ease::In, Ease::Notch(2)]);
    q.comes_to_the_lip(s, t, 1.5, 74.0, e);
    let a = q.tips(s, t, 1.7, 112.0, e);
    let start = t + 0.55;
    // (this is no stream any more: a flood, as wide as the lip, with ragged ends)
    q.flood.runs(s, start, a + 2.4, fall, 1.0);
    q.is_empty(s, a + 1.6);
    s.sound(start, "arm.mill.pour_start", Spot::On(q.flood.top, Vec3::ZERO), 1.0, 0.8);
    s.go(q.brim, Dof::Size, start - 0.1, 0.2, 0.5, Ease::Out);
    s.go(q.brim, Dof::Size, a + 2.4, 0.4, -1.0, Ease::In);
    let foot = Spot::On(q.flood.foot, Vec3::ZERO);
    s.fx(start, a + 2.6 - start, Fx::Pour, Spot::On(q.flood.top, Vec3::ZERO), way(yaw, [0.0, -0.5, -1.0]), 2.0);
    s.fx(start + 0.8, a + 3.0 - start, Fx::Slag, foot, [0.0, 1.0, 0.0], 4.0);
    let down = start + (2.0 * fall / 9.81).sqrt();
    s.sound(down, "arm.mill.dropload", Spot::At(to), 1.0, 0.8);
    s.cue(down, What::Jolt(0.35));
    let pit = Spot::At(Vec3::new(x + lip.x, to.y - 0.6, z + lip.z - 0.2));
    for i in 0..6 { let g = i as f32 * 1.1; s.fx(down + 0.08 * i as f32, 3.4 - 0.2 * i as f32, Fx::Fire, pit.off([g.cos() * 1.1, 0.4 * i as f32, g.sin() * 1.1]), [0.0, 1.0, 0.0], 3.0); }
    s.fx(down, 4.0, Fx::Embers, pit.off([0.0, 1.0, 0.0]), [0.0, 1.0, 0.0], 5.0);
    s.fx(down, 1.6, Fx::Slag, pit.off([0.0, 1.2, 0.0]), [0.0, 1.0, 0.0], 5.0);
    s.fx(down + 1.0, 4.0, Fx::Smoke, pit.off([0.0, 2.0, 0.0]), [0.0, 1.0, 0.0], 2.4);
    s.lamp(q.under, down, 0.15, 2.0);
    s.lamp(q.under, down + 2.4, 2.4, 0.25);
    s.lamp(q.fire, start, 0.3, 1.4);
    // ---- the skin comes last, in pieces, black above and red below
    for (i, b) in q.crust.into_iter().enumerate() {
        let t0 = start + 0.5 + 0.22 * i as f32;
        // (it slides out over the lip, and drops: in the lake's own directions, of which one goes to the lip and one goes up)
        s.go(b, Dof::Y, t0, 0.35, 0.9, Ease::In);
        s.go(b, Dof::Z, t0 + 0.25, 0.7, -(fall + 0.4), Ease::Drop);
        s.go(b, Dof::RX, t0 + 0.15, 0.8, 220.0, Ease::In);
        s.go(b, Dof::Size, t0 + 0.95, 0.03, -1.0, Ease::Line);
        s.sound(t0 + 0.95, "arm.mill.slag", pit, 0.6, 0.8 + 0.1 * i as f32);
    }
    s.deed(a + 1.0, Deed::Serve(2));
    s.say(down + 1.2, Voice::Watcher, "roof");
    // ---- it is shaken out: what sticks to the brick has to let go as well
    let mut t = a + 3.4;
    for i in 0..s.dice.int(2, 4) { s.go(q.pot, Dof::RX, t, 0.16, -124.0, Ease::Hit); s.go(q.pot, Dof::RX, t + 0.20, 0.30, -110.0, Ease::Soft); s.sound(t + 0.15, "arm.mill.bail", Spot::On(q.pot, Vec3::ZERO), 0.9, 0.9 + 0.06 * i as f32); s.fx(t + 0.15, 0.5, Fx::Slag, Spot::On(q.pot, Vec3::new(0.0, 0.7, -0.6)), [0.0, -1.0, -0.2], 2.4); kicks.push((t + 0.15, [0.0, 0.22])); t += s.dice.range(0.55, 0.9); }
    let t = q.tips(s, t + 0.4, 2.2, 0.0, Ease::Oil);
    let home = comes_home(s, sp, q, t + 0.3);
    s.sound(home - 0.4, "arm.mill.clip", Spot::On(q.pot, Vec3::ZERO), 0.7, 1.0);
    q.c.swings(s, &kicks, home, 0.62);
    s.end(home + 0.6);
}

/// Past the end of the Line, where they hang: slowly, tipped by two degrees, so near that it is warm on one side of the face, and then on the other. Nothing happens. It goes by.
fn over(s: &mut Score, sp: &Spec, q: &Parts, j: &Job) {
<<<<<<< TREE
    let to = goal(j, sp, [2.2, 2.4, -2.4]);
=======
    let to = goal(j, [0.6, 2.4, -2.4]);
>>>>>>> DRAFT
    let mut kicks = vec![];
    // (their faces, and the rim of the pot not quite so high)
    let hips = (to.y - 0.85).clamp(REST - HIPS + 0.3, lifts(sp)[1]);
    let near = 1.75 - 0.25 * j.cruel;
    let side = s.dice.sign();
    let r = reach(sp).min(2.6);
    let mid = to.x.clamp(-reach(sp) + r, reach(sp) - r);
    let (a, z) = within(sp, mid - r * side, to.z + near);
    let (b, _) = within(sp, mid + r * side, to.z + near);
    let t = sets_out(s, sp, q, j, a, z, hips, 0.0);
    let t = q.c.hoists(s, t, 1.6, hips - (REST - HIPS), Ease::Oil);
    s.say(t, Voice::Staff, "over");
    let t = q.tips(s, t + 0.2, 1.2, 2.0, Ease::Soft);
    // ---- along them, and a stop before one of them, that he has chosen, or that has said something
    let stop = mid + s.dice.range(-0.7, 0.7);
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft]);
    let t = q.c.goes(s, t + 0.2, stop, z, 0.42 - 0.12 * j.cruel, e);
    let hang = 1.4 + 3.2 * j.cruel * s.dice.range(0.7, 1.2);
    s.say(t + 0.4, Voice::Staff, "stops");
    // (it is turned a little on its pin: to whoever it is)
    let look = s.dice.sign() * s.dice.range(0.15, 0.35);
    q.turns(s, t + 0.3, 1.0, look);
    if j.cruel > 0.35 {
        // tipped a little more, as one shows somebody the soup; it comes over the lip, a cupful
        let deg = 16.0 + 4.0 * j.cruel;
        q.comes_to_the_lip(s, t + 0.8, 1.0, deg, Ease::Oil);
        let a = q.tips(s, t + 0.8, 1.0, deg, Ease::Oil);
        let o = Quat::from_rotation_y(look) * (tipped(LIP, deg) + Vec3::NEG_Z * 0.25);
        for (d, v) in [(Dof::X, stop + o.x), (Dof::Y, -0.3), (Dof::Z, z + o.z + 2.2)] { s.set(q.run.foot, d, v); }
        q.runs(s, a - 0.1, a + 0.55, hips + 0.6, 0.55, look);
        s.sound(a - 0.05, "arm.mill.lip", Spot::On(q.run.top, Vec3::ZERO), 0.5, 1.1);
        let floor = Spot::at([stop + o.x, 0.1, z + o.z]);
        s.sound(a + 0.8, "arm.mill.slag", floor, 0.7, 1.2);
        s.fx(a + 0.7, 1.2, Fx::Slag, floor, [0.0, 1.0, 0.0], 3.0);
        let back = a + 0.6 + hang * 0.4;
        q.tips(s, back, 1.2, 2.0, Ease::Soft);
        for d in [Dof::Y, Dof::Z, Dof::Long, Dof::Wide] { s.go(q.lake, d, back, 1.2, 0.0, Ease::Soft); }
    }
    s.deed(t + hang * 0.6, Deed::Serve(3));
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft]);
    let t = t + 1.2 + hang;
    q.turns(s, t, 1.4, 0.0);
    let t = q.c.goes(s, t, b, z, 0.45 - 0.12 * j.cruel, e);
    let t = q.tips(s, t + 0.2, 0.9, 0.0, Ease::Soft);
    q.spits(s, 0.5, t, 0.9);
    s.say(t, Voice::Watcher, "gone by");
    // ---- and back the long way
    let up = lifts(sp)[0] - (REST - HIPS);
    let t = q.c.hoists(s, t, 1.6, up.max(hips - (REST - HIPS)), Ease::Oil);
    let t = q.c.goes(s, t + 0.2, 0.0, 0.0, 1.2, Ease::Oil);
    let home = q.c.hoists(s, t + 1.0, (up / 1.0).max(1.0), 0.0, Ease::Oil);
    s.sound(home, "arm.mill.bail", Spot::On(q.pot, Vec3::ZERO), 0.7, 1.0);
    s.sound(home - 0.4, "arm.mill.clip", Spot::On(q.pot, Vec3::ZERO), 0.7, 1.0);
    kicks.push((t, [0.02, 0.02]));
    q.c.swings(s, &kicks, home, 0.62);
    s.end(home + 0.6);
}
