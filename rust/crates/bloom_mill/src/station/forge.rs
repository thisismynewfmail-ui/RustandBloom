//! Old Tom. Something as high as a house has got down on its fists: two crooked limbs, plate over bone, joints that have given a little, shoulders, a chest of ribs with steam in it. Under
//! the chest hangs a black block, and under that lies a bar that is the only red thing for a long way. It strikes once in every beat of the house, and the hall sets its step by it.
//! (-47; runs it: head, the Smith, on a long neck between the shoulders, who looks down past his own block: exact to a hair, and fond of being seen to be.)
//!
//! `in`: bars and pigs, at the oven; `in.1`: cubes, from behind, between the limbs; `in.2`: a bent limb, on the peg on the left limb; `in.3`: a head, into the egg-cup on the right one.
//! `out.0`: hooks and ribs for the Line, on the bar by the egg-cup; `out.1`: plates and blades, on the stack in front; `out.2`: `stacker`; `out.3`: the head, out of its cup again; `out.4`: the limb.
//!
//! What it does (`Deed`): `hook`: `Serve(0)`; `hoop`: `Crush(1)`, `Serve(1)`, `Pass(2)`; `plate`: `Serve(2)`; `true`: `Better`, `Serve(3)`, `Out(0, 4)`; `egg`: `Ask`, `Serve(4)`, `Pass(3)`, and once in
//! fifty times `Wrong(0)`: he has touched it.

use super::foundry::*;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const MAKE: Make = Make {
    id: "forge",
    name: "old Tom",
    sort: Sort::Station,
    room: [8.0, 6.0, 10.5],
    options: &[
        Choice { id: "hook", name: "Hooks", about: "Blows on the beat; the numbers go on the inside of the bend.", takes: takes::LOAD },
        Choice { id: "hoop", name: "Hoop a cube", about: "Red over it, black on it: so that it does not open again.", takes: takes::CUBE },
        Choice { id: "plate", name: "Plate", about: "Flat, for the mangle; thinner, for a blade.", takes: takes::LOAD },
        Choice { id: "true", name: "Straighten", about: "A bent limb, warm, small blows.", takes: takes::LIMB },
        Choice { id: "egg", name: "The egg", about: "A head on the anvil, facing up. Full strokes, that stop at a hand, a finger, a hair.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [3.4, -24.0, 5.0, 13.0],
};

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Voice::Head, "hook", Temper::Any, "Hooks. One to a bar, and none of them alike, if you look."),
    l(Voice::Head, "hook", Temper::Exact, "Nine hundred and forty degrees. Good. Not nine hundred and thirty."),
    l(Voice::Head, "hook", Temper::Sour, "Hooks. Always hooks. As if there were that many ceilings."),
    l(Voice::Head, "hook", Temper::Fond, "Everybody looks at the bar. Don't look at the bar. Look at where I stop."),
    l(Voice::Head, "cold", Temper::Any, "That rang. Back into the fire. I do not strike what rings."),
    l(Voice::Head, "cold", Temper::Sour, "Cold. Who has left the oven open?"),
    l(Voice::Head, "numbers", Temper::Any, "On the inside of the bend. Whoever hangs from it has time to read."),
    l(Voice::Head, "numbers", Temper::Exact, "Eleven lots in the melt, eleven numbers in the bend. It is only manners."),
    l(Voice::Head, "plate", Temper::Any, "Flat. Flatter. There."),
    l(Voice::Head, "plate", Temper::Exact, "Four hundredths over. Once more, and not hard."),
    l(Voice::Head, "blade", Temper::Any, "This one is going to be a blade. It does not know that yet."),
    l(Voice::Head, "blade", Temper::Keen, "Thin, thin, thin. One could nearly read through it."),
    l(Voice::Head, "sings", Temper::Any, "Listen to that. It will keep its edge longer than anybody it meets."),
    l(Voice::Head, "hoop", Temper::Any, "So that you do not open again."),
    l(Voice::Head, "hoop", Temper::Fond, "Keep quite still. It is a very good fit. I made it before you came."),
    l(Voice::Head, "hoop", Temper::Soft, "It will be cold in a moment. It is always cold in a moment."),
    l(Voice::Head, "hooped", Temper::Any, "There. It goes in by a finger as it cools. That is how one knows that it holds."),
    l(Voice::Head, "hooped", Temper::Exact, "Fifty by fifty by fifty, less four millimetres that I have taken."),
    l(Voice::Head, "true", Temper::Any, "Who has bent that? No, don't tell me. Somebody who was late."),
    l(Voice::Head, "true", Temper::Fond, "That was a good one. It is going to be one again."),
    l(Voice::Head, "not yet", Temper::Any, "No. There is a hair in it. Again."),
    l(Voice::Head, "not yet", Temper::Exact, "Two tenths. I can hear you think that it does not matter."),
    l(Voice::Head, "trued", Temper::Any, "That is straight. Put it back on whoever it was, if there is still somebody there."),
    l(Voice::Head, "trued", Temper::Fond, "Look along it. You could draw a line with that."),
    l(Voice::Head, "egg", Temper::Any, "Quite still, please. I have only once been wrong."),
    l(Voice::Head, "egg", Temper::Exact, "Six tonnes. It stops where I say, and I say it out loud, so that you can check."),
    l(Voice::Head, "egg", Temper::Fond, "Don't shut your eyes. You will want to have seen it."),
    l(Voice::Head, "egg", Temper::Soft, "They have laid money. I can't not do it. Look at me, and not at that."),
    l(Voice::Head, "hand", Temper::Any, "A hand."),
    l(Voice::Head, "finger", Temper::Any, "A finger."),
    l(Voice::Head, "nail", Temper::Any, "A nail."),
    l(Voice::Head, "hair", Temper::Any, "A hair. Shall I tell you which?"),
    l(Voice::Head, "hair", Temper::Exact, "Point eight of a millimetre. Thank you for not moving."),
    l(Voice::Head, "hush", Temper::Any, "That was nothing. Nobody has seen anything."),
    l(Voice::Head, "hush", Temper::Exact, "That was inside of what is allowed."),
    l(Voice::Victim, "hoop", Temper::Any, "What is that? Who is that for?"),
    l(Voice::Victim, "hoop", Temper::Talks, "I was two metres of somebody once. One would not think so."),
    l(Voice::Victim, "hoop", Temper::Numb, "It is warm in here."),
    l(Voice::Victim, "hot", Temper::Any, "That is hot. That is hot. That is hot."),
    l(Voice::Victim, "hot", Temper::Proud, "I have had worse. I can't think when."),
    l(Voice::Victim, "hot", Temper::Pleads, "Water. You said water. Please."),
    l(Voice::Victim, "hooped", Temper::Any, "It is getting smaller. Tell it that it is small enough."),
    l(Voice::Victim, "hooped", Temper::Numb, "So this is how I stay."),
    l(Voice::Victim, "hooped", Temper::Talks, "It hums. When you strike over there, I hum."),
    l(Voice::Victim, "egg", Temper::Any, "I don't bet. Does anybody mind if I don't?"),
    l(Voice::Victim, "egg", Temper::Pleads, "I'll keep still. I'll keep as still as you like, only not that."),
    l(Voice::Victim, "egg", Temper::Proud, "If you miss, miss properly."),
    l(Voice::Victim, "egg", Temper::Talks, "It says TOM. Is that you? How do you do."),
    l(Voice::Victim, "stroke", Temper::Any, "Was that it? Is it over?"),
    l(Voice::Victim, "stroke", Temper::Proud, "Is that all it can do?"),
    l(Voice::Victim, "hair", Temper::Any, "I can read the scratches. There is one like a river."),
    l(Voice::Victim, "hair", Temper::Numb, "I was not there for a moment. Where was I?"),
    l(Voice::Victim, "hair", Temper::Pleads, "Nobody sneeze. Please, nobody sneeze."),
    l(Voice::Victim, "after", Temper::Any, "My hair is caught in something. Is it? Is it caught?"),
    l(Voice::Victim, "after", Temper::Talks, "I counted. I got as far as four."),
    l(Voice::Watcher, "money", Temper::Any, "Two on the hair."),
    l(Voice::Watcher, "money", Temper::Talks, "He has been wrong once, he says. I was there for the other one."),
    l(Voice::Watcher, "paid", Temper::Any, "Pay up."),
    l(Voice::Watcher, "paid", Temper::Numb, "I always bet that it misses. One has to believe in something."),
];

/// How high the lower die is, and how far above it the block hangs when it is up.
const DIE: f32 = 1.36;
const UP: f32 = 1.78;
/// The hall of the black house is lower: whatever is above the knees is pressed together.
fn high(s: &Spec, y: f32) -> f32 {
    if s.house == 1 && y > 2.6 { 2.6 + (y - 2.6) * 0.69 } else { y }
}
/// Where a fist is, the joint half way up, the shoulder (of the limb at +x).
const FOOT: P3 = [2.50, 0.30, 0.35];
const KNEE: P3 = [3.02, 3.35, 0.10];
const HIP: P3 = [1.02, 6.75, 0.30];
/// The oven, the trough, the egg-cup, the peg on the other limb, the bar for finished hooks, the stack.
const OVEN: P3 = [3.25, 0.28, -2.05];
const TROUGH: P3 = [-1.92, 0.28, -1.95];
const CUP: P3 = [-2.36, 1.74, -0.98];
const PEG: P3 = [2.10, 2.55, -0.92];
const BAR: P3 = [-2.84, 2.48, -1.04];
const STACK: P3 = [0.05, 0.28, -2.50];
/// How the work looks after each blow, for a hook and for a plate.
const HOOKS: usize = 6;
/// How high the middle of a hoop is that lies on the sled.
const LAID: f32 = 0.085;
/// How hot it is when it comes out of the oven.
const HOT: f32 = 0.61;
const PLATES: usize = 5;

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let gut = if black { S::HOSE } else { S::GULLET };
    let plate = if black { S::PLATE_DARK } else { S::PLATE.rust(0.26, 12.0) };
    let hy = |y: f32| high(s, y);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    idle::build(k);
    // ------------------------------------------------------------------ the bed: a plate that has sunk in, a block as heavy as a house, an anvil with a horn
    k.stand([0.0, 0.0, 0.15], [7.3, 0.28, 4.9], S::PLATE_DARK).band(F::Front, 0.02, 0.12, S::HAZARD);
    k.taper([0.0, 0.28, 0.05], [2.5, 1.9], [0.0, 0.86, 0.05], [1.7, 1.25], S::BLACK_IRON).panel(F::Sides, 0.10);
    k.taper([0.0, 0.86, 0.0], [1.15, 0.72], [0.0, 1.04, 0.0], [1.0, 0.60], S::IRON);
    k.taper([0.0, 1.04, 0.0], [1.0, 0.60], [0.0, 1.16, 0.0], [1.85, 0.74], S::IRON);
    k.cube([0.0, 1.22, 0.0], [1.90, 0.14, 0.76], S::STEEL);
    k.gut(&[(v(-0.90, 1.18, 0.0), 0.20), (v(-1.22, 1.20, 0.0), 0.16), (v(-1.52, 1.24, 0.0), 0.10), (v(-1.72, 1.27, 0.0), 0.035)], 10, S::STEEL);
    k.cube([0.0, DIE - 0.035, 0.0], [0.94, 0.07, 0.66], S::STEEL).draw(F::Top, |t, d| { for _ in 0..16 { let (u, v) = (d.int(1, t.w - 2), d.int(1, t.h - 2)); t.lift(u, v, -1.6); t.lift(u + 1, v, 1.0); } });
    // what has run off it for forty years
    for (x, z, r) in [(0.72f32, -0.72f32, 0.24f32), (-0.55, -0.80, 0.18), (0.10, -0.92, 0.30), (-1.05, -0.55, 0.16)] { k.lathe([x, 0.26, z], [0.0, 1.0, 0.0], &[[r, 0.0], [r * 0.9, 0.05], [r * 0.4, 0.10], [0.0, 0.12]], 7, S::RUSTED.lit(0.7)); }
    // ------------------------------------------------------------------ two limbs: a fist with three knuckles, a forearm, an elbow that is worn out, an upper arm; a spine down the back of each
    k.both(|k| {
        let (f, n, h) = (Vec3::from(FOOT), v(KNEE[0], hy(KNEE[1]), KNEE[2]), v(HIP[0], hy(HIP[1]), HIP[2]));
        k.taper([f.x, 0.28, f.z], [1.15, 1.75], [f.x + 0.04, 0.72, f.z], [0.86, 1.25], S::BLACK_IRON);
        for (dx, z) in [(-0.42f32, -1.0f32), (0.04, -1.12), (0.50, -0.96)] { k.gut(&[(v(f.x + dx * 0.55, 0.70, f.z - 0.42), 0.19), (v(f.x + dx * 0.9, 0.62, f.z - 0.78), 0.17), (v(f.x + dx, 0.42, f.z + z), 0.12), (v(f.x + dx * 1.04, 0.29, f.z + z - 0.18), 0.03)], 7, bone); }
        let at = |a: Vec3, b: Vec3, t: f32, o: Vec3| -> P3 { (a.lerp(b, t) + o).into() };
        let o = Vec3::ZERO;
        k.loft(&[(at(f, n, 0.10, o), [0.74, 1.00], 3.2), (at(f, n, 0.36, v(0.05, 0.0, 0.05)), [0.80, 1.14], 2.8), (at(f, n, 0.70, o), [0.60, 0.82], 2.8), (at(f, n, 0.95, o), [0.50, 0.66], 2.6)], (n - f).into(), 10, plate);
        k.loft(&[(at(n, h, 0.05, o), [0.56, 0.70], 2.6), (at(n, h, 0.30, v(0.06, 0.06, 0.0)), [0.82, 1.06], 2.8), (at(n, h, 0.62, v(0.05, 0.05, 0.0)), [0.90, 1.18], 3.0), (at(n, h, 1.0, o), [0.74, 1.0], 3.0)], (h - n).into(), 10, plate);
        // the joint: two knuckles on a pin, and a cap that has been bolted on
        for z in [-0.30, 0.30] { k.lathe([n.x, n.y, n.z + z - 0.20], [0.0, 0.0, 1.0], &[[0.16, 0.0], [0.38, 0.05], [0.42, 0.20], [0.38, 0.35], [0.16, 0.40]], 11, bone); }
        k.tube([n.x, n.y, n.z - 0.62], [n.x, n.y, n.z + 0.62], 0.13, 9, S::STEEL);
        k.loft(&[([n.x + 0.05, n.y - 0.42, n.z - 0.38], [0.30, 0.10], 2.4), ([n.x + 0.10, n.y - 0.06, n.z - 0.60], [0.62, 0.16], 2.8), ([n.x + 0.04, n.y + 0.36, n.z - 0.44], [0.34, 0.10], 2.4)], [0.0, 1.0, 0.0], 8, S::BLACK_IRON);
        // tendons over it, before and behind
        k.gut(&[(f.lerp(n, 0.30) + v(-0.30, 0.0, -0.50), 0.05), (n + v(-0.28, -0.30, -0.50), 0.10), (n + v(-0.40, 0.45, -0.46), 0.10), (n.lerp(h, 0.55) + v(-0.10, -0.40, -0.52), 0.05)], 6, S::SINEW_DARK);
        k.gut(&[(f.lerp(n, 0.22) + v(0.36, 0.0, -0.36), 0.045), (n + v(0.40, -0.40, -0.36), 0.085), (n + v(0.30, 0.52, -0.30), 0.085), (n.lerp(h, 0.45) + v(0.36, 0.20, -0.36), 0.04)], 6, if black { S::HOSE } else { S::SINEW });
        k.spine(&[[f.x + 0.10, 0.9, f.z + 0.72], [n.x + 0.10, n.y, n.z + 0.62], (n.lerp(h, 0.5) + v(0.15, 0.10, 0.72)).into(), (h + v(0.15, -0.05, 0.66)).into()], [0.25, 0.0, 1.0], 0.36, 0.27, bone);
        k.hose_still(&[[f.x + 0.52, 0.8, f.z + 0.40], [n.x + 0.52, n.y - 0.6, n.z + 0.34], [n.x + 0.42, n.y + 0.8, n.z + 0.40], [h.x + 0.75, h.y - 0.4, h.z + 0.40]], 0.075, S::HOSE);
        k.block([f.x, 0.0, f.z - 0.1], [1.25, 2.6, 1.9]);
    });
    // ------------------------------------------------------------------ the crown: shoulders, and on them a chest of iron with ribs round it, for a heart that is all steam. It gives a little with
    // every blow
    let c = hy(6.95);
    let top = hy(10.35) - c;
    let crown = k.part("crown", [0.0, c, 0.30], |k| {
        k.loft(&[([-1.75, -0.30, 0.0], [0.70, 0.62], 2.6), ([-1.25, 0.02, 0.0], [1.22, 1.02], 2.8), ([-0.45, 0.22, 0.05], [1.45, 1.18], 3.0), ([0.45, 0.22, 0.05], [1.45, 1.18], 3.0), ([1.25, 0.02, 0.0], [1.22, 1.02], 2.8), ([1.75, -0.30, 0.0], [0.70, 0.62], 2.6)], [1.0, 0.0, 0.0], 12, S::BLACK_IRON);
        // (collar bones, that meet over the place where the neck comes out; and two blades behind)
        k.both(|k| {
            k.gut(&[(v(0.10, 0.52, -0.74), 0.13), (v(0.62, 0.66, -0.80), 0.10), (v(1.20, 0.56, -0.64), 0.11), (v(1.66, 0.28, -0.34), 0.15), (v(1.84, -0.06, -0.05), 0.10)], 8, bone);
            k.hull([[0.35, 0.10, 0.74], [1.45, 0.22, 0.62], [1.35, 0.22, 0.76], [0.40, 0.10, 0.88], [0.28, 1.35, 0.92], [0.75, 1.55, 0.86], [0.70, 1.55, 0.98], [0.30, 1.35, 1.04]], bone);
        });
        k.lathe([0.0, 0.62, 0.05], [0.0, 1.0, 0.0], &[[0.72, 0.0], [0.62, 0.10], [0.62, top - 1.02], [0.70, top - 0.92], [0.52, top - 0.70], [0.16, top - 0.62]], 14, if black { S::TANK.dyed(0x3A4048, 1.0).lit(0.6).rust(0.22, 12.0) } else { S::SOOTED.rust(0.20, 12.0) });
        k.spine(&[[0.0, 0.30, 0.92], [0.0, 1.10, 1.02], [0.0, top * 0.62, 0.96], [0.0, top - 0.30, 0.55]], [0.0, 0.2, 1.0], 0.36, 0.26, bone);
        k.ribs([0.0, 0.86, 0.90], [0.0, top - 0.62, 0.82], [0.0, 0.0, 1.0], 5, 2.02, 1.78, 0.078, bone);
        k.flange([0.0, top - 0.35, 0.05], [0.0, 1.0, 0.0], 0.58, 12, S::IRON);
        k.tube([0.42, top - 0.10, -0.15], [0.42, top + 0.28, -0.15], 0.07, 7, S::BRASS);
        k.tube([0.42, top + 0.24, -0.15], [0.42, top + 0.30, -0.15], 0.11, 8, S::BRASS);
        // a gland where the rod goes in
        k.lathe([0.0, -0.36, -0.30], [0.0, -1.0, 0.0], &[[0.40, 0.0], [0.38, 0.16], [0.24, 0.26], [0.22, 0.34]], 10, S::BRASS);
        k.both(|k| k.tendons([0.30, -0.55, -0.40], [0.95, -0.28, -0.66], [1.45, -0.30, -0.40], 4, 0.045, S::SINEW_DARK));
    });
    // two throats behind it that it breathes out by, and a main that feeds it
    for (n, x) in [("l", 1.0f32), ("r", -1.0)] {
        let path = crate::shapes::curve(&[v(x * 0.55, hy(8.7), 0.75), v(x * 1.15, hy(9.2), 1.35), v(x * 1.95, hy(8.2), 1.75), v(x * 2.15, hy(5.6), 1.85), v(x * 1.95, 2.6, 1.95), v(x * 1.95, 0.28, 2.0)], 6);
        let long: f32 = path.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        const N: usize = 7;
        for i in 0..N {
            let one = long / N as f32;
            let pts: Vec<Vec3> = (0..=5).map(|j| crate::shapes::along(&path, one * (i as f32 + j as f32 / 5.0 * 1.04)).0).collect();
            let mid = pts[2];
            k.part(&format!("throat.{n}{i}"), mid.into(), |k| { let q: Vec<(Vec3, f32)> = pts.iter().enumerate().map(|(j, p)| (*p - mid, 0.30 * [0.88, 1.0, 1.03, 1.03, 1.0, 0.88][j])).collect(); k.gut(&q, 9, gut); });
        }
    }
    k.main_pipe(&[[-0.60, hy(9.6), 0.45], [-1.55, hy(9.9), 0.75], [-3.25, hy(7.6), 1.05], [-3.45, 2.2, 1.15], [-3.30, 0.28, 1.10]], 0.15, S::RUSTED);
    // ------------------------------------------------------------------ the Smith: before it, on a long neck, hung low between the shoulders; a lamp under his chin and a visor over his eyes
    k.on(crown, |k| {
        let y = hy(6.55) - c;
        k.gut(&crate::shapes::curve(&[v(0.0, 0.30, -0.40), v(0.0, 0.42, -0.95), v(0.0, 0.14, -1.42), v(0.0, y - 0.22, -1.62), v(0.0, y - 0.13, -1.74)], 4).into_iter().enumerate().map(|(i, p)| (p, 0.25 - 0.0095 * i as f32)).collect::<Vec<_>>(), 9, gut);
        k.both(|k| { k.gut(&[(v(0.42, 0.34, -0.62), 0.05), (v(0.34, 0.26, -1.10), 0.085), (v(0.14, y - 0.05, -1.52), 0.04)], 6, S::SINEW_DARK); });
        k.part_r("smith", [0.0, y, -1.78], [-20.0, 0.0, 0.0], |k| {
            throat::throat_in(k, 0, [0.0; 3], true, s.house);
            k.both(|k| { k.gut(&[(v(0.06, -0.16, 0.10), 0.030), (v(0.30, 0.06, 0.24), 0.035), (v(0.33, 0.42, 0.14), 0.030), (v(0.20, 0.56, -0.12), 0.022)], 6, bone); });
            k.loft(&[([0.0, 0.52, 0.10], [0.52, 0.10], 2.6), ([0.0, 0.585, -0.16], [0.62, 0.06], 2.8), ([0.0, 0.54, -0.36], [0.52, 0.03], 2.6)], [0.0, 0.0, -1.0], 9, S::BLACK_IRON);
        });
        k.part("glow.smith", [0.0, y - 0.24, -2.16], |k| k.lamp([0.0; 3], [1.0, 0.66, 0.30], 2.4));
        k.tube([0.0, y - 0.26, -1.78], [0.0, y - 0.28, -2.06], 0.028, 6, S::IRON);
        k.tube([0.0, y - 0.34, -2.06], [0.0, y - 0.22, -2.06], 0.060, 8, S::LAMP_AMBER);
    });
    // ------------------------------------------------------------------ the block. On its foot, where only one sort of guest can read it, is the maker's name
    let tup = k.part("tup", [0.0, DIE + UP, 0.0], |k| {
        let h = (hy(4.96) - DIE - UP - 0.24).max(0.9);
        k.stand([0.0, 0.0, 0.0], [0.94, 0.24, 0.66], S::STEEL).sign(F::Under, "TOM", 2, 0x1C1816);
        k.taper([0.0, 0.24, 0.0], [1.16, 0.96], [0.0, 0.24 + h * 0.80, 0.0], [1.70, 1.30], S::BLACK_IRON).panel(F::Sides, 0.10);
        k.taper([0.0, 0.24 + h * 0.80, 0.0], [1.70, 1.30], [0.0, 0.24 + h, 0.0], [0.90, 0.76], S::BLACK_IRON);
        k.tube([0.0, 0.20 + h, 0.0], [0.0, hy(8.6) - DIE - UP, 0.0], 0.17, 10, S::ROD);
        // its flanks: cheeks that run on the inside of the thighs, and strokes, in fives, that somebody has kept
        k.both(|k| { k.cube_r([0.76, 0.24 + h * 0.42, 0.0], [0.09, h * 0.60, 0.44], [0.0, 0.0, -11.0], S::BRASS); });
        k.cube_r([0.0, 0.24 + h * 0.40, -0.575], [0.98, h * 0.46, 0.03], [-7.0, 0.0, 0.0], S::PLATE_DARK).draw(F::Front, |t, d| {
            for r in 0..3 { for i in 0..6 { let (x, y) = (3 + i * 4 + (i / 5) * 2, 3 + r * 6); if x < t.w - 2 && y + 4 < t.h { for j in 0..4 { t.put(x, y + j, [176, 168, 150, 255]); } if i == 4 { for j in 0..14 { t.put(x - 14 + j, y + 3 - j / 4, [176, 168, 150, 255]); } } } } let _ = d.f(); }
        });
        k.both(|k| { k.gut(&[(v(0.50, 0.28, -0.52), 0.05), (v(0.66, 0.24 + h * 0.5, -0.62), 0.070), (v(0.72, 0.24 + h * 0.80, -0.68), 0.060), (v(0.38, 0.24 + h * 1.0, -0.42), 0.04)], 6, bone); });
        k.tendons([0.0, 0.30 + h * 1.2, 0.0], [-0.52, 0.26 + h * 0.80, -0.36], [0.52, 0.26 + h * 0.80, -0.36], 5, 0.032, S::SINEW_DARK);
    });
    // (the face of the upper die, that glows for a while when it has been on something hot)
    k.on(tup, |k| k.part("face", [0.0, -0.004, 0.0], |k| { k.cube([0.0, 0.03, 0.0], [0.90, 0.05, 0.62], S::STEEL); }));
    // ------------------------------------------------------------------ a lever as long as a man, that nobody holds
    k.part("lever", [-1.62, hy(5.05), -0.62], |k| {
        k.tube([-0.12, 0.0, 0.0], [0.12, 0.0, 0.0], 0.10, 8, S::IRON);
        k.gut(&[(v(0.0, 0.42, 0.05), 0.030), (v(0.0, 0.0, 0.0), 0.055), (v(-0.02, -1.0, -0.05), 0.040), (v(-0.02, -2.0, -0.06), 0.032)], 7, S::STEEL);
        k.tube([-0.02, -2.02, -0.06], [-0.02, -2.34, -0.06], 0.045, 7, S::HIDE);
    });
    k.beam([-1.62, hy(5.05), -0.60], [-1.35, hy(5.35), 0.10], 0.14, 0.14, S::IRON);
    k.beam([-1.62, hy(5.05) + 0.42, -0.57], [-1.30, hy(6.7), -0.25], 0.05, 0.05, S::STEEL);
    // ------------------------------------------------------------------ the oven: brick in iron bands, bars with their feet in it, a red plate on top with a hoop on three pegs
    k.moved(OVEN, |k| {
        k.stand([0.0, 0.0, 0.0], [1.25, 1.02, 1.05], S::FIREBRICK.soot(-0.5)).band(F::Sides, 0.10, 0.09, S::BLACK_IRON).band(F::Sides, 0.80, 0.09, S::BLACK_IRON);
        k.cube([0.0, 0.52, -0.50], [0.92, 0.32, 0.08], S::EMBER);
        k.beam([-0.56, 0.74, -0.55], [0.56, 0.74, -0.55], 0.10, 0.10, S::IRON);
        k.beam([-0.56, 0.33, -0.57], [0.56, 0.33, -0.57], 0.14, 0.07, S::IRON);
        for (i, x) in [-0.34f32, -0.10, 0.36].into_iter().enumerate() { k.beam([x, 0.47, -0.42], [x + 0.03, 0.44, -0.84 - 0.07 * i as f32], 0.12, 0.12, S::IRON); k.beam([x, 0.47, -0.40], [x + 0.014, 0.456, -0.64], 0.124, 0.124, S::EMBER); }
        k.stand([0.0, 1.02, 0.05], [0.96, 0.05, 0.80], S::EMBER.lit(0.7));
        for a in 0..3 { let q = a as f32 / 3.0 * TAU + 0.4; k.tube([q.sin() * 0.30, 1.05, 0.05 + q.cos() * 0.30], [q.sin() * 0.30, 1.17, 0.05 + q.cos() * 0.30], 0.03, 6, S::BLACK_IRON); }
        k.main_pipe(&[[0.42, 1.0, 0.42], [0.48, 1.9, 0.62], [0.40, 2.9, 1.35]], 0.13, S::RUSTED);
    });
    k.part("glow.oven", [OVEN[0], 0.80, OVEN[2] - 0.62], |k| k.lamp([0.0; 3], [1.0, 0.42, 0.12], 4.6));
    k.block([OVEN[0], 0.0, OVEN[2]], [1.3, 1.4, 1.15]);
    // ------------------------------------------------------------------ the trough: black oil, a cradle that goes down in it
    k.moved(TROUGH, |k| {
        for x in [-0.76f32, 0.76] { k.cube([x, 0.36, 0.0], [0.08, 0.72, 1.02], S::PLATE_DARK); }
        for z in [-0.50f32, 0.50] { k.cube([0.0, 0.36, z], [1.52, 0.72, 0.08], S::PLATE_DARK).band(F::Front, 0.02, 0.09, S::HAZARD); }
        k.quad([v(-0.72, 0.56, 0.46), v(-0.72, 0.56, -0.46), v(0.72, 0.56, -0.46), v(0.72, 0.56, 0.46)], Some(Vec3::Y), S::OIL);
        k.hose_still(&[[-0.80, 0.20, 0.2], [-1.05, 0.10, 0.5], [-0.95, 0.05, 1.1]], 0.05, S::HOSE);
    });
    k.part("cradle", [TROUGH[0], TROUGH[1] + 0.66, TROUGH[2]], |k| {
        for x in [-0.55f32, 0.55] { k.tube([x, 0.62, 0.40], [x, -0.10, 0.40], 0.026, 6, S::ROD); k.gut(&[(v(x, -0.08, 0.40), 0.026), (v(x, -0.16, 0.10), 0.030), (v(x, -0.14, -0.26), 0.024), (v(x, -0.02, -0.34), 0.010)], 6, bone); }
        k.beam([-0.62, 0.62, 0.40], [0.62, 0.62, 0.40], 0.05, 0.05, S::IRON);
        k.sheet([-0.55, -0.13, 0.30], [1.10, 0.0, 0.0], [0.0, 0.0, -0.50], S::GRATE);
    });
    k.part("glow.oil", [TROUGH[0], 1.02, TROUGH[2] - 0.05], |k| k.lamp([0.0; 3], [1.0, 0.55, 0.20], 5.0));
    k.block([TROUGH[0], 0.0, TROUGH[2]], [1.65, 1.0, 1.15]);
    // ------------------------------------------------------------------ a shelf on the right limb, and an egg-cup on it
    k.beam([-2.45, CUP[1] - 0.36, -0.12], [CUP[0], CUP[1] - 0.26, CUP[2]], 0.16, 0.10, S::IRON);
    k.lathe([CUP[0], CUP[1] - 0.28, CUP[2]], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.10, 0.03], [0.045, 0.08], [0.045, 0.14], [0.13, 0.20], [0.17, 0.28], [0.18, 0.31]], 10, S::BRASS);
    // a bar with pegs beside it: what is finished hangs there until the Line has sent for it
    k.beam([-2.75, BAR[1] + 0.02, -0.30], [BAR[0] - 0.10, BAR[1] + 0.02, BAR[2] - 0.55], 0.07, 0.07, S::IRON);
    k.beam([-2.70, BAR[1] - 0.45, -0.25], [BAR[0] - 0.04, BAR[1], BAR[2] - 0.05], 0.05, 0.05, S::IRON);
    for z in [0.12f32, -0.22] { k.turned([BAR[0] - 0.03, BAR[1], BAR[2] + z], [0.0, 80.0, 0.0], |k| k.hook([BAR[0] - 0.03, BAR[1] - 0.02, BAR[2] + z], 0.42, S::BLACK_IRON)); }
    // a peg on the left one
    k.beam([2.72, PEG[1] - 0.10, -0.30], [PEG[0] + 0.12, PEG[1] - 0.02, PEG[2] + 0.02], 0.08, 0.09, S::IRON);
    k.gut(&[(v(PEG[0] + 0.14, PEG[1] - 0.03, PEG[2] + 0.03), 0.035), (v(PEG[0], PEG[1] - 0.03, PEG[2] - 0.05), 0.030), (v(PEG[0] - 0.06, PEG[1] + 0.07, PEG[2] - 0.08), 0.012)], 6, S::STEEL);
    // plates, one on the other, in front
    for i in 0..4 { k.cube_r([STACK[0] + 0.03 * (i % 3) as f32, STACK[1] + 0.03 + 0.055 * i as f32, STACK[2] + 0.02 * (i % 2) as f32], [1.02 - 0.05 * (i % 2) as f32, 0.045, 0.66], [0.0, 5.0 * i as f32 - 7.0, 0.0], S::PLATE_DARK); }
    // ------------------------------------------------------------------ a way in for cubes, from behind: rollers across, and a sled that brings them in between the limbs
    for z in [2.10f32, 2.95] { k.beam([-3.6, DIE - 0.12, z], [3.6, DIE - 0.12, z], 0.08, 0.14, S::PLATE_DARK); }
    for i in 0..15 { let x = -3.4 + 6.8 * i as f32 / 14.0; if x.abs() < 0.55 { continue; } k.tube([x, DIE - 0.045, 2.10], [x, DIE - 0.045, 2.95], 0.065, 7, S::STEEL); }
    for x in [-3.3f32, -1.2, 1.2, 3.3] { k.stand([x, 0.0, 2.52], [0.20, DIE - 0.18, 0.95], S::BLACK_IRON); }
    for x in [-0.30f32, 0.30] { k.beam([x, DIE - 0.05, 0.30], [x, DIE - 0.05, 2.95], 0.06, 0.07, S::STEEL); k.beam([x, DIE - 0.06, 0.9], [x * 1.8, 0.80, 0.70], 0.06, 0.06, S::IRON); }
    let sled = k.part("sled", [0.0, DIE, 2.45], |k| { k.cube([0.0, 0.013, 0.0], [0.92, 0.026, 0.86], S::STEEL); k.cube([0.0, 0.07, 0.45], [0.92, 0.14, 0.05], S::IRON); k.tube([0.0, 0.06, 0.47], [0.0, 0.06, 0.80], 0.05, 7, S::ROD); });
    k.on(sled, |k| {
        // (the hoop, once it is on somebody; a hoop for half a metre: for others it is made larger)
        k.part("hoop", [0.0, LAID, 0.0], |k| hoop(k, [0.0; 3]));
    });
    // ------------------------------------------------------------------ what the hammer makes, blow by blow: it is all in the tongs, and one sees one of them at a time
    k.arm("tongs", [1.62, 0.28, -1.72], [0.0, 20.0, 0.0], Size { upper: 2.05, fore: 1.88, heft: 0.25 }, Look::Mill, Tool::Tongs(0.55));
    let hand = k.arms[k.arms.len() - 1].tool;
    k.at_home(k.arms.len() - 1, [0.30, 1.75, -1.45], [-0.25, -1.0, -0.2]);
    let l3 = Tool::Tongs(0.55).long();
    k.on(hand, |k| {
        for i in 0..HOOKS { k.part(&format!("hot{i}"), [0.0, -l3, 0.0], |k| bar(k, i)); }
        for i in 0..PLATES {
            k.part(&format!("flat{i}"), [0.0, -l3, 0.0], |k| {
                let (l, w, h) = [(0.95, 0.24, 0.20), (1.00, 0.32, 0.15), (1.06, 0.42, 0.105), (1.12, 0.52, 0.070), (1.18, 0.60, 0.042)][i];
                // (thick is x in the tongs, for that is up when they lie along the anvil)
                k.cube([0.0, 0.10 - l * 0.5, 0.0], [h, l, w], S::BLACK_IRON.lit(1.1));
            });
        }
        k.part("ring", [0.0, -l3, 0.0], |k| hoop(k, [0.0, 0.0, -0.30]));
    });
    k.bare = true;
    k.arm("mark", [-2.10, 2.10, -0.52], [0.0, 0.0, -58.0], Size { upper: 1.02, fore: 0.98, heft: 0.13 }, Look::Bone, Tool::Stamp(0.26));
    k.bare = false;
    let m = k.arms.len() - 1;
    k.at_home(m, [-0.10, 0.70, -0.70], [0.35, -0.9, -0.2]);
    k.cube([-2.24, 2.02, -0.40], [0.30, 0.44, 0.44], S::BLACK_IRON);
    // a hook of what has just been made, on the bar; a plate on the stack
    k.part("made.hook", [BAR[0] - 0.05, BAR[1], BAR[2] - 0.48], |k| { k.turned([0.0; 3], [0.0, 80.0, 0.0], |k| k.hook([0.0, -0.02, 0.0], 0.42, S::IRON)); });
    k.part("made.plate", [STACK[0], STACK[1] + 0.235, STACK[2]], |k| { k.cube([0.0, 0.0, 0.0], [1.18, 0.042, 0.60], S::IRON); });
    k.part("glow.work", [0.0, DIE + 0.16, -0.36], |k| k.lamp([0.0; 3], [1.0, 0.44, 0.12], 7.5));
    // ------------------------------------------------------------------ one lamp on a long cord, for whoever has to see what lies there
    let shade = k.part("shade", [0.62, 3.30, -1.45], |k| {
        k.lathe([0.0, 0.20, 0.0], [0.0, -1.0, 0.0], &[[0.04, 0.0], [0.09, 0.08], [0.30, 0.24], [0.32, 0.31]], 11, S::ENAMEL_GREEN);
        k.tube([0.0, -0.05, 0.0], [0.0, -0.12, 0.0], 0.20, 9, S::LAMP_AMBER.lit(1.1));
        k.lamp([0.0, -0.13, 0.0], [1.0, 0.76, 0.46], 5.2);
    });
    k.cable("shade.cord", (crown, [0.62, -0.30, -0.62]), (shade, [0.0, 0.20, 0.0]), hy(6.65) - 3.5, 0.016, S::HOSE);
    taut(k);
    // ------------------------------------------------------------------ what has been hung on it
    if s.variant == 1 { k.beam([2.62, 4.6, -0.5], [2.30, 4.9, -0.72], 0.05, 0.05, S::IRON); k.cube_r([2.30, 4.52, -0.76], [0.62, 0.70, 0.03], [0.0, 8.0, 3.0], S::ENAMEL).sign(F::Front, "41", 2, 0x7A1A14); k.tube([2.30, 4.86, -0.76], [2.30, 4.92, -0.70], 0.03, 6, S::STEEL); }
    if s.variant == 2 { for i in 0..3 { let z = -0.62 - 0.05 * i as f32; k.lathe([-2.85 + 0.18 * i as f32, 1.45 + 0.05 * i as f32, z], [0.0, 0.0, -1.0], &[[0.20, 0.0], [0.24, 0.015], [0.24, 0.045], [0.20, 0.06]], 10, S::RUSTED); } }
    k.socket("in", [OVEN[0] + 0.62, OVEN[1] + 0.55, OVEN[2]], [-1.0, 0.0, 0.0]);
    k.socket("in.1", [3.6, DIE + 0.03, 2.52], [-1.0, 0.0, 0.0]);
    k.socket("in.2", [PEG[0], PEG[1], PEG[2]], [0.0, -1.0, 0.0]);
    k.socket("in.3", [CUP[0], CUP[1] + 0.02, CUP[2]], [0.0, -1.0, 0.0]);
    k.socket("out.0", [BAR[0] - 0.05, BAR[1], BAR[2] - 0.48], [0.0, 1.0, 0.0]);
    k.socket("out.1", [STACK[0], STACK[1] + 0.30, STACK[2]], [0.0, 1.0, 0.0]);
    k.socket("out.2", [-3.6, DIE + 0.03, 2.52], [-1.0, 0.0, 0.0]);
    k.socket("out.3", [CUP[0], CUP[1] + 0.02, CUP[2]], [0.0, 1.0, 0.0]);
    k.socket("out.4", [PEG[0], PEG[1], PEG[2]], [0.0, 1.0, 0.0]);
}
/// A square band of red iron for a block of half a metre, its middle at a point, lying flat.
fn hoop(k: &mut Bench, at: P3) {
    k.moved(at, |k| {
        for (x, z, w, d) in [(0.0f32, -0.285f32, 0.54f32, 0.045f32), (0.0, 0.285, 0.54, 0.045), (-0.285, 0.0, 0.045, 0.54), (0.285, 0.0, 0.045, 0.54)] { k.cube([x, 0.0, z], [w, 0.115, d], S::BLACK_IRON.lit(1.1)); }
        for (x, z) in [(-0.272f32, -0.272f32), (0.272, -0.272), (0.272, 0.272), (-0.272, 0.272)] { k.tube([x, -0.0575, z], [x, 0.0575, z], 0.040, 8, S::BLACK_IRON.lit(1.1)); }
    });
}
/// A bar on its way to being a hook. It lies in the tongs from their tips on, along -y; up is +x there.
fn bar(k: &mut Bench, i: usize) {
    let v = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    match i {
        0 => { k.cube([0.0, -0.42, 0.0], [0.165, 1.04, 0.165], S::BLACK_IRON.lit(1.1)); }
        1 => { k.cube([0.0, -0.48, 0.0], [0.135, 1.16, 0.150], S::BLACK_IRON.lit(1.1)); }
        2 => { k.hull([[-0.055, -1.20, -0.055], [0.055, -1.20, -0.055], [0.055, -1.20, 0.055], [-0.055, -1.20, 0.055], [-0.058, 0.10, -0.060], [0.058, 0.10, -0.060], [0.058, 0.10, 0.060], [-0.058, 0.10, 0.060]], S::BLACK_IRON.lit(1.1)); }
        // (round the horn, a little more with every tap)
        _ => {
            let bend = [0.9f32, 1.9, 3.25][i - 3];
            let r = [0.30, 0.22, 0.165][i - 3];
            let mut p = vec![(v(0.0, 0.10), 0.062), (v(0.0, -0.45), 0.060)];
            for j in 1..=9 { let a = bend * j as f32 / 9.0; p.push((v(-r * (1.0 - a.cos()), -0.45 - r * a.sin()), 0.060 - 0.0042 * j as f32)); }
            let (e, d) = (p[p.len() - 1].0, v(-bend.sin(), -bend.cos()));
            p.push((e + d * [0.42, 0.20, 0.05][i - 3], 0.012));
            k.gut(&p, 7, S::BLACK_IRON.lit(1.1));
        }
    }
}

/// Its parts, by number.
struct Parts {
    tup: Id, face: Id, crown: Id, lever: Id, cradle: Id, smith: Id, sled: Id, hoop: Id, ring: Id, hot: [Id; HOOKS], flat: [Id; PLATES], made: [Id; 2], throats: [[Id; 7]; 2],
    work: usize, oven: usize, oil: usize, eye: usize,
}
impl Parts {
    fn of(rig: &Rig) -> Parts {
        let b = |n: &str| rig.bone(n);
        fn row<const N: usize>(rig: &Rig, n: &str) -> [Id; N] { std::array::from_fn(|i| rig.bone(&format!("{n}{i}"))) }
        Parts {
            tup: b("tup"), face: b("face"), crown: b("crown"), lever: b("lever"), cradle: b("cradle"), smith: b("smith"), sled: b("sled"), hoop: b("hoop"), ring: b("ring"), hot: row(rig, "hot"), flat: row(rig, "flat"),
            made: [b("made.hook"), b("made.plate")], throats: [row(rig, "throat.l"), row(rig, "throat.r")],
            work: lamp_on(rig, "glow.work"), oven: lamp_on(rig, "glow.oven"), oil: lamp_on(rig, "glow.oil"), eye: lamp_on(rig, "glow.smith"),
        }
    }
}
/// How the block goes by itself: a short stroke on every beat; and in every twelve it is laid down on the anvil once, as a cat lays down its chin. How far down it is, 0 .. 1, so many beats in.
fn idle(x: f32) -> f32 {
    let u = x.rem_euclid(12.0);
    if u < 8.0 { let w = u.fract(); return 0.10 + 0.13 * if w < 0.16 { (w / 0.16).powi(2) } else { 1.0 - ease((w - 0.16) / 0.72) }; }
    0.10 + 0.885 * ease((u - 8.0) / 1.3) * (1.0 - ease((u - 11.0) / 0.95))
}

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let q = Parts::of(rig);
    let (s, c) = (n.seed as u64, n.clock);
    idle::knows(rig, p, n, [[-1.2, 1.0, -3.0], [1.2, 2.3, -2.3]]);
    throat::alive(rig, p, n, 0);
    let own = 1.0 - n.t.map_or(0.0, |t| ease(t / 0.8));
    let near = since(n.clocks.near, 0.5, 2.5) * own;
    let beat = n.run / BEAT;
    // ---- short dry strokes, keeping time. For whoever comes near there is one of the others: it goes right up, stands, and comes down on to nothing, and stops a finger short of it
    let mut down = idle(beat);
    if n.t.is_none() && n.clocks.near >= 0.0 {
        let w = n.clocks.near;
        let show = if w < 0.7 { 0.0 } else if w < 0.88 { ((w - 0.70) / 0.18).powi(2) } else if w < 2.6 { 1.0 } else { 1.0 - ease((w - 2.6) / 1.6) };
        let k = ease(w / 0.45) * (1.0 - ease((w - 4.0) / 1.0));
        down = down * (1.0 - k) + show * 0.982 * k;
    }
    p.slide(q.tup, Vec3::NEG_Y * UP * down);
    // (the lever goes with it, though nobody has hold of it; the crown gives; the two throats behind it let go what has been used)
    p.turn(q.lever, Vec3::X, 16.0 * (down - 0.4) + 1.0 * stir(c * 0.7, s));
    let fell = beat.fract();
    p.slide(q.crown, Vec3::NEG_Y * 0.010 * (1.0 - ease(fell / 0.4)) * n.rate);
    for (k, r) in q.throats.into_iter().enumerate() { for (i, b) in r.into_iter().enumerate() { let h = hump(beat.rem_euclid(1.0) * 9.0 - i as f32 * 0.9 - 0.4 * k as f32, 1.4, 1.2); p.grow[b as usize] *= Vec3::splat(1.0 + 0.11 * h); } }
    // ---- he nods to every stroke, hardly; and looks at whoever stands there, and then at what he can do
    p.turn(q.smith, Vec3::X, -3.0 * (1.0 - ease(fell / 0.35)) * n.rate - 9.0 * hump(n.clocks.near, 0.78, 0.30) * own + 2.0 * stir(c * 0.2, s ^ 1));
    if let Some(e) = n.eyes { let y = if near > 0.0 { (-e.x).atan2(-e.z - 1.0).to_degrees().clamp(-46.0, 46.0) } else { 0.0 }; p.turn(q.smith, Vec3::Y, y * near); }
    // ---- the cradle is let down a little and drawn up; the oven breathes
    p.slide(q.cradle, Vec3::NEG_Y * (0.04 + 0.04 * stir(c * 0.23, s ^ 3)));
    p.lamp[q.oven] = 0.72 + 0.10 * stir(c * 5.0, s ^ 4) + 0.06 * (c * 1.1).sin();
    let lamp = rig.bone("shade");
    p.turn(lamp, Vec3::X, 2.5 * stir(c * 0.31, s ^ 6));
    p.slide(lamp, Vec3::new(0.05 * stir(c * 0.27, s ^ 7), 0.0, 0.05 * stir(c * 0.29, s ^ 8)));
    p.lamp[lamp_on(rig, "shade")] = 0.62 - 0.25 * hump(fell * BEAT, 0.0, 0.10) * n.rate;
    p.lamp[q.eye] = 0.42 + 0.05 * stir(c * 2.0, s ^ 5) + 0.35 * near;
    (p.lamp[q.oil], p.lamp[q.work]) = (0.0, 0.0);
    // ---- there is nothing in the tongs, and nothing has been made just now
    for b in q.hot.into_iter().chain(q.flat).chain(q.made).chain([q.ring, q.hoop]) { p.grow[b as usize] = Vec3::splat(GONE); }
    // ---- his two hands find something to do meanwhile, in time with the block (an act is twelve beats long, and here is where the first of them falls)
    let first = ((n.seed % 97) as f32 * 1.7).rem_euclid(BEAT);
    idle::acts(rig, sp, p, n, "forge", 12.0 * BEAT, &|s, i| passes_time(s, rig, &q, sp, i, first));
    if n.t.is_none() { idle::notices(rig, sp, p, n, "forge", &|s| takes_your_measure(s, rig)); }
}
/// Nothing lies on the anvil. He cannot leave it alone for that.
fn passes_time(s: &mut Score, rig: &Rig, q: &Parts, sp: &Spec, i: u64, first: f32) {
    let (mut h, mut k) = (s.hand_at(rig.arm("tongs"), first + BEAT), s.hand_at(rig.arm("mark"), first + BEAT));
    match (i + s.dice.below(2) as u64) % 6 {
        0 => {
            // he plays on the horn, between the strokes: always the same tune, and never to its end
            let at = Spot::at([-1.42, DIE + 0.045, -0.02]);
            s.point(&k, Way::dir([0.30, -0.95, 0.10]), 0.6);
            s.to(&mut k, at.off([-0.10, 0.26, -0.04]), 1.0, Ease::Soft);
            let tune = [[0.5f32, 0.75, 1.5, 2.5, 2.75, 3.5, 3.75, 4.0], [0.5, 1.0, 1.25, 1.5, 2.5, 3.0, 3.25, 3.5], [0.5, 0.67, 0.84, 1.5, 2.5, 2.67, 2.84, 3.5]][s.dice.below(3)];
            let n = s.dice.int(5, 8) as usize;
            for (u, b) in tune[..n].iter().enumerate() {
                let t = first + (2.0 + b) * BEAT;
                k.t = k.t.max(t - 0.11);
                s.to(&mut k, at, 0.10, Ease::Hit);
                s.sound(k.t, "arm.mill.anvil", at, if u % 3 == 0 { 0.45 } else { 0.28 }, 1.45 + 0.05 * (u % 2) as f32);
                s.to(&mut k, at.off([-0.04, 0.13, -0.02]), 0.07, Ease::Out);
            }
            let w = 0.6 + s.dice.range(0.0, 0.6);
            s.wait(&mut k, w);
            s.home(&mut k, 1.1);
        }
        1 => {
            // the bars in the oven are turned over
            let slot = Spot::at([OVEN[0] - 0.10, OVEN[1] + 0.50, OVEN[2] - 0.98]);
            s.point(&h, Way::dir([0.12, -0.12, 1.0]), 0.8);
            s.open(&h, 0.8, 0.4, Ease::Soft);
            s.to(&mut h, slot.off([0.0, 0.08, -0.34]), 1.3, Ease::Soft);
            for u in 0..s.dice.int(2, 3) {
                let x = -0.24 + 0.23 * u as f32;
                s.to(&mut h, slot.off([x, 0.0, 0.0]), 0.5, Ease::Stalk);
                s.open(&h, 0.15, 0.2, Ease::Hit);
                s.sound(h.t, "arm.mill.clamp", slot, 0.25, 1.3);
                s.roll(&h, 90.0 * (u + 1) as f32, 0.5, Ease::Snap);
                s.wait(&mut h, 0.55);
                s.sound(h.t - 0.2, "arm.mill.bar", slot, 0.35, 0.8);
                s.open(&h, 0.8, 0.2, Ease::Out);
                s.to(&mut h, slot.off([x, 0.03, -0.26]), 0.35, Ease::Out);
            }
            s.lamp(q.oven, 0.0, 0.001, 1.0);
            s.lamp(q.oven, h.t - 2.2, 0.2, 1.7);
            s.lamp(q.oven, h.t, 1.8, 1.0);
            s.roll(&h, 0.0, 0.8, Ease::Soft);
            s.home(&mut h, 1.3);
        }
        2 => {
            // one stroke more on the tally: for which of them, he does not say
            // (on the flank of the block, low down on his own side: farther up he does not reach)
            let up = 0.24 + (high(sp, 4.96) - DIE - UP - 0.24).max(0.9) * 0.14;
            let at = |z: f32, y: f32| Spot::On(q.tup, Vec3::new(-0.86, up + y, z));
            let z = s.dice.range(-0.20, 0.06);
            s.point(&k, Way::dir([0.90, 0.30, 0.15]), 0.8);
            s.to(&mut k, at(z, 0.10).off([-0.24, 0.0, -0.06]), 1.5, Ease::Soft);
            s.to(&mut k, at(z, 0.10), 0.35, Ease::Soft);
            s.sound(k.t, "arm.mill.chalk", at(z, 0.0), 0.5, 0.75);
            s.to(&mut k, at(z + 0.01, -0.10), 0.45, Ease::Notch(3));
            s.to(&mut k, at(z, 0.0).off([-0.26, 0.0, -0.06]), 0.4, Ease::Out);
            let w = 0.8 + s.dice.range(0.0, 0.8);
            s.wait(&mut k, w);
            s.go(q.smith, Dof::RX, k.t - 0.6, 0.4, -6.0, Ease::Soft);
            s.go(q.smith, Dof::RX, k.t, 0.6, 0.0, Ease::Soft);
            s.home(&mut k, 1.3);
        }
        3 => {
            // the lever is his as a tooth is: it itches at the end, there is only the hammer to rub it with, and it is his head that goes down for it
            let at = |u: f32| Spot::On(q.lever, Vec3::new(-0.14, -2.14 + 0.07 * u, -0.06 + 0.02 * u));
            s.point(&k, Way::dir([0.92, -0.20, 0.0]), 0.8);
            s.to(&mut k, at(0.0).off([-0.26, -0.04, 0.0]), 1.7, Ease::Soft);
            s.to(&mut k, at(0.0), 0.4, Ease::Soft);
            let from = k.t;
            for u in 0..s.dice.int(4, 6) { s.to(&mut k, at(if u % 2 == 0 { 1.0 } else { -0.4 }), 0.16, Ease::Soft); if u % 2 == 0 { s.sound(k.t, "arm.mill.brush", at(0.0), 0.35, 0.7); } }
            s.go(q.smith, Dof::RZ, from, 0.4, 9.0, Ease::Soft);
            s.go(q.smith, Dof::RZ, k.t + 0.3, 0.9, 0.0, Ease::Oil);
            s.to(&mut k, at(0.0).off([-0.30, -0.08, 0.0]), 0.5, Ease::Out);
            s.home(&mut k, 1.4);
        }
        4 => {
            // do they still shut? The tongs are tried on nothing: once, twice; and held up to his face, as far as the arm goes, whether they are cold
            s.point(&h, Way::dir([-0.55, 0.25, -0.6]), 0.8);
            s.to(&mut h, Spot::at([0.55, 2.55, -2.15]), 1.2, Ease::Soft);
            for u in 0..s.dice.int(2, 3) { s.open(&h, 1.0, 0.25, Ease::Soft); s.wait(&mut h, 0.4); s.open(&h, 0.0, 0.09, Ease::Hit); s.wait(&mut h, 0.1); s.sound(h.t, "arm.mill.clamp", Spot::On(rig.arms[h.arm].tool, Vec3::NEG_Y * 0.6), 0.45, 1.05 + 0.1 * u as f32); s.wait(&mut h, 0.3); }
            s.point(&h, Way::To(Spot::On(q.smith, Vec3::new(0.12, 0.05, 0.0))), 0.8);
            s.to(&mut h, Spot::at([0.62, 4.05, -1.95]), 1.4, Ease::Stalk);
            s.wait(&mut h, 0.9);
            s.go(q.smith, Dof::RZ, h.t - 1.0, 0.5, -6.0, Ease::Soft);
            s.go(q.smith, Dof::RZ, h.t, 0.7, 0.0, Ease::Soft);
            s.home(&mut h, 1.5);
        }
        _ => {
            // the scale is brushed off the die, in the time there is between two strokes
            s.point(&h, Way::dir([-0.80, -0.55, 0.0]), 0.8);
            s.open(&h, 0.3, 0.5, Ease::Soft);
            s.to(&mut h, Spot::at([0.95, DIE + 0.24, -0.42]), 1.0, Ease::Soft);
            for u in 0..2 {
                h.t = h.t.max(first + (3.0 + 2.0 * u as f32) * BEAT + 0.10);
                let y = DIE + 0.05;
                s.to(&mut h, Spot::at([0.60, y, -0.36]), 0.20, Ease::Soft);
                s.sound(h.t, "arm.mill.brush", Spot::at([0.2, DIE, -0.3]), 0.55, 0.6);
                s.to(&mut h, Spot::at([0.06, y, -0.40]), 0.32, Ease::Soft);
                s.to(&mut h, Spot::at([0.90, DIE + 0.26, -0.55]), 0.40, Ease::Out);
            }
            s.home(&mut h, 1.2);
        }
    }
}
/// Somebody has stopped before it. The tongs are held out to them, open, and shut a little, and open again: as wide as the head is that he sees there. And the small hammer points at the anvil.
fn takes_your_measure(s: &mut Score, rig: &Rig) {
    let you = |d: P3| Spot::on(rig.bone("you.near"), d);
    let (mut h, mut k) = (s.hand_at(rig.arm("tongs"), 1.0), s.hand_at(rig.arm("mark"), 3.4));
    s.point(&h, Way::To(Spot::on(rig.bone("you"), [0.0; 3])), 0.7);
    s.open(&h, 1.0, 0.6, Ease::Soft);
    s.to(&mut h, you([0.25, 0.10, 0.25]), 1.3, Ease::Stalk);
    for u in 0..3 {
        s.open(&h, 0.55, 0.9, Ease::Notch(4));
        s.wait(&mut h, 1.4);
        s.to(&mut h, you([0.15, 0.06, 0.10]), 0.7, Ease::Soft);
        s.open(&h, 0.85, 0.5, Ease::Soft);
        s.wait(&mut h, 1.6);
        s.to(&mut h, you([0.28, 0.12, 0.28]), 0.8, Ease::Soft);
        s.wait(&mut h, 0.8);
        // (here)
        let die = Spot::at([-0.52, DIE + 0.10, -0.30]);
        k.t = k.t.max(3.4 + 5.4 * u as f32);
        s.point(&k, Way::dir([0.45, -0.85, 0.2]), 0.5);
        s.to(&mut k, die.off([-0.15, 0.30, -0.10]), 0.9, Ease::Soft);
        for _ in 0..2 { s.to(&mut k, die, 0.12, Ease::Hit); s.sound(k.t, "arm.mill.anvil", die, 0.3, 1.5); s.to(&mut k, die.off([-0.05, 0.16, -0.04]), 0.26, Ease::Out); }
        s.wait(&mut k, 1.2);
    }
}

// ------------------------------------------------------------------------------------------------ what it does

/// How a row of blows goes: on every beat; three and a rest; a light one and a hard one.
#[derive(Clone, Copy, PartialEq)]
enum Time { Even, Three, Double }

impl Parts {
    fn begins(&self, s: &mut Score) {
        for b in [self.tup, self.lever, self.cradle, self.hoop, self.ring].into_iter().chain(self.hot).chain(self.flat).chain(self.made) { s.mine(b); }
        for l in [self.work, self.oil] { s.mine_lamp(l); s.lamp(l, 0.0, 0.001, 0.0); }
        for b in self.hot.into_iter().chain(self.flat).chain(self.made).chain([self.ring, self.hoop]) { s.set(b, Dof::Size, -1.0); }
        s.set(self.tup, Dof::Y, -0.12 * UP);
        s.set(self.cradle, Dof::Y, -0.04);
    }
    /// One of a row of things is seen from then on, and the others are not.
    fn shows(&self, s: &mut Score, of: &[Id], i: Option<usize>, t: f32) {
        for (k, b) in of.iter().enumerate() { let v = if Some(k) == i { 0.0 } else { -1.0 }; if (s.now(*b, Dof::Size, t) - v).abs() > 0.01 { s.go(*b, Dof::Size, t, 0.02, v, Ease::Line); } }
    }
    /// A blow that lands at `t` on something that is `thick` (metres over the lower die), after it has been up at `from` (0 the die, 1 as high as it goes); then it goes back to `to`.
    #[allow(clippy::too_many_arguments)]
    fn blow(&self, s: &mut Score, t: f32, from: f32, thick: f32, hard: f32, to: f32) -> f32 {
        s.sound(t, if thick < 0.01 { "arm.mill.dry" } else { "arm.mill.blow" }, Spot::at([0.0, DIE + thick, -0.30]), 0.55 + 0.4 * hard.min(1.0), 1.08 - 0.10 * hard);
        self.falls(s, t, from, thick, hard, to)
    }
    /// The same without a sound.
    #[allow(clippy::too_many_arguments)]
    fn falls(&self, s: &mut Score, t: f32, from: f32, thick: f32, hard: f32, to: f32) -> f32 {
        let y = |up: f32| -UP * (1.0 - up);
        let low = -UP + thick;
        let was = s.now(self.tup, Dof::Y, t - 0.75);
        if (was - y(from)).abs() > 0.02 { s.go(self.tup, Dof::Y, (t - 0.72).max(0.0), 0.46, y(from), Ease::Soft); }
        let fall = 0.17 + 0.05 * from;
        s.go(self.lever, Dof::RX, t - fall - 0.20, 0.18, 22.0, Ease::Snap);
        s.go(self.tup, Dof::Y, t - fall, fall, low, Ease::In);
        // (it jumps by a thumb's breadth, lies for a moment, and is sent up)
        s.go(self.tup, Dof::Y, t, 0.06, low + 0.022 * hard, Ease::Out);
        s.go(self.tup, Dof::Y, t + 0.06, 0.06, low, Ease::In);
        s.go(self.lever, Dof::RX, t + 0.10, 0.30, -10.0, Ease::Soft);
        let up = s.go(self.tup, Dof::Y, t + 0.16, 0.52, y(to), Ease::Soft);
        s.go(self.crown, Dof::Y, t, 0.05, -0.030 * hard, Ease::Out);
        s.go(self.crown, Dof::Y, t + 0.05, 0.45, 0.0, Ease::Soft);
        s.go(self.smith, Dof::RX, t - 0.10, 0.12, -7.0 * hard, Ease::In);
        s.go(self.smith, Dof::RX, t + 0.02, 0.5, 0.0, Ease::Soft);
        s.cue(t, What::Jolt(0.45 * hard));
        s.fx(t + 0.10, 0.45, Fx::Steam, Spot::On(self.crown, Vec3::new(0.0, -0.72, -0.35)), [0.0, -0.6, -1.0], 0.5 * hard);
        up
    }
    /// The same on something hot: scale flies to both sides, the light jumps, the die glows after it.
    fn strikes(&self, s: &mut Score, t: f32, from: f32, thick: f32, hard: f32, to: f32) -> f32 {
        let e = self.falls(s, t, from, thick, hard, to);
        s.sound(t, "arm.mill.hammer", Spot::at([0.0, DIE + thick, -0.30]), 0.5 + 0.5 * hard.min(1.0), 1.06 - 0.10 * hard);
        s.sound(t, "arm.mill.blow", Spot::at([0.0, DIE, 0.0]), 0.35 * hard, 0.95);
        let side = s.dice.sign();
        for (x, m) in [(side, 1.0f32), (-side, 0.45)] { s.fx(t, 0.12, Fx::Slag, Spot::at([x * 0.42, DIE + thick * 0.5, -0.25]), [x * 0.9, 0.25, -0.75], 5.0 * hard * m); s.fx(t, 0.10, Fx::Sparks, Spot::at([x * 0.40, DIE + thick * 0.5, -0.28]), [x * 0.8, 0.35, -0.9], 5.0 * hard * m); }
        let was = s.now(self.face, Dof::Heat, t);
        s.go(self.face, Dof::Heat, t, 0.05, (was + 0.22).min(0.55), Ease::Line);
        s.go(self.face, Dof::Heat, t + 0.3, 2.6, was * 0.6, Ease::Out);
        let l = s.dice.range(0.55, 0.75);
        s.lamp(self.work, t, 0.03, 1.35);
        s.lamp(self.work, t + 0.08, 0.35, l);
        e
    }
    /// Something red goes down into the oil: a pillar of steam, a flame that walks over the trough. Says when it may come out again.
    fn quench(&self, s: &mut Score, t: f32, much: f32) -> f32 {
        let at = Spot::at([TROUGH[0], TROUGH[1] + 0.62, TROUGH[2]]);
        s.sound(t, "arm.mill.quench", at, 1.0, 1.0);
        s.hum_to(t, 3.4, "arm.on.mill.boil", at, [0.8, 0.1], [1.1, 0.7]);
        s.fx(t, 2.6, Fx::Steam, at, [0.0, 1.0, 0.0], 3.2 * much);
        s.fx(t + 0.1, 1.6, Fx::Steam, at.off([0.3, 0.1, -0.2]), [0.3, 1.0, -0.2], 2.2 * much);
        for i in 0..5 { let x = s.dice.range(-0.55, 0.55); s.fx(t + 0.10 + 0.34 * i as f32, 1.1, Fx::Fire, at.off([x, -0.04, s.dice.clone().range(-0.3, 0.2)]), [0.0, 1.0, 0.0], 0.9 * much); }
        s.lamp(self.oil, t, 0.15, 1.1 * much);
        s.lamp(self.oil, t + 1.6, 1.4, 0.0);
        t + 2.4
    }
    fn time(&self, s: &mut Score) -> Time { *s.dice.pick(&[Time::Even, Time::Three, Time::Double]) }
}
impl Time {
    /// When the next blow falls after the i-th at `t`, and how hard that is.
    fn next(self, i: usize, t: f32) -> (f32, f32) {
        match self {
            Time::Even => (t + BEAT, 1.0),
            Time::Three => (t + if i % 3 == 2 { BEAT * 2.0 } else { BEAT }, 1.0),
            Time::Double => if i % 2 == 0 { (t + BEAT * 0.6, 1.15) } else { (t + BEAT * 1.4, 0.55) },
        }
    }
}
/// The first beat of the house after `t`.
fn on_beat(t: f32) -> f32 {
    (t / BEAT).ceil() * BEAT
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Parts::of(rig);
    q.begins(&mut s);
    match j.option {
        0 => hook(&mut s, rig, &q, j),
        1 => hoops(&mut s, rig, &q, j),
        2 => flat(&mut s, rig, &q, j),
        3 => straight(&mut s, rig, &q, j),
        _ => egg(&mut s, rig, &q, j),
    }
    s.done()
}

/// Where the tongs hold a bar that lies along the anvil, its near end so far from the middle.
fn along(x: f32, up: f32) -> Spot {
    Spot::at([x, DIE + up, 0.0])
}
const LEFT: Way = Way::Dir(Vec3::NEG_X);

/// Out of the oven with it, and on to the anvil, along it. Says when it lies there.
fn fetches(s: &mut Score, q: &Parts, h: &mut Hand, m: &Hands, of: &[Id], up: f32) -> f32 {
    let slot = Spot::at([OVEN[0] - 0.08, OVEN[1] + 0.50, OVEN[2] - 0.98]);
    s.point(h, Way::dir([0.12, -0.12, 1.0]), 0.8);
    s.open(h, 1.0, 0.4, Ease::Out);
    s.to(h, slot.off([0.0, 0.10, -0.34]), m.secsish(1.3), Ease::Soft);
    s.grips(h, m, slot);
    q.shows(s, of, Some(0), h.t - 0.05);
    for b in of { s.go(*b, Dof::Heat, 0.0, 0.01, HOT, Ease::Line); }
    s.fx(h.t, 0.7, Fx::Embers, slot, [0.0, 0.5, -1.0], 2.5);
    s.lamp(q.work, h.t, 0.4, 0.5);
    s.to(h, slot.off([0.0, 0.12, -0.55]), m.secsish(0.55), Ease::In);
    // (it swings it round, through the air, in front of whoever stands there)
    s.point(h, LEFT, 1.2);
    s.over(h, along(1.20, up + 0.55), m.secsish(1.5), Ease::Soft, [0.0, 0.35, -0.45]);
    s.to(h, along(0.52, up), m.secsish(0.7), Ease::Oil);
    s.sound(h.t, "arm.mill.set", along(0.0, up), 0.6, 1.0);
    h.t
}

/// A bar, blow by blow, until it is a hook; and on the inside of the bend, where whoever hangs from it has time to read it, the numbers of everybody who is in it.
fn hook(s: &mut Score, rig: &Rig, q: &Parts, j: &Job) {
    let m = Hands::new(j.cruel, 0.4, 1.10 - 0.20 * j.cruel);
    let (mut h, mut k) = (s.hand(rig.arm("tongs")), s.hand(rig.arm("mark")));
    h.t = 0.3;
    let t = fetches(s, q, &mut h, &m, &q.hot, 0.085);
    s.say(t - 0.8, Voice::Head, "hook");
    // ---- drawn out: a quarter turn between every two blows
    let time = q.time(s);
    let n = s.dice.int(5, 8) as usize;
    let mut t = on_beat(t + 0.35);
    let quarter = if s.dice.chance(0.6) { 90.0 } else { 45.0 };
    let mut roll = 0.0;
    let mut hard = 1.0;
    let mut cold = HOT;
    for i in 0..n {
        let shape = (i * 3 / n).min(2);
        q.strikes(s, t, if hard > 0.8 { 1.0 } else { 0.45 }, [0.165, 0.135, 0.115][shape], hard, 0.85);
        q.shows(s, &q.hot, Some(((i + 1) * 3 / n).min(2)), t);
        // (it is thrown about by it, and the tongs hold on)
        s.shake(&Hand { t, ..h }, 0.25, 0.012, 22.0);
        cold -= 0.034;
        for b in q.hot { s.go(b, Dof::Heat, t, 0.5, cold, Ease::Line); }
        let (next, how) = time.next(i, t);
        if i + 1 < n {
            h.t = t + 0.16;
            roll += quarter;
            s.to(&mut h, along(0.52 - 0.05 * (i % 3) as f32, 0.12), (next - t) * 0.35, Ease::Out);
            s.roll(&h, roll, (next - t) * 0.30, Ease::Snap);
            s.to(&mut h, along(0.52 - 0.05 * (i % 3) as f32, 0.085), (next - t) * 0.25, Ease::Soft);
            s.sound(h.t, "arm.mill.set", along(0.2, 0.1), 0.35, s.dice.clone().range(0.9, 1.2));
        }
        (t, hard) = (next, how);
    }
    // ---- gone too cold: it rings, and has to go back into the fire for a moment
    let mut t = t - BEAT * 0.5;
    h.t = h.t.max(t);
    if s.dice.chance(0.30) {
        q.blow(s, on_beat(t + 0.2), 0.4, 0.115, 0.6, 0.85);
        s.sound(on_beat(t + 0.2), "arm.mill.anvil", along(0.0, 0.1), 0.9, 1.2);
        h.t = on_beat(t + 0.2) + 0.5;
        s.say(h.t, Voice::Head, "cold");
        s.point(&h, Way::dir([0.12, -0.12, 1.0]), 0.9);
        s.over(&mut h, Spot::at([OVEN[0] - 0.08, OVEN[1] + 0.52, OVEN[2] - 0.96]), 1.5, Ease::Soft, [0.0, 0.3, -0.5]);
        for b in q.hot { s.go(b, Dof::Heat, h.t, 1.8, HOT, Ease::Soft); }
        s.wait(&mut h, 1.7);
        s.point(&h, LEFT, 1.1);
        s.over(&mut h, along(0.52, 0.30), 1.4, Ease::Soft, [0.0, 0.3, -0.5]);
    }
    // ---- round the horn: that is done by the small hammer, tap by tap
    let whole = (roll / 360.0f32).round() * 360.0;
    s.roll(&h, whole, 0.6, Ease::Soft);
    s.to(&mut h, along(-0.60, 0.12), 0.9, Ease::Soft);
    t = h.t;
    k.t = (t - 1.1).max(0.5);
    let end = Spot::at([-1.45, DIE + 0.10, 0.0]);
    s.point(&k, Way::DOWN, 0.6);
    s.comes_near(&mut k, &m, end, Vec3::Y, 0.35);
    k.t = k.t.max(t);
    for i in 0..3 {
        let taps = s.dice.int(1, 3);
        let at = Spot::at([-1.52 + 0.10 * i as f32, DIE + 0.10 - 0.13 * i as f32, 0.0]);
        for u in 0..taps {
            s.to(&mut k, at.off([-0.05, 0.26, 0.0]), 0.20, Ease::Soft);
            s.to(&mut k, at, 0.11, Ease::Hit);
            s.sound(k.t, "arm.mill.hammer", at, 0.35, 1.45 + 0.08 * u as f32);
            s.fx(k.t, 0.08, Fx::Sparks, at, [-0.8, 0.3, -0.6], 1.8);
        }
        q.shows(s, &q.hot, Some(3 + i), k.t - 0.05);
        s.to(&mut k, at.off([-0.10, 0.34, -0.05]), 0.30, Ease::Out);
        if i < 2 { let w = 0.1 + s.dice.range(0.0, 0.5); s.wait(&mut k, w); }
    }
    // ---- the numbers, one after another, on the inside of the bend
    let bend = Spot::at([-1.22, DIE - 0.02, -0.02]);
    s.point(&k, Way::dir([0.75, -0.55, 0.25]), 0.4);
    let lots = s.dice.int(2, 5);
    for i in 0..lots {
        s.to(&mut k, bend.off([-0.26, 0.20, -0.04]), 0.28, Ease::Soft);
        s.to(&mut k, bend.off([-0.03 + 0.015 * i as f32, 0.02, 0.0]), 0.10, Ease::Hit);
        s.sound(k.t, "arm.mill.stamp", bend, 0.55, 1.2 + 0.05 * i as f32);
    }
    s.say(k.t, Voice::Head, "numbers");
    s.home(&mut k, 0.9);
    // ---- into the oil
    h.t = h.t.max(k.t - 0.6);
    let over = Spot::at([TROUGH[0] + 0.35, TROUGH[1] + 1.35, TROUGH[2] + 0.05]);
    s.point(&h, Way::dir([-0.72, -0.66, -0.10]), 1.0);
    s.over(&mut h, over, 1.2, Ease::Soft, [0.1, 0.35, -0.2]);
    s.to(&mut h, over.off([-0.18, -0.62, 0.0]), 0.30, Ease::In);
    let dip = h.t - 0.12;
    let done = q.quench(s, dip, 1.0);
    for b in q.hot { s.go(b, Dof::Heat, dip, 1.4, 0.0, Ease::Out); }
    s.lamp(q.work, dip, 0.5, 0.0);
    s.shake(&h, 2.0, 0.010, 9.0);
    h.t = done - 0.4;
    s.to(&mut h, over, 0.8, Ease::Out);
    s.fx(h.t - 0.5, 2.5, Fx::Smoke, Spot::On(rig.arms[h.arm].tool, Vec3::NEG_Y), [0.0, 1.0, 0.0], 0.7);
    // ---- it is held up, turned to the light, and hung with the others
    let show = Spot::at([-0.9, 2.55, -1.75]);
    s.point(&h, Way::dir([-1.0, -0.15, -0.1]), 0.8);
    s.to(&mut h, show, 0.9, Ease::Soft);
    s.roll(&h, whole + 180.0, 0.9, Ease::Soft);
    let w = 0.7 + j.cruel;
    s.wait(&mut h, w);
    if j.at.length() > 0.5 && s.dice.chance(0.4) {
        // (would it fit you? It is held towards you for a moment, the open side first)
        s.point(&h, Way::To(Spot::At(j.at)), 0.5);
        s.to(&mut h, show.off([0.15, -0.35, -0.55]), 0.7, Ease::Stalk);
        s.wait(&mut h, 0.9);
        s.point(&h, Way::dir([-1.0, -0.15, -0.1]), 0.6);
    }
    let peg = Spot::at([BAR[0] + 0.48, BAR[1] + 0.02, BAR[2] - 0.48]);
    s.roll(&h, whole, 0.7, Ease::Soft);
    s.to(&mut h, peg.off([0.0, 0.16, 0.0]), 1.0, Ease::Soft);
    s.to(&mut h, peg, 0.3, Ease::Soft);
    s.open(&h, 0.9, 0.2, Ease::Out);
    q.shows(s, &q.hot, None, h.t + 0.12);
    q.shows(s, &[q.made[0]], Some(0), h.t + 0.12);
    s.sound(h.t + 0.1, "arm.mill.hook_home", peg, 0.7, 1.1);
    s.deed(h.t + 0.2, Deed::Serve(0));
    let t = h.t + 0.2;
    s.home(&mut h, 1.3);
    s.sound(h.t - 0.5, "arm.mill.clip", peg, 0.8, 1.0);
    // (the Line has sent for it)
    s.go(q.made[0], Dof::Y, t + 1.0, 1.0, 0.6, Ease::In);
    s.go(q.made[0], Dof::Size, t + 1.9, 0.1, -1.0, Ease::Line);
    q.rests(s, h.t - 0.8);
    s.end(h.t + 0.2);
}
impl Parts {
    /// The block goes back to where it is between two jobs.
    fn rests(&self, s: &mut Score, t: f32) {
        s.go(self.tup, Dof::Y, t, 0.8, -0.12 * UP, Ease::Soft);
        s.go(self.lever, Dof::RX, t, 0.8, 0.0, Ease::Soft);
        s.go(self.cradle, Dof::Y, t, 0.8, -0.04, Ease::Soft);
        s.lamp(self.work, t, 0.6, 0.0);
    }
}

/// A slab, flat and flatter: for the mangle; and thinner still, for a blade (`much` over a half), which is quenched.
fn flat(s: &mut Score, rig: &Rig, q: &Parts, j: &Job) {
    let m = Hands::new(j.cruel, 0.4, 1.10 - 0.20 * j.cruel);
    let blade = j.much > 0.5;
    let mut h = s.hand(rig.arm("tongs"));
    h.t = 0.3;
    let t = fetches(s, q, &mut h, &m, &q.flat, 0.10);
    s.say(t - 0.6, Voice::Head, if blade { "blade" } else { "plate" });
    let time = q.time(s);
    let last = if blade { PLATES - 1 } else { PLATES - 2 };
    let n = s.dice.int(6, 9) as usize;
    let thick = [0.20f32, 0.15, 0.105, 0.070, 0.042];
    let mut t = on_beat(t + 0.35);
    let (mut hard, mut cold) = (1.0, HOT);
    let mut x = 0.52;
    let way = s.dice.sign();
    for i in 0..n {
        let was = i * (last + 1) / n;
        let now = ((i + 1) * (last + 1) / n).min(last);
        q.strikes(s, t, if hard > 0.8 { 1.0 } else { 0.5 }, thick[was.min(last)], hard, 0.9);
        q.shows(s, &q.flat, Some(now), t);
        s.shake(&Hand { t, ..h }, 0.25, 0.012, 22.0);
        cold -= 0.028;
        for b in q.flat { s.go(b, Dof::Heat, t, 0.5, cold, Ease::Line); }
        let (next, how) = time.next(i, t);
        if i + 1 < n {
            // (it is drawn to and fro under the block, and now and then turned over)
            x = (x + way * [0.16, -0.10, 0.12, -0.22][i % 4]).clamp(0.36, 0.72);
            h.t = t + 0.16;
            s.to(&mut h, along(x, thick[now] * 0.5 + 0.05), (next - t) * 0.35, Ease::Out);
            if i % 3 == 1 { let r = 180.0 * (i / 3 + 1) as f32; s.roll(&h, r, (next - t) * 0.40, Ease::Snap); }
            s.to(&mut h, along(x, thick[now] * 0.5), (next - t) * 0.22, Ease::Soft);
        }
        (t, hard) = (next, how);
    }
    // ---- a last one that is only pressure: it leans on it, and one hears it give
    let turned = ((n.saturating_sub(2) / 3 + (n >= 2) as usize) as f32 * 180.0 / 360.0).round() * 360.0;
    let t = on_beat(t);
    let low = -UP + thick[last];
    s.go(q.tup, Dof::Y, t - 0.8, 0.8, low + 0.05, Ease::Oil);
    let a = s.leans(&m, q.tup, Dof::Y, t, 2.2, low, along(0.0, 0.05));
    s.go(q.face, Dof::Heat, t, 1.5, 0.5, Ease::Soft);
    s.go(q.face, Dof::Heat, a + 0.5, 4.0, 0.0, Ease::Out);
    let up = s.go(q.tup, Dof::Y, a + 0.1, 0.9, -0.12 * UP, Ease::Soft);
    h.t = a + 0.5;
    if blade {
        // ---- a blade has to be hard: over the oil, on its edge, and down with it
        s.point(&h, Way::dir([-0.60, -0.80, -0.05]), 1.0);
        let over = Spot::at([TROUGH[0] + 0.30, TROUGH[1] + 1.55, TROUGH[2] + 0.05]);
        s.over(&mut h, over, 1.3, Ease::Soft, [0.1, 0.4, -0.2]);
        s.roll(&h, turned + 90.0, 0.8, Ease::Soft);
        s.wait(&mut h, 0.4 + 0.5 * j.cruel);
        s.to(&mut h, over.off([-0.14, -0.72, 0.0]), 0.28, Ease::In);
        let dip = h.t - 0.12;
        let done = q.quench(s, dip, 1.2);
        for b in q.flat { s.go(b, Dof::Heat, dip, 1.2, 0.0, Ease::Out); }
        s.lamp(q.work, dip, 0.4, 0.0);
        s.shake(&h, 2.0, 0.012, 9.0);
        h.t = done - 0.5;
        s.to(&mut h, over, 0.8, Ease::Out);
        // (he has it held to his ear, and it is struck, and it sings or it does not)
        s.point(&h, Way::dir([-1.0, 0.25, 0.0]), 0.9);
        s.to(&mut h, Spot::at([0.55, 3.9, -1.75]), 1.2, Ease::Soft);
        let mut k = s.hand_at(rig.arm("mark"), h.t - 1.1);
        let on = Spot::On(q.flat[last], Vec3::new(0.0, -0.75, 0.0));
        s.point(&k, Way::To(on), 0.5);
        s.to(&mut k, Spot::at([-0.95, 2.95, -1.55]), 0.8, Ease::Soft);
        k.t = k.t.max(h.t + 0.2);
        for i in 0..s.dice.int(1, 2) { s.to(&mut k, Spot::at([-0.75, 3.15, -1.62]), 0.12, Ease::Hit); s.sound(k.t, "arm.mill.anvil", on, 0.7, 1.7 + 0.1 * i as f32); s.to(&mut k, Spot::at([-0.98, 2.92, -1.55]), 0.35, Ease::Out); }
        s.say(k.t, Voice::Head, "sings");
        h.t = k.t + 0.8;
        s.home(&mut k, 0.9);
    } else {
        // ---- a plate only has to be flat: it is let go cold by itself
        s.point(&h, Way::dir([-0.9, -0.1, -0.3]), 0.8);
        s.to(&mut h, Spot::at([0.75, 2.25, -1.35]), 0.9, Ease::Soft);
        for b in q.flat { s.go(b, Dof::Heat, h.t - 0.9, 6.0, 0.0, Ease::Out); }
        s.fx(h.t, 2.6, Fx::Smoke, Spot::On(q.flat[last], Vec3::new(0.0, -0.5, 0.0)), [0.0, 1.0, 0.0], 0.7);
        s.lamp(q.work, h.t - 0.5, 2.5, 0.0);
        let w = 1.2 + s.dice.range(0.2, 1.0);
        s.wait(&mut h, w);
    }
    // ---- and thrown on the others
    let lay = Spot::at([STACK[0] + 0.62, STACK[1] + 0.30, STACK[2]]);
    s.point(&h, LEFT, 0.8);
    s.roll(&h, turned, 0.8, Ease::Soft);
    s.over(&mut h, lay.off([0.0, 0.42, 0.0]), 1.1, Ease::Soft, [0.0, 0.25, -0.1]);
    s.open(&h, 1.0, 0.12, Ease::Snap);
    let t = h.t + 0.06;
    q.shows(s, &q.flat, None, t);
    s.go(q.made[1], Dof::Y, 0.0, 0.01, 0.40, Ease::Line);
    q.shows(s, &[q.made[1]], Some(0), t);
    let e = s.go(q.made[1], Dof::Y, t, 0.27, 0.0, Ease::Drop);
    s.go(q.made[1], Dof::RY, t, 0.27, s.dice.clone().range(-9.0, 9.0), Ease::Line);
    s.sound(e, "arm.mill.plate", lay, 1.0, 1.0);
    s.cue(e, What::Jolt(0.12));
    s.fx(e, 0.4, Fx::Dust, lay.off([-0.6, 0.0, 0.0]), [0.0, 0.4, -1.0], 1.4);
    s.deed(e + 0.2, Deed::Serve(2));
    h.t = e + 0.2;
    s.home(&mut h, 1.2);
    s.sound(h.t - 0.5, "arm.mill.clip", lay, 0.8, 1.0);
    s.go(q.made[1], Dof::Size, h.t + 0.1, 0.05, -1.0, Ease::Line);
    q.rests(s, up.max(h.t - 0.8));
    s.end(h.t + 0.2);
}

/// A cube is hooped, so that it does not open again: from behind, between the limbs, into the light; red iron over it; tapped down, one corner after another; the block comes down and stops
/// on it; water; and it shrinks.
fn hoops(s: &mut Score, rig: &Rig, q: &Parts, j: &Job) {
    let half = match comes(j) { Comes::Block(h) => h, _ => 0.25 };
    let big = half / 0.25 - 1.0;
    let m = Hands::new(j.cruel, 0.4, 1.05 - 0.20 * j.cruel);
    let floor = 0.026;
    // ---- which way they look: up, at the block; or out, at the hall
    let up = s.dice.chance(0.35 + 0.4 * j.cruel);
    let quarter = [0.0, FRAC_PI_2, -FRAC_PI_2][s.dice.weighted(&[1.0, 0.25, 0.25])];
    let face = if up { Quat::from_rotation_y(quarter) * Quat::from_rotation_x(FRAC_PI_2) } else { Quat::from_rotation_y(quarter * 0.5) };
    s.block(0, half);
    s.seat(0, 0.0, 0.0, Spot::at([2.9, DIE + floor + half, 2.45]), Quat::from_rotation_y(quarter), Ease::Line);
    s.fight(0, 0.0, 0.1, j.fight * 0.5);
    s.sees(0, 0.0, Some(Spot::On(q.tup, Vec3::ZERO)));
    let on = |y: f32| Spot::On(q.sled, Vec3::new(0.0, floor + half + y, 0.0));
    s.hum(0.2, 2.6, "arm.on.mill.belt", Spot::at([1.6, 1.3, 2.5]), 0.45, 0.8);
    let e = *s.dice.pick(&[Ease::Oil, Ease::Notch(4), Ease::Soft]);
    let t = s.seat(0, 0.2, 2.6, on(0.0), Quat::from_rotation_y(quarter), e);
    if j.awake { s.say(1.6, Voice::Victim, "hoop"); }
    // ---- in between the limbs
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Notch(3)]);
    s.hum(t + 0.2, 2.2, "arm.on.mill.ram", Spot::On(q.sled, Vec3::ZERO), 0.5, 1.0);
    let t = s.go(q.sled, Dof::Z, t + 0.2, 2.2, -2.45, e);
    s.sound(t, "arm.mill.set", along(0.0, 0.0), 0.6, 0.9);
    let mut t = t;
    let mut h = s.hand_at(rig.arm("tongs"), 0.8);
    let mut k = s.hand_at(rig.arm("mark"), t - 1.4);
    if up {
        // (face under the iron: no. Face up, that is what he likes; so it is turned, once)
        let e = *s.dice.pick(&[Ease::Snap, Ease::Hit, Ease::Oil]);
        s.point(&k, Way::dir([0.8, -0.3, 0.3]), 0.5);
        s.to(&mut k, Spot::at([-0.30 - half, DIE + half, -0.25]), 0.9, Ease::Soft);
        k.t = k.t.max(t + 0.1);
        s.to(&mut k, Spot::at([-0.05 - half, DIE + half * 1.2, -0.10]), 0.25, Ease::Hit);
        s.sound(k.t, "arm.mill.tap", on(0.0), 0.6, 0.7);
        t = s.seat(0, k.t, 0.9, on(0.0), face, e);
        s.sound(t, "arm.mill.set", along(0.0, 0.0), 0.5, 0.8);
        s.cue(t, What::Dread(0.4));
    } else { s.seat(0, t, 0.6, on(0.0), face, Ease::Soft); }
    // ---- meanwhile the hoop is taken off its pegs, red
    let peg = Spot::at([OVEN[0] - 0.30, OVEN[1] + 1.20, OVEN[2] + 0.05]);
    s.go(q.ring, Dof::Heat, 0.0, 0.01, HOT, Ease::Line);
    s.point(&h, Way::DOWN, 0.8);
    s.to(&mut h, peg.off([0.0, 0.35, 0.0]), 1.2, Ease::Soft);
    s.grips(&mut h, &m, peg);
    // (it is made for half a metre; for others there are larger ones)
    if big > 0.01 { s.go(q.ring, Dof::Size, h.t - 0.05, 0.02, big, Ease::Line); } else { q.shows(s, &[q.ring], Some(0), h.t - 0.05); }
    s.lamp(q.work, h.t, 0.4, 0.55);
    s.fx(h.t, 0.8, Fx::Embers, peg, [0.0, 1.0, 0.0], 2.0);
    let reach = 0.30 * (1.0 + big);
    // (how the arm has to turn its wrist so that the square of the hoop lies as the square of the cube does)
    let foot = Vec3::from(rig.bones[rig.arms[h.arm].foot as usize].rest.translation);
    let hold = |y: f32| { let d = Vec3::new(-foot.x, 0.0, -foot.z).normalize(); Spot::At(Vec3::new(0.0, DIE + floor + y, 0.0) - d * reach) };
    s.to(&mut h, peg.off([0.0, 0.55, 0.0]), 0.7, Ease::Soft);
    let top = half * 2.0;
    s.over(&mut h, hold(top + 0.62), 1.7, Ease::Soft, [0.0, 0.25, -0.35]);
    let slant = (-foot.x).atan2(-foot.z).to_degrees();
    let square = ((slant + 45.0).rem_euclid(90.0) - 45.0).round();
    s.roll(&h, square, 1.0, Ease::Soft);
    h.t = h.t.max(t + 0.1);
    s.cue(h.t, What::Dread(0.4));
    // (it stays over them for as long as it likes)
    let w = 0.4 + j.cruel * s.dice.range(0.6, 2.2);
    s.sees(0, h.t, Some(Spot::On(q.ring, Vec3::ZERO)));
    s.say(h.t + 0.1, Voice::Head, "hoop");
    s.wait(&mut h, w);
    s.to(&mut h, hold(top - 0.02), 0.9, Ease::Stalk);
    s.sound(h.t, "arm.mill.quench", on(half), 0.35, 1.5);
    s.cue(h.t, What::Hurt(0.6));
    s.fx(h.t, 1.6, Fx::Smoke, on(half), [0.0, 1.0, 0.0], 1.2);
    s.fight(0, h.t, 0.2, (j.fight * 0.6 + 0.35).min(1.0));
    if j.awake { s.say(h.t + 0.3, Voice::Victim, "hot"); }
    s.open(&h, 1.0, 0.2, Ease::Snap);
    // it is on them now, and no longer in the tongs
    let lies = h.t + 0.15;
    s.go(q.ring, Dof::Size, lies, 0.02, -1.0, Ease::Line);
    s.set(q.hoop, Dof::Y, top - 0.02 - LAID);
    s.go(q.hoop, Dof::Heat, 0.0, 0.01, HOT, Ease::Line);
    s.go(q.hoop, Dof::Size, lies, 0.02, big, Ease::Line);
    s.home(&mut h, 1.4);
    // ---- tapped down, one corner after another, and it goes down crooked, as they do
    let mut left = top - 0.02 - LAID;
    let goal = half - LAID;
    let mut corners = [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (0.0, -1.0)];
    s.dice.shuffle(&mut corners);
    let n = s.dice.int(4, 6);
    k.t = k.t.max(lies + 0.2);
    s.point(&k, Way::DOWN, 0.5);
    for i in 0..n {
        let (x, z) = corners[i as usize % 4];
        let at = Spot::at([x * (half + 0.03), DIE + LAID + left + 0.06, z * (half + 0.03)]);
        s.to(&mut k, at.off([0.0, 0.28, 0.0]), if i == 0 { 0.7 } else { 0.26 }, Ease::Soft);
        s.to(&mut k, at, 0.11, Ease::Hit);
        left += (goal - left) / (n - i) as f32;
        s.go(q.hoop, Dof::Y, k.t, 0.10, left, Ease::Out);
        let tilt = if i + 1 == n { 0.0 } else { 4.5 };
        s.go(q.hoop, Dof::RZ, k.t, 0.12, -x * tilt, Ease::Out);
        s.go(q.hoop, Dof::RX, k.t, 0.12, z * tilt * 0.7, Ease::Out);
        s.sound(k.t, "arm.mill.hammer", at, 0.40, s.dice.clone().range(1.35, 1.6));
        s.cue(k.t, What::Hurt(0.12));
        s.fx(k.t, 0.10, Fx::Sparks, at, [x, 0.4, z], 1.6);
        s.to(&mut k, at.off([-0.05, 0.22, 0.0]), 0.18, Ease::Out);
    }
    s.home(&mut k, 1.0);
    // ---- the block comes down. It has never done anything else in its life; and it stops when it touches them
    let t = on_beat(k.t - 0.3);
    let y = -UP + floor + top;
    s.sees(0, t - 0.5, Some(Spot::On(q.tup, Vec3::ZERO)));
    let first = s.go(q.tup, Dof::Y, t, 0.9, y * 0.35, Ease::Soft);
    let t = s.go(q.tup, Dof::Y, first + 0.3 + j.cruel * 0.8, 0.26, y + 0.004, Ease::In);
    s.cue(t - 0.1, What::Dread(0.9));
    s.sound(t, "arm.mill.press", on(half), 0.6, 1.0);
    s.cue(t, What::Jolt(0.10));
    if j.fight > 0.5 { for i in 0..2 { let a = t + 0.6 + 0.5 * i as f32; s.go(q.tup, Dof::Y, a, 0.14, y + 0.03, Ease::Out); s.go(q.tup, Dof::Y, a + 0.16, 0.10, y + 0.002, Ease::Hit); s.sound(a + 0.26, "arm.mill.blow", on(half), 0.35, 1.3); s.cue(a + 0.26, What::Hurt(0.3)); } }
    // ---- and water, from the foot of the block; it goes black, and smaller by a finger, and that finger is taken from them
    let t = t + 1.4;
    for (x, z) in [(-0.40f32, -0.33f32), (0.0, -0.36), (0.40, -0.33)] { s.fx(t, 3.2, Fx::Water, Spot::On(q.tup, Vec3::new(x, 0.05, z)), [x * 0.2, -1.0, -0.15], 1.2); }
    s.sound(t + 0.1, "arm.mill.quench", on(0.0), 0.9, 1.15);
    s.fx(t + 0.1, 3.4, Fx::Steam, on(0.0).off([-half - 0.05, 0.05, 0.0]), [-1.0, 0.7, 0.1], 1.7);
    s.fx(t + 0.2, 3.0, Fx::Steam, on(0.0).off([half + 0.05, 0.05, 0.0]), [1.0, 0.8, 0.1], 1.6);
    s.fx(t + 0.1, 0.9, Fx::Steam, on(0.0).off([0.0, 0.1, -half]), [0.1, 0.9, -0.7], 1.0);
    s.go(q.hoop, Dof::Heat, t + 0.1, 2.0, 0.0, Ease::Out);
    s.lamp(q.work, t, 1.8, 0.0);
    s.go(q.hoop, Dof::Size, t + 0.6, 2.6, big - 0.055 * (1.0 + big), Ease::Notch(4));
    for i in 0..3 { s.sound(t + 0.9 + 0.75 * i as f32, "arm.mill.strain", on(0.0), 0.7, 1.1 - 0.12 * i as f32); s.cue(t + 0.9 + 0.75 * i as f32, What::Hurt(0.35)); }
    s.deed(t + 3.0, Deed::Crush(1.0));
    if j.awake { s.say(t + 3.4, Voice::Victim, "hooped"); }
    s.deed(t + 3.6, Deed::Serve(1));
    s.say(t + 4.6, Voice::Head, "hooped");
    s.fight(0, t + 3.0, 0.6, 0.15);
    // ---- up with the block, out with the cube, the way it came
    q.rests(s, t + 3.4);
    s.sees(0, t + 4.0, None);
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft]);
    let t = s.go(q.sled, Dof::Z, t + 4.6, 1.9, 0.0, e);
    s.sound(t + 0.2, "arm.mill.clip", on(0.0), 0.9, 1.0);
    // (the hoop goes along: it is theirs)
    let go = t + 0.6;
    let d = Vec3::new(-3.1, 0.0, 0.0);
    s.go(q.hoop, Dof::X, go, 2.4, d.x, Ease::Oil);
    s.seat(0, go, 2.4, on(0.0).off(d.into()), face, Ease::Oil);
    s.hum(go, 2.4, "arm.on.mill.belt", Spot::at([-1.6, 1.3, 2.5]), 0.45, 0.8);
    s.deed(go + 2.4, Deed::Pass(2));
    s.end(go + 2.5);
}

/// A limb that is bent: warmed, laid on the die, small blows, a look along it; and once more where it is not true yet.
fn straight(s: &mut Score, rig: &Rig, q: &Parts, j: &Job) {
    let part = match comes(j) { Comes::Limb(p) => p, _ => Part::ArmL };
    let m = Hands::new(j.cruel, 0.3, 1.05 - 0.25 * j.cruel);
    let peg = Spot::at([PEG[0] - 0.02, PEG[1] - 0.06, PEG[2] - 0.05]);
    let thing = s.limb(part, peg, Quat::IDENTITY);
    let mut h = s.hand_at(rig.arm("tongs"), 0.4);
    let mut k = s.hand_at(rig.arm("mark"), 1.0);
    // ---- off the peg
    s.point(&h, Way::dir([0.55, 0.10, 0.85]), 0.7);
    s.comes_near(&mut h, &m, peg, Vec3::new(-0.5, 0.0, -0.9), 0.34);
    s.grips(&mut h, &m, peg);
    // (in the tongs it hangs along them: that is how they hold everything)
    let hang = Quat::from_rotation_y(s.dice.range(-0.4, 0.4));
    s.take(rig, &mut h, thing, hang);
    s.to(&mut h, peg.off([-0.30, 0.18, -0.45]), 0.6, Ease::Out);
    // ---- over the red plate, turned as one turns a sausage
    let warm = Spot::at([OVEN[0] - 0.35, OVEN[1] + 1.38, OVEN[2] + 0.10]);
    s.point(&h, Way::dir([0.95, -0.12, 0.10]), 0.9);
    s.over(&mut h, warm, 1.2, Ease::Soft, [0.0, 0.2, -0.3]);
    let long = 2.2 + 1.2 * s.dice.f();
    s.fx(h.t, long, Fx::Fire, warm.off([0.30, -0.30, 0.0]), [0.0, 1.0, 0.0], 0.45);
    s.fx(h.t + 0.6, long, Fx::Smoke, warm.off([0.35, 0.0, 0.0]), [0.0, 1.0, 0.0], 0.6);
    s.hum(h.t, long, "arm.on.mill.simmer", warm, 0.6, 1.2);
    let turns = s.dice.int(2, 3);
    for i in 0..turns { s.roll(&h, 120.0 * (i + 1) as f32, long / turns as f32 * 0.7, Ease::Soft); s.wait(&mut h, long / turns as f32); }
    s.say(h.t - 0.4, Voice::Head, "true");
    s.lamp(q.work, h.t, 0.5, 0.25);
    // ---- on to the die: small blows, a look, small blows
    let lie = |x: f32, y: f32| along(x, y);
    let base = 120.0 * turns as f32;
    let mut deg = (base / 360.0).ceil() * 360.0;
    let mut t = h.t;
    let rounds = 1 + s.dice.int(1, 2);
    for r in 0..rounds {
        h.t = h.t.max(t);
        s.point(&h, LEFT, 0.9);
        s.roll(&h, deg, 0.9, Ease::Soft);
        s.over(&mut h, lie(0.42, 0.30), if r == 0 { 1.5 } else { 1.0 }, Ease::Soft, [0.0, 0.25, -0.35]);
        s.to(&mut h, lie(0.36, 0.055), 0.45, Ease::Soft);
        let n = s.dice.int(3, 5) as usize;
        let mut b = on_beat(h.t + 0.2);
        let quick = s.dice.chance(0.5);
        for i in 0..n {
            // (small: a hand's breadth, and it is let down rather than dropped)
            q.blow(s, b, 0.30, 0.105, 0.30 + 0.10 * (i % 2) as f32, 0.30);
            s.fx(b, 0.12, Fx::Shards, Spot::at([0.0, DIE + 0.08, -0.32]), [0.0, 0.4, -1.0], 0.5);
            h.t = b + 0.14;
            let x = 0.36 - 0.07 * (i % 3) as f32;
            s.to(&mut h, lie(x, 0.085), 0.18, Ease::Out);
            deg += if i % 2 == 0 { 45.0 } else { -45.0 };
            s.roll(&h, deg, 0.22, Ease::Snap);
            s.to(&mut h, lie(x, 0.055), 0.16, Ease::Soft);
            b += if quick { BEAT * 0.5 } else { BEAT };
        }
        deg = (deg / 180.0).round() * 180.0;
        // ---- up with it, to his face; he looks along it with one eye
        h.t = h.t.max(b - 0.3);
        s.point(&h, Way::dir([-0.55, 0.05, 0.82]), 1.0);
        let face = Spot::at([0.40, 4.45, -1.95]);
        s.over(&mut h, face, 1.3, Ease::Soft, [0.15, 0.0, -0.45]);
        s.roll(&h, deg + 90.0, 0.9, Ease::Soft);
        let good = r + 1 == rounds;
        s.go(q.smith, Dof::RY, h.t - 0.5, 0.5, -14.0, Ease::Soft);
        s.wait(&mut h, 0.9 + 0.6 * j.cruel);
        if good { for i in 0..2 { s.go(q.smith, Dof::RX, h.t + 0.32 * i as f32, 0.14, -8.0, Ease::Soft); s.go(q.smith, Dof::RX, h.t + 0.32 * i as f32 + 0.15, 0.15, 0.0, Ease::Soft); } } else { for (i, d) in [-20.0f32, -6.0, -18.0, -14.0].into_iter().enumerate() { s.go(q.smith, Dof::RY, h.t + 0.18 * i as f32, 0.17, d, Ease::Soft); } }
        s.go(q.smith, Dof::RY, h.t + 0.9, 0.5, 0.0, Ease::Soft);
        s.say(h.t, Voice::Head, if good { "trued" } else { "not yet" });
        s.wait(&mut h, 0.7);
        t = h.t;
    }
    s.deed(t - 0.3, Deed::Better);
    s.deed(t - 0.2, Deed::Serve(3));
    // ---- a drop of oil in the joint, that nobody had asked for; or only a tap
    let at = Spot::On(rig.arms[h.arm].tool, Vec3::new(0.0, -0.95, 0.0));
    if j.cruel < 0.5 && k.t < t { k.t = t - 0.2; s.to(&mut k, Spot::at([-0.85, 3.1, -1.4]), 0.8, Ease::Soft); s.home(&mut k, 0.8); let _ = at; }
    // ---- and back on its peg
    s.point(&h, Way::dir([0.55, 0.10, 0.85]), 1.0);
    s.roll(&h, (deg / 360.0).round() * 360.0, 0.9, Ease::Soft);
    s.over(&mut h, peg.off([-0.16, 0.16, -0.34]), 1.4, Ease::Soft, [-0.2, 0.0, -0.4]);
    s.to(&mut h, peg, 0.45, Ease::Soft);
    s.open(&h, 0.9, 0.2, Ease::Out);
    s.give(&mut h, thing, peg, Quat::IDENTITY);
    s.sound(h.t, "arm.mill.hook_home", peg, 0.5, 1.2);
    s.to(&mut h, peg.off([-0.25, 0.10, -0.45]), 0.4, Ease::Out);
    let t = h.t;
    s.home(&mut h, 1.1);
    s.sound(t + 0.6, "arm.mill.clip", peg, 0.8, 1.0);
    s.deed(t + 1.0, Deed::Out(thing, 4));
    q.rests(s, t);
    s.end(h.t + 0.2);
}

/// The egg. A head on the anvil, facing up, and the whole weight of the house over it, again and again: it stops at a hand, at a finger, at a hair.
fn egg(s: &mut Score, rig: &Rig, q: &Parts, j: &Job) {
    let m = Hands::new(j.cruel, 0.2, 1.0 - 0.20 * j.cruel);
    let cup = Spot::at([CUP[0], CUP[1] + 0.02, CUP[2]]);
    // (in the cup it looks out into the hall, a little towards the anvil)
    s.perch(0, 0.0, 0.0, cup, Quat::from_rotation_y(-0.55), Ease::Line);
    s.fight(0, 0.0, 0.1, (j.fight * 0.8).max(0.25));
    s.sees(0, 0.0, Some(Spot::On(q.tup, Vec3::ZERO)));
    // ---- first it may watch: one on the bare die, as hard as it goes
    let t = on_beat(1.0);
    q.blow(s, t, 1.0, 0.0, 1.35, 0.9);
    s.fx(t, 0.15, Fx::Sparks, Spot::at([0.2, DIE, -0.33]), [0.3, 0.3, -1.0], 2.0);
    s.cue(t, What::Dread(0.5));
    s.say(t + 0.7, Voice::Head, "egg");
    s.deed(t + 1.8, Deed::Ask);
    if j.awake { s.say(t + 1.9, Voice::Victim, "egg"); }
    // ---- the tongs have it by the neck, and carry it over, slowly, as one carries an egg
    let mut h = s.hand_at(rig.arm("tongs"), t + 0.6);
    s.point(&h, Way::dir([-0.72, 0.05, 0.35]), 0.9);
    s.over(&mut h, cup.off([0.55, 0.06, -0.30]), 1.7, Ease::Soft, [0.0, 0.45, -0.25]);
    h.t = h.t.max(t + 2.6);
    s.open(&h, 0.75, 0.3, Ease::Out);
    let neck = cup.off([0.02, 0.05, 0.0]);
    s.to(&mut h, neck, m.secsish(0.6), Ease::Stalk);
    s.open(&h, 0.20, 0.35, Ease::Soft);
    s.wait(&mut h, 0.4);
    s.sound(h.t, "arm.mill.clamp", neck, 0.4, 1.2);
    let took = h.t;
    // (it goes with the tongs: where they are, it is told to be, each on its own way and both the same)
    let ways = [(neck.off([0.25, 0.42, -0.42]), 0.9f32), (Spot::at([-1.15, DIE + 0.95, -1.05]), 1.1), (Spot::at([-0.20, DIE + 0.46, -0.12]), 1.2)];
    let lay = Spot::at([0.21, DIE + 0.175, 0.03]);
    // face up, the crown of the head away from the tongs, that hold on to the neck from its left
    // (and a little on its cheek, towards the hall: whoever has laid money wants to see the face)
    let flat = Quat::from_rotation_x(-0.92) * Quat::from_rotation_y(-FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2);
    let mut at = took;
    let mid = Quat::from_rotation_y(-0.8) * Quat::from_rotation_x(0.3);
    for (i, (p, secs)) in ways.into_iter().enumerate() {
        let secs = m.secsish(secs);
        s.to(&mut h, p, secs, Ease::Soft);
        at = s.perch(0, at, secs, p.off([-0.02, -0.03, 0.0]), [mid, mid, flat][i], Ease::Soft);
    }
    s.point(&h, Way::dir([-0.95, -0.25, 0.1]), 1.0);
    s.to(&mut h, lay.off([0.04, 0.02, 0.0]), m.secsish(0.7), Ease::Soft);
    s.perch(0, at, m.secsish(0.7), lay, flat, Ease::Soft);
    s.sound(h.t, "arm.mill.tap", lay, 0.4, 0.8);
    s.open(&h, 0.8, 0.3, Ease::Out);
    s.wait(&mut h, 0.3);
    // ---- the tongs draw back, and wait beside it. A small hammer puts the chin straight
    s.to(&mut h, Spot::at([1.15, DIE + 0.50, -0.50]), 0.9, Ease::Soft);
    let mut k = s.hand_at(rig.arm("mark"), h.t - 1.4);
    let brow = Spot::at([-0.10, DIE + 0.33, -0.24]);
    s.point(&k, Way::dir([0.35, -0.9, 0.2]), 0.5);
    s.comes_near(&mut k, &m, brow, Vec3::new(-0.3, 0.6, -0.6), 0.30);
    for _ in 0..s.dice.int(1, 2) { s.to(&mut k, brow, 0.12, Ease::Hit); s.sound(k.t, "arm.mill.tap", brow, 0.3, 1.4); s.to(&mut k, brow.off([-0.10, 0.16, -0.10]), 0.25, Ease::Out); }
    s.home(&mut k, 0.8);
    let t = h.t.max(k.t - 0.3);
    s.sees(0, t - 0.6, Some(Spot::On(q.tup, Vec3::ZERO)));
    s.lamp(q.work, t, 0.6, 0.35);
    s.say(t, Voice::Watcher, "money");
    // ---- how high whoever it is stands over the die when it lies on its back: the face is so far up
    let tip = 0.175 + 0.200 * (j.tall / 1.65).clamp(0.9, 1.15);
    let gaps: Vec<f32> = if j.cruel < 0.30 { vec![0.34] } else { let mut v = vec![0.30, 0.12]; if j.cruel > 0.45 || s.dice.chance(0.5) { v.push(0.045); } v.push(0.012); v };
    let wrong = j.cruel >= 0.30 && s.dice.chance(0.02 + 0.04 * (1.0 - j.cruel));
    let mut t = on_beat(t + 0.8);
    let many = gaps.len();
    for (i, gap) in gaps.into_iter().enumerate() {
        let last = i + 1 == many;
        // up, as high as it goes, and it stands there
        s.go(q.tup, Dof::Y, t, 0.8, 0.0, Ease::Soft);
        s.go(q.lever, Dof::RX, t, 0.6, -14.0, Ease::Soft);
        s.fx(t + 0.3, 0.8, Fx::Steam, Spot::On(q.crown, Vec3::new(0.3, -0.6, -0.4)), [0.4, -0.5, -1.0], 0.7);
        s.cue(t + 0.8, What::Dread(0.6 + 0.4 * last as u8 as f32));
        let wait = 0.5 + s.dice.range(0.2, 1.3) * (0.5 + j.cruel) + if last { 0.9 } else { 0.0 };
        let fall = on_beat(t + 0.8 + wait);
        let touched = last && wrong;
        let y = -UP + tip + if touched { -0.004 } else { gap };
        // and down: all of it, and it stops
        s.go(q.lever, Dof::RX, fall - 0.40, 0.18, 24.0, Ease::Snap);
        s.go(q.tup, Dof::Y, fall - 0.22, 0.22, y, Ease::In);
        s.sound(fall - 0.22, "arm.mill.valve", Spot::On(q.crown, Vec3::ZERO), 0.7, 0.8);
        s.sound(fall, "arm.mill.stall", Spot::On(q.tup, Vec3::ZERO), 0.6, 1.2 + 0.08 * i as f32);
        // (nothing goes on in the whole hall, as long as it hangs there)
        s.sound(fall + 0.05, "arm.mill.still", Spot::On(q.tup, Vec3::ZERO), 1.0, if last { 0.9 } else { 0.45 });
        s.cue(fall, What::Jolt(0.30));
        s.go(q.crown, Dof::Y, fall, 0.05, -0.035, Ease::Out);
        s.go(q.crown, Dof::Y, fall + 0.05, 0.5, 0.0, Ease::Soft);
        // (what lay on the block comes off it, to both sides: nothing before the face)
        for x in [-1.0f32, 1.0] { s.fx(fall, 0.25, Fx::Dust, Spot::On(q.tup, Vec3::new(x * 0.62, 0.30, -0.25)), [x, 0.1, -0.15], 0.6); }
        s.fight(0, fall, 0.05, 1.0);
        s.lid(0, 0, fall - 0.16, 0.10, Some(if last { 1.2 } else { 0.0 }));
        s.lid(0, 1, fall - 0.16, 0.10, Some(if last { 1.2 } else { 0.0 }));
        s.lid(0, 0, fall + 0.9, 0.5, None);
        s.lid(0, 1, fall + 0.9, 0.5, None);
        if touched {
            s.sound(fall, "arm.mill.crack", lay, 0.9, 1.0);
            s.cue(fall, What::Hurt(1.0));
            s.fx(fall, 0.2, Fx::Shards, lay.off([-0.2, 0.2, -0.1]), [0.0, 0.5, -1.0], 1.0);
            s.deed(fall + 0.05, Deed::Wrong(0));
        }
        // it hangs over the face for a while; one could count the scratches in it, and read the name
        let hang = 0.7 + s.dice.range(0.3, 1.1) * (0.4 + j.cruel) + if last { 1.0 } else { 0.0 };
        if !last { s.go(q.tup, Dof::Y, fall + 0.15, hang, y + 0.012, Ease::Soft); }
        s.say(fall + 0.5, Voice::Head, if touched { "hush" } else { ["hand", "finger", "nail", "hair"][if last && many > 1 { 3 } else { i.min(2) }] });
        if j.awake && (last || i == 0) { s.say(fall + 1.3, Voice::Victim, if last { "hair" } else { "stroke" }); }
        s.fight(0, fall + 0.6, 0.8, (j.fight * 0.7).max(0.3));
        t = fall + 0.15 + hang;
    }
    // ---- so: and up with it
    s.go(q.tup, Dof::Y, t, 1.3, -0.12 * UP, Ease::Soft);
    s.go(q.lever, Dof::RX, t, 0.9, 0.0, Ease::Soft);
    s.deed(t + 0.6, Deed::Serve(4));
    s.say(t + 0.9, Voice::Watcher, "paid");
    s.go(q.smith, Dof::RX, t + 0.3, 0.3, -13.0, Ease::Soft);
    s.go(q.smith, Dof::RX, t + 1.1, 0.5, 0.0, Ease::Soft);
    // ---- the tongs take it up again, and stand it back in its cup, and turn it straight
    h.t = h.t.max(t + 0.7);
    s.open(&h, 0.8, 0.2, Ease::Out);
    s.to(&mut h, lay.off([0.04, 0.02, 0.0]), m.secsish(0.9), Ease::Soft);
    s.open(&h, 0.20, 0.3, Ease::Soft);
    s.wait(&mut h, 0.35);
    let mut at = h.t;
    s.point(&h, Way::dir([-0.72, 0.05, 0.35]), 1.6);
    for (i, (p, secs)) in ways.into_iter().rev().enumerate() {
        let secs = m.secsish(secs * 0.9);
        s.to(&mut h, p, secs, Ease::Soft);
        at = s.perch(0, at, secs, p.off([-0.02, -0.03, 0.0]), [flat, mid, mid][i], Ease::Soft);
    }
    s.to(&mut h, neck, 0.6, Ease::Soft);
    let home = s.perch(0, at, 0.6, cup, Quat::from_rotation_y(-0.55 + s.dice.clone().range(-0.3, 0.3)), Ease::Soft);
    s.sound(home, "arm.mill.tap", cup, 0.4, 1.1);
    s.sees(0, home, None);
    s.open(&h, 0.8, 0.3, Ease::Out);
    s.wait(&mut h, 0.3);
    s.perch(0, h.t, 0.5, cup, Quat::from_rotation_y(-0.55), Ease::Snap);
    s.to(&mut h, cup.off([0.60, 0.20, -0.45]), 0.7, Ease::Out);
    s.home(&mut h, 1.4);
    s.lamp(q.work, home, 0.8, 0.0);
    if j.awake { s.say(home + 0.6, Voice::Victim, "after"); }
    s.sound(h.t - 0.5, "arm.mill.clip", cup, 0.8, 1.0);
    s.deed(h.t - 0.1, Deed::Pass(3));
    s.end(h.t + 0.1);
    let _ = (PI, J::Head);
}
