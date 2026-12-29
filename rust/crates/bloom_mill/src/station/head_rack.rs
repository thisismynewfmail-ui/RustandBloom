//! The head rack: a chest, open in front, with six faces where the heart would be. One spine for six, and one pump: they breathe together, whether they get
//! on or not. Under every chin hangs a number. What runs along the rail before them, with a lamp and one long finger, is not theirs. It is the house's.
//!
//! `Now::state`: 0, or which place stands forward (the first is 1), chosen, and has not been sent back yet.

use super::throat::{alive, awake, mind, shared, throat_in, with_shared, Limb, Manner, Mood, Throat};
use super::*;
use crate::dice::{mix, stir, Dice};
use crate::kit::{Cast, Id, F, P3, TEXEL};
use crate::paint::{Stuff, Tile};
use crate::rig::{Arm, Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Mat3};

const fn one(id: &'static str, name: &'static str, about: &'static str) -> Choice {
    Choice { id, name, about, takes: takes::HEAD }
}
pub const MAKE: Make = Make {
    id: "rack",
    name: "head rack",
    sort: Sort::Head,
    room: [2.06, 0.59, 2.19],
    options: with_shared![
        one("read", "Look them over", "A lamp in the eyes, a look at the neck, a number."),
        one("chosen", "That one", "It comes forward."),
        one("passed", "Not that one", "It goes back."),
        one("price", "Mark down", "Figure by figure, under its own chin."),
        one("sold", "Sold", "Punched, and the slip goes into the drawer."),
        one("look", "The drawers", "What has been left over."),
    ],
    build,
    habit,
    score,
    view: [1.12, 20.0, 5.0, 3.7],
};
/// What may be said there.
#[rustfmt::skip]
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "read", temper: Temper::Any, text: "It is the same number as yesterday." },
    Line { who: Voice::Head, about: "read", temper: Temper::Any, text: "You have looked at that already." },
    Line { who: Voice::Head, about: "read", temper: Temper::Pleads, text: "Don't read it out. The others can hear." },
    Line { who: Voice::Head, about: "read", temper: Temper::Fights, text: "Take it out of my eye." },
    Line { who: Voice::Head, about: "read", temper: Temper::Talks, text: "Four, one, seven. I could have told you that. Nobody ever asks me; they ask my neck." },
    Line { who: Voice::Head, about: "read", temper: Temper::Fond, text: "It is a kind lamp. I know that it is only a lamp." },
    Line { who: Voice::Head, about: "read", temper: Temper::Numb, text: "Read it." },
    Line { who: Voice::Head, about: "chosen", temper: Temper::Any, text: "Me?" },
    Line { who: Voice::Head, about: "chosen", temper: Temper::Any, text: "I am not heavy. Try. I am not heavy at all." },
    Line { who: Voice::Head, about: "chosen", temper: Temper::Pleads, text: "Is it you? Please let it be you." },
    Line { who: Voice::Head, about: "chosen", temper: Temper::Fights, text: "Look, then. It costs nothing to look." },
    Line { who: Voice::Head, about: "chosen", temper: Temper::Talks, text: "I can count, and sew, and I knew a great many songs. Ask me for one." },
    Line { who: Voice::Head, about: "chosen", temper: Temper::Fond, text: "Take her, beside me. She is afraid of the night in here, and I can wait." },
    Line { who: Voice::Head, about: "chosen", temper: Temper::Numb, text: "If you like." },
    Line { who: Voice::Head, about: "passed", temper: Temper::Any, text: "That's all right." },
    Line { who: Voice::Head, about: "passed", temper: Temper::Any, text: "Another time, then." },
    Line { who: Voice::Head, about: "passed", temper: Temper::Pleads, text: "It was the light. I look better by day. Would you come back by day?" },
    Line { who: Voice::Head, about: "passed", temper: Temper::Fights, text: "You will not find a better one. You will find a cheaper one." },
    Line { who: Voice::Head, about: "passed", temper: Temper::Talks, text: "They nearly always do that. One gets to know the sound of it." },
    Line { who: Voice::Head, about: "passed", temper: Temper::Fond, text: "It was good to stand out for a while, all the same." },
    Line { who: Voice::Head, about: "passed", temper: Temper::Numb, text: "Yes." },
    Line { who: Voice::Head, about: "price", temper: Temper::Any, text: "I can hear the figures. You need not read them out." },
    Line { who: Voice::Head, about: "price", temper: Temper::Pleads, text: "How far down does it go?" },
    Line { who: Voice::Head, about: "price", temper: Temper::Fights, text: "Put it up again." },
    Line { who: Voice::Head, about: "price", temper: Temper::Talks, text: "That is less than yesterday. I was a hundred and ten once, with legs." },
    Line { who: Voice::Head, about: "price", temper: Temper::Fond, text: "It's all right. Now there will be somebody who can afford it." },
    Line { who: Voice::Head, about: "price", temper: Temper::Numb, text: "It goes down. That is what it does." },
    Line { who: Voice::Head, about: "sold", temper: Temper::Any, text: "Me? It is me?" },
    Line { who: Voice::Head, about: "sold", temper: Temper::Pleads, text: "Which of us? Oh. Oh." },
    Line { who: Voice::Head, about: "sold", temper: Temper::Fights, text: "I was never for sale. Write that on the ticket." },
    Line { who: Voice::Head, about: "sold", temper: Temper::Talks, text: "You must breathe without me, then. I shall go on counting it for a while." },
    Line { who: Voice::Head, about: "sold", temper: Temper::Fond, text: "Good-bye. No, you. All of you. Good-bye." },
    Line { who: Voice::Head, about: "sold", temper: Temper::Numb, text: "That was one of us. Was it me?" },
];

/// Where the necks end: from the right hand of whoever stands before it, the lower row first.
pub const SIX: [P3; 6] = [[-0.644, 0.7875, -0.019], [0.0, 0.7875, -0.019], [0.644, 0.7875, -0.019], [-0.644, 1.519, -0.019], [0.0, 1.519, -0.019], [0.644, 1.519, -0.019]];
/// How far a place comes out, and how high the reader's foot is.
const OUT: f32 = 0.14;
const RAIL: P3 = [1.0, 2.105, -0.285];

// ------------------------------------------------------------------------------------------------ small things

/// A drum with the ten figures round it, its axle along x: 3 cm wide, 5 cm from its axle to its rim. So many degrees show a figure: [`figure`].
pub(super) fn drum(k: &mut Bench, m: Stuff, ink: [u8; 4]) -> Cast {
    const FINE: f32 = 0.16;
    k.cast(|k| {
        k.within(Affine3A::from_scale(Vec3::splat(FINE)), |k| {
            let (side, half) = (6.0 * TEXEL, 2.5 * TEXEL);
            let r = side / (2.0 * 18f32.to_radians().sin());
            let ring = |x: f32| Bench::round(Vec3::X * x, Vec3::X, r, 10);
            k.skin(&[ring(-half), ring(half)], [false, false], m).draw(F::Skin, |t, _| {
                for n in 0..10 {
                    let mut g = Tile::blank(3, 5, m);
                    g.write(0, 0, &n.to_string(), 1, ink);
                    let j = (n + 4) % 10;
                    for row in 0..5 { for col in 0..3 { if g.get(col, row)[3] > 0 { t.put(j * 6 + row, 1 + col, ink); } } }
                    // (a fold between one figure and the next)
                    for v in 0..t.h { t.lift(j * 6 + 5, v, -1.8); }
                }
            });
        });
    })
}
/// How far such a drum is turned that shows a figure.
pub(super) fn figure(n: f32) -> f32 {
    n * 36.0
}
/// The `i`-th figure of four, the thousands first.
pub(super) fn digit(v: f32, i: usize) -> f32 {
    ((v.clamp(0.0, 9999.0).round() as u32) / [1000, 100, 10, 1][i] % 10) as f32
}

/// An arm for small work, without hoses: two pairs of thin rods, pins, a spring, as a lamp has on a draughtsman's table. What is at its wrist is made by
/// `hand`, along -y, its front at -z. `l`: upper arm, forearm, from the wrist to the business end; `h` how thick its joints are.
#[allow(clippy::too_many_arguments)]
pub(super) fn thin(k: &mut Bench, name: &str, at: P3, deg: P3, l: [f32; 3], h: f32, rod: Stuff, pin: Stuff, hand: impl FnOnce(&mut Bench)) -> usize {
    let foot = k.bone_r(&format!("{name}.foot"), at, deg);
    let lift = h * 1.6;
    let part = |k: &mut Bench, on: Id, what: &str, at: P3| k.on(on, |k| k.bone(&format!("{name}.{what}"), at));
    let upper = part(k, foot, "upper", [0.0, lift, 0.0]);
    let fore = part(k, upper, "fore", [0.0, l[0], 0.0]);
    let wrist = part(k, fore, "wrist", [0.0, l[1], 0.0]);
    let tool = part(k, wrist, "tool", [0.0; 3]);
    k.on(foot, |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[h * 1.1, -0.01], [h * 1.1, h * 0.4], [h * 0.6, h * 0.7]], 8, pin);
        for s in [-1.0f32, 1.0] { k.beam([s * h * 0.7, h * 0.3, 0.0], [s * h * 0.7, lift + h * 0.3, 0.0], h * 0.22, h * 0.7, rod); }
    });
    for (b, long, t) in [(upper, l[0], h), (fore, l[1], h * 0.8)] {
        k.on(b, |k| {
            k.tube([-t * 0.95, 0.0, 0.0], [t * 0.95, 0.0, 0.0], t * 0.42, 7, pin);
            for s in [-1.0f32, 1.0] { k.tube([s * t * 0.42, -t * 0.3, 0.0], [s * t * 0.42, long + t * 0.1, 0.0], t * 0.23, 5, rod); }
            k.tube([-t * 0.6, long * 0.55, 0.0], [t * 0.6, long * 0.55, 0.0], t * 0.16, 5, pin);
        });
    }
    // what pulls it back up again whenever it is let go
    k.on(upper, |k| { k.tube([0.0, l[0] * 0.10, h * 0.42], [0.0, l[0] * 0.46, h * 0.36], h * 0.24, 6, S::COIL); k.tube([0.0, l[0] * 0.44, h * 0.36], [0.0, l[0] * 0.96, h * 0.10], h * 0.07, 4, S::STEEL); });
    k.on(wrist, |k| { k.tube([-h * 0.7, 0.0, 0.0], [h * 0.7, 0.0, 0.0], h * 0.36, 7, pin); });
    k.on(tool, hand);
    k.arms.push(Arm { name: name.into(), foot, upper, fore, wrist, tool, lift, lead: 0.0, l1: l[0], l2: l[1], l3: l[2], bend: 1.0, fingers: vec![], home: (Vec3::new(0.0, l[0], -l[1] * 0.5), Vec3::Y), free: false });
    k.arms.len() - 1
}
/// A vertebra that costs little: a body and three spurs.
pub(super) fn little_bone(k: &mut Bench, m: Stuff) -> Cast {
    k.cast(|k| {
        k.lathe([0.0, -0.44, 0.0], [0.0, 1.0, 0.0], &[[0.43, 0.0], [0.29, 0.30], [0.29, 0.56], [0.43, 0.88]], 6, m);
        k.gut(&[(Vec3::new(0.0, 0.05, 0.24), 0.17), (Vec3::new(0.0, -0.10, 0.62), 0.10), (Vec3::new(0.0, -0.36, 0.98), 0.003)], 4, m);
        for s in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(s * 0.26, 0.05, 0.08), 0.14), (Vec3::new(s * 0.88, 0.02, 0.28), 0.003)], 4, m); }
    })
}
/// Such bones along a line, their spurs towards `back`, so wide at each end.
pub(super) fn little_spine(k: &mut Bench, path: &[P3], back: P3, from: f32, to: f32, m: Stuff) {
    let one = little_bone(k, m);
    let pts: Vec<Vec3> = path.iter().map(|p| Vec3::from(*p)).collect();
    let long: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let mut s = 0.0;
    while s < long {
        let w = from + (to - from) * s / long;
        let (c, d) = crate::shapes::along(&pts, s + w * 0.44);
        let b = Vec3::from(back);
        let z = (b - d * b.dot(d)).normalize_or(crate::kit::across(d).0);
        k.put(&one, Affine3A::from_mat3_translation(Mat3::from_cols(d.cross(z), d, z) * Mat3::from_diagonal(Vec3::new(w, w * 0.92, w)), c));
        s += w * 0.90;
    }
    k.pipe(path, from.min(to) * 0.24, 5, S::SINEW_DARK);
}

// ------------------------------------------------------------------------------------------------ how it is made

/// What it is dressed in, by house and by how poor the street is.
struct Dress { bone: Stuff, case: Stuff, front: Stuff, pin: Stuff, lamp: Stuff, glow: [f32; 3], card: Stuff }
fn dress(s: &Spec) -> Dress {
    let poor = s.variant == 1;
    if s.house == 1 {
        Dress { bone: S::BLACK_IRON, case: S::PLATE_DARK, front: S::BLACK_IRON, pin: S::STEEL, lamp: S::LAMP_COLD, glow: [0.62, 0.84, 1.0], card: S::ENAMEL.lit(0.80).rust(0.0, 3.0) }
    } else {
        Dress { bone: S::BONE, case: if poor { S::PLATE_RUST } else { S::PLATE_DARK }, front: if poor { S::RUSTED } else { S::ENAMEL_GREEN.rust(0.0, 5.0) }, pin: S::BRASS, lamp: S::LAMP_AMBER, glow: [1.0, 0.66, 0.30], card: S::ENAMEL.rust(if poor { 0.10 } else { 0.0 }, 3.0) }
    }
}

fn build(k: &mut Bench, s: &Spec) {
    let w = dress(s);
    let poor = s.variant == 1;
    // ---- the foot of it: two stacks of drawers, and between them what pumps
    k.stand([0.0, 0.0, 0.02], [2.02, 0.05, 0.54], S::BLACK_IRON);
    k.stand([0.0, 0.05, 0.035], [1.90, 0.045, 0.45], w.case);
    k.stand([0.0, 0.455, 0.035], [1.90, 0.055, 0.45], w.case).band(F::Sides, 0.0, 0.03, w.pin);
    k.both(|k| {
        k.stand([0.925, 0.09, 0.035], [0.05, 0.37, 0.43], w.case);
        k.stand([0.385, 0.09, 0.035], [0.03, 0.37, 0.43], w.case);
        k.stand([0.655, 0.265, 0.035], [0.51, 0.02, 0.42], S::BLACK_IRON);
        k.stand([0.655, 0.09, 0.235], [0.51, 0.37, 0.02], S::BLACK_IRON);
    });
    k.stand([0.0, 0.09, 0.155], [0.74, 0.37, 0.18], S::SOOTED);
    k.block([0.0, 0.0, 0.02], [2.02, 2.19, 0.54]);
    for i in 0..4 { drawer(k, i, &w); }
    pump(k, &w);
    // ---- the spine for all six
    little_spine(k, &[[0.0, 0.46, 0.235], [0.0, 0.95, 0.262], [0.0, 1.45, 0.240], [0.0, 1.85, 0.250], [0.0, 2.10, 0.165], [0.0, 2.26, 0.05]], [0.0, 0.0, 1.0], 0.150, 0.110, w.bone);
    // (it had a neck of its own once: that has been closed with a lid, and four screws)
    k.lathe([0.0, 2.235, 0.070], [0.0, 0.75, -0.62], &[[0.060, 0.0], [0.074, 0.010], [0.074, 0.030], [0.050, 0.042]], 9, S::STEEL);
    k.pipe(&[[0.045, 2.245, 0.03], [0.09, 2.30, 0.06], [0.10, 2.20, 0.17], [0.05, 1.96, 0.26]], 0.013, 6, S::HOSE);
    // ---- its ribs: four a side to a row, in two halves that open when it draws breath
    for r in 0..2 {
        for (n, q) in [("l", 1.0f32), ("r", -1.0)] {
            let y = [0.98, 1.70][r];
            k.part(&format!("chest{r}{n}"), [0.0, y, 0.235], |k| for i in 0..4 {
                let v = -0.235 + i as f32 * 0.182;
                let b = |x: f32, y: f32, z: f32, r: f32| (Vec3::new(q * x, v + y, z), r);
                // (one is missing where nobody pays for a new one)
                if poor && r == 1 && q < 0.0 && i == 2 { k.gut(&[b(0.03, 0.05, 0.0, 0.028), b(0.28, 0.095, 0.045, 0.026), b(0.40, 0.085, 0.045, 0.010)], 5, w.bone); continue; }
                // they leave the spine upwards, come down round the side, and their ends look for the middle again; the lowest are the shortest
                let l = [0.90f32, 1.0, 1.0, 0.93][i];
                k.gut(&[b(0.03, 0.035, 0.0, 0.027), b(0.27, 0.098, 0.046, 0.030), b(0.62, 0.070, 0.036, 0.031), b(0.90, -0.022, -0.075, 0.028), b(1.005 - 0.02 * (1.0 - l), -0.092, -0.240, 0.023), b(0.985, -0.130, -0.420 * l, 0.017), b(0.870, -0.128, -0.545 * l, 0.004)], 6, w.bone);
            });
        }
    }
    // ---- what they sit on: a collar bone to a row, with the oil that comes along it, and an upright between neighbours
    for y in [0.632f32, 1.363] {
        k.gut(&[(Vec3::new(-0.965, y - 0.02, 0.10), 0.022), (Vec3::new(-0.60, y - 0.005, 0.115), 0.036), (Vec3::new(-0.14, y + 0.01, 0.175), 0.050), (Vec3::new(0.14, y + 0.01, 0.175), 0.050), (Vec3::new(0.60, y - 0.005, 0.115), 0.036), (Vec3::new(0.965, y - 0.02, 0.10), 0.022)], 7, w.bone);
        k.pipe(&[[0.70, y + 0.045, 0.105], [0.36, y + 0.062, 0.150], [0.05, y + 0.085, 0.215], [-0.05, y + 0.085, 0.215], [-0.36, y + 0.062, 0.150], [-0.70, y + 0.045, 0.105]], 0.016, 6, S::HOSE);
        for x in [-0.322f32, 0.322] { k.gut(&[(Vec3::new(x, y, 0.145), 0.026), (Vec3::new(x, y + 0.26, 0.185), 0.018), (Vec3::new(x, y + 0.52, 0.13), 0.015), (Vec3::new(x, y + 0.625, -0.10), 0.012), (Vec3::new(x, y + 0.622, -0.268), 0.009)], 5, w.bone); }
        // the bar their lamps are on
        k.tube([-0.985, y + 0.622, -0.268], [0.985, y + 0.622, -0.268], 0.009, 6, w.pin);
    }
    // ---- four thin uprights, a shoulder girdle, and the rail
    k.both(|k| {
        k.beam([0.985, 0.49, -0.215], [0.985, 2.10, -0.262], 0.020, 0.020, S::IRON);
        k.beam([0.90, 0.49, 0.225], [0.90, 2.10, 0.13], 0.024, 0.024, S::IRON);
        k.beam([0.985, 2.09, -0.262], [0.90, 2.09, 0.13], 0.026, 0.026, S::IRON);
    });
    k.both(|k| { k.gut(&[(Vec3::new(0.0, 2.085, 0.170), 0.050), (Vec3::new(0.20, 2.120, 0.120), 0.042), (Vec3::new(0.52, 2.175, 0.035), 0.034), (Vec3::new(0.82, 2.205, -0.070), 0.034), (Vec3::new(0.99, 2.185, -0.190), 0.040), (Vec3::new(1.015, 2.120, -0.270), 0.030)], 7, w.bone); });
    for x in [-0.52f32, 0.0, 0.52] { k.gut(&[(Vec3::new(x, if x == 0.0 { 2.10 } else { 2.17 }, if x == 0.0 { 0.12 } else { 0.03 }), 0.020), (Vec3::new(x, 2.185, -0.12), 0.015), (Vec3::new(x, 2.160, -0.272), 0.012)], 5, w.bone); }
    k.ibeam([-1.03, 2.135, RAIL[2]], [1.03, 2.135, RAIL[2]], 0.045, 0.050, S::BLACK_IRON);
    // ---- six places, one like another
    let figures = drum(k, w.card.rust(0.0, 3.0), [26, 22, 20, 255]);
    for (n, q) in SIX.into_iter().enumerate() { place(k, n, q, &w, &figures, s.house); }
    reader(k, &w, s);
    if poor {
        // it has been moved, and one end of it let down on somebody's foot
        k.pipe(&[[0.99, 0.70, -0.24], [0.97, 1.02, -0.27], [0.90, 1.36, 0.22]], 0.010, 5, S::WEBBING);
        k.pipe(&[[-0.93, 1.92, 0.15], [-0.60, 2.17, 0.02], [-0.42, 2.18, 0.05]], 0.012, 5, S::HIDE);
        k.cube_r([0.80, 0.022, -0.16], [0.20, 0.05, 0.16], [0.0, 14.0, 0.0], S::HIDE);
    }
}
/// A drawer, and what has been left over from those who are not here any more.
fn drawer(k: &mut Bench, i: usize, w: &Dress) {
    let (x, y) = ([0.655f32, -0.655, 0.655, -0.655][i], [0.10f32, 0.10, 0.285, 0.285][i]);
    k.part(&format!("drawer{i}"), [x, y, -0.19], |k| {
        k.stand([0.0, 0.0, -0.008], [0.49, 0.16, 0.022], w.front).panel(F::Front, 0.03);
        k.cube([0.0, 0.012, 0.19], [0.47, 0.012, 0.37], S::IRON);
        for q in [-1.0f32, 1.0] { k.cube([q * 0.232, 0.055, 0.19], [0.010, 0.09, 0.37], S::IRON); }
        k.cube([0.0, 0.055, 0.372], [0.47, 0.09, 0.010], S::IRON);
        // a cup to pull it by, and a card
        k.gut(&[(Vec3::new(-0.055, 0.092, -0.016), 0.009), (Vec3::new(-0.050, 0.080, -0.046), 0.008), (Vec3::new(0.050, 0.080, -0.046), 0.008), (Vec3::new(0.055, 0.092, -0.016), 0.009)], 5, w.pin);
        k.cube([0.0, 0.128, -0.021], [0.13, 0.035, 0.006], w.card);
        match i {
            0 => for a in 0..5 { for b in 0..3 { if (a * 3 + b * 5) % 7 == 3 { continue; } k.lathe([-0.17 + a as f32 * 0.085, 0.018, 0.06 + b as f32 * 0.11], [0.0, 1.0, if (a + b) % 4 == 1 { -0.7 } else { 0.0 }], &[[0.024, 0.0], [0.030, 0.020], [0.012, 0.047]], 6, S::SHELL).clad(F::Ends, S::GLASS); } },
            1 => for a in 0..4 { k.cube_r([-0.15 + a as f32 * 0.10, 0.045, 0.12 + (a % 2) as f32 * 0.09], [0.075, 0.006, 0.12], [8.0 * a as f32, 31.0 * a as f32 - 40.0, 5.0], w.card); k.pipe(&[[-0.15 + a as f32 * 0.10, 0.05, 0.10], [-0.10 + a as f32 * 0.10, 0.07, 0.02], [-0.17 + a as f32 * 0.09, 0.025, 0.05]], 0.003, 3, S::COPPER); },
            2 => for a in 0..4 { let c = [-0.14 + a as f32 * 0.095, 0.05, 0.11 + (a * 2 % 3) as f32 * 0.06]; k.lathe(c, [0.3, 1.0, 0.2], &[[0.012, -0.03], [0.040, -0.016], [0.045, 0.004], [0.020, 0.022]], 6, [S::HIDE, S::COPPER, S::NEST, S::HIDE][a]); },
            _ => for a in 0..3 { k.gut(&(0..7).map(|j| { let q = (j as f32 / 6.0 - 0.5) * 2.6; (Vec3::new(-0.13 + a as f32 * 0.13 + q.sin() * 0.055, 0.035, 0.20 - q.cos() * 0.075), 0.010) }).collect::<Vec<_>>(), 4, S::STEEL); for j in 0..5 { let q = (j as f32 / 4.0 - 0.5) * 2.2; k.cube([-0.13 + a as f32 * 0.13 + q.sin() * 0.055, 0.053, 0.20 - q.cos() * 0.075], [0.015, 0.022, 0.012], S::SHELL); } },
        }
    });
}
/// What they are all fed from: two bags that fill and empty, and three glasses on which one sees how much there is.
fn pump(k: &mut Bench, w: &Dress) {
    for (i, x) in [0.172f32, -0.172].into_iter().enumerate() {
        k.part(&format!("bag{i}"), [x, 0.27, -0.03], |k| {
            k.gut(&[(Vec3::new(-x * 0.16, 0.185, 0.03), 0.030), (Vec3::new(-x * 0.08, 0.135, 0.01), 0.060), (Vec3::new(0.0, 0.05, 0.0), 0.096), (Vec3::new(x * 0.03, -0.05, 0.0), 0.106), (Vec3::new(0.0, -0.125, 0.0), 0.080), (Vec3::new(-x * 0.10, -0.170, 0.0), 0.034)], 9, S::SINEW);
            for (a, y) in [(0.7f32, 0.06f32), (-0.5, 0.0), (0.2, -0.06)] { k.gut(&[(Vec3::new(a * 0.05 - 0.05, y + 0.06, -0.080), 0.004), (Vec3::new(a * 0.05, y, -0.106), 0.009), (Vec3::new(a * 0.05 + 0.04, y - 0.07, -0.090), 0.004)], 4, S::SINEW_DARK); }
        });
    }
    k.gut(&[(Vec3::new(0.0, 0.40, 0.04), 0.050), (Vec3::new(0.0, 0.47, 0.12), 0.055), (Vec3::new(0.0, 0.58, 0.20), 0.045), (Vec3::new(0.0, 0.66, 0.225), 0.030)], 7, S::GULLET);
    for (i, x) in [0.335f32, 0.0, -0.335].into_iter().enumerate() {
        k.cube([x, 0.275, -0.160], [0.075, 0.335, 0.030], S::BLACK_IRON);
        k.cube([x, 0.275, -0.177], [0.040, 0.290, 0.008], w.lamp.lit(0.8));
        for y in [0.110f32, 0.440] { k.tube([x, y - 0.018, -0.190], [x, y + 0.018, -0.190], 0.030, 8, w.pin); }
        for q in [-1.0f32, 1.0] { k.tube([x + q * 0.026, 0.11, -0.196], [x + q * 0.026, 0.44, -0.196], 0.005, 4, w.pin); }
        // (its joint is at its foot: so it grows)
        k.part(&format!("oil{i}"), [x, 0.128, -0.189], |k| { k.stand([0.0, 0.0, 0.0], [0.040, 0.290, 0.012], S::OIL); });
    }
}
/// A place: a tongue of bone that comes out of the collar bone, the throat on it, a number under it, a lamp over it.
fn place(k: &mut Bench, n: usize, q: P3, w: &Dress, figures: &Cast, house: u8) {
    let row = if n < 3 { 0.632 } else { 1.363 };
    k.lathe([q[0], q[1] - 0.128, 0.055], [0.0, 0.0, 1.0], &[[0.030, 0.0], [0.040, 0.012], [0.040, 0.050], [0.032, 0.062]], 8, S::IRON);
    k.tube([q[0], q[1] - 0.128, 0.08], [q[0], row, 0.13], 0.020, 5, w.bone);
    let slide = k.bone(&format!("slide{n}"), q);
    k.on(slide, |k| {
        k.gut(&[(Vec3::new(0.0, -0.100, -0.025), 0.034), (Vec3::new(0.0, -0.127, 0.03), 0.026), (Vec3::new(0.0, -0.128, 0.16), 0.022), (Vec3::new(0.0, -0.126, 0.245), 0.026)], 6, w.bone);
        throat_in(k, n, [0.0; 3], false, house);
        let st = k.bones.iter().rposition(|b| b.name == format!("seat{n}")).expect("it has just been made") as Id;
        // what feeds it: from under the neck up to the nape
        k.on(st, |k| { k.gut(&[(Vec3::new(0.012, -0.125, 0.035), 0.013), (Vec3::new(0.040, -0.115, 0.130), 0.014), (Vec3::new(0.046, -0.020, 0.222), 0.014), (Vec3::new(0.026, 0.066, 0.222), 0.014), (Vec3::new(0.0, 0.086, 0.186), 0.017)], 6, S::HOSE); });
        // two hooks, and the number on them
        for x in [-0.070f32, 0.070] { k.gut(&[(Vec3::new(x, -0.100, -0.055), 0.006), (Vec3::new(x, -0.112, -0.190), 0.006), (Vec3::new(x, -0.132, -0.224), 0.005), (Vec3::new(x, -0.122, -0.238), 0.003)], 4, S::STEEL); }
        k.part(&format!("ticket{n}"), [0.0, -0.126, -0.215], |k| {
            for (y, h) in [(-0.016f32, 0.036f32), (-0.088, 0.034)] { k.cube([0.0, y, 0.0], [0.215, h, 0.010], w.card); }
            for x in [-1.0f32, 1.0] { k.cube([x * 0.087, -0.0525, 0.0], [0.041, 0.040, 0.010], w.card); }
            k.tube([-0.092, -0.0525, 0.052], [0.092, -0.0525, 0.052], 0.006, 5, w.pin);
            for x in [-1.0f32, 1.0] { k.cube([x * 0.088, -0.0525, 0.030], [0.005, 0.060, 0.056], w.pin); }
            for i in 0..4 { k.part(&format!("num{n}{i}"), [0.0485 - 0.0323 * i as f32, -0.0525, 0.052], |k| k.put(figures, Affine3A::IDENTITY)); }
        });
    });
    // its lamp: a hood on the bar, over the brow
    k.part(&format!("strip{n}"), [q[0], row + 0.622, -0.268], |k| {
        k.hull([[-0.115, -0.022, -0.028], [0.115, -0.022, -0.028], [0.115, -0.030, 0.030], [-0.115, -0.030, 0.030], [-0.100, 0.016, -0.012], [0.100, 0.016, -0.012], [0.100, 0.016, 0.012], [-0.100, 0.016, 0.012]], S::BLACK_IRON);
        k.cube([0.0, -0.030, 0.0], [0.190, 0.012, 0.030], w.lamp);
        k.lamp([0.0, -0.07, -0.04], w.glow, 0.95);
    });
}
/// Where the reader's wrist is when it has nothing to do: at the end of the rail, hanging like a sleeve. (What it looks with is a part of its own, that is led; the arm
/// goes after it.)
const HANGS: Vec3 = Vec3::new(RAIL[0], 0.800, RAIL[2] - 0.075);
/// What goes along the rail: a carriage, a thin arm, a lamp in a hood with a lens in the middle of it, and one long finger.
fn reader(k: &mut Bench, w: &Dress, s: &Spec) {
    let (hood, inside) = if s.house == 1 { (S::BLACK_IRON, S::STEEL) } else { (S::ENAMEL_GREEN.rust(0.0, 4.0), S::ENAMEL.rust(0.0, 4.0)) };
    k.part("lens", HANGS.into(), |k| {
        k.lathe([0.0, 0.016, 0.0], [0.0, -1.0, 0.0], &[[0.016, 0.0], [0.024, 0.020], [0.024, 0.050], [0.058, 0.098], [0.062, 0.118]], 9, hood);
        k.lathe([0.0, -0.098, 0.0], [0.0, -1.0, 0.0], &[[0.059, 0.0], [0.030, 0.004]], 9, inside);
        k.lathe([0.0, -0.080, 0.0], [0.0, -1.0, 0.0], &[[0.033, 0.0], [0.033, 0.036], [0.022, 0.045]], 9, S::GLASS);
        k.part("lens.lamp", [0.0, -0.100, 0.0], |k| { k.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[0.052, 0.000], [0.052, 0.008], [0.036, 0.010]], 10, w.lamp); k.lamp([0.0, -0.05, 0.0], w.glow, 1.10); });
        // two leaves before the lens
        for (i, q) in [1.0f32, -1.0].into_iter().enumerate() { k.part(&format!("blink{i}"), [q * 0.034, -0.120, 0.0], |k| { k.cube([-q * 0.017, -0.004, 0.0], [0.034, 0.004, 0.058], S::STEEL); }); }
        // a pad of slips on its back, and the top one, which comes off
        k.cube([0.0, -0.022, 0.034], [0.058, 0.080, 0.016], w.pin);
        k.cube([0.0, -0.024, 0.044], [0.052, 0.074, 0.008], w.card);
        // the finger: folded back along the arm, until there is a chin
        k.part("tip.claw", [0.0, 0.010, -0.040], |k| {
            k.tube([-0.016, 0.0, 0.0], [0.016, 0.0, 0.0], 0.012, 6, w.pin);
            k.gut(&[(Vec3::ZERO, 0.0090), (Vec3::new(0.0, -0.085, -0.075), 0.0095), (Vec3::new(0.0, -0.185, -0.145), 0.0085), (Vec3::new(0.0, -0.285, -0.150), 0.0065), (Vec3::new(0.0, -0.345, -0.118), 0.0015)], 5, if s.house == 1 { S::STEEL } else { S::BONE });
        });
        // and a thumb to it, that bites
        k.part("tip.bite", [0.0, 0.000, -0.026], |k| {
            k.tube([-0.012, 0.0, 0.0], [0.012, 0.0, 0.0], 0.010, 6, w.pin);
            k.gut(&[(Vec3::ZERO, 0.008), (Vec3::new(0.0, -0.110, -0.052), 0.009), (Vec3::new(0.0, -0.235, -0.070), 0.007), (Vec3::new(0.0, -0.312, -0.092), 0.005)], 5, S::STEEL);
            k.cube([0.0, -0.318, -0.095], [0.020, 0.022, 0.014], S::BLADE);
        });
        k.part("slip", [0.0, -0.024, 0.0495], |k| { k.cube([0.0; 3], [0.050, 0.072, 0.0022], w.card).draw(F::Sides, |t, _| { for v in 0..t.h { t.lift(0, v, -1.0); } }); });
    });
    // (made after what it goes after: an arm asks where that is just then)
    let car = k.part("car", RAIL, |k| {
        k.cube([0.0, 0.0, 0.0], [0.13, 0.035, 0.085], S::IRON);
        for q in [-1.0f32, 1.0] { k.cube([0.0, 0.035, q * 0.038], [0.10, 0.07, 0.010], S::IRON); for x in [-0.035f32, 0.035] { k.tube([x, 0.038, q * 0.020], [x, 0.038, q * 0.050], 0.016, 6, w.pin); } }
    });
    let a = k.on(car, |k| thin(k, "reader", [0.0, -0.015, 0.0], [180.0, 0.0, 0.0], [0.66, 0.64, 0.02], 0.036, S::BLACK_IRON, w.pin, |k| { k.tube([0.0, 0.004, 0.0], [0.0, -0.022, 0.0], 0.012, 6, S::STEEL); }));
    k.arms[a].bend = -1.0;
    k.at_home(a, [0.0, 1.20, 0.07], [0.0, 1.0, 0.0]);
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// Breath, so many a minute: in a little quicker than out, and a rest between two.
pub(super) fn breath(clock: f32, a_minute: f32) -> f32 {
    let u = (clock * a_minute / 60.0).rem_euclid(1.0);
    let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    s(u / 0.38) * (1.0 - s((u - 0.42) / 0.46))
}
/// Its parts by number: every place has the same ones in the same order.
#[derive(Clone, Copy)]
struct Parts { slide: Id, ticket: Id, num: Id, strip: Id, step: Id }
impl Parts {
    fn of(r: &Rig) -> Parts {
        let slide = r.bone("slide0");
        Parts { slide, ticket: r.bone("ticket0"), num: r.bone("num00"), strip: r.bone("strip0"), step: r.bone("slide1") - slide }
    }
    fn at(&self, first: Id, n: usize) -> Id {
        first + self.step * n as Id
    }
}
/// The lamp on a part.
fn lamp_of(r: &Rig, b: Id) -> usize {
    r.lamps.iter().position(|l| l.bone == b).unwrap_or(0)
}
/// How far a place that stands forward turns to look at somebody there.
fn faces(n: usize, who: Vec3) -> f32 {
    let d = who - Vec3::from(SIX[n]);
    (-d.x).atan2((-d.z).max(0.2)).to_degrees().clamp(-35.0, 35.0)
}
/// How high the lower edge of a chin is above the end of the neck, and how far before the neck the face is.
fn chin(m: &Mind) -> [f32; 2] {
    match m.class { 0 => [0.004, -0.205], 1 => [0.030, -0.205], 3 => [0.004, -0.262], 4 => [0.400, -0.190], _ => [0.010, -0.225] }
}
/// How bright the lamps over the places are: by day, when one of them stands forward, and the others then.
const LIT: [f32; 3] = [0.62, 1.40, 0.22];

// ------------------------------------------------------------------------------------------------ the reader

/// The reader, led through the room by its lens: where its wrist is, how far it has lifted its head (0 hangs down, -90 looks level at them) and to which side it is turned.
#[derive(Clone, Copy)]
struct Reader { car: Id, lens: Id, claw: Id, bite: Id, blink: [Id; 2], lamp: usize, t: f32 }
/// How far the finger is folded back when it is not wanted, and how the two stand when it is: this far before the wrist its tip is then, and this far below.
const FOLDED: f32 = 138.0;
const FINGER: f32 = -10.0;
const TIP: [f32; 2] = [0.309, 0.216];
impl Reader {
    fn of(rig: &Rig) -> Reader {
        Reader { car: rig.bone("car"), lens: rig.bone("lens"), claw: rig.bone("tip.claw"), bite: rig.bone("tip.bite"), blink: [rig.bone("blink0"), rig.bone("blink1")], lamp: lamp_of(rig, rig.bone("lens.lamp")), t: 0.0 }
    }
    /// From now on it does what the score says.
    fn mine(self, s: &mut Score) -> Reader {
        for b in [self.car, self.lens, self.claw, self.bite, self.blink[0], self.blink[1]] { s.mine(b); }
        s.mine_lamp(self.lamp);
        for d in [Dof::RX, Dof::RY, Dof::RZ, Dof::X, Dof::Y, Dof::Z] { s.set(self.lens, d, 0.0); }
        s.set(self.claw, Dof::RX, FOLDED);
        s.set(self.bite, Dof::RX, FOLDED + 12.0);
        s.lamp(self.lamp, 0.0, 0.0, 0.12);
        self
    }
    /// It goes there with its wrist, and looks so. The carriage goes before it, a little.
    fn to(&mut self, s: &mut Score, at: Vec3, look: [f32; 2], long: f32, e: Ease) {
        let d = at - HANGS;
        s.go(self.car, Dof::X, (self.t - 0.06).max(0.0), long, d.x, e);
        for (f, v) in [(Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z), (Dof::RX, look[0]), (Dof::RY, look[1])] { s.go(self.lens, f, self.t, long, v, e); }
        self.t += long;
    }
    /// The same with a swing outwards on the way, so that it passes nobody's nose too near.
    fn round(&mut self, s: &mut Score, at: Vec3, look: [f32; 2], long: f32, out: f32) {
        let (t, d) = (self.t, at - HANGS);
        let z = s.now(self.lens, Dof::Z, t);
        self.to(s, at, look, long, Ease::Soft);
        let mid = z.min(d.z) - out;
        s.go(self.lens, Dof::Z, t, long * 0.45, mid, Ease::Soft);
        s.go(self.lens, Dof::Z, t + long * 0.45, long * 0.55, d.z, Ease::Soft);
    }
    fn lamp(&self, s: &mut Score, long: f32, to: f32) {
        s.lamp(self.lamp, self.t, long, to);
    }
    fn claw(&self, s: &mut Score, long: f32, deg: f32, e: Ease) {
        s.go(self.claw, Dof::RX, self.t, long, deg, e);
    }
    /// The leaves before the lens shut and open.
    fn blinks(&self, s: &mut Score, t: f32) {
        for (i, q) in self.blink.into_iter().zip([1.0f32, -1.0]) { s.go(i, Dof::X, t, 0.05, -q * 0.034 + q * 0.017 * 0.0, Ease::Hit); s.go(i, Dof::X, t + 0.07, 0.10, 0.0, Ease::Soft); }
    }
    /// Back to the end of the rail, folded up as it was.
    fn home(&mut self, s: &mut Score, long: f32) {
        self.claw(s, long * 0.5, FOLDED, Ease::Snap);
        s.go(self.bite, Dof::RX, self.t, long * 0.4, FOLDED + 12.0, Ease::Snap);
        self.lamp(s, long, 0.12);
        self.round(s, HANGS, [0.0, 0.0], long, 0.16);
    }
    /// How long it takes to run as far as that.
    fn way(&self, s: &Score, x: f32) -> f32 {
        0.42 + (s.now(self.lens, Dof::X, self.t) + HANGS.x - x).abs() * 0.36
    }
}
/// Where the reader's wrist is when the tip of its finger is there.
fn reach_with_finger(tip: Vec3) -> Vec3 {
    tip + Vec3::new(0.0, TIP[1], -TIP[0])
}

/// It comes along with its lamp and looks at somebody: into the eyes, and at the number on the neck, or the other way round; and writes it down under them. Says when it leaves them. `heard`: by
/// whoever is there, and not only seen.
#[allow(clippy::too_many_arguments)]
fn reads(s: &mut Score, rig: &Rig, r: &mut Reader, n: usize, m: &Mind, cruel: f32, k: f32, out: f32, heard: bool) -> f32 {
    let q = Parts::of(rig);
    let (seat, ticket) = (rig.bone(["seat0", "seat1", "seat2", "seat3", "seat4", "seat5"][n]), q.at(q.ticket, n));
    let p = Vec3::from(SIX[n]) + Vec3::Z * -out;
    let c = chin(m);
    let side = if n % 3 == 1 { s.dice.sign() } else if n % 3 == 0 { 1.0 } else { -1.0 };
    // (its finger's tip is under the chin, a little behind the face; and it does not stand quite before it)
    let under = p + Vec3::new(side * 0.012, c[0] - 0.010, c[1] + 0.052);
    let before = reach_with_finger(under) + Vec3::new(side * 0.055, 0.0, 0.0);
    let spot = Spot::On(seat, Vec3::new(0.0, 0.2, -0.2));
    let eyes_first = s.dice.chance(0.62);
    let misreads = s.dice.chance(0.18);
    let mut steps: Vec<bool> = if eyes_first { vec![true, false] } else { vec![false, true] };
    if misreads { let again = steps[s.dice.below(2)]; steps.push(again); }
    // ---- it runs there
    let far = r.way(s, before.x) * k;
    r.lamp(s, far, 0.5);
    if heard { s.hum_to(r.t, far, "arm.on.mill.head.clockwork", Spot::On(r.car, Vec3::ZERO), [0.3, 0.45], [0.8, 1.25]); }
    let first = before + Vec3::new(0.0, 0.02, -0.10);
    r.round(s, first, [-86.0, -side * 8.0], far, 0.14);
    if heard { s.sees(n as u8, r.t - far * 0.4, Some(Spot::On(r.lens, Vec3::ZERO))); }
    for (i, eyes) in steps.into_iter().enumerate() {
        if eyes {
            // ---- the finger comes out, and lifts the chin
            r.claw(s, 0.24 * k, FINGER, Ease::Snap);
            r.to(s, before + Vec3::new(0.0, -0.012, -0.02), [-90.0, -side * 11.0], 0.30 * k, Ease::Stalk);
            r.to(s, before, [-90.0, -side * 11.0], 0.10, Ease::Soft);
            if heard { s.sound(r.t, "arm.mill.head.tick", spot, 0.22, 1.5); s.cue(r.t, What::Hurt(0.02)); }
            let deg = s.dice.range(6.0, 14.0);
            let up = 0.150 * deg.to_radians().sin();
            let long = 0.34 * k;
            s.go(seat, Dof::RX, r.t, long, deg, Ease::Soft);
            r.lamp(s, 0.18, 1.0);
            r.to(s, before + Vec3::new(0.0, up, 0.0), [-90.0, -side * 11.0], long, Ease::Soft);
            r.blinks(s, r.t - 0.08);
            // ---- from one eye to the other, and as long as it likes
            let look = 0.3 + 1.3 * cruel * s.dice.range(0.5, 1.0);
            let e = s.dice.sign();
            if heard {
                s.eyes(n as u8, r.t, Some(Spot::On(r.lens, Vec3::NEG_Y * 0.12)));
                for l in 0..2 { s.lid(n as u8, l, r.t, 0.02, Some(1.0)); s.lid(n as u8, l, r.t + 0.05, 0.10, Some(0.72)); }
                s.cue(r.t + look * 0.5, What::Dread(0.04 + 0.08 * cruel));
            }
            for (g, w) in [(e, 0.45), (-e, 0.55)] {
                let t = r.t;
                r.to(s, before + Vec3::new(g * 0.030, up, 0.012), [-90.0, -side * 11.0 - g * 5.0], (look * w).min(0.22), Ease::Snap);
                r.t = r.t.max(t + look * w);
            }
            if heard { s.eyes(n as u8, r.t, None); for l in 0..2 { s.lid(n as u8, l, r.t + 0.05, 0.15, Some(1.0)); s.lid(n as u8, l, r.t + 0.25, 0.02, None); } }
            // ---- and it lets the chin fall
            r.claw(s, 0.12, FINGER + 26.0, Ease::Snap);
            s.go(seat, Dof::RX, r.t + 0.02, 0.16, -2.5, Ease::Drop);
            s.go(seat, Dof::RX, r.t + 0.18, 0.30, 0.0, Ease::Soft);
            if heard { s.sound(r.t + 0.17, "arm.mill.head.ring", spot, 0.22, 1.3); }
            r.lamp(s, 0.2, 0.55);
            r.to(s, before + Vec3::new(0.0, 0.03, -0.12), [-88.0, 0.0], 0.20 * k, Ease::Out);
        } else {
            // ---- the number is on the neck, under the ear: it hooks its finger behind the jaw and turns the face away, as one turns a jar on a shelf
            let g = if n % 3 == 1 { s.dice.sign() } else { side };
            let jaw = Vec3::new(g * 0.150, c[0] + 0.024, -0.010);
            let turned = |deg: f32| { let (sn, co) = deg.to_radians().sin_cos(); p + Vec3::new(jaw.x * co + jaw.z * sn, jaw.y, -jaw.x * sn + jaw.z * co) };
            let deg = g * s.dice.range(25.0, 38.0);
            r.claw(s, 0.22 * k, FINGER, Ease::Snap);
            r.to(s, reach_with_finger(turned(0.0)) + Vec3::new(g * 0.05, -0.01, -0.05), [-90.0, -g * 6.0], 0.32 * k, Ease::Stalk);
            r.to(s, reach_with_finger(turned(0.0)), [-90.0, -g * 6.0], 0.12, Ease::Soft);
            if heard { s.sound(r.t, "arm.mill.head.tick", spot, 0.22, 1.35); s.cue(r.t, What::Hurt(0.02)); }
            let long = 0.40 * k;
            s.go(seat, Dof::RY, r.t, long, deg, Ease::Line);
            for i in 1..=4 { let u = i as f32 / 4.0; r.to(s, reach_with_finger(turned(deg * u)) + Vec3::Y * 0.02 * u, [-90.0 + 20.0 * u, -g * (6.0 + 6.0 * u)], long / 4.0, Ease::Line); }
            r.lamp(s, 0.2, 1.0);
            r.blinks(s, r.t);
            let look = (0.28 + 0.8 * cruel * s.dice.range(0.4, 1.0)) * k;
            if heard { s.sound(r.t + look * 0.5, "arm.mill.head.leaf", spot, 0.16, 0.9); s.eyes(n as u8, r.t - 0.1, Some(Spot::On(r.lens, Vec3::NEG_Y * 0.12))); s.eyes(n as u8, r.t + look, None); }
            r.t += look;
            // (let go, it comes back by itself, too far)
            r.claw(s, 0.10, FINGER + 24.0, Ease::Snap);
            let e = s.go(seat, Dof::RY, r.t + 0.03, 0.26, -deg * 0.14, Ease::Out);
            s.go(seat, Dof::RY, e, 0.35, 0.0, Ease::Soft);
            r.to(s, reach_with_finger(turned(0.0)) + Vec3::new(g * 0.03, 0.04, -0.12), [-88.0, 0.0], 0.22 * k, Ease::Out);
        }
        if i == 1 && misreads { r.t += 0.20; r.blinks(s, r.t - 0.12); }
    }
    // ---- and writes it down: the figures under it run, and turn out to be right
    let mut e = r.t;
    let mut order = [0usize, 1, 2, 3];
    s.dice.shuffle(&mut order);
    for d in order.into_iter().take(s.dice.int(2, 4) as usize) {
        let b = q.at(q.num, n) + d as Id;
        let v = s.dice.int(1, 4) as f32 * 36.0 * s.dice.sign();
        let (a, z) = (s.dice.range(0.14, 0.26) * k, s.dice.range(0.16, 0.30) * k);
        let t = r.t - 0.25 + s.dice.range(0.0, 0.18);
        s.go(b, Dof::RX, t, a, v, Ease::Notch(3));
        s.go(b, Dof::RX, t + a + 0.04, z, 0.0, Ease::Notch(4));
        if heard { s.sound(t + a, "arm.mill.head.drum", Spot::On(ticket, Vec3::ZERO), 0.25, 1.0 + 0.06 * d as f32); }
        e = e.max(t + a + z);
    }
    e
}
/// Somebody was in this place, and is not any more: it comes with the ball of its finger, wipes the ring, and turns the figures to nought.
fn swabs(s: &mut Score, rig: &Rig, r: &mut Reader, n: usize, tag: f32, k: f32) {
    let q = Parts::of(rig);
    let p = Vec3::from(SIX[n]);
    let at = |a: f32, r_: f32, up: f32| reach_with_finger(p + Vec3::new(a.sin() * r_, up, a.cos() * r_ - 0.02)) + Vec3::Y * 0.05;
    let far = r.way(s, p.x) * k;
    r.round(s, at(0.0, 0.0, 0.20) + Vec3::Z * -0.06, [-66.0, 0.0], far, 0.14);
    r.lamp(s, 0.4, 0.8);
    r.t += 0.35;
    r.claw(s, 0.3, FINGER + 4.0, Ease::Stalk);
    let turns = s.dice.int(9, 14);
    let way = s.dice.sign();
    for i in 0..turns { r.to(s, at(i as f32 * 0.95 * way, 0.072, 0.012 + 0.006 * (i % 2) as f32), [-66.0, 0.0], 0.17 * k, Ease::Line); }
    r.to(s, at(0.0, 0.0, 0.10) + Vec3::Z * -0.10, [-78.0, 0.0], 0.35 * k, Ease::Out);
    for d in 0..4 { let b = q.at(q.num, n) + d as Id; s.go(b, Dof::RX, r.t + 0.12 * d as f32, 0.5, -figure(digit(tag, d)), Ease::Notch(digit(tag, d).max(1.0) as u8)); }
    r.blinks(s, r.t + 0.3);
    r.t += 0.9;
}
/// How long after somebody has gone it comes to wipe where they were.
const AFTER: f32 = 14.0;

/// What the reader is about by itself just now, if anything: where somebody was taken it wipes the ring; otherwise it goes to somebody every minute or so, sooner to those who are new
/// and those who are afraid; whoever is switched off is tapped once, and it goes by. Says how long ago it began.
fn roams(rig: &Rig, n: &Now) -> Option<(Score, f32)> {
    if let Some((i, h)) = n.heads.iter().enumerate().find(|(_, h)| !h.there && h.since > AFTER && h.since < AFTER + 9.0) {
        let mut s = Score::new(rig, mix(n.seed as u64 ^ i as u64));
        let mut r = Reader::of(rig).mine(&mut s);
        swabs(&mut s, rig, &mut r, i, h.tag, 1.1);
        r.home(&mut s, 0.9);
        let s = s.done();
        return (h.since - AFTER < s.long).then_some((s, h.since - AFTER));
    }
    // (one minute after another, each with dice of its own)
    let sd = n.seed as u64;
    let long = 46.0 + (sd % 23) as f32;
    let c = n.clock + (mix(sd) % 97) as f32;
    let i = (c / long).floor();
    let mut d = Dice::new(mix(sd ^ (i as i64 as u64).wrapping_mul(0x9E37)));
    let u = c - i * long - d.range(1.0, long - 14.0);
    if !(0.0..11.0).contains(&u) { return None; }
    let w: Vec<f32> = n.heads.iter().map(|h| if !h.there { 0.0 } else if !h.on { 0.35 } else { 1.0 + if h.fear > 0.5 { 1.5 } else { 0.0 } + if h.since > 0.0 && h.since < 900.0 { 2.0 } else { 0.0 } }).collect();
    let at = d.weighted(&w);
    let h = n.heads[at];
    if !h.there { return None; }
    let mut s = Score::new(rig, d.next());
    let mut r = Reader::of(rig).mine(&mut s);
    let k = s.dice.range(1.0, 1.35);
    let out = if n.state as usize == at + 1 { OUT } else { 0.0 };
    if !h.on { taps(&mut s, rig, &mut r, at, k, false); }
    else if d.chance(0.10) { goes_by(&mut s, &mut r, at, k); }
    else { let cruel = d.range(0.2, 0.9); reads(&mut s, rig, &mut r, at, &h, cruel, k, out, false); }
    r.home(&mut s, 0.9 * k);
    let s = s.done();
    (u < s.long).then_some((s, u))
}
/// Whoever is switched off is tapped on the brow, once.
fn taps(s: &mut Score, rig: &Rig, r: &mut Reader, n: usize, k: f32, heard: bool) {
    let p = Vec3::from(SIX[n]);
    let seat = rig.bone(&format!("seat{n}"));
    let far = r.way(s, p.x) * k;
    let at = reach_with_finger(p + Vec3::new(0.0, 0.31, -0.235));
    r.round(s, at + Vec3::Z * -0.12, [-90.0, 0.0], far, 0.14);
    r.claw(s, 0.2, FINGER, Ease::Snap);
    r.lamp(s, 0.2, 0.9);
    r.t += 0.25;
    r.to(s, at, [-90.0, 0.0], 0.16, Ease::Hit);
    if heard { s.sound(r.t, "arm.mill.tap", Spot::On(seat, Vec3::Y * 0.3), 0.4, 0.8); }
    s.go(seat, Dof::RX, r.t, 0.08, 2.5, Ease::Out);
    s.go(seat, Dof::RX, r.t + 0.10, 0.5, 0.0, Ease::Soft);
    r.to(s, at + Vec3::Z * -0.13, [-90.0, 0.0], 0.24, Ease::Out);
    r.t += 0.35 * k;
    r.blinks(s, r.t);
}
/// It stops before somebody, shuts its lens, and goes by without a look.
fn goes_by(s: &mut Score, r: &mut Reader, n: usize, k: f32) {
    let p = Vec3::from(SIX[n]);
    let far = r.way(s, p.x) * k;
    r.round(s, p + Vec3::new(0.05, 0.27, -0.62), [-90.0, 0.0], far, 0.10);
    r.t += 0.5 * k;
    for (i, q) in r.blink.into_iter().zip([1.0f32, -1.0]) { s.go(i, Dof::X, r.t, 0.12, -q * 0.034, Ease::Soft); s.go(i, Dof::X, r.t + 1.2, 0.15, 0.0, Ease::Soft); }
    r.t += 0.45 * k;
}

// ------------------------------------------------------------------------------------------------ what it does by itself

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let q = Parts::of(rig);
    let (c, sd) = (n.clock, n.seed as u64);
    // ---- six necks, one pump. Where one is missing there is more for each, and it goes a little quicker
    let gone = n.heads.iter().filter(|h| !h.there).count() as f32;
    let air = breath(c, 14.0) * (1.0 - (gone * 0.2).min(1.0)) + breath(c, 17.0) * (gone * 0.2).min(1.0);
    let near = since(n.clocks.near, 1.2, 1.8);
    let worst = n.heads.iter().filter(|h| h.awake()).map(|h| h.fear).fold(0.0, f32::max);
    for i in 0..2 {
        let b = rig.bone(["bag0", "bag1"][i]) as usize;
        let k = air + 0.10 * stir(c * 2.0, sd ^ i as u64) * worst;
        p.grow[b] = Vec3::new(0.93 + 0.15 * k, 1.0 - 0.03 * k, 0.94 + 0.26 * k);
    }
    for i in 0..3 {
        let b = rig.bone(["oil0", "oil1", "oil2"][i]) as usize;
        p.grow[b].y = (0.40 + 0.06 * gone + 0.34 * breath(c - 0.35 - 0.12 * i as f32, 14.0) + 0.05 * worst * stir(c * 6.0, sd ^ 40 ^ i as u64)).clamp(0.08, 0.97);
    }
    let open = 0.5 * air + 1.25 * near;
    for (i, s) in [("chest0l", 1.0f32), ("chest0r", -1.0), ("chest1l", 1.0), ("chest1r", -1.0)] { p.turn(rig.bone(i), Vec3::Y, -s * open); }
    // ---- one by one
    let forward = n.state as i32 - 1;
    for i in 0..6 {
        let h = &n.heads[i];
        // (each has clocks of its own)
        let mut own = *n;
        own.clocks.stare = if h.stare != 0.0 { h.stare } else { -999.0 };
        own.clocks.empty = if h.since > 0.0 { if h.there { -h.since } else { h.since } } else if h.there { -999.0 } else { 999.0 };
        own.clocks.near = -999.0;
        alive(rig, p, &own, i);
        let (slide, seat, ticket) = (q.at(q.slide, i), rig.bone(["seat0", "seat1", "seat2", "seat3", "seat4", "seat5"][i]), q.at(q.ticket, i));
        let out = forward == i as i32;
        let quiet = ((h.mute - 0.6) / 0.2).clamp(0.0, 1.0);
        // it comes forward by itself where eyes rest on it, and its neighbours go back
        let mut z = -0.03 * since(own.clocks.stare, 1.4, 2.2);
        let (mut lean, mut yaw) = (0.0f32, 0.0f32);
        for (o, side) in [(i + 1, -1.0f32), (i.wrapping_sub(1), 1.0)] {
            if o >= 6 || o / 3 != i / 3 { continue; }
            let m = &n.heads[o];
            if m.stare != 0.0 { z += 0.01 * since(m.stare, 1.4, 2.2); }
            // whoever sat there is gone: for ten minutes the others are turned to where it was
            if !m.there && m.since > 0.0 { let u = m.since - 0.6; yaw += side * 4.0 * since(u, 2.5, 1.0) * (1.0 - ((u - 600.0) / 30.0).clamp(0.0, 1.0)); }
            // beside somebody frightened it leans over until the temples touch
            if m.awake() && h.awake() && m.fear > 0.5 && h.glad > 0.3 {
                let gap = (0.644 - (h.size.x + m.size.x).max(0.72) * 0.5).max(0.0);
                let k = ((m.fear - 0.5) * 4.0).min(1.0) * ((h.glad - 0.3) * 4.0).min(1.0);
                lean += side * (gap * 62.0).clamp(4.0, 13.0) * k;
                p.slide(slide, Vec3::X * -side * (gap * 0.32).min(0.045) * k);
            }
        }
        if out { z -= OUT; yaw += n.eyes.map(|e| faces(i, e)).unwrap_or(0.0); }
        let shy = if h.awake() { ((h.fear - 0.5) * 2.0).clamp(0.0, 1.0) } else { 0.0 };
        p.slide(slide, Vec3::new(0.0, 0.004 * (air - 0.5) - 0.02 * quiet, z));
        if h.there {
            // somebody passes: all the faces come up a little; and it is let out when they have gone
            p.turn(seat, Vec3::X, 2.0 * near);
            p.turn(seat, Vec3::Z, lean);
            p.turn(seat, Vec3::Y, yaw);
        }
        // the number under it: it rattles when it is afraid
        p.turn(ticket, Vec3::X, 1.2 * stir(c * 0.5, sd ^ (80 + i as u64)) + shy * 7.0 * stir(c * 14.0, sd ^ (90 + i as u64)) + if out { TILT } else { 0.0 });
        p.turn(ticket, Vec3::Z, 0.7 * stir(c * 0.41, sd ^ (100 + i as u64)) + shy * 3.0 * stir(c * 12.0, sd ^ (110 + i as u64)));
        // (it is turned to nought when the reader has been there)
        let show = if h.there || h.since > 0.0 && h.since < AFTER + 9.0 { h.tag } else { 0.0 };
        for d in 0..4 { p.turn(q.at(q.num, i) + d as Id, Vec3::X, figure(digit(show, d))); }
        // the lamp over it
        let k = if out { LIT[1] } else if n.clocks.night > 0.6 { 0.15 } else if forward >= 0 { LIT[2] } else { LIT[0] };
        p.lamp[lamp_of(rig, q.at(q.strip, i))] = k * if h.there { 1.0 } else { 0.4 } * if stir(c * 7.0, sd ^ (120 + i as u64)) > 0.94 { 0.7 } else { 1.0 };
    }
    // ---- the reader hangs at the end of its rail; turns its lamp to whoever comes by; and every so often it goes to somebody
    let r = Reader::of(rig);
    p.turn(r.claw, Vec3::X, FOLDED);
    p.turn(r.bite, Vec3::X, FOLDED + 12.0);
    p.lamp[r.lamp] = if n.clocks.night > 0.6 { 0.30 } else { 0.12 };
    p.slide(r.lens, Vec3::new(0.006 * stir(c * 0.6, sd ^ 201), 0.004 * stir(c * 0.5, sd ^ 202), 0.008 * stir(c * 0.45, sd ^ 203)));
    if let (Some(e), true) = (n.eyes, near > 0.0) {
        let d = (e - HANGS).normalize_or(Vec3::NEG_Z);
        // (hanging, it looks down; level, before it: that is behind the rack; so it turns about)
        let (up, about) = (d.y.asin().to_degrees(), (-d.x).atan2(-d.z).to_degrees());
        let k = near * (0.75 + 0.25 * stir(c * 0.7, sd ^ 204));
        p.turn(r.lens, Vec3::X, (90.0 + up) * k);
        p.turn(r.lens, Vec3::Y, about * k);
        p.slide(r.lens, Vec3::new(-0.05, 0.22, -0.05) * near);
        p.lamp[r.lamp] += 0.5 * near;
    }
    // (while something is being done to somebody here it keeps to the end of its rail)
    if n.t.is_none() { if let Some((s, u)) = roams(rig, n) { s.pose(p, u); } }
    // (its arm goes after its head)
    let tip = Spot::On(r.lens, Vec3::Y * 0.022);
    p.reach[rig.arm("reader")] = Some(Reach { from: tip, to: tip, mix: 1.0, arc: Vec3::ZERO, way: (Way::With(r.lens, Vec3::NEG_Y), Way::With(r.lens, Vec3::NEG_Y), 1.0), roll: 0.0, open: 0.0, shake: Vec3::ZERO });
}
/// How far a number is tilted up that is held out to be read.
const TILT: f32 = 30.0;

// ------------------------------------------------------------------------------------------------ what is asked of it

/// One place of six, as the shared scores need to know it. Its limb is the tongue it sits on: all it can do is come forward.
struct Place { slide: Id, ticket: Id, out: bool }
impl Limb for Place {
    fn lies(&self, s: &mut Score, _: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let (y, z) = if life > 0.5 { (0.0, 0.0) } else { (-0.016, 0.018) };
        let z = if self.out { -OUT } else { z };
        if t <= 0.0 && long <= 0.0 { s.mine(self.slide); s.set(self.slide, Dof::Y, y); s.set(self.slide, Dof::Z, z); return t; }
        s.go(self.slide, Dof::Y, t, long, y, Ease::Soft);
        // (whoever has been brought forward stays there until it is taken back)
        if s.now(self.slide, Dof::Z, t) > -0.08 { s.go(self.slide, Dof::Z, t, long, z, Ease::Soft); }
        t + long
    }
    fn tries(&self, s: &mut Score, _: &Rig, t: f32, i: usize) -> f32 {
        // a hand's breadth forward, and back: it does not know yet for whom
        let z = s.now(self.slide, Dof::Z, t);
        let far = [0.030, 0.042, 0.022, 0.036][i.min(3)];
        s.go(self.slide, Dof::Z, t, 0.16, z - far, Ease::Hit);
        s.go(self.slide, Dof::Z, t + 0.22, 0.34, z, Ease::Oil);
        s.go(self.ticket, Dof::RX, t + 0.10, 0.10, 14.0, Ease::Out);
        swings(s, self.ticket, t + 0.20, 14.0);
        s.sound(t + 0.14, "arm.mill.head.ticket", Spot::On(self.ticket, Vec3::ZERO), 0.35, 1.1);
        t + 0.56
    }
    fn at(&self, _: &Rig) -> Spot {
        Spot::On(self.ticket, Vec3::ZERO)
    }
    fn comes(&self, s: &mut Score, _: &Rig, _: &Job, t: f32) -> f32 {
        if self.out { return t; }
        let (long, e) = (s.dice.range(0.55, 0.85), *s.dice.pick(&[Ease::Oil, Ease::Stalk, Ease::Soft]));
        s.sound(t, "arm.mill.head.bar", Spot::On(self.slide, Vec3::ZERO), 0.4, 0.9);
        s.go(self.slide, Dof::Z, t, long, -OUT, e);
        s.go(self.slide, Dof::Y, t, long, 0.0, Ease::Soft)
    }
    fn goes(&self, s: &mut Score, _: &Rig, _: &Job, t: f32) -> f32 {
        let long = s.dice.range(0.6, 0.95);
        s.sound(t, "arm.mill.head.bar", Spot::On(self.slide, Vec3::ZERO), 0.35, 0.8);
        s.go(self.slide, Dof::Z, t, long, 0.0, Ease::Oil)
    }
}
/// A number on two hooks that has been let go of swings itself out.
fn swings(s: &mut Score, ticket: Id, t: f32, from: f32) -> f32 {
    let (mut t, mut v) = (t, from);
    while v.abs() > 1.5 { v *= -0.62; t = s.go(ticket, Dof::RX, t, 0.20, v, Ease::Soft); }
    s.go(ticket, Dof::RX, t, 0.2, 0.0, Ease::Soft)
}
/// The six lamps belong to the score: how bright they are as it begins.
fn lights(s: &mut Score, rig: &Rig, q: &Parts, how: impl Fn(usize) -> f32) -> [usize; 6] {
    std::array::from_fn(|i| { let l = lamp_of(rig, q.at(q.strip, i)); s.mine_lamp(l); s.lamp(l, 0.0, 0.0, how(i)); l })
}
/// Those beside a place, in its row.
fn beside(n: usize) -> impl Iterator<Item = (usize, f32)> {
    [(n + 1, -1.0f32), (n.wrapping_sub(1), 1.0)].into_iter().filter(move |(o, _)| *o < 6 && *o / 3 == n / 3)
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Parts::of(rig);
    let n = (j.place as usize).min(5);
    let seat = |i: usize| rig.bone(["seat0", "seat1", "seat2", "seat3", "seat4", "seat5"][i]);
    // (whatever is asked of a place that stands forward already: `Job::kind` 1)
    let place = Place { slide: q.at(q.slide, n), ticket: q.at(q.ticket, n), out: j.kind == 1 };
    if shared(&mut s, rig, spec, &Job { place: n as u8, ..*j }, &place) {
        // torn out, it goes through the lamp over its brow
        if j.option == 2 {
            let b = q.at(q.strip, n);
            let t = s.go(b, Dof::RX, 0.05, 0.09, 82.0, Ease::Out);
            for (f, v) in [(Dof::Y, 0.120), (Dof::Z, -0.090)] { s.go(b, f, 0.05, 0.09, v, Ease::Out); s.go(b, f, 0.42, 0.30, 0.0, Ease::Drop); }
            s.sound(t, "arm.mill.head.pane", Spot::On(b, Vec3::ZERO), 0.5, 0.9);
            let l = lamp_of(rig, b);
            s.mine_lamp(l);
            s.lamp(l, 0.0, 0.0, LIT[0]);
            for (i, v) in [1.6f32, 0.05, 0.9, 0.0, 0.4, 0.12].into_iter().enumerate() { s.lamp(l, t + 0.09 * i as f32, 0.02, v); }
            let (mut t, mut v) = (t + 0.30, 82.0f32);
            while v.abs() > 3.0 { v *= -0.55; t = s.go(b, Dof::RX, t, 0.22, v, Ease::Soft); }
            s.go(b, Dof::RX, t, 0.2, 0.0, Ease::Soft);
        }
        // whoever is beside it cannot help looking
        if matches!(j.option, 0..=2) { for (o, side) in beside(n) { let t = s.dice.range(0.2, 0.9); s.sees(o as u8, t, Some(Spot::On(seat(n), Vec3::Y * 0.2))); let e = s.go(seat(o), Dof::RY, t, 0.5, side * s.dice.clone().range(3.0, 8.0), Ease::Snap); let long = s.long; s.go(seat(o), Dof::RY, e.max(long - 0.7), 0.7, 0.0, Ease::Soft); } }
        return s.done();
    }
    let m = mind(j);
    let k = s.dice.range(0.84, 1.22);
    let mut r = Reader::of(rig).mine(&mut s);
    match MAKE.options.get(j.option as usize).map_or("", |o| o.id) {
        "read" => {
            if !awake(j) { taps(&mut s, rig, &mut r, n, k, true); }
            else if s.dice.chance(0.08) { goes_by(&mut s, &mut r, n, k); s.sees(n as u8, r.t - 0.4, Some(Spot::On(r.lens, Vec3::ZERO))); }
            else {
                let e = reads(&mut s, rig, &mut r, n, &m, j.cruel, k, if place.out { OUT } else { 0.0 }, true);
                s.deed(e, Deed::Serve(0));
                s.say(e + 0.1, Voice::Head, "read");
            }
            r.home(&mut s, 0.85 * k);
            // the others wait whether it is going to be them
            for o in 0..6 { if o != n && s.dice.chance(0.5) { let t = s.dice.range(0.3, 1.4); s.sees(o as u8, t, Some(Spot::On(r.lens, Vec3::ZERO))); } }
        }
        "chosen" => chosen(&mut s, rig, &q, &mut r, n, j, &m, k),
        "passed" => passed(&mut s, rig, &q, &mut r, n, j, &m, k),
        "price" => price(&mut s, rig, &q, &mut r, n, j, &m, k),
        "sold" => sold(&mut s, rig, &mut r, n, j, &m, k),
        _ => drawers(&mut s, rig, &mut r, k),
    }
    s.done()
}

/// Its lamp up and the others down; it comes forward, a little too far, and turns to whoever has pointed; its number is held up. Whoever has gone quiet does not come: the house pushes.
#[allow(clippy::too_many_arguments)]
fn chosen(s: &mut Score, rig: &Rig, q: &Parts, r: &mut Reader, n: usize, j: &Job, m: &Mind, k: f32) {
    let how = Manner::of(m);
    let (slide, seat, ticket) = (q.at(q.slide, n), rig.bone(&format!("seat{n}")), q.at(q.ticket, n));
    for b in [slide, seat, ticket] { s.mine(b); }
    if j.kind == 1 { s.set(slide, Dof::Z, -OUT); }
    let l = lights(s, rig, q, |i| if j.kind == 1 && i == n { LIT[1] } else { LIT[0] });
    let on = m.on;
    // ---- the lamps: the others go down one after another, from it outwards
    let late = s.dice.range(0.1, 0.8) * match how.mood { Mood::Glad => 0.2, Mood::Afraid => 0.0, _ => 1.0 };
    let mut order: Vec<usize> = (0..6).filter(|i| *i != n).collect();
    if s.dice.chance(0.6) { order.sort_by_key(|i| (*i as i32 % 3 - n as i32 % 3).abs() + (*i as i32 / 3 - n as i32 / 3).abs()); } else { s.dice.shuffle(&mut order); }
    let mut t = 0.05;
    for i in order { s.lamp(l[i], t, 0.12, LIT[2]); s.sound(t + 0.05, "arm.mill.head.tick", Spot::On(q.at(q.strip, i), Vec3::ZERO), 0.12, 0.9); t += s.dice.range(0.03, 0.13); }
    s.lamp(l[n], late * 0.6, 0.10, 0.5);
    s.lamp(l[n], late * 0.6 + 0.12, 0.08, LIT[1]);
    if on { s.sees(n as u8, late * 0.5, Some(Spot::At(j.at))); }
    // ---- it comes
    let yaw = faces(n, j.at);
    let there;
    if how.is(Mood::Quiet) {
        // (nothing happens. Then the oil does it)
        let t = late + s.dice.range(0.7, 1.3);
        let e = s.go(slide, Dof::Z, t, 0.95 * k, -OUT, Ease::Notch(3));
        for i in 0..3 { let u = t + 0.95 * k * i as f32 / 3.0; s.sound(u, "arm.mill.strain", Spot::On(slide, Vec3::ZERO), 0.35, 1.3); s.go(rig.bone("bag0"), Dof::Size, u, 0.10, -0.10, Ease::Hit); s.go(rig.bone("bag0"), Dof::Size, u + 0.12, 0.2, 0.0, Ease::Soft); s.go(rig.bone("bag1"), Dof::Size, u, 0.10, -0.10, Ease::Hit); s.go(rig.bone("bag1"), Dof::Size, u + 0.12, 0.2, 0.0, Ease::Soft); }
        s.go(seat, Dof::RX, 0.0, 0.3, -6.0, Ease::Soft);
        s.go(seat, Dof::RY, t + 0.3, 0.8 * k, yaw * 0.6, Ease::Notch(3));
        there = e;
    } else {
        let a = how.act(s, late, 0.72 * k);
        s.sound(a.t, "arm.mill.head.bar", Spot::On(slide, Vec3::ZERO), 0.45 * how.hard, 1.0);
        s.go(slide, Dof::Z, a.t, a.long, -OUT - 0.020 * how.pace, a.ease);
        let e = s.go(slide, Dof::Z, a.t + a.long, 0.22, -OUT, Ease::Soft);
        // it turns when it is nearly there, a little too far
        let u = a.t + a.long * s.dice.range(0.35, 0.8);
        s.go(seat, Dof::RY, u, 0.42 * k, yaw * 1.18, Ease::Snap);
        s.go(seat, Dof::RY, u + 0.42 * k, 0.25, yaw, Ease::Soft);
        s.go(seat, Dof::RX, u, 0.4, if how.kind() { 5.0 } else { 0.0 }, Ease::Soft);
        a.house(s, &Throat::of(rig, n), Spot::On(ticket, Vec3::ZERO));
        how.trembles(s, seat, Dof::RZ, e, 1.4, 0.9);
        how.trembles(s, ticket, Dof::RZ, u, 2.2, 4.0);
        there = e.max(u + 0.5);
    }
    // ---- its number is held up
    let up = there - 0.15;
    s.go(ticket, Dof::RX, up, 0.30, TILT * 1.25, Ease::Out);
    s.go(ticket, Dof::RX, up + 0.30, 0.25, TILT, Ease::Soft);
    s.sound(up, "arm.mill.head.ticket", Spot::On(ticket, Vec3::ZERO), 0.3, 1.0);
    let at = (there + 0.10).max(1.3 * k);
    s.deed(at, Deed::Serve(0));
    if on { s.say(at + 0.15, Voice::Head, "chosen"); }
    // ---- its neighbours look, or look at nothing
    for (o, side) in beside(n) {
        if s.dice.chance(0.65) { let t = late + s.dice.range(0.2, 0.9); s.sees(o as u8, t, Some(Spot::On(seat, Vec3::Y * 0.2))); s.go(rig.bone(&format!("seat{o}")), Dof::RY, t, 0.5, side * s.dice.clone().range(4.0, 9.0), Ease::Snap); s.go(rig.bone(&format!("seat{o}")), Dof::RY, at + 0.9 * k, 0.7, 0.0, Ease::Soft); }
    }
    // ---- and the reader may come and hold a lamp to it
    if s.dice.chance(0.45) {
        let g = if n % 3 == 2 || n % 3 == 1 && s.dice.chance(0.5) { -1.0 } else { 1.0 };
        let p = Vec3::from(SIX[n]) + Vec3::Z * -OUT;
        r.t = late + 0.15;
        let far = r.way(s, p.x) * k * 0.8;
        r.lamp(s, far, 0.9);
        r.round(s, p + Vec3::new(g * 0.33, 0.47, -0.36), [-58.0, -g * 44.0], far, 0.12);
        r.blinks(s, r.t);
        r.t = r.t.max(at + 1.1 * k);
        r.home(s, 0.8 * k);
    }
    s.end((at + 1.8 * k).max(r.t));
}

/// Not that one: it goes back, slower than it came, and stops half way, in case. Its lamp goes out last.
#[allow(clippy::too_many_arguments)]
fn passed(s: &mut Score, rig: &Rig, q: &Parts, _: &mut Reader, n: usize, j: &Job, m: &Mind, k: f32) {
    let how = Manner::of(m);
    let (slide, seat, ticket) = (q.at(q.slide, n), rig.bone(&format!("seat{n}")), q.at(q.ticket, n));
    for b in [slide, seat, ticket] { s.mine(b); }
    let yaw = faces(n, j.at);
    s.set(slide, Dof::Z, -OUT);
    s.set(seat, Dof::RX, 0.0);
    s.set(seat, Dof::RY, yaw);
    s.set(ticket, Dof::RX, TILT);
    let l = lights(s, rig, q, |i| if i == n { LIT[1] } else { LIT[2] });
    if m.on { s.sees(n as u8, 0.0, Some(Spot::At(j.at))); }
    // ---- it takes a moment before it understands
    let t = match how.mood { Mood::Afraid => 0.05, Mood::Cross => 0.10, _ => s.dice.range(0.35, 0.8) } * k;
    s.go(ticket, Dof::RX, t * 0.6, 0.12, 0.0, Ease::Drop);
    swings(s, ticket, t * 0.6 + 0.12, -10.0);
    s.sound(t * 0.6 + 0.1, "arm.mill.head.ticket", Spot::On(ticket, Vec3::ZERO), 0.3, 0.85);
    let stops = !how.is(Mood::Cross) && !how.is(Mood::Afraid) && s.dice.chance(0.6);
    let end = if stops {
        let e = s.go(slide, Dof::Z, t, 0.75 * k, -OUT * s.dice.clone().range(0.40, 0.62), Ease::Oil);
        let w = s.dice.range(0.4, 1.2);
        // (in case)
        s.go(seat, Dof::RX, e, 0.3, 4.0, Ease::Soft);
        s.go(seat, Dof::RX, e + w, 0.6, 0.0, Ease::Soft);
        s.go(slide, Dof::Z, e + w, 0.85 * k, 0.0, Ease::Soft)
    } else if how.is(Mood::Afraid) {
        // (it could not be quicker, and goes in deeper than it was)
        let e = s.go(slide, Dof::Z, t, 0.36 * k, 0.022, Ease::Snap);
        s.go(slide, Dof::Z, e + 0.7, 0.8, 0.0, Ease::Soft)
    } else {
        s.go(slide, Dof::Z, t, if how.is(Mood::Cross) { 0.30 } else { 1.35 * k }, 0.0, if how.is(Mood::Cross) { Ease::Hit } else { Ease::Oil })
    };
    s.sound(t, "arm.mill.head.bar", Spot::On(slide, Vec3::ZERO), 0.35, 0.8);
    s.sound(end, "arm.mill.head.finger", Spot::On(slide, Vec3::ZERO), 0.35 * how.hard, 0.7);
    // ---- it still looks after them, or it does not
    let looks = m.on && s.dice.chance(0.7);
    let turn = if looks { end - 0.3 } else { t + 0.2 };
    s.go(seat, Dof::RY, turn, 0.8 * k, 0.0, Ease::Soft);
    if looks { s.sees(n as u8, end + 0.35, None); } else { s.sees(n as u8, t, Some(Spot::On(ticket, Vec3::ZERO))); }
    s.deed(end, Deed::Serve(0));
    // ---- the lamps come back: a neighbour's first; its own is the last to be like the others
    let mut order: Vec<usize> = (0..6).filter(|i| *i != n).collect();
    s.dice.shuffle(&mut order);
    let mut u = t + 0.5 * k;
    for i in order { s.lamp(l[i], u, 0.25, LIT[0]); u += s.dice.range(0.08, 0.24) * k; }
    s.lamp(l[n], end.max(u) + 0.1, 0.5 * k, LIT[2]);
    s.lamp(l[n], end.max(u) + 0.1 + 0.8 * k, 0.4, LIT[0]);
    if m.on { s.say(end + 0.3, Voice::Head, "passed"); }
    s.end(end.max(u) + 0.6 + 0.8 * k);
}

/// Marked down. The reader lifts its number with one finger, so that it can read it itself, upside down; and the figures run down one after another.
#[allow(clippy::too_many_arguments)]
fn price(s: &mut Score, _: &Rig, q: &Parts, r: &mut Reader, n: usize, j: &Job, m: &Mind, k: f32) {
    let ticket = q.at(q.ticket, n);
    let num = q.at(q.num, n);
    s.mine(ticket);
    for d in 0..4 { s.mine(num + d); }
    let was = |d: usize| digit(m.tag, d);
    for d in 0..4 { s.set(num + d as Id, Dof::RX, figure(was(d))); }
    let out = if j.kind == 1 { OUT } else { 0.0 };
    let p = Vec3::from(SIX[n]) + Vec3::Z * -out;
    // its lower edge, and where that comes to as it is tilted
    let edge = |deg: f32| { let (sn, c) = deg.to_radians().sin_cos(); p + Vec3::new(0.0, -0.126 - 0.110 * c, -0.215 - 0.110 * sn) };
    let side = s.dice.sign() * 0.02;
    let at = |deg: f32| reach_with_finger(edge(deg) + Vec3::new(side, 0.0, 0.0));
    // ---- it comes, over somebody's head if need be, and hooks it
    let far = r.way(s, p.x) * k;
    r.lamp(s, far, 0.9);
    s.hum_to(0.0, far, "arm.on.mill.head.clockwork", Spot::On(r.car, Vec3::ZERO), [0.3, 0.45], [0.8, 1.2]);
    r.round(s, at(0.0) + Vec3::new(0.0, -0.05, -0.05), [-90.0, 0.0], far, 0.12);
    r.claw(s, 0.22 * k, FINGER, Ease::Snap);
    r.to(s, at(0.0), [-90.0, 0.0], 0.24 * k, Ease::Stalk);
    s.sound(r.t, "arm.mill.head.ticket", Spot::On(ticket, Vec3::ZERO), 0.35, 1.2);
    if m.on { s.sees(n as u8, r.t - 0.2, Some(Spot::On(ticket, Vec3::NEG_Y * 0.05))); }
    // (the finger goes with it: in three pieces, so that it stays where it touches)
    let deg = s.dice.range(48.0, 62.0);
    let long = 0.42 * k;
    let t = r.t;
    s.go(ticket, Dof::RX, t, long, deg, Ease::Line);
    for i in 1..=4 { r.to(s, at(deg * i as f32 / 4.0), [-90.0 - 14.0 * i as f32 / 4.0, 0.0], long / 4.0, Ease::Line); }
    // ---- figure by figure, downwards
    let mut order = [0usize, 1, 2, 3];
    match s.dice.below(3) { 0 => {} 1 => order.reverse(), _ => s.dice.shuffle(&mut order) }
    let sticks = if s.dice.chance(0.45) { s.dice.below(4) } else { 9 };
    let beyond = if s.dice.chance(0.40) { s.dice.below(4) } else { 9 };
    let (mut t, mut last) = (r.t + 0.12, r.t);
    for d in order {
        let (a, b) = (was(d), digit(j.much, d));
        let turns = if d == 3 { 1.0 } else { 0.0 } + if b > a { 1.0 } else { 0.0 };
        let steps = a - b + turns * 10.0;
        if steps <= 0.0 { continue; }
        let part = num + d as Id;
        let to = figure(a) - 36.0 * steps;
        let one = (0.062 * k).min(0.75 / steps);
        let mut e;
        if d == sticks {
            // it stands between two figures, and has to be tapped
            e = s.go(part, Dof::RX, t, one * (steps - 1.0).max(1.0), to + 18.0, Ease::Notch(((steps - 1.0).max(1.0)) as u8));
            let w = s.dice.range(0.35, 0.6);
            s.go(ticket, Dof::RX, e + w - 0.05, 0.05, deg + 5.0, Ease::Hit);
            s.go(ticket, Dof::RX, e + w + 0.02, 0.12, deg, Ease::Soft);
            s.sound(e + w, "arm.mill.tap", Spot::On(ticket, Vec3::ZERO), 0.35, 1.4);
            e = s.go(part, Dof::RX, e + w, 0.06, to, Ease::Hit);
        } else if d == beyond && b >= 1.0 {
            e = s.go(part, Dof::RX, t, one * (steps + 1.0), to - 36.0, Ease::Notch((steps + 1.0) as u8));
            e = s.go(part, Dof::RX, e + 0.22, 0.16, to, Ease::Snap);
        } else {
            e = s.go(part, Dof::RX, t, one * steps, to, Ease::Notch(steps as u8));
        }
        // each of them is heard, and she counts along
        for i in 0..steps.min(8.0) as i32 { s.sound(t + one * i as f32, "arm.mill.head.drum", Spot::On(ticket, Vec3::ZERO), 0.30, 1.15 - 0.10 * d as f32); }
        last = last.max(e);
        t = if s.dice.chance(0.35) { e + s.dice.range(0.0, 0.10) } else { t + one * steps * 0.45 };
    }
    r.t = last + 0.15;
    s.deed(r.t, Deed::Serve(0));
    s.cue(r.t, What::Dread(0.10));
    r.blinks(s, r.t);
    let look = 0.25 + j.cruel * s.dice.range(0.2, 1.0);
    r.t += look;
    // ---- let go: it swings itself out
    r.claw(s, 0.10, FINGER + 30.0, Ease::Snap);
    s.go(ticket, Dof::RX, r.t + 0.03, 0.16, -16.0, Ease::Drop);
    let e = swings(s, ticket, r.t + 0.19, -16.0);
    s.sound(r.t + 0.15, "arm.mill.head.ticket", Spot::On(ticket, Vec3::ZERO), 0.45, 0.8);
    r.to(s, at(0.0) + Vec3::new(0.0, 0.02, -0.12), [-90.0, 0.0], 0.2, Ease::Out);
    if m.on { s.say(r.t, Voice::Head, "price"); s.sees(n as u8, r.t + 0.2, None); }
    r.home(s, 0.8 * k);
    s.end(e.max(r.t));
}

/// Sold: a slip from the pad, held under its chin, bitten through once, twice; and it falls past whoever sits below into a drawer.
#[allow(clippy::too_many_arguments)]
fn sold(s: &mut Score, rig: &Rig, r: &mut Reader, n: usize, j: &Job, m: &Mind, k: f32) {
    let (seat, slip) = (rig.bone(&format!("seat{n}")), rig.bone("slip"));
    let out = if j.kind == 1 { OUT } else { 0.0 };
    let p = Vec3::from(SIX[n]) + Vec3::Z * -out;
    // the drawer it is going to fall into
    let d = match n % 3 { 0 => *s.dice.pick(&[1usize, 3]), 2 => *s.dice.pick(&[0usize, 2]), _ => s.dice.below(4) };
    let box_ = Vec3::new([0.655f32, -0.655][d % 2], [0.16f32, 0.345][d / 2], -0.34);
    let far = r.way(s, p.x) * k;
    r.lamp(s, far, 0.9);
    s.hum_to(0.0, far, "arm.on.mill.head.clockwork", Spot::On(r.car, Vec3::ZERO), [0.3, 0.45], [0.8, 1.2]);
    let at = p + Vec3::new(0.0, 0.020, c_front(m) - 0.40);
    r.round(s, at, [-90.0, 0.0], far, 0.10);
    if m.on { s.sees(n as u8, far * 0.6, Some(Spot::On(slip, Vec3::ZERO))); }
    // ---- a slip is drawn off the pad, over its head, and held between finger and thumb
    r.claw(s, 0.22, FINGER - 2.0, Ease::Snap);
    s.go(r.bite, Dof::RX, r.t, 0.24, 6.0, Ease::Snap);
    let t = r.t;
    // (from its back, over the edge of the hood, to before it: in the directions of the lens, forward is -y and down is -z)
    s.go(slip, Dof::Z, t, 0.16, 0.030, Ease::Out);
    s.go(slip, Dof::Y, t + 0.10, 0.34 * k, -0.300, Ease::Soft);
    s.go(slip, Dof::RX, t + 0.10, 0.34 * k, -90.0, Ease::Soft);
    s.go(slip, Dof::Z, t + 0.24, 0.24 * k, -0.200, Ease::Soft);
    s.sound(t + 0.08, "arm.mill.head.leaf", Spot::On(slip, Vec3::ZERO), 0.35, 1.2);
    r.t = t + 0.12 + 0.36 * k;
    // the drawer is open by then
    let dr = rig.bone(["drawer0", "drawer1", "drawer2", "drawer3"][d]);
    let pull = -s.dice.range(0.24, 0.30);
    s.go(dr, Dof::Z, r.t - 0.5, 0.45, pull, Ease::Snap);
    s.sound(r.t - 0.5, "arm.mill.head.drawer", Spot::On(dr, Vec3::ZERO), 0.5, 1.0);
    // ---- bitten
    let bites = s.dice.int(1, 3);
    for i in 0..bites {
        let b = r.t;
        s.go(r.bite, Dof::RX, b, 0.07, -3.0, Ease::Hit);
        s.go(r.bite, Dof::RX, b + 0.09, 0.14, 6.0, Ease::Out);
        s.sound(b + 0.06, "arm.mill.head.punch", Spot::On(slip, Vec3::ZERO), 0.65, 1.0 + 0.05 * i as f32);
        s.cue(b + 0.06, What::Jolt(0.03));
        s.fx(b + 0.06, 0.10, Fx::Dust, Spot::On(slip, Vec3::ZERO), [0.0, -1.0, 0.0], 0.4);
        s.go(seat, Dof::RX, b + 0.05, 0.06, -1.6, Ease::Out);
        s.go(seat, Dof::RX, b + 0.12, 0.2, 0.0, Ease::Soft);
        r.t = b + s.dice.range(0.24, 0.40) * k;
    }
    let done = r.t - 0.1;
    s.deed(done.max(0.5), Deed::Serve(0));
    if m.on { s.say(done + 0.2, Voice::Head, "sold"); }
    // the others shut their eyes, or do not
    let shut = s.dice.chance(0.5);
    for (o, _) in beside(n) { if shut { for e in 0..2 { s.lid(o as u8, e, done, 0.01, Some(1.0)); s.lid(o as u8, e, done + 0.02, 0.22, Some(0.0)); s.lid(o as u8, e, done + 1.3 * k, 0.3, Some(1.0)); s.lid(o as u8, e, done + 1.3 * k + 0.32, 0.02, None); } } else { s.sees(o as u8, done, Some(Spot::On(slip, Vec3::ZERO))); } }
    // ---- and falls
    r.claw(s, 0.10, FINGER + 18.0, Ease::Snap);
    let from = at + Vec3::new(0.0, -0.200, 0.300);
    let to = box_ + Vec3::new(s.dice.range(-0.08, 0.08), 0.0, 0.03);
    let fall = ((from.y - to.y).max(0.1) * 0.62).sqrt() * 0.62 + 0.25;
    let t = r.t;
    let (y, z) = (s.now(slip, Dof::Y, t), s.now(slip, Dof::Z, t));
    // (it flutters: from side to side, and turns over)
    s.go(slip, Dof::Z, t, fall, z - (from.y - to.y), Ease::Drop);
    s.go(slip, Dof::Y, t, fall, y - (to.z - from.z), Ease::Soft);
    s.go(slip, Dof::X, t, fall * 0.4, (to.x - from.x) * 0.35 + 0.05, Ease::Soft);
    s.go(slip, Dof::X, t + fall * 0.4, fall * 0.35, (to.x - from.x) * 0.8 - 0.04, Ease::Soft);
    s.go(slip, Dof::X, t + fall * 0.75, fall * 0.25, to.x - from.x, Ease::Soft);
    s.go(slip, Dof::RY, t, fall, s.dice.clone().sign() * s.dice.clone().range(60.0, 170.0), Ease::Line);
    s.go(slip, Dof::RX, t, fall, 0.0, Ease::Soft);
    r.t += fall + 0.05;
    s.sound(r.t, "arm.mill.head.leaf", Spot::On(dr, Vec3::ZERO), 0.25, 0.8);
    s.go(slip, Dof::Size, r.t + 0.02, 0.02, -1.0, Ease::Line);
    s.go(dr, Dof::Z, r.t + 0.1, 0.22, 0.0, Ease::Hit);
    s.sound(r.t + 0.31, "arm.mill.head.drawer", Spot::On(dr, Vec3::ZERO), 0.6, 0.8);
    s.cue(r.t + 0.31, What::Jolt(0.03));
    // the figures under it are of no more use
    let e = r.t;
    r.home(s, 0.8 * k);
    for f in [Dof::X, Dof::Y, Dof::Z, Dof::RX, Dof::RY] { s.go(slip, f, r.t - 0.1, 0.05, 0.0, Ease::Line); }
    s.go(slip, Dof::Size, r.t, 0.10, 0.0, Ease::Line);
    s.end(r.t.max(e) + 0.15);
}
fn c_front(m: &Mind) -> f32 {
    chin(m)[1]
}

/// Only the drawers, for whoever only wants the drawers. One of them sticks.
fn drawers(s: &mut Score, rig: &Rig, r: &mut Reader, k: f32) {
    let mut order = [0usize, 1, 2, 3];
    s.dice.shuffle(&mut order);
    let many = s.dice.int(2, 4) as usize;
    let sticks = s.dice.below(many);
    let mut t = 0.05;
    let mut end = 0.0f32;
    for (i, d) in order.into_iter().take(many).enumerate() {
        let b = rig.bone(["drawer0", "drawer1", "drawer2", "drawer3"][d]);
        let far = -s.dice.range(0.20, 0.32);
        let at = Spot::On(b, Vec3::new(0.0, 0.08, 0.0));
        let e;
        if i == sticks {
            let a = s.go(b, Dof::Z, t, 0.10, -0.022, Ease::Hit);
            s.sound(a, "arm.mill.groan", at, 0.35, 1.5);
            let a = s.go(b, Dof::Z, a + 0.18, 0.10, -0.030, Ease::Hit);
            let w = s.dice.range(0.1, 0.35);
            e = s.go(b, Dof::Z, a + w, 0.22, far, Ease::Snap);
        } else { e = s.go(b, Dof::Z, t, 0.34 * k, far, Ease::Out); }
        s.sound(t, "arm.mill.head.drawer", at, 0.45, s.dice.clone().range(0.9, 1.1));
        // (what is in it rolls to the front, and looks up)
        s.sound(e, "arm.mill.head.coin", at, 0.18, 0.7);
        let hold = s.dice.range(0.7, 1.4) * k;
        let q = s.go(b, Dof::Z, e + hold, 0.26, 0.0, Ease::Hit);
        s.sound(q, "arm.mill.head.drawer", at, 0.5, 0.8);
        end = end.max(q);
        if i == 0 { s.deed(e, Deed::Serve(0)); }
        t += s.dice.range(0.30, 0.65) * k;
    }
    // the reader leans over and lights whoever is looking
    r.lamp(s, 0.4, 0.8);
    let x = if order[0] % 2 == 0 { 0.80 } else { 0.10 };
    r.t = 0.2;
    r.to(s, Vec3::new(x, 0.82, -0.62), [-8.0, 0.0], 0.8 * k, Ease::Soft);
    r.blinks(s, r.t);
    r.t = r.t.max(end - 0.3);
    r.home(s, 0.7 * k);
    // those above look down
    for o in 0..6 { if s.dice.chance(0.6) { let t = s.dice.range(0.1, 1.0); s.sees(o as u8, t, Some(Spot::On(rig.bone(["drawer0", "drawer1", "drawer2", "drawer3"][order[0]]), Vec3::Y * 0.1))); } }
    s.end(r.t.max(end) + 0.1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::station::{head_frame, head_heap, head_niche, head_post, throat};
    use glam::Quat;

    fn all() -> [&'static Make; 5] {
        [&MAKE, &head_frame::MAKE, &head_post::MAKE, &head_niche::MAKE, &head_heap::MAKE]
    }
    fn job(m: &Make, rig: &Rig, o: usize, seed: u64) -> Job {
        let id = m.options[o].id;
        let mind = Mind { there: id != "empty", on: id != "wake", class: (seed % 5) as u8, fear: [0.1, 0.9][(seed % 4 == 3) as usize], glad: [0.0, 0.8][(seed % 4 == 1) as usize], mute: [0.0, 0.8, 1.0][(seed % 12 / 4) as usize], tag: 240.0, ..Default::default() };
        Job { option: o as u8, seed, has: 1, tall: 1.65, grade: 3, awake: mind.on, place: (seed as usize % throat::places(rig)) as u8, kind: (seed / 6 % 2) as u8, much: 1.0 + (seed % 8) as f32, at: Vec3::new(20.0, 1.5, -30.0), mind, ..Default::default() }
    }

    /// Nothing is moved before it begins to move, and what has been moved is back where it was when it is over: nobody sees where a score begins and ends.
    #[test]
    fn each_of_the_five_leaves_everything_where_it_found_it() {
        let spec = Spec::default();
        let mut bad = vec![];
        for m in all() {
            let rig = m.bones(&spec);
            for (o, c) in m.options.iter().enumerate() {
                for seed in 0..12u64 {
                    let s = (m.score)(&rig, &spec, &job(m, &rig, o, seed));
                    for t in [0.0, s.long] {
                        let mut p = rig.still();
                        s.pose(&mut p, t);
                        for (i, b) in rig.bones.iter().enumerate() {
                            let (d, a, g) = (p.slide[i].length(), p.turn[i].angle_between(Quat::IDENTITY).to_degrees(), (p.grow[i] - Vec3::ONE).length());
                            if d > 0.004 || a > 1.5 || g > 0.03 { bad.push(format!("{}, {}, {seed}, at {t:.1}: {} is {:.0} mm, {a:.0} degrees and {g:.2} of its size off", m.id, c.id, b.name, d * 1000.0)); }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// The black house has the same machine as the pale one, and so has whoever could not pay for all of it: other stuffs, and here and there something broken off, but every part and
    /// every place by the same name. (A score is written for the one, and played on the other.)
    #[test]
    fn whatever_house_it_stands_in_it_has_the_same_parts() {
        for m in all() {
            let name = |v: u8, h: u8| m.bones(&Spec { variant: v, house: h, ..Default::default() }).bones.iter().map(|b| b.name.clone()).collect::<Vec<_>>();
            let first = name(0, 0);
            for (v, h) in [(1, 0), (0, 1), (1, 1)] { assert_eq!(first, name(v, h), "{}", m.id); }
        }
    }
    /// Whatever somebody may say in one of them there are words for.
    #[test]
    fn nobody_is_at_a_loss_for_words_that_only_these_need() {
        let spec = Spec::default();
        for (m, own) in [(&MAKE, &["read", "chosen", "passed", "price", "sold"][..]), (&head_frame::MAKE, &["test", "again.no"]), (&head_post::MAKE, &["way", "way.corner", "hour", "map", "map.there"]), (&head_niche::MAKE, &["answer", "nobody"]), (&head_heap::MAKE, &["wake", "look", "settle"])] {
            let rig = m.bones(&spec);
            let mut said = std::collections::BTreeSet::new();
            for o in 0..m.options.len() { for seed in 0..40u64 { said.extend((m.score)(&rig, &spec, &job(m, &rig, o, seed)).cues.iter().filter_map(|c| match c.what { What::Say(Voice::Head, about) => Some(about), _ => None })); } }
            for about in own {
                assert!(said.contains(about), "the {} never says anything about {about}", m.id);
                assert!(crate::station::lines(m.id).iter().filter(|l| l.about == *about).count() > 1, "the {} has nothing to say about {about}", m.id);
            }
        }
    }
}
