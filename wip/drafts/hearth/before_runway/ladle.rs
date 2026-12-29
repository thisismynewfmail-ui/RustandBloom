//! The bearer. A pot as big as a room on two ropes, held at the hips by a wishbone, with fire standing on it and a beard of slag; over it a bridge, a crab with a hump, and a cab with one window
//! from which somebody looks down who knows how many are in every pot, and says so to nobody. (-47, on a bridge of its own under the roof; runs it: staff, the Kettleman, in the cab: careful
//! to the point of fear.)
//!
//! Its origin is on the floor where it is filled: under the end of the furnace's runner (`out.0` there). That is where it hangs when it has nothing to do, its rim at 2.05. The house lays two
//! rails along z at a height of [`rails`]: one at x = [`RAIL`], to its right, the other `Spec::long` to the left of that (sockets `rail.l`, `rail.r`). `Job::at`: what it goes to: the rim of a mould, the cup of the book, the edge
//! of the pit, the end of the Line. `Now::state`: how full it is.
//!
//! `in`: where it is filled; `out.0`: `cast`; `out.1`: `book`; `out.2`: the pit.
//! What it does (`Deed`): `pour`: `Serve(0)`; `likeness`: `Serve(1)`; `dump`: `Serve(2)`; `over`: `Serve(3)`.

use super::foundry::*;
use super::*;
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::Spot;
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
        Choice { id: "likeness", name: "For the book", about: "A thread as thick as a finger.", takes: takes::LOAD },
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

/// How high the rails lie on which its bridge runs.
pub fn rails(_: &Spec) -> f32 {
    13.9
}
/// Where they lie: so far to its right hand (-x), for the furnace stands at one side of the hall; and `Spec::long` from there to its left.
pub const RAIL: f32 = -2.1;
/// How high the top of the wishbone rests, and how far below that the pot has its hips.
const REST: f32 = 3.30;
const HIPS: f32 = 1.95;
/// The lip, from the hips; the hole in its foot.
const LIP: P3 = [0.0, 0.72, -1.20];
const FOOT: f32 = -1.06;
/// How far out the lake reaches, and how much lower it lies when there is nothing in it.
const WIDE: f32 = 0.86;
const DEEP: f32 = 1.25;
const RUN: usize = 12;
const THREAD: usize = 12;
const FLOOD: usize = 8;

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let long = s.long.max(9.0);
    let high = rails(s);
    // ------------------------------------------------------------------ what it runs on, and the cab: a helmet of plate with one window, a sheet of copper under it, a bell
    let (crab, hoist) = crane(k, s, high, long, RAIL + long * 0.5, REST, 0.95, |k| {
        // (it hangs out over the front of the bridge on two arms, so that one sees straight down)
        k.both(|k| { k.gut(&[(v(0.60, 1.20, -0.90), 0.10), (v(0.66, 1.46, -1.55), 0.095), (v(0.62, 1.10, -2.10), 0.085), (v(0.50, 0.58, -2.24), 0.07)], 7, bone); });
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
    }, |k| {
        // ------------------------------------------------------------------ the block the ropes run through, a beam in warning colours, and the wishbone
        k.cube([0.0, 0.20, 0.0], [0.44, 0.56, 0.24], S::BLACK_IRON).panel(F::Sides, 0.05);
        for x in [-0.13f32, 0.13] { k.tube([x - 0.05, 0.28, 0.0], [x + 0.05, 0.28, 0.0], 0.24, 12, S::STEEL); }
        k.beam([-1.05, -0.40, 0.0], [1.05, -0.40, 0.0], 0.22, 0.30, S::HAZARD);
        k.both(|k| {
            k.gut(&[(v(0.0, 0.02, 0.0), 0.20), (v(0.34, -0.10, 0.0), 0.17), (v(0.86, -0.42, 0.02), 0.145), (v(1.26, -0.98, 0.04), 0.135), (v(1.39, -1.52, 0.03), 0.135), (v(1.34, -HIPS - 0.10, 0.02), 0.15), (v(1.26, -HIPS - 0.24, -0.05), 0.11), (v(1.18, -HIPS - 0.22, -0.20), 0.05)], 9, bone);
            k.tendons([0.10, -0.16, -0.08], [0.92, -0.50, -0.12], [1.30, -1.20, -0.10], 3, 0.030, S::SINEW_DARK);
        });
        k.spine(&[[-0.80, -0.36, 0.20], [0.0, 0.10, 0.24], [0.80, -0.36, 0.20]], [0.0, 0.3, 1.0], 0.20, 0.20, bone);
        // ------------------------------------------------------------------ the pot: it turns about its hips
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
        // the lake in it, with a skin that cracks
        k.on(pot, |k| {
            let lake = k.part("lake", [0.0, 0.46, 0.0], |k| {
                k.lid(&Bench::round(Vec3::ZERO, Vec3::Y, WIDE, 14), Vec3::Y, S::MOLTEN);
                k.lamp([0.0, 0.22, -0.1], [1.0, 0.47, 0.13], 11.0);
            });
            k.on(lake, |k| for i in 0..4 { let (x, z, r) = [(-0.34f32, -0.18f32, 0.34f32), (0.36, 0.22, 0.38), (0.10, -0.46, 0.24), (-0.25, 0.44, 0.26)][i]; k.part(&format!("crust{i}"), [x, 0.012, z], |k| { k.lathe([0.0, -0.02, 0.0], [0.0, 1.0, 0.0], &[[r * 0.85, 0.0], [r, 0.02], [r * 0.7, 0.045]], 7, S::BLACK_IRON.lit(0.9)); }); });
            // a stopper on a tongue of bone, that comes over the rim
            k.part("stopper", [0.0, 0.0, 0.0], |k| {
                k.gut(&[(v(0.98, 0.30, 0.52), 0.050), (v(1.02, 0.96, 0.54), 0.060), (v(0.66, 1.30, 0.34), 0.065), (v(0.16, 1.26, 0.08), 0.060), (v(0.0, 1.10, 0.0), 0.055)], 7, bone);
                k.tube([0.0, 1.14, 0.0], [0.0, FOOT + 0.18, 0.0], 0.055, 8, S::FIREBRICK);
            });
        });
        // what stands on it
        k.part("glow.under", [0.0, -HIPS + 0.40, -1.42], |k| k.lamp([0.0; 3], [1.0, 0.42, 0.10], 7.5));
    });
    let pot = k.bones.iter().position(|b| b.name == "pot").unwrap_or(0) as Id;
    // ------------------------------------------------------------------ ropes, the chain that tips it, and the long loop of cable that feeds the crab
    for (i, x) in [-0.20f32, 0.20].into_iter().enumerate() { k.cable(&format!("rope{i}"), (crab, [x * 1.5, DRUM + 0.18, 0.0]), (hoist, [x, 0.36, 0.0]), high + DRUM - REST, 0.038, S::BLACK_IRON); taut(k); }
    k.chain("tail", (crab, [0.0, DRUM - 0.05, 0.72]), (pot, [0.0, FOOT - 0.05, 0.80]), (high + DRUM - REST + HIPS) * 0.92, 0.10, S::IRON);
    taut(k);
    let bridge = k.bones.iter().position(|b| b.name == "bridge").unwrap_or(0) as Id;
    slack(k, "feed", (bridge, [RAIL + long - 0.5, 0.72, 1.32], [-0.6, -0.8, 0.0]), (crab, [0.70, 1.20, 1.10], [0.6, -0.5, 0.2]), long * 0.80, 0.055, 26, S::HOSE);
    // ------------------------------------------------------------------ what runs out of it: over the lip, and through the hole in its foot; a drop, and the star it leaves
    k.on(pot, |k| { stream(k, "run", [0.0, LIP[1] + 0.03, LIP[2] - 0.08], [0.0, 0.10, -1.0], [0.0, 0.4, -2.2], RUN, 0.078, S::MOLTEN); });
    k.on(pot, |k| { stream(k, "flood", [0.0, LIP[1] - 0.02, LIP[2] + 0.10], [0.0, 0.05, -1.0], [0.0, -2.4, -2.2], FLOOD, 0.19, S::MOLTEN); });
    k.on(pot, |k| { stream(k, "thread", [0.0, FOOT - 0.08, 0.0], [0.0, -1.0, 0.0], [0.0, 0.1, 0.0], THREAD, 0.024, S::MOLTEN); });
    k.part("drip", [0.0, REST - HIPS + 0.62, -1.27], |k| { k.lathe([0.0, 0.06, 0.0], [0.0, -1.0, 0.0], &[[0.008, 0.0], [0.028, 0.06], [0.034, 0.10], [0.014, 0.13]], 6, S::MOLTEN); });
    k.part("star", [0.0, 0.012, -1.27], |k| { let q: Vec<[f32; 2]> = (0..14).map(|i| { let a = i as f32 / 14.0 * TAU; let r = if i % 2 == 0 { 0.17 + 0.05 * ((i * 5) % 7) as f32 / 7.0 } else { 0.06 }; [a.cos() * r, a.sin() * r] }).collect(); k.turned([0.0; 3], [90.0, 0.0, 0.0], |k| { k.plate([0.0; 3], &q, 0.016, S::BLACK_IRON); }); });
    k.stand([0.0, 0.0, -1.27], [0.5, 0.006, 0.5], S::SOOTED);
    // ------------------------------------------------------------------ where it hangs: a ring of brick on the floor, black with what has missed it
    shell(k, [0.0, 0.0, 0.0], &[[1.45, 0.0], [1.42, 0.10], [1.06, 0.12], [1.02, 0.0]], 16, S::FIREBRICK);
    k.socket("in", [0.0, REST - HIPS + 0.74, 0.0], [0.0, -1.0, 0.0]);
    k.socket("out.0", [0.0, 1.0, -1.4], [0.0, -1.0, 0.0]);
    k.socket("out.1", [0.0, 0.3, 0.0], [0.0, -1.0, 0.0]);
    k.socket("out.2", [0.0, 0.8, -1.4], [0.0, -1.0, 0.0]);
}

struct Parts {
    c: Crane, pot: Id, lake: Id, crust: [Id; 4], stopper: Id, bell: Id, drip: Id, star: Id, run: Stream, thread: Stream, flood: Stream,
    fire: usize, under: usize, cab: usize,
}
impl Parts {
    fn of(rig: &Rig) -> Parts {
        let b = |n: &str| rig.bone(n);
        Parts {
            c: Crane::of(rig), pot: b("pot"), lake: b("lake"), crust: std::array::from_fn(|i| rig.bone(&format!("crust{i}"))), stopper: b("stopper"), bell: b("bell"), drip: b("drip"), star: b("star"),
            run: Stream::of(rig, "run", RUN), thread: Stream::of(rig, "thread", THREAD), flood: Stream::of(rig, "flood", FLOOD), fire: lamp_on(rig, "lake"), under: lamp_on(rig, "glow.under"), cab: lamp_on(rig, "glow.cab"),
        }
    }
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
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
    p.slide(q.c.hoist, Vec3::Y * 0.55 * near);
    p.turn(q.pot, Vec3::X, 5.5 * near + 0.5 * stir(c * 0.4, s ^ 4));
    // ---- the lake, as high as there is of it; its skin drifts, and cracks, and heals
    let level = -DEEP * (1.0 - full);
    p.slide(q.lake, Vec3::Y * (level + 0.006 * (c * 1.7).sin()));
    let narrow = 1.0 - 0.20 * (1.0 - full);
    p.grow[q.lake as usize] = Vec3::new(narrow, 1.0, narrow);
    p.turn(q.lake, Vec3::X, -5.5 * near);
    for (i, b) in q.crust.into_iter().enumerate() {
        let k = s ^ (10 + i as u64);
        p.slide(b, Vec3::new(0.10 * stir(c * 0.13, k), 0.0, 0.10 * stir(c * 0.12, k ^ 5)));
        p.turn(b, Vec3::Y, 50.0 * stir(c * 0.05, k ^ 9));
        let crack = hump((c * 0.11 + i as f32 * 0.25).rem_euclid(1.0) * 9.0, 1.0, 1.0);
        p.grow[b as usize] *= Vec3::new(1.15 - 0.45 * crack, 1.0, 1.15 - 0.40 * crack);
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
    p.grow[q.drip as usize] = Vec3::splat(if down < 1.93 && full > 0.02 { (x / 4.2).clamp(0.05, 1.0) } else { GONE });
    p.slide(q.drip, Vec3::NEG_Y * down);
    let lies = ((x - 5.03).rem_euclid(7.0)) / 7.0;
    p.heat(q.star, if full > 0.02 { 0.9 * (1.0 - ease(lies * 1.3)) } else { 0.0 });
    p.grow[q.star as usize] = Vec3::splat(if full > 0.02 { ease(lies * 60.0).max(0.02) * (1.0 - 0.4 * ease(lies * 1.1)) } else { GONE });
    q.run.dry(p);
    q.thread.dry(p);
    q.flood.dry(p);
    p.turn(q.bell, Vec3::X, 2.0 * stir(c * 0.7, s ^ 8) + 16.0 * (c * 9.0).sin() * hump(n.clocks.near, 0.7, 0.7) * own);
}

// ------------------------------------------------------------------------------------------------ what it does

/// Where a place on the pot is, with its hips at nought, when it is tipped by so many degrees (lip down).
fn tipped(p: P3, deg: f32) -> Vec3 {
    Quat::from_rotation_x(-deg.to_radians()) * Vec3::from(p)
}
impl Parts {
    /// What is in it when it sets out, and what it may move from here on.
    fn begins(&self, s: &mut Score, full: f32) {
        for b in [self.lake, self.pot, self.drip, self.star, self.c.swing, self.c.crab, self.c.hoist].into_iter().chain(self.crust) { s.mine(b); }
        for l in [self.fire, self.under, self.cab] { s.mine_lamp(l); }
        s.set(self.lake, Dof::Y, -DEEP * (1.0 - full));
        for b in [self.drip, self.star] { s.set(b, Dof::Size, -1.0); }
        s.lamp(self.fire, 0.0, 0.001, 0.75);
        s.lamp(self.under, 0.0, 0.001, 0.30);
        s.lamp(self.cab, 0.0, 0.001, 0.75);
        for b in self.crust { s.go(b, Dof::Heat, 0.0, 0.01, 0.4, Ease::Line); }
    }
    /// The pot is tipped by so many degrees; the lake stays level, and comes to the lip.
    fn tips(&self, s: &mut Score, t: f32, secs: f32, deg: f32, e: Ease) -> f32 {
        s.go(self.lake, Dof::RX, t, secs, deg, e);
        s.go(self.lake, Dof::Z, t, secs, -0.0045 * deg.min(75.0), e);
        s.go(self.lake, Dof::Size, t, secs, -0.0030 * deg.min(80.0), e);
        s.go(self.pot, Dof::RX, t, secs, -deg, e)
    }
    /// Three strokes of the bell, and everybody turns their back.
    fn tolls(&self, s: &mut Score, t: f32) -> f32 {
        for i in 0..3 { let a = t + i as f32 * BEAT * 0.5; s.go(self.bell, Dof::RX, a, 0.14, 24.0, Ease::Hit); s.go(self.bell, Dof::RX, a + 0.14, 0.30, -8.0, Ease::Soft); s.sound(a + 0.12, "arm.mill.threebells", Spot::On(self.bell, Vec3::ZERO), 0.9, 1.0); }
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
    fn runs(&self, s: &mut Score, t: f32, end: f32, high: f32, thick: f32) -> f32 {
        let d = self.run.runs(s, t, end, high, thick);
        let foot = Spot::On(self.run.foot, Vec3::ZERO);
        s.fx(t, end - t, Fx::Pour, Spot::On(self.run.top, Vec3::ZERO), [0.0, -0.4, -1.0], 0.7 * thick);
        s.fx(d, end - t, Fx::Slag, foot, [0.0, 1.0, 0.0], 1.4 * thick);
        s.fx(d, end - t, Fx::Embers, foot, [0.0, 1.0, 0.0], 2.4 * thick);
        s.hum(t, end - t + 0.4, "arm.on.mill.pour", foot, 0.9 * thick.min(1.1), 1.0);
        s.lamp(self.under, t, 0.12, 1.0);
        s.lamp(self.under, end, 0.5, 0.35);
        d
    }
}
/// What it goes to, if whoever asks has said; and never nearer than it can swing.
fn goal(j: &Job, sp: &Spec, else_: P3) -> Vec3 {
    let v = if j.at.length() > 0.3 { j.at } else { else_.into() };
    Vec3::new(v.x.clamp(RAIL + 1.0, RAIL + sp.long.max(9.0) - 1.0), v.y, v.z)
}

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
/// How high the hips have to hang so that nobody's hat is touched on the way; and how high they can be drawn at all.
fn lifts(sp: &Spec) -> [f32; 2] {
    let most = rails(sp) + DRUM - 0.9 - HIPS;
    [most.min(5.4), most]
}

/// Off with it: the bell, up out of the ring, a look, and across. `via`: which way round. Says when it hangs still over there.
#[allow(clippy::too_many_arguments)]
fn sets_out(s: &mut Score, sp: &Spec, q: &Parts, j: &Job, x: f32, z: f32, hips: f32, kicks: &mut Vec<(f32, [f32; 2])>) -> f32 {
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
            s.sound(a + 0.5, "arm.mill.threebells", Spot::On(q.bell, Vec3::ZERO), 0.8, 1.05);
            let a = a + 2.2 + s.dice.range(0.0, 1.4);
            q.c.goes(s, a, x, z, speed, Ease::Oil)
        }
    };
    kicks.push((t + 0.05, [0.0, 0.0]));
    t + 1.0 + s.dice.range(0.4, 1.6)
}
/// Home again, empty: more slowly than it went. Says when it hangs in its ring.
fn comes_home(s: &mut Score, sp: &Spec, q: &Parts, t: f32) -> f32 {
    let up = lifts(sp)[0] - (REST - HIPS);
    let t = q.c.hoists(s, t, 1.6, up, Ease::Oil);
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft]);
    let t = q.c.goes(s, t + 0.3, 0.0, 0.0, 1.0, e);
    s.say(t - 1.0, Voice::Staff, "back");
    let t = q.c.hoists(s, t + 1.2, (up / 0.9).max(1.0), 0.0, Ease::Oil);
    s.sound(t, "arm.mill.bail", Spot::On(q.pot, Vec3::ZERO), 0.7, 1.0);
    t
}

/// Up, across, and twelve times over the wheel, on the beat.
fn pour(s: &mut Score, sp: &Spec, q: &Parts, j: &Job) {
    let to = goal(j, sp, [3.0, 0.9, -2.2]);
    let mut kicks = vec![];
    // how high it is poured from: near and careful, or from as high as a man, so that it can be seen
    let high = s.dice.range(0.55, 0.95) + 0.9 * j.cruel;
    let deg = 52.0;
    let lip = tipped(LIP, deg);
    let hips = (to.y + high - lip.y).min(lifts(sp)[1]);
    let (x, z) = (to.x, to.z - lip.z + 0.22);
    let t = sets_out(s, sp, q, j, x, z, hips, &mut kicks);
    let t = q.c.hoists(s, t, 1.8, hips - (REST - HIPS), Ease::Oil);
    q.spits(s, 0.5, t, 1.0);
    // (the foot of the stream is where the mould is, and stays there)
    for (d, v) in [(Dof::X, to.x), (Dof::Y, to.y - 0.4), (Dof::Z, to.z + 2.2)] { s.set(q.run.foot, d, v); }
    s.say(t + 0.2, Voice::Staff, "pour");
    let mut t = ((t + 0.8) / BEAT).ceil() * BEAT;
    let (from, last) = (34.0, 74.0);
    let missed = if s.dice.chance(0.35) { s.dice.int(3, 9) } else { 99 };
    // the skin has to be broken before it runs: with a knock at the lip, or it is only waited for
    if s.dice.chance(0.4) { let a = q.tips(s, t, BEAT, from - 8.0, Ease::Oil); s.sound(a, "arm.mill.clank", Spot::On(q.pot, Vec3::from(LIP)), 0.6, 1.2); s.fx(a, 0.5, Fx::Slag, Spot::On(q.run.top, Vec3::ZERO), [0.0, 0.3, -1.0], 4.0); kicks.push((a, [0.0, 0.20])); t = a + BEAT; }
    for i in 0..12 {
        let k = i as f32 / 11.0;
        let deg = from + (last - from) * k;
        let a = q.tips(s, t, BEAT * 0.55, deg, Ease::Oil);
        let long = BEAT * 2.0 * s.dice.range(0.92, 1.0);
        q.runs(s, a - 0.10, a + long, high, 1.05 - 0.25 * k);
        s.go(q.lake, Dof::Y, a, long, -DEEP * (i + 1) as f32 / 12.0, Ease::Line);
        if i as i32 == missed {
            // (one has gone beside it: it runs on over the floor)
            let at = Spot::At(to + Vec3::new(0.3, 0.05, -0.25));
            s.fx(a + 0.5, 1.8, Fx::Slag, at, [0.7, 0.4, -1.0], 5.0);
            s.fx(a + 0.6, 2.0, Fx::Fire, at, [0.0, 1.0, 0.0], 1.2);
            s.sound(a + 0.6, "arm.mill.spill", at, 0.9, 1.0);
            s.say(a + 1.0, Voice::Staff, "spilt");
        }
        // back by so much that it does not run, and wait for the next
        t = q.tips(s, a + long, BEAT * 0.35, deg - 15.0, Ease::Out) + BEAT * 0.10;
        if i == 5 { s.deed(a + long, Deed::Serve(0)); }
    }
    s.say(t, Voice::Staff, "empty");
    s.lamp(q.fire, t - 6.0, 7.0, 0.22);
    let t = q.tips(s, t + 0.3, 2.0, 0.0, Ease::Oil);
    kicks.push((t - 1.0, [0.0, -0.25]));
    let home = comes_home(s, sp, q, t + 0.3);
    s.sound(home - 0.4, "arm.mill.clip", Spot::On(q.pot, Vec3::ZERO), 0.7, 1.0);
    q.c.swings(s, &kicks, home, 0.62);
    s.end(home + 0.6);
}

/// A thread as thick as a finger, out of the hole in its foot, into a cup no wider than two hands. It hangs over it like somebody threading a needle.
fn likeness(s: &mut Score, sp: &Spec, q: &Parts, j: &Job) {
    let to = goal(j, sp, [2.6, 1.6, -1.8]);
    let mut kicks = vec![];
    let high = s.dice.range(0.35, 0.7) + 0.5 * j.cruel;
    let hips = (to.y + high - FOOT + 0.08).min(lifts(sp)[1]);
    let t = sets_out(s, sp, q, j, to.x, to.z, hips, &mut kicks);
    q.spits(s, 0.5, t, 0.8);
    // ---- down, a hand's breadth beside it; a look; over it
    let (ox, oz) = (s.dice.range(-0.22, 0.22), s.dice.range(-0.22, 0.22));
    let a = q.c.goes(s, t, to.x + ox, to.z + oz, 0.4, Ease::Soft);
    let a = q.c.hoists(s, a, 2.0, hips - (REST - HIPS), Ease::Oil);
    s.say(a, Voice::Staff, "thread");
    let a = q.c.goes(s, a + 0.8, to.x - ox * 0.3, to.z - oz * 0.3, 0.25, Ease::Stalk);
    let a = q.c.goes(s, a + 0.5, to.x, to.z, 0.2, Ease::Soft);
    for (d, v) in [(Dof::X, to.x), (Dof::Y, to.y - 0.1), (Dof::Z, to.z)] { s.set(q.thread.foot, d, v); }
    // ---- the stopper is lifted, no more than it has to be
    let mut t = a + 1.4;
    let mut left = 19.0 + 4.0 * s.dice.f();
    let mut full = 1.0f32;
    let freezes = s.dice.chance(0.45);
    let mut first = true;
    while left > 0.5 {
        let long = if freezes && first { left * s.dice.range(0.35, 0.6) } else { left };
        first = false;
        s.go(q.stopper, Dof::Y, t, 0.35, 0.16, Ease::Snap);
        s.sound(t, "arm.mill.stopper", Spot::On(q.stopper, Vec3::Y), 0.6, 1.1);
        let d = q.thread.runs(s, t + 0.2, t + long, high, 1.0);
        s.fx(d, long - 0.2, Fx::Slag, Spot::On(q.thread.foot, Vec3::ZERO), [0.0, 1.0, 0.0], 0.45);
        s.fx(d, long, Fx::Embers, Spot::On(q.thread.foot, Vec3::ZERO), [0.0, 1.0, 0.0], 1.0);
        s.hum(t + 0.2, long, "arm.on.mill.pour", Spot::On(q.thread.foot, Vec3::ZERO), 0.45, 1.6);
        s.lamp(q.under, t + 0.2, 0.2, 0.7);
        full -= 0.35 * long / 21.0;
        s.go(q.lake, Dof::Y, t, long, -DEEP * (1.0 - full), Ease::Line);
        t += long;
        s.lamp(q.under, t, 0.4, 0.3);
        left -= long;
        s.go(q.stopper, Dof::Y, t, 0.20, 0.0, Ease::Hit);
        s.sound(t + 0.2, "arm.mill.clank", Spot::On(q.stopper, Vec3::Y), 0.5, 1.3);
        if left > 0.5 {
            // (it has frozen in its throat: the tongue knocks, and knocks, and he looks at it)
            s.say(t + 0.3, Voice::Staff, "frozen");
            t += 0.7;
            for _ in 0..s.dice.int(3, 5) { s.go(q.stopper, Dof::Y, t, 0.16, 0.22, Ease::Out); s.go(q.stopper, Dof::Y, t + 0.18, 0.12, 0.0, Ease::Hit); s.sound(t + 0.30, "arm.mill.clank", Spot::On(q.stopper, Vec3::Y), 0.7, 1.1); kicks.push((t + 0.3, [0.03, 0.03])); t += s.dice.range(0.40, 0.75); }
        }
    }
    s.deed(t, Deed::Serve(1));
    s.say(t + 0.5, Voice::Watcher, "likeness");
    let home = comes_home(s, sp, q, t + 1.6);
    s.lamp(q.fire, home - 4.0, 4.0, 0.55);
    s.sound(home - 0.4, "arm.mill.clip", Spot::On(q.pot, Vec3::ZERO), 0.7, 1.0);
    q.c.swings(s, &kicks, home, 0.80);
    s.end(home + 0.6);
}

/// What is left, all at once, down into the pit under the netting; and the roof can be seen, and who hangs under it.
fn dump(s: &mut Score, sp: &Spec, q: &Parts, j: &Job) {
    let to = goal(j, sp, [2.4, 0.4, -2.6]);
    let mut kicks = vec![];
    let most = lifts(sp);
    let hips = (to.y + 3.4).clamp(2.6, most[1]);
    let lip = tipped(LIP, 80.0);
    let t = sets_out(s, sp, q, j, to.x, to.z - lip.z + 0.4, hips, &mut kicks);
    let t = q.c.hoists(s, t, 1.4, hips - (REST - HIPS), Ease::Oil);
    s.set(q.lake, Dof::Y, -DEEP * 0.35);
    q.spits(s, 0.5, t, 0.8);
    s.say(t, Voice::Staff, "dump");
    // ---- a little first, so that it knows the way; or all of it, at once
    let mut t = t + 0.9;
    if s.dice.chance(0.5) { let a = q.tips(s, t, 1.3, 40.0, Ease::Oil); q.flood.runs(s, a - 0.2, a + 1.1, hips - to.y + 1.0, 0.35); t = a + 1.7; }
    let e = *s.dice.pick(&[Ease::Oil, Ease::In, Ease::Notch(2)]);
    let a = q.tips(s, t, 1.7, 112.0, e);
    let fall = hips - to.y + 1.2;
    let start = t + 0.8;
    // (this is no stream any more: a flood, as wide as the lip, with ragged ends)
    for (d, v) in [(Dof::X, to.x), (Dof::Y, to.y - 1.4 + 2.4), (Dof::Z, to.z + 2.2)] { s.set(q.flood.foot, d, v); }
    q.flood.runs(s, start, a + 2.2, fall, 1.0);
    q.flood.runs(s, a + 2.3, a + 4.4, fall, 0.45);
    let foot = Spot::On(q.flood.foot, Vec3::ZERO);
    s.fx(start, a + 2.6 - start, Fx::Pour, Spot::On(q.flood.top, Vec3::ZERO), [0.0, -0.5, -1.0], 2.0);
    s.fx(start + 0.8, a + 3.0 - start, Fx::Slag, foot, [0.0, 1.0, 0.0], 4.0);
    s.hum(start, a + 4.6 - start, "arm.on.mill.pour", foot, 1.0, 0.7);
    s.go(q.lake, Dof::Y, start, 2.4, -DEEP, Ease::Soft);
    let down = start + (2.0 * fall / 9.81).sqrt();
    s.sound(down, "arm.mill.dumped", Spot::At(to), 1.0, 1.0);
    s.cue(down, What::Jolt(0.35));
    let pit = Spot::At(to - Vec3::Y * 1.4);
    for i in 0..6 { let g = i as f32 * 1.1; s.fx(down + 0.08 * i as f32, 3.4 - 0.2 * i as f32, Fx::Fire, pit.off([g.cos() * 0.9, 0.4 * i as f32, g.sin() * 0.9]), [0.0, 1.0, 0.0], 3.0); }
    s.fx(down, 4.0, Fx::Embers, pit.off([0.0, 1.0, 0.0]), [0.0, 1.0, 0.0], 5.0);
    s.fx(down, 1.6, Fx::Slag, pit.off([0.0, 1.2, 0.0]), [0.0, 1.0, 0.0], 5.0);
    s.fx(down + 1.0, 4.0, Fx::Smoke, pit.off([0.0, 2.0, 0.0]), [0.0, 1.0, 0.0], 2.4);
    s.lamp(q.under, down, 0.15, 2.0);
    s.lamp(q.under, down + 2.4, 2.4, 0.25);
    s.lamp(q.fire, start, 0.3, 1.4);
    s.lamp(q.fire, a + 2.0, 3.0, 0.30);
    // ---- the skin comes last, in pieces, black above and red below
    for (i, b) in q.crust.into_iter().enumerate() {
        let t0 = start + 0.9 + 0.35 * i as f32;
        // (it slides out over the lip, and drops: in the lake's own directions, which are upright)
        s.go(b, Dof::Z, t0, 0.5, -1.7, Ease::In);
        s.go(b, Dof::Y, t0 + 0.35, 0.75, -(fall + 0.8), Ease::Drop);
        s.go(b, Dof::RX, t0 + 0.2, 0.9, -220.0, Ease::In);
        s.go(b, Dof::Size, t0 + 1.1, 0.03, -1.0, Ease::Line);
        s.sound(t0 + 1.1, "arm.mill.clank", pit, 0.7, 0.7 + 0.1 * i as f32);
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
    let to = goal(j, sp, [2.2, 2.4, -2.4]);
    let mut kicks = vec![];
    // (their faces, and the rim of the pot not quite so high)
    let hips = (to.y - 0.85).clamp(REST - HIPS + 0.3, lifts(sp)[1]);
    let way = s.dice.sign();
    let near = 1.75 - 0.25 * j.cruel;
    let (a, b) = (to.x - 2.6 * way, to.x + 2.6 * way);
    let z = to.z + near;
    let t = sets_out(s, sp, q, j, a, z, hips, &mut kicks);
    let t = q.c.hoists(s, t, 1.6, hips - (REST - HIPS), Ease::Oil);
    s.say(t, Voice::Staff, "over");
    let t = q.tips(s, t + 0.2, 1.2, 2.0, Ease::Soft);
    // ---- along them, and a stop before one of them, that he has chosen, or that has said something
    let stop = to.x + s.dice.range(-0.9, 0.9);
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft]);
    let t = q.c.goes(s, t + 0.2, stop, z, 0.42 - 0.12 * j.cruel, e);
    let hang = 1.4 + 3.2 * j.cruel * s.dice.range(0.7, 1.2);
    s.say(t + 0.4, Voice::Staff, "stops");
    if j.cruel > 0.35 {
        // tipped a little more, as one shows somebody the soup; it comes over the lip, a cupful
        let a = q.tips(s, t + 0.8, 1.0, 13.0 + 7.0 * j.cruel, Ease::Oil);
        for (d, v) in [(Dof::X, stop), (Dof::Y, -0.3), (Dof::Z, z - 1.6 + 2.2)] { s.set(q.run.foot, d, v); }
        q.runs(s, a - 0.1, a + 0.55, hips + 0.6, 0.55);
        s.sound(a + 0.8, "arm.mill.spill", Spot::at([stop, 0.1, z - 1.6]), 0.7, 1.2);
        s.fx(a + 0.7, 1.2, Fx::Slag, Spot::at([stop, 0.1, z - 1.6]), [0.0, 1.0, 0.0], 3.0);
        q.tips(s, a + 0.6 + hang * 0.4, 1.2, 2.0, Ease::Soft);
    }
    s.deed(t + hang * 0.6, Deed::Serve(3));
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft]);
    let t = q.c.goes(s, t + 1.2 + hang, b, z, 0.45 - 0.12 * j.cruel, e);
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
    q.c.swings(s, &kicks, home, 0.62);
    s.end(home + 0.6);
}
