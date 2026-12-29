//! The rolls. Five boxes in a row, thirty-two metres, from Tuesday to the fires: what he has made a bar goes in at the first and comes out of the fifth as thick as a door is not. Each is a head in profile, that
//! swallows whatever is laid before it, bites once inside, and lays it before the next. None of them is run by anybody. They have one shaft, and bite on the same beat; and what goes through them looks back.
//!
//! Which of the five it is, is said by `Spec::long`, 1 .. 5. How thick it lets out what goes through is said by [`lets_out`]. What is laid in lies with its middle at the height of `in`, and so it goes on.
//!
//! What it does (`Deed`): `roll`, `twice`: `Crush(1)`, while they are inside and nobody can see it; the fifth `Stamp`; `Pass(0)`; `iron` the same with nobody in it.

use super::foundry::lamp_on;
use super::tower_kit::*;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::stir;
use crate::kit::F;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::{Mat3, Quat};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MAKE: Make = Make {
    id: "stand",
    name: "the rolls",
    sort: Sort::Station,
    room: [6.4, 5.6, 5.8],
    options: &[
        Choice { id: "roll", name: "Once through", about: "From box to box, flatter each time.", takes: takes::CUBE | takes::LOAD },
        Choice { id: "twice", name: "There and back", about: "And once more. For whoever would not lie flat.", takes: takes::CUBE | takes::LOAD },
        Choice { id: "iron", name: "A hot one", about: "A bar of nobody. One sees by it how it is meant.", takes: takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [2.6, 24.0, -2.0, 10.5],
};
use Temper::*;
use Voice::{Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Victim, "first", Any, "It has taken hold. It doesn't hurry. It only doesn't stop."),
    l(Victim, "first", Talks, "I can see the big one from here. It strikes just as before. It has somebody else there now."),
    l(Victim, "first", Pleads, "Five. There are five. I'd have managed one."),
    l(Victim, "first", Proud, "I was told that I should be taller by this evening."),
    l(Victim, "first", Bargains, "Leave it at one. I'll lie flat. I'm lying flat already. Leave it at one."),
    l(Victim, "first", Fights, "I'll jam it! You'll see, I'll jam the whole row!"),
    l(Victim, "first", Warns, "You on the anvil back there: keep your arms in. It begins with whatever sticks out."),
    l(Victim, "first", Numb, "That's the last I'll see of that lamp."),
    l(Victim, "next", Any, "Another one. There's another one behind it. I can hear it."),
    l(Victim, "next", Talks, "It's a bit like being ironed. My mother did the sheets like that, two of them, one at each end."),
    l(Victim, "next", Pleads, "There isn't enough of me for another one."),
    l(Victim, "next", Proud, "One gets on. One can't say that one doesn't get on."),
    l(Victim, "next", Bargains, "You could post me, like this. You could just post me."),
    l(Victim, "next", Fights, "Is that as flat as you can do it?"),
    l(Victim, "next", Warns, "Count them. If they say it's four, it's five."),
    l(Victim, "next", Numb, "Thinner."),
    l(Victim, "last", Any, "That was the last one. That was five. Somebody say that that was five."),
    l(Victim, "last", Talks, "I can see the ceiling. All of it at once. I never noticed how much ceiling there is."),
    l(Victim, "last", Pleads, "Stand me up. Please, somebody stand me up. I'm not a floor."),
    l(Victim, "last", Proud, "I hope I shall be somewhere where one can see me."),
    l(Victim, "last", Bargains, "I'd make a good door. I wouldn't creak. I'd never let the draught in."),
    l(Victim, "last", Fights, "I'll rattle. Whatever you make of me, I'll rattle all night."),
    l(Victim, "last", Numb, "A number. Yes. That's me."),
    l(Victim, "back", Any, "Not back. No. It was finished. It was finished!"),
    l(Victim, "back", Numb, "Backwards, now."),
    l(Watcher, "next", Any, "From up here it looks like a train. One waves. Then one sees that it's looking at one."),
    l(Watcher, "last", Any, "We've got one of those in the hall. It's draughty, but it's company."),
];

/// The height at which the middle of everything goes through all five.
const LINE: f32 = 1.60;
/// So far to either side of the bite nobody can see what is inside.
const HIDES: f32 = 1.28;
/// How thick it lets go what comes out of the n-th, metres.
pub const THICK: [f32; 5] = [0.160, 0.110, 0.075, 0.050, 0.030];
/// Which of the five it is, from nought.
pub fn which(s: &Spec) -> usize {
    (s.long.round().clamp(1.0, 5.0) as usize) - 1
}
/// How thick what goes in is; and what comes out.
pub fn lets_in(s: &Spec) -> f32 {
    let n = which(s);
    if n == 0 { 0.30 } else { THICK[n - 1] }
}
pub fn lets_out(s: &Spec) -> f32 {
    THICK[which(s)]
}
/// How somebody lies who comes as a bar: with the face behind, looking back where they come from. And how, once they are flat: on their back, head last.
pub fn lies_long() -> Quat {
    Quat::from_rotation_y(FRAC_PI_2)
}
pub fn lies_flat() -> Quat {
    Quat::from_mat3(&Mat3::from_cols(Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y))
}
/// What lies on the rollers before and behind it: so high is their top.
fn bed(s: &Spec, behind: bool) -> f32 {
    LINE - if behind { lets_out(s) * 0.5 } else if which(s) == 0 { 0.2125 } else { lets_in(s) * 0.5 }
}

fn build(k: &mut Bench, s: &Spec) {
    let n = which(s);
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.25) } else { S::BONE };
    let bright = if black { S::STEEL } else { S::BRASS };
    let sinew = if black { S::SINEW_DARK } else { S::SINEW };
    idle::build(k);
    // ------------------------------------------------------------------ what it stands on; a pit under it for water and scale
    k.stand([0.0, 0.0, 0.2], [3.30, 0.26, 4.30], S::BLACK_IRON).band(F::Sides, 0.02, 0.11, S::HAZARD);
    k.block([0.0, 0.0, 0.2], [3.3, 4.6, 4.3]);
    // ------------------------------------------------------------------ two frames, one before and one behind what goes through: each like the bones of a pelvis, stood on end
    for (f, z) in [(0usize, -1.12f32), (1, 1.12)] {
        for o in [-1.0f32, 1.0] {
            // (of all ten in the row one has been lost, and is made of sleepers)
            if n == 2 && f == 0 && o > 0.0 {
                for i in 0..9 { k.cube_r([1.02 + 0.03 * ((i * 7) % 3) as f32, 0.26 + 0.20 + 0.40 * i as f32, z], [0.66, 0.36, 0.62], [0.0, 3.0 * ((i * 5) % 3) as f32 - 3.0, 0.0], if i % 4 == 1 { S::RUSTED } else { S::HIDE.soot(-0.5) }); }
                for x in [0.74f32, 1.32] { k.beam([x, 0.26, z - 0.34], [x, 3.95, z - 0.34], 0.08, 0.05, S::IRON); }
                continue;
            }
            k.hull([[o * 1.02 - 0.42, 0.24, z - 0.36], [o * 1.02 + 0.42, 0.24, z - 0.36], [o * 1.02 + 0.42, 0.24, z + 0.36], [o * 1.02 - 0.42, 0.24, z + 0.36], [o * 0.96 - 0.28, 1.30, z - 0.30], [o * 0.96 + 0.28, 1.30, z - 0.30], [o * 0.96 + 0.28, 1.30, z + 0.30], [o * 0.96 - 0.28, 1.30, z + 0.30]], S::BLACK_IRON);
            k.hull([[o * 0.96 - 0.28, 1.30, z - 0.30], [o * 0.96 + 0.28, 1.30, z - 0.30], [o * 0.96 + 0.28, 1.30, z + 0.30], [o * 0.96 - 0.28, 1.30, z + 0.30], [o * 1.04 - 0.34, 3.90, z - 0.33], [o * 1.04 + 0.34, 3.90, z - 0.33], [o * 1.04 + 0.34, 3.90, z + 0.33], [o * 1.04 - 0.34, 3.90, z + 0.33]], S::BLACK_IRON).panel(F::Front, 0.12);
        }
        k.hull([[-1.42, 3.88, z - 0.36], [1.42, 3.88, z - 0.36], [1.42, 3.88, z + 0.36], [-1.42, 3.88, z + 0.36], [-0.98, 4.66, z - 0.30], [0.98, 4.66, z - 0.30], [0.98, 4.66, z + 0.30], [-0.98, 4.66, z + 0.30]], S::BLACK_IRON).panel(F::Front, 0.12);
        // (over the iron it has grown together: a brow, a cheek, and down to the jaw)
        let e = z + if f == 0 { -0.40 } else { 0.40 };
        grown_soft(k, &[([-1.52, 1.00, e], 0.11), ([-1.60, 2.20, e], 0.17), ([-1.44, 3.60, e], 0.19), ([-0.70, 4.44, e], 0.20), ([0.40, 4.52, e], 0.17), ([1.20, 4.00, e], 0.15), ([1.46, 3.00, e], 0.12), ([1.40, 1.90, e], 0.07)], 2, 8, bone);
        if f == 0 { k.tendons([-1.30, 3.70, e - 0.04], [-1.52, 1.62, e], [-1.16, 1.42, e], 4, 0.030, sinew); k.tendons([1.18, 3.80, e - 0.04], [1.10, 2.10, e], [1.42, 2.20, e], 3, 0.024, sinew); }
    }
    k.cube([0.0, 4.30, 0.0], [1.90, 0.40, 1.70], S::PLATE_DARK).panel(F::Sides, 0.08);
    for z in [-0.72f32, 0.72] { k.beam([-1.02, 0.48, z], [1.02, 0.48, z], 0.24, 0.36, S::IRON); }
    // ------------------------------------------------------------------ four rolls, one over the other. One sees their ends, in the window of the frame, and that they turn: the two that bite, and the two that lean on those
    let gap = lets_out(s) * 0.5;
    let rolls = [("roll.0", LINE - gap - 0.60 - 0.52, 0.52f32, 1.0f32), ("roll.1", LINE - gap - 0.30, 0.30, -1.0), ("roll.2", LINE + gap + 0.30, 0.30, 1.0), ("roll.3", LINE + gap + 0.60 + 0.52, 0.52, -1.0)];
    for (i, (name, y, r, _)) in rolls.into_iter().enumerate() {
        k.part(name, [0.0, y, 0.0], |k| {
            k.tube([0.0, 0.0, -0.76], [0.0, 0.0, 0.76], r, 16, if i == 1 || i == 2 { S::BLADE } else { S::STEEL });
            k.tube([0.0, 0.0, -1.46], [0.0, 0.0, 1.46], r * 0.52, 12, S::STEEL);
            // (a cross at the end of it, as a key has)
            for a in [0.0f32, 90.0] { k.cube_r([0.0, 0.0, -1.50], [r * 0.86, r * 0.26, 0.12], [0.0, 0.0, a], S::IRON); }
            if i == 0 || i == 3 { for a in 0..6 { let (sn, c) = (a as f32 / 6.0 * TAU).sin_cos(); k.tube([sn * r * 0.40, c * r * 0.40, -1.47], [sn * r * 0.40, c * r * 0.40, -1.51], 0.035, 6, S::BRASS); } }
        });
        // the block in which it turns
        let h = if i == 0 || i == 3 { 0.46 } else { 0.24 };
        for z in [-1.12f32, 1.12] { k.cube([0.0, y, z], [1.24, h * 2.0, 0.40], if i % 2 == 0 { S::IRON } else { S::PLATE_DARK }).panel(F::Front, 0.06); k.tube([0.0, y, z - 0.22], [0.0, y, z + 0.22], r * 0.62, 12, bright); }
    }
    // ------------------------------------------------------------------ two screws, that set how close they stand; a wheel on each, and a dial like an eye that says how close
    for (i, x) in [-0.42f32, 0.42].into_iter().enumerate() {
        k.part(&format!("screw.{i}"), [x, 4.60, -1.12], |k| {
            let v: Vec<[f32; 2]> = (0..=14).map(|i| [if i % 2 == 0 { 0.115 } else { 0.135 }, -0.10 + 0.066 * i as f32]).collect();
            k.lathe([0.0; 3], [0.0, 1.0, 0.0], &v, 9, S::ROD);
            k.gear([0.0, 0.40, 0.0], [0.0, 1.0, 0.0], 0.40, 20, 0.05, 0.12, if i == 1 && n == 3 { S::RUSTED } else { bright });
            k.lathe([0.0, 0.84, 0.0], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.16, 0.05], [0.07, 0.10]], 8, S::IRON);
        });
    }
    k.dial("gauge", [-0.42, 4.24, -1.44], [0.0, 0.0, -1.0], 0.30);
    k.lathe([-0.42, 4.24, -1.42], [0.0, 0.0, -1.0], &[[0.36, 0.0], [0.42, 0.04], [0.40, 0.14], [0.33, 0.12]], 14, bone);
    k.cube_r([0.48, 4.24, -1.45], [0.46, 0.46, 0.03], [0.0, 0.0, -1.5], if black { S::PLATE_DARK } else { S::ENAMEL }).sign(F::Front, &format!("{}", n + 1), 2, if black { 0xB02418 } else { 0x241F1C });
    // ------------------------------------------------------------------ where it goes in, and where it goes out: two mouths, with lips that feel how thick it is. Between them nobody sees anything but a line of light
    for z in [-0.72f32, 0.72] {
        for (y, h) in [(LINE - 0.38, 0.40f32), (LINE + 0.38, 0.40)] { k.cube([0.0, y, z], [HIDES * 2.0, h, 0.10], S::SOOTED); }
        k.cube([0.0, LINE, z - 0.0], [HIDES * 2.0, 0.40, 0.05], S::SOOTED).draw(F::Front, |t, _| { let y = t.h / 2; for x in 2..t.w - 2 { if x % 7 != 0 { t.put(x, y, [255, 150, 46, 255]); } } });
    }
    for y in [LINE - 0.60, LINE + 0.60] { for o in [-1.0f32, 1.0] { k.cube([o * 0.99, y, 0.0], [0.62, 0.08, 1.46], S::SOOTED); } }
    for (i, o) in [-1.0f32, 1.0].into_iter().enumerate() {
        let x = o * (HIDES + 0.02);
        let open = (if i == 0 { lets_in(s).max(0.12) + if n == 0 { 0.20 } else { 0.10 } } else { lets_out(s) + 0.12 }) * 0.5;
        for (y, h) in [(LINE - open - 0.24, 0.48f32), (LINE + open + 0.28, 0.56)] { k.cube([x, y, 0.0], [0.16, h, 1.62], S::BLACK_IRON); }
        for z in [-0.70f32, 0.70] { k.cube([x, LINE, z], [0.16, open * 2.0 + 0.1, 0.24], S::BLACK_IRON); }
        k.cube([x - o * 0.12, LINE, 0.0], [0.03, open * 2.0, 1.20], S::BLACK_IRON.lit(0.1));
        k.part(["lip.in", "lip.out"][i], [x + o * 0.10, LINE + open + 0.10, 0.0], |k| {
            k.gut(&[(Vec3::new(0.0, -0.10, -0.74), 0.06), (Vec3::new(o * 0.10, 0.03, -0.40), 0.10), (Vec3::new(o * 0.12, 0.07, 0.0), 0.115), (Vec3::new(o * 0.10, 0.03, 0.40), 0.10), (Vec3::new(0.0, -0.10, 0.74), 0.06)], 8, bone);
            for j in 0..7 { let z = -0.54 + 0.18 * j as f32; k.gut(&[(Vec3::new(o * 0.10, 0.02, z), 0.040), (Vec3::new(o * 0.15, -0.06, z), 0.032), (Vec3::new(o * 0.13, -0.13 - 0.02 * (j % 2) as f32, z), 0.008)], 5, if j == 4 { S::BRASS } else { bone }); }
        });
        k.gut(&[(Vec3::new(x + o * 0.10, LINE - open - 0.04, -0.74), 0.07), (Vec3::new(x + o * 0.20, LINE - open - 0.12, -0.36), 0.10), (Vec3::new(x + o * 0.22, LINE - open - 0.14, 0.0), 0.11), (Vec3::new(x + o * 0.20, LINE - open - 0.12, 0.36), 0.10), (Vec3::new(x + o * 0.10, LINE - open - 0.04, 0.74), 0.07)], 8, bone);
    }
    k.part("glow.bite", [0.0, LINE, -0.66], |k| { k.cube([0.0; 3], [1.6, 0.06, 0.05], S::EMBER); k.lamp([0.0, 0.0, -0.9], [1.0, 0.50, 0.18], 3.4); });
    // ------------------------------------------------------------------ rollers before and behind, on two girders
    for (i, o) in [-1.0f32, 1.0].into_iter().enumerate() {
        let top = bed(s, i == 1);
        for z in [-0.66f32, 0.66] {
            k.ibeam([o * 1.45, top - 0.12, z], [o * 3.20, top - 0.12, z], 0.10, 0.22, S::IRON);
            for x in [1.62f32, 3.02] { k.beam([o * x, 0.0, z], [o * x, top - 0.22, z], 0.10, 0.10, S::BLACK_IRON); }
        }
        k.stand([o * 2.32, 0.0, 0.0], [1.70, 0.04, 1.62], S::IRON);
        for j in 0..5 { k.part(&format!("bed.{}", i * 5 + j), [o * (1.66 + 0.34 * j as f32), top - 0.085, 0.0], |k| k.roller([0.0, 0.0, -0.58], [0.0, 0.0, 0.58], 0.085, if (j + n) % 4 == 1 { S::RUSTED } else { S::STEEL })); }
    }
    // ------------------------------------------------------------------ behind it what drives it: two wheels in one another, a fly wheel, and the shaft that goes through all five
    k.stand([-0.10, 0.26, 1.98], [1.30, 2.70, 0.62], S::PLATE).panel(F::Sides, 0.10).vents(F::Back, [0.3, 0.3], [0.05, 0.4], [0.12, 0.0], [6, 1], crate::paint::VOID);
    k.part("fly", [1.02, 1.52, 2.20], |k| { k.gear([0.0; 3], [0.0, 0.0, 1.0], 1.12, 40, 0.06, 0.16, S::BLACK_IRON); for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.tube([a.sin() * 0.62, a.cos() * 0.62, -0.10], [a.sin() * 0.62, a.cos() * 0.62, 0.10], 0.17, 9, if i == 0 { S::WARNING } else { S::RUSTED }); } });
    k.tube([-3.20, 0.60, 2.30], [3.20, 0.60, 2.30], 0.075, 9, S::STEEL);
    for x in [-2.6f32, 2.6] { k.stand([x, 0.0, 2.30], [0.26, 0.50, 0.30], S::IRON); k.tube([x - 0.12, 0.60, 2.30], [x + 0.12, 0.60, 2.30], 0.13, 8, S::BLACK_IRON); }
    k.beam([1.02, 1.52, 1.60], [1.02, 1.52, 2.36], 0.16, 0.16, S::STEEL);
    // ------------------------------------------------------------------ water, that cools it, and steams; a hose to it over the brow
    for o in [-1.0f32, 1.0] { k.pipe(&[[o * 0.90, 4.50, 0.62], [o * 1.18, 4.52, 0.62], [o * 1.62, 4.30, 0.40], [o * 1.66, 2.60, 0.30], [o * 1.56, 2.36, 0.0]], 0.045, 6, S::COPPER_PIPE); k.cone([o * 1.56, 2.38, 0.0], [o * 1.53, 2.20, 0.0], 0.05, 0.11, 8, S::BRASS); }
    k.socket("air.steam", [1.45, LINE + 0.1, 0.1], [0.5, 0.8, -0.2]);
    k.socket("air.water", [-1.53, 2.20, 0.0], [0.0, -1.0, 0.0]);
    k.hose_still(&[[1.30, 4.52, -0.90], [1.76, 3.60, -1.30], [1.66, 2.20, -1.44], [1.30, 1.20, -1.52]], 0.050, S::HOSE);
    // ------------------------------------------------------------------ a hand on the brow, that feels every one that comes out; the last one has a die in it
    k.bare = true;
    let a = k.arm("feels", [0.86, 4.50, -0.30], [0.0, -90.0, 0.0], Size { upper: 1.52, fore: 1.50, heft: 0.115 }, if black { Look::Insect } else { Look::Bone }, if n == 4 { Tool::Stamp(0.20) } else { Tool::Tongs(0.26) });
    k.at_home(a, [0.10, 0.55, -1.15], [0.0, -0.95, -0.25]);
    k.bare = false;
    // ------------------------------------------------------------------ a bar of nobody, before and after
    let (hi, ho) = (lets_in(s), lets_out(s));
    let (wi, li) = if n == 0 { (0.30, 1.20) } else { (0.62 + 0.05 * n as f32, 1.62 + 0.03 * n as f32) };
    let (wo, lo) = (0.67 + 0.05 * n as f32, 1.65 + 0.03 * n as f32);
    k.part("billet", [0.0, LINE, 0.0], |k| { k.cube([0.0; 3], [li, hi, wi], S::RUSTED); });
    k.part("slab", [0.0, LINE, 0.0], |k| { k.cube([0.0; 3], [lo, ho, wo], S::RUSTED); });
    k.socket("in", [-3.2, LINE, 0.0], [1.0, 0.0, 0.0]);
    k.socket("out.0", [3.2, LINE, 0.0], [1.0, 0.0, 0.0]);
}

/// How far the rolls have turned at a beat: they go on in the time between two, and stand on it.
fn turned(b: f32) -> f32 {
    b.floor() + ease((b - b.floor()) / 0.72)
}
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64 ^ (which(sp) as u64) << 8, n.clock);
    idle::knows(rig, p, n, [[-1.4, 1.2, -2.4], [3.0, 3.4, -1.0]]);
    let b = beat(n);
    let q = turned(b) * 34.0;
    for (i, o) in [1.0f32, -1.0, 1.0, -1.0].into_iter().enumerate() { let r = if i == 0 || i == 3 { 0.30 / 0.52 } else { 1.0 }; p.turn(rig.bone(&format!("roll.{i}")), Vec3::Z, (o * q * r).rem_euclid(360.0)); }
    for i in 0..10 { p.turn(rig.bone(&format!("bed.{i}")), Vec3::NEG_Z, (q * 0.30 / 0.085).rem_euclid(360.0)); }
    p.turn(rig.bone("fly"), Vec3::NEG_Z, (b * 41.0).rem_euclid(360.0));
    // ---- the screws are never quite content: a hair in, a hair out, on every fourth
    let u = b - (b / 4.0).floor() * 4.0;
    let k = (b / 4.0).floor() as i32;
    let v = |k: i32| 26.0 * (crate::dice::at(k, 1, s) - 0.5);
    let set = v(k - 1) + (v(k) - v(k - 1)) * ease(u / 0.35);
    for i in 0..2 { p.turn(rig.bone(&format!("screw.{i}")), Vec3::Y, set * if i == 0 { 1.0 } else { -1.0 }); }
    p.turn(rig.bone("gauge"), Vec3::NEG_Z, 100.0 - 44.0 * which(sp) as f32 + 0.25 * set);
    // ---- it swallows, with nothing in its mouth
    let g = (b + 1.3 * which(sp) as f32).rem_euclid(8.0);
    p.turn(rig.bone("lip.in"), Vec3::Z, -7.0 * hump(g, 1.0, 0.7) - 1.5 * stir(c * 0.6, s ^ 3));
    p.turn(rig.bone("lip.out"), Vec3::Z, 7.0 * hump(g, 2.2, 0.7) + 1.5 * stir(c * 0.6, s ^ 4));
    p.lamp[lamp_on(rig, "glow.bite")] *= 0.35 + 0.10 * stir(c * 2.0, s ^ 5) + 0.25 * after(b - b.floor(), 0.6);
    if n.t.is_none() { for x in ["billet", "slab"] { p.grow[rig.bone(x) as usize] = Vec3::splat(GONE); } idle::acts(rig, sp, p, n, "stand", secs(16.0), &|q, i| act(q, rig, i)); }
}
/// It feels along the rollers, whether anything has been left lying there; it wipes its fingers; it waits.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let mut h = s.hand_at(rig.arm("feels"), 1.0);
    if i % 3 == 2 {
        s.point(&h, Way::Dir(Vec3::new(-0.9, -0.3, -0.2)), 0.6);
        s.to(&mut h, Spot::at([1.62, 3.10, -1.30]), 1.6, Ease::Soft);
        for _ in 0..2 { s.to(&mut h, Spot::at([1.62, 2.78, -1.30]), 0.5, Ease::Soft); s.to(&mut h, Spot::at([1.62, 3.10, -1.30]), 0.6, Ease::Soft); }
    } else {
        s.point(&h, Way::DOWN, 0.6);
        s.open(&h, 0.8, 0.4, Ease::Soft);
        s.to(&mut h, Spot::at([1.75, 1.90, -0.30]), 1.7, Ease::Soft);
        s.to(&mut h, Spot::at([2.95, 1.86, 0.20 - 0.4 * (i % 2) as f32]), 2.2, Ease::Oil);
        s.open(&h, 0.1, 0.3, Ease::Snap);
        s.sound(h.t + 0.2, "arm.mill.tap", Spot::at([2.95, 1.6, 0.0]), 0.3, 1.1);
        s.wait(&mut h, 0.6);
    }
    s.home(&mut h, 1.8);
    s.end(secs(16.0));
}

/// Where the middle of something is that goes through, and when: up to the lips, slowly through the bite, and out again.
struct Goes {
    bar: bool,
    turn: [Quat; 2],
    /// what does not go as it should: it is thrown back once by the two of them before they bite; it comes out askew, by so many degrees; it stands still for a beat, half out
    refuses: bool,
    askew: f32,
    halts: bool,
}
impl Goes {
    fn seat(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, x: f32, after: bool, e: Ease) -> f32 {
        self.lies(s, rig, t, long, x, after, 0.0, e)
    }
    /// The same, and not quite straight.
    #[allow(clippy::too_many_arguments)]
    fn lies(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, x: f32, after: bool, deg: f32, e: Ease) -> f32 {
        if self.bar { return s.seat(0, t, long, Spot::at([x, LINE, 0.0]), Quat::from_rotation_y(deg.to_radians()) * self.turn[after as usize], e); }
        let b = rig.bone(if after { "slab" } else { "billet" });
        if s.now(b, Dof::RY, t) != deg { s.go(b, Dof::RY, t, long, deg, e); }
        s.go(b, Dof::X, t, long, x, e)
    }
    /// Once through from the one side to the other (`way` 1: to +x), from the `t`-th second: nine beats up to it, three in it, and as many again. Says when it has been bitten, and when it is through.
    fn through(&self, s: &mut Score, rig: &Rig, sp: &Spec, t: f32, way: f32, first: bool) -> [f32; 2] {
        let (a, b, c, d) = (t + secs(9.0), t + secs(12.0), t + secs(15.0), t + secs(24.0));
        let flat = !first;
        if self.refuses && first {
            // (its edge comes against the two of them, and is thrown back; and at the second go they have it)
            let hits = t + (a - t) * (3.2 - 0.90) / (3.2 - 0.34);
            self.seat(s, rig, t, hits - t, -0.90 * way, flat, Ease::Line);
            self.seat(s, rig, hits, 0.28, -1.20 * way, flat, Ease::Out);
            let g = hits + 0.72;
            self.seat(s, rig, g, a - g, -0.34 * way, flat, Ease::In);
            s.sound(hits, "arm.mill.stall", Spot::at([-0.3 * way, LINE, 0.0]), 0.7, 0.8);
            s.fx(hits, 0.3, Fx::Sparks, Spot::at([-way * (HIDES + 0.05), LINE, -0.3]), [-way, 0.3, -0.4], 0.8);
            s.cue(hits, What::Jolt(0.18));
            if self.bar { s.cue(hits, What::Hurt(0.3)); s.fight(0, hits, 0.2, 0.7); s.fight(0, hits + 1.0, 0.6, 0.2); }
        } else {
            self.seat(s, rig, t, a - t, -0.34 * way, flat, Ease::Line);
        }
        self.seat(s, rig, a, b - a, 0.0, flat, Ease::Line);
        if first && !self.bar { let (x, y) = (rig.bone("billet"), rig.bone("slab")); s.go(x, Dof::Size, b, 0.01, -1.0, Ease::Line); s.go(y, Dof::Size, b, 0.01, 0.0, Ease::Line); }
        if first && self.bar { s.seat(0, b, 0.01, Spot::at([0.0, LINE, 0.0]), self.turn[1], Ease::Line); }
        self.seat(s, rig, b + 0.02, c - b - 0.02, 0.34 * way, true, Ease::Line);
        if first {
            // ---- out of the lips: askew, till a finger has put it straight; and it may stand still for a beat, when it is half out
            let x = |q: f32| (0.34 + (3.2 - 0.34) * (q - c) / (d - c)) * way;
            let straight = d - secs(8.0) + 1.80;
            self.lies(s, rig, c, straight - c, x(straight), true, self.askew, Ease::Line);
            let q = straight + 0.30;
            self.lies(s, rig, straight, 0.30, x(q), true, 0.0, Ease::Line);
            if self.halts {
                let stops = c + secs(5.4);
                self.seat(s, rig, q, stops - q, x(stops), true, Ease::Line);
                self.seat(s, rig, stops + secs(1.0), d - stops - secs(1.0), 3.2 * way, true, Ease::Line);
                s.sound(stops, "arm.mill.stall", Spot::at([way * 0.8, LINE, 0.0]), 0.6, 0.7);
                s.cue(stops, What::Jolt(0.10));
                s.sound(stops + secs(1.0), "arm.mill.rollers", Spot::at([way * 1.6, LINE, 0.0]), 0.5, 0.9);
            } else {
                self.seat(s, rig, q, d - q, 3.2 * way, true, Ease::Line);
            }
        } else {
            self.seat(s, rig, c, d - c, 3.2 * way, true, Ease::Line);
        }
        // ---- it takes hold of it; and bites, three times, on the beat
        let (near, far) = if way > 0.0 { ("lip.in", "lip.out") } else { ("lip.out", "lip.in") };
        for (n, q, o) in [(near, t + secs(5.0), way), (far, c + secs(0.6), -way)] { let l = rig.bone(n); s.go(l, Dof::RZ, q - 0.5, 0.5, 13.0 * o * if n == "lip.in" { -1.0 } else { 1.0 }, Ease::Soft); s.go(l, Dof::RZ, q, secs(5.0), 9.0 * o * if n == "lip.in" { -1.0 } else { 1.0 }, Ease::Line); s.go(l, Dof::RZ, q + secs(5.0), 0.3, 0.0, Ease::Snap); }
        let bite = lamp_on(rig, "glow.bite");
        s.hum(t + secs(6.0), secs(12.0), "arm.on.mill.bite", Spot::at([0.0, LINE, 0.0]), 0.45, 0.55 + 0.06 * which(sp) as f32);
        s.hum(t, secs(24.0), "arm.on.mill.rollers", Spot::at([0.0, LINE - 0.3, 0.0]), 0.45, 0.7);
        for i in 0..4 {
            let q = a + secs(1.0 + i as f32);
            s.sound(q, "arm.mill.roll", Spot::at([0.0, LINE, 0.0]), if i == 1 { 0.95 } else { 0.7 }, 0.9 - 0.03 * i as f32 + 0.05 * which(sp) as f32);
            s.lamp(bite, q - 0.05, 0.05, 3.2);
            s.lamp(bite, q, secs(0.8), 1.4);
            s.cue(q, What::Jolt(0.14));
            s.fx(q, 0.4, Fx::Sparks, Spot::at([way * (HIDES + 0.1), LINE, -0.3]), [way, 0.2, -0.4], 0.6);
            for k in 0..2 { let w = rig.bone(&format!("screw.{k}")); let v = s.now(w, Dof::RY, q); s.go(w, Dof::RY, q - 0.2, 0.2, v + if k == 0 { 24.0 } else { -24.0 }, Ease::Hit); }
        }
        for k in 0..2 { s.go(rig.bone(&format!("screw.{k}")), Dof::RY, c + secs(3.0), 1.2, 0.0, Ease::Soft); }
        s.lamp(bite, c + secs(1.0), 1.5, 1.0);
        s.fx(t + secs(4.0), secs(14.0), Fx::Water, Spot::at([-1.53, 2.2, 0.0]), [0.0, -1.0, 0.0], 0.6);
        s.fx(c - 0.5, secs(8.0), Fx::Steam, Spot::at([way * (HIDES + 0.3), LINE + 0.15, 0.0]), [way * 0.3, 1.0, 0.0], 0.9);
        s.sound(c, "arm.mill.hiss", Spot::at([way * 1.3, LINE, 0.0]), 0.4, 0.9);
        [b, d]
    }
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let n = which(sp);
    let some = j.has != 0 && j.option != 2;
    let (billet, slab) = (rig.bone("billet"), rig.bone("slab"));
    for (b, x) in [(billet, -3.2f32), (slab, 0.0)] { s.set(b, Dof::Size, if some || b == slab { -1.0 } else { 0.0 }); s.set(b, Dof::X, x); }
    // (behind the last a number is struck into them as they go by: there nothing may stand still)
    let goes = Goes {
        bar: some,
        turn: [if n == 0 { lies_long() } else { lies_flat() }, lies_flat()],
        refuses: s.dice.chance(0.40),
        askew: if s.dice.chance(0.65) { s.dice.sign() * s.dice.range(1.6, 3.6) } else { 0.0 },
        halts: n != 4 && s.dice.chance(0.35),
    };
    let hot = j.option == 2;
    for b in [billet, slab] { s.set(b, Dof::Heat, if hot { 0.74 - 0.08 * n as f32 } else { 0.0 }); }
    if some {
        s.block(0, j.tall * 0.5);
        s.seat(0, 0.0, 0.0, Spot::at([-3.2, LINE, 0.0]), goes.turn[0], Ease::Line);
        s.fight(0, 0.0, 0.1, if j.awake { 0.2 } else { 0.0 });
        s.sees(0, 0.0, Some(Spot::at([-9.0, 2.2, -1.0])));
        if j.awake { s.say(secs(3.0), Voice::Victim, ["first", "next", "next", "next", "last"][n]); }
        s.cue(secs(8.0), What::Dread(0.8));
    }
    let [bitten, out] = goes.through(&mut s, rig, sp, 0.0, 1.0, true);
    if some {
        // (how thick they will be from now on: for whoever keeps them)
        s.chamber(0, bitten, Spot::at([0.0, LINE, 0.0]), goes.turn[1], [0.45, 0.85, lets_out(sp) * 0.5]);
        s.rolls(0, -9.0, 0.0, 0.0);
        s.drives(0, bitten, 0.01, 1.0, Ease::Line);
    }
    s.cue(bitten, What::Hurt(0.8));
    s.deed(bitten + 0.03, Deed::Crush(1.0));
    let mut out = out;
    if j.option == 1 {
        // ---- stands there; and is wanted back, and once more
        if j.awake && some { s.say(out + 0.3, Voice::Victim, "back"); }
        let e = goes.back(&mut s, rig, sp, out + secs(1.0));
        out = goes.through(&mut s, rig, sp, e + secs(1.0), 1.0, false)[1];
    }
    feels(&mut s, rig, j, n, out, some);
    if some && n != 0 { s.say(secs(17.0), Voice::Watcher, if n == 4 { "last" } else { "next" }); }
    if !some { for b in [billet, slab] { s.go(b, Dof::Size, out, 0.01, -1.0, Ease::Line); } if hot { s.go(slab, Dof::Heat, out - secs(9.0), secs(9.0), 0.60 - 0.08 * n as f32, Ease::Line); } }
    s.deed(out, Deed::Pass(0));
    s.end(out + 0.05);
    s.done()
}
impl Goes {
    /// All the way back, faster, with the bite open.
    fn back(&self, s: &mut Score, rig: &Rig, sp: &Spec, t: f32) -> f32 {
        let e = self.seat(s, rig, t, secs(10.0), -3.2, true, Ease::Soft);
        s.hum(t, secs(10.0), "arm.on.mill.rollers", Spot::at([0.0, LINE - 0.3, 0.0]), 0.5, 1.0);
        for k in 0..2 { let w = rig.bone(&format!("screw.{k}")); s.go(w, Dof::RY, t - 0.4, 0.8, if k == 0 { -160.0 } else { 160.0 }, Ease::Soft); s.go(w, Dof::RY, e - 0.6, 0.8, 0.0, Ease::Soft); }
        s.sound(t - 0.4, "arm.mill.reverse", Spot::at([1.0, 1.5, 2.2]), 0.7, 0.8);
        let _ = sp;
        e
    }
}
/// What comes out is felt between two fingers, how thick it is; or, behind the last, a number is struck into it, on the beat.
fn feels(s: &mut Score, rig: &Rig, j: &Job, n: usize, out: f32, some: bool) {
    let mut h = s.hand_at(rig.arm("feels"), out - secs(if n == 4 { 9.0 } else { 8.0 }));
    let edge = LINE + THICK[n] * 0.5;
    if n == 4 {
        // (at their feet: the face is at the other end)
        let t = next(j, out - secs(6.0), 1.0, 0.0);
        let x = |t: f32| 0.34 + (3.2 - 0.34) * ((t - (out - secs(9.0))) / secs(9.0)).clamp(0.0, 1.0) + 0.50;
        s.point(&h, Way::DOWN, 0.8);
        s.to(&mut h, Spot::at([x(t) - 0.15, edge + 0.55, -0.05]), 1.6, Ease::Soft);
        h.t = h.t.max(t - 0.22);
        s.to(&mut h, Spot::at([x(t), edge + 0.004, -0.05]), 0.22, Ease::In);
        s.sound(t, "arm.mill.stamp", Spot::at([x(t), edge, 0.0]), 0.95, 0.9);
        s.cue(t, What::Jolt(0.15));
        s.fx(t, 0.2, Fx::Sparks, Spot::at([x(t), edge, 0.0]), [0.0, 0.6, -0.6], 0.7);
        if some { s.deed(t, Deed::Stamp); s.cue(t, What::Hurt(0.4)); }
        s.to(&mut h, Spot::at([x(t) + 0.1, edge + 0.50, -0.10]), 0.35, Ease::Out);
    } else {
        s.point(&h, Way::Dir(Vec3::new(0.0, -0.5, 0.9)), 0.8);
        s.open(&h, 0.5, 0.4, Ease::Soft);
        let at = Spot::at([2.15, LINE + 0.02, -0.52]);
        s.to(&mut h, at.off([0.0, 0.25, -0.35]), 1.6, Ease::Soft);
        s.to(&mut h, at, 0.5, Ease::Stalk);
        s.open(&h, 0.10 + THICK[n], 0.25, Ease::Soft);
        s.sound(h.t + 0.2, "arm.mill.index", at, 0.35, 1.0);
        s.wait(&mut h, 1.4);
        s.open(&h, 0.7, 0.2, Ease::Out);
        s.to(&mut h, at.off([0.0, 0.30, -0.35]), 0.5, Ease::Out);
    }
    s.home(&mut h, 1.2);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the one lets out is what the next expects; it is flatter each time; and all that is done to them is done while nobody sees them.
    #[test]
    fn each_of_the_five_lets_them_out_flatter_and_nobody_sees_how() {
        for n in 1..=5 {
            let sp = Spec { long: n as f32, ..Default::default() };
            assert!(lets_out(&sp) < lets_in(&sp));
            if n > 1 { assert_eq!(lets_in(&sp), lets_out(&Spec { long: n as f32 - 1.0, ..Default::default() })); }
            let rig = MAKE.bones(&sp);
            let s = score(&rig, &sp, &Job { seed: n as u64, has: 3, tall: 1.0, awake: true, ..Default::default() });
            let t = s.cues.iter().find(|c| matches!(c.what, What::Deed(Deed::Crush(_)))).expect("they are rolled").t;
            let p = rig.still();
            let f = rig.solve(&p, &[]);
            for u in [t - 0.6, t, t + 0.6] { let h = &s.held(&rig, &p, &f, &[], u)[0]; assert!(h.seat.translation.x.abs() + 0.88 < HIDES, "{n}: one sees them at {u}: {}", h.seat.translation.x); }
            assert!((2.0 * s.in_the_end(0).expect("it says how thick").now.min_element() - lets_out(&sp)).abs() < 1e-4);
        }
    }
}
