//! Two leather lungs, a row of twelve bulbs, and somebody under them by whose light one can read. (-14; runs it: staff)
//!
//! The lungs stand on two iron chests and are joined over the middle by a windpipe like an arch; eleven bulbs grow on the inside of it, and the twelfth hangs by itself over
//! a desk with an open book. They burn on whoever hangs there, and on nothing else: the bay is as bright as they are full. A lens on a stalk reads in the book, as long as there is light.
//!
//! `out.0`: the rail. Lamps 0 to 11 are the bulbs, 0 at the left of whoever looks on. Staff stands before it at -x, beside the desk.
//! `Serve(0)` in `hall`: the lamps outside burn from then on.

use super::drain::aside;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::{mix, stir};
use crate::kit::{F, Id, P3};
use crate::phrases::Hands;
use crate::rig::{Cord, Join, Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::PI;
use Temper::*;
use Voice::{Staff as St, Victim as V, Watcher as W};

pub const MAKE: Make = Make {
    id: "lamps",
    name: "the lamps",
    sort: Sort::Station,
    room: [5.6, 4.6, 5.8],
    options: &[
        Choice { id: "cell", name: "The charge", about: "One bulb a second. They burn on whoever hangs here, and on nothing else.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "slow", name: "Slowly", about: "To the last bulb, and somebody reads by it.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "hall", name: "For the hall", about: "Switched over to the lamps outside: it grows light there.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "fill", name: "Charge", about: "The other way about.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.4, 14.0, 4.0, 8.2],
};

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- whoever hangs there
    l(V, "dark", Any, "Why is it so dark in here?"),
    l(V, "dark", Talks, "I was told there would be lamps. It said so on the slip: the lamps."),
    l(V, "dark", Pleads, "Could somebody put a light on first? Only a small one."),
    l(V, "dark", Proud, "I see very well in the dark. Do not trouble yourselves."),
    l(V, "dark", Warns, "{next}, those are not off. They are waiting for you."),
    l(V, "first", Any, "Oh. There is a light."),
    l(V, "first", Talks, "That one went on when I thought of something. I wonder whether it is what I thought."),
    l(V, "first", Pleads, "Not that one. Put that one out again, please. That was my name day."),
    l(V, "first", Fights, "Every one of those is a kick you would have had."),
    l(V, "first", Numb, "It is a kind light. One would not think it."),
    l(V, "all", Any, "Is that me? All of that?"),
    l(V, "all", Proud, "Let them look. That is what I was."),
    l(V, "all", Talks, "One could sew by that. One could have quite a large party."),
    l(V, "all", Pleads, "That is enough. Everybody can see now. That is enough."),
    l(V, "all", Bargains, "I could burn every evening from six to ten. For years. You would only have to ask."),
    l(V, "sinks", Any, "It is like falling asleep in a draught."),
    l(V, "sinks", Talks, "I had a word for that. It was on the third one from the left."),
    l(V, "sinks", Numb, "Do not hurry. I am not in a hurry."),
    l(V, "sinks", Pleads, "Leave me the last. I will sit quite still beside it."),
    l(V, "holds", Any, "Finish the page. I can hold it that long."),
    l(V, "holds", Talks, "Does it end well? You need not read it out. Only say whether it ends well."),
    l(V, "holds", Proud, "Read faster, then."),
    l(V, "holds", Numb, "Turn over. I am still here."),
    l(V, "outside", Any, "It is light out there. Is that all of me?"),
    l(V, "outside", Talks, "They are walking about in it. Look. They do not even look up."),
    l(V, "outside", Pleads, "Tell somebody that it is me. They are reading a timetable by me."),
    l(V, "outside", Numb, "It looks warmer than it was in here."),
    l(V, "wakes", Any, "That is not mine. But it goes on."),
    l(V, "wakes", Talks, "How long was I dark? Has anybody written down how long?"),
    l(V, "wakes", Soft, "Good morning. Is it morning?"),
    // ---- whoever works it
    l(St, "says", Soft, "First the left side. You will feel it as cold. Then the right."),
    l(St, "says", Soft, "I have had it in my hand, so that it is not so cold."),
    l(St, "says", Exact, "Two contacts, both sides of the neck. Chin up, please."),
    l(St, "says", Fond, "What a pretty neck. It is always the neck that shows how somebody was looked after."),
    l(St, "says", Sour, "Chin up. I am not doing this twice."),
    l(St, "says", Keen, "Left, right, and there you go."),
    l(St, "counts", Exact, "Twelve. That is a full one."),
    l(St, "counts", Soft, "All twelve. I did not think that. I am sorry, it is very beautiful."),
    l(St, "counts", Fond, "Look at you. Twelve! And they told me you were tired."),
    l(St, "counts", Sour, "Twelve. That will take all afternoon."),
    l(St, "dead", Any, "That one has been loose since spring."),
    l(St, "dead", Sour, "It is not you. It is the bulb. Mostly it is the bulb."),
    l(St, "left", Soft, "I leave you a little. The gauge does not show it. Do not say so to anybody."),
    l(St, "left", Exact, "Nought. The gauge says nought."),
    l(St, "left", Fond, "And good night."),
    l(St, "left", Sour, "Dark. Next."),
    l(St, "reads", Any, "Do not flicker. I lose the line."),
    l(St, "reads", Fond, "You give a very even light, {name}. One hardly ever gets an even one."),
    l(St, "reads", Exact, "Page two hundred and eleven. We had got as far as that with the one before you."),
    l(St, "reads", Soft, "I read it to all of them. I have never got to the end. I am glad of it."),
    l(St, "reads", Sour, "It is the only quarter of an hour I get. So hang still."),
    l(St, "more", Any, "Only to the end of the chapter."),
    l(St, "more", Fond, "One more page. You can. They always can one more page."),
    l(St, "more", Exact, "Hold it there. Eleven lines."),
    l(St, "shut", Any, "We go on tomorrow, with somebody else."),
    l(St, "shut", Fond, "And just there! Now I shall wonder all night."),
    l(St, "shut", Soft, "There was one more line. I shall say it was a good one."),
    l(St, "switch", Exact, "Over to the hall. It is past six."),
    l(St, "switch", Soft, "It goes outside now. It is not lost. People will see where they put their feet."),
    l(St, "switch", Fond, "They will all have a little of you out there."),
    l(St, "switch", Sour, "There. Now I can work in the dark again."),
    l(St, "back", Soft, "This is the way I like it. Look, they go out, and you come on."),
    l(St, "back", Exact, "Charging. Say when you can count to ten."),
    l(St, "back", Sour, "At so much the bulb. I hope somebody has paid."),
    l(St, "burst", Any, "That was the twelfth. The twelfth always goes."),
    // ---- whoever looks on
    l(W, "bright", Any, "One can read the numbers on the wall."),
    l(W, "bright", Soft, "I never knew that this place had a ceiling."),
];

// ------------------------------------------------------------------------------------------------ how it is made

/// Where the lungs stand, and how high a fold of them is when it is at rest.
const LUNG: P3 = [1.98, 1.02, 0.62];
const FOLD: f32 = 0.31;
const FOLDS: usize = 5;
/// The arch: its middle, how wide and how high it is.
const ARCH: [f32; 4] = [2.62, 1.98, 1.86, 0.62];
/// The bulbs, from the left of whoever looks on to the right: where they are, and the way they hang.
fn bulb(i: usize) -> (Vec3, Vec3) {
    if i == 11 { return (Vec3::new(DESK[0] + 0.02, 2.02, DESK[2] + 0.06), Vec3::new(0.05, -1.0, -0.12).normalize()); }
    let a = (9.0 + 16.2 * i as f32).to_radians();
    let r = 0.905;
    let at = Vec3::new(a.cos() * ARCH[1] * r, ARCH[0] + a.sin() * ARCH[2] * r, ARCH[3] - 0.10);
    (at, Vec3::new(-a.cos(), -a.sin() * 0.9 - 0.25, -0.55).normalize())
}
/// The desk with the book, and how its board slopes (it is read from before).
const DESK: P3 = [-1.56, 1.10, -1.02];
const SLOPE: f32 = -24.0;
const LEAVES: usize = 4;
/// So many links to the flex of a needle.
const FLEX: usize = 16;
// (lamps, as they were made)
const SUM: usize = 12;
const HALL: usize = 15;
const GAUGE: usize = 17;

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    let hide = if black { S::RUBBER } else { S::HIDE };
    let (hot, rgb) = if black { (S::LAMP_COLD.lit(1.10), [0.36, 0.72, 1.0]) } else { (S::LAMP_AMBER.lit(1.22), [1.0, 0.66, 0.30]) };
    // ---- the bulbs first, so that their lamps have the first numbers: dark glass, and what burns in it, that is only there when it burns
    let pear = |k: &mut Bench, way: Vec3, big: f32, m: crate::paint::Stuff| { k.lathe((-way * 0.0).into(), way.into(), &[[0.050 * big, -0.02], [0.062 * big, 0.05], [0.112 * big, 0.14], [0.128 * big, 0.21], [0.104 * big, 0.29], [0.040 * big, 0.34 + 0.02 * (big - 1.0)]], 9, m); };
    for i in 0..12 {
        let (at, way) = bulb(i);
        k.part(&format!("fire{i}"), at.into(), |k| { pear(k, way, if i == 11 { 0.99 } else { 1.06 }, hot); k.lamp((way * 0.44).into(), rgb.map(|c| c * 0.20), 1.9); });
        k.moved(at.into(), |k| { pear(k, way, if i == 11 { 0.92 } else { 1.0 }, S::GLASS.dyed(0x4A2C10, 0.9).lit(0.7)); });
    }
    // (and the light of all of them together: the left half, the right half; and what the tiles throw back)
    for (n, x) in [("sum.l", 0.95f32), ("sum.r", -0.95)] { k.part(n, [x, 3.55, -0.10], |k| k.lamp([0.0, -0.10, 0.10], rgb.map(|c| c * 1.5), 7.0)); }
    k.part("sum.f", [0.0, 0.30, -1.90], |k| k.lamp([0.0; 3], rgb.map(|c| c * 0.75), 5.0));
    // ---- the lamps for the hall: they look out
    for (n, x) in [("hall.l", 1.18f32), ("hall.r", -1.18)] {
        k.part(n, [x, 5.36, -2.42], |k| {
            k.lathe([0.0, 0.16, 0.0], [0.0, -1.0, -0.35], &[[0.05, 0.0], [0.10, 0.10], [0.30, 0.24], [0.32, 0.31]], 12, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
            k.lathe([0.0, -0.06, -0.075], [0.0, -1.0, -0.35], &[[0.20, 0.0], [0.17, 0.06], [0.07, 0.11]], 10, hot);
            k.lamp([0.0, -0.45, -1.10], rgb.map(|c| c * 1.5), 5.2);
        });
        k.pipe(&[[x, 5.50, -2.42], [x, 5.74, -2.42], [x * 0.9, 5.76, -1.6], [x * 0.84, 5.70, 0.55]], 0.032, 6, S::IRON);
        k.beam([x * 0.84, 5.72, 0.55], [x * 0.60, 4.44, 0.66], 0.05, 0.05, S::IRON);
    }
    // ---- a floor of tiles, with a drain in it
    k.stand([0.0, 0.0, -0.55], [2.5, 0.10, 2.3], if black { S::PLATE_DARK } else { S::ENAMEL }).draw(F::Top, |t, _| { for v in 0..t.h { for u in 0..t.w { if u % 8 == 0 || v % 8 == 0 { t.lift(u, v, -2.6); } } } });
    k.lathe([0.0, 0.095, -0.72], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.17, 0.012]], 10, S::GRILLE);
    k.beam([-1.25, 0.06, -1.72], [1.25, 0.06, -1.72], 0.07, 0.13, S::STEEL);
    // ---- the two chests the lungs stand on
    k.both(|k| {
        let [x, y, z] = LUNG;
        k.stand([x, 0.0, z], [0.98, y - 0.10, 0.92], S::BLACK_IRON).panel(F::Sides, 0.07);
        k.stand([x, y - 0.10, z], [1.06, 0.10, 1.00], if black { S::PLATE_DARK } else { S::PLATE_RUST });
        // ribs round them, open in front
        k.gut(&[(Vec3::new(x + 0.02, y, z + 0.52), 0.060), (Vec3::new(x + 0.05, y + 0.9, z + 0.60), 0.066), (Vec3::new(x + 0.02, y + 1.72, z + 0.50), 0.052), (Vec3::new(x - 0.02, y + 2.0, z + 0.24), 0.040)], 6, bone);
        for i in 0..4 {
            let h = y + 0.20 + 0.42 * i as f32;
            let w = [0.56, 0.62, 0.60, 0.50][i];
            for m in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(x + 0.03, h, z + 0.56), 0.038), (Vec3::new(x + m * w * 0.80, h - 0.02, z + 0.46), 0.036), (Vec3::new(x + m * w * 1.02, h - 0.06, z + 0.06), 0.031), (Vec3::new(x + m * w * 0.88, h - 0.12, z - 0.36), 0.023), (Vec3::new(x + m * w * 0.52, h - 0.17, z - 0.56), 0.009)], 5, bone); }
        }
        k.lathe([x - 0.30, 0.30, z - 0.47], [0.0, 0.0, -1.0], &[[0.075, 0.0], [0.095, 0.02], [0.095, 0.05], [0.06, 0.07]], 9, brass);
        k.gut(&[(Vec3::new(x + 0.32, 0.10, z - 0.40), 0.07), (Vec3::new(x + 0.40, 0.07, z - 0.85), 0.075), (Vec3::new(x + 0.12, 0.07, z - 1.10), 0.075), (Vec3::new(x - 0.55, 0.08, z - 0.95), 0.06)], 7, S::HOSE);
        k.block([x, 0.0, z], [1.1, 2.9, 1.1]);
    });
    // ---- the lungs: folds of hide between hoops of bone, and a lid with a valve
    for (n, m) in [("l", 1.0f32), ("r", -1.0)] {
        for i in 0..FOLDS {
            k.part(&format!("fold.{n}{i}"), [m * LUNG[0], LUNG[1] + FOLD * i as f32, LUNG[2]], |k| {
                let w = 1.0 + 0.10 * ((i as f32 + 0.6) / FOLDS as f32 * PI).sin();
                k.loft(&[([0.0, 0.0, 0.0], [0.56 * w, 0.54 * w], 2.5), ([0.0, FOLD * 0.26, 0.0], [0.80 * w, 0.76 * w], 2.6), ([0.0, FOLD * 0.50, 0.0], [0.92 * w, 0.86 * w], 2.6), ([0.0, FOLD * 0.74, 0.0], [0.80 * w, 0.76 * w], 2.6), ([0.0, FOLD, 0.0], [0.56 * w, 0.54 * w], 2.5)], [0.0, 1.0, 0.0], 12, hide);
                k.lathe([0.0, -0.018, 0.0], [0.0, 1.0, 0.0], &[[0.30 * w, 0.0], [0.33 * w, 0.018], [0.30 * w, 0.036]], 12, bone);
                // (this one has been torn, and sewn)
                if m > 0.0 && i == 2 { for q in 0..5 { let a = -0.5 + 0.18 * q as f32; k.beam([a.sin() * 0.44, FOLD * 0.36, -a.cos() * 0.42], [(a + 0.05).sin() * 0.44, FOLD * 0.62, -(a + 0.05).cos() * 0.42], 0.018, 0.018, S::STEEL); } }
            });
        }
        k.part(&format!("lid.{n}"), [m * LUNG[0], LUNG[1] + FOLD * FOLDS as f32, LUNG[2]], |k| {
            k.lathe([0.0, -0.01, 0.0], [0.0, 1.0, 0.0], &[[0.36, 0.0], [0.38, 0.03], [0.36, 0.07], [0.14, 0.12], [0.11, 0.22]], 12, brass);
            k.tube([0.0, 0.18, 0.0], [0.0, 0.80, 0.0], 0.095, 9, S::HOSE);
        });
        k.on(0, |k| { let f = k.bone(&format!("flap.{n}"), [m * (LUNG[0] - 0.30), 0.30, LUNG[2] - 0.545]); k.on(f, |k| { k.lathe([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], &[[0.055, 0.0], [0.062, 0.008], [0.05, 0.02]], 8, S::STEEL); }); });
    }
    // ---- the windpipe that joins them: an arch of rings, and a backbone over it
    let arch = |a: f32, r: f32| Vec3::new(a.cos() * ARCH[1] * r, ARCH[0] + a.sin() * ARCH[2] * r, ARCH[3]);
    let path: Vec<(Vec3, f32)> = (0..=44).map(|i| { let u = i as f32 / 44.0; (arch(u * PI, 1.0), if i & 1 == 0 { 0.128 } else { 0.104 }) }).collect();
    k.gut(&path, 8, if black { S::HOSE } else { S::GULLET });
    let spine: Vec<P3> = (0..=16).map(|i| { let p = arch((0.06 + 0.88 * i as f32 / 16.0) * PI, 1.105); [p.x, p.y, p.z + 0.06] }).collect();
    for i in 0..17 { let p = Vec3::from(spine[i]); let out = Vec3::new(p.x / ARCH[1], (p.y - ARCH[0]) / ARCH[2], 0.10).normalize(); k.gut(&[(p - out * 0.16, 0.050), (p - out * 0.02, 0.052), (p + out * 0.10, 0.030), (p + out * (0.20 + 0.05 * ((i * 5) % 3) as f32), 0.008)], 5, bone); }
    // a socket for every bulb, and a cord that feeds it
    for i in 0..11 {
        let (at, way) = bulb(i);
        k.lathe((at - way * 0.13).into(), way.into(), &[[0.034, 0.0], [0.064, 0.03], [0.064, 0.12], [0.052, 0.15]], 8, brass);
        k.tube((at - way * 0.12).into(), arch((9.0 + 16.2 * i as f32).to_radians(), 0.99).into(), 0.034, 6, S::IRON);
    }
    k.gut(&(0..=22).map(|i| { let p = arch((0.05 + 0.90 * i as f32 / 22.0) * PI, 0.985); (Vec3::new(p.x, p.y, p.z - 0.135 - 0.012 * (i % 2) as f32), 0.020) }).collect::<Vec<_>>(), 5, S::HOSE);
    // ---- behind whoever hangs there: a cabinet with three glasses in it, as high as the hall. What is in them creeps
    k.stand([0.0, 0.0, 2.02], [1.94, 3.62, 0.46], if black { S::PLATE_DARK } else { S::ENAMEL_GREEN }).panel(F::Front, 0.10);
    k.stand([0.0, 3.62, 2.02], [2.06, 0.12, 0.54], brass);
    for (i, (x, w)) in [(0.60f32, 0.20f32), (0.0, 0.30), (-0.60, 0.20)].into_iter().enumerate() {
        k.cube([x, 1.96, 1.78], [w + 0.10, 2.76, 0.06], brass);
        k.cube([x, 1.96, 1.752], [w, 2.62, 0.03], S::OIL.lit(0.6));
        let stuff = [S::OIL.lit(1.4), if black { S::LAMP_COLD } else { S::LAMP_AMBER }, S::GLASS.glow(0.25).lit(1.4)][i];
        k.part(&format!("gauge{i}"), [x, 0.66, 1.735], |k| { k.cube([0.0, 1.30, 0.0], [w * 0.72, 2.60, 0.03], stuff); if i == 1 { k.lamp([0.0, 0.9, -0.5], rgb.map(|c| c * 0.16), 1.8); } });
        for m in 0..13 { k.cube([x + w * 0.5 + 0.075, 0.68 + 0.215 * m as f32, 1.748], [if m % 3 == 0 { 0.09 } else { 0.05 }, 0.014, 0.012], S::ENAMEL); }
    }
    // the switch: it throws them over from here to outside
    k.cube([1.16, 1.42, 1.98], [0.34, 0.58, 0.10], S::RUBBER);
    k.beam([0.98, 1.42, 2.0], [1.30, 1.42, 2.0], 0.05, 0.05, S::IRON);
    k.part("switch", [1.16, 1.24, 1.92], |k| {
        k.both(|k| { k.cube([0.075, 0.17, 0.0], [0.030, 0.34, 0.022], S::COPPER); });
        k.cube([0.0, 0.34, 0.0], [0.20, 0.045, 0.030], S::RUBBER);
        k.tube([0.0, 0.34, -0.01], [0.0, 0.34, -0.16], 0.026, 6, S::ENAMEL_RED);
    });
    // ---- the desk: a board on a stalk, a book that is always open, and the last lamp over it
    let [x, y, z] = DESK;
    k.lathe([x, 0.0, z + 0.10], [0.0, 1.0, 0.0], &[[0.20, 0.0], [0.17, 0.05], [0.045, 0.12], [0.036, 0.60], [0.055, 0.66], [0.036, 0.74], [0.05, y - 0.04]], 8, bone);
    k.turned([x, y, z], [SLOPE, 0.0, 0.0], |k| {
        k.cube([x, y, z], [0.74, 0.035, 0.52], if black { S::PLATE_DARK } else { S::HIDE.lit(0.8) });
        k.cube([x, y + 0.028, z - 0.245], [0.74, 0.035, 0.03], brass);
        // (the book: a block of paper on either side of its back)
        k.both_ways(x, |k, m| { k.hull([[0.012 * m, y + 0.018, z - 0.20], [0.30 * m, y + 0.018, z - 0.20], [0.30 * m, y + 0.018, z + 0.20], [0.012 * m, y + 0.018, z + 0.20], [0.012 * m, y + 0.060, z - 0.20], [0.30 * m, y + 0.046, z - 0.20], [0.30 * m, y + 0.046, z + 0.20], [0.012 * m, y + 0.060, z + 0.20]], S::SHELL.dyed(0xC8B890, 0.8)).draw(F::Top, text); });
        for i in 0..LEAVES {
            k.part(&format!("leaf{i}"), [x, y + 0.064 + 0.002 * i as f32, z], |k| { k.sheet([0.0, 0.0, 0.20], [0.29, 0.0, 0.0], [0.0, 0.0, -0.40], S::SHELL.dyed(0xD0C098, 0.7)).draw(F::Skin, text); });
        }
        k.gut(&[(Vec3::new(x + 0.02, y + 0.062, z + 0.20), 0.008), (Vec3::new(x + 0.03, y + 0.066, z - 0.20), 0.008), (Vec3::new(x + 0.05, y - 0.02, z - 0.30), 0.008), (Vec3::new(x + 0.04, y - 0.12, z - 0.31), 0.010)], 4, S::ENAMEL_RED);
    });
    let (at, way) = bulb(11);
    k.lathe((at - way * 0.17).into(), way.into(), &[[0.03, 0.0], [0.06, 0.03], [0.10, 0.09], [0.21, 0.19], [0.225, 0.24]], 12, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
    k.gut(&[(at - way * 0.16, 0.018), (at + Vec3::new(-0.05, 0.30, 0.10), 0.018), (at + Vec3::new(-0.16, 0.36, 0.40), 0.020), (Vec3::new(-1.92, 2.10, 0.02), 0.022), (Vec3::new(-2.02, 1.40, 0.10), 0.026), (Vec3::new(-2.02, 0.95, 0.16), 0.030)], 6, brass);
    // (before the hands: they have to know where its cuffs are)
    dock::build(k, s);
    // ---- the hands: two needles on horns that grow from the arch; one that is like a hand; and what reads
    k.bare = true;
    k.both(|k| { k.gut(&[(Vec3::new(1.70, 3.46, 0.60), 0.085), (Vec3::new(1.52, 3.40, 0.34), 0.070), (Vec3::new(1.30, 3.24, 0.20), 0.074)], 7, bone); });
    k.arm("left", [1.28, 3.22, 0.16], [158.0, -24.0, 0.0], Size { upper: 0.98, fore: 0.94, heft: 0.105 }, Look::Insect, Tool::Needle(0.34));
    k.arm("right", [-1.28, 3.22, 0.16], [158.0, 24.0, 0.0], Size { upper: 0.98, fore: 0.94, heft: 0.105 }, Look::Insect, Tool::Needle(0.34));
    k.arm("hand", [1.12, 0.10, -1.46], [0.0, 30.0, 0.0], Size { upper: 0.98, fore: 0.92, heft: 0.115 }, if black { Look::Bone } else { Look::Clinic }, Tool::Hand(0.24));
    k.arm("reader", [-2.26, 0.92, 0.02], [20.0, -14.0, 0.0], Size { upper: 0.62, fore: 0.62, heft: 0.115 }, Look::Spine, Tool::Eye(0.17));
    k.bare = false;
    let (a, b) = (k.arms[0].tool, k.arms[1].tool);
    flex(k, "flex.l", (a, [0.0, -0.02, 0.06], [0.0, 0.9, 0.5]), (0, [1.62, 3.62, 0.48], [-0.6, 0.2, -0.8]), 1.9);
    flex(k, "flex.r", (b, [0.0, -0.02, 0.06], [0.0, 0.9, 0.5]), (0, [-1.62, 3.62, 0.48], [0.6, 0.2, -0.8]), 1.9);
    k.block([0.0, 0.0, 2.0], [2.0, 3.7, 0.6]);
    k.block([DESK[0], 0.0, DESK[2]], [0.7, 1.3, 0.5]);
}
/// Lines that one cannot read from here.
fn text(t: &mut crate::paint::Tile, d: &mut crate::dice::Dice) {
    for v in (2..t.h - 1).step_by(2) { let (a, b) = (1, t.w - 2 - d.int(0, 2)); for u in a..b { if d.chance(0.74) { t.lift(u, v, -4.5); } } }
}
/// A cord of few corners that swells where something runs through it.
fn flex(k: &mut Bench, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), long: f32) {
    let l = long / FLEX as f32;
    let one = k.cast(|k| { let ring = |y: f32, r: f32| Bench::round(Vec3::Y * y, Vec3::Y, r, 5); k.skin(&[ring(-l * 0.60, 0.020), ring(0.0, 0.027), ring(l * 0.60, 0.020)], [false, false], S::HOSE); });
    let links: Vec<Id> = (0..FLEX).map(|i| k.free_bone(format!("{name}.{i}"))).collect();
    for q in &links { k.on(*q, |k| k.put(&one, Affine3A::IDENTITY)); }
    k.joins.push(Join::Cord(Cord { links, a: (a.0, a.1.into(), a.2.into()), b: (b.0, b.1.into(), b.2.into()), long, stiff: 0.6, hang: 1.0, chain: false, live: 0.005 }));
}
impl Bench {
    /// The same on both sides of an upright plane at such an x: `m` is 1, and then -1; x is measured from the plane.
    fn both_ways(&mut self, x: f32, f: impl Fn(&mut Bench, f32)) {
        self.moved([x, 0.0, 0.0], |k| { f(k, 1.0); f(k, -1.0); });
    }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// How full a lung is at such a point of a breath: in, slowly; held; out, all at once and then the rest.
fn breath(u: f32) -> f32 {
    let u = u.rem_euclid(1.0);
    if u < 0.46 { soft(u / 0.46) } else if u < 0.56 { 1.0 } else if u < 0.74 { 1.0 - 0.80 * soft((u - 0.56) / 0.18) } else { 0.20 * (1.0 - soft((u - 0.74) / 0.22)) }
}
/// How long a fold is for its height when a lung is so full.
fn fold(full: f32) -> f32 {
    0.52 + 0.56 * full
}
/// Where the lens is that reads: so far along a line (0 .. 1), on such a line of the page (0 .. 1).
fn line_at(along: f32, down: f32, high: f32) -> Vec3 {
    let q = Quat::from_rotation_x(SLOPE.to_radians());
    Vec3::from(DESK) + q * Vec3::new(0.27 - 0.54 * along, 0.06 + high, 0.15 - 0.30 * down)
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = mix(n.seed as u64 ^ 0x1A3B);
    let c = n.clock;
    let near = n.clocks.near;
    let there = since(near, 0.8, 2.6);
    // ---- the lungs breathe, never together. Somebody comes: they draw a long breath, and hold it
    let hold = if near >= 0.0 { soft(near / 0.7) * (1.0 - soft((near - 2.6) / 0.9)) } else { 0.0 };
    for (k, side) in ["l", "r"].into_iter().enumerate() {
        let u = n.run / [4.1, 5.3][k] + k as f32 * 0.37;
        let full = breath(u) * (0.86 + 0.14 * stir(u.floor(), s ^ k as u64)) * (1.0 - hold) + 1.08 * hold;
        lung(rig, p, side, full);
        p.turn(rig.bone(&format!("flap.{side}")), Vec3::X, 24.0 * (breath(u + 0.05) - full).max(0.0) * 6.0);
    }
    // ---- they burn on whoever hangs there, and on nothing else. But the last one has got a taste of whoever comes near
    let taste = there * (0.34 + 0.10 * stir(c * 7.0, s ^ 3) + 0.07 * stir(c * 2.1, s ^ 4)).max(0.05) * n.rate.max(0.2);
    for i in 0..12 { p.lamp[i] *= if i == 11 { taste } else { 0.0 }; }
    for i in SUM..GAUGE { p.lamp[i] *= 0.0; }
    for i in 0..12 { if p.lamp[i] < 0.01 { p.grow[rig.bone(&format!("fire{i}")) as usize] = Vec3::splat(GONE); } }
    p.lamp[GAUGE] *= 0.25;
    for i in 0..3 { p.grow[rig.bone(&format!("gauge{i}")) as usize].y *= 0.02 + 0.006 * (1.0 + stir(c * 0.8, s ^ (9 + i as u64))) + if i == 1 { 0.05 * taste } else { 0.0 }; }
    for i in 0..LEAVES { p.turn(rig.bone(&format!("leaf{i}")), Vec3::Z, [2.0, 176.0, 178.0, 4.0][i] + stir(c * 0.5, s ^ (20 + i as u64)) * 1.5); }
    // ---- what reads is asleep, its lid down on the page. When there is light it wakes; it looks who it is by; and then it reads
    let e = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -5.0));
    let asleep = line_at(0.52, 0.55, 0.17) + Vec3::new(0.0, 0.01 * (c * 0.8).sin(), 0.0);
    let t = near.max(0.0);
    let long = 2.7;
    let (row, along) = (((t - 2.2).max(0.0) / long).floor(), ((t - 2.2).max(0.0) / long).fract());
    let down = (row * 0.09 + stir(row, s) * 0.02).rem_euclid(1.0);
    let along = if along < 0.86 { along / 0.86 } else { 1.0 - soft((along - 0.86) / 0.14) };
    let page = line_at(along, down, 0.16 + 0.015 * stir(c * 0.9, s ^ 6));
    // (now and then it looks up again, to see whether there is still somebody)
    let up = (soft((t - 0.35) / 0.4) * (1.0 - soft((t - 1.7) / 0.5))).max(soft((stir(t * 0.21, s ^ 7) - 0.55) * 5.0) * soft((t - 6.0) / 2.0));
    let looks = Vec3::from(DESK) + Vec3::new(0.05, 0.46, -0.16);
    let at = asleep.lerp(page.lerp(looks, up), there);
    let q = Quat::from_rotation_x(SLOPE.to_radians()) * Vec3::NEG_Y;
    let way = q.lerp((e - at).normalize_or(q), up * there).normalize_or(q);
    let blink = if stir(c * 1.9, s ^ 8) > 0.9 { 0.1 } else { 1.0 };
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == rig.arms[rig.arm("reader")].tool) { p.lamp[l] *= 0.02 + 0.10 * there; }
    p.reach[rig.arm("reader")] = Some(Reach { from: Spot::At(at), to: Spot::At(at), mix: 1.0, arc: Vec3::ZERO, way: (Way::Dir(way), Way::Dir(way), 1.0), roll: 0.0, open: 0.04 + 0.86 * there * blink, shake: Vec3::ZERO });
    // ---- the needles rub against each other like the legs of a fly; the hand rests on the tiles, turns itself over, and is held out when somebody is there
    let rub = soft((stir(c * 0.13, s ^ 30) + 0.1) * 3.0) * (1.0 - there);
    for (a, x) in [("left", 1.0f32), ("right", -1.0)] {
        let home = Vec3::new(x * (0.62 - 0.48 * rub), 2.36 + 0.10 * stir(c * 0.3, s ^ 31), 0.10 - 0.10 * rub);
        let go = home + Vec3::new(0.0, 0.10 * rub * (c * 5.0 + x).sin(), 0.06 * rub * (c * 5.0 + x * 1.6).cos()) + Vec3::new(stir(c * 0.21, s ^ 33) * 0.08, 0.0, 0.0) * (1.0 - rub);
        let to = go.lerp(home + (e - home).normalize_or(Vec3::NEG_Z) * 0.35 + Vec3::Y * 0.10, there);
        let d = Vec3::new(-x * 0.55 * rub, -1.0 + 0.4 * rub, -0.35).normalize();
        p.reach[rig.arm(a)] = Some(Reach { from: Spot::At(to), to: Spot::At(to), mix: 1.0, arc: Vec3::ZERO, way: (Way::Dir(d), Way::To(Spot::At(e)), there), roll: 40.0 * stir(c * 0.4, s ^ 34), open: 0.0, shake: Vec3::ZERO });
    }
    let over = soft(stir(c * 0.16, s ^ 40) * 2.0);
    let rest = Vec3::new(0.78, 0.36 + 0.16 * over + 0.02 * stir(c * 0.6, s ^ 41), -1.30 + 0.05 * stir(c * 0.3, s ^ 42));
    let gives = Vec3::new(0.62, 1.12, -1.72) + (e - Vec3::new(0.62, 1.12, -1.72)).normalize_or(Vec3::NEG_Z) * 0.22;
    let at = rest.lerp(gives, there);
    let d = Vec3::new(-0.2, -1.0 + 0.9 * over, -0.35).normalize_or(Vec3::NEG_Y);
    p.reach[rig.arm("hand")] = Some(Reach { from: Spot::At(at), to: Spot::At(at), mix: 1.0, arc: Vec3::ZERO, way: (Way::Dir(d), Way::dir([-0.05, 0.10, -1.0]), there), roll: 180.0 * over * (1.0 - there) + 176.0 * there, open: 0.35 + 0.45 * there + 0.25 * stir(c * 0.7, s ^ 44), shake: Vec3::ZERO });
    dock::habit(rig, p, n);
}
/// A lung is so full: every fold as long as that makes it, one on the other, and the lid on top.
fn lung(rig: &Rig, p: &mut Pose, side: &str, full: f32) {
    for i in 0..FOLDS {
        let k = fold(full);
        let b = rig.bone(&format!("fold.{side}{i}"));
        p.grow[b as usize].y *= k;
        let w = 1.06 - 0.10 * (k - 0.52);
        p.grow[b as usize].x *= w;
        p.grow[b as usize].z *= w;
        p.slide(b, Vec3::Y * (FOLD * i as f32 * (k - 1.0)));
    }
    p.slide(rig.bone(&format!("lid.{side}")), Vec3::Y * (FOLD * FOLDS as f32 * (fold(full) - 1.0)));
}

// ------------------------------------------------------------------------------------------------ what it does with somebody

struct Play<'a> {
    rig: &'a Rig,
    j: &'a Job,
    s: Score,
    d: dock::Dock,
    m: Hands,
    /// the needles: the one at +x, the one at -x
    n: [Hand; 2],
    hand: Hand,
    eye: Hand,
    folds: [[Id; FOLDS]; 2],
    lids: [Id; 2],
    flaps: [Id; 2],
    fire: [Id; 12],
    /// until when each lung has something to do
    air: [f32; 2],
    /// how brightly each bulb burns; and are they switched over to the hall?
    lit: [f32; 12],
    outside: bool,
}

impl Play<'_> {
    fn awake(&self) -> bool {
        self.j.awake && self.j.has & Part::Head.bit() != 0
    }
    fn kind(&self) -> bool {
        self.j.cruel < 0.34
    }
    fn hard(&self) -> bool {
        self.j.cruel > 0.62
    }
    fn say(&mut self, t: f32, who: Voice, about: &'static str) {
        if self.j.awake || who != Voice::Victim { self.s.say(t, who, about); }
    }
    /// How much is left in them, as one sees it.
    fn sinks(&mut self, t: f32, secs: f32, power: f32, lid: f32, fight: f32) {
        if self.awake() {
            self.s.power(0, t, secs, Some(power));
            for e in 0..2 { self.s.lid(0, e, t + e as f32 * 0.07, secs, Some(lid)); }
        }
        self.s.fight(0, t, secs, if self.j.awake { fight } else { 0.0 });
    }
    /// A lung goes to so full.
    fn air(&mut self, side: usize, t: f32, secs: f32, full: f32, e: Ease) -> f32 {
        let t = t.max(self.air[side]);
        let k = fold(full);
        for (i, b) in self.folds[side].into_iter().enumerate() {
            self.s.go(b, Dof::Long, t, secs, k - 1.0, e);
            self.s.go(b, Dof::Y, t, secs, FOLD * i as f32 * (k - 1.0), e);
        }
        self.s.go(self.lids[side], Dof::Y, t, secs, FOLD * FOLDS as f32 * (k - 1.0), e);
        self.air[side] = t + secs;
        t + secs
    }
    /// One breath: in, and out with a flap. `out` is the moment at which it is let go.
    fn breath(&mut self, side: usize, out: f32, long: f32, deep: f32) {
        let i = (out - long * 0.62).max(self.air[side]);
        let at = Spot::On(self.lids[side], Vec3::ZERO);
        self.air(side, i, (out - i).max(0.1), deep, Ease::Soft);
        self.air(side, out, long * 0.20, 0.16, Ease::In);
        self.air(side, out + long * 0.20, long * 0.12, 0.05, Ease::Out);
        self.s.hum_to(i, (out - i).max(0.1), "arm.on.mill.lung", at, [0.15, 0.40], [0.9, 1.15]);
        self.s.sound(out, "arm.mill.breath", at, 0.35 + 0.25 * deep, 1.0 - 0.1 * side as f32);
        self.s.go(self.flaps[side], Dof::RX, out, 0.10, -38.0, Ease::Hit);
        self.s.go(self.flaps[side], Dof::RX, out + 0.4, 0.35, 0.0, Ease::Soft);
    }
    /// They go on breathing until then, never together.
    fn breathes(&mut self, from: f32, until: f32, long: f32) {
        for side in 0..2 {
            let long = long * [1.0, 1.24][side];
            let mut t = from.max(self.air[side]) + long * (0.6 + 0.3 * side as f32);
            while t < until { let deep = self.s.dice.range(0.72, 1.0); self.breath(side, t, long, deep); t += long * self.s.dice.range(0.95, 1.10); }
        }
    }
    /// A bulb burns so brightly from then on, and the whole bay with it.
    fn burns(&mut self, i: usize, t: f32, secs: f32, to: f32) {
        self.lit[i] = to;
        if to > 0.01 { self.seen(i, t, true); } else { self.seen(i, t + secs, false); }
        self.s.lamp(i, t, secs, to);
        if self.outside { return; }
        let half = |a: usize, b: usize| self.lit[a..b].iter().sum::<f32>() / (b - a) as f32;
        let (l, r) = (half(0, 6), half(6, 12));
        self.s.lamp(SUM, t, secs, l);
        self.s.lamp(SUM + 1, t, secs, r);
        self.s.lamp(SUM + 2, t, secs, (l + r) * 0.5);
    }
    /// (what burns in it is there only as long as it burns)
    fn seen(&mut self, i: usize, t: f32, yes: bool) {
        self.s.shown(self.fire[i], t.max(0.02), 0.03, yes);
    }
    /// It comes on, not at once: a wire that has to be got hot.
    fn lights(&mut self, i: usize, t: f32, to: f32) {
        let tries = self.s.dice.int(0, 2);
        let mut q = t;
        self.seen(i, t, true);
        for _ in 0..tries { self.s.lamp(i, q, 0.03, to * 0.7); self.s.lamp(i, q + 0.05, 0.04, 0.08); q += self.s.dice.range(0.09, 0.16); }
        self.s.sound(q, "arm.mill.bulb", Spot::At(bulb(i).0), 0.35, 0.8 + 0.05 * i as f32);
        self.burns(i, q, 0.16, to * 1.25);
        self.burns(i, q + 0.18, 0.3, to);
    }
    /// It goes out: yellow, red, a thread; and nothing.
    fn dies(&mut self, i: usize, t: f32, secs: f32, last: f32) {
        self.burns(i, t, secs * 0.45, 0.42 * self.lit[i].max(0.3));
        self.burns(i, t + secs * 0.5, secs * 0.45, last);
        self.s.sound(t + secs * 0.9, "arm.mill.filament", Spot::At(bulb(i).0), 0.25, 1.2 - 0.03 * i as f32);
    }
    /// The gauge in the middle of the cabinet: how much there is in them.
    fn gauge(&mut self, t: f32, secs: f32, to: f32) {
        let b = self.rig.bone("gauge1");
        self.s.go(b, Dof::Long, t, secs, to.max(0.02) - 1.0, Ease::Soft);
        self.s.lamp(GAUGE, t, secs, 0.25 + 0.75 * to);
    }
    /// Something runs up through a flex, out of them, or down into them.
    fn runs(&mut self, side: usize, t: f32, thick: f32, out: bool) {
        let b = self.rig.bone(["flex.l.0", "flex.r.0"][side]);
        throat::swells(&mut self.s, b, FLEX, t, 0.42, thick, !out);
    }
    /// Both needles go in at the neck, one after the other: warmed in the hand, or not; said beforehand, or not. A hand sees to the chin. Says when the second is in.
    fn connects(&mut self, t: f32) -> f32 {
        let (m, kind, hard, awake) = (self.m, self.kind(), self.hard(), self.awake());
        let first = self.s.dice.below(2);
        let neck = |side: usize| { let x = [1.0f32, -1.0][side]; (Spot::limb(J::Neck, [x * 0.052, 0.042, 0.006]), Vec3::new(x, 0.62, 0.10).normalize()) };
        self.say(t - 0.2, Voice::Staff, "says");
        // ---- the hand first
        let chin = Spot::limb(J::Neck, [0.02, 0.055, -0.135]);
        self.hand.t = t - 1.2;
        let s = &mut self.s;
        s.open(&self.hand, 0.7, 0.4, Ease::Soft);
        s.point(&self.hand, Way::dir([-0.30, 0.55, 0.80]), 0.6);
        s.roll(&self.hand, 0.0, 0.5, Ease::Soft);
        s.to(&mut self.hand, chin.off([0.06, -0.16, -0.24]), m.secsish(1.1), if hard { Ease::Snap } else { Ease::Soft });
        if kind { s.wait(&mut self.hand, 0.5); }
        s.to(&mut self.hand, chin, m.secsish(0.45), if hard { Ease::Hit } else { Ease::Soft });
        s.open(&self.hand, if hard { 0.12 } else { 0.35 }, 0.25, Ease::Soft);
        s.sees(0, self.hand.t - 0.3, Some(aside([0.0, 2.9, -2.6])));
        let held = self.hand.t;
        // ---- and the needles
        for (k, side) in [first, 1 - first].into_iter().enumerate() {
            let (at, way) = neck(side);
            let h = &mut self.n[side];
            h.t = h.t.max(held - 0.5 + 1.5 * k as f32);
            if kind && k == 0 {
                // (it is held under the bulb nearest to it, that is still a little warm from the one before)
                s.point(h, Way::dir([way.x * -0.4, 0.8, 0.2]), 0.4);
                s.to(h, Spot::at([way.x * 0.95, 3.30, -0.06]), m.secsish(0.7), Ease::Soft);
                s.wait(h, 0.7);
            }
            if hard && k == 0 && awake { s.waits_to_be_seen(h, &m, true); }
            s.point(h, Way::Body(J::Neck, -way), 0.5);
            s.comes_near(h, &m, at, way, 0.30);
            if !hard { s.makes_sure(h, &m, at, way); }
            if hard && s.dice.chance(0.5) {
                s.to(h, at.off((way * 0.012 + Vec3::Y * 0.035).into()), 0.10, Ease::Hit);
                s.sound(h.t, "arm.mill.needle", at, 0.4, 1.3);
                s.cue(h.t, What::Hurt(0.15));
                s.to(h, at.off((way * 0.09).into()), 0.2, Ease::Out);
                s.wait(h, 0.3 + 0.5 * m.cruel);
            }
            s.to(h, at.off((way * 0.07).into()), m.secsish(0.3), Ease::Soft);
            s.to(h, at, if kind { 0.45 } else { 0.12 }, if kind { Ease::Soft } else { Ease::Hit });
            s.sound(h.t, "arm.mill.needle", at, 0.6, 1.1);
            s.cue(h.t, What::Hurt(if kind { 0.15 } else { 0.35 }));
            s.fx(h.t, 0.14, Fx::Crackle, at, way.into(), 0.7);
            s.fight(0, h.t, 0.08, if awake { (self.j.fight + 0.35).min(1.0) } else { 0.0 });
            s.fight(0, h.t + 0.4, 0.6, if awake { self.j.fight * 0.8 } else { 0.0 });
        }
        // the hand stays where it is with whoever is kind; with others it has better things to do
        if !kind { self.hand.t = self.hand.t.max(self.n[1 - first].t); let s = &mut self.s; s.open(&self.hand, 0.8, 0.2, Ease::Out); s.home(&mut self.hand, 0.9); }
        self.n[0].t.max(self.n[1].t)
    }
    /// The needles are drawn, and what they have left is dabbed.
    fn draws(&mut self, t: f32) -> f32 {
        let m = self.m;
        let mut end = t;
        for (k, side) in [0usize, 1].into_iter().enumerate() {
            let x = [1.0f32, -1.0][side];
            let at = Spot::limb(J::Neck, [x * 0.052, 0.042, 0.006]);
            let h = &mut self.n[side];
            h.t = h.t.max(t + 0.5 * k as f32);
            self.s.to(h, at.off([x * 0.16, 0.10, 0.02]), m.secsish(0.35), if self.j.cruel > 0.62 { Ease::Hit } else { Ease::Soft });
            self.s.fx(h.t - 0.1, 0.10, Fx::Crackle, at, [x, 0.3, 0.0], 0.5);
            self.s.sound(h.t - 0.1, "arm.mill.needle", at, 0.4, 0.8);
            self.s.home(h, 1.0);
            end = end.max(h.t - 0.7);
        }
        if self.kind() {
            self.hand.t = self.hand.t.max(end - 0.3);
            self.s.wipes_up(&mut self.hand, &m, Spot::limb(J::Neck, [0.05, 0.05, -0.03]), Vec3::new(0.7, 0.0, -0.7));
            end = end.max(self.hand.t - 0.3);
        }
        end
    }
    /// It looks at a line of the page, from one end to the other; `secs` long.
    fn reads(&mut self, row: f32, secs: f32) {
        let s = &mut self.s;
        let q = Quat::from_rotation_x(SLOPE.to_radians()) * Vec3::NEG_Y;
        s.point(&self.eye, Way::Dir(q), 0.2);
        s.to(&mut self.eye, Spot::At(line_at(0.0, row, 0.16)), 0.24, Ease::Soft);
        // (by three words, and a stop, and three words)
        let n = s.dice.int(2, 4);
        for i in 0..n { let u = (i + 1) as f32 / n as f32; s.to(&mut self.eye, Spot::At(line_at(u, row, 0.155)), secs / n as f32 * 0.82, Ease::Soft); let w = secs / n as f32 * 0.18; s.wait(&mut self.eye, w); }
    }
    /// A leaf is turned over by a wire in the back of the book.
    fn turns(&mut self, i: usize, t: f32) {
        let b = self.rig.bone(&format!("leaf{}", i % LEAVES));
        let was = self.s.now(b, Dof::RZ, t);
        self.s.go(b, Dof::RZ, t, 0.75, if was < 90.0 { 175.0 } else { 3.0 }, Ease::Soft);
        self.s.sound(t + 0.1, "arm.mill.page", Spot::At(DESK.into()), 0.4, 1.0);
    }
    /// It looks up: at the bulb, at them.
    fn glances(&mut self, at: Spot, secs: f32) {
        let s = &mut self.s;
        s.point(&self.eye, Way::To(at), 0.3);
        s.to(&mut self.eye, Spot::At(Vec3::from(DESK) + Vec3::new(0.08, 0.48, -0.10)), 0.4, Ease::Snap);
        s.open(&self.eye, 0.95, 0.15, Ease::Snap);
        s.wait(&mut self.eye, secs);
    }
    fn ends(mut self, t: f32) -> Score {
        for h in [0usize, 1] { if self.n[h].t > 0.0 { self.s.home(&mut self.n[h], 0.8); } }
        for h in [&mut self.hand, &mut self.eye] { if h.t > 0.0 { self.s.home(h, 0.8); } }
        let end = self.d.goes(&mut self.s, t);
        self.s.sound(end - 0.45, "arm.mill.clip", Spot::On(self.d.frame, Vec3::ZERO), 0.7, 1.0);
        let end = self.s.long.max(end);
        let from = self.air[0].min(self.air[1]);
        self.breathes(from, end - 1.0, 4.2);
        self.s.long = end;
        self.s.done()
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    let worn = s.dice.range(0.1, 0.6);
    let m = Hands::new(j.cruel, worn, 1.12 - 0.32 * j.cruel);
    let (n, hand, eye) = ([s.hand(rig.arm("left")), s.hand(rig.arm("right"))], s.hand(rig.arm("hand")), s.hand(rig.arm("reader")));
    let b = |n: String| rig.bone(&n);
    let folds = ["l", "r"].map(|q| std::array::from_fn(|i| b(format!("fold.{q}{i}"))));
    let (lids, flaps) = (["l", "r"].map(|q| b(format!("lid.{q}"))), ["l", "r"].map(|q| b(format!("flap.{q}"))));
    // ---- all of this is moved from here now: lungs, lamps, the glass
    for q in folds.iter().flatten().chain(&lids).chain(&flaps) { s.mine(*q); }
    for i in 0..=GAUGE { s.mine_lamp(i); }
    let gauge = rig.bone("gauge1");
    s.mine(gauge);
    for side in 0..2 { for (i, q) in folds[side].into_iter().enumerate() { s.set(q, Dof::Long, fold(0.3) - 1.0); s.set(q, Dof::Y, FOLD * i as f32 * (fold(0.3) - 1.0)); } s.set(lids[side], Dof::Y, FOLD * FOLDS as f32 * (fold(0.3) - 1.0)); }
    for i in 0..LEAVES { let q = b(format!("leaf{i}")); s.mine(q); s.set(q, Dof::RZ, [2.0, 176.0, 178.0, 4.0][i]); }
    for i in 0..=GAUGE { s.lamp(i, 0.0, 0.01, 0.0); }
    s.set(gauge, Dof::Long, -0.97);
    let t = d.comes(&mut s, rig, j);
    let t = d.lowers(&mut s, t + 0.2, 2.2, dock::DROP);
    let fire: [Id; 12] = std::array::from_fn(|i| b(format!("fire{i}")));
    for q in fire { s.mine(q); s.shown(q, 0.0, 0.0, false); }
    let mut p = Play { rig, j, s, d, m, n, hand, eye, folds, lids, flaps, fire, air: [0.0; 2], lit: [0.0; 12], outside: false };
    p.s.sees(0, 0.0, Some(Spot::at([0.0, 3.6, 0.4])));
    p.s.sees(0, t - 2.4, None);
    p.say(t - 1.0, Voice::Victim, "dark");
    match j.option {
        0 => cell(p, t),
        1 => slow(p, t),
        2 => hall(p, t),
        _ => fill(p, t),
    }
}

/// One bulb a second, a stroke of a lung to each, until all twelve of somebody are on the wall. Then from the left they go again.
fn cell(mut p: Play, t: f32) -> Score {
    p.breathes(0.0, t - 1.5, 4.0);
    let t = p.connects(t);
    p.gauge(t, 0.8, 0.98);
    let f = p.j.fight;
    // ---- on
    let first = ((t + 0.5) / (BEAT * 0.92)).ceil() * BEAT * 0.92;
    let dead = if p.s.dice.chance(0.55) { p.s.dice.int(3, 9) as usize } else { 99 };
    let mut q = first;
    for i in 0..12 {
        p.breath(i % 2, q, 1.75, 0.55 + 0.04 * i as f32);
        p.runs(i % 2, q - 0.36, 0.9, true);
        if i == dead {
            // it does not come; it is waited for; it comes, too late, and too bright, as if it were ashamed of itself
            p.burns(i, q, 0.05, 0.12);
            p.say(q + 0.5, Voice::Staff, "dead");
            for _ in 0..3 { q += p.s.dice.range(0.35, 0.60); p.s.lamp(i, q, 0.03, 0.5); p.s.lamp(i, q + 0.07, 0.05, 0.08); p.s.sound(q, "arm.mill.glass", Spot::At(bulb(i).0), 0.3, 1.3); }
            q += 0.4;
            p.lights(i, q, 1.15);
        } else {
            p.lights(i, q, 1.0);
        }
        let u = (i + 1) as f32 / 12.0;
        if p.awake() { p.s.power(0, q + 0.1, 0.4, Some(1.0 - 0.45 * u)); }
        p.s.fight(0, q + 0.05, 0.08, if p.awake() { (f + 0.2).min(1.0) * (1.0 - 0.6 * u) } else { 0.0 });
        p.s.fight(0, q + 0.3, 0.4, if p.awake() { f * (1.0 - 0.7 * u) + 0.06 } else { 0.0 });
        if i == 0 { p.say(q + 0.5, Voice::Victim, "first"); }
        q += BEAT * 0.92;
    }
    // ---- all of them. One could sew by it
    p.s.sees(0, q - 2.0, Some(aside([0.6, 3.6, -2.4])));
    p.say(q + 0.2, Voice::Staff, "counts");
    p.say(q + 0.9, Voice::Watcher, "bright");
    p.say(q + 1.5, Voice::Victim, "all");
    if p.hard() {
        // they are shown it: a hand turns the face up into their own light
        p.hand.t = p.hand.t.max(q - 0.8);
        let chin = Spot::limb(J::Neck, [0.03, 0.045, -0.140]);
        p.s.point(&p.hand, Way::dir([-0.3, 0.6, 0.75]), 0.4);
        p.s.to(&mut p.hand, chin.off([0.08, -0.14, -0.20]), 0.6, Ease::Snap);
        p.s.to(&mut p.hand, chin, 0.25, Ease::Hit);
        p.s.open(&p.hand, 0.1, 0.2, Ease::Snap);
        p.s.sees(0, p.hand.t, Some(aside([-0.3, 4.2, -1.8])));
        p.s.wait(&mut p.hand, 2.2);
        p.s.open(&p.hand, 0.9, 0.15, Ease::Snap);
        p.s.home(&mut p.hand, 0.8);
    }
    let bright = 1.6 + 1.6 * p.m.cruel;
    let mut q = q + bright;
    // ---- and brown, from the left; the lungs have nothing to do any more but breathe
    p.breathes(q, q + 7.0, 3.4);
    let one = p.s.dice.range(0.42, 0.62);
    let burst = if p.s.dice.chance(0.35) { p.s.dice.int(4, 10) as usize } else { 99 };
    p.say(q + 1.2, Voice::Victim, "sinks");
    p.s.sees(0, q + 2.0, None);
    for i in 0..12 {
        let u = (i + 1) as f32 / 12.0;
        let last = i == 11;
        if i == burst {
            let (at, way) = bulb(i);
            p.burns(i, q, 0.04, 2.2);
            p.burns(i, q + 0.07, 0.03, 0.0);
            p.s.fx(q + 0.06, 0.12, Fx::Shards, Spot::At(at + way * 0.2), way.into(), 1.4);
            p.s.sound(q + 0.06, "arm.mill.burst", Spot::At(at), 0.9, 1.1);
            p.s.cue(q + 0.1, What::Dread(0.3));
        } else {
            p.dies(i, q, if last { 2.4 } else { 1.0 }, if last && p.kind() { 0.05 } else { 0.0 });
        }
        p.gauge(q, 0.6, 0.98 * (1.0 - u) + 0.02);
        p.sinks(q, 0.6, 0.55 * (1.0 - u) + 0.05, 0.85 - 0.60 * u, 0.12 * (1.0 - u) + 0.03);
        q += if i == 10 { 1.1 } else { one };
    }
    p.s.deed(q - 0.6, Deed::Drain(0.95));
    q += 1.6;
    p.say(q, Voice::Staff, "left");
    if p.kind() {
        // the hand covers the last of it, so that the gauge does not see
        p.s.wait(&mut p.hand, 0.1);
    }
    let q = p.draws(q);
    p.ends(q + 0.4)
}

/// To the last bulb, and somebody reads by it. They try to hold out until the page is done.
fn slow(mut p: Play, t: f32) -> Score {
    p.breathes(0.0, t - 1.5, 4.0);
    let t = p.connects(t);
    p.gauge(t, 0.8, 0.98);
    // ---- all of them at once, from the middle outward: there is no hurry any more
    let mut order: Vec<usize> = (0..12).collect();
    order.sort_by_key(|i| (*i as i32 - 5).abs());
    for (k, i) in order.into_iter().enumerate() { p.lights(i, t + 0.4 + 0.14 * k as f32, 0.95); }
    for side in 0..2 { p.breath(side, t + 0.9 + 0.3 * side as f32, 1.6, 1.0); }
    let begin = t + 2.6;
    let secs = p.s.dice.range(34.0, 40.0);
    p.breathes(t + 2.0, begin + secs, 4.6);
    // ---- what reads wakes, looks who it is by today, and finds its place
    p.eye.t = t + 0.9;
    p.s.open(&p.eye, 0.9, 0.5, Ease::Soft);
    p.glances(Spot::limb(J::Face, [0.0; 3]), 0.8 + 0.8 * p.m.cruel);
    p.say(p.eye.t - 0.3, Voice::Staff, "reads");
    p.s.sees(0, p.eye.t - 0.6, Some(aside([DESK[0], 1.7, DESK[2] - 0.6])));
    let f = p.j.fight;
    // ---- a bulb goes about every so often, and always the one furthest from the book
    let every = secs / 11.4;
    let mut row = p.s.dice.range(0.0, 0.3);
    let mut leaf = 0;
    let flicker = p.s.dice.int(4, 7) as usize;
    for i in 0..11 {
        let q = begin + every * (i as f32 + p.s.dice.range(0.75, 1.0));
        let u = (i + 1) as f32 / 12.0;
        // it reads until then
        while p.eye.t + 2.3 < q {
            let secs = p.s.dice.range(1.5, 2.1);
            p.reads(row, secs);
            row += 0.115;
            if row > 0.95 { row = 0.03; let t = p.eye.t; p.turns(leaf, t); leaf += 1; p.s.wait(&mut p.eye, 0.7); }
        }
        p.dies(i, q, 1.5, 0.0);
        p.gauge(q, 1.2, 0.98 * (1.0 - u) + 0.05);
        p.sinks(q, 1.4, 0.95 - 0.62 * u, 0.95 - 0.42 * u, f * (1.0 - u) * 0.5 + 0.08);
        if i == 3 { p.s.deed(q + 1.0, Deed::Drain(0.50)); p.say(q + 1.4, Voice::Victim, "sinks"); }
        if i == flicker {
            // the light trembles, and the place is lost: that is noticed
            let e = p.eye.t.max(q + 0.6);
            p.eye.t = e;
            for k in 0..5 { p.s.lamp(11, e + 0.13 * k as f32, 0.05, if k % 2 == 0 { 0.35 } else { 0.9 }); }
            p.s.lamp(11, e + 0.8, 0.4, 0.55);
            p.glances(Spot::At(bulb(11).0), 0.4);
            p.glances(Spot::limb(J::Face, [0.0; 3]), 0.7 + p.m.cruel);
            p.say(p.eye.t - 0.5, Voice::Staff, "more");
            p.hand.t = p.hand.t.max(p.eye.t - 0.9);
            if p.hard() {
                // two fingers on the cheek: awake, please
                let cheek = Spot::limb(J::Face, [0.12, -0.03, 0.02]);
                p.s.point(&p.hand, Way::Body(J::Face, Vec3::new(-1.0, 0.0, 0.25).normalize()), 0.4);
                p.s.open(&p.hand, 0.45, 0.3, Ease::Soft);
                p.s.to(&mut p.hand, cheek.off([0.20, 0.02, -0.06]), 0.7, Ease::Snap);
                for _ in 0..2 { p.s.to(&mut p.hand, cheek, 0.09, Ease::Hit); p.s.sound(p.hand.t, "arm.mill.tap", cheek, 0.4, 1.3); p.s.to(&mut p.hand, cheek.off([0.12, 0.02, -0.04]), 0.16, Ease::Out); }
                p.s.cue(p.hand.t, What::Hurt(0.12));
                p.s.home(&mut p.hand, 0.9);
            }
            let e = p.eye.t;
            p.s.lamp(11, e - 0.3, 0.3, 1.0);
            if p.awake() { p.s.power(0, e - 0.3, 0.3, Some(0.85)); p.s.power(0, e + 0.6, 2.0, Some(0.95 - 0.62 * u)); for x in 0..2 { p.s.lid(0, x, e - 0.3, 0.2, Some(1.0)); } }
        }
    }
    // ---- the twelfth. It reads close to the paper; whoever hangs there holds on to the end of the sentence
    let q = p.eye.t.max(begin + secs * 0.97);
    p.eye.t = q;
    p.say(q + 0.4, Voice::Victim, "holds");
    p.s.sees(0, q, Some(aside([DESK[0], 1.6, DESK[2] - 0.5])));
    if p.awake() { p.s.power(0, q, 0.5, Some(0.75)); for x in 0..2 { p.s.lid(0, x, q, 0.4, Some(0.95)); } }
    p.s.fight(0, q, 0.6, if p.awake() { 0.45 } else { 0.0 });
    let lines = p.s.dice.int(2, 3);
    let cut = !p.kind() && p.s.dice.chance(0.6);
    let mut b = 1.0f32;
    for k in 0..lines {
        let e = p.eye.t;
        p.s.lamp(11, e, 0.3, (b * 1.2).min(1.2));
        b *= 0.62;
        p.s.lamp(11, e + 0.5, 1.9, b);
        p.gauge(e, 1.6, 0.05 * b);
        let last = k + 1 == lines;
        let row = 0.70 + 0.10 * k as f32;
        if last && cut {
            // (in the middle of the line)
            let s = &mut p.s;
            s.to(&mut p.eye, Spot::At(line_at(0.0, row, 0.12)), 0.3, Ease::Soft);
            s.to(&mut p.eye, Spot::At(line_at(0.55, row, 0.10)), 1.1, Ease::Soft);
        } else { p.reads(row, 1.9); }
        if p.awake() { p.s.power(0, e + 0.6, 1.5, Some(0.70 * b)); }
    }
    let q = p.eye.t;
    p.dies(11, q - 0.2, 0.9, if p.kind() { 0.04 } else { 0.0 });
    p.sinks(q, 0.9, 0.05, 0.14, 0.02);
    p.gauge(q, 0.6, 0.0);
    p.s.deed(q + 0.6, Deed::Drain(1.0));
    p.s.cue(q + 0.8, What::Dread(0.4));
    // ---- it stays bent over the page in the dark, for a while; and then it looks up to where they were
    let w = 1.4 + 1.2 * p.s.dice.f();
    p.s.wait(&mut p.eye, w);
    p.say(p.eye.t - 0.2, Voice::Staff, "shut");
    p.glances(Spot::limb(J::Face, [0.0; 3]), 0.9);
    let e = p.eye.t;
    if p.hard() { p.turns(leaf, e - 0.4); p.turns(leaf + 1, e - 0.1); }
    p.s.open(&p.eye, 0.04, 0.5, Ease::Soft);
    let q = p.draws(e - 0.6);
    p.ends(q.max(e) + 0.2)
}

/// Switched over: here it is dark, and outside it grows light, and nobody there looks up.
fn hall(mut p: Play, t: f32) -> Score {
    p.breathes(0.0, t - 1.5, 4.0);
    let t = p.connects(t);
    p.gauge(t, 0.8, 0.98);
    let f = p.j.fight;
    let mut q = t + 0.4;
    for i in 0..12 { p.lights(i, q, 0.9); q += p.s.dice.range(0.12, 0.22); }
    for side in 0..2 { p.breath(side, t + 1.0 + 0.4 * side as f32, 1.5, 1.0); }
    p.say(q - 0.4, Voice::Victim, "first");
    p.say(q + 0.3, Voice::Staff, "switch");
    // ---- the switch is thrown by itself: there is a wire to it from the desk. Over; or over, and back, and over, because it can be done
    let sw = p.rig.bone("switch");
    let at = Spot::On(sw, Vec3::new(0.0, 0.3, 0.0));
    let plays = if p.hard() { p.s.dice.int(2, 3) } else { 1 };
    let mut q = q + 1.0;
    let mut dark = q;
    let low = |p: &mut Play, q: f32, on: f32| { for i in 0..12 { p.s.lamp(i, q, 0.05, on); p.seen(i, q + 0.02, on > 0.0); } for i in 0..3 { p.s.lamp(SUM + i, q, 0.05, on); } };
    for k in 0..plays {
        p.s.go(sw, Dof::RX, q, 0.24, -118.0, Ease::Hit);
        p.s.sound(q + 0.2, "arm.mill.switch", at, 0.9, 1.0);
        p.s.fx(q + 0.12, 0.16, Fx::Arc, at, [0.0, 0.4, -1.0], 0.9);
        p.s.cue(q + 0.2, What::Jolt(0.04));
        low(&mut p, q + 0.2, 0.0);
        dark = q + 0.2;
        for i in 0..2 { p.s.lamp(HALL + i, q + 0.5, if k + 1 == plays { 2.6 } else { 0.5 }, if k + 1 == plays { 1.0 } else { 0.35 }); }
        if k + 1 < plays {
            q += 1.1;
            p.s.go(sw, Dof::RX, q, 0.24, 0.0, Ease::Hit);
            p.s.sound(q + 0.2, "arm.mill.switch", at, 0.9, 0.9);
            for i in 0..2 { p.s.lamp(HALL + i, q + 0.2, 0.05, 0.0); }
            low(&mut p, q + 0.2, 0.9);
            p.s.fight(0, q + 0.2, 0.08, if p.awake() { 0.9 } else { 0.0 });
            p.s.fight(0, q + 0.6, 0.4, if p.awake() { f * 0.6 } else { 0.0 });
            q += 1.3;
        }
    }
    p.outside = true;
    p.s.deed(dark + 1.8, Deed::Serve(0));
    // ---- they hang in the dark and look at the light out there. That is what they were
    p.s.sees(0, dark + 0.8, Some(aside([0.9, 3.0, -4.0])));
    p.say(dark + 2.6, Voice::Victim, "outside");
    p.say(dark + 4.0, Voice::Watcher, "bright");
    let secs = p.s.dice.range(12.0, 15.0);
    p.breathes(dark + 0.5, dark + secs, 3.0);
    let n = (secs / 1.5) as i32;
    for i in 0..n {
        let (q, u) = (dark + 1.5 + i as f32 * 1.35, (i + 1) as f32 / n as f32);
        for side in 0..2 { p.runs(side, q + 0.2 * side as f32, 0.9 - 0.5 * u, true); }
        p.gauge(q, 0.9, 0.98 * (1.0 - u));
        p.sinks(q, 0.9, 0.90 - 0.84 * u, 0.95 - 0.75 * u, f * (1.0 - u) * 0.6 + 0.04);
        // (out there it goes yellow, and trembles)
        let on = (1.0 - u.powi(3)) * if i % 3 == 2 { 0.82 } else { 1.0 };
        if i > 1 { for l in 0..2 { p.s.lamp(HALL + l, q + 0.3 * l as f32, 0.8, on); } }
    }
    let q = dark + 1.5 + n as f32 * 1.35;
    p.s.deed(q - 1.4, Deed::Drain(1.0));
    p.sinks(q - 0.4, 0.5, 0.02, 0.12, 0.0);
    // ---- somebody out there says something, and it is switched back
    p.say(q + 0.6, Voice::Staff, "left");
    p.s.go(sw, Dof::RX, q + 1.0, 0.3, 0.0, Ease::Hit);
    p.s.sound(q + 1.25, "arm.mill.switch", at, 0.7, 0.9);
    let q = p.draws(q + 0.7);
    p.ends(q + 0.3)
}

/// The other way about: the bulbs go out one after another, and somebody comes on.
fn fill(mut p: Play, t: f32) -> Score {
    // ---- they burn already, on the house, when whoever it is is let down among them
    p.breathes(0.0, t - 1.5, 3.2);
    let mut q = 0.6;
    for i in (0..12).rev() { p.lights(i, q, 1.0); q += 0.10; }
    p.gauge(0.4, 0.5, 0.05);
    p.sinks(0.0, 0.1, 0.16, 0.22, 0.05);
    p.say(t - 0.8, Voice::Staff, "back");
    let t = p.connects(t);
    let first = ((t + 0.5) / BEAT).ceil() * BEAT;
    let f = p.j.fight.clamp(0.15, 0.5);
    let jerks = [J::AnkleL, J::KneeR, J::WristL, J::ElbowR, J::Chest];
    for i in 0..12usize {
        let (q, u, side) = (first + i as f32 * BEAT, (i + 1) as f32 / 12.0, i % 2);
        // from the book back to the left: each gives what it has
        let b = 11 - i;
        p.breath(side, q, 1.9, 1.0);
        p.s.lamp(b, q - 0.15, 0.10, 1.6);
        p.burns(b, q, 0.28, 0.0);
        p.runs(side, q, 1.0, false);
        p.gauge(q + 0.4, 0.4, 0.96 * u + 0.02);
        let on = q + 0.45;
        if p.awake() {
            p.s.power(0, on, 0.06, Some(0.5 + 1.2 * u));
            p.s.power(0, on + 0.10, 0.45, Some(0.16 + 0.94 * u));
            for e in 0..2 { p.s.lid(0, e, on + 0.05 * e as f32, 0.35, Some((0.22 + 0.80 * u).min(1.0))); }
        }
        p.s.fight(0, on, 0.07, if p.j.awake { 0.3 + 0.7 * u } else { 0.0 });
        p.s.fight(0, on + 0.16, 0.5, if p.j.awake { 0.04 + f * u } else { 0.0 });
        p.s.fx(on - 0.02, 0.10, Fx::Crackle, Spot::limb(jerks[i % 5], [0.0; 3]), [0.0, 1.0, 0.0], 0.5);
        p.s.sound(on, "arm.mill.arc", Spot::limb(J::Neck, [0.0; 3]), 0.25 + 0.2 * u, 0.7 + 0.5 * u);
        if i == 6 { p.say(q + 0.6, Voice::Victim, "wakes"); }
    }
    let mut q = first + 12.0 * BEAT;
    p.s.deed(q, Deed::Drain(-1.0));
    // ---- one of them has still something to give, and gives it all
    if p.s.dice.chance(0.5) {
        let (at, way) = bulb(0);
        p.seen(0, q, true);
        p.s.lamp(0, q, 0.25, 1.9);
        p.s.lamp(0, q + 0.28, 0.03, 0.0);
        p.seen(0, q + 0.30, false);
        p.s.fx(q + 0.27, 0.12, Fx::Shards, Spot::At(at + way * 0.2), way.into(), 1.6);
        p.s.sound(q + 0.27, "arm.mill.burst", Spot::At(at), 0.9, 1.0);
        p.say(q + 1.0, Voice::Staff, "burst");
        if p.awake() { p.s.power(0, q + 0.27, 0.05, Some(1.9)); p.s.power(0, q + 0.5, 0.8, Some(1.1)); }
        q += 0.8;
    }
    p.s.sees(0, q - 1.0, Some(aside([0.0, 1.9, -3.0])));
    let q = p.draws(q + 0.6);
    p.ends(q + 0.4)
}
