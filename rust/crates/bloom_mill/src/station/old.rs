//! The old lady. At the end of the hall, under the Knife Edge and over the three doors of fire, stands the furnace that was there before the house: twenty-eight metres of her are in the hall, and as much again goes up
//! through the roof, where she wears a hat (`hat.rs`). She has four eyes, and fire behind them; two tusks, along which iron runs when she is tapped; between them a mouth, and that is white then; and at the brow a
//! slot, in which whoever has been round three times is posted, in a cup, with their face to the hall. In her jacket there is a stair, warm to the hand. She has been burning since before anybody who works here.
//! (-49, against the wall; run by a head, `neck.0`: her companion, who sits in a niche beside her foot, reads to her, and says when one has to turn round.)
//!
//! `in`, `out.0`: the shelf before the slot: the cup comes there and goes on from there; `out.1`: below, the slag. `tusk.a`, `tusk.b`: where the iron leaves her, and which way.
//!
//! What it does (`Deed`): `slot`: `Melt(1)`, `Frame(0)`: the cup, empty; `tap`: `Serve(1)` as it begins to run, `Serve(2)` when it has been stopped; `blast`: `Serve(3)`.

use super::foundry::{lamp_on, Stream};
use super::tower_kit::*;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "old",
    name: "the old lady",
    sort: Sort::Station,
    room: [9.6, 9.6, 28.0],
    options: &[
        Choice { id: "slot", name: "By the slot", about: "A cup stops there, tips, and goes on empty.", takes: takes::HEAD },
        Choice { id: "tap", name: "Tap", about: "The iron is let out. Everybody turns their back, for forty beats.", takes: takes::NOTHING },
        Choice { id: "blast", name: "Full wind", about: "All four eyes open. One sees it from the street.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [7.0, 18.0, -2.0, 24.0],
};
use Temper::*;
use Voice::{Head, Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Victim, "slot", Any, "That was my coat, down there. That was my coat, with somebody in it."),
    l(Victim, "slot", Talks, "They held a lamp up. Somebody had me by the shoe. I saw it. I saw the shoe."),
    l(Victim, "slot", Pleads, "Not yet. I've only just seen where I am."),
    l(Victim, "slot", Proud, "I should like to have been asked which way round."),
    l(Victim, "slot", Fights, "I can still see all of you! I'm still looking at every one of you!"),
    l(Victim, "slot", Bargains, "Once more round. I know the way now. I'm no trouble, once more round."),
    l(Victim, "slot", Warns, "You behind me: don't look down at the corner. Look at the ceiling. It's a nice ceiling."),
    l(Victim, "slot", Numb, "Warm. It's warm behind me."),
    l(Head, "fed", Any, "There. She's had something."),
    l(Head, "fed", Fond, "One at a time, dear. There. That one had such a lot to say."),
    l(Head, "fed", Exact, "Four grammes of copper, that is. It all counts."),
    l(Head, "fed", Sour, "And in an hour she'll want another."),
    l(Head, "fed", Soft, "I don't look up at that. I turn the page when it goes."),
    l(Head, "turn", Any, "Turn round, please. Everybody. She's going to be tapped."),
    l(Head, "turn", Exact, "Forty beats. Faces to the street, if you please."),
    l(Head, "turn", Fond, "Turn round, my dears. One doesn't look at an old lady when she's being helped."),
    l(Head, "turn", Sour, "Backs. I want to see backs."),
    l(Head, "turn", Soft, "Turn round. It isn't that it's a secret. It's that one goes on seeing it."),
    l(Head, "turn", Keen, "Turn round, turn round! It'll be as bright as Sunday!"),
    l(Head, "back", Any, "You may look again. She's done."),
    l(Head, "back", Exact, "Both shut. Eleven tons. You may turn round."),
    l(Head, "back", Fond, "There we are. She feels so much better. You can tell by the eyes."),
    l(Head, "back", Sour, "Well? What are you staring at? Back to work."),
    l(Head, "back", Soft, "It's over. If you still see it when you shut your eyes, that goes. It mostly goes."),
    l(Head, "blast", Any, "Now she's awake."),
    l(Head, "blast", Fond, "Look at her. Look at her. Not a day over a hundred."),
    l(Head, "blast", Exact, "All four, full on. They'll see that in the town, and shut their windows."),
    l(Head, "blast", Keen, "Louder! They can't hear you across the river!"),
    l(Head, "blast", Soft, "I had got her to sleep. I had just got her to sleep."),
    l(Watcher, "tap", Any, "I looked, once. I still have it here, on the left, when I shut my eyes."),
    l(Watcher, "tap", Talks, "They all turn round. Even the ones on the hooks. You'd think there was a dead man being carried past."),
    l(Watcher, "blast", Any, "The washing on our roof is brown again tomorrow, then."),
];

/// Where the slot is: the shelf before it, on which the cup stands; and how high the neck of whoever is in it ends.
const SLOT: P3 = [0.0, 10.6, -5.0];
/// Four eyes: at what angle from the front, how high, how large.
const EYES: [(f32, f32, f32); 4] = [(-21.0, 6.05, 0.62), (22.0, 6.30, 0.70), (-60.0, 6.85, 0.52), (59.0, 6.60, 0.46)];
/// The two tusks: from where the iron leaves her to where it falls.
const TUSKS: [[P3; 2]; 2] = [[[1.2, 2.6, -4.9], [1.6, 1.8, -7.7]], [[-1.2, 2.6, -4.9], [-1.6, 1.8, -7.7]]];
/// How far out her masonry stands at which height.
const LINE: [[f32; 2]; 9] = [[4.34, 0.0], [4.34, 0.7], [4.10, 4.4], [4.02, 8.2], [4.28, 11.6], [4.12, 15.6], [3.92, 20.0], [4.00, 24.0], [4.30, 27.2]];
/// So many sides she has.
const SIDES: usize = 16;
fn out(y: f32) -> f32 {
    let i = LINE.windows(2).position(|w| y <= w[1][1]).unwrap_or(LINE.len() - 2);
    let (a, b) = (LINE[i], LINE[i + 1]);
    a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0)
}
/// Something at such an angle from the front (to her left, +x, is more), so far out and so high.
fn at(deg: f32, r: f32, y: f32) -> P3 {
    let (s, c) = deg.to_radians().sin_cos();
    [s * r, y, -c * r]
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.25) } else { S::BONE };
    let bright = if black { S::STEEL } else { S::BRASS };
    let brick = if black { S::SOOTED } else { S::FIREBRICK };
    idle::build(k);
    jacket(k, s, brick);
    // ------------------------------------------------------------------ the wind for the eyes: a pipe as thick as somebody round her waist, held up by what looks like fingers
    let v: Vec<(P3, f32)> = (0..=16).map(|i| (at(-118.0 + i as f32 * 236.0 / 16.0, out(8.7) + 0.40, 8.7), 0.36)).collect();
    grown(k, &v, 10, if black { S::PLATE_DARK } else { S::PLATE });
    for i in 0..8 { let deg = -105.0 + 30.0 * i as f32; let r = out(8.7); grown(k, &[(at(deg, r - 0.10, 9.62), 0.10), (at(deg, r + 0.46, 9.36), 0.085), (at(deg, r + 0.88, 8.80), 0.065), (at(deg, r + 0.62, 8.26), 0.040)], 6, bone); }
    for deg in [-90.0f32, -45.0, 0.0, 45.0, 90.0] { let a = Vec3::from(at(deg, out(8.7) + 0.40, 8.7)); let d = Vec3::from(at(deg + 90.0, 1.0, 0.0)); k.flange(a.into(), d.into(), 0.36, 10, S::IRON); }
    for (i, (deg, y, r)) in EYES.into_iter().enumerate() { eye(k, s, i, deg, y, r, bone); }
    slot(k, s, bone, bright);
    mouth(k, bone);
    companion(k, s, bone, bright);
    // ------------------------------------------------------------------ two arms, one to either side of her foot: a long bar, and a cannon that shoots clay
    let look = if black { Look::Insect } else { Look::Bone };
    k.stand([2.72, 0.0, -4.92], [0.90, 0.62, 0.90], S::BLACK_IRON).band(F::Sides, 0.03, 0.10, S::HAZARD);
    let a = k.arm("bar", [2.72, 0.62, -4.92], [0.0, 0.0, 0.0], Size { upper: 1.82, fore: 1.80, heft: 0.155 }, look, Tool::Needle(1.25));
    k.at_home(a, [0.85, 1.75, -0.35], [0.05, 0.55, -0.85]);
    k.stand([-2.45, 0.0, -5.50], [0.80, 0.50, 0.80], S::BLACK_IRON);
    let b = k.arm("clay", [-2.45, 0.50, -5.50], [0.0, 0.0, 0.0], Size { upper: 2.12, fore: 2.06, heft: 0.170 }, Look::Mill, Tool::Jet(0.42));
    k.at_home(b, [-0.95, 1.25, -0.30], [-0.15, -0.55, -0.85]);
    // ------------------------------------------------------------------ the cup, for as long as somebody is in it
    let cup = k.bone("old.cup", SLOT);
    k.on(cup, |k| super::cup::cup(k, s, "old."));
    k.socket("in", SLOT, [0.0, 0.0, 1.0]);
    k.socket("out.0", SLOT, [-1.0, 0.0, 0.0]);
    k.socket("out.1", [0.0, -1.4, 0.0], [0.0, -1.0, 0.0]);
}

/// Her jacket: rings of brick, a corset of iron round it, pipes with water in them, the windows of the stair, and cracks.
fn jacket(k: &mut Bench, s: &Spec, brick: crate::paint::Stuff) {
    let black = s.house == 1;
    let step = 360.0 / SIDES as f32;
    // (the corners stand a little further out than the middle of the sides)
    let r = |y: f32| out(y) / (step * 0.5).to_radians().cos();
    for w in LINE.windows(2) {
        let (y0, y1) = (w[0][1], w[1][1]);
        for i in 0..SIDES {
            let (a, b) = ((i as f32 - 0.5) * step, (i as f32 + 0.5) * step);
            // (nobody has ever seen her from behind)
            if (a + b).abs() * 0.5 > 122.0 && (a + b).abs() * 0.5 < 238.0 && y0 > 0.5 { continue; }
            let mid = Vec3::from(at((a + b) * 0.5, 1.0, 0.0));
            let c = [at(b, r(y1), y1), at(b, r(y0), y0), at(a, r(y0), y0), at(a, r(y1), y1)].map(Vec3::from);
            k.quad(c, Some(mid), if y0 < 0.5 { S::BLACK_IRON } else if y0 > 19.0 && !black { S::FIREBRICK.soot(-0.9) } else { brick });
        }
    }
    // ---- hoops; the lowest is a girder; one of them has burst, and has been drawn together with a screw
    for (n, y) in [0.72f32, 4.40, 7.70, 11.60, 15.60, 20.00, 24.00, 27.00].into_iter().enumerate() {
        let (h, o) = if n == 0 { (0.44, 0.16) } else if n == 7 { (0.60, 0.22) } else { (0.30, 0.09) };
        for i in 0..SIDES {
            let (a, b) = ((i as f32 - 0.5) * step, (i as f32 + 0.5) * step);
            if ((a + b) * 0.5 - 180.0).abs() < 58.0 { continue; }
            if n == 3 && i == 1 { continue; }
            k.beam(at(a, r(y) + o * 0.5, y), at(b, r(y) + o * 0.5, y), o, h, if n == 3 { S::RUSTED } else { S::BLACK_IRON });
            if n > 0 && i % 2 == 0 { let q = at(a, r(y) + o + 0.02, y); k.cube_r(q, [0.16, h * 1.25, 0.12], [0.0, -a, 0.0], S::IRON); }
        }
        if n == 3 {
            let (a, b) = (at(0.5 * step, r(y) + 0.12, y), at(1.5 * step, r(y) + 0.12, y));
            for q in [a, b] { k.cube_r(q, [0.20, 0.44, 0.24], [0.0, -step, 0.0], S::IRON); }
            for d in [-0.10f32, 0.10] { k.tube([a[0], a[1] + d, a[2] - 0.06], [b[0], b[1] + d, b[2] - 0.06], 0.035, 6, S::STEEL); }
        }
    }
    // ---- ribs of iron over the hoops, from her foot up; between them pipes
    for deg in [-101.25f32, -78.75, -33.75, 33.75, 78.75, 101.25] {
        for w in [(0.9f32, 4.4f32), (4.4, 7.7), (11.6, 15.6), (15.6, 20.0), (20.0, 24.0), (24.0, 27.0)] { k.beam(at(deg, r(w.0) + 0.10, w.0), at(deg, r(w.1) + 0.10, w.1), 0.24, 0.16, S::BLACK_IRON); }
    }
    for (i, deg) in [-90.0f32, -56.25, -45.0, 11.25, 45.0, 56.25, 90.0].into_iter().enumerate() {
        let v: Vec<P3> = [9.9f32, 11.6, 15.6, 20.0, 24.0, 26.8].iter().map(|y| at(deg + 2.0 * (i % 3) as f32, r(*y) + 0.20, *y)).collect();
        k.pipe(&v, 0.075, 6, if i % 3 == 1 { S::COPPER_PIPE } else { S::IRON });
    }
    // ---- the stair goes round inside: one sees it by its windows; there is a door, and a step before it, and a lamp over that
    for i in 0..11 {
        let (deg, y) = (96.0 - 21.0 * i as f32, 11.0 + 1.42 * i as f32);
        let q = at(deg, r(y) * (step * 0.5).to_radians().cos() + 0.02, y);
        if (deg.rem_euclid(step) - step * 0.5).abs() < 2.5 { continue; }
        let near = (deg / step).round() * step;
        k.turned([q[0], y, q[2]], [0.0, -near, 0.0], |k| {
            k.cube([q[0], y, q[2]], [0.34, 0.74, 0.10], S::BLACK_IRON);
            k.cube([q[0], y, q[2] - 0.04], [0.18, 0.54, 0.05], S::LAMP_AMBER.lit(if i % 4 == 2 { 0.25 } else { 0.85 }));
        });
    }
    k.turned([0.0; 3], [0.0, -90.0, 0.0], |k| {
        let r = out(1.4);
        k.cube([0.0, 1.42, -r - 0.04], [1.10, 2.16, 0.16], S::BLACK_IRON);
        k.cube([0.0, 1.38, -r - 0.10], [0.82, 1.92, 0.10], S::ENAMEL_GREEN).panel(F::Front, 0.10);
        k.cube([0.30, 1.36, -r - 0.17], [0.05, 0.16, 0.05], S::BRASS);
        k.stand([0.0, 0.0, -r - 0.35], [1.20, 0.34, 0.60], S::TREAD);
        k.part("glow.door", [0.0, 2.72, -r - 0.10], |k| k.cage_lamp([0.0; 3], [0.0, -0.3, -1.0], 0.075, S::LAMP_AMBER, [1.0, 0.70, 0.36], 2.6));
    });
    k.socket("air.steam", at(58.0, r(15.6) + 0.35, 15.6), [0.8, 0.5, -0.4]);
    k.socket("air.embers", at(-9.0, r(13.0) + 0.1, 13.0), [0.0, 0.7, -1.0]);
    // ---- where the heat has got through: seams that open and shut as she breathes
    k.part("cracks", [0.0; 3], |k| {
        for (deg, y0, n) in [(-9.0f32, 12.4f32, 6usize), (28.0, 9.9, 4), (-40.0, 2.2, 5), (47.0, 16.4, 6), (-70.0, 12.6, 5), (6.0, 21.0, 5), (68.0, 2.0, 4)] {
            let mut p = at(deg, r(y0) * 0.985 + 0.03, y0);
            let mut deg = deg;
            for i in 0..n {
                let (dy, dx) = (0.36 + 0.30 * crate::dice::at(i as i32, y0 as i32, 5), (crate::dice::at(i as i32, y0 as i32, 6) - 0.5) * 7.0);
                deg += dx;
                let y = p[1] + dy;
                // (on the flat of the side it is in)
                let near = (deg / step).round() * step;
                let q = at(deg, out(y) / (deg - near).to_radians().cos() + 0.02, y);
                k.beam(p, q, 0.075 - 0.010 * i as f32, 0.05, S::BLACK_IRON.lit(0.2));
                p = q;
            }
        }
    });
}

/// An eye: a cowl that stands out, a mouthpiece from the wind pipe down into it, a lid of iron, and behind it what she looks with.
fn eye(k: &mut Bench, s: &Spec, i: usize, deg: f32, y: f32, r: f32, bone: crate::paint::Stuff) {
    let wall = out(y);
    k.turned([0.0; 3], [0.0, -deg, 0.0], |k| {
        k.lathe([0.0, y, -wall + 0.20], [0.0, 0.0, -1.0], &[[r * 1.70, 0.0], [r * 1.62, 0.34], [r * 1.34, 0.44], [r * 1.18, 0.72], [r * 1.02, 0.66], [r * 0.96, 0.30]], 16, S::BLACK_IRON);
        // (round it a lid that does not shut any more, and hangs)
        grown(k, &[([-r * 1.66, y - r * 0.30, -wall - 0.10], 0.09), ([-r * 1.30, y + r * 1.00, -wall - 0.34], 0.15), ([0.0, y + r * 1.62, -wall - 0.46], 0.19), ([r * 1.30, y + r * 1.00, -wall - 0.34], 0.15), ([r * 1.66, y - r * 0.30, -wall - 0.10], 0.09)], 8, bone);
        k.part(&format!("glow.eye{i}"), [0.0, y, -wall - 0.22], |k| {
            k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[r * 0.98, 0.0], [r * 0.90, 0.05], [r * 0.44, 0.09]], 14, S::MOLTEN);
            k.lathe([0.0, 0.0, -0.08], [0.0, 0.0, -1.0], &[[r * 0.34, 0.0], [r * 0.30, 0.05]], 10, S::BLACK_IRON.lit(0.2));
            k.lamp([0.0, 0.0, -0.95], [1.0, 0.44, 0.12], if i < 2 { 8.5 } else { 6.5 });
        });
        // a damper: it goes up and down in a slide before the eye
        for o in [-1.0f32, 1.0] { k.beam([o * r * 1.12, y - r * 0.9, -wall - 0.56], [o * r * 1.12, y + r * 2.1, -wall - 0.50], 0.09, 0.10, S::IRON); }
        k.part(&format!("lid{i}"), [0.0, y + r * 1.02, -wall - 0.55], |k| {
            let v: Vec<[f32; 2]> = (0..=10).map(|a| { let a = a as f32 / 10.0 * std::f32::consts::PI; [-a.cos() * r * 1.04, -a.sin() * r * 1.0] }).chain([[r * 1.04, r * 1.06], [-r * 1.04, r * 1.06]]).collect();
            k.plate([0.0; 3], &v, 0.07, S::SOOTED);
            k.cube([0.0, r * 0.46, -0.05], [r * 1.9, 0.12, 0.08], S::IRON);
            k.cube([0.0, r * 0.96, -0.05], [r * 1.9, 0.12, 0.08], S::IRON);
        });
        k.gut(&[(Vec3::new(0.0, 8.55, -wall - 0.42), 0.21), (Vec3::new(0.0, 7.95 - 0.1 * i as f32, -wall - 0.92), 0.18), (Vec3::new(0.0, y + r * 1.95, -wall - 0.98), 0.15), (Vec3::new(0.0, y + r * 1.30, -wall - 0.55), 0.13)], 9, if i == 3 { S::COPPER_PIPE } else if s.house == 1 { S::HOSE } else { S::GULLET });
        k.flange([0.0, y + r * 1.95, -wall - 0.98], [0.0, 1.0, 0.1], 0.15, 6, S::STEEL);
    });
}

/// The slot, at her brow: a shelf for the cup, a lip that lifts, and a short way down. Two hands of iron stand to either side, open, as if one were offered something.
fn slot(k: &mut Bench, s: &Spec, bone: crate::paint::Stuff, bright: crate::paint::Stuff) {
    let wall = out(10.6);
    k.hull([[-0.95, 9.55, -wall - 0.30], [0.95, 9.55, -wall - 0.30], [0.95, 9.55, -wall + 0.30], [-0.95, 9.55, -wall + 0.30], [-0.80, 10.52, -wall - 0.86], [0.80, 10.52, -wall - 0.86], [0.95, 10.52, -wall + 0.30], [-0.95, 10.52, -wall + 0.30]], S::PLATE_DARK).panel(F::Front, 0.08);
    k.cube([0.0, 10.555, -wall - 0.42], [1.50, 0.07, 0.90], S::TREAD);
    for x in [-0.62f32, 0.62] { k.hull([[x - 0.17, 10.52, -wall - 0.36], [x + 0.17, 10.52, -wall - 0.36], [x + 0.17, 10.52, -wall + 0.30], [x - 0.17, 10.52, -wall + 0.30], [x - 0.17, 11.75, -wall - 0.16], [x + 0.17, 11.75, -wall - 0.16], [x + 0.17, 11.75, -wall + 0.30], [x - 0.17, 11.75, -wall + 0.30]], S::BLACK_IRON); }
    k.cube([0.0, 11.88, -wall + 0.04], [1.72, 0.42, 0.62], S::BLACK_IRON);
    k.cube_r([0.0, 11.90, -wall - 0.30], [1.30, 0.30, 0.04], [0.0, 0.0, -1.2], if s.house == 1 { S::PLATE_DARK } else { S::ENAMEL }).kept(F::Front, "ONE BY ONE", 1, if s.house == 1 { 0xB02418 } else { 0x2A2420 });
    // (inside, the way down)
    k.beam([0.0, 10.62, -wall - 0.02], [0.0, 10.05, -wall + 0.85], 0.86, 0.05, S::SOOTED);
    k.part("glow.slot", [0.0, 10.75, -wall + 0.42], |k| { k.cube([0.0, -0.10, 0.12], [0.84, 0.90, 0.05], S::EMBER); k.lamp([0.0, 0.0, -0.45], [1.0, 0.46, 0.14], 4.2); });
    k.part("lip", [0.0, 11.70, -wall - 0.20], |k| { k.cube([0.0, -0.52, 0.0], [0.90, 1.04, 0.07], S::RUSTED).panel(F::Front, 0.10); k.tube([-0.46, 0.0, 0.0], [0.46, 0.0, 0.0], 0.05, 8, S::STEEL); k.cube([0.0, -0.96, -0.06], [0.72, 0.07, 0.07], bright); });
    k.both(|k| {
        grown_soft(k, &[([1.10, 9.70, -wall - 0.10], 0.13), ([1.42, 10.30, -wall - 0.62], 0.115), ([1.30, 10.92, -wall - 0.96], 0.085), ([0.98, 11.30, -wall - 1.02], 0.045), ([0.80, 11.40, -wall - 0.96], 0.015)], 3, 7, bone);
        grown_soft(k, &[([1.42, 10.02, -wall - 0.10], 0.10), ([1.84, 10.62, -wall - 0.46], 0.090), ([1.76, 11.30, -wall - 0.74], 0.060), ([1.46, 11.70, -wall - 0.74], 0.018)], 3, 7, bone);
    });
}

/// Her mouth, and the two tusks over it. Each is a runner of iron lined with sand; along it goes what comes out of her.
fn mouth(k: &mut Bench, bone: crate::paint::Stuff) {
    let wall = out(1.5);
    // ---- an arch of stone, that has sunk on one side; teeth of iron, that hold the clay
    for i in 0..9 { let a = (-80.0 + 20.0 * i as f32).to_radians(); let p = [a.sin() * 1.16, 0.84 + a.cos() * 1.02 - if i > 5 { 0.08 } else { 0.0 }, -wall - 0.14]; k.cube_r(p, [0.40, 0.46, 0.66], [0.0, 0.0, -a.to_degrees()], if i == 6 { S::RUSTED } else { S::FIREBRICK }); }
    for o in [-1.0f32, 1.0] { k.stand([o * 1.24, 0.0, -wall - 0.18], [0.50, 0.92, 0.74], S::FIREBRICK); }
    k.stand([0.0, 0.0, -wall - 0.24], [2.10, 0.26, 0.90], S::BLACK_IRON);
    k.part("glow.mouth", [0.0, 0.92, -wall - 0.06], |k| { k.cube([0.0; 3], [1.86, 1.34, 0.06], S::MOLTEN); k.lamp([0.0, 0.15, -1.3], [1.0, 0.92, 0.80], 15.0); });
    // (it is stopped with clay between two tappings; and that is what glows through)
    k.part("clay", [0.0, 0.26, -wall - 0.26], |k| {
        k.loft(&[([0.0, 0.0, 0.0], [1.96, 0.52], 3.0), ([0.0, 0.62, 0.02], [1.98, 0.46], 2.6), ([0.0, 1.10, 0.05], [1.56, 0.34], 2.4), ([0.0, 1.40, 0.08], [0.80, 0.20], 2.2)], [0.0, 1.0, 0.0], 12, S::FIREBRICK.soot(-0.6));
        for x in [-0.62f32, -0.10, 0.44] { k.beam([x, 0.12, -0.27], [x + 0.10, 1.02, -0.20], 0.07, 0.06, S::IRON); }
        k.beam([-0.86, 0.60, -0.30], [0.86, 0.66, -0.30], 0.10, 0.07, S::IRON);
    });
    k.both(|k| { for (x, y, h) in [(0.86f32, 1.62f32, 0.36f32), (0.42, 1.84, 0.30)] { tusk(k, [x, y, -wall - 0.46], [x * 0.96, y - h, -wall - 0.54], 0.085, S::IRON); } });
    // ---- the tusks
    for (i, [a, b]) in TUSKS.into_iter().enumerate() {
        let (p, q) = (Vec3::from(a), Vec3::from(b));
        let d = (q - p).normalize();
        let along = |u: f32, y: f32| -> P3 { (p.lerp(q, u) + Vec3::Y * y).into() };
        let o = a[0].signum();
        // (out of her like out of a gum, and thinner towards the end)
        grown_soft(k, &[(along(-0.16, -0.30), 0.44), (along(0.06, -0.34), 0.42), (along(0.42, -0.36), 0.33), (along(0.80, -0.28), 0.25), (along(1.0, -0.17), 0.16)], 3, 10, bone);
        k.beam(along(-0.04, 0.02), along(1.01, 0.02), 0.52, 0.10, S::BLACK_IRON);
        for e in [-0.23f32, 0.23] { k.beam([a[0] + e, a[1] + 0.13, a[2] - 0.05], [b[0] + e * 0.86, b[1] + 0.12, b[2]], 0.09, 0.17, if i == 1 && e > 0.0 { S::RUSTED } else { S::BLACK_IRON }); }
        k.beam(along(0.02, 0.075), along(1.0, 0.075), 0.36, 0.03, S::FIREBRICK.soot(-0.8));
        // (what holds it up: a crutch)
        k.beam([b[0] * 0.93, 0.0, -6.7], along(0.64, -0.55), 0.10, 0.10, S::IRON);
        k.stand([b[0] * 0.93, 0.0, -6.7], [0.36, 0.05, 0.36], S::IRON);
        k.beam([b[0] * 0.93 - 0.30, 1.55, -6.72], [b[0] * 0.93 + 0.30, 1.55, -6.72], 0.09, 0.09, S::IRON);
        // (the hole it comes out of, and the plug of clay in it)
        k.lathe([a[0], a[1] + 0.12, a[2] + 0.55], [0.0, 0.10, -1.0], &[[0.44, 0.0], [0.42, 0.30], [0.30, 0.42], [0.20, 0.34]], 12, S::BLACK_IRON);
        k.part(&format!("plug.{i}"), [a[0], a[1] + 0.16, a[2] + 0.14], |k| { k.lathe([0.0, 0.0, 0.06], [0.0, 0.0, -1.0], &[[0.20, 0.0], [0.19, 0.08], [0.10, 0.13]], 9, S::FIREBRICK); });
        let long = p.distance(q);
        let (y, x) = ((-d.x).atan2(-d.z).to_degrees(), d.y.asin().to_degrees());
        k.part_r(&format!("run.{i}"), [a[0], a[1] + 0.115, a[2]], [x, y, 0.0], |k| { k.cube([0.0, 0.0, -long * 0.5], [0.30, 0.05, long], S::MOLTEN); });
        super::foundry::stream(k, &format!("fall.{i}"), [b[0], b[1] + 0.10, b[2] - 0.02], [o * 0.05, -0.35, -1.0], [b[0] + 0.02 * o, 0.55, b[2] - 0.34], 5, 0.115, S::MOLTEN);
        k.on(crate::kit::BASE, |k| k.socket(["tusk.a", "tusk.b"][i], b, d.into()));
    }
}
/// A spike.
fn tusk(k: &mut Bench, from: P3, to: P3, r: f32, m: crate::paint::Stuff) {
    let (a, b) = (Vec3::from(from), Vec3::from(to));
    k.gut(&[(a, r), (a.lerp(b, 0.5), r * 0.78), (b, r * 0.18)], 6, m);
}

/// Her companion: a niche in the masonry with a curtain of chain to it, a shelf, a book, a cup; and the lever.
fn companion(k: &mut Bench, s: &Spec, bone: crate::paint::Stuff, bright: crate::paint::Stuff) {
    let black = s.house == 1;
    let wall = out(1.8);
    k.turned([0.0; 3], [0.0, 45.0, 0.0], |k| {
        // (front is where she looks out)
        k.stand([0.0, 0.0, -wall - 0.36], [1.30, 1.18, 0.86], S::BLACK_IRON).panel(F::Front, 0.10);
        k.cube([0.0, 1.21, -wall - 0.38], [1.46, 0.07, 0.98], if black { S::PLATE_DARK } else { S::ENAMEL });
        for o in [-1.0f32, 1.0] { k.stand([o * 0.62, 1.24, -wall - 0.20], [0.20, 1.12, 0.56], S::FIREBRICK); }
        k.stand([0.0, 1.24, -wall + 0.02], [1.10, 1.14, 0.10], S::SOOTED);
        k.taper([0.0, 2.36, -wall - 0.24], [1.62, 0.78], [0.0, 2.92, -wall - 0.02], [0.90, 0.36], S::FIREBRICK);
        grown(k, &[([-0.62, 2.34, -wall - 0.58], 0.06), ([-0.30, 2.46, -wall - 0.64], 0.075), ([0.0, 2.50, -wall - 0.66], 0.08), ([0.30, 2.46, -wall - 0.64], 0.075), ([0.62, 2.34, -wall - 0.58], 0.06)], 7, bone);
        for i in 0..11 { let x = -0.50 + 0.10 * i as f32; let long = 0.16 + 0.05 * (i % 2) as f32 + 0.10 * (x * 2.0).abs(); k.beam([x, 2.40, -wall - 0.62], [x, 2.40 - long, -wall - 0.62], 0.030, 0.012, bright); }
        // the seat, that turns round when everybody has to
        k.part("companion", [0.0, 1.245, -wall - 0.34], |k| {
            k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.19, 0.03], [0.14, 0.06], [0.10, 0.16], [0.12, 0.26], [0.16, 0.30]], 12, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
            super::throat::throat_in(k, 0, [0.0, 0.46, 0.0], true, s.house);
            // (a shawl, of rings)
            k.lathe([0.0, 0.26, 0.02], [0.0, 1.0, 0.0], &[[0.25, 0.0], [0.24, 0.05], [0.18, 0.10], [0.125, 0.12]], 12, S::NETTING);
        });
        k.part("glow.niche", [-0.42, 2.10, -wall - 0.46], |k| { k.tube([0.0, 0.0, 0.0], [0.0, 0.16, 0.10], 0.014, 5, S::IRON); k.lathe([0.0, 0.02, 0.0], [0.0, -1.0, 0.0], &[[0.03, 0.0], [0.09, 0.06], [0.10, 0.10]], 9, if black { S::ENAMEL_RED } else { S::ENAMEL }); k.tube([0.0, -0.05, 0.0], [0.0, -0.10, 0.0], 0.04, 7, if black { S::LAMP_COLD } else { S::LAMP_AMBER }); k.lamp([0.05, -0.16, -0.10], if black { [0.70, 0.86, 1.0] } else { [1.0, 0.78, 0.46] }, 3.2); });
        // her book, on a stand that leans; the leaf that is being turned is a part of its own
        k.cube_r([0.30, 1.36, -wall - 0.66], [0.34, 0.02, 0.24], [38.0, 0.0, 0.0], S::HIDE);
        for o in [-1.0f32, 1.0] { k.cube_r([0.30 + o * 0.08, 1.375, -wall - 0.655], [0.15, 0.025, 0.21], [38.0, 0.0, o * 3.0], S::SHELL); }
        k.part_r("leaf", [0.30, 1.392, -wall - 0.652], [38.0, 0.0, 0.0], |k| { k.cube([0.075, 0.004, 0.0], [0.15, 0.006, 0.20], S::SHELL); });
        k.lathe([-0.34, 1.245, -wall - 0.68], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.045, 0.03], [0.048, 0.08]], 9, S::ENAMEL);
        // the lever, and a dial that goes round once between two tappings
        k.cube([-0.98, 0.62, -wall - 0.40], [0.40, 1.24, 0.44], S::PLATE_DARK).panel(F::Front, 0.05);
        k.part("lever", [-0.98, 1.24, -wall - 0.46], |k| { k.tube([-0.10, 0.0, 0.0], [0.10, 0.0, 0.0], 0.05, 8, S::IRON); k.beam([0.0, 0.0, 0.0], [0.0, 0.62, 0.0], 0.035, 0.05, S::STEEL); k.tube([0.0, 0.58, 0.0], [0.0, 0.74, 0.0], 0.032, 7, S::ENAMEL_RED); });
        k.dial("until", [-0.98, 0.88, -wall - 0.63], [0.0, 0.1, -1.0], 0.16);
    });
    k.block([0.0, 0.0, 0.0], [8.4, 6.0, 8.4]);
}

// ------------------------------------------------------------------------------------------------ what she does

/// Between two tappings there are so many beats; and so many of them it takes.
pub const TAP: f32 = 512.0;
/// She breathes once in eight beats: in, for longer, and out.
fn breath(b: f32) -> f32 {
    let u = b.rem_euclid(8.0);
    if u < 5.0 { ease(u / 5.0) } else { 1.0 - ease((u - 5.0) / 3.0) }
}
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64, n.clock);
    idle::knows(rig, p, n, [[-4.0, 1.2, -7.4], [4.0, 3.2, -5.6]]);
    let b = beat(n);
    let q = breath(b);
    // ---- the eyes: half shut; they open as she draws breath; now and then one shuts altogether; and they mind who comes
    let near = since(n.clocks.near.max(n.clocks.stare), 1.2, 2.0);
    for (i, (_, _, r)) in EYES.into_iter().enumerate() {
        let wink = hump((b + 7.0 * i as f32).rem_euclid(48.0), 3.0, 1.1);
        let open = ((0.42 + 0.16 * (i % 2) as f32) + 0.16 * q + 0.25 * near + 0.06 * stir(c * 0.3, s ^ (3 + i as u64))) * (1.0 - wink);
        p.slide(rig.bone(&format!("lid{i}")), Vec3::NEG_Y * r * 1.02 * (1.0 - open.clamp(0.0, 1.0)));
        p.lamp[lamp_on(rig, &format!("glow.eye{i}"))] *= (0.18 + 0.82 * open.clamp(0.0, 1.0)) * (0.80 + 0.14 * q + 0.06 * stir(c * 4.0 + i as f32, s ^ 9));
    }
    p.heat(rig.bone("cracks"), 0.18 + 0.34 * q + 0.04 * stir(c * 2.0, s ^ 11));
    p.lamp[lamp_on(rig, "glow.slot")] *= 0.10 + 0.05 * q;
    p.lamp[lamp_on(rig, "glow.mouth")] *= if n.t.is_some() { 1.0 } else { 0.045 + 0.02 * q };
    p.turn(rig.bone("lip"), Vec3::X, 0.6 * stir(c * 1.5, s ^ 12));
    // ---- nothing runs
    for i in 0..2 { p.grow[rig.bone(&format!("run.{i}")) as usize] = Vec3::splat(GONE); Stream::of(rig, &format!("fall.{i}"), 5).dry(p); }
    super::cup::lives(rig, "old.", p, n);
    if n.t.is_none() { p.grow[rig.bone("old.cup") as usize] = Vec3::splat(GONE); p.lamp[lamp_on(rig, "old.nod")] = 0.0; }
    // ---- her companion reads; and looks up
    super::throat::alive(rig, p, n, 0);
    let to = n.eyes.map_or(0.0, |e| { let v = glam::Quat::from_rotation_y(-45f32.to_radians()) * e; (-v.x).atan2(-(v.z + out(1.8) + 0.34)).to_degrees().clamp(-75.0, 75.0) });
    p.turn(rig.bone("companion"), Vec3::Y, -10.0 + (to + 10.0) * near + 4.0 * stir(c * 0.2, s ^ 14));
    let u = b.rem_euclid(24.0);
    p.turn(rig.bone("leaf"), Vec3::Z, 178.0 * ease((u - 20.0) / 1.6) * (u < 22.5) as u8 as f32);
    p.turn(rig.bone("until"), Vec3::NEG_Z, 135.0 - 270.0 * (b.rem_euclid(TAP) / TAP));
    if n.t.is_none() { idle::acts(rig, sp, p, n, "old", secs(24.0), &|q, i| act(q, rig, i)); }
}
/// The bar is turned over in the hand, and looked along; the other one kneads its clay.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let (mut a, mut b) = (s.hand_at(rig.arm("bar"), 1.0), s.hand_at(rig.arm("clay"), 2.0));
    if i % 2 == 0 {
        s.point(&a, Way::Dir(Vec3::new(-0.25, 0.10, -1.0)), 1.0);
        s.to(&mut a, Spot::at([3.55, 2.30, -6.9]), 2.4, Ease::Soft);
        s.roll(&a, 180.0, 2.0, Ease::Soft);
        s.wait(&mut a, 3.5);
        s.roll(&a, 0.0, 1.2, Ease::Snap);
        s.wait(&mut a, 1.6);
        s.home(&mut a, 2.2);
    } else {
        s.point(&b, Way::Dir(Vec3::new(0.1, -1.0, -0.2)), 0.8);
        s.to(&mut b, Spot::at([-3.10, 0.75, -6.05]), 1.8, Ease::Soft);
        for _ in 0..3 { s.to(&mut b, Spot::at([-3.10, 0.40, -6.05]), 0.7, Ease::Oil); s.sound(b.t, "arm.mill.squelch", Spot::at([-3.1, 0.3, -6.05]), 0.35, 0.6); s.to(&mut b, Spot::at([-3.10, 0.78, -6.05]), 0.8, Ease::Soft); }
        s.home(&mut b, 1.8);
    }
    s.end(secs(24.0));
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let cup = rig.bone("old.cup");
    if j.option > 0 { s.set(cup, Dof::Size, -1.0); s.lamp(lamp_on(rig, "old.nod"), 0.0, 0.01, 0.0); }
    // (behind the clay it is only seen through the cracks, unless she is tapped)
    if j.option != 1 { s.lamp(lamp_on(rig, "glow.mouth"), 0.0, 0.01, 0.05); }
    match j.option {
        1 => is_tapped(&mut s, rig, j),
        2 => full_wind(&mut s, rig, j),
        _ => is_posted(&mut s, rig, j, cup),
    }
    s.done()
}
/// So far the lids stand open from then on, 0 shut .. 1.
fn lids(s: &mut Score, rig: &Rig, t: f32, long: f32, one_by_one: f32, open: f32) {
    for (n, i) in [2usize, 0, 1, 3].into_iter().enumerate() {
        let (b, r) = (rig.bone(&format!("lid{i}")), EYES[i].2);
        let e = s.go(b, Dof::Y, t + one_by_one * n as f32, long, -r * 1.02 * (1.0 - open), if open < 0.1 { Ease::Hit } else { Ease::Oil });
        s.lamp(lamp_on(rig, &format!("glow.eye{i}")), t + one_by_one * n as f32, long, 0.12 + 1.2 * open);
        if open < 0.1 { s.sound(e, "arm.mill.door_steel", Spot::On(b, Vec3::ZERO), 0.45, 0.8 + 0.06 * n as f32); }
    }
}
fn has_the_lids(s: &mut Score, rig: &Rig) {
    for (i, e) in EYES.into_iter().enumerate() { let b = rig.bone(&format!("lid{i}")); s.mine(b); s.set(b, Dof::Y, -e.2 * 1.02 * 0.5); s.mine_lamp(lamp_on(rig, &format!("glow.eye{i}"))); s.lamp(lamp_on(rig, &format!("glow.eye{i}")), 0.0, 0.01, 0.6); }
}

/// The cup stands on the shelf; the lip lifts behind it; it is tipped back, so that the last they see is the hall. A swallow, on the beat.
fn is_posted(s: &mut Score, rig: &Rig, j: &Job, cup: Id) {
    let (lip, slot) = (rig.bone("lip"), lamp_on(rig, "glow.slot"));
    s.mine(cup);
    s.mine(lip);
    let neck = rig.at("old.neck");
    s.perch(0, 0.0, 0.0, neck, Quat::IDENTITY, Ease::Line);
    s.fight(0, 0.0, 0.1, 0.2 + 0.6 * j.fight);
    // (they have been looking down, at somebody whom two others held)
    s.sees(0, 0.0, Some(Spot::at([15.2, 3.4, -4.2])));
    if j.awake { s.say(0.25, Voice::Victim, "slot"); }
    s.sound(0.05, "arm.mill.latch", Spot::On(cup, Vec3::ZERO), 0.5, 1.0);
    let t = secs(1.2);
    // (it does not always open at the first go)
    if s.dice.chance(0.4) { s.go(lip, Dof::Y, t - 0.75, 0.22, 0.17, Ease::Notch(2)); s.go(lip, Dof::Y, t - 0.45, 0.16, 0.0, Ease::In); s.sound(t - 0.29, "arm.mill.lid", Spot::On(lip, Vec3::ZERO), 0.4, 1.0); }
    // (straight up, as a blade goes up in its guides; and it comes down behind them)
    s.go(lip, Dof::Y, t, 0.7, 1.00, Ease::Oil);
    s.lamp(slot, t, 0.6, 12.0);
    s.sound(t, "arm.mill.lid", Spot::On(lip, Vec3::ZERO), 0.6, 0.7);
    s.hum(t, 3.2, "arm.on.mill.roar", Spot::at([0.0, 10.7, -4.0]), 0.55, 0.9);
    s.fx(t + 0.3, 2.6, Fx::Embers, Spot::at([0.0, 10.9, -4.3]), [0.0, 0.6, -1.0], 0.9);
    s.sees(0, t + 0.5, Some(Spot::at([0.5, 12.0, -40.0])));
    s.cue(t + 0.4, What::Dread(1.0));
    // ---- back, about the hind edge of its foot
    let g = secs(2.4);
    for i in 0..3 { s.go(rig.bone(&format!("old.f{i}")), Dof::RX, g + 0.1 * i as f32, 0.2, 40.0, Ease::Snap); }
    s.sound(g, "arm.mill.unlatch", Spot::On(cup, Vec3::ZERO), 0.5, 1.1);
    if s.dice.chance(0.45) {
        // (once it stops on the way, and they see where it goes)
        s.go(cup, Dof::RX, g + 0.15, secs(0.36), 17.0, Ease::Out);
        s.sound(g + 0.15 + secs(0.36), "arm.mill.ratchet", Spot::On(cup, Vec3::ZERO), 0.4, 1.1);
        s.go(cup, Dof::RX, g + 0.15 + secs(0.52), secs(0.43), 58.0, Ease::In);
    } else {
        s.go(cup, Dof::RX, g + 0.15, secs(0.95), 58.0, Ease::In);
    }
    s.go(cup, Dof::Y, g + 0.15, secs(0.95), 0.10, Ease::Soft);
    s.sound(g + 0.15, "arm.mill.joint", Spot::On(cup, Vec3::ZERO), 0.5, 0.8);
    // ---- and in it goes, the nape first
    let e = secs(4.0);
    let back = |deg: f32| Quat::from_rotation_x(deg.to_radians());
    s.perch(0, g + 0.15 + secs(0.80), 0.16, Spot::at([0.0, 10.86, -4.66]), back(56.0), Ease::Line);
    s.perch(0, g + 0.31 + secs(0.80), 0.26, Spot::at([0.0, 10.62, -4.02]), back(64.0), Ease::In);
    s.perch(0, e - 0.05, 0.30, Spot::at([0.0, 9.95, -3.10]), back(70.0), Ease::Line);
    s.fight(0, g, 0.3, if j.awake { 1.0 } else { 0.0 });
    s.sound(g + 0.4 + secs(0.80), "arm.mill.slide", Spot::at([0.0, 10.6, -4.4]), 0.5, 1.0);
    s.go(lip, Dof::Y, e - 0.16, 0.16, 0.0, Ease::In);
    s.sound(e, "arm.mill.gulp", Spot::at([0.0, 10.6, -4.4]), 0.9, 1.0);
    s.lamp(slot, e, 0.15, 0.6);
    s.deed(e + 0.01, Deed::Melt(1.0));
    s.cue(e, What::Jolt(0.08));
    s.fx(e, 0.5, Fx::Smoke, Spot::at([0.0, 11.5, -4.6]), [0.0, 0.7, -1.0], 0.8);
    // (all her eyes narrow, for a moment)
    for (i, q) in EYES.into_iter().enumerate() { let b = rig.bone(&format!("lid{i}")); s.go(b, Dof::Y, e + 0.10, 0.35, -q.2 * 0.40, Ease::Soft); s.go(b, Dof::Y, e + 0.75, 1.1, 0.0, Ease::Soft); }
    s.say(e + 0.9, Voice::Head, "fed");
    // ---- the cup stands up again, and goes on with nobody in it
    s.go(cup, Dof::RX, e + 0.1, 0.8, 0.0, Ease::Snap);
    s.go(cup, Dof::Y, e + 0.1, 0.8, 0.0, Ease::Soft);
    let o = secs(6.2);
    s.deed(o, Deed::Frame(0));
    s.go(cup, Dof::Size, o, 0.01, -1.0, Ease::Line);
    s.lamp(lamp_on(rig, "old.nod"), o, 0.01, 0.0);
    s.end(secs(8.0));
}

/// The iron is let out. First everybody is told to turn round; her own eyes are shut; her companion's seat goes round. A bar through the clay, three blows, and then for twenty-six beats it is day.
fn is_tapped(s: &mut Score, rig: &Rig, j: &Job) {
    let far = lamp_on(rig, "glow.mouth");
    has_the_lids(s, rig);
    s.lamp(far, 0.0, 0.01, 0.05);
    let (him, lever, clay) = (rig.bone("companion"), rig.bone("lever"), rig.bone("clay"));
    s.mine(him);
    for i in 0..2 { s.sound(secs(i as f32 * 1.0), "arm.mill.hooter", Spot::at([-3.0, 3.0, -3.4]), 0.5, 1.25); }
    s.say(secs(1.4), Voice::Head, "turn");
    s.go(lever, Dof::RX, secs(3.6), secs(0.4), 46.0, Ease::Hit);
    s.sound(secs(4.0), "arm.mill.toggle", Spot::On(lever, Vec3::Y * 0.5), 0.7, 0.8);
    lids(s, rig, secs(3.0), secs(0.5), secs(0.5), 0.0);
    s.go(him, Dof::RY, secs(5.0), secs(1.6), 178.0, Ease::Soft);
    s.sound(secs(6.6), "arm.mill.latch", Spot::On(him, Vec3::ZERO), 0.4, 0.8);
    // ---- the bar: at the one plug, three blows; then at the other, one
    let mut a = s.hand_at(rig.arm("bar"), secs(2.0));
    let hole = |i: usize| Spot::at([TUSKS[i][0][0], TUSKS[i][0][1] + 0.17, TUSKS[i][0][2] - 0.02]);
    let into = |i: usize| Vec3::new(-0.30 - 0.35 * i as f32, 0.02, 1.0).normalize();
    let before = |i: usize, m: f32| hole(i).off((-into(i) * m).into());
    s.point(&a, Way::Dir(into(0)), secs(1.6));
    s.over(&mut a, before(0, 0.55), secs(3.0), Ease::Soft, [0.6, 0.3, -0.8]);
    let blows = match s.dice.int(0, 3) { 0 => vec![7.0f32, 8.0], 1 => vec![6.0, 8.0], _ => vec![6.0, 7.0, 8.0] };
    for (k, b) in blows.into_iter().enumerate() {
        a.t = a.t.max(secs(b) - 0.30);
        let long = secs(b) - a.t;
        s.to(&mut a, hole(0).off((into(0) * 0.10 * k as f32).into()), long, Ease::In);
        s.sound(secs(b), "arm.mill.strike", hole(0), 0.9, 0.8 + 0.05 * k as f32);
        s.fx(secs(b), 0.25, Fx::Sparks, hole(0), [0.0, 0.5, -1.0], 1.0);
        s.cue(secs(b), What::Jolt(0.2));
        s.to(&mut a, before(0, 0.40), 0.42, Ease::Out);
    }
    let one = secs(8.0);
    a.t = a.t.max(one + 0.42);
    s.point(&a, Way::Dir(into(1)), secs(1.0));
    s.over(&mut a, before(1, 0.50), secs(1.2), Ease::Soft, [0.0, 0.5, -0.5]);
    let two = secs(10.0);
    a.t = a.t.max(two - 0.30);
    let long = two - a.t;
    s.to(&mut a, hole(1).off((into(1) * 0.15).into()), long, Ease::In);
    s.sound(two, "arm.mill.strike", hole(1), 0.9, 0.95);
    s.to(&mut a, before(1, 0.7), 0.4, Ease::Out);
    s.home(&mut a, 2.6);
    // ---- it runs. The mouth is broken open by what stands behind it
    let end = [secs(34.0), secs(35.0)];
    for (i, from) in [one, two].into_iter().enumerate() {
        let (run, plug) = (rig.bone(&format!("run.{i}")), rig.bone(&format!("plug.{i}")));
        s.go(plug, Dof::Size, from, 0.05, -1.0, Ease::Line);
        s.mine(run);
        s.set(run, Dof::Size, -1.0);
        s.go(run, Dof::Size, from, 0.02, 0.0, Ease::Line);
        // (it comes along the tusk: a tongue that grows, and thins again in the end)
        s.set(run, Dof::Wide, 0.0);
        s.rides(rig, run, 0.0, 0.0, Spot::at([TUSKS[i][0][0], TUSKS[i][0][1] + 0.115, TUSKS[i][0][2]]), rig.bones[run as usize].rest.to_scale_rotation_translation().1, Ease::Line, [0.0; 3]);
        let f = Stream::of(rig, &format!("fall.{i}"), 5);
        let down = f.runs(s, from + 0.5, end[i], 1.3, 1.0);
        s.sound(from, "arm.mill.pour_start", hole(i), 0.8, 0.9);
        s.hum(from + 0.2, end[i] - from, "arm.on.mill.pour", hole(i), 0.75, 0.85 + 0.1 * i as f32);
        s.fx(from, end[i] - from, Fx::Slag, hole(i), [0.0, 0.7, -1.0], 0.9);
        s.fx(down, end[i] - down, Fx::Sparks, Spot::at(TUSKS[i][1]), [0.0, 0.4, -0.6], 0.8);
        s.go(run, Dof::Size, end[i] + 0.2, 0.7, -1.0, Ease::In);
    }
    s.deed(one + 0.02, Deed::Serve(1));
    let open = secs(9.0);
    if s.dice.chance(0.5) {
        // (or first the upper half of it, and a beat later what is left)
        s.go(clay, Dof::Y, open, secs(0.5), -0.64, Ease::In);
        s.go(clay, Dof::Y, open + secs(1.0), secs(0.55), -1.52, Ease::In);
        s.sound(open + secs(1.0), "arm.mill.crumble", Spot::On(clay, Vec3::Y), 0.7, 0.75);
    } else {
        s.go(clay, Dof::Y, open, secs(0.8), -1.52, Ease::In);
    }
    s.sound(open, "arm.mill.crumble", Spot::On(clay, Vec3::Y), 0.9, 0.6);
    s.sound(secs(10.0), "arm.mill.clang", Spot::at([0.0, 0.6, -4.8]), 0.8, 0.6);
    s.lamp(far, open, secs(1.0), 1.0);
    s.lamp(far, secs(20.0), secs(4.0), 0.86);
    s.lamp(far, secs(24.0), secs(4.0), 1.0);
    s.hum_to(open, secs(26.0), "arm.on.mill.furnace", Spot::at([0.0, 1.2, -4.8]), [0.9, 0.8], [0.8, 0.95]);
    s.cue(open, What::Dread(0.4));
    s.say(secs(13.0), Voice::Watcher, "tap");
    s.fx(open, secs(25.0), Fx::Embers, Spot::at([0.0, 1.2, -5.2]), [0.0, 0.8, -0.7], 1.2);
    // ---- the clay: into the one hole, into the other; and the mouth is walled up again from below
    let mut b = s.hand_at(rig.arm("clay"), secs(29.5));
    let up = |i: usize| Vec3::new(if i == 0 { 0.62 } else { 0.10 }, 0.10, 1.0).normalize();
    for (n, i) in [1usize, 0].into_iter().enumerate() {
        let i = 1 - i;
        let t = end[i];
        s.point(&b, Way::Dir(up(i)), secs(1.4));
        let long = (t - 0.8 - b.t).max(0.6);
        s.over(&mut b, hole(i).off((-up(i) * 0.60).into()), long, Ease::Soft, [-0.2, 0.2, -0.4]);
        b.t = b.t.max(t - 0.45);
        s.to(&mut b, hole(i).off((-up(i) * 0.10).into()), 0.45, Ease::In);
        s.sound(t, "arm.mill.stampdown", hole(i), 0.7, 0.8 + 0.1 * n as f32);
        s.fx(t, 0.8, Fx::Smoke, hole(i), [0.0, 0.7, -1.0], 1.0);
        s.go(rig.bone(&format!("plug.{i}")), Dof::Size, t, 0.10, 0.0, Ease::Out);
        s.to(&mut b, hole(i).off((-up(i) * 0.60).into()), 0.3, Ease::Out);
    }
    s.home(&mut b, 2.0);
    s.go(clay, Dof::Y, secs(33.5), secs(2.5), 0.0, Ease::Oil);
    s.sound(secs(36.0), "arm.mill.set", Spot::On(clay, Vec3::Y), 0.8, 0.7);
    s.lamp(far, secs(33.5), secs(2.5), 0.05);
    s.deed(secs(36.0), Deed::Serve(2));
    s.go(lever, Dof::RX, secs(35.6), secs(0.4), 0.0, Ease::Hit);
    // ---- and one may look again
    s.sound(secs(36.5), "arm.mill.bell_one", Spot::at([-3.0, 3.0, -3.4]), 0.5, 1.0);
    s.go(him, Dof::RY, secs(36.4), secs(1.5), 0.0, Ease::Soft);
    s.say(secs(37.4), Voice::Head, "back");
    lids(s, rig, secs(36.6), secs(1.2), secs(0.4), 0.55);
    s.end(secs(40.0).max(a.t).max(b.t));
    let _ = j;
}
/// All the wind there is: her eyes go open to the whites, the seams stand out, she roars; and lets it go again.
fn full_wind(s: &mut Score, rig: &Rig, j: &Job) {
    has_the_lids(s, rig);
    let cracks = rig.bone("cracks");
    s.hum_to(0.0, secs(4.0), "arm.on.mill.fan", Spot::at([0.0, 8.7, -4.4]), [0.2, 0.9], [0.5, 1.1]);
    lids(s, rig, secs(2.0), secs(1.5), secs(0.5), 1.0);
    let t = secs(4.0);
    s.sound(t, "arm.mill.roar", Spot::at([0.0, 6.4, -5.0]), 1.0, 0.7);
    s.hum(t, secs(10.0), "arm.on.mill.roar", Spot::at([0.0, 6.4, -5.0]), 0.95, 0.75);
    s.cue(t, What::Jolt(0.35));
    s.deed(t + 0.01, Deed::Serve(3));
    s.say(t + secs(1.2), Voice::Head, "blast");
    s.say(t + secs(5.0), Voice::Watcher, "blast");
    for (i, (deg, y, r)) in EYES.into_iter().enumerate() {
        let q = Spot::at(at(deg, out(y) + 0.55, y));
        let d = Vec3::from(at(deg, 1.0, 0.25));
        s.fx(t + 0.3 * i as f32, secs(9.0), Fx::Fire, q, d.into(), 1.4 * r / 0.6);
        s.fx(t + 0.2, secs(9.5), Fx::Embers, q, [d.x, 0.9, d.z], 1.2);
        s.lamp(lamp_on(rig, &format!("glow.eye{i}")), t, secs(1.0), 1.55);
        s.lamp(lamp_on(rig, &format!("glow.eye{i}")), t + secs(9.5), secs(2.5), 0.6);
    }
    s.go(cracks, Dof::Heat, t, secs(3.0), 0.42, Ease::Soft);
    s.go(cracks, Dof::Heat, t + secs(9.5), secs(5.0), 0.0, Ease::Soft);
    s.lamp(lamp_on(rig, "glow.slot"), t, 1.0, 9.0);
    s.lamp(lamp_on(rig, "glow.slot"), t + secs(9.5), 2.0, 1.0);
    // (the lip rattles)
    let lip = rig.bone("lip");
    for i in 0..18 { let v = s.dice.range(3.0, 16.0); s.go(lip, Dof::RX, t + 0.5 * i as f32, 0.25, v, Ease::Snap); s.go(lip, Dof::RX, t + 0.5 * i as f32 + 0.25, 0.25, 0.0, Ease::In); if i % 3 == 0 { s.sound(t + 0.5 * i as f32 + 0.5, "arm.mill.lid", Spot::On(lip, Vec3::ZERO), 0.4, 1.2); } }
    lids(s, rig, t + secs(10.0), secs(2.0), secs(0.5), 0.55);
    s.hum_to(t + secs(10.0), secs(5.0), "arm.on.mill.fan", Spot::at([0.0, 8.7, -4.4]), [0.8, 0.1], [1.0, 0.5]);
    s.end(secs(20.0));
    let _ = j;
}

// ------------------------------------------------------------------------------------------------ the lantern

/// The lantern beside her neck, sixty-six metres over her foot: the one great light of the hall, that throws the shadows of whoever hangs on the wheels against the window. It hangs from an arm that comes out of the
/// masonry on the side of the middle; its origin is where it burns, and it looks to the street. For the forty beats of a tapping it shuts its leaves: then the light comes from below. (`Now::beat`; or `Now::state` over
/// a half, for as long as somebody wants it shut.) It is no station; the house hangs it there.
pub const LANTERN: Make = Make {
    id: "lantern",
    name: "the lantern",
    sort: Sort::Carrier,
    room: [2.4, 2.4, 3.2],
    options: &[Choice { id: "burn", name: "Burn", about: "It has never been out for longer than forty beats.", takes: takes::NOTHING }],
    build: lantern,
    habit: hangs_there,
    score: |rig, _, j| { let mut s = Score::new(rig, j.seed); s.end(secs(8.0)); s.done() },
    view: [0.2, 28.0, -8.0, 7.5],
};
fn lantern(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.25) } else { S::BONE };
    // (which side the masonry is on)
    let q = if black { 1.0f32 } else { -1.0 };
    k.block([0.0, -1.2, 0.0], [0.1, 0.1, 0.1]);
    // ---- a foot let into the wall, an arm like a collar bone, a stay over it; and from its end it hangs
    k.cube([q * 3.36, 1.10, 0.35], [0.30, 2.60, 1.10], S::BLACK_IRON).panel(F::Sides, 0.10);
    for y in [0.1f32, 2.1] { for z in [0.0f32, 0.7] { k.tube([q * 3.12, y, z], [q * 3.24, y, z], 0.09, 6, S::STEEL); } }
    grown_soft(k, &[([q * 3.25, 0.60, 0.35], 0.24), ([q * 2.30, 1.15, 0.30], 0.17), ([q * 1.10, 1.92, 0.10], 0.13), ([0.0, 2.02, 0.0], 0.15), ([-q * 0.42, 1.84, 0.0], 0.05)], 3, 9, bone);
    k.tendons([q * 3.20, 2.20, 0.35], [q * 1.20, 2.04, 0.12], [q * 0.20, 2.14, 0.0], 3, 0.030, if black { S::SINEW_DARK } else { S::SINEW });
    k.part("hangs", [0.0, 1.92, 0.0], |k| {
        k.tube([0.0, 0.06, 0.0], [0.0, -0.62, 0.0], 0.045, 8, S::STEEL);
        k.lathe([0.0, -0.54, 0.0], [0.0, -1.0, 0.0], &[[0.10, 0.0], [0.20, 0.10], [0.62, 0.42], [0.74, 0.46], [0.74, 0.54], [0.60, 0.58]], 12, S::BLACK_IRON);
        k.lathe([0.0, -2.72, 0.0], [0.0, -1.0, 0.0], &[[0.60, 0.0], [0.74, 0.04], [0.74, 0.14], [0.34, 0.34], [0.10, 0.46]], 12, S::BLACK_IRON);
        for i in 0..6 { let (sn, c) = ((i as f32 + 0.5) / 6.0 * std::f32::consts::TAU).sin_cos(); grown(k, &[([sn * 0.66, -1.06, c * 0.66], 0.050), ([sn * 0.74, -1.90, c * 0.74], 0.058), ([sn * 0.66, -2.76, c * 0.66], 0.050)], 6, if i == 4 { S::RUSTED } else { bone }); }
        k.part("glow.lantern", [0.0, -1.92, 0.0], |k| {
            k.lathe([0.0, -0.62, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.30, 0.16], [0.36, 0.56], [0.26, 0.96], [0.08, 1.24]], 12, if black { S::LAMP_COLD } else { S::LAMP_AMBER.lit(1.3) });
            k.lamp([0.0, 0.0, 0.0], if black { [0.80, 0.90, 1.0] } else { [1.0, 0.82, 0.54] }, 30.0);
        });
        // six leaves, each on its upright, that turn and meet
        for i in 0..6 { let deg = i as f32 * 60.0; let (sn, c) = deg.to_radians().sin_cos(); k.part_r(&format!("leaf{i}"), [sn * 0.56, -1.92, c * 0.56], [0.0, deg, 0.0], |k| { k.cube([0.0; 3], [0.62, 1.56, 0.035], S::PLATE_DARK).panel(F::Front, 0.05); k.tube([0.0, -0.82, 0.0], [0.0, 0.82, 0.0], 0.022, 6, S::STEEL); }); }
    });
}
fn hangs_there(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64, n.clock);
    // (the draught of the hall)
    p.turn(rig.bone("hangs"), Vec3::X, 1.4 * stir(c * 0.21, s ^ 1));
    p.turn(rig.bone("hangs"), Vec3::Z, 1.8 * stir(c * 0.17, s ^ 2));
    let b = if n.beat > 0.0 { beat(n).rem_euclid(TAP) } else { TAP * 0.5 };
    let shut = (ease((b - 3.0) / 1.0) * (1.0 - ease((b - 37.0) / 2.0))).max(ease((n.state - 0.3) / 0.4));
    for i in 0..6 { p.turn(rig.bone(&format!("leaf{i}")), Vec3::Y, 82.0 * (1.0 - shut) + 0.8 * stir(c * 0.7, s ^ (5 + i as u64))); }
    p.lamp[lamp_on(rig, "glow.lantern")] *= (1.0 - 0.985 * shut) * (0.95 + 0.05 * stir(c * 1.3, s ^ 4));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It runs from the second in which the house is told so to the one in which it is told that it has stopped; and all that while nobody in it looks, neither she nor her companion.
    #[test]
    fn as_long_as_it_runs_everybody_has_turned_their_back() {
        let spec = Spec::default();
        let rig = MAKE.bones(&spec);
        let s = score(&rig, &spec, &Job { option: 1, seed: 3, ..Default::default() });
        let at = |d: Deed| s.cues.iter().find(|c| c.what == What::Deed(d)).expect("it is done").t;
        let (a, b) = (at(Deed::Serve(1)), at(Deed::Serve(2)));
        assert!(b - a > secs(24.0) && s.long < secs(44.0), "{a} {b} {}", s.long);
        let mut t = a;
        while t < b {
            assert!(s.now(rig.bone("companion"), Dof::RY, t) > 170.0, "her companion looks at {t}");
            for (i, e) in EYES.into_iter().enumerate() { assert!(s.now(rig.bone(&format!("lid{i}")), Dof::Y, t) < -e.2 * 0.95, "eye {i} is open at {t}"); }
            t += 0.5;
        }
    }
}
