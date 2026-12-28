//! A hand as large as a room, lying on its back on the floor: twelve fingers of bone, a mould on the tip of each, glowing at noon, red at three, black at six. (-47, the
//! foundry; runs it: nobody, a pawl on the Heart's line)
//!
//! At noon a long skull without eyes has its chin over the rim, and lets iron run out of its mouth; at four there is water; at eight a mould is turned over like a palm, and an
//! iron fist knocks until it lets go of what is in it; and beside that stands a counter with four large figures, that strikes the numbers of all who are in it into what fell out.
//!
//! `in`: the crown of the skull, where the ladle pours. `out.0`: the hoist: ingots, faces and weights for the Store; `out.1`: the forge: hooks.
//!
//! One job is eight moulds: eight are filled, eight are turned over; so it looks at its end as it did when it began. `Job::much` may be the lot number (1 .. 9999) of somebody who is
//! in it, if anybody has asked after them: it is the third of the eleven. Below 1 one is thrown.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, BASE, F, P3};
use crate::paint::Stuff;
use crate::phrases::{tool_at, Hands};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "cast",
    name: "the clock",
    sort: Sort::Station,
    room: [7.6, 7.6, 3.4],
    options: &[
        Choice { id: "pigs", name: "Ingots", about: "Stamped with the numbers of all who are in it.", takes: takes::LOAD },
        Choice { id: "hooks", name: "Hooks", about: "Four to a mould. For the Line.", takes: takes::LOAD },
        Choice { id: "blanks", name: "Blanks", about: "A face without a face: for heads that will be made.", takes: takes::LOAD },
        Choice { id: "weights", name: "Weights", about: "For clocks and nets, by the dozen.", takes: takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [1.0, 16.0, 17.0, 9.4],
};

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
use Temper::*;
use Voice::{Staff, Watcher};
pub const LINES: &[Line] = &[
    l(Staff, "pour", Exact, "Noon. It runs for two seconds, and then nobody touches it until six."),
    l(Staff, "pour", Fond, "Look how clean it comes out. You would not think it, if you had seen it go in."),
    l(Staff, "pour", Sour, "It's iron. It was iron before. I don't know what people expect."),
    l(Staff, "pour", Soft, "I stand on the other side while it runs. It's only because of the heat."),
    l(Staff, "pour", Keen, "Can I have the lever for the next one? I'd do it slower."),
    l(Staff, "skin", Exact, "That is slag. It is nobody. It closes at two o'clock."),
    l(Staff, "skin", Fond, "There, it does that. It has a skin now and it is trying something on. Give it a moment."),
    l(Staff, "skin", Soft, "Don't say who it looks like. Please. I have to work here."),
    l(Staff, "skin", Sour, "They all want to look like something."),
    l(Watcher, "skin", Any, "It opened its mouth. You saw that. You saw it."),
    l(Watcher, "skin", Any, "I know who that is."),
    l(Staff, "stuck", Exact, "Twice is usual. After four I write it down."),
    l(Staff, "stuck", Sour, "Some of them won't let go. As if there were anything to hold on to."),
    l(Staff, "stuck", Keen, "Knock it again. Go on, it doesn't mind."),
    l(Staff, "stuck", Soft, "Let it cool. It comes by itself if one lets it cool."),
    l(Staff, "numbers", Exact, "The numbers of all who are in it, in the order in which they came."),
    l(Staff, "numbers", Fond, "Eleven of them, and they never met. Now they are twenty-five kilos and nobody can part them."),
    l(Staff, "numbers", Sour, "The Store wants the numbers on. Then somebody comes with a piece of paper, and I have to find it."),
    l(Staff, "numbers", Soft, "I say them to myself as they go in. Not loudly. Somebody ought to have said them once."),
    l(Watcher, "third", Any, "The third one. Would you read me the third one again?"),
    l(Watcher, "third", Any, "{no}. That's what it says on my paper. That's hers."),
    l(Watcher, "third", Any, "It's still warm. Is it always warm?"),
    l(Staff, "third", Exact, "{no}. Third from the left, upper row. You may put your hand on it when it is black."),
    l(Staff, "third", Fond, "{no}. Oh, I remember that one. Kept looking round for somebody. Was that you?"),
    l(Staff, "third", Sour, "{no}. By weight, a tenth of it. We don't sell it by the tenth."),
    l(Staff, "third", Soft, "{no}. I'm sorry. It is a very good ingot. I'm so sorry."),
    l(Staff, "hook", Exact, "Four to a mould. It takes six hundred to go once round the house, and they wear."),
    l(Staff, "hook", Fond, "Every one of these will have somebody. That's more than most of us can say."),
    l(Staff, "hook", Sour, "Hooks. There are never enough hooks."),
    l(Staff, "hook", Soft, "I look at the inside of the bend, if it's smooth. It's all one can do for them."),
    l(Staff, "blank", Exact, "One eye has run shut. That one goes back."),
    l(Staff, "blank", Fond, "No mouth yet. It will never be so peaceful again."),
    l(Staff, "blank", Keen, "Whose is it going to be? Has anybody told them?"),
    l(Staff, "blank", Soft, "I lay them so that they look at one another. It seems wrong to leave them looking at the ceiling."),
    l(Staff, "weights", Exact, "Twelve to the dozen. For clocks, for sash windows and for nets."),
    l(Staff, "weights", Fond, "Somebody's clock will go by this one for fifty years, and they will never know who it was that kept them punctual."),
    l(Staff, "weights", Sour, "Fishermen take them. They don't ask, and I don't say."),
    l(Staff, "you", Exact, "That is not the last number. That is the next."),
    l(Staff, "you", Fond, "It does that when somebody stands there. It likes to have one ready."),
    l(Staff, "end", Any, "Eight. The next pot is at the hour."),
];

/// How far out the moulds are, how high the axle is about which they turn over, and how deep they are: what is not in a mould is in its floor, where nobody sees it.
const R: f32 = 2.62;
const AXLE: f32 = 0.66;
const DEEP: f32 = 0.155;
const N: usize = 12;
/// So many moulds to a job.
const STEPS: usize = 8;
/// How hot it is from hour to hour, for as long as there is something in it.
const HOT: [f32; 9] = [1.0, 0.86, 0.75, 0.66, 0.56, 0.30, 0.17, 0.08, 0.05];
/// Where things fall when a mould has been turned over; where they are stamped, on a slope, so that one can read it standing; and the rollers they leave by.
const TRAY: P3 = [2.27, 0.30, -1.31];
const DESK: P3 = [2.35, 0.56, -2.62];
const SLOPE: f32 = -28.0;
const AWAY: P3 = [2.35, 0.36, -3.36];
/// How much larger the skull is than it was drawn.
const HEAD: f32 = 1.22;
/// Where the lot lies on the slope: its middle.
const LIES: P3 = [2.35, 0.662, -2.674];
/// The eleven numbers, as they stand on the iron: twelve places, three rows of four, and the last is empty.
const NUMBERS: [[u16; 11]; 3] = [[3108, 2977, 0, 3121, 3080, 1964, 3115, 3119, 2851, 3122, 3123], [4410, 4386, 0, 4402, 3017, 4415, 4399, 4416, 4418, 4391, 4420], [871, 902, 0, 899, 910, 655, 907, 911, 890, 912, 913]];

macro_rules! twelve {
    ($n:literal) => { [concat!($n, "0"), concat!($n, "1"), concat!($n, "2"), concat!($n, "3"), concat!($n, "4"), concat!($n, "5"), concat!($n, "6"), concat!($n, "7"), concat!($n, "8"), concat!($n, "9"), concat!($n, "10"), concat!($n, "11")] };
}
const MOULD: [&str; N] = twelve!("mould");
const PIG: [&str; N] = twelve!("pig");
const ROLL: [&str; N] = twelve!("roll");
const NUM: [&str; N] = twelve!("num");
const VEIN: [&str; 7] = ["vein0", "vein1", "vein2", "vein3", "vein4", "vein5", "vein6"];
const FIG: [&str; 4] = ["fig0", "fig1", "fig2", "fig3"];

/// A place on the clock: which hour, how far out, how high. Whoever stands in front of it has noon on the far side and three at the right.
fn clock(h: f32, r: f32, y: f32) -> P3 {
    let a = h / 12.0 * TAU;
    [-a.sin() * r, y, a.cos() * r]
}
/// A hoop across x and y, so wide and so high.
fn hoop(k: &mut Bench, c: P3, rx: f32, ry: f32, n: usize, r: f32, m: Stuff) {
    let path: Vec<P3> = (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; [c[0] + a.cos() * rx, c[1] + a.sin() * ry, c[2]] }).collect();
    k.pipe(&path, r, 5, m);
}
/// What is made inside looks outward (-z) from the middle of the clock at that hour.
fn at_clock(k: &mut Bench, h: f32, f: impl FnOnce(&mut Bench)) {
    k.turned([0.0; 3], [0.0, 180.0 - 30.0 * h, 0.0], f);
}
/// Which hour the i-th finger stands at after so many steps.
fn hour(i: usize, steps: usize) -> usize {
    (18 - i + steps) % N
}
/// And which finger stands there.
fn finger_at(h: usize, steps: usize) -> usize {
    (18 - h + steps) % N
}

// ------------------------------------------------------------------------------------------------ a hand, for whoever wants one

/// Five fingers that bend in two places, made at the end of an arm that ends in nothing ([`Tool::Bare`]). The palm looks along its own +z: down when the arm points ahead, back
/// to its own foot when it points down. `big` 1: .43 m from the wrist to the tip of the forefinger; the knuckles of the fist are .27 from the wrist.
pub(super) fn hand(k: &mut Bench, arm: usize, big: f32, m: Stuff, pins: Stuff, thin: Stuff) {
    let (name, tool) = (k.arms[arm].name.clone(), k.arms[arm].tool);
    k.on(tool, |k| {
        k.within(Affine3A::from_scale(Vec3::splat(big)), |k| {
            k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, 0.0], &[[0.050, 0.0], [0.060, 0.02], [0.052, 0.07], [0.058, 0.09]], 8, pins);
            k.taper([0.0, -0.235, 0.0], [0.190, 0.058], [0.0, -0.055, 0.0], [0.112, 0.066], m);
            k.tube([-0.098, -0.238, 0.0], [0.098, -0.238, 0.0], 0.030, 6, pins);
            for i in 0..4 { let x = 0.069 - 0.046 * i as f32; k.gut(&[(Vec3::new(x * 0.5, -0.03, -0.034), 0.009), (Vec3::new(x * 0.85, -0.14, -0.040), 0.012), (Vec3::new(x, -0.232, -0.028), 0.008)], 5, thin); }
            // (the ball of the thumb)
            k.gut(&[(Vec3::new(0.052, -0.06, 0.018), 0.020), (Vec3::new(0.082, -0.11, 0.020), 0.034), (Vec3::new(0.092, -0.15, 0.012), 0.022)], 6, m);
        });
    });
    for i in 0..5 {
        let thumb = i == 4;
        let (a, b) = [(0.106, 0.090), (0.120, 0.100), (0.112, 0.094), (0.090, 0.078), (0.082, 0.072)][i];
        let (at, deg): (P3, P3) = if thumb { ([0.090, -0.135, 0.010], [0.0, 0.0, 34.0]) } else { ([0.069 - 0.046 * i as f32, -0.240, 0.0], [0.0; 3]) };
        let up = k.on(tool, |k| k.part_r(&format!("{name}.d{i}"), at.map(|v| v * big), deg, |k| k.within(Affine3A::from_scale(Vec3::splat(big)), |k| {
            k.gut(&[(Vec3::ZERO, 0.0225), (Vec3::new(0.0, -a * 0.5, -0.003), 0.0175), (Vec3::new(0.0, -a, 0.0), 0.0210)], 6, m);
        })));
        k.on(up, |k| k.part(&format!("{name}.e{i}"), [0.0, -a * big, 0.0], |k| k.within(Affine3A::from_scale(Vec3::splat(big)), |k| {
            k.tube([-0.023, 0.0, 0.0], [0.023, 0.0, 0.0], 0.0165, 6, pins);
            k.gut(&[(Vec3::ZERO, 0.0195), (Vec3::new(0.0, -b * 0.55, 0.002), 0.0165), (Vec3::new(0.0, -b, 0.004), 0.0075)], 6, m);
        })));
    }
}
/// How each finger is bent, in degrees, in its first joint and in its second; the forefinger first, the thumb last.
pub(super) type Curl = [[f32; 2]; 5];
pub(super) const FLAT: Curl = [[-3.0, -5.0], [-2.0, -5.0], [-3.0, -6.0], [-6.0, -9.0], [6.0, -4.0]];
pub(super) const FIST: Curl = [[-84.0, -104.0], [-87.0, -106.0], [-88.0, -106.0], [-86.0, -104.0], [-48.0, -58.0]];
pub(super) const POINT: Curl = [[-1.0, -3.0], [-80.0, -100.0], [-86.0, -104.0], [-86.0, -104.0], [-44.0, -52.0]];
pub(super) const CUP: Curl = [[-34.0, -36.0], [-36.0, -40.0], [-38.0, -42.0], [-42.0, -44.0], [-26.0, -30.0]];
pub(super) const LOOSE: Curl = [[-16.0, -24.0], [-24.0, -34.0], [-32.0, -42.0], [-38.0, -48.0], [-14.0, -20.0]];
pub(super) const CLAW: Curl = [[12.0, -62.0], [14.0, -66.0], [12.0, -64.0], [8.0, -60.0], [14.0, -46.0]];

#[derive(Clone, Copy, Debug)]
pub(super) struct Fingers([[Id; 2]; 5]);
impl Fingers {
    pub(super) fn of(rig: &Rig, arm: &str) -> Fingers {
        Fingers(std::array::from_fn(|i| [rig.bone(&format!("{arm}.d{i}")), rig.bone(&format!("{arm}.e{i}"))]))
    }
    /// As it is when a score begins.
    pub(super) fn begin(&self, s: &mut Score, c: &Curl) {
        for (f, c) in self.0.iter().zip(c) { for q in 0..2 { s.set(f[q], Dof::RX, c[q]); } }
    }
    /// It takes another shape: one finger a little after the other, from the forefinger or from the little one.
    pub(super) fn makes(&self, s: &mut Score, t: f32, secs: f32, c: &Curl, e: Ease) {
        let turn = s.dice.chance(0.5);
        for i in 0..5 {
            let late = secs * 0.10 * if turn { 4 - i } else { i } as f32;
            for q in 0..2 { s.go(self.0[i][q], Dof::RX, t + late, secs * 0.6, c[i][q], e); }
        }
        s.end(t + secs);
    }
    /// What it does by itself: it has this shape, and the fingers are never quite still.
    pub(super) fn lives(&self, p: &mut Pose, c: &Curl, clock: f32, seed: u64, much: f32) {
        for (i, (f, c)) in self.0.iter().zip(c).enumerate() {
            for q in 0..2 { p.turn(f[q], Vec3::X, c[q] + stir(clock * 0.55, seed ^ (i * 2 + q) as u64) * much); }
        }
    }
}
/// How far a hand has to be turned about the way it points for its palm to look there.
pub(super) fn palm(rig: &Rig, arm: usize, tip: Vec3, way: Vec3, to: Vec3) -> f32 {
    let d = way.normalize_or(Vec3::NEG_Y);
    let a = tool_at(rig, arm, tip, d, 0.0).transform_vector3(Vec3::Z);
    let b = (to - d * to.dot(d)).normalize_or(a);
    a.cross(b).dot(d).atan2(a.dot(b)).to_degrees()
}
/// How the fingers of this one lie when it has nothing to do.
const REST: Curl = LOOSE;

// ------------------------------------------------------------------------------------------------ the clock

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let joint = if black { S::STEEL } else { S::IRON };
    let thin = if black { S::SINEW_DARK } else { S::SINEW };
    let gullet = if black { S::HOSE } else { S::GULLET };
    let p = |y: f32, r: f32| Vec3::new(0.0, y, -r);
    // ---- what it lies on: a round plate, a gutter, twelve rollers
    k.tube([0.0, 0.0, 0.0], [0.0, 0.05, 0.0], 2.36, 24, S::PLATE_DARK);
    k.tube([0.0, 0.04, 0.0], [0.0, 0.20, 0.0], 0.90, 16, S::PLATE_RUST);
    let cheek = k.cast(|k| { for z in [-0.13f32, 0.13] { k.taper([0.0, 0.04, z], [0.22, 0.05], [0.0, 0.20, z], [0.10, 0.05], S::IRON); } });
    k.ring([0.0; 3], N, 0.0, |k, i| k.turned([0.0; 3], [0.0, 15.0, 0.0], |k| {
        k.put_at(&cheek, [0.0, 0.0, -1.92], [0.0; 3]);
        k.part(ROLL[i], [0.0, 0.155, -1.92], |k| { k.tube([0.0, 0.0, -0.10], [0.0, 0.0, 0.10], 0.095, 8, S::STEEL); k.tube([0.0, 0.0, -0.17], [0.0, 0.0, 0.17], 0.030, 5, S::IRON); });
    }));
    // ---- a mould: a trough on an axle, that stands out from the tip of a finger; under it a plate that has been struck bright
    let mould = k.cast(|k| {
        k.taper([0.0, -0.20, 0.0], [0.90, 0.36], [0.0, -0.045, 0.0], [0.98, 0.45], S::SOOTED).clad(F::Under, S::STEEL.rust(0.28, 4.0));
        k.both(|k| { k.taper([0.455, -0.045, 0.0], [0.07, 0.45], [0.478, 0.13, 0.0], [0.055, 0.50], S::SOOTED); });
        for z in [-1.0f32, 1.0] { k.taper([0.0, -0.045, z * 0.205], [0.86, 0.045], [0.0, 0.13, z * 0.225], [0.92, 0.050], S::SOOTED); }
        k.both(|k| { k.tube([0.46, 0.0, 0.0], [0.60, 0.0, 0.0], 0.042, 7, S::STEEL); });
        k.cube([0.585, 0.055, 0.0], [0.035, 0.17, 0.055], S::IRON);
    });
    let pig = k.cast(|k| { k.cube([0.0, 0.020, 0.0], [0.83, 0.13, 0.36], S::IRON.rust(0.05, 4.0)); });
    // ---- a finger: three bones that rise from the middle to a knuckle and come down again, and what draws it. Every fourth has been broken, and somebody has put a splint on it
    let finger = [0usize, 1, 2, 3].map(|n| k.cast(|k| {
        k.gut(&[(p(0.60, 0.40), 0.135), (p(0.80, 0.62), 0.098), (p(1.00, 0.95), 0.080), (p(1.09, 1.20), 0.112), (p(1.07, 1.33), 0.086)], 7, bone);
        k.gut(&[(p(1.07, 1.27), 0.084), (p(1.07, 1.47), 0.062), (p(1.00, 1.72), 0.058), (p(0.91, 1.90), 0.092), (p(0.87, 1.99), 0.068)], 7, bone);
        k.gut(&[(p(0.88, 1.94), 0.068), (p(0.80, 2.04), 0.052), (p(0.71, 2.11), 0.066)], 6, bone);
        // (its tip is two: they have the mould between them by its ends)
        k.both(|k| { k.gut(&[(p(0.71, 2.11), 0.060), (Vec3::new(0.26, 0.675, -2.21), 0.046), (Vec3::new(0.49, AXLE, -2.36), 0.038), (Vec3::new(0.555, AXLE, -2.52), 0.046), (Vec3::new(0.555, AXLE, -2.66), 0.050)], 6, bone); k.tube([0.505, AXLE, -R], [0.575, AXLE, -R], 0.072, 8, joint); });
        k.tube([-0.135, 1.08, -1.265], [0.135, 1.08, -1.265], 0.044, 6, joint);
        k.tube([-0.115, 0.89, -1.945], [0.115, 0.89, -1.945], 0.040, 6, joint);
        // it stands on the ring with a heel
        k.gut(&[(p(0.88, 1.93), 0.050), (p(0.62, 1.95), 0.036), (p(0.34, 1.92), 0.062)], 6, bone);
        // from the wrist to the tip, over every knuckle
        k.gut(&[(p(1.40, 0.14), 0.034), (p(1.33, 0.70), 0.021), (p(1.23, 1.24), 0.030), (p(1.12, 1.62), 0.017), (p(1.02, 1.92), 0.027), (p(0.80, 2.21), 0.013)], 5, thin);
        match n {
            1 => { k.both(|k| { k.beam([0.098, 0.72, -0.56], [0.090, 1.06, -1.14], 0.022, 0.060, S::STEEL); }); for (y, r) in [(0.84, 0.70), (0.97, 0.92)] { k.tube([-0.118, y, -r], [0.118, y, -r], 0.026, 5, S::COPPER); } k.beam([0.0, 0.90, -0.60], [0.0, 1.12, -1.04], 0.13, 0.024, S::HAZARD); }
            3 => k.hose_still(&[[0.10, 0.70, -0.50], [0.17, 1.02, -0.95], [0.15, 1.14, -1.40], [0.12, 0.92, -1.86], [0.07, 0.70, -2.16]], 0.024, S::HOSE),
            _ => {}
        }
    }));
    let wheel = k.part("wheel", [0.0; 3], |k| {
        // the ring that runs on the rollers; a gear; and in the middle the end of a thighbone
        for i in 0..24 { let q = |a: f32| { let a = a / 24.0 * TAU; [a.sin() * 1.92, 0.295, a.cos() * 1.92] }; k.beam(q(i as f32 - 0.03), q(i as f32 + 1.03), 0.20, 0.09, if i % 2 == 0 { S::STEEL } else { S::IRON }); }
        k.gear([0.0, 0.30, 0.0], [0.0, 1.0, 0.0], 1.16, 36, 0.07, 0.09, S::IRON);
        k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.74, 0.18], [0.74, 0.36], [0.56, 0.44], [0.50, 0.62], [0.33, 0.80], [0.27, 1.08], [0.33, 1.26]], 12, bone);
        k.both(|k| { k.gut(&[(Vec3::new(0.17, 1.16, 0.06), 0.16), (Vec3::new(0.23, 1.32, 0.05), 0.27), (Vec3::new(0.24, 1.47, -0.02), 0.235), (Vec3::new(0.23, 1.58, -0.05), 0.10)], 8, bone); });
        k.tube([0.0, 1.30, 0.0], [0.0, 1.50, 0.0], 0.17, 10, joint);
        for i in 0..N { k.put(&finger[i % 4], Affine3A::from_rotation_y(i as f32 / N as f32 * TAU)); }
    });
    k.on(wheel, |k| k.ring([0.0; 3], N, 0.0, |k, i| {
        let m = k.part(MOULD[i], [0.0, AXLE, -R], |k| k.put(&mould, Affine3A::IDENTITY));
        k.on(m, |k| {
            k.part(PIG[i], [0.0; 3], |k| k.put(&pig, Affine3A::IDENTITY));
            // the skin that forms on what has just run in, and what it looks like for as long as it lasts
            if i != 6 && (i > 6 || i < 3) { k.part(SKIN[(i + 5) % N], [0.0, 0.092, 0.0], |k| skin(k, (i + 5) % N)); }
        });
    }));
    // ---- the pawl that moves it on, and the vessel that moves the pawl
    let at = clock(10.4, 1.62, 0.31);
    let pawl = k.part_r("pawl", at, [0.0, 180.0 - 30.0 * 10.4, 0.0], |k| {
        k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.075), (Vec3::new(-0.12, 0.0, 0.22), 0.055), (Vec3::new(-0.20, 0.0, 0.42), 0.030)], 6, S::STEEL);
        k.tube([0.0, -0.30, 0.0], [0.0, 0.10, 0.0], 0.05, 8, S::IRON);
        k.beam([0.0, 0.0, 0.0], [0.34, 0.0, -0.10], 0.07, 0.08, S::IRON);
    });
    let bar = clock(10.4, 2.12, 0.20);
    k.stand([bar[0], 0.0, bar[2]], [0.30, 0.16, 0.30], S::PLATE_DARK);
    k.ram_between("pawl.ram", BASE, [bar[0] + 0.10, 0.26, bar[2] + 0.06], pawl, [0.32, 0.0, -0.10], 0.045, 0.40);
    let path: Vec<Vec3> = crate::shapes::curve(&[Vec3::new(3.7, 0.12, 2.9), Vec3::new(3.0, 0.13, 2.35), Vec3::new(2.45, 0.14, 1.75), Vec3::new(1.95, 0.20, 1.25)], 6);
    for (i, n) in VEIN.iter().enumerate() {
        let (c, d) = crate::shapes::along(&path, 0.17 + i as f32 * 0.335);
        k.part(n, c.into(), |k| { let d: P3 = d.into(); k.lathe([-d[0] * 0.175, -d[1] * 0.175, -d[2] * 0.175], d, &[[0.060, 0.0], [0.100, 0.09], [0.104, 0.24], [0.062, 0.35]], 7, thin); });
    }
    // ---- noon: a skull without eyes, its chin over the rim. The ladle pours into its crown
    k.stand([0.0, 0.0, 2.62], [1.36, 0.42, 0.66], S::FIREBRICK).clad(F::Top, S::HIDE.lit(0.7)).band(F::Sides, 0.0, 0.05, S::IRON);
    k.stand([0.0, 0.0, 3.52], [0.94, 0.42, 0.52], S::PLATE_RUST).panel(F::Sides, 0.06);
    k.spine(&[[0.0, 0.36, 3.64], [0.0, 0.90, 3.80], [0.0, 1.38, 3.76], [0.0, 1.66, 3.56]], [0.0, 0.0, 1.0], 0.38, 0.28, bone);
    k.both(|k| { k.gut(&[(Vec3::new(0.34, 0.40, 3.56), 0.075), (Vec3::new(0.38, 0.95, 3.66), 0.055), (Vec3::new(0.28, 1.52, 3.60), 0.045)], 6, S::SINEW_DARK); k.main_pipe(&[[0.70, 0.10, 3.70], [0.70, 1.05, 3.72], [0.52, 1.40, 3.62]], 0.070, S::COPPER_PIPE); });
    let skull = k.part("skull", [0.0, 1.56, 3.45], |k| k.within(Affine3A::from_scale(Vec3::splat(HEAD)), |k| {
        // the dome: longer than it ought to be
        k.loft(&[([0.0, 0.10, 0.34], [0.26, 0.24], 2.2), ([0.0, 0.20, 0.18], [0.66, 0.54], 2.2), ([0.0, 0.23, -0.10], [0.80, 0.64], 2.2), ([0.0, 0.20, -0.38], [0.72, 0.54], 2.3), ([0.0, 0.13, -0.58], [0.56, 0.36], 2.5), ([0.0, 0.08, -0.70], [0.44, 0.20], 2.8)], [0.0, 0.0, -1.0], 12, if black { S::BLACK_IRON.polish(0.8) } else { bone });
        // what is in it shines through the seams at its temples
        k.both(|k| { for i in 0..4 { let z = 0.10 - 0.155 * i as f32; k.turned([0.36, 0.20, z], [0.0, 0.0, -8.0], |k| { k.cube([0.378 - 0.018 * i as f32, 0.20 - 0.015 * i as f32, z], [0.05, 0.26 - 0.03 * i as f32, 0.036], S::EMBER); }); }
            k.gut(&[(Vec3::new(0.24, 0.16, -0.60), 0.045), (Vec3::new(0.40, 0.06, -0.36), 0.040), (Vec3::new(0.42, 0.04, -0.06), 0.050), (Vec3::new(0.30, 0.10, 0.20), 0.045)], 6, bone); });
        for z in [0.18f32, -0.26] { let w = if z > 0.0 { 0.33 } else { 0.38 }; hoop(k, [0.0, 0.22, z], w, 0.30, 12, 0.020, joint); }
        // the crown stands open: a cup, and light in it
        k.vessel([0.0, 0.40, -0.06], &[[0.15, 0.0], [0.24, 0.16], [0.31, 0.30]], 0.05, 10, S::SOOTED, S::EMBER);
        k.socket("in", [0.0, 0.72, -0.06], [0.0, -1.0, 0.0]);
        // the palate, and teeth
        k.cube([0.0, 0.015, -0.42], [0.42, 0.06, 0.46], S::EMBER);
        k.teeth([-0.20, 0.02, -0.68], [0.20, 0.02, -0.68], [0.0, -1.0, -0.15], 7, 0.085, S::STEEL);
        k.both(|k| k.teeth([0.24, 0.03, -0.64], [0.33, 0.03, -0.30], [0.0, -1.0, 0.0], 5, 0.07, S::STEEL));
        k.lamp([0.0, -0.10, -0.86], [1.0, 0.52, 0.17], 6.0);
    }));
    k.on(skull, |k| k.part("jaw", [0.0, -0.02 * HEAD, -0.02 * HEAD], |k| k.within(Affine3A::from_scale(Vec3::splat(HEAD)), |k| {
        k.both(|k| { k.gut(&[(Vec3::new(0.36, 0.05, 0.06), 0.060), (Vec3::new(0.35, -0.12, -0.10), 0.052), (Vec3::new(0.27, -0.17, -0.40), 0.044), (Vec3::new(0.11, -0.16, -0.64), 0.046), (Vec3::new(0.0, -0.155, -0.68), 0.044)], 6, bone); });
        k.taper([0.0, -0.17, -0.34], [0.40, 0.56], [0.0, -0.10, -0.34], [0.52, 0.62], S::SOOTED);
        k.cube([0.0, -0.088, -0.34], [0.34, 0.03, 0.58], S::MOLTEN);
        // a lip that has been worn into a groove
        k.taper([0.0, -0.17, -0.70], [0.16, 0.14], [0.0, -0.09, -0.70], [0.22, 0.16], S::FIREBRICK);
        k.cube([0.0, -0.082, -0.70], [0.09, 0.022, 0.17], S::MOLTEN);
        k.both(|k| k.teeth([0.06, -0.10, -0.71], [0.20, -0.10, -0.62], [0.0, 1.0, -0.2], 3, 0.06, S::STEEL));
    })));
    k.part("stream", [0.0, 1.13, 2.65], |k| { k.gut(&[(Vec3::new(0.0, 0.10, 0.04), 0.026), (Vec3::new(0.0, 0.0, 0.0), 0.044), (Vec3::new(0.0, -0.20, -0.02), 0.033), (Vec3::new(0.0, -0.46, -0.03), 0.028)], 6, S::MOLTEN); });
    for (i, n) in ["spark0", "spark1", "spark2", "spark3"].into_iter().enumerate() { k.part(n, [0.07 * i as f32 - 0.10, 2.36, 3.38], |k| { k.cube([0.0; 3], [0.028; 3], S::EMBER); }); }
    // ---- from one to three it is red: whoever stands there sees by it (the light only)
    let g = clock(1.0, R, 1.05);
    k.lamp(g, [1.0, 0.40, 0.10], 3.4);
    let g = clock(3.0, R, 1.0);
    k.lamp(g, [1.0, 0.20, 0.05], 3.0);
    // ---- a kettle that somebody has hung where the red ones pass, and a cup
    at_clock(k, 2.45, |k| {
        k.pipe(&[[0.0, 0.0, -3.42], [0.0, 1.55, -3.42], [0.0, 1.70, -3.28], [0.0, 1.70, -2.72]], 0.026, 6, S::IRON);
        k.stand([0.0, 0.0, -3.42], [0.22, 0.05, 0.22], S::IRON);
        k.beam([0.0, 1.70, -2.70], [0.0, 1.42, -2.70], 0.014, 0.014, S::STEEL);
        k.lathe([0.0, 1.13, -2.70], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.125, 0.05], [0.115, 0.14], [0.07, 0.18]], 9, S::SOOTED);
        k.gut(&[(Vec3::new(0.10, 1.18, -2.70), 0.022), (Vec3::new(0.17, 1.24, -2.70), 0.016), (Vec3::new(0.20, 1.31, -2.70), 0.012)], 5, S::SOOTED);
        k.pipe(&[[-0.10, 1.28, -2.70], [-0.07, 1.42, -2.70], [0.07, 1.42, -2.70], [0.10, 1.28, -2.70]], 0.011, 5, S::STEEL);
        k.part("lid", [0.0, 1.305, -2.70], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.078, 0.0], [0.05, 0.022], [0.0, 0.03]], 8, S::SOOTED); k.tube([0.0, 0.02, 0.0], [0.0, 0.055, 0.0], 0.014, 5, S::BRASS); });
        k.cube([0.0, 0.92, -3.36], [0.20, 0.02, 0.16], S::PLATE_DARK);
        k.lathe([0.04, 0.93, -3.36], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.036, 0.075]], 7, S::ENAMEL);
    });
    // ---- four: water, out of something with a throat
    at_clock(k, 4.0, |k| {
        k.stand([0.0, 0.0, -3.44], [0.50, 0.16, 0.44], S::PLATE_DARK);
        k.gut(&[(p(0.10, 3.44), 0.110), (p(0.62, 3.54), 0.080), (p(1.15, 3.56), 0.084), (p(1.62, 3.40), 0.074), (p(1.82, 3.08), 0.070), (p(1.72, 2.76), 0.064), (p(1.58, 2.64), 0.058)], 8, gullet);
        k.lathe([0.0, 1.60, -2.63], [0.0, -1.0, 0.0], &[[0.055, 0.0], [0.085, 0.05], [0.215, 0.13], [0.225, 0.17]], 10, S::COPPER_PIPE);
        k.socket("rose", [0.0, 1.41, -2.63], [0.0, -1.0, 0.0]);
        k.part("tap", [0.0, 1.10, -3.655], |k| { k.gear([0.0; 3], [0.0, 0.0, -1.0], 0.12, 6, 0.03, 0.03, S::ENAMEL_RED); });
        k.beam([0.0, 1.10, -3.56], [0.0, 1.10, -3.66], 0.04, 0.04, S::BRASS);
        for i in 0..3 { let x = [-0.09f32, 0.07, 0.01][i]; k.part(["drip0", "drip1", "drip2"][i], [x, 1.425, -2.63 + [0.05f32, -0.02, 0.09][i]], |k| { k.gut(&[(Vec3::new(0.0, 0.02, 0.0), 0.004), (Vec3::new(0.0, -0.012, 0.0), 0.013), (Vec3::new(0.0, -0.026, 0.0), 0.005)], 5, S::GLASS); }); }
    });
    let q = clock(4.7, 3.36, 0.0);
    k.vessel(q, &[[0.30, 0.0], [0.34, 0.06], [0.36, 0.62]], 0.04, 12, S::TANK, S::OIL);
    k.tube([q[0], 0.50, q[2]], [q[0], 0.52, q[2]], 0.32, 12, S::OIL);
    // ---- eight: a grid it falls on
    at_clock(k, 8.0, |k| {
        for i in 0..6 { let x = -0.50 + 0.20 * i as f32; k.beam([x, TRAY[1] - 0.03, -(R - 0.24)], [x, TRAY[1] - 0.03, -(R + 0.40)], 0.05, 0.06, S::STEEL); }
        for r in [R - 0.20, R + 0.36] { k.beam([-0.56, TRAY[1] - 0.10, -r], [0.56, TRAY[1] - 0.10, -r], 0.07, 0.09, S::BLACK_IRON); }
        k.both(|k| { k.gut(&[(p(0.0, R + 0.36) + Vec3::X * 0.62, 0.060), (p(0.16, R + 0.36) + Vec3::X * 0.55, 0.036), (p(TRAY[1] - 0.10, R + 0.36) + Vec3::X * 0.50, 0.050)], 6, bone); });
        for x in [-0.42f32, 0.42] { k.taper([x, 0.04, -(R - 0.20)], [0.12, 0.10], [x, TRAY[1] - 0.12, -(R - 0.20)], [0.07, 0.07], S::BLACK_IRON); }
    });
    // ---- the counter: a slope where it is stamped, a housing with four figures in it, a hammer like the bar of a typewriter
    k.stand([DESK[0], 0.0, DESK[2]], [1.02, 0.36, 0.52], S::PLATE_DARK).band(F::Front, 0.05, 0.10, S::HAZARD);
    k.block([DESK[0], 0.0, DESK[2] + 0.15], [1.1, 1.9, 0.9]);
    k.turned(DESK, [SLOPE, 0.0, 0.0], |k| {
        k.cube(DESK, [1.06, 0.10, 0.60], S::STEEL).draw(F::Top, |t, d| { for _ in 0..40 { let (u, v) = (d.int(4, t.w - 5), d.int(4, t.h - 5)); t.lift(u, v, -1.6); t.lift(u + 1, v, -1.0); } });
        k.cube([DESK[0], DESK[1] - 0.10, DESK[2] + 0.02], [0.84, 0.18, 0.46], S::BLACK_IRON);
        for x in [-0.50f32, 0.50] { k.gut(&[(Vec3::new(DESK[0] + x, DESK[1] - 0.02, DESK[2] + 0.26), 0.032), (Vec3::new(DESK[0] + x, DESK[1] + 0.10, DESK[2] + 0.16), 0.026), (Vec3::new(DESK[0] + x, DESK[1] + 0.11, DESK[2] - 0.05), 0.012)], 5, bone); }
    });
    let head = [DESK[0], 1.90, -2.44];
    k.taper([3.13, 0.0, -2.52], [0.34, 0.56], [3.10, 1.62, -2.42], [0.24, 0.40], S::PLATE_RUST).panel(F::Sides, 0.05);
    k.hull([[2.84, 1.52, -2.60], [3.22, 1.50, -2.60], [3.22, 1.50, -2.20], [2.84, 1.52, -2.20], [2.84, 2.27, -2.48], [3.10, 2.12, -2.48], [3.10, 2.12, -2.24], [2.84, 2.27, -2.24]], S::PLATE_RUST);
    k.gut(&[(Vec3::new(3.28, 0.10, -2.36), 0.070), (Vec3::new(3.34, 0.80, -2.30), 0.050), (Vec3::new(3.22, 1.50, -2.26), 0.058), (Vec3::new(2.98, 1.98, -2.18), 0.040)], 7, thin);
    k.spine(&[[2.50, 1.62, -2.13], [2.42, 1.98, -2.10], [2.30, 2.30, -2.18]], [0.0, 0.0, 1.0], 0.17, 0.12, bone);
    k.cube([head[0], head[1], head[2] + 0.12], [1.06, 0.78, 0.34], if black { S::PLATE_DARK } else { S::ENAMEL_GREEN }).panel(F::Back, 0.08).panel(F::Top, 0.06);
    for x in [-0.49f32, 0.49] {
        k.lathe([head[0] + x - 0.03, head[1], head[2] - 0.12], [1.0, 0.0, 0.0], &[[0.36, 0.0], [0.38, 0.015], [0.38, 0.045], [0.36, 0.06]], 14, S::IRON);
        k.lathe([head[0] + x - 0.05 * -x.signum() - 0.0, head[1], head[2] - 0.12], [x.signum(), 0.0, 0.0], &[[0.10, 0.0], [0.10, 0.05], [0.05, 0.08]], 8, S::BRASS);
    }
    for i in 0..4 {
        // (the first figure is at the left of whoever reads it: +x)
        k.part(FIG[i], [head[0] + 0.315 - 0.21 * i as f32, head[1], head[2] - 0.12], |k| {
            for d in 0..10 { k.turned([0.0; 3], [36.0 * d as f32, 0.0, 0.0], |k| { k.cube([0.0, 0.0, -0.300], [0.185, 0.196, 0.05], S::ENAMEL.rust(0.0, 3.0).run(0.1)).draw(F::Front, |t, _| { let c = [24, 20, 18, 255]; t.write((t.w - 3) / 2, 0, &d.to_string(), 1, c); }); }); }
            k.tube([-0.10, 0.0, 0.0], [0.10, 0.0, 0.0], 0.27, 10, S::BLACK_IRON);
        });
    }
    // (a window of brass that says which row is meant)
    for y in [-0.115f32, 0.115] { k.beam([head[0] - 0.46, head[1] + y, head[2] - 0.455], [head[0] + 0.46, head[1] + y, head[2] - 0.455], 0.026, 0.022, S::BRASS); }
    for x in [-0.445f32, 0.445] { k.beam([head[0] + x, head[1] - 0.13, head[2] - 0.45], [head[0] + x, head[1] + 0.13, head[2] - 0.45], 0.03, 0.04, S::BRASS); k.beam([head[0] + x, head[1], head[2] - 0.44], [head[0] + x * 1.05, head[1], head[2] - 0.10], 0.03, 0.04, S::BRASS); }
    k.cage_lamp([head[0], head[1] + 0.46, head[2] - 0.40], [0.0, -0.62, -0.5], 0.075, S::LAMP_AMBER, [1.0, 0.72, 0.38], 2.6);
    k.pipe(&[[head[0], head[1] + 0.36, head[2] + 0.10], [head[0], head[1] + 0.56, head[2] + 0.02], [head[0], head[1] + 0.56, head[2] - 0.30], [head[0], head[1] + 0.47, head[2] - 0.39]], 0.020, 6, S::BRASS);
    k.beam([2.35, 1.24, -2.24], [2.35, 1.56, -2.24], 0.20, 0.07, S::BLACK_IRON);
    k.part("type", [DESK[0], 1.24, -2.27], |k| {
        // (it stands up behind the slope, and falls forward)
        k.tube([-0.17, 0.0, 0.0], [0.17, 0.0, 0.0], 0.050, 8, S::STEEL);
        k.both(|k| { k.gut(&[(Vec3::new(0.12, 0.0, 0.0), 0.036), (Vec3::new(0.11, -0.10, -0.26), 0.026), (Vec3::new(0.07, -0.33, -0.46), 0.030), (Vec3::new(0.06, -0.42, -0.485), 0.034)], 6, bone); });
        k.turned([0.0, -0.508, -0.441], [SLOPE, 0.0, 0.0], |k| { k.cube([0.0, -0.410, -0.441], [0.25, 0.16, 0.14], S::BLACK_IRON); k.cube([0.0, -0.506, -0.441], [0.20, 0.032, 0.09], S::STEEL); });
    });
    // ---- the rollers it leaves by
    for z in [-0.27f32, 0.27] { k.beam([0.95, 0.24, AWAY[2] + z], [3.72, 0.24, AWAY[2] + z], 0.07, 0.13, S::PLATE_DARK); }
    for i in 0..10 { let x = 1.10 + 0.28 * i as f32; k.roller([x, 0.245, AWAY[2] - 0.22], [x, 0.245, AWAY[2] + 0.22], 0.052, S::STEEL); }
    for x in [1.2f32, 2.35, 3.5] { k.taper([x, 0.0, AWAY[2]], [0.20, 0.62], [x, 0.18, AWAY[2]], [0.10, 0.56], S::BLACK_IRON); }
    k.socket("out.0", [3.75, 0.42, AWAY[2]], [1.0, 0.0, 0.0]);
    k.socket("out.1", [0.92, 0.42, AWAY[2]], [-1.0, 0.0, 0.0]);
    batch(k, s);
    // ---- the fist
    k.bare = true;
    let fist = k.arm("fist", [3.42, 0.0, -1.55], [0.0, 80.0, 0.0], Size { upper: 1.03, fore: 0.99, heft: 0.17 }, Look::Bone, Tool::Bare(0.38));
    k.bare = false;
    hand(k, fist, 1.35, S::STEEL.rust(0.10, 4.0).lit(0.82), S::IRON, thin);
    k.at_home(fist, [0.02, 1.06, -0.96], [0.0, -0.92, -0.38]);
    let tool = k.arms[fist].tool;
    k.on(tool, |k| k.part_r("fist.mask", [0.0, -0.36, 0.115], [90.0, 0.0, 0.0], |k| mask(k, false)));
    // ---- eleven: a rag on a stick, and a bucket
    at_clock(k, 11.0, |k| {
        k.stand([0.62, 0.0, -3.36], [0.26, 0.04, 0.26], S::IRON);
        k.tube([0.62, 0.0, -3.36], [0.62, 1.24, -3.36], 0.032, 6, S::IRON);
        k.vessel([0.62, 0.0, -2.98], &[[0.14, 0.0], [0.17, 0.26]], 0.02, 9, S::RUSTED, S::OIL);
        k.part("mop", [0.62, 1.24, -3.36], |k| {
            k.tube([0.05, 0.0, 0.0], [-0.05, 0.0, 0.0], 0.055, 7, S::STEEL);
            k.beam([0.0, 0.0, 0.0], [-0.60, -0.06, 0.70], 0.036, 0.036, bone);
            k.gut(&[(Vec3::new(-0.58, -0.02, 0.68), 0.030), (Vec3::new(-0.62, -0.14, 0.72), 0.085), (Vec3::new(-0.62, -0.24, 0.73), 0.095), (Vec3::new(-0.62, -0.30, 0.73), 0.060)], 7, S::HIDE);
        });
    });
    k.block([0.0, 0.0, 0.0], [4.1, 0.95, 4.1]);
    k.block([0.0, 0.0, 3.30], [1.4, 1.9, 0.95]);
}
/// What has just fallen out of a mould, whatever it is: one of these is shown, and all of it goes together.
fn batch(k: &mut Bench, s: &Spec) {
    let m = S::IRON.rust(0.05, 4.0).polish(0.5);
    let all = k.bone("batch", LIES);
    k.on(all, |k| {
        // (what can lie on its face or on its back)
        let lot = k.bone("lot", [0.0; 3]);
        k.on(lot, |k| {
            k.part("bar", [0.0; 3], |k| { k.taper([0.0, -0.065, 0.0], [0.80, 0.33], [0.0, 0.065, 0.0], [0.84, 0.37], m); });
            k.part("mask", [0.0; 3], |k| mask(k, true));
        });
        for (i, n) in NUM.iter().take(11).enumerate() {
            // (the first is at the left above for whoever stands before the slope: +x, +z)
            let (x, z) = place_of(i);
            let v = NUMBERS[(s.variant % 3) as usize][i];
            k.part(n, [x, 0.0655, z], |k| k.within(Affine3A::from_scale(Vec3::splat(0.25)), |k| {
                k.sheet([0.37, 0.012, 0.15], [-0.74, 0.0, 0.0], [0.0, 0.0, -0.30], S::IRON.rust(0.0, 4.0).lit(1.25)).draw(F::Skin, |t, d| {
                    let c = [20, 15, 14, 255];
                    if i == 2 {
                        // it has been struck twice, and one cannot read it on the iron. The figures say what it is
                        for (u, v, n) in [(4, 2, "4417"), (6, 3, "7141"), (3, 1, "1")] { t.write(u, v, n, 1, c); }
                    } else {
                        t.write(4 + d.int(0, 1), 2 + d.int(-1, 1), &format!("{v:04}"), 1, c);
                    }
                    for u in 0..t.w { t.lift(u, 0, 1.4); t.lift(u, t.h - 1, -1.2); }
                });
            }));
        }
        // four hooks on what they were fed by; their bends are towards whoever stands there
        k.part("runner", [0.0; 3], |k| { k.beam([-0.38, -0.02, 0.13], [0.38, -0.02, 0.13], 0.055, 0.05, m); k.cone([0.0, -0.04, 0.13], [0.0, 0.10, 0.15], 0.05, 0.065, 6, m); });
        for (i, n) in HOOK.into_iter().enumerate() {
            k.part(n, [0.30 - 0.20 * i as f32, -0.02, 0.10], |k| {
                let q = |x: f32, z: f32, r: f32| (Vec3::new(x, 0.0, z), r);
                k.gut(&[q(0.0, 0.02, 0.016), q(0.0, -0.03, 0.026), q(0.0, -0.12, 0.024), q(0.012, -0.19, 0.027), q(0.052, -0.235, 0.028), q(0.097, -0.205, 0.022), q(0.107, -0.150, 0.008)], 6, m);
                k.tube([0.0, -0.03, 0.0], [0.0, 0.03, 0.0], 0.044, 7, m);
            });
        }
        for (i, n) in LEAD.into_iter().enumerate() {
            k.part(n, [0.26 - 0.26 * i as f32, -0.005, 0.0], |k| {
                k.lathe([0.0, 0.0, -0.15], [0.0, 0.0, 1.0], &[[0.045, 0.0], [0.062, 0.02], [0.062, 0.24], [0.030, 0.285]], 8, S::STEEL.lit(0.72).polish(0.4));
                k.turned([0.0, 0.0, 0.165], [0.0, 90.0, 0.0], |k| hoop(k, [0.0, 0.0, 0.165], 0.036, 0.036, 8, 0.009, S::IRON));
            });
        }
    });
}
const HOOK: [&str; 4] = ["hk0", "hk1", "hk2", "hk3"];
const LEAD: [&str; 3] = ["lead0", "lead1", "lead2"];
/// Where the i-th number stands on an ingot.
fn place_of(i: usize) -> (f32, f32) {
    (0.300 - 0.200 * (i % 4) as f32, 0.100 - 0.096 * (i / 4) as f32)
}
/// So far along, up and across on the slope: how far that is in the room; and the other way round.
fn down_hill(v: Vec3) -> Vec3 {
    Quat::from_rotation_x(SLOPE.to_radians()) * v
}
fn from_room(v: Vec3) -> Vec3 {
    Quat::from_rotation_x(-SLOPE.to_radians()) * v
}
/// A face without a face: a brow, two hollows, a ridge, and where the mouth will be, nothing. It lies on its back and looks up; its chin is towards -z.
pub(super) fn mask(k: &mut Bench, full: bool) {
    let m = S::IRON.rust(0.0, 4.0).lit(1.16).polish(0.55).run(0.0).edge(0.0).grain(0.14);
    const A: usize = 8;
    const B: usize = 11;
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / A as f32 * 2.0 - 1.0, j as f32 / B as f32 * 2.0 - 1.0);
        // (v from the chin to the brow; an egg, with the point down)
        let wide = 0.172 * (1.0 - 0.40 * (-v).max(0.0).powf(2.2)) * (1.0 - 0.12 * v.max(0.0).powi(3));
        let dome = (1.0 - (u * u * 0.72 + v * v * 0.50)).max(0.0).sqrt() * 0.135;
        let g = |a: f32, b: f32, w: f32, h: f32| (-((u - a) / w).powi(2) - ((v - b) / h).powi(2)).exp();
        let nose = 0.040 * g(0.0, -0.06, 0.13, 0.13) + 0.020 * g(0.0, 0.14, 0.10, 0.16);
        let brow = 0.018 * (g(0.42, 0.44, 0.34, 0.09) + g(-0.42, 0.44, 0.34, 0.09));
        let eye = 0.058 * (g(0.42, 0.20, 0.20, 0.13) + g(-0.42, 0.20, 0.20, 0.13));
        let cheek = 0.010 * (g(0.55, -0.16, 0.2, 0.2) + g(-0.55, -0.16, 0.2, 0.2));
        Vec3::new(u * wide, dome + nose + brow + cheek - eye - 0.070, v * 0.245)
    };
    for i in 0..A {
        for j in 0..B { k.quad([at(i + 1, j + 1), at(i + 1, j), at(i, j), at(i, j + 1)], Some(Vec3::Y), m); }
    }
    // (the hollows are black, and the rest of it is hot)
    k.both(|k| { k.quad([Vec3::new(0.104, 0.030, 0.072), Vec3::new(0.104, 0.022, 0.030), Vec3::new(0.046, 0.026, 0.030), Vec3::new(0.046, 0.034, 0.072)], Some(Vec3::Y), S::SOOTED.lit(0.4)); });
    if full { k.cube([0.0, -0.066, 0.0], [0.26, 0.012, 0.42], S::IRON); }
}
const SKIN: [&str; N] = twelve!("skin");
/// Slag that closes over it, and leaves open what might be two eyes and a mouth. Each of them is another. Its brow is outwards: so whoever stands before the clock sees it upright at noon.
fn skin(k: &mut Bench, n: usize) {
    k.within(Affine3A::from_scale(Vec3::splat(0.5)), |k| {
        k.sheet([-0.80, 0.0, -0.33], [1.60, 0.0, 0.0], [0.0, 0.0, 0.66], S::BLACK_IRON.rust(0.12, 3.0).lit(0.85)).draw(F::Skin, |t, d| {
            let hole = crate::paint::HOLE;
            let x = t.w / 2 + d.int(-4, 4);
            // ---- two eyes, that are not quite level
            let (gap, wide, high) = (3 + (n % 3) as i32, 3 + (n % 2) as i32, 2 + (n % 3 == 0) as i32);
            for s in [-1, 1] {
                let u = if s < 0 { x - gap - wide + 1 } else { x + gap };
                let droop = if s > 0 { [0, 1, 0, -1][n % 4] } else { 0 };
                t.rect(u, 5 + droop, wide, high, hole);
                t.rect(u + if s > 0 { 1 } else { 0 }, 4 + droop + if n % 5 == 4 { high + 1 } else { 0 }, wide - 1, 1, hole);
            }
            // ---- and a mouth, that wants something
            match n % 5 {
                0 => { t.rect(x - 2, 12, 5, 5, hole); t.rect(x - 1, 11, 3, 7, hole); }
                1 => { t.rect(x - 6, 13, 13, 2, hole); t.rect(x - 3, 15, 7, 1, hole); }
                2 => { t.rect(x - 1, 10, 3, 8, hole); }
                3 => { for (i, v) in [(-6, 15), (-5, 14), (-4, 13), (-2, 12), (0, 12), (2, 12), (4, 13), (5, 14), (6, 15)] { t.rect(x + i, v, 2, 2, hole); } }
                _ => { t.rect(x - 5, 12, 11, 4, hole); for i in 0..4 { t.rect(x - 4 + i * 3, 12, 1, 2, [30, 26, 25, 255]); } }
            }
            // and it is torn at its edges, where it has just closed
            for u in 0..t.w { for v in 0..t.h {
                let rim = u.min(t.w - 1 - u).min(v).min(t.h - 1 - v);
                if rim < 2 && d.chance(0.40) || rim >= 2 && (u - x).abs() > 12 && d.chance(0.06) { t.put(u, v, hole); }
            } }
        });
    });
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let idle = n.t.is_none();
    // ---- the vessel that feeds it beats, and the beat goes along it
    let beat = |late: f32| { let u = ((n.run - late) / BEAT).rem_euclid(1.0); if u < 0.30 { (u / 0.30 * std::f32::consts::PI).sin() } else { 0.0 } };
    for (i, v) in VEIN.iter().enumerate() { let g = 1.0 + 0.30 * beat(i as f32 * 0.055) * n.rate; p.grow[rig.bone(v) as usize] = Vec3::new(g, g, g); }
    // ---- the skull chews; what is in it wavers
    let jaw = rig.bone("jaw");
    p.turn(jaw, Vec3::X, -1.6 + 1.8 * stir(n.clock * 0.42, s ^ 3) + 0.8 * beat(0.2) * n.rate);
    p.lamp[0] = 0.62 + 0.16 * stir(n.clock * 2.3, s ^ 4) + 0.10 * stir(n.clock * 7.1, s ^ 5);
    p.lamp[1] = 0.50 + 0.10 * stir(n.clock * 1.4, s ^ 6);
    p.lamp[2] = 0.36 + 0.08 * stir(n.clock * 1.1, s ^ 7);
    p.lamp[3] = if stir(n.clock * 5.0, s ^ 8) > 0.88 { 0.35 } else { 0.9 };
    for (i, b) in ["spark0", "spark1", "spark2", "spark3"].into_iter().enumerate() {
        let b = rig.bone(b);
        let u = (n.clock * (0.23 + 0.05 * i as f32) + i as f32 * 0.37).rem_euclid(1.0);
        let k = i as u64 + (n.clock * (0.23 + 0.05 * i as f32) + i as f32 * 0.37).floor() as u64 * 7;
        p.slide(b, Vec3::new(stir(u * 2.2, s ^ k) * 0.25 * u, u * 1.35, -0.45 * u + stir(u * 1.7, s ^ k ^ 9) * 0.2 * u));
        p.grow[b as usize] = Vec3::splat((1.0 - u).max(GONE));
    }
    // ---- somebody's kettle; and a tap that has not been shut
    let boil = (stir(n.clock * 0.35, s ^ 11) - 0.1).max(0.0);
    let lid = rig.bone("lid");
    p.slide(lid, Vec3::Y * 0.010 * boil * (n.clock * 31.0).sin().abs());
    p.turn(lid, Vec3::X, boil * 7.0 * stir(n.clock * 12.0, s ^ 12));
    for (i, b) in ["drip0", "drip1", "drip2"].into_iter().enumerate() {
        let b = rig.bone(b);
        let u = (n.clock * 0.31 + i as f32 * 0.41 + stir(n.clock * 0.05, s ^ i as u64) * 0.3).rem_euclid(1.0) * 3.2;
        // it gathers, and falls, and is gone
        let fall = (u - 2.75).max(0.0);
        let y = -4.9 * fall * fall;
        p.slide(b, Vec3::Y * y.max(-0.62));
        p.grow[b as usize] = Vec3::splat(if y < -0.60 { GONE } else { (u / 2.75).clamp(0.05, 1.0) });
    }
    // ---- what only a score shows
    if !idle { return; }
    for b in ["batch", "fist.mask", "stream"] { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
    for (i, b) in PIG.iter().enumerate() {
        let (b, h) = (rig.bone(b), hour(i, 0));
        if h < 8 { p.heat(b, HOT[h] * (0.94 + 0.05 * stir(n.clock * 0.7, s ^ i as u64))); } else { p.slide(b, Vec3::NEG_Y * DEEP); }
        let k = (i + 5) % N;
        if i != 6 && (i > 6 || i < 3) { p.grow[rig.bone(SKIN[k]) as usize] = Vec3::splat(GONE); }
    }
    // ---- the wheel does not move for you: now and then the pawl takes up its slack
    let slack = (stir(n.run * 0.45, s ^ 21) - 0.45).max(0.0) * n.rate;
    p.turn(rig.bone("pawl"), Vec3::Y, -14.0 * slack);
    p.turn(rig.bone("wheel"), Vec3::Y, 0.9 * slack);
    // ---- but the figures do. They roll to a number, and stand at it for as long as you stand there
    let near = since(n.clocks.near, 0.7, 3.0);
    let you = mix(s ^ 0x4417) % 9000 + 1000;
    for (i, f) in FIG.iter().enumerate() {
        let d = (you / 10u64.pow(3 - i as u32) % 10) as f32;
        let rolls = (stir(n.clock * 0.13 + i as f32 * 0.2, s ^ 31) * 1.4).round() * 0.0 + (n.clock * 0.11 * (4 - i) as f32).floor();
        let slip = ((n.clock * 0.11 * (4 - i) as f32).fract() * 6.0).min(1.0);
        let idle = (rolls - 1.0 + slip) * -36.0;
        // (each a little after the one before it)
        let k = (near * 1.9 - 0.3 * i as f32).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let to = -36.0 * d;
        let idle = idle.rem_euclid(360.0) - 360.0;
        p.turn(rig.bone(f), Vec3::X, idle + (to - 360.0 - idle) * k);
    }
    // ---- and the fist: it drums, it listens; when somebody comes it stops, and points
    let arm = &rig.arms[rig.arm("fist")];
    let foot = rig.bones[arm.foot as usize].rest;
    let home = foot.transform_point3(arm.home.0);
    let mould = BACK + Vec3::Y * 0.03;
    let wait = stir(n.clock * 0.21, s ^ 41);
    let listens = ((wait - 0.25) * 4.0).clamp(0.0, 1.0);
    let at = home.lerp(mould + Vec3::Y * (0.05 + 0.03 * stir(n.clock * 0.6, s ^ 42)), listens) + Vec3::new(stir(n.clock * 0.3, s ^ 43), stir(n.clock * 0.37, s ^ 44), stir(n.clock * 0.33, s ^ 45)) * 0.04;
    let knock = { let u = (n.clock * 0.9).rem_euclid(5.0); if listens > 0.9 && u < 0.9 { (u / 0.45 * std::f32::consts::PI).sin().abs() } else { 0.0 } };
    let at = at - Vec3::Y * 0.14 * knock * n.rate;
    let way = foot.transform_vector3(arm.home.1);
    let eyes = n.eyes.unwrap_or(Vec3::new(1.0, 1.6, -6.0));
    let points = Vec3::new(3.50, 1.46, -2.55);
    p.reach[rig.arm("fist")] = Some(crate::rig::Reach { from: Spot::At(at), to: Spot::At(points), mix: near, arc: Vec3::ZERO, way: (Way::Dir(way.lerp(Vec3::NEG_Y, listens).normalize_or(way)), Way::Dir((eyes - points).normalize_or(Vec3::NEG_Z)), near), roll: 0.0, open: 0.0, shake: Vec3::ZERO });
    let mut c = REST;
    for i in 0..5 {
        for q in 0..2 { c[i][q] = c[i][q] + (FIST[i][q] - c[i][q]) * listens; c[i][q] = c[i][q] + (POINT[i][q] - c[i][q]) * near; }
        // four fingers, one after the other, and again
        let u = (n.clock * 1.3 - i as f32 * 0.10).rem_euclid(3.1);
        if i < 4 && u < 0.24 { c[i][0] -= 16.0 * (u / 0.24 * std::f32::consts::PI).sin() * (1.0 - listens) * (1.0 - near); }
    }
    Fingers::of(rig, "fist").lives(p, &c, n.clock, s ^ 51, 2.5);
}

/// Its parts by number.
struct Parts { wheel: Id, pawl: Id, skull: Id, jaw: Id, stream: Id, batch: Id, lot: Id, bar: Id, typ: Id, tap: Id, mop: Id, runner: Id, mask: Id, held: Id, mould: [Id; N], pig: [Id; N], roll: [Id; N], num: [Id; 11], fig: [Id; 4], hook: [Id; 4], lead: [Id; 3], skin: [Option<Id>; N] }
/// So far back does the hammer stand; and between two numbers.
const UP: f32 = 50.0;
const HALF: f32 = 21.0;
fn hides(s: &mut Score, b: Id, t: f32) { s.go(b, Dof::Size, t, 0.001, -1.0, Ease::Line); }
fn shows(s: &mut Score, b: Id, t: f32) { s.go(b, Dof::Size, t, 0.001, 0.0, Ease::Line); }
impl Parts {
    fn of(rig: &Rig) -> Parts {
        let b = |n: &str| rig.bone(n);
        Parts {
            wheel: b("wheel"), pawl: b("pawl"), skull: b("skull"), jaw: b("jaw"), stream: b("stream"), batch: b("batch"), lot: b("lot"), bar: b("bar"), typ: b("type"), tap: b("tap"), mop: b("mop"), runner: b("runner"), mask: b("mask"), held: b("fist.mask"),
            mould: MOULD.map(b), pig: PIG.map(b), roll: ROLL.map(b), num: std::array::from_fn(|i| b(NUM[i])), fig: FIG.map(b), hook: HOOK.map(b), lead: LEAD.map(b), skin: SKIN.map(|n| rig.has(n)),
        }
    }
    /// The pieces of what is being cast.
    fn pieces(&self, what: usize) -> Vec<Id> {
        match what { 0 => vec![self.bar], 1 => self.hook.into_iter().chain([self.runner]).collect(), 2 => vec![self.mask], _ => self.lead.to_vec() }
    }
    /// As everything stands when a job begins. (The turns of what falls out are said in the order in which they are to be done: round, and then on to the slope.)
    fn begin(&self, s: &mut Score, what: usize) {
        for (i, b) in self.pig.iter().enumerate() { let h = hour(i, 0); if h < 8 { s.set(*b, Dof::Heat, HOT[h] * 0.94); } else { s.set(*b, Dof::Y, -DEEP); } }
        for b in self.skin.iter().flatten().copied().chain([self.batch, self.held, self.stream]).chain(self.num) { s.set(b, Dof::Size, -1.0); }
        s.set(self.batch, Dof::RY, -60.0);
        s.set(self.batch, Dof::RX, 0.0);
        s.set(self.lot, Dof::RX, 180.0);
        for q in 0..4 { if q != what { for b in self.pieces(q) { s.set(b, Dof::Size, -1.0); } } }
        s.set(self.typ, Dof::RX, UP);
    }
    /// The four figures go to a number, each with a clack.
    fn counts(&self, s: &mut Score, t: f32, secs: f32, to: u32) {
        for (i, f) in self.fig.iter().enumerate() {
            let d = (to / 10u32.pow(3 - i as u32) % 10) as f32;
            let was = s.now(*f, Dof::RX, t);
            // (on, and never back)
            let mut v = -36.0 * d;
            while v > was + 1.0 { v -= 360.0; }
            while v < was - 361.0 { v += 360.0; }
            if (v - was).abs() > 1.0 { s.go(*f, Dof::RX, t + 0.02 * (3 - i) as f32, secs, v, Ease::Snap); }
        }
        s.sound(t, "arm.mill.figures", Spot::On(self.fig[1], Vec3::ZERO), 0.35, 1.0);
    }
    /// The hammer falls once. Says when it has struck.
    fn strikes(&self, s: &mut Score, t: f32, hard: f32) -> f32 {
        let q = s.go(self.typ, Dof::RX, t, 0.13, 0.0, Ease::In);
        let at = Spot::At(Vec3::from(LIES) + Vec3::new(0.0, 0.06, -0.03));
        s.sound(q, "arm.mill.stamp", at, 0.35 + 0.6 * hard, 1.25 - 0.35 * hard);
        s.fx(q, 0.10, if hard > 0.6 { Fx::Sparks } else { Fx::Dust }, at, [0.0, 0.7, -0.6], 0.3 + 0.7 * hard);
        if hard > 0.5 { s.cue(q, What::Jolt(0.14 * hard)); }
        s.go(self.typ, Dof::RX, q + 0.02, 0.10, HALF * 0.5, Ease::Out);
        q
    }
    fn rises(&self, s: &mut Score, t: f32, secs: f32, to: f32) { s.go(self.typ, Dof::RX, t, secs, to, Ease::Soft); }
    /// The lot is so far from where it lies on the slope: along the slope, for the hammer to find another place on it.
    fn shifts(&self, s: &mut Score, t: f32, secs: f32, by: Vec3) {
        let v = down_hill(by);
        for (d, v) in [(Dof::X, v.x), (Dof::Y, v.y), (Dof::Z, v.z)] { s.go(self.batch, d, t, secs, v, Ease::Snap); }
    }
}

/// What may happen at noon, and at eight.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Noon { Plain, Splash, Crack, Short, Shy }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Eight { Falls, Sticks(i32), Late, Rolls, Listens(i32) }

fn beat(t: f32) -> f32 {
    (t / BEAT - 0.02).ceil() * BEAT
}
/// So many of a kind, dealt to different steps out of those still free.
fn deal<T: Copy>(d: &mut Dice, free: &mut Vec<usize>, to: &mut [T; STEPS + 1], what: T, n: i32) {
    for _ in 0..n {
        if free.is_empty() { return; }
        let i = free.swap_remove(d.below(free.len()));
        to[i] = what;
    }
}
/// Whoever works at the slope: the hand and its fingers, how it goes about it, and where somebody stands who looks on.
struct Fist { h: Hand, f: Fingers, m: Hands, you: Option<Vec3> }

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let w = Parts::of(rig);
    let what = j.option.min(3) as usize;
    let cruel = j.cruel;
    let worn = s.dice.range(0.1, 0.6);
    let m = Hands::new(cruel, worn, s.dice.clone().range(1.0, 1.25) - 0.18 * cruel);
    w.begin(&mut s, what);
    let f = Fingers::of(rig, "fist");
    f.begin(&mut s, &REST);
    let mut a = Fist { h: s.hand(rig.arm("fist")), f, m, you: (j.at.length_squared() > 0.01).then_some(j.at) };
    // ---- what is going to happen at which of the eight
    let mut noon = [Noon::Plain; STEPS + 1];
    let mut free: Vec<usize> = (1..=STEPS).collect();
    let mut d = s.dice.fork("noon");
    for (q, n) in [(Noon::Splash, d.int(1, 2)), (Noon::Crack, d.chance(0.6) as i32), (Noon::Short, d.chance(0.55) as i32), (Noon::Shy, d.chance(0.7) as i32)] { deal(&mut d, &mut free, &mut noon, q, n); }
    let mut eight = [Eight::Falls; STEPS + 1];
    let mut free: Vec<usize> = (1..=STEPS).collect();
    let mut d = s.dice.fork("eight");
    for _ in 0..d.int(1, 3) { let k = d.int(2, 2 + (cruel * 3.0) as i32); deal(&mut d, &mut free, &mut eight, Eight::Sticks(k), 1); }
    for (q, n) in [(Eight::Late, d.chance(0.5) as i32), (Eight::Rolls, d.int(0, 2)), (Eight::Listens(d.int(1, 2)), d.chance(0.35 + 0.4 * (1.0 - cruel)) as i32)] { deal(&mut d, &mut free, &mut eight, q, n); }
    // in which of them the skin looks like something, where it is all white with steam, which of the ingots is given its numbers one by one
    let mut d = s.dice.fork("others");
    let faces: Vec<usize> = (1..=STEPS).filter(|n| if what == 2 { *n < 7 || d.chance(0.5) } else { d.chance(if (2..5).contains(n) { 0.42 } else { 0.10 }) }).collect();
    let white = d.int(1, STEPS as i32) as usize;
    let full = if what == 0 { d.int(1, 3) as usize } else { 0 };
    let hers = if j.much >= 1.0 { j.much as u32 % 10_000 } else { 1000 + (mix(j.seed ^ 0x417) % 8900) as u32 };
    let mut done = 0u32;
    let base = if cruel > 0.75 { 6.0 } else if cruel < 0.2 { 5.0 } else { *s.dice.pick(&[5.0, 5.0, 6.0]) };
    let mut t = BEAT;
    let mut clear = 0.0f32;
    let mut said = false;
    for n in 1..=STEPS {
        // ---- the pawl draws back, and moves it on by a finger
        t = beat(t);
        let go = s.dice.range(0.85, 1.15);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Notch(3), Ease::Soft]);
        s.go(w.pawl, Dof::RY, t - 0.60, 0.48, -13.0, Ease::Soft);
        s.go(w.pawl, Dof::RY, t, go, 0.0, e);
        s.go(w.wheel, Dof::RY, t, go, -30.0 * n as f32, e);
        for r in w.roll { s.go(r, Dof::RZ, t, go, 30.0 * 1.92 / 0.095 * n as f32, e); }
        s.sound(t, "arm.mill.step", Spot::on(w.wheel, [0.0, 0.5, 0.0]), 0.9, s.dice.clone().range(0.94, 1.06));
        s.sound(t + go, "arm.mill.latch", Spot::On(w.pawl, Vec3::ZERO), 0.5, 0.8);
        s.cue(t + 0.06, What::Jolt(0.06));
        let there = t + go;
        // everything on it is an hour colder
        for i in 0..N {
            let c = hour(i, n);
            if (1..8).contains(&c) { s.go(w.pig[i], Dof::Heat, there + if c == 4 { 1.3 } else { 0.0 }, BEAT * if c == 4 { 1.6 } else { 3.2 }, HOT[c] * if c == 4 { 0.62 } else { 0.94 }, Ease::Line); }
        }
        let filled = pours(&mut s, &w, there, n, noon[n]);
        // ---- the skin closes over it, and for a while it looks like something
        let i = finger_at(0, n);
        if let (true, Some(k)) = (faces.contains(&n), w.skin[(i + 5) % N]) {
            let q = filled + s.dice.range(0.5, 1.1);
            // (it comes up through the metal and lies on it; later it is all one crust)
            s.go(k, Dof::Y, q - 0.05, 0.02, -0.030, Ease::Line);
            shows(&mut s, k, q);
            s.go(k, Dof::Y, q + 0.02, 0.9, 0.0, Ease::Out);
            let stays = BEAT * s.dice.range(6.0, 9.0);
            s.go(k, Dof::Y, q + stays, 1.6, -0.035, Ease::In);
            hides(&mut s, k, q + stays + 1.6);
            if !said { let who = if s.dice.chance(0.5) { Watcher } else { Staff }; s.say(q + 1.2, who, "skin"); said = true; }
            s.sound(q + 0.3, "arm.mill.creak", Spot::On(k, Vec3::ZERO), 0.3, 1.3);
        }
        waters(&mut s, rig, &w, there, n, n == white);
        // ---- eleven: an empty one is wiped out
        let tm = there + s.dice.range(0.2, 0.8);
        s.go(w.mop, Dof::RX, tm, 0.45, 17.0, Ease::Soft);
        for q in 0..3 { s.go(w.mop, Dof::RY, tm + 0.45 + q as f32 * 0.32, 0.32, [9.0, -11.0, 0.0][q], Ease::Soft); }
        s.go(w.mop, Dof::RX, tm + 1.45, 0.6, 0.0, Ease::Soft);
        // ---- eight: over it goes, like a palm
        let i = finger_at(8, n);
        let turn = (there + 0.15).max(clear - 0.9);
        let side = s.dice.sign();
        let (long, e) = (s.dice.range(0.55, 0.95), *s.dice.pick(&[Ease::Oil, Ease::Hit, Ease::Soft]));
        let over = s.go(w.mould[i], Dof::RX, turn, long, 180.0 * side, e);
        s.sound(over, "arm.mill.clank", Spot::At(BACK), 0.5, 0.9);
        let falls = knocks(&mut s, &mut a, turn, over, eight[n]).max(clear + 0.05);
        a.h.t = a.h.t.max(falls - 0.1);
        // ---- it lets go
        s.go(w.pig[i], Dof::Y, falls, 0.001, -DEEP, Ease::Line);
        let out = falls_out(&mut s, &w, what, falls, eight[n] == Eight::Rolls, HOT[8] + 0.12);
        // (the mould comes up again on the way to nine)
        let up = out + 0.4;
        let on = s.dice.chance(0.5);
        s.go(w.mould[i], Dof::RX, up, 0.8, if on { 360.0 * side } else { 0.0 }, Ease::Soft);
        // ---- and what that is
        let lies = drawn(&mut s, &w, &mut a, out);
        done += [1, 4, 1, 3][what];
        clear = match what {
            0 if n == full => numbers(&mut s, &w, &mut a, lies, hers),
            0 => ingot(&mut s, &w, &mut a, lies, hers),
            1 => hooks(&mut s, &w, &mut a, lies, n, done - 4),
            2 => blank(&mut s, &w, &mut a, lies, n, done),
            _ => weights(&mut s, &w, &mut a, lies, n, done - 3),
        };
        if n == STEPS { s.deed(clear - 0.05, Deed::Serve(what as u8)); if s.dice.chance(0.5) { s.say(clear, Staff, "end"); } }
        // it has to have gone on to the slope before the next, and the pawl has to have drawn back
        t = (t + base * BEAT).max(clear - 1.6).max(filled + 0.4).max(up + 0.2);
    }
    // ---- it goes back to where it was
    a.f.makes(&mut s, a.h.t, 0.7, &REST, Ease::Soft);
    s.home(&mut a.h, 1.0);
    let end = a.h.t.max(clear + 0.7).max(t);
    w.counts(&mut s, end - 0.6, 0.5, 0);
    s.hum(0.0, end, "arm.on.mill.water", rig.at("rose"), 0.18, 0.9);
    s.end(end);
    s.done()
}

/// Noon. The skull nods, its jaw goes down, and it runs. Says when the mould is full.
fn pours(s: &mut Score, w: &Parts, there: f32, n: usize, how: Noon) -> f32 {
    let i = finger_at(0, n);
    let mould = Spot::on(w.mould[i], [0.0, 0.06, 0.0]);
    let tp = there + s.dice.range(0.10, 0.45) + if how == Noon::Shy { 0.9 } else { 0.0 };
    let long = s.dice.range(1.5, 2.3);
    if n == 1 || (n == 5 && s.dice.chance(0.4)) { s.say(tp + 0.4, Staff, "pour"); }
    if how == Noon::Shy {
        // it opens, and has to swallow first
        s.go(w.jaw, Dof::RX, there + 0.05, 0.25, -9.0, Ease::Soft);
        s.go(w.jaw, Dof::RX, there + 0.40, 0.30, 0.0, Ease::Hit);
        s.sound(there + 0.65, "arm.mill.swallow", Spot::On(w.jaw, Vec3::ZERO), 0.6, 0.8);
    }
    s.go(w.skull, Dof::RX, tp - 0.45, 0.65, -s.dice.clone().range(3.0, 5.5), Ease::Soft);
    s.go(w.jaw, Dof::RX, tp - 0.28, 0.40, -s.dice.clone().range(13.0, 18.0), Ease::Oil);
    let runs = |s: &mut Score, t: f32, long: f32| {
        s.go(w.stream, Dof::Y, t - 0.04, 0.01, 0.0, Ease::Line);
        s.go(w.stream, Dof::Size, t, 0.18, 0.0, Ease::In);
        // (what is still in the air falls after it)
        s.go(w.stream, Dof::Y, t + long - 0.16, 0.16, -0.42, Ease::Drop);
        s.go(w.stream, Dof::Size, t + long - 0.05, 0.05, -1.0, Ease::Line);
        s.fx(t + 0.02, long - 0.14, Fx::Pour, Spot::at([0.0, 1.11, 2.64]), [0.0, -1.0, -0.02], 0.8);
        s.hum_to(t, long, "arm.on.mill.pour", Spot::at([0.0, 1.0, 2.62]), [0.7, 0.8], [0.9, 1.15]);
    };
    s.go(w.pig[i], Dof::Heat, tp + 0.10, 0.02, 1.0, Ease::Line);
    let end = if how == Noon::Short {
        // it stops, and there is not enough in it; and again
        runs(s, tp, 0.8);
        s.go(w.pig[i], Dof::Y, tp + 0.16, 0.66, -DEEP * 0.55, Ease::Line);
        let q = tp + 0.8 + s.dice.range(0.4, 0.9);
        s.go(w.jaw, Dof::RX, tp + 0.9, 0.22, -7.0, Ease::Soft);
        s.go(w.jaw, Dof::RX, q - 0.18, 0.25, -17.0, Ease::Snap);
        runs(s, q, 0.9);
        s.go(w.pig[i], Dof::Y, q + 0.16, 0.76, 0.0, Ease::Line);
        q + 0.9
    } else {
        runs(s, tp, long);
        s.go(w.pig[i], Dof::Y, tp + 0.16, long - 0.10, 0.0, Ease::Line);
        tp + long
    };
    for (q, v) in [(0usize, 1.65), (1, 1.5)] { s.lamp(q, tp, 0.12, v); s.lamp(q, end, 1.6, 1.0); }
    s.fx(tp + 0.2, end - tp, Fx::Embers, mould, [0.0, 1.0, -0.1], 0.8);
    s.go(w.jaw, Dof::RX, end - 0.05, 0.35, 0.0, Ease::Hit);
    s.sound(end + 0.30, "arm.mill.clamp", Spot::On(w.jaw, Vec3::ZERO), 0.4, 0.7);
    s.go(w.skull, Dof::RX, end + 0.1, 0.8, 0.0, Ease::Soft);
    // the last drop, a good while after
    let drop = end + s.dice.range(0.5, 1.0);
    s.fx(drop, 0.05, Fx::Slag, Spot::at([0.0, 1.36, 2.56]), [0.0, -1.0, 0.0], 0.6);
    match how {
        Noon::Splash => {
            s.fx(tp + 0.25, 0.45, Fx::Slag, mould, [s.dice.clone().range(-0.5, 0.5), 1.0, -0.6], 2.2);
            s.sound(tp + 0.25, "arm.mill.spit", mould, 0.8, 1.0);
            s.cue(tp + 0.25, What::Dread(0.1));
        }
        Noon::Crack => {
            // it glows through, and what runs out of it runs over the finger
            let q = end + s.dice.range(0.2, 0.8);
            s.go(w.mould[i], Dof::Heat, q, 0.9, 0.62, Ease::In);
            s.go(w.mould[i], Dof::Heat, q + 1.6, 4.5, 0.0, Ease::Soft);
            s.sound(q, "arm.mill.crack", mould, 0.8, 0.9);
            s.fx(q, 2.2, Fx::Slag, Spot::on(w.mould[i], [0.2, -0.16, -0.2]), [0.1, -1.0, -0.4], 0.9);
            s.fx(q + 0.1, 1.6, Fx::Smoke, mould, [0.0, 1.0, 0.0], 0.8);
        }
        _ => {}
    }
    end
}
/// Four: water on it.
fn waters(s: &mut Score, rig: &Rig, w: &Parts, there: f32, n: usize, white: bool) {
    let t = there + s.dice.range(0.10, 0.60);
    let (long, much) = if white { (2.8, 2.4) } else { (s.dice.range(1.5, 2.1), 1.1) };
    for (at, v) in [(t - 0.35, 1.3), (t - 0.05, 0.0), (t + long - 0.2, -1.3), (t + long + 0.1, 0.0)] { s.spin(w.tap, Vec3::Z, at, 0.10, v); }
    s.fx(t, long, Fx::Water, rig.at("rose"), [0.0, -1.0, 0.0], 1.0);
    let on = Spot::on(w.mould[finger_at(4, n)], [0.0, 0.12, 0.0]);
    s.fx(t + 0.12, long + 0.7, Fx::Steam, on, [0.0, 1.0, 0.12], much);
    s.fx(t + 0.20, long * 0.7, Fx::Steam, on, [0.25, 0.8, -0.35], much * 0.7);
    if white {
        // (it shuts everything out, and what is heard then is only the fist)
        s.fx(t + 0.5, 3.4, Fx::Steam, Spot::at([-1.5, 0.7, -1.2]), [0.5, 0.5, -0.3], 2.2);
        s.sound(t + 0.3, "arm.mill.vent", on, 0.8, 0.8);
    }
    s.sound(t, "arm.mill.quench", on, 0.85, s.dice.clone().range(0.9, 1.1));
}
/// The back of a mould that has been turned over at eight.
const BACK: Vec3 = Vec3::new(TRAY[0], AXLE + 0.205, TRAY[2]);
/// The fist sees to it that it lets go. Says when it does.
fn knocks(s: &mut Score, a: &mut Fist, turn: f32, over: f32, how: Eight) -> f32 {
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    let back = Spot::At(BACK);
    s.point(h, Way::DOWN, 0.4);
    h.t = h.t.max(turn - 0.2);
    f.makes(s, h.t, 0.45, &FIST, Ease::Snap);
    s.to(h, back.off([0.0, 0.26, 0.0]), m.secsish(0.55), Ease::Soft);
    h.t = h.t.max(over + 0.05);
    let knock = |s: &mut Score, h: &mut Hand, k: i32, hard: f32| {
        for q in 0..k {
            s.to(h, back.off([0.0, 0.14 + 0.12 * hard, 0.0]), m.secsish(0.16 + 0.10 * hard), Ease::Out);
            s.to(h, back, 0.12, Ease::In);
            s.sound(h.t, "arm.mill.knock", back, 0.45 + 0.45 * hard, 1.0 + 0.04 * q as f32);
            s.fx(h.t, 0.10, Fx::Dust, back, [0.0, 0.6, -0.3], 0.5 * hard);
            s.cue(h.t, What::Jolt(0.05 * hard));
        }
    };
    match how {
        Eight::Falls => if s.dice.chance(0.55) { knock(s, h, 1, 0.6); h.t + 0.04 } else { over + s.dice.range(0.05, 0.25) },
        Eight::Rolls => { knock(s, h, 1, 0.9); h.t + 0.04 }
        Eight::Sticks(k) => {
            // it does not want to. Once, and listen; and then with all it has
            if s.dice.chance(0.6) { s.say(h.t + 0.8, Staff, "stuck"); }
            knock(s, h, 1, 0.35);
            s.to(h, back.off([0.0, 0.05, 0.0]), 0.3, Ease::Soft);
            s.wait(h, m.secsish(0.4 + 0.9 * m.cruel));
            for q in 0..k { knock(s, h, 1, 0.5 + 0.5 * (q + 1) as f32 / k as f32); if s.dice.chance(0.3) { s.wait(h, m.secsish(0.3)); } }
            h.t + 0.03
        }
        Eight::Late => {
            // nothing; it goes to look on the other side, and then it comes by itself
            knock(s, h, 2, 0.7);
            s.point(h, Way::dir([-0.55, -0.75, 0.30]), 0.3);
            s.to(h, back.off([0.42, 0.04, -0.24]), m.secsish(0.5), Ease::Stalk);
            let q = m.secsish(s.dice.range(0.5, 1.0));
            s.wait(h, q);
            let t = h.t;
            s.to(h, back.off([0.46, 0.34, -0.30]), 0.16, Ease::Out);
            s.point(h, Way::DOWN, 0.3);
            t
        }
        Eight::Listens(k) => {
            // it lays itself flat on it, as one does, and waits. And knocks as one knocks at a door
            f.makes(s, h.t, 0.4, &FLAT, Ease::Soft);
            s.point(h, Way::dir([-0.80, -0.42, 0.25]), 0.4);
            s.to(h, back.off([0.10, 0.06, -0.04]), m.secsish(0.5), Ease::Soft);
            s.wait(h, m.secsish(0.9 + 0.8 * m.cruel));
            f.makes(s, h.t, 0.3, &FIST, Ease::Soft);
            s.point(h, Way::DOWN, 0.3);
            s.to(h, back.off([0.0, 0.10, 0.0]), 0.4, Ease::Soft);
            knock(s, h, k + 1, 0.3);
            h.t += s.dice.range(0.3, 0.7);
            h.t
        }
    }
}

/// Whatever was in the mould is on the grid under it now: on its face, or, if it `rolls`, on its back. Says when it lies there.
fn falls_out(s: &mut Score, w: &Parts, what: usize, t: f32, rolls: bool, heat: f32) -> f32 {
    let b = w.batch;
    let from = Vec3::new(TRAY[0], AXLE - 0.02, TRAY[2]) - Vec3::from(LIES);
    let to = TRAY[1] + 0.066 - LIES[1];
    for (d, v) in [(Dof::X, from.x), (Dof::Y, from.y), (Dof::Z, from.z), (Dof::RY, -60.0), (Dof::RX, 0.0)] { s.go(b, d, t - 0.02, 0.01, v, Ease::Line); }
    for (d, v) in [(Dof::RX, 180.0), (Dof::RZ, 0.0)] { s.go(w.lot, d, t - 0.02, 0.01, v, Ease::Line); }
    for q in w.pieces(what) {
        for d in [Dof::X, Dof::Y, Dof::Z, Dof::RY, Dof::RX] { s.go(q, d, t - 0.02, 0.01, 0.0, Ease::Line); }
        s.go(q, Dof::Heat, t - 0.02, 0.01, if what == 3 { heat * 0.4 } else { heat }, Ease::Line);
        shows(s, q, t - 0.02);
    }
    if what == 0 { for q in w.num { hides(s, q, t - 0.02); s.go(q, Dof::Heat, t - 0.02, 0.01, heat, Ease::Line); } }
    shows(s, b, t);
    let at = Spot::On(b, Vec3::ZERO);
    let q = s.go(b, Dof::Y, t, 0.23, to, Ease::Drop);
    s.sound(q, "arm.mill.drop", at, 0.9, 0.8);
    s.cue(q, What::Jolt(0.12));
    s.fx(q, 0.25, Fx::Embers, at, [0.0, 1.0, -0.4], 1.4);
    s.fx(q, 0.20, Fx::Shards, at, [0.0, 0.8, -0.6], 0.8);
    s.fx(t, 0.3, Fx::Dust, at, [0.0, -1.0, 0.0], 0.7);
    if rolls {
        let v = s.go(b, Dof::Y, q, 0.24, to + 0.17, Ease::Out);
        s.go(w.lot, Dof::RX, q, 0.44, 360.0, Ease::Line);
        let v = s.go(b, Dof::Y, v, 0.20, to, Ease::Drop);
        s.sound(v, "arm.mill.drop", at, 0.7, 0.95);
        v + 0.05
    } else {
        let lean = s.dice.sign() * 4.0;
        let v = s.go(b, Dof::Y, q, 0.10, to + 0.03, Ease::Out);
        s.go(w.lot, Dof::RZ, q, 0.10, lean, Ease::Out);
        s.go(w.lot, Dof::RZ, v, 0.10, 0.0, Ease::Drop);
        s.go(b, Dof::Y, v, 0.10, to, Ease::Drop) + 0.02
    }
}
/// The hand hooks its fingers over the edge of it and draws it on to the slope. Says when it lies there.
fn drawn(s: &mut Score, w: &Parts, a: &mut Fist, t: f32) -> f32 {
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    let b = w.batch;
    let edge = Spot::on(b, [0.06, 0.12, -0.24]);
    f.makes(s, h.t, 0.35, &CUP, Ease::Snap);
    s.point(h, Way::dir([-0.45, -0.85, 0.15]), 0.35);
    s.to(h, edge.off([0.0, 0.16, -0.10]), m.secsish(0.40), Ease::Soft);
    h.t = h.t.max(t + 0.05);
    s.to(h, edge, m.secsish(0.18), Ease::Oil);
    s.sound(h.t, "arm.mill.clamp", edge, 0.4, 1.2);
    let long = m.secsish(s.dice.range(0.8, 1.1));
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Notch(3), Ease::Oil]);
    let t0 = h.t;
    for d in [Dof::X, Dof::Z, Dof::RY] { s.go(b, d, t0, long, 0.0, e); }
    // (up over the edge of the slope, and down on to it)
    s.go(b, Dof::Y, t0, long * 0.62, 0.19, Ease::Soft);
    s.go(b, Dof::RX, t0 + long * 0.60, long * 0.40, SLOPE, Ease::Soft);
    let end = s.go(b, Dof::Y, t0 + long * 0.70, long * 0.30, 0.0, Ease::Drop);
    s.hum(t0, long, "arm.on.mill.drag", edge, 0.5, 0.9);
    s.sound(end, "arm.mill.clank", edge, 0.6, 1.0);
    h.t = end;
    end
}
/// Over the lip of the slope, on to the rollers, and away to the hoist. Says when it has gone.
fn leaves(s: &mut Score, w: &Parts, t: f32, fast: f32) -> f32 {
    let b = w.batch;
    let by = Vec3::from(AWAY) - Vec3::from(LIES);
    s.go(b, Dof::X, t, 0.01, 0.0, Ease::Line);
    s.go(b, Dof::Z, t, 0.42, by.z, Ease::In);
    s.go(b, Dof::Y, t + 0.10, 0.32, by.y + 0.015, Ease::Drop);
    let q = s.go(b, Dof::RX, t + 0.22, 0.24, 0.0, Ease::Hit);
    let at = Spot::On(b, Vec3::ZERO);
    s.sound(q, "arm.mill.drop", at, 0.7, 1.1);
    let long = 1.35 / fast;
    s.hum(q, long, "arm.on.mill.belt", at, 0.35, 1.2);
    let end = s.go(b, Dof::X, q, long, 3.75 - LIES[0] - 0.1, Ease::Line);
    hides(s, b, end);
    end
}
/// It gives it a push from behind: the slope does the rest.
fn sent(s: &mut Score, w: &Parts, a: &mut Fist, fast: f32) -> f32 {
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    f.makes(s, h.t, 0.25, &FLAT, Ease::Snap);
    s.point(h, Way::dir([-0.55, -0.72, -0.42]), 0.3);
    s.to(h, Spot::on(w.batch, [0.24, 0.14, 0.20]), m.secsish(0.35), Ease::Soft);
    let end = leaves(s, w, h.t, fast);
    s.to(h, Spot::At(Vec3::from(LIES) + Vec3::new(0.24, 0.24, -0.06)), 0.30, Ease::Out);
    end
}

/// An ingot, and all its numbers at one blow.
fn ingot(s: &mut Score, w: &Parts, a: &mut Fist, there: f32, hers: u32) -> f32 {
    let b = w.batch;
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    f.makes(s, h.t, 0.3, &FIST, Ease::Snap);
    s.point(h, Way::dir([-0.62, -0.75, -0.10]), 0.3);
    s.to(h, Spot::on(b, [0.52, 0.20, 0.02]), m.secsish(0.3), Ease::Out);
    s.to(h, Spot::on(b, [0.44, 0.085, 0.0]), m.secsish(0.2), Ease::Soft);
    // (it falls on the beat, or on the half of it)
    let twice = s.dice.chance(0.25 + 0.2 * m.cruel);
    w.counts(s, there - 0.2, 0.3, hers);
    let t = h.t.max(there + 0.1);
    let t = (t / (BEAT * 0.5)).ceil() * BEAT * 0.5;
    let mut q = w.strikes(s, t, 1.0);
    for n in w.num { shows(s, n, q); }
    if twice {
        s.go(b, Dof::RY, q, 0.10, s.dice.clone().range(-3.0, 3.0), Ease::Out);
        q = w.strikes(s, q + 0.32, 0.7);
        s.go(b, Dof::RY, q, 0.10, 0.0, Ease::Out);
    }
    w.rises(s, q + 0.16, 0.5, UP);
    h.t = h.t.max(q + 0.2);
    if s.dice.chance(0.3 + 0.4 * (1.0 - m.cruel)) {
        // a palm over it, as one does with something that is finished
        f.makes(s, h.t, 0.3, &FLAT, Ease::Soft);
        s.point(h, Way::dir([-0.82, -0.55, -0.10]), 0.3);
        s.to(h, Spot::on(b, [0.22, 0.13, 0.03]), m.secsish(0.4), Ease::Soft);
        s.to(h, Spot::on(b, [0.05, 0.12, 0.0]), m.secsish(0.5), Ease::Soft);
    }
    sent(s, w, a, 1.0)
}
/// An ingot, and the numbers of all who are in it, one after the other, in the order in which they came. The third takes longer. Nobody has told it to.
fn numbers(s: &mut Score, w: &Parts, a: &mut Fist, there: f32, hers: u32) -> f32 {
    let b = w.batch;
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    s.say(there + 0.2, Staff, "numbers");
    f.makes(s, h.t, 0.3, &FLAT, Ease::Snap);
    s.point(h, Way::dir([-0.70, -0.66, -0.10]), 0.3);
    s.to(h, Spot::on(b, [0.54, 0.24, 0.02]), m.secsish(0.3), Ease::Out);
    s.to(h, Spot::on(b, [0.46, 0.13, 0.02]), m.secsish(0.3), Ease::Soft);
    let mut t = h.t.max(there + 0.3);
    let mut d = Dice::new(mix(hers as u64 ^ 0x3108));
    for i in 0..11usize {
        let third = i == 2;
        let (x, z) = place_of(i);
        // it moves on by a place, so that the hammer finds the next
        w.shifts(s, t, 0.16, Vec3::new(-x, 0.0, -z));
        w.counts(s, t, 0.24, if third { hers } else { NUMBERS[0][i] as u32 });
        let mut at = t + 0.30;
        if third {
            at += BEAT * (0.5 + (m.cruel * 2.4).round() * 0.5);
            s.cue(at - 0.3, What::Dread(0.4));
        }
        let mut q = w.strikes(s, at, if third { 0.75 } else { 0.30 });
        shows(s, w.num[i], q);
        if third && m.cruel > 0.45 { q = w.strikes(s, q + 0.42, 0.8); if m.cruel > 0.8 { q = w.strikes(s, q + 0.42, 0.9); } }
        w.rises(s, q + 0.13, 0.12, HALF);
        t = q + if third { 0.55 } else { 0.16 + d.range(0.0, 0.06) };
    }
    w.rises(s, t + 0.12, 0.5, UP);
    w.shifts(s, t, 0.3, Vec3::ZERO);
    w.counts(s, t + 0.3, 0.6, hers);
    // ---- and somebody reads them, with one finger, and stops at the third
    h.t = h.t.max(t + 0.3);
    f.makes(s, h.t, 0.35, &POINT, Ease::Soft);
    s.point(h, Way::dir([-0.42, -0.88, 0.08]), 0.35);
    let tip = |i: usize| { let (x, z) = place_of(i); Spot::on(b, [x + 0.09, 0.075 + 0.17, z - 0.03]) };
    s.to(h, tip(0).off([0.0, 0.06, 0.0]), m.secsish(0.45), Ease::Soft);
    s.to(h, tip(0), 0.12, Ease::Soft);
    s.to(h, tip(1), m.secsish(0.45), Ease::Soft);
    s.to(h, tip(2), m.secsish(0.5), Ease::Stalk);
    let who = if s.dice.chance(0.6) { Watcher } else { Staff };
    s.say(h.t + 0.2, who, "third");
    s.wait(h, m.secsish(0.9 + 1.0 * m.cruel));
    if m.cruel > 0.55 {
        for _ in 0..s.dice.int(2, 3) { s.to(h, tip(2).off([0.0, 0.06, 0.0]), 0.12, Ease::Out); s.to(h, tip(2), 0.08, Ease::Hit); s.sound(h.t, "arm.mill.tap", tip(2), 0.4, 1.3); }
        if let Some(e) = a.you { s.turns_to_you(&mut [&mut *h], e); }
    } else {
        // it lies there a little longer than it need
        f.makes(s, h.t, 0.5, &FLAT, Ease::Soft);
        s.point(h, Way::dir([-0.82, -0.55, 0.0]), 0.5);
        s.to(h, Spot::on(b, [0.06, 0.12, 0.05]), m.secsish(0.5), Ease::Soft);
        s.wait(h, 0.8);
    }
    sent(s, w, a, 0.8)
}

/// Four hooks: broken off one after the other, and away to the forge.
fn hooks(s: &mut Score, w: &Parts, a: &mut Fist, there: f32, n: usize, done: u32) -> f32 {
    let b = w.batch;
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    if n == 1 || s.dice.chance(0.12) { s.say(there + 0.3, Staff, "hook"); }
    let mut order = [0usize, 1, 2, 3];
    match s.dice.below(3) { 0 => {} 1 => order.reverse(), _ => s.dice.shuffle(&mut order) }
    // with the edge of the hand, or with a knuckle
    let edge = s.dice.chance(0.5);
    f.makes(s, h.t, 0.25, if edge { &FLAT } else { &FIST }, Ease::Snap);
    s.point(h, if edge { Way::dir([-0.72, -0.66, -0.20]) } else { Way::dir([-0.35, -0.92, 0.0]) }, 0.25);
    let mut t = there + 0.15;
    let mut end = t;
    for (q, i) in order.into_iter().enumerate() {
        let x = 0.30 - 0.20 * i as f32;
        let at = Spot::on(b, [x + if edge { 0.12 } else { 0.0 }, 0.10, 0.09]);
        h.t = h.t.max(t - 0.2);
        s.to(h, at.off([0.0, 0.16, 0.0]), m.secsish(0.20), Ease::Out);
        s.to(h, at, 0.09, Ease::In);
        let hit = h.t;
        s.sound(hit, "arm.mill.snap", at, 0.6, 1.1 + 0.07 * q as f32);
        s.fx(hit, 0.08, Fx::Shards, at, [0.0, 0.7, -0.5], 0.5);
        w.counts(s, hit, 0.2, done + q as u32 + 1);
        // it jumps, turns, and slides off by itself
        let turns = s.dice.range(-70.0, 70.0);
        let e = slides(s, w.hook[i], hit, Vec3::new(x, -0.02, 0.10), turns, false);
        end = f32::max(end, e);
        t = hit + s.dice.range(0.22, 0.5);
    }
    // what fed them goes back: it is taken up, and thrown over the rim
    f.makes(s, h.t, 0.25, &CUP, Ease::Snap);
    let at = Spot::on(b, [0.06, 0.12, 0.13]);
    s.to(h, at, m.secsish(0.3), Ease::Soft);
    let q = h.t;
    s.go(w.runner, Dof::Y, q, 0.3, 0.42, Ease::Out);
    s.go(w.runner, Dof::Z, q, 0.62, 0.95, Ease::Line);
    s.go(w.runner, Dof::RX, q, 0.62, 170.0, Ease::Line);
    s.go(w.runner, Dof::Y, q + 0.3, 0.32, -0.45, Ease::Drop);
    hides(s, w.runner, q + 0.62);
    s.sound(q + 0.62, "arm.mill.clank", Spot::At(Vec3::from(TRAY)), 0.5, 1.4);
    s.to(h, at.off([0.10, 0.30, 0.22]), 0.28, Ease::Out);
    let end = end.max(q + 0.65);
    hides(s, b, end + 0.01);
    end
}
/// One piece goes down the slope by itself, and away on the rollers: to the forge, or to the hoist. `at` is where it lay. Says when it has gone.
fn slides(s: &mut Score, b: Id, t: f32, at: Vec3, turns: f32, hoist: bool) -> f32 {
    let to = from_room(Vec3::from(AWAY) - Vec3::from(LIES) + Vec3::new(0.0, -0.02, 0.0));
    let long = s.dice.range(0.40, 0.55);
    s.go(b, Dof::Y, t, 0.09, 0.05, Ease::Out);
    s.go(b, Dof::RY, t, long, turns, Ease::Out);
    s.go(b, Dof::Y, t + 0.09, 0.09, 0.0, Ease::Drop);
    let q = s.go(b, Dof::Z, t + 0.10, long, to.z - at.z, Ease::In);
    s.go(b, Dof::Y, q - long * 0.4, long * 0.4, to.y - at.y, Ease::Drop);
    s.go(b, Dof::RX, q - 0.12, 0.16, -SLOPE, Ease::Hit);
    let spot = Spot::On(b, Vec3::ZERO);
    s.sound(q, "arm.mill.clink", spot, 0.5, s.dice.clone().range(0.85, 1.2));
    let far = if hoist { 3.65 } else { 1.02 } - LIES[0] - at.x;
    let e = s.go(b, Dof::X, q, far.abs() / 1.15, far, Ease::Line);
    hides(s, b, e);
    e
}

/// A face: it is turned up, the hollows of its eyes are cleaned with a finger; now and then one is held up for whoever stands there.
fn blank(s: &mut Score, w: &Parts, a: &mut Fist, there: f32, n: usize, done: u32) -> f32 {
    let b = w.batch;
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    let bad = n > 1 && s.dice.chance(0.16);
    if bad || n == 1 || s.dice.chance(0.15) { s.say(there + 0.4, Staff, "blank"); }
    // ---- over on its back, so that it looks up
    let up = s.now(w.lot, Dof::RX, there) > 300.0;
    let mut v = there + 0.1;
    if !up {
        f.makes(s, h.t, 0.25, &CUP, Ease::Snap);
        s.point(h, Way::dir([-0.60, -0.74, -0.10]), 0.3);
        s.to(h, Spot::on(b, [0.12, 0.14, 0.0]), m.secsish(0.35), Ease::Soft);
        let q = h.t;
        s.go(b, Dof::Y, q, 0.25, 0.22, Ease::Out);
        s.go(w.lot, Dof::RX, q + 0.08, 0.42, 360.0, Ease::Soft);
        v = s.go(b, Dof::Y, q + 0.32, 0.26, 0.0, Ease::Drop);
    }
    s.to(h, Spot::At(Vec3::from(LIES) + Vec3::new(0.34, 0.42, 0.06)), 0.4, Ease::Out);
    s.sound(v, "arm.mill.tap", Spot::On(b, Vec3::ZERO), 0.6, 0.7);
    h.t = h.t.max(v);
    w.counts(s, v, 0.3, done);
    if s.dice.chance(0.75) {
        // ---- a finger in each of the hollows, round once
        f.makes(s, h.t, 0.3, &POINT, Ease::Soft);
        s.point(h, Way::dir([-0.30, -0.93, 0.10]), 0.3);
        let first = s.dice.sign();
        for x in [first, -first] {
            let eye = Spot::on(b, [x * 0.078 + 0.07, 0.19, 0.01]);
            s.to(h, eye.off([0.0, 0.08, 0.0]), m.secsish(0.28), Ease::Soft);
            for q in 0..3 { let q = q as f32 * 2.1; s.to(h, eye.off([q.cos() * 0.018, 0.0, q.sin() * 0.018]), m.secsish(0.13), Ease::Soft); }
            s.fx(h.t - 0.1, 0.12, Fx::Dust, eye.off([-0.06, -0.14, 0.0]), [0.0, 0.6, -0.6], 0.4);
        }
        s.to(h, Spot::on(b, [0.14, 0.38, 0.0]), m.secsish(0.25), Ease::Out);
    }
    if n == 4 || a.you.is_some() && s.dice.chance(0.12 + 0.30 * m.cruel) {
        // ---- it is taken up and shown to you. It has nothing to look at you with
        f.makes(s, h.t, 0.3, &CUP, Ease::Soft);
        s.point(h, Way::dir([-0.62, -0.74, 0.05]), 0.3);
        s.to(h, Spot::on(b, [0.08, 0.13, 0.02]), m.secsish(0.3), Ease::Soft);
        let q = h.t;
        hides(s, b, q);
        shows(s, w.held, q);
        s.go(w.held, Dof::Heat, q - 0.01, 0.005, 0.17, Ease::Line);
        let at = Vec3::new(3.50, 1.52, -2.62);
        let e = a.you.unwrap_or(Vec3::new(1.2, 1.55, -6.0));
        // (the palm is behind it: the arm points up, and turns its hand round)
        s.over(h, Spot::At(at + Vec3::new(0.0, -0.20, 0.06)), m.secsish(0.8), Ease::Soft, [0.10, 0.10, 0.10]);
        let out = (e - at).normalize_or(Vec3::NEG_Z);
        s.point(h, Way::Dir((Vec3::Y - out * 0.10).normalize()), 0.5);
        s.roll(h, 180.0, 0.6, Ease::Soft);
        s.to(h, Spot::At(at), 0.6, Ease::Soft);
        let turn = s.dice.range(12.0, 24.0) * s.dice.sign();
        s.wait(h, m.secsish(0.5));
        s.roll(h, 180.0 + turn, 0.7, Ease::Soft);
        s.wait(h, m.secsish(0.9 + 0.8 * m.cruel));
        s.roll(h, 180.0 - turn * 0.6, 0.8, Ease::Soft);
        s.wait(h, m.secsish(0.9));
        s.roll(h, 0.0, 0.7, Ease::Soft);
        s.point(h, Way::dir([-0.62, -0.74, 0.05]), 0.7);
        s.over(h, Spot::At(Vec3::from(LIES) + Vec3::new(0.08, 0.13, -0.04)), m.secsish(0.9), Ease::Soft, [0.10, 0.10, -0.05]);
        hides(s, w.held, h.t);
        shows(s, b, h.t);
    }
    if !bad { return sent(s, w, a, 1.15); }
    // ---- an eye has run shut: it goes back, over the rim
    f.makes(s, h.t, 0.2, &CUP, Ease::Snap);
    s.point(h, Way::dir([-0.60, -0.74, -0.10]), 0.25);
    s.to(h, Spot::on(b, [0.10, 0.13, -0.06]), m.secsish(0.3), Ease::Soft);
    let q = h.t;
    s.go(b, Dof::Y, q, 0.30, 0.46, Ease::Out);
    s.go(b, Dof::Z, q, 0.62, 1.30, Ease::Line);
    s.go(b, Dof::RX, q, 0.62, 200.0, Ease::Line);
    let v = s.go(b, Dof::Y, q + 0.30, 0.32, -0.30, Ease::Drop);
    s.to(h, Spot::At(Vec3::from(LIES) + Vec3::new(0.24, 0.55, 0.30)), 0.30, Ease::Out);
    s.sound(v, "arm.mill.clank", Spot::At(Vec3::from(TRAY)), 0.8, 0.8);
    hides(s, b, v);
    v
}

/// Three weights. They roll of themselves; the hand stops the last with one finger, and thinks about it.
fn weights(s: &mut Score, w: &Parts, a: &mut Fist, there: f32, n: usize, done: u32) -> f32 {
    let b = w.batch;
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    if n == 1 || s.dice.chance(0.12) { s.say(there + 0.4, Staff, "weights"); }
    let mut order = [0usize, 1, 2];
    s.dice.shuffle(&mut order);
    f.makes(s, h.t, 0.3, &POINT, Ease::Soft);
    s.point(h, Way::dir([-0.35, -0.92, 0.08]), 0.3);
    let mut t = there + 0.2;
    let mut end = t;
    for (q, i) in order.into_iter().enumerate() {
        let x = 0.26 - 0.26 * i as f32;
        let at = Spot::on(b, [x + 0.07, 0.21, 0.0]);
        h.t = h.t.max(t - 0.2);
        s.to(h, at.off([0.0, 0.07, 0.0]), m.secsish(0.24), Ease::Soft);
        s.to(h, at, 0.08, Ease::Hit);
        s.sound(h.t, "arm.mill.tap", at, 0.35, 1.0 + 0.12 * q as f32);
        if q == 2 { s.wait(h, m.secsish(0.2 + 0.7 * m.cruel)); }
        let go = h.t + 0.05;
        w.counts(s, go, 0.2, done + q as u32 + 1);
        s.to(h, at.off([0.02, 0.12, 0.05]), 0.12, Ease::Out);
        // the slope has it: turned across, so that it rolls
        let turns = 90.0 * s.dice.sign();
        end = f32::max(end, slides(s, w.lead[i], go, Vec3::new(x, -0.005, 0.0), turns, true));
        t = go + s.dice.range(0.35, 0.8);
    }
    hides(s, b, end + 0.01);
    end
}
