//! A washing line of arms and legs that climbs out of a steaming copper, up the shaft and out of sight. (-28; runs it: nobody)
//!
//! Nobody but the Missus: a pair of hands on a yoke, with a clean collar on it and an apron, and nothing in either. She goes round the rim of the copper on a little cart. She has been at it
//! for eleven years, and nobody knows whose they were.
//! Behind her an old washing goes round for ever: up through the brushes, over the wheels, down into the suds. What a job is about comes on the line in front.
//!
//! `in`: the line, at the left of whoever looks on, y 5.3, heading -x. `out.0`: the same line at the other side, on its way up the shaft to the Store; `out.1`: the pegs next door. `Job.kind` says which.
//! A loose limb is thing 0; several are things 0, 1, .. in the order of `Part`. A trunk, with whatever is still on it, is who 0, hung up by the collar.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::{mix, stir};
use crate::kit::{F, Id, P3};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice};
use crate::stuff as S;
use crate::track::Track;
use glam::Quat;
use std::f32::consts::{PI, TAU};
use Temper::*;
use Voice::{Staff as St, Victim as V, Watcher as W};

pub const MAKE: Make = Make {
    id: "scullery",
    name: "the scullery",
    sort: Sort::Station,
    room: [6.8, 5.0, 5.8],
    options: &[
        Choice { id: "wash", name: "Wash", about: "Pegged by the wrist, under for eight, brushes, up.", takes: takes::LIMB | takes::TRUNK },
        Choice { id: "boil", name: "Boil", about: "Old soil. In the drum, with the others.", takes: takes::LIMB | takes::TRUNK },
        Choice { id: "gloss", name: "For the window", about: "A grade better to look at.", takes: takes::LIMB | takes::TRUNK },
        Choice { id: "paint", name: "Another colour", about: "The old off, one colour on.", takes: takes::LIMB | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.4, 14.0, 5.0, 8.6],
};

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- whoever hangs on the line, if there is still somebody to say it
    l(V, "line", Any, "Is this the way up? They said that there was a way up."),
    l(V, "line", Talks, "I was hung out with the arms. I should like somebody to know that it was a mistake."),
    l(V, "line", Pleads, "I am not a part. There is somebody in here. Hello?"),
    l(V, "line", Numb, "It smells of soap. It smells of a Monday."),
    l(V, "line", Proud, "I can wash myself. Oh. No. I suppose I cannot."),
    l(V, "wet", Any, "It is hot. It is really very hot."),
    l(V, "wet", Talks, "I have not been warm all through since they opened me."),
    l(V, "wet", Fights, "Not under! Keep my mouth out of it, not under!"),
    l(V, "wet", Pleads, "Only as far as the neck. Please. Only as far as the neck."),
    l(V, "hands", Any, "Whose hands are you?"),
    l(V, "hands", Talks, "You did this for somebody small, once. One can feel it."),
    l(V, "hands", Pleads, "Could you go on a little? It need not be clean. Only go on."),
    l(V, "hands", Soft, "Thank you. I do not know where to look when I say it."),
    l(V, "hands", Numb, "They are careful. How odd, to be careful with this."),
    l(V, "face", Any, "You do the face last. My lady always did the face last."),
    l(V, "face", Talks, "Behind the ears as well. She thinks of everything. Does she think?"),
    l(V, "face", Proud, "There was nothing on it. But go on."),
    l(V, "clean", Any, "I am clean. What am I clean for?"),
    l(V, "clean", Talks, "So that is what I looked like. I had forgotten the colour."),
    l(V, "clean", Warns, "{next}, do not be afraid of the hands. It is after the hands that one has to be afraid."),
    // ---- those who work next door
    l(St, "missus", Any, "Do not talk to her. She has no ears for it."),
    l(St, "missus", Fond, "She was here before the copper. The copper is her second."),
    l(St, "missus", Sour, "Eleven years, and not one word of complaint. Take a leaf."),
    l(St, "missus", Soft, "Once she shook hands with me. I have not washed it since."),
    l(St, "missus", Exact, "Forty a shift. Fifty on Saturdays. She counts on her fingers."),
    l(St, "drum", Any, "Two of them have got hold of each other again. Leave them. They come out cleaner."),
    l(St, "drum", Sour, "Whatever goes in with a ring on comes out without. Ask her, not me."),
    l(St, "shut", Any, "It has shut on the brush. They do that. It is only the heat."),
    l(St, "shut", Soft, "Look, it has taken her hand. She will not get it off until it wants to."),
    l(St, "window", Exact, "For the window. Left hand, ladies', as new."),
    l(St, "window", Fond, "One would not think that it had ever belonged to anybody."),
    l(St, "colour", Any, "White goes with everything."),
    l(St, "colour", Sour, "White. They all get white. Who was who, nobody knows in the end."),
    l(St, "tag", Any, "The tag has come off. Well. It is somebody's."),
    // ---- whoever looks on
    l(W, "waves", Any, "That one waved. That arm there. It waved."),
    l(W, "waves", Soft, "I had that coat. The sleeve, I mean. I had that sleeve."),
    l(W, "waves", Sour, "How much is the third from the left?"),
];

// ------------------------------------------------------------------------------------------------ how it is made

/// The copper: its middle, how high its rim is, how high the water stands, and how far out its cart goes round.
const POT: P3 = [0.32, 0.0, 0.32];
const RIM: f32 = 1.40;
const WATER: f32 = 1.20;
const ROUND: f32 = 1.40;
/// The line in front, and the one behind that goes round for ever.
const FRONT: f32 = -0.26;
const BEHIND: f32 = 0.98;
/// Where the lines go down into it and come up again, and the wheels they go over.
const DOWN: f32 = 1.16;
const UP: f32 = -1.10;
const HIGH: f32 = 5.30;
const WR: f32 = 0.31;
/// How many hang on the old line, and how fast they go.
const OLD: usize = 13;
const PACE: f32 = 0.21;
const PEGS: usize = 4;
/// Hands that tumble in the drum.
const LOOSE: usize = 6;
const DRUM: P3 = [1.86, 2.62, 0.36];
const DR: f32 = 0.47;
/// The tub with the paint.
const TUB: P3 = [2.02, 0.0, -1.18];

/// The way of the line in front: in at the left, down into the copper, along under the water, up through the brushes, and away.
fn line() -> Track {
    let v = |x: f32, y: f32| Vec3::new(x, y, FRONT);
    Track::new(&[v(3.30, HIGH), v(DOWN, HIGH), v(DOWN, 1.25), v(0.86, 0.62), v(-0.36, 0.62), v(-0.52, 1.62), v(UP, 2.30), v(UP, HIGH), v(-3.30, HIGH)], 0.30, false)
}
fn old() -> Track {
    let v = |x: f32, y: f32| Vec3::new(x, y, BEHIND);
    Track::new(&[v(DOWN, HIGH), v(DOWN, 1.25), v(0.86, 0.62), v(-0.22, 0.62), v(-0.38, 1.62), v(UP, 2.30), v(UP, HIGH)], 0.30, true)
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    idle::build(k);
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    let shell = S::SHELL.rust(0.10, 4.0);
    // ---- a wet floor with a gutter
    k.stand([0.0, 0.0, 0.10], [6.6, 0.08, 4.4], S::TREAD.lit(0.8));
    k.cube([0.0, 0.075, -1.98], [6.2, 0.03, 0.20], S::OIL);
    // ---- the hearth it stands on, with the fire behind three mouths
    let [px, _, pz] = POT;
    k.lathe([px, 0.05, pz], [0.0, 1.0, 0.0], &[[1.36, 0.0], [1.34, 0.36], [1.20, 0.40]], 16, S::FIREBRICK);
    for a in [-0.62f32, 0.0, 0.62] {
        let d = Vec3::new(a.sin(), 0.0, -a.cos());
        let c = Vec3::new(px, 0.21, pz) + d * 1.335;
        k.turned(c.into(), [0.0, -a.to_degrees(), 0.0], |k| {
            k.cube(c.into(), [0.40, 0.25, 0.05], S::EMBER);
            for x in [-0.12f32, 0.0, 0.12] { k.beam([c.x + x, 0.09, c.z - 0.045], [c.x + x, 0.34, c.z - 0.045], 0.022, 0.022, S::BLACK_IRON); }
            k.gut(&[(c + Vec3::new(-0.24, -0.13, -0.03), 0.045), (c + Vec3::new(-0.22, 0.10, -0.03), 0.040), (c + Vec3::new(0.0, 0.19, -0.03), 0.042), (c + Vec3::new(0.22, 0.10, -0.03), 0.040), (c + Vec3::new(0.24, -0.13, -0.03), 0.045)], 6, bone);
        });
    }
    k.part("fire", [px, 0.20, pz - 1.42], |k| { k.lamp([0.0, 0.02, -0.22], [1.0, 0.36, 0.09], 3.6); });
    // ---- the copper
    k.vessel([px, 0.42, pz], &[[0.98, 0.0], [1.20, 0.16], [1.30, 0.48], [1.29, 0.84], [1.33, RIM - 0.42]], 0.05, 20, if black { S::PLATE_DARK } else { S::COPPER }, S::COPPER_PIPE.lit(0.6));
    k.gut(&(0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; (Vec3::new(px + a.sin() * ROUND, RIM + 0.005, pz + a.cos() * ROUND), 0.030) }).collect::<Vec<_>>(), 6, S::STEEL);
    k.ring([px, 0.0, pz], 10, 1.335, |k, _| { k.tube([0.0, RIM - 0.06, 0.0], [0.0, RIM - 0.02, -0.06], 0.018, 5, S::IRON); });
    for (a, b) in [(0.7f32, 0.045f32), (0.95, 0.045)] { k.lathe([px, a, pz], [0.0, 1.0, 0.0], &[[1.30, 0.0], [1.325, 0.010], [1.325, b - 0.010], [1.30, b]], 20, if black { S::IRON } else { S::BRASS }); }
    k.part("water", [px, WATER, pz], |k| { k.lathe([0.0, -0.06, 0.0], [0.0, 1.0, 0.0], &[[1.22, 0.0], [1.255, 0.06]], 20, S::GLASS.dyed(0x7C8478, 0.75).lit(1.5)).draw(F::Top, |t, d| for _ in 0..260 { let (u, v) = (d.int(1, t.w - 2), d.int(1, t.h - 2)); t.lift(u, v, 5.0); if d.chance(0.5) { t.lift(u + 1, v, 3.5); } }); });
    // ---- a gallows over it all, with four wheels
    k.both(|k| {
        k.gut(&[(Vec3::new(3.02, 0.04, 1.62), 0.17), (Vec3::new(3.05, 1.2, 1.68), 0.12), (Vec3::new(3.04, 3.2, 1.72), 0.10), (Vec3::new(3.02, 4.9, 1.66), 0.12), (Vec3::new(2.80, 5.56, 1.62), 0.13)], 8, S::BLACK_IRON);
        k.spine(&[[3.10, 0.6, 1.86], [3.14, 2.4, 1.94], [3.10, 4.6, 1.90]], [0.6, 0.0, 1.0], 0.24, 0.17, bone);
        k.block([3.02, 0.0, 1.66], [0.4, 3.0, 0.4]);
    });
    k.beam([-3.0, 5.62, 1.62], [3.0, 5.62, 1.62], 0.18, 0.20, S::BLACK_IRON);
    for x in [DOWN + 0.10, UP - 0.10] { k.beam([x, 5.66, 1.70], [x, 5.66, -0.52], 0.12, 0.14, S::BLACK_IRON); }
    for (n, x, z) in [("wheel.a", DOWN + WR, FRONT), ("wheel.b", UP - WR, FRONT), ("wheel.c", DOWN - WR, BEHIND), ("wheel.d", UP + WR, BEHIND)] {
        k.part(n, [x, HIGH - WR, z], |k| {
            k.lathe([0.0, 0.0, -0.05], [0.0, 0.0, 1.0], &[[WR, 0.0], [WR - 0.03, 0.03], [WR - 0.03, 0.07], [WR, 0.10]], 14, S::BLACK_IRON);
            for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.tube([a.cos() * 0.17, a.sin() * 0.17, -0.062], [a.cos() * 0.17, a.sin() * 0.17, 0.062], 0.045, 7, S::RUSTED); }
            k.tube([0.0, 0.0, -0.10], [0.0, 0.0, 0.10], 0.045, 7, S::STEEL);
        });
        let near = if x > 0.0 { DOWN + 0.10 } else { UP - 0.10 };
        for q in [-0.085f32, 0.085] { k.beam([x, HIGH - WR, z + q], [near, 5.66, z + q], 0.030, 0.05, S::IRON); }
    }
    // the chains
    let row = |t: &Track| { let n = (t.long() / 0.22) as usize; (0..=n).map(|i| { let p = t.at((t.long() * i as f32 / n as f32).min(t.long() - 1e-3)).0; (p, if i & 1 == 0 { 0.019 } else { 0.012 }) }).collect::<Vec<_>>() };
    k.gut(&row(&line()), 4, S::STEEL);
    k.gut(&row(&old()), 4, S::STEEL);
    // ---- the brushes both lines go up between
    for (i, z) in [FRONT - 0.31, FRONT + 0.31, BEHIND - 0.31, BEHIND + 0.31].into_iter().enumerate() {
        k.part(&format!("brush{i}"), [UP, 2.42, z], |k| {
            k.tube([0.0, -0.12, 0.0], [0.0, 1.66, 0.0], 0.040, 6, S::STEEL);
            k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.23, 0.05], [0.25, 0.78], [0.23, 1.50], [0.10, 1.55]], 10, S::NEST.lit(0.8));
            for q in 0..10 { let a = q as f32 / 10.0 * TAU; let y = 0.16 + 0.135 * q as f32; for y in [y, (y + 0.75) % 1.45 + 0.05] { k.beam([a.cos() * 0.20, y, a.sin() * 0.20], [a.cos() * 0.31, y + 0.03, a.sin() * 0.31], 0.014, 0.014, bone); } }
        });
    }
    for y in [2.28f32, 4.12] { k.beam([UP - 0.02, y, FRONT - 0.40], [UP - 0.02, y, 1.62], 0.09, 0.07, S::IRON); k.beam([UP - 0.02, y, 1.60], [UP - 0.9, y, 1.64], 0.07, 0.07, S::IRON); k.beam([UP - 0.9, y, 1.64], [-3.02, y, 1.68], 0.07, 0.07, S::IRON); }
    // ---- the old washing: whoever it was, it has been round so often that it does not matter
    let cast = |k: &mut Bench, n: usize| { let m = [shell, S::WARNING.lit(0.8), S::SHELL.dyed(0x9A6A4A, 0.7), S::ENAMEL_GREEN, shell, S::SHELL.dyed(0x6B4A3A, 0.8), S::ENAMEL_RED][n % 7]; if n % 5 == 3 { hangs_leg(k, m) } else { hangs_arm(k, m, n) } };
    let round = old();
    for i in 0..OLD {
        let (p, _) = round.at(round.long() * i as f32 / OLD as f32);
        k.part(&format!("old{i}"), p.into(), |k| { clip(k, brass); cast(k, i); });
    }
    // ---- the pegs of the line in front. They are parked where it comes in
    let way = line();
    for i in 0..PEGS { let (p, _) = way.at(0.16 + 0.30 * i as f32); k.part(&format!("peg{i}"), p.into(), |k| { clip(k, brass); k.cube([0.0, -0.115, -0.045], [0.07, 0.09, 0.008], S::STEEL); }); }
    // ---- the drum, on an arm that can let it down into the suds. Forty clean hands
    k.tube([2.86, 0.05, 0.86], [2.86, 2.72, 0.86], 0.065, 8, S::IRON);
    k.stand([2.86, 0.05, 0.86], [0.34, 0.14, 0.34], S::PLATE_DARK);
    let arm = k.part("boom", [2.86, 2.62, 0.86], |k| {
        k.tube([0.0, -0.06, 0.0], [0.0, 0.14, 0.0], 0.095, 8, S::STEEL);
        k.beam([0.0, 0.04, 0.0], [DRUM[0] - 2.86, 0.04, 0.02], 0.08, 0.10, S::IRON);
        k.beam([DRUM[0] - 2.86, 0.04, 0.03], [DRUM[0] - 2.86, 0.0, DRUM[2] - 0.86 + 0.02], 0.08, 0.10, S::IRON);
    });
    k.on(arm, |k| {
        k.part("drum", [DRUM[0] - 2.86, DRUM[1] - 2.62, DRUM[2] - 0.86], |k| {
            k.tube([0.0, 0.0, 0.0], [0.0, 0.0, 0.42], 0.035, 6, S::STEEL);
            for z in [-0.20f32, 0.20] {
                let n = 16;
                for i in 0..n { let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU); k.beam([a.cos() * DR, a.sin() * DR, z], [b.cos() * DR, b.sin() * DR, z], 0.030, 0.030, brass); }
                for i in 0..4 { let a = i as f32 / 4.0 * PI; k.beam([a.cos() * DR, a.sin() * DR, z], [-a.cos() * DR, -a.sin() * DR, z], 0.016, 0.016, S::STEEL); }
            }
            for i in 0..18 { let a = i as f32 / 18.0 * TAU; k.beam([a.cos() * DR, a.sin() * DR, -0.21], [a.cos() * DR, a.sin() * DR, 0.21], 0.010, 0.010, S::STEEL); }
        });
        for i in 0..LOOSE { k.part(&format!("loose{i}"), [DRUM[0] - 2.86, DRUM[1] - 2.62 - DR + 0.10, DRUM[2] - 0.86 - 0.10 + 0.05 * i as f32], |k| { let m = [shell, S::SHELL.dyed(0x9A6A4A, 0.7), shell, S::WARNING, S::SHELL.dyed(0x6B4A3A, 0.8), shell][i]; loose_hand(k, m, false); if i == 0 { k.turned([0.0; 3], [0.0, 0.0, 168.0], |k| k.moved([0.035, -0.135, 0.012], |k| loose_hand(k, S::SHELL.dyed(0x9A6A4A, 0.7), false))); } }); }
    });
    // ---- the tub with the paint, and a brush in it
    let [x, _, z] = TUB;
    k.stand([x, 0.05, z], [0.50, 0.34, 0.50], S::PLATE_DARK);
    k.vessel([x, 0.39, z], &[[0.24, 0.0], [0.31, 0.10], [0.33, 0.52], [0.35, 0.56]], 0.03, 12, S::ENAMEL, S::SHELL);
    k.tube([x, 0.40, z], [x, 0.86, z], 0.30, 12, S::SHELL.lit(1.05));
    for q in 0..5 { let a = 0.8 + q as f32 * 1.3; k.gut(&[(Vec3::new(x + a.cos() * 0.345, 0.945, z + a.sin() * 0.345), 0.020), (Vec3::new(x + a.cos() * 0.348, 0.945 - 0.12 - 0.05 * (q % 3) as f32, z + a.sin() * 0.348), 0.016), (Vec3::new(x + a.cos() * 0.346, 0.945 - 0.20 - 0.09 * (q % 3) as f32, z + a.sin() * 0.346), 0.005)], 5, S::SHELL); }
    k.part("brush.p", [x - 0.16, 0.90, z + 0.18], |k| { k.turned([0.0; 3], [18.0, 0.0, 22.0], |k| { k.tube([0.0, 0.0, 0.0], [0.0, 0.34, 0.0], 0.014, 6, S::HIDE); k.cube([0.0, -0.02, 0.0], [0.075, 0.07, 0.030], S::STEEL); k.cube([0.0, -0.09, 0.0], [0.070, 0.09, 0.026], S::SHELL); }); });
    // ---- what she has to hand: a cloth, a brush for the nails
    k.part("cloth", [px - 0.86, RIM + 0.06, pz - 1.12], |k| { cloth(k, if black { S::HIDE.lit(0.6) } else { S::SHELL.dyed(0xB8B4A0, 0.6) }); });
    // ---- a lamp over the copper
    k.part("lamp", [0.28, 4.10, -0.62], |k| { k.lathe([0.0, 0.10, 0.0], [0.0, -1.0, 0.0], &[[0.04, 0.0], [0.08, 0.06], [0.25, 0.16], [0.26, 0.21]], 12, if black { S::PLATE_DARK } else { S::ENAMEL }); k.lathe([0.0, -0.06, 0.0], [0.0, -1.0, 0.0], &[[0.09, 0.0], [0.11, 0.05], [0.05, 0.11]], 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER.lit(1.1) }); k.lamp([0.0, -0.42, -0.16], if black { [0.50, 0.78, 1.0] } else { [1.0, 0.76, 0.42] }, 5.4); });
    k.pipe(&[[0.28, 4.19, -0.62], [0.28, 5.40, -0.62], [0.40, 5.60, -0.50], [DOWN + 0.10, 5.66, -0.46]], 0.018, 5, S::IRON);
    // ---- the Missus
    missus(k, black, bone, brass);
    k.block([px, 0.0, pz], [2.8, 1.9, 2.8]);
    k.block([x, 0.0, z], [0.7, 1.0, 0.7]);
    k.socket("in", [3.30, HIGH, FRONT], [-1.0, 0.0, 0.0]);
    k.socket("out.0", [-3.30, HIGH, FRONT], [-1.0, 0.0, 0.0]);
    k.socket("out.1", [-3.30, 2.40, 0.90], [-1.0, 0.0, 0.0]);
    k.beam([-3.32, 2.46, 0.90], [-2.6, 2.46, 0.92], 0.05, 0.05, S::IRON);
    k.beam([-2.62, 2.46, 0.92], [-2.98, 2.46, 1.64], 0.05, 0.05, S::IRON);
}
/// A pair of hands, a yoke they hang from, a clean collar, an apron. It is what is not there that one looks at.
fn missus(k: &mut Bench, black: bool, bone: crate::paint::Stuff, brass: crate::paint::Stuff) {
    let linen = if black { S::RUBBER.lit(1.3) } else { S::SHELL.rust(0.03, 4.0).lit(0.97) };
    let cart = k.part("missus", [POT[0], RIM, POT[2]], |k| {
        // (she stands at the rim, looking in; round and round her cart goes on it)
        k.cube([0.0, 0.10, -ROUND], [0.34, 0.09, 0.20], S::IRON);
        for x in [-0.12f32, 0.12] { k.tube([x, 0.045, -ROUND - 0.05], [x, 0.045, -ROUND + 0.05], 0.042, 8, brass); }
        k.spine(&[[0.0, 0.14, -ROUND], [0.0, 0.34, -ROUND - 0.03], [0.0, 0.52, -ROUND]], [0.0, 0.0, -1.0], 0.10, 0.075, bone);
    });
    k.on(cart, |k| {
        let yoke = k.part("yoke", [0.0, 0.54, -ROUND], |k| {
            // collar bones, and nothing they belong to
            k.gut(&[(Vec3::new(-0.25, 0.02, 0.0), 0.040), (Vec3::new(-0.14, 0.055, 0.02), 0.028), (Vec3::new(0.0, 0.045, 0.01), 0.036), (Vec3::new(0.14, 0.055, 0.02), 0.028), (Vec3::new(0.25, 0.02, 0.0), 0.040)], 7, bone);
            // the collar: starched, buttoned, empty
            k.lathe([0.0, 0.085, 0.0], [0.0, 1.0, 0.0], &[[0.100, 0.0], [0.082, 0.05], [0.090, 0.055]], 12, linen);
            for m in [-1.0f32, 1.0] { k.hull([[0.012 * m, 0.03, 0.115], [0.11 * m, 0.04, 0.085], [0.11 * m, 0.04, 0.070], [0.012 * m, 0.03, 0.100], [0.004 * m, 0.125, 0.092], [0.075 * m, 0.125, 0.060], [0.075 * m, 0.125, 0.048], [0.004 * m, 0.125, 0.080]], linen); }
            k.tube([0.0, 0.055, 0.112], [0.0, 0.055, 0.124], 0.012, 6, brass);
            // the bib and the bow, and the skirt of it, that somebody has ironed
            k.hull([[-0.13, -0.32, 0.12], [0.13, -0.32, 0.12], [0.13, -0.32, 0.105], [-0.13, -0.32, 0.105], [-0.11, 0.0, 0.10], [0.11, 0.0, 0.10], [0.11, 0.0, 0.085], [-0.11, 0.0, 0.085]], linen);
            for m in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(0.105 * m, 0.0, 0.095), 0.016), (Vec3::new(0.12 * m, 0.075, 0.03), 0.016), (Vec3::new(0.09 * m, 0.03, -0.08), 0.016), (Vec3::new(-0.05 * m, -0.18, -0.115), 0.016), (Vec3::new(-0.13 * m, -0.315, -0.095), 0.016)], 4, linen); }
            k.lathe([0.0, -0.345, 0.0], [0.0, 1.0, 0.0], &[[0.158, 0.0], [0.150, 0.02], [0.158, 0.045]], 14, linen);
            for m in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(0.0, -0.32, -0.155), 0.020), (Vec3::new(0.09 * m, -0.27, -0.185), 0.030), (Vec3::new(0.13 * m, -0.33, -0.180), 0.026), (Vec3::new(0.0, -0.33, -0.160), 0.014)], 5, linen); k.sheet([0.01 * m, -0.33, -0.165], [0.05 * m, 0.0, -0.01], [0.05 * m, -0.34, -0.03], linen); }
        });
        // (it swings a little behind her when she goes)
        k.on(yoke, |k| { k.part("skirt", [0.0, -0.34, 0.0], |k| {
            let n = 7;
            for i in 0..n {
                let (a, b) = (-1.15 + 2.3 * i as f32 / n as f32, -1.15 + 2.3 * (i + 1) as f32 / n as f32);
                let p = |a: f32, r: f32, y: f32| Vec3::new(a.sin() * r, y, a.cos() * r);
                let r1 = |q: usize| if q % 2 == 0 { 0.255 } else { 0.225 };
                k.quad([p(a, 0.152, 0.0), p(a, r1(i), -0.40), p(b, r1(i + 1), -0.40), p(b, 0.152, 0.0)], None, linen);
            }
        }); });
        k.on(yoke, |k| {
            k.bare = true;
            let size = Size { upper: 0.66, fore: 0.60, heft: 0.078 };
            let a = k.arm("lefty", [-0.27, 0.02, 0.0], [0.0, 180.0, -90.0], size, Look::Clinic, Tool::Hand(0.20));
            let b = k.arm("righty", [0.27, 0.02, 0.0], [0.0, 180.0, 90.0], size, Look::Clinic, Tool::Hand(0.20));
            k.sideways.push(a);
            k.sideways.push(b);
            k.bare = false;
            // (folded before the apron. Measured from her shoulders, whose up is outward)
            k.at_home(a, [0.46, -0.21, -0.27], [0.55, -0.62, -0.30]);
            k.at_home(b, [-0.40, -0.19, -0.31], [-0.55, -0.62, -0.30]);
        });
    });
}
/// A peg on its hook: two jaws of bone and a spring.
fn clip(k: &mut Bench, m: crate::paint::Stuff) {
    k.gut(&[(Vec3::new(0.0, -0.05, 0.0), 0.010), (Vec3::new(0.0, 0.0, 0.0), 0.013), (Vec3::new(0.0, 0.035, 0.02), 0.012), (Vec3::new(0.0, 0.03, 0.045), 0.006)], 5, S::STEEL);
    for z in [-0.018f32, 0.018] { k.cube_r([0.0, -0.10, z], [0.055, 0.13, 0.022], [z * 260.0, 0.0, 0.0], S::BONE); }
    k.tube([-0.036, -0.09, 0.0], [0.036, -0.09, 0.0], 0.017, 6, m);
}
/// An arm that hangs by its wrist; no two have been let go in the same way.
fn hangs_arm(k: &mut Bench, m: crate::paint::Stuff, n: usize) {
    let q = |i: usize| ((n * 7 + i * 5) % 9) as f32 / 9.0 - 0.45;
    k.cube([0.0, -0.055, 0.0], [0.058, 0.085, 0.036], m);
    for f in 0..4 { let x = -0.022 + 0.0147 * f as f32; k.gut(&[(Vec3::new(x, -0.02, 0.0), 0.0085), (Vec3::new(x * 1.2, 0.03, -0.018 + 0.03 * q(f)), 0.008), (Vec3::new(x * 1.3, 0.055, -0.045 + 0.05 * q(f + 1)), 0.005)], 4, m); }
    let e = Vec3::new(0.03 * q(1), -0.31, 0.05 + 0.08 * q(2));
    k.gut(&[(Vec3::new(0.0, -0.10, 0.0), 0.030), (Vec3::new(0.01, -0.17, 0.012), 0.040), (e + Vec3::Y * 0.04, 0.036)], 7, m);
    k.tube((e - Vec3::X * 0.035).into(), (e + Vec3::X * 0.035).into(), 0.037, 7, S::IRON);
    let r = e + Vec3::new(0.05 * q(3), -0.26, -0.05 + 0.10 * q(4));
    k.gut(&[(e - Vec3::Y * 0.035, 0.036), (e.lerp(r, 0.45), 0.044), (r, 0.052)], 7, m);
    k.gut(&[(r, 0.030), (r - Vec3::Y * 0.045, 0.018), (r + Vec3::new(0.02, -0.11, 0.01), 0.005)], 5, S::NEST);
}
fn hangs_leg(k: &mut Bench, m: crate::paint::Stuff) {
    k.gut(&[(Vec3::new(0.0, 0.015, 0.02), 0.026), (Vec3::new(0.0, 0.030, -0.06), 0.034), (Vec3::new(0.0, 0.020, -0.15), 0.022)], 6, S::RUBBER);
    k.gut(&[(Vec3::new(0.0, -0.03, 0.0), 0.034), (Vec3::new(0.0, -0.17, 0.025), 0.052), (Vec3::new(0.0, -0.33, 0.0), 0.042)], 7, m);
    k.tube([-0.045, -0.35, 0.0], [0.045, -0.35, 0.0], 0.043, 7, S::IRON);
    k.gut(&[(Vec3::new(0.0, -0.38, 0.0), 0.044), (Vec3::new(0.01, -0.56, -0.03), 0.060), (Vec3::new(0.02, -0.73, -0.02), 0.068)], 7, m);
    k.gut(&[(Vec3::new(0.02, -0.73, -0.02), 0.036), (Vec3::new(0.02, -0.78, -0.02), 0.020), (Vec3::new(0.03, -0.86, 0.0), 0.005)], 5, S::NEST);
}
/// A hand by itself.
fn loose_hand(k: &mut Bench, m: crate::paint::Stuff, _: bool) {
    k.cube([0.0, 0.0, 0.0], [0.070, 0.095, 0.040], m);
    k.tube([0.0, 0.045, 0.0], [0.0, 0.085, 0.0], 0.026, 6, S::IRON);
    for f in 0..4 { let x = -0.026 + 0.0175 * f as f32; k.gut(&[(Vec3::new(x, -0.045, 0.0), 0.0095), (Vec3::new(x, -0.085, -0.020), 0.009), (Vec3::new(x, -0.100, -0.055), 0.006)], 4, m); }
    k.gut(&[(Vec3::new(0.035, 0.0, 0.0), 0.011), (Vec3::new(0.062, -0.035, -0.012), 0.009), (Vec3::new(0.060, -0.065, -0.030), 0.006)], 4, m);
}
/// A cloth that hangs over something, in folds.
fn cloth(k: &mut Bench, m: crate::paint::Stuff) {
    let p = |i: usize, j: usize| { let (x, y) = (i as f32 / 4.0 - 0.5, j as f32 / 3.0); Vec3::new(x * 0.26 * (1.0 - 0.25 * y), -0.30 * y, 0.030 * ((i * 2 + j) as f32 * 1.7).sin()) };
    for i in 0..4 { for j in 0..3 { k.quad([p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)], None, m); } }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
thread_local! { static ROUNDS: (Track, Track) = (line(), old()); }

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    let s = mix(n.seed as u64 ^ 0x5C11);
    let c = n.clock;
    idle::knows(rig, p, n, [[-1.7, 0.7, -2.5], [1.7, 1.9, 0.0]]);
    // ---- the old washing goes round. Whatever comes out of the water drips and swings; going over a wheel it lifts itself, as if it wanted to be asked something
    ROUNDS.with(|(_, t)| {
        let long = t.long();
        for i in 0..OLD {
            let s0 = long * i as f32 / OLD as f32;
            let at = (s0 + n.run * PACE).rem_euclid(long);
            let (q, d) = t.at(at);
            let b = rig.bone(OLDS[i]);
            p.slide(b, q - t.at(s0).0);
            let top = soft((q.y - (HIGH - 0.5)) / 0.4);
            p.turn(b, Vec3::Z, d.x * -10.0 * top + stir(c * 0.5, s ^ i as u64) * (3.0 + 9.0 * top));
            p.turn(b, Vec3::X, stir(c * 0.6, s ^ (40 + i as u64)) * (3.0 + 6.0 * top));
            p.turn(b, Vec3::Y, 50.0 * (crate::dice::at(i as i32, 5, s) - 0.5) + stir(c * 0.21, s ^ (80 + i as u64)) * 40.0 * top);
        }
    });
    let wheel = (n.run * PACE / WR).to_degrees().rem_euclid(360.0);
    for (w, d) in [("wheel.a", 0.0f32), ("wheel.b", 0.0), ("wheel.c", 1.0), ("wheel.d", 1.0)] { p.turn(rig.bone(w), Vec3::Z, wheel * d); }
    for (i, w) in BRUSHES.into_iter().enumerate() { p.turn(rig.bone(w), Vec3::Y, (n.run * 150.0 * if i % 2 == 0 { 1.0 } else { -1.0 }).rem_euclid(360.0) * (i > 1) as u8 as f32); }
    p.slide(rig.bone("water"), Vec3::Y * 0.008 * stir(c * 0.9, s ^ 3));
    p.lamp[FIRE] *= 0.72 + 0.22 * stir(c * 5.0, s ^ 4) + 0.12 * stir(c * 1.3, s ^ 5);
    // ---- the drum turns; what is in it climbs up with it, and falls
    let u = n.run * 0.42;
    p.turn(rig.bone("drum"), Vec3::Z, (u * 360.0).rem_euclid(360.0));
    for i in 0..LOOSE {
        let v = (u * 1.0 + i as f32 * 0.171 + 0.03 * stir(c * 0.4, s ^ (100 + i as u64))).rem_euclid(1.0);
        let r = DR - 0.085;
        let (at, a) = if v < 0.62 { let a = -PI * 0.5 + v / 0.62 * 2.35; (Vec3::new(a.cos() * r, a.sin() * r, 0.0), a) } else {
            // (over the top of it, and down in a bow)
            let w = (v - 0.62) / 0.38;
            let a = -PI * 0.5 + 2.35;
            let from = Vec3::new(a.cos() * r, a.sin() * r, 0.0);
            (from + Vec3::new(-0.42 * w, 0.42 * w - 1.10 * w * w, 0.0) * 0.93 + Vec3::new(0.0, 0.0, 0.0), a + w * 3.9)
        };
        let b = rig.bone(LOOSES[i]);
        p.slide(b, at + Vec3::Y * r);
        p.turn(b, Vec3::Z, a.to_degrees() + 90.0);
        p.turn(b, Vec3::Y, 60.0 * stir(c * 0.3 + i as f32, s ^ 7));
    }
    // ---- the front line stands; its pegs swing
    for i in 0..PEGS { p.turn(rig.bone(PEGNAMES[i]), Vec3::Z, stir(c * 0.8, s ^ (120 + i as u64)) * 6.0); }
    p.turn(rig.bone("skirt"), Vec3::X, 2.0 * stir(c * 0.5, s ^ 8));
    p.turn(rig.bone("lamp"), Vec3::X, 2.0 * stir(c * 0.3, s ^ 9));
    // ---- and she: there is always something to do. Somebody comes: she stops, dries her hands, and holds one of them out
    idle::acts(rig, spec, p, n, "scullery", 11.0, &|s, i| act(rig, s, i));
    idle::notices(rig, spec, p, n, "scullery", &|s| notice(rig, s));
}
const OLDS: [&str; OLD] = ["old0", "old1", "old2", "old3", "old4", "old5", "old6", "old7", "old8", "old9", "old10", "old11", "old12"];
const BRUSHES: [&str; 4] = ["brush0", "brush1", "brush2", "brush3"];
const LOOSES: [&str; LOOSE] = ["loose0", "loose1", "loose2", "loose3", "loose4", "loose5"];
const PEGNAMES: [&str; PEGS] = ["peg0", "peg1", "peg2", "peg3"];
const FIRE: usize = 0;

/// Her two hands and her cart, in a score.
struct Missus<'a> {
    rig: &'a Rig,
    h: [Hand; 2],
    cart: Id,
    /// where the cart is on the rim, in degrees: 0 in front, 90 at the right of whoever looks on
    deg: f32,
}
impl Missus<'_> {
    fn of<'a>(rig: &'a Rig, s: &Score) -> Missus<'a> {
        Missus { rig, h: [s.hand(rig.arm("lefty")), s.hand(rig.arm("righty"))], cart: rig.bone("missus"), deg: 0.0 }
    }
    /// She goes round the rim.
    fn goes(&mut self, s: &mut Score, t: f32, secs: f32, deg: f32, e: Ease) -> f32 {
        let far = (deg - self.deg).abs();
        self.deg = deg;
        let q = s.go(self.cart, Dof::RY, t, secs, deg, e);
        let k = self.rig.bone("skirt");
        s.go(k, Dof::RX, t, secs * 0.3, (far * 0.25).min(12.0), Ease::Soft);
        s.go(k, Dof::RX, t + secs * 0.7, secs * 0.6, 0.0, Ease::Soft);
        if far > 12.0 { s.hum(t, secs, "arm.on.mill.cart", Spot::On(self.cart, Vec3::new(0.0, 0.1, -ROUND)), 0.25, 1.1); }
        q
    }
    /// How a hand has to be turned so that whatever runs along `along` (in the room) lies across its palm, when it comes there along `way` with the cart at `deg`.
    fn roll(&self, i: usize, tip: Vec3, way: Vec3, along: Vec3) -> f32 {
        let q = Quat::from_rotation_y(-self.deg.to_radians());
        let o = Vec3::new(POT[0], 0.0, POT[2]);
        crate::phrases::across_palm(self.rig, self.h[i].arm, q * (tip - o) + o, q * way, q * along, Vec3::Y)
    }
    /// A hand takes hold of a limb, so far along it from its root; it comes from `from` (in the room), and stays there wherever the limb goes.
    #[allow(clippy::too_many_arguments)]
    fn holds(&mut self, s: &mut Score, i: usize, thing: u8, far: f32, lies: &Lies, from: Vec3, secs: f32, shut: f32) -> f32 {
        let way = -from.normalize();
        let p = Spot::Thing(thing, Vec3::new(0.0, -far, 0.0));
        let tip = lies.at + lies.turn * Vec3::new(0.0, -far, 0.0);
        let r = self.roll(i, tip, way, lies.turn * Vec3::Y);
        let h = &mut self.h[i];
        s.point(h, Way::Dir(way), secs * 0.6);
        s.roll(h, r, secs * 0.6, Ease::Soft);
        s.open(h, 0.75, secs * 0.4, Ease::Soft);
        let off = lies.turn.inverse() * (from.normalize() * 0.12);
        s.to(h, p.off(off.into()), secs * 0.75, Ease::Soft);
        s.to(h, p, secs * 0.25, Ease::Soft);
        s.open(h, shut, 0.16, Ease::Soft);
        s.wait(h, 0.14);
        h.t
    }
    fn lets(&mut self, s: &mut Score, i: usize, from: Vec3) {
        let h = &mut self.h[i];
        s.open(h, 0.75, 0.16, Ease::Out);
        s.wait(h, 0.12);
        let _ = from;
    }
}
/// A place before her, in her own directions: to her side, at such a height over the floor, so far over the water.
fn there(cart: Id, x: f32, y: f32, z: f32) -> Spot {
    Spot::On(cart, Vec3::new(x, y - RIM, -ROUND + z))
}
/// How a limb lies in the room: where its root is, and how it is turned (it runs down its own y from there).
#[derive(Clone, Copy, Debug)]
struct Lies {
    at: Vec3,
    turn: Quat,
}
impl Lies {
    /// By its middle, and which way its far end points.
    fn mid(c: Vec3, to: Vec3, long: f32) -> Lies {
        let d = to.normalize_or(Vec3::X);
        Lies { at: c - d * long * 0.5, turn: Quat::from_rotation_arc(Vec3::NEG_Y, d) }
    }
}

/// What she does when there is nothing to do.
fn act(rig: &Rig, s: &mut Score, i: u64) {
    let mut w = Missus::of(rig, s);
    let deg = [34.0f32, -30.0, 52.0, -8.0, 18.0, -44.0][(i % 6) as usize];
    // (the cart is where the last act has left it: it stands where the hand of a clock would have put it, and goes on from there)
    let was = [34.0f32, -30.0, 52.0, -8.0, 18.0, -44.0][((i + 5) % 6) as usize];
    s.set(w.cart, Dof::RY, was);
    w.deg = was;
    let what = s.dice.below(6);
    let t = w.goes(s, s.dice.clone().range(0.2, 0.9), 1.8, deg, Ease::Soft);
    let cloth = rig.bone("cloth");
    for h in &mut w.h { h.t = t - 0.6; }
    let m = Hands::new(0.0, 0.0, 0.9);
    match what {
        0 => {
            // a cloth is wrung out, that was dry
            let mid = there(w.cart, 0.0, 1.62, 0.34);
            let (a, b) = (rig.arms[w.h[0].arm].tool, rig.arms[w.h[1].arm].tool);
            for (h, x) in w.h.iter_mut().zip([-1.0f32, 1.0]) { s.point(h, Way::With(rig.bone("missus"), Vec3::new(-x * 0.92, -0.15, 0.35).normalize()), 0.5); s.to(h, mid.off([x * 0.10, 0.0, 0.0]), 1.0, Ease::Soft); s.open(h, 0.10, 0.2, Ease::Soft); }
            s.rides(rig, cloth, t - 0.5, 0.9, Spot::on(a, [0.0, -0.20, 0.0]), Quat::from_rotation_z(-1.45), Ease::Soft, [0.0, 0.1, 0.0]);
            let _ = b;
            for _ in 0..3 { for (h, x) in w.h.iter_mut().zip([-1.0f32, 1.0]) { s.roll(h, 70.0 * x, 0.6, Ease::Soft); h.t += 0.75; s.roll(h, -30.0 * x, 0.5, Ease::Soft); h.t += 0.6; } }
            let e = w.h[0].t;
            s.returns(rig, cloth, e, 0.8, Ease::Soft, [0.0, 0.1, 0.0]);
        }
        1 => {
            // one dries the other, and is dried by it
            for k in 0..2usize {
                let o = 1 - k;
                let x = [-1.0f32, 1.0][k];
                let at = there(w.cart, -x * 0.06, 1.60, 0.36);
                s.point(&w.h[k], Way::With(w.cart, Vec3::new(0.0, 0.1, 1.0)), 0.4);
                s.to(&mut w.h[k], at, 0.9, Ease::Soft);
                s.open(&w.h[k], 0.6, 0.3, Ease::Soft);
                w.h[o].t = w.h[k].t - 0.4;
                s.point(&w.h[o], Way::With(w.cart, Vec3::new(x * 0.9, -0.3, 0.1).normalize()), 0.4);
                for q in 0..3 { let y = if q % 2 == 0 { 0.05 } else { -0.07 }; s.to(&mut w.h[o], at.off([-x * 0.05, y, -0.05]), 0.42, Ease::Soft); }
                w.h[k].t = w.h[o].t;
            }
        }
        2 => {
            // the water is tried with one finger; it is as it should be
            let k = s.dice.below(2);
            let x = [-1.0f32, 1.0][k];
            s.point(&w.h[k], Way::With(w.cart, Vec3::new(0.0, -1.0, 0.35).normalize()), 0.5);
            s.open(&w.h[k], 0.45, 0.4, Ease::Soft);
            s.to(&mut w.h[k], there(w.cart, x * 0.12, WATER + 0.12, 0.52), 1.1, Ease::Stalk);
            s.to(&mut w.h[k], there(w.cart, x * 0.12, WATER - 0.03, 0.52), 0.4, Ease::Soft);
            for q in 0..3 { s.to(&mut w.h[k], there(w.cart, x * 0.12 + 0.05 * (q as f32 * 2.1).cos(), WATER - 0.03, 0.52 + 0.05 * (q as f32 * 2.1).sin()), 0.35, Ease::Soft); }
            s.to(&mut w.h[k], there(w.cart, x * 0.16, WATER + 0.34, 0.42), 0.35, Ease::Snap);
            for _ in 0..3 { s.roll(&w.h[k], 25.0, 0.10, Ease::Hit); w.h[k].t += 0.12; s.roll(&w.h[k], -25.0, 0.10, Ease::Hit); w.h[k].t += 0.12; }
        }
        3 => {
            // a crease in the apron; and another
            for q in 0..3 { let k = q % 2; let x = [-1.0f32, 1.0][k]; let t = w.h[0].t.max(w.h[1].t) - 0.3; w.h[k].t = w.h[k].t.max(t); s.point(&w.h[k], Way::With(w.cart, Vec3::new(-x * 0.2, -0.9, -0.35).normalize()), 0.4); s.open(&w.h[k], 0.6, 0.3, Ease::Soft); s.to(&mut w.h[k], there(w.cart, x * 0.07, 1.62, 0.17), 0.6, Ease::Soft); s.to(&mut w.h[k], there(w.cart, x * 0.10, 1.36, 0.24), 0.6, Ease::Soft); }
        }
        4 => {
            // she counts something on her fingers, and comes to another number; and does it again
            let at = there(w.cart, 0.02, 1.72, 0.36);
            s.point(&w.h[0], Way::With(w.cart, Vec3::new(0.3, 0.6, 0.7).normalize()), 0.5);
            s.open(&w.h[0], 0.95, 0.4, Ease::Soft);
            s.to(&mut w.h[0], at, 0.9, Ease::Soft);
            w.h[1].t = w.h[0].t;
            s.open(&w.h[1], 0.35, 0.3, Ease::Soft);
            s.point(&w.h[1], Way::With(w.cart, Vec3::new(-0.8, 0.0, 0.5).normalize()), 0.4);
            for q in 0..7 { let f = q % 5; s.to(&mut w.h[1], at.off([0.10, -0.05 + 0.025 * f as f32, -0.02]), 0.28, Ease::Soft); s.to(&mut w.h[1], at.off([0.04, -0.05 + 0.025 * f as f32, -0.01]), 0.12, Ease::Hit); w.h[1].t += if q == 4 { 0.7 } else { 0.10 }; }
            w.h[0].t = w.h[1].t;
        }
        _ => {
            // fingers on the rim: a tune, or impatience
            for (k, x) in [-1.0f32, 1.0].into_iter().enumerate() { s.point(&w.h[k], Way::With(w.cart, Vec3::new(0.0, -0.8, 0.6).normalize()), 0.4); s.to(&mut w.h[k], there(w.cart, x * 0.24, RIM + 0.06, 0.10), 0.9, Ease::Soft); for _ in 0..5 { s.open(&w.h[k], 0.2, 0.10, Ease::Hit); w.h[k].t += 0.16 + 0.05 * k as f32; s.open(&w.h[k], 0.6, 0.14, Ease::Soft); w.h[k].t += 0.22; } }
        }
    }
    let _ = m;
    for h in &mut w.h { s.home(h, 0.9); }
    s.end(11.0);
}
/// Somebody is there. Both hands stop. They are dried; the one is laid on the apron, where one would lay it; the other is held out, palm up.
fn notice(rig: &Rig, s: &mut Score) {
    let mut w = Missus::of(rig, s);
    let (you, near) = (Spot::On(rig.bone("you"), Vec3::ZERO), Spot::On(rig.bone("you.near"), Vec3::ZERO));
    let _ = you;
    // (she comes to the front of it, whichever side she was)
    w.goes(s, 0.35, 0.9, 0.0, Ease::Soft);
    let (l, r) = (0usize, 1usize);
    for h in &mut w.h { h.t = 0.25; }
    for (k, x) in [(l, -1.0f32), (r, 1.0)] { s.point(&w.h[k], Way::With(w.cart, Vec3::new(-x * 0.3, -0.9, -0.2).normalize()), 0.3); s.to(&mut w.h[k], there(w.cart, x * 0.08, 1.60, 0.20), 0.45, Ease::Soft); s.to(&mut w.h[k], there(w.cart, x * 0.12, 1.38, 0.26), 0.35, Ease::Soft); }
    s.point(&w.h[l], Way::With(w.cart, Vec3::new(0.85, 0.35, 0.1).normalize()), 0.5);
    s.to(&mut w.h[l], there(w.cart, -0.03, 1.84, 0.17), 0.6, Ease::Soft);
    // out over her own shoulder, and past the apron: towards whoever it is (from wherever she has got to on her way round)
    let out = |x: f32, y: f32, z: f32| Spot::On(w.cart, Vec3::new(x - POT[0], y - RIM, z - POT[2]));
    let (far, less) = (out(0.62, 1.62, -1.98), out(0.60, 1.56, -1.90));
    s.point(&w.h[r], Way::To(near), 0.5);
    s.open(&w.h[r], 0.85, 0.4, Ease::Soft);
    s.roll(&w.h[r], 0.0, 0.4, Ease::Soft);
    s.over(&mut w.h[r], far, 0.9, Ease::Soft, [0.25, 0.0, 0.0]);
    s.point(&w.h[r], Way::dir([0.0, 0.12, -1.0]), 0.4);
    s.wait(&mut w.h[r], 1.6);
    // come. Come
    for _ in 0..2 { s.open(&w.h[r], 0.30, 0.35, Ease::Soft); w.h[r].t += 0.42; s.open(&w.h[r], 0.90, 0.35, Ease::Soft); w.h[r].t += 0.50; }
    s.wait(&mut w.h[r], 2.5);
    s.to(&mut w.h[r], less, 1.6, Ease::Soft);
    s.wait(&mut w.h[r], 1.5);
    s.to(&mut w.h[r], far, 1.2, Ease::Soft);
    s.wait(&mut w.h[r], 2.0);
    s.end(w.h[r].t);
}

// ------------------------------------------------------------------------------------------------ what it does with what comes

struct Play<'a> {
    rig: &'a Rig,
    j: &'a Job,
    s: Score,
    w: Missus<'a>,
    m: Hands,
    line: Track,
    pegs: [Id; PEGS],
    /// how far along the line each peg is
    on: [f32; PEGS],
    cloth: Id,
}
/// Stops on the line, in metres from where it comes in.
struct Stops {
    /// where she takes something off it, and where she puts it back
    take: f32,
    give: f32,
}
impl Play<'_> {
    fn stops(&self) -> Stops {
        Stops { take: self.line.near(Vec3::new(DOWN, 2.50, FRONT)).0, give: self.line.near(Vec3::new(UP, 2.36, FRONT)).0 }
    }
    fn say(&mut self, t: f32, who: Voice, about: &'static str) {
        if who != Voice::Victim || self.awake() { self.s.say(t, who, about); }
    }
    fn awake(&self) -> bool {
        self.j.awake && self.j.has & (Part::Head.bit() | Part::Torso.bit()) == Part::Head.bit() | Part::Torso.bit()
    }
    /// A peg goes along its line to so many metres, and the wheels turn with it.
    fn runs(&mut self, i: usize, t: f32, secs: f32, to: f32, e: Ease) -> f32 {
        let from = self.on[i];
        let n = (((to - from).abs() / 0.22) as usize).clamp(2, 48);
        let rest = self.line.at(0.16 + 0.30 * i as f32).0;
        for k in 0..n {
            let (u, dt) = (e.at((k + 1) as f32 / n as f32), secs / n as f32);
            let q = self.line.at(from + (to - from) * u).0 - rest;
            self.s.go(self.pegs[i], Dof::X, t + dt * k as f32, dt, q.x, Ease::Line);
            self.s.go(self.pegs[i], Dof::Y, t + dt * k as f32, dt, q.y, Ease::Line);
        }
        if i == 0 { for w in ["wheel.a", "wheel.b"] { let b = self.rig.bone(w); let was = self.s.now(b, Dof::RZ, t); self.s.go(b, Dof::RZ, t, secs, was + ((to - from) / WR).to_degrees(), e); } }
        self.s.hum(t, secs, "arm.on.mill.chainrun", Spot::On(self.pegs[i], Vec3::ZERO), 0.30, 1.0);
        self.on[i] = to;
        t + secs
    }
    /// It swings after a jerk, less and less.
    fn swings(&mut self, i: usize, t: f32, deg: f32) {
        let d = deg * self.s.dice.sign();
        let mut q = t;
        for v in [1.0f32, -0.66, 0.40, -0.20, 0.0] { q = self.s.go(self.pegs[i], Dof::RZ, q, 0.55, d * v, Ease::Soft); }
    }
    fn drips(&mut self, t: f32, secs: f32, at: Spot, much: f32) {
        self.s.fx(t, secs, Fx::Water, at, [0.0, -1.0, 0.0], much);
    }
    fn steams(&mut self, t: f32, secs: f32, much: f32) {
        let x = POT[0] + self.s.dice.range(-0.6, 0.6);
        self.s.fx(t, secs, Fx::Steam, Spot::at([x, WATER + 0.05, POT[2] + 0.2]), [0.0, 1.0, 0.0], much);
    }
    /// The brushes run, and throw off what they take.
    fn brushes(&mut self, t: f32, secs: f32) {
        for (i, b) in ["brush0", "brush1"].into_iter().enumerate() { let b = self.rig.bone(b); let d = if i == 0 { 1.0 } else { -1.0 }; self.s.spin(b, Vec3::Y, t, 0.6, 2.6 * d); self.s.spin(b, Vec3::Y, t + secs, 1.2, 0.0); }
        self.s.hum(t, secs + 0.6, "arm.on.mill.brush", Spot::at([UP, 3.2, FRONT]), 0.45, 1.0);
    }
    /// The last of it: the peg goes up through the brushes and away, or next door.
    fn away(mut self, i: usize, t: f32, thing: Option<(u8, f32)>) -> Score {
        let end = self.line.long() - 0.02;
        let secs = 4.6;
        self.brushes(t - 0.3, 2.4);
        self.s.fx(t + 0.4, 1.9, Fx::Water, Spot::at([UP - 0.15, 3.1, FRONT]), [-1.0, 0.1, -0.4], 1.0);
        self.s.fx(t + 0.6, 1.7, Fx::Water, Spot::at([UP + 0.15, 3.5, FRONT]), [0.6, 0.2, -1.0], 0.6);
        let e = self.runs(i, t, secs, end, Ease::Oil);
        self.swings(i, t + 2.9, 14.0);
        // (whoever has hands dries them)
        for h in &mut self.w.h { h.t = h.t.max(t + 0.2); self.s.home(h, 1.0); }
        let q = self.w.h[0].t;
        for (k, x) in [-1.0f32, 1.0].into_iter().enumerate() { let at = there(self.w.cart, x * 0.08, 1.60, 0.20); let lo = there(self.w.cart, x * 0.12, 1.36, 0.26); let h = &mut self.w.h[k]; h.t = q; self.s.point(h, Way::With(self.w.cart, Vec3::new(-x * 0.3, -0.9, -0.2).normalize()), 0.3); for _ in 0..2 { self.s.to(h, at, 0.35, Ease::Soft); self.s.to(h, lo, 0.35, Ease::Soft); } self.s.home(h, 0.8); }
        let back = self.w.deg;
        if back != 0.0 { self.w.goes(&mut self.s, t + 2.4, 1.8, 0.0, Ease::Soft); }
        self.s.sound(e - 0.4, "arm.mill.clip", Spot::On(self.pegs[i], Vec3::ZERO), 0.7, 1.0);
        if let Some((n, long)) = thing {
            // (it is out at the end of the line; whatever the peg does now, it does alone)
            let p = self.line.at(end).0;
            let _ = long;
            self.s.lay(n, e, 0.01, Spot::At(p - Vec3::Y * (long + 0.10)), Quat::from_rotation_z(PI), Ease::Line, [0.0; 3]);
        }
        self.s.deed(e, Deed::Pass(self.j.kind));
        // ---- the peg comes round again, where nobody sees it
        self.s.shown(self.pegs[i], e + 0.03, 0.02, false);
        for d in [Dof::X, Dof::Y] { self.s.go(self.pegs[i], d, e + 0.08, 0.02, 0.0, Ease::Line); }
        self.s.shown(self.pegs[i], e + 0.12, 0.05, true);
        self.s.long = (e + 0.60).max(self.s.long.min(e + 0.9));
        self.s.done()
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let line = line();
    let pegs = PEGNAMES.map(|n| rig.bone(n));
    let w = Missus::of(rig, &s);
    let worn = s.dice.range(0.0, 0.4);
    // (she is the same to everybody, whoever is at the lever: only quicker or slower)
    let m = Hands::new(0.0, worn, 1.15 - 0.30 * j.cruel);
    for q in pegs.iter().chain([&rig.bone("wheel.a"), &rig.bone("wheel.b"), &rig.bone("cloth"), &rig.bone("missus"), &rig.bone("skirt"), &rig.bone("boom"), &rig.bone("brush.p")]) { s.mine(*q); }
    let mut p = Play { rig, j, s, w, m, line, pegs, on: [0.02; PEGS], cloth: rig.bone("cloth") };
    let rest = |i: usize| p.line.at(0.16 + 0.30 * i as f32).0;
    let at0 = p.line.at(0.02).0;
    for (i, q) in pegs.into_iter().enumerate() { let r = rest(i); p.s.set(q, Dof::X, at0.x - r.x); p.s.set(q, Dof::Y, at0.y - r.y); if i > 0 { p.s.shown(q, 0.0, 0.0, false); } }
    if j.has & Part::Torso.bit() != 0 { return somebody(p); }
    let limbs: Vec<Part> = Part::ALL.into_iter().filter(|q| j.has & q.bit() != 0).collect();
    if limbs.is_empty() { p.s.end(2.0); return p.s.done(); }
    limb(p, limbs)
}
/// How long a limb is, from its root to where it is pegged (wrist, ankle), for somebody so tall. A head is pegged by the neck.
fn long(p: Part, tall: f32) -> f32 {
    let k = tall / 1.65;
    if p.arm() { 0.459 * k } else if p == Part::Head { 0.0 } else { 0.654 * k }
}

/// A limb. She takes it off the peg with both hands and goes over it with her fingers, as one reads; and then it is washed, or boiled, or made fit for the window, or white.
fn limb(mut p: Play, limbs: Vec<Part>) -> Score {
    let (m, rig) = (p.m, p.rig);
    let stops = p.stops();
    let k = p.j.tall / 1.65;
    let lens: Vec<f32> = limbs.iter().map(|q| long(*q, p.j.tall)).collect();
    let hung = |i: usize, l: f32, p: &Play| (Spot::On(p.pegs[i], Vec3::new(0.0, -(l + 0.10), 0.0)), Quat::from_rotation_z(PI));
    // ---- all of them on their pegs, one behind the other; the others go through by themselves
    let mut things = vec![];
    for (i, q) in limbs.iter().enumerate().take(PEGS) { let (at, turn) = hung(i, lens[i], &p); let t = p.s.limb(*q, at, turn); things.push(t); if i > 0 { p.s.size(t, 0.0, 0.01, 0.001, Ease::Line); } }
    let (one, l) = (things[0], lens[0]);
    // ---- it comes in at the top, over the wheel, and down to her
    let side = -50.0;
    p.w.goes(&mut p.s, 0.3, 1.8, side, Ease::Soft);
    let t = p.runs(0, 0.2, 3.4 / m.tempo.max(0.5), stops.take, Ease::Oil);
    p.swings(0, t - 0.2, 9.0);
    p.s.sound(t, "arm.mill.carrier_stop", Spot::On(p.pegs[0], Vec3::ZERO), 0.3, 1.4);
    // where it hangs just now
    let peg = p.line.at(stops.take).0;
    let hangs = Lies { at: peg - Vec3::Y * (l + 0.10), turn: Quat::from_rotation_z(PI) };
    let out = |deg: f32| { let a = deg.to_radians(); Vec3::new(-a.sin(), 0.0, -a.cos()) };
    let q = Quat::from_rotation_y(side.to_radians());
    // ---- both hands: one under the wrist, one at the thick end, and it is hers
    p.w.h[0].t = t - 0.7;
    p.w.h[1].t = t - 0.4;
    let a = p.w.holds(&mut p.s, 0, one, l * 0.90, &hangs, out(side) + q * Vec3::new(-0.6, 0.0, 0.0), m.secsish(0.9), 0.12);
    let b = p.w.holds(&mut p.s, 1, one, l * 0.16, &hangs, out(side) + q * Vec3::new(0.6, 0.0, 0.0), m.secsish(0.9), 0.12);
    let t = a.max(b) + 0.1;
    p.s.sound(t, "arm.mill.peg", Spot::On(p.pegs[0], Vec3::ZERO), 0.5, 1.0);
    // laid across, before her, over the water
    let along = q * Vec3::NEG_X;
    let before = |y: f32, z: f32, deg: f32| { let a = Quat::from_rotation_y(deg.to_radians()); Vec3::new(POT[0], y, POT[2]) + a * Vec3::new(0.0, 0.0, -ROUND + z) };
    let lap = Lies::mid(before(1.62, 0.50, side), along + Vec3::Y * 0.12, l);
    p.s.lay(one, t, m.secsish(1.0), Spot::At(lap.at), lap.turn, Ease::Soft, [0.0, -0.10, 0.0]);
    for h in &mut p.w.h { h.t = t + m.secsish(1.0); }
    p.say(t + 0.4, Voice::Staff, "missus");
    // ---- she reads it: from the shoulder down to the fingers, and back to where there is something
    let t = p.w.h[0].t;
    p.w.h[1].t = t;
    let from = q * Vec3::new(0.1, 0.9, -0.5);
    let stops_ = p.s.dice.int(2, 3);
    for i in 0..stops_ { let far = l * (0.30 + 0.28 * i as f32); p.w.holds(&mut p.s, 1, one, far, &lap, from, m.secsish(0.55), 0.35); let w = 0.12 + 0.25 * p.s.dice.f(); p.s.wait(&mut p.w.h[1], w); }
    // (it is taken hold of: a hand that has nobody shuts on hers, and is patted until it opens)
    let shuts = limbs[0].arm() && p.s.dice.chance(0.45);
    if shuts {
        p.w.holds(&mut p.s, 1, one, l * 1.12, &lap, from, m.secsish(0.5), 0.30);
        p.say(p.w.h[1].t + 0.3, Voice::Staff, "shut");
        p.s.wait(&mut p.w.h[1], 0.9);
        for _ in 0..3 { let h = &mut p.w.h[1]; p.s.open(h, 0.55, 0.12, Ease::Soft); h.t += 0.16; p.s.open(h, 0.30, 0.12, Ease::Hit); p.s.sound(h.t + 0.1, "arm.mill.tap", Spot::Thing(one, Vec3::new(0.0, -l * 1.1, 0.0)), 0.2, 1.1); h.t += 0.22; }
        p.s.wait(&mut p.w.h[1], 0.4);
    }
    p.w.holds(&mut p.s, 1, one, l * 0.14, &lap, q * Vec3::new(0.5, 0.75, -0.4), m.secsish(0.5), 0.12);
    let t = p.w.h[1].t;
    let done = match p.j.option { 1 => boils(&mut p, one, l, &lap, t, side), 2 => glosses(&mut p, one, l, &lap, t, side), 3 => paints(&mut p, one, l, &lap, t, side), _ => washes(&mut p, one, l, &lap, t, side) };
    // ---- the others have gone through under water meanwhile, each on its peg
    for i in 1..things.len() {
        let t0 = t + 0.6 + 1.5 * i as f32;
        p.s.shown(p.pegs[i], t0, 0.02, true);
        p.s.size(things[i], t0, 0.02, 1.0, Ease::Line);
        let e = p.runs(i, t0, 9.0, stops.give - 0.05, Ease::Line);
        let e = p.runs(i, e, 4.2, p.line.long() - 0.02, Ease::Oil);
        let at = p.line.at(p.line.long() - 0.02).0;
        p.s.lay(things[i], e, 0.01, Spot::At(at - Vec3::Y * (lens[i] + 0.10)), Quat::from_rotation_z(PI), Ease::Line, [0.0; 3]);
        p.s.size(things[i], e + 0.02, 0.02, 0.001, Ease::Line);
        p.s.deed(e, Deed::Out(things[i], p.j.kind));
        p.s.shown(p.pegs[i], e + 0.03, 0.02, false);
        for d in [Dof::X, Dof::Y] { p.s.go(p.pegs[i], d, e + 0.08, 0.02, 0.0, Ease::Line); }
        p.s.shown(p.pegs[i], e + 0.12, 0.05, true);
    }
    // ---- round to the other side with it, and up on the line again, by the wrist
    let (t, lies) = done;
    let give = 46.0;
    let peg = p.line.at(stops.give).0;
    // (the empty peg has gone on ahead of her)
    p.runs(0, t - 5.5, 5.0, stops.give, Ease::Oil);
    let up = Lies { at: peg - Vec3::Y * (l + 0.10), turn: Quat::from_rotation_z(PI) };
    let long_ = m.secsish(2.0);
    let _ = lies;
    let t1 = p.w.goes(&mut p.s, t, long_, give, Ease::Soft);
    let g = Quat::from_rotation_y(give.to_radians());
    let near = Lies::mid(before(1.86, 0.42, give), g * Vec3::NEG_X + Vec3::Y * 0.2, l);
    p.s.lay(one, t, long_, Spot::At(near.at), near.turn, Ease::Soft, [0.0, 0.10, -0.28]);
    for (i, x) in [(0usize, -0.4f32), (1, 0.5)] { p.w.h[i].t = p.w.h[i].t.max(t); let r = p.w.roll(i, near.at + near.turn * Vec3::new(0.0, -l * 0.5, 0.0), -(g * Vec3::new(x, 0.7, -0.6)).normalize(), near.turn * Vec3::Y); p.s.point(&p.w.h[i], Way::Dir(-(g * Vec3::new(x, 0.7, -0.6)).normalize()), long_); p.s.roll(&p.w.h[i], r, long_, Ease::Soft); }
    p.s.lay(one, t1 + 0.1, m.secsish(1.1), Spot::At(up.at), up.turn, Ease::Soft, [0.0, 0.0, -0.18]);
    let t2 = t1 + 0.1 + m.secsish(1.1);
    for (i, x) in [(0usize, -0.6f32), (1, 0.6)] { p.w.h[i].t = p.w.h[i].t.max(t1 + 0.1); let d = (out(give) + g * Vec3::new(x, 0.0, 0.0)).normalize(); let r = p.w.roll(i, up.at - Vec3::Y * 0.0, -d, Vec3::Y); p.s.point(&p.w.h[i], Way::Dir(-d), m.secsish(1.0)); p.s.roll(&p.w.h[i], r, m.secsish(1.0), Ease::Soft); p.w.h[i].t = t2; }
    p.s.lay(one, t2, 0.05, Spot::On(p.pegs[0], Vec3::new(0.0, -(l + 0.10), 0.0)), Quat::from_rotation_z(PI), Ease::Line, [0.0; 3]);
    p.s.sound(t2, "arm.mill.peg", Spot::On(p.pegs[0], Vec3::ZERO), 0.6, 1.1);
    // the ticket is turned so that one can read it
    let tag = Spot::on(p.pegs[0], [0.02, -0.12, -0.10]);
    p.w.lets(&mut p.s, 1, Vec3::ZERO);
    p.s.point(&p.w.h[1], Way::To(Spot::on(p.pegs[0], [0.0, -0.12, 0.0])), 0.3);
    p.s.open(&p.w.h[1], 0.15, 0.3, Ease::Soft);
    p.s.to(&mut p.w.h[1], tag, m.secsish(0.6), Ease::Soft);
    if p.s.dice.chance(0.3) { p.say(p.w.h[1].t, Voice::Staff, "tag"); }
    p.s.wait(&mut p.w.h[1], 0.35);
    // (and a stroke down the length of it, that nobody has asked for)
    let whole = Lies { at: up.at, turn: up.turn };
    p.w.holds(&mut p.s, 1, one, l * 0.75, &whole, out(give) + g * Vec3::new(0.5, 0.0, 0.0), m.secsish(0.4), 0.45);
    p.s.to(&mut p.w.h[1], Spot::Thing(one, Vec3::new(0.0, -l * 0.15, 0.0)), m.secsish(0.7), Ease::Soft);
    let t = p.w.h[1].t;
    for i in 0..2 { p.w.h[i].t = t; p.w.lets(&mut p.s, i, Vec3::ZERO); }
    if p.s.dice.chance(0.4) { p.say(t + 3.2, Voice::Watcher, "waves"); }
    let _ = (k, rig, p.cloth);
    p.away(0, t + 0.15, Some((one, l)))
}
/// Under for eight, to and fro; and out; and between the fingers.
fn washes(p: &mut Play, one: u8, l: f32, lap: &Lies, t: f32, side: f32) -> (f32, Lies) {
    let q = Quat::from_rotation_y(side.to_radians());
    let o = Vec3::new(POT[0], 0.0, POT[2]);
    let pos = |y: f32, z: f32, x: f32| o + q * Vec3::new(x, 0.0, -ROUND + z) + Vec3::Y * y;
    // ---- down, slowly, the elbow first
    let under = Lies::mid(pos(1.02, 0.56, 0.0), q * Vec3::NEG_X, l);
    let e = p.s.lay(one, t, 0.9, Spot::At(under.at), under.turn, Ease::Soft, [0.0; 3]);
    p.s.sound(e - 0.35, "arm.mill.slosh", Spot::At(pos(WATER, 0.56, 0.0)), 0.6, 1.0);
    p.steams(e - 0.2, 7.0, 1.0);
    // (eight; one sees by the wrists what is being done down there)
    let secs = 8.0 / p.m.tempo.max(0.6);
    let n = 7;
    for i in 0..n {
        let x = if i % 2 == 0 { 0.13 } else { -0.13 };
        let y = 1.02 + p.s.dice.range(-0.05, 0.03);
        let z = 0.56 + p.s.dice.range(-0.06, 0.08);
        let a = Lies::mid(pos(y, z, x), q * Vec3::new(-1.0, p.s.dice.range(-0.15, 0.15), p.s.dice.range(-0.2, 0.2)), l);
        p.s.lay(one, e + secs * i as f32 / n as f32, secs / n as f32, Spot::At(a.at), a.turn, Ease::Soft, [0.0; 3]);
        if i % 2 == 0 { p.s.sound(e + secs * i as f32 / n as f32, "arm.mill.slosh", Spot::At(pos(WATER, z, x)), 0.35, p.s.dice.clone().range(0.9, 1.2)); }
        // one hand rubs along it while the other holds
        let far = l * [0.2, 0.7, 0.35, 0.85, 0.25, 0.6, 0.15][i];
        let h = &mut p.w.h[1];
        h.t = h.t.max(e + secs * i as f32 / n as f32);
        p.s.to(h, Spot::Thing(one, Vec3::new(0.0, -far, 0.0)), secs / n as f32 * 0.95, Ease::Soft);
    }
    if p.s.dice.chance(0.5) { p.say(e + 3.0, Voice::Staff, "drum"); }
    // ---- up, and it runs out of every joint
    let t = e + secs;
    let up = Lies::mid(pos(1.66, 0.50, 0.0), q * Vec3::NEG_X + Vec3::Y * 0.25, l);
    let e = p.s.lay(one, t, 0.9, Spot::At(up.at), up.turn, Ease::Soft, [0.0; 3]);
    p.s.sound(t + 0.3, "arm.mill.slosh", Spot::At(pos(WATER, 0.5, 0.0)), 0.7, 0.85);
    for f in [0.1f32, 0.5, 0.95] { p.drips(t + 0.4, 3.2, Spot::Thing(one, Vec3::new(0.0, -l * f, 0.0)), 0.45); }
    // ---- between the fingers, one after another; a shake
    let from = q * Vec3::new(0.0, 0.8, -0.6);
    p.w.h[1].t = p.w.h[1].t.max(e - 0.2);
    for i in 0..4 { p.w.holds(&mut p.s, 1, one, l * 1.02 + 0.02 * i as f32, &up, from, p.m.secsish(0.36), 0.15); }
    let e = p.w.h[1].t;
    for i in 0..3 { let a = Lies { at: up.at + Vec3::Y * if i % 2 == 0 { -0.07 } else { 0.05 }, ..up }; p.s.lay(one, e + 0.13 * i as f32, 0.13, Spot::At(a.at), a.turn, Ease::Soft, [0.0; 3]); }
    p.s.fx(e, 0.5, Fx::Water, Spot::Thing(one, Vec3::new(0.0, -l, 0.0)), [0.0, 0.0, -1.0], 1.2);
    p.s.deed(e + 0.3, Deed::Clean);
    let _ = lap;
    (e + 0.6, up)
}
/// Old soil: the fire is drawn up, and it goes into the drum, with the others. They take hold of it.
fn boils(p: &mut Play, one: u8, l: f32, lap: &Lies, t: f32, side: f32) -> (f32, Lies) {
    let q = Quat::from_rotation_y(side.to_radians());
    let o = Vec3::new(POT[0], 0.0, POT[2]);
    let boom = p.rig.bone("boom");
    let drum = p.rig.bone("drum");
    p.s.lamp_from(FIRE, 0.0, 0.5);
    p.s.lamp(FIRE, 0.0, 0.1, 0.8);
    p.s.lamp(FIRE, t - 1.0, 2.5, 1.7);
    p.s.hum_to(t - 1.0, 22.0, "arm.on.mill.boil", Spot::At(o + Vec3::Y * WATER), [0.2, 0.7], [0.8, 1.0]);
    // ---- the drum comes round to her
    p.s.go(boom, Dof::RY, t - 1.4, 1.6, 9.0, Ease::Oil);
    p.s.go(boom, Dof::Y, t - 1.4, 1.6, -0.55, Ease::Oil);
    // in with it, over the edge: it is let go, and goes round with the rest
    let r = Spot::On(drum, Vec3::new(0.0, 0.0, -0.05));
    let e = p.s.lay(one, t + 0.2, p.m.secsish(1.2), Spot::At(lap.at + Vec3::new(0.10, 0.42, 0.10)), lap.turn, Ease::Soft, [0.0; 3]);
    for i in 0..2 { p.w.h[i].t = e; p.w.lets(&mut p.s, i, Vec3::ZERO); let h = &mut p.w.h[i]; p.s.to(h, there(p.w.cart, [-0.2f32, 0.2][i], 1.80, 0.46), 0.5, Ease::Soft); }
    let _ = r;
    let bb = p.rig.bone("boom");
    let c = Vec3::new(DRUM[0] - 2.86, DRUM[1] - 2.62, DRUM[2] - 0.86);
    let lies = |a: f32| (Spot::On(bb, c + Vec3::new(a.cos() * 0.14, a.sin() * 0.14, -0.02) + Vec3::new(-(a + 0.6).sin(), (a + 0.6).cos(), 0.0) * l * 0.5), Quat::from_rotation_z(a + 0.6));
    let (at, turn) = lies(-1.6);
    let e = p.s.lay(one, e, 0.45, at, turn, Ease::Drop, [0.0, 0.10, 0.0]);
    p.s.sound(e, "arm.mill.drop", at, 0.5, 1.2);
    p.say(e + 0.4, Voice::Staff, "drum");
    // ---- down into it, and round, and round: they tumble over one another
    p.s.go(boom, Dof::RY, e + 0.2, 1.8, 24.0, Ease::Oil);
    p.s.go(boom, Dof::Y, e + 0.2, 1.8, -1.36, Ease::Oil);
    p.s.sound(e + 1.5, "arm.mill.slosh", Spot::On(drum, Vec3::ZERO), 0.9, 0.8);
    let secs = p.s.dice.range(14.0, 17.0);
    p.steams(e + 1.2, secs, 2.0);
    p.steams(e + 1.8, secs, 1.6);
    let mut u = -1.6f32;
    let n = (secs / 0.6) as i32;
    for i in 0..n { u += p.s.dice.range(0.55, 0.95) * if i % 5 == 4 { -1.6 } else { 1.0 }; let (at, turn) = lies(u); p.s.lay(one, e + 0.6 * i as f32, 0.6, at, turn, Ease::Soft, [0.0; 3]); }
    for i in 0..5 { p.s.sound(e + 2.4 + secs / 5.5 * i as f32, "arm.mill.slosh", Spot::On(drum, Vec3::ZERO), 0.45, p.s.dice.clone().range(0.8, 1.1)); p.s.fx(e + 2.2 + secs / 5.5 * i as f32, 0.8, Fx::Water, Spot::On(drum, Vec3::new(0.2, 0.3, -0.2)), [0.2, 1.0, -0.6], 0.7); }
    // (she waits, and looks after the fire: a finger on the rim, quickly taken away)
    let k = p.s.dice.below(2);
    let x = [-1.0f32, 1.0][k];
    p.w.h[k].t = e + 2.5;
    let rim = there(p.w.cart, x * 0.22, RIM + 0.05, 0.08);
    let h = &mut p.w.h[k];
    p.s.point(h, Way::With(p.w.cart, Vec3::new(0.0, -0.9, 0.4).normalize()), 0.4);
    p.s.open(h, 0.3, 0.3, Ease::Soft);
    p.s.to(h, rim.off([0.0, 0.12, 0.0]), 0.8, Ease::Soft);
    p.s.to(h, rim, 0.3, Ease::Soft);
    p.s.to(h, rim.off([0.0, 0.34, 0.0]), 0.16, Ease::Hit);
    for _ in 0..4 { p.s.roll(h, 28.0, 0.09, Ease::Soft); h.t += 0.10; p.s.roll(h, -28.0, 0.09, Ease::Soft); h.t += 0.10; }
    p.s.home(h, 0.8);
    // ---- up, and it is taken out from among the others, that do not all let go at once
    let t = e + 0.6 * n as f32;
    p.s.go(boom, Dof::RY, t, 1.7, 9.0, Ease::Oil);
    p.s.go(boom, Dof::Y, t, 1.7, -0.55, Ease::Oil);
    for i in 0..3 { p.drips(t + 0.6, 3.0, Spot::On(drum, Vec3::new(-0.2 + 0.2 * i as f32, -DR, 0.0)), 0.6); }
    p.s.lamp(FIRE, t, 3.0, 0.8);
    let up = Lies::mid(o + q * Vec3::new(0.0, 0.0, -ROUND + 0.50) + Vec3::Y * 1.72, q * Vec3::NEG_X + Vec3::Y * 0.2, l);
    let e = p.s.lay(one, t + 1.4, 0.5, Spot::At(up.at + Vec3::new(0.12, 0.26, 0.10)), up.turn, Ease::Out, [0.0; 3]);
    let e = p.s.lay(one, e, 0.25, Spot::At(up.at + Vec3::new(0.18, 0.22, 0.12)), up.turn, Ease::Soft, [0.0; 3]);
    let e = p.s.lay(one, e, 0.5, Spot::At(up.at), up.turn, Ease::Soft, [0.0; 3]);
    p.s.fx(t + 1.6, 2.6, Fx::Steam, Spot::Thing(one, Vec3::new(0.0, -l * 0.5, 0.0)), [0.0, 1.0, 0.0], 0.8);
    // too hot: from one hand to the other
    for i in 0..2 { p.w.h[i].t = p.w.h[i].t.max(t + 0.9 + 0.2 * i as f32); let far = l * [0.90, 0.14][i]; p.w.holds(&mut p.s, i, one, far, &up, q * Vec3::new([-0.5f32, 0.5][i], 0.75, -0.4), 0.7, 0.14); }
    let mut t = e + 0.1;
    for i in 0..4usize {
        let h = &mut p.w.h[i % 2];
        h.t = h.t.max(t);
        let far = l * [0.90, 0.14][i % 2];
        p.s.open(h, 0.8, 0.08, Ease::Snap);
        p.s.to(h, Spot::Thing(one, Vec3::new(0.0, -far, 0.0)).off([0.0, 0.0, 0.13]), 0.12, Ease::Out);
        p.s.to(h, Spot::Thing(one, Vec3::new(0.0, -far, 0.0)), 0.16, Ease::Soft);
        p.s.open(h, 0.12, 0.08, Ease::Snap);
        t += 0.26;
    }
    p.s.go(boom, Dof::RY, t, 1.8, 0.0, Ease::Oil);
    p.s.go(boom, Dof::Y, t, 1.8, 0.0, Ease::Oil);
    p.s.deed(t, Deed::Clean);
    (t + 0.4, up)
}
/// For the window: a short dip, and then the cloth, and the cloth, and held up to the lamp.
fn glosses(p: &mut Play, one: u8, l: f32, lap: &Lies, t: f32, side: f32) -> (f32, Lies) {
    let q = Quat::from_rotation_y(side.to_radians());
    let o = Vec3::new(POT[0], 0.0, POT[2]);
    let pos = |y: f32, z: f32, x: f32| o + q * Vec3::new(x, 0.0, -ROUND + z) + Vec3::Y * y;
    let under = Lies::mid(pos(1.06, 0.56, 0.0), q * Vec3::NEG_X, l);
    let up = Lies::mid(pos(1.66, 0.46, 0.0), q * Vec3::NEG_X + Vec3::Y * 0.15, l);
    let e = p.s.lay(one, t, 0.7, Spot::At(under.at), under.turn, Ease::Soft, [0.0; 3]);
    p.s.sound(e - 0.3, "arm.mill.slosh", Spot::At(pos(WATER, 0.56, 0.0)), 0.5, 1.15);
    let e = p.s.lay(one, e + 1.2, 0.8, Spot::At(up.at), up.turn, Ease::Soft, [0.0; 3]);
    p.drips(e - 0.4, 1.4, Spot::Thing(one, Vec3::new(0.0, -l * 0.5, 0.0)), 0.5);
    // ---- the cloth is fetched from the rim; she blows on it, if one may say so of a jet of steam
    let hand = p.w.h[1];
    let tool = p.rig.arms[hand.arm].tool;
    let from = q * Vec3::new(0.1, 0.85, -0.45);
    p.w.h[1].t = p.w.h[1].t.max(e - 0.3);
    p.w.lets(&mut p.s, 1, Vec3::ZERO);
    p.s.rides(p.rig, p.cloth, p.w.h[1].t, 0.7, Spot::on(tool, [0.0, -0.17, -0.02]), Quat::from_rotation_x(0.4), Ease::Soft, [0.0, 0.25, 0.0]);
    p.w.h[1].t += 0.5;
    p.s.fx(p.w.h[1].t, 0.8, Fx::Steam, Spot::Thing(one, Vec3::new(0.0, -l * 0.5, 0.0)), [0.0, 0.4, 0.0], 0.5);
    p.s.sound(p.w.h[1].t, "arm.mill.breath", Spot::Thing(one, Vec3::new(0.0, -l * 0.5, 0.0)), 0.35, 1.5);
    let rounds = p.s.dice.int(2, 3);
    let mut now = up;
    for r in 0..rounds {
        p.w.holds(&mut p.s, 1, one, l * 0.12, &now, from, p.m.secsish(0.45), 0.20);
        for i in 0..6 { let far = l * (0.10 + 0.16 * i as f32) + if i % 2 == 1 { -0.05 } else { 0.03 }; p.s.to(&mut p.w.h[1], Spot::Thing(one, Vec3::new(0.0, -far, 0.0)), 0.30, Ease::Soft); }
        p.s.hum(p.w.h[1].t - 1.8, 1.8, "arm.on.mill.rub", Spot::Thing(one, Vec3::new(0.0, -l * 0.5, 0.0)), 0.25, 1.0 + 0.1 * r as f32);
        // a quarter round; the other side as well
        now.turn *= Quat::from_rotation_y(PI * 0.6);
        let e = p.w.h[1].t;
        p.s.lay(one, e, 0.5, Spot::At(now.at), now.turn, Ease::Soft, [0.0, 0.03, 0.0]);
        p.w.h[1].t = e + 0.45;
    }
    // ---- up to the lamp with it: is there still somebody to be seen on it?
    let e = p.w.h[1].t;
    p.s.returns(p.rig, p.cloth, e, 0.9, Ease::Soft, [0.0, 0.2, 0.0]);
    let high = Lies::mid(pos(2.14, 0.50, 0.0), q * Vec3::new(-0.75, 0.75, 0.0), l);
    p.w.h[1].t = e + 0.2;
    p.w.holds(&mut p.s, 1, one, l * 0.12, &Lies { turn: now.turn, ..now }, q * Vec3::new(0.5, 0.6, -0.6), 0.6, 0.14);
    let e = p.w.h[1].t;
    p.s.lay(one, e, 1.1, Spot::At(high.at), high.turn, Ease::Soft, [0.0; 3]);
    let mut turn = high.turn;
    let mut e = e + 1.1;
    for _ in 0..2 { turn *= Quat::from_rotation_y(1.2); e = p.s.lay(one, e + 0.25, 0.7, Spot::At(high.at), turn, Ease::Soft, [0.0; 3]); }
    for h in &mut p.w.h { h.t = h.t.max(e); }
    p.say(e - 0.8, Voice::Staff, "window");
    p.s.deed(e, Deed::Better);
    let _ = lap;
    (e + 0.4, Lies { turn, ..high })
}
/// The old colour off in the lye, in flakes; and one colour on. There is only the one.
fn paints(p: &mut Play, one: u8, l: f32, lap: &Lies, t: f32, side: f32) -> (f32, Lies) {
    let q = Quat::from_rotation_y(side.to_radians());
    let o = Vec3::new(POT[0], 0.0, POT[2]);
    let pos = |y: f32, z: f32, x: f32| o + q * Vec3::new(x, 0.0, -ROUND + z) + Vec3::Y * y;
    let under = Lies::mid(pos(1.04, 0.56, 0.0), q * Vec3::NEG_X, l);
    let up = Lies::mid(pos(1.64, 0.48, 0.0), q * Vec3::NEG_X + Vec3::Y * 0.15, l);
    let e = p.s.lay(one, t, 0.8, Spot::At(under.at), under.turn, Ease::Soft, [0.0; 3]);
    p.s.sound(e - 0.3, "arm.mill.slosh", Spot::At(pos(WATER, 0.56, 0.0)), 0.6, 0.9);
    p.steams(e, 4.0, 1.4);
    let e = p.s.lay(one, e + 3.0, 0.8, Spot::At(up.at), up.turn, Ease::Soft, [0.0; 3]);
    // ---- scraped off with the nails: what it was comes away in flakes
    let from = q * Vec3::new(0.1, 0.85, -0.45);
    p.w.h[1].t = p.w.h[1].t.max(e - 0.2);
    for i in 0..5 {
        let far = l * [0.15, 0.55, 0.30, 0.80, 0.45][i];
        p.w.holds(&mut p.s, 1, one, far, &up, from, p.m.secsish(0.34), 0.28);
        let at = Spot::Thing(one, Vec3::new(0.0, -far - 0.10, 0.0));
        p.s.to(&mut p.w.h[1], at, 0.24, Ease::Hit);
        p.s.fx(p.w.h[1].t - 0.2, 0.35, Fx::Shards, at, [0.0, -0.4, -1.0], 0.8);
        p.s.sound(p.w.h[1].t - 0.15, "arm.mill.scrape", at, 0.45, p.s.dice.clone().range(0.9, 1.2));
    }
    let e = p.w.h[1].t;
    // ---- round, over the tub; held by the fingers, and down into the white, as far as the wrist
    let tub = Vec3::new(TUB[0], 0.0, TUB[2]);
    let over = -66.0;
    p.w.holds(&mut p.s, 1, one, l * 1.02, &up, q * Vec3::new(-0.3, 0.8, -0.5), p.m.secsish(0.5), 0.10);
    let e = e.max(p.w.h[1].t);
    p.w.h[0].t = e;
    p.w.goes(&mut p.s, e, 1.3, over, Ease::Soft);
    let head = Lies { at: tub + Vec3::Y * (1.10 + 0.02), turn: Quat::from_rotation_z(PI) };
    let g = Quat::from_rotation_y(over.to_radians());
    let e1 = p.s.lay(one, e, 1.4, Spot::At(head.at), head.turn, Ease::Soft, [0.10, 0.45, -0.10]);
    for i in 0..2 {
        let d = (g * Vec3::new([-0.5f32, 0.5][i], 0.75, 0.55)).normalize();
        let r = p.w.roll(i, head.at + Vec3::Y * l, -d, Vec3::Y);
        p.s.point(&p.w.h[i], Way::Dir(-d), 1.2);
        p.s.roll(&p.w.h[i], r, 1.2, Ease::Soft);
        p.w.h[i].t = e;
        p.s.to(&mut p.w.h[i], Spot::Thing(one, Vec3::new(0.0, -l * [0.94, 1.08][i], 0.0)), 1.2, Ease::Soft);
    }
    let deep = (l * 0.62).min(0.42);
    let mut e = e1 + 0.2;
    let dips = p.s.dice.int(2, 3);
    for i in 0..dips {
        let down = head.at - Vec3::Y * (deep * (0.75 + 0.25 * i as f32) + 0.18);
        e = p.s.lay(one, e, 0.9, Spot::At(down), head.turn, Ease::Soft, [0.0; 3]);
        p.s.sound(e - 0.5, "arm.mill.slosh", Spot::At(tub + Vec3::Y * 0.88), 0.4, 0.7);
        e = p.s.lay(one, e + 0.5, 1.0, Spot::At(head.at + Vec3::Y * 0.12), head.turn * Quat::from_rotation_y(0.9 * i as f32), Ease::Soft, [0.0; 3]);
        p.s.fx(e - 0.5, 1.6, Fx::Coolant, Spot::Thing(one, Vec3::new(0.0, 0.02, 0.0)), [0.0, -1.0, 0.0], 0.30);
    }
    p.say(e - 0.4, Voice::Staff, "colour");
    // ---- fanned dry; and the place where the fingers were, with the brush
    for h in &mut p.w.h { h.t = h.t.max(e); }
    for i in 0..5 { e = p.s.lay(one, e, 0.22, Spot::At(head.at + Vec3::new(if i % 2 == 0 { 0.10 } else { -0.08 }, 0.22, 0.0)), head.turn * Quat::from_rotation_x(if i % 2 == 0 { 0.12 } else { -0.12 }), Ease::Soft, [0.0; 3]); }
    let brush = p.rig.bone("brush.p");
    let still = Lies { at: head.at + Vec3::Y * 0.24, turn: head.turn };
    e = p.s.lay(one, e, 0.4, Spot::At(still.at), still.turn, Ease::Soft, [0.0; 3]);
    p.w.h[1].t = e;
    p.w.lets(&mut p.s, 1, Vec3::ZERO);
    let tool = p.rig.arms[p.w.h[1].arm].tool;
    p.s.to(&mut p.w.h[1], Spot::At(tub + Vec3::new(-0.10, 1.32, 0.16)), 0.6, Ease::Soft);
    p.s.rides(p.rig, brush, p.w.h[1].t, 0.12, Spot::on(tool, [0.0, -0.19, -0.02]), Quat::from_rotation_x(1.9), Ease::Soft, [0.0; 3]);
    let d = (g * Vec3::new(0.7, 0.2, 0.4)).normalize();
    p.s.point(&p.w.h[1], Way::Dir(-d), 0.4);
    for i in 0..4 { let q = Spot::Thing(one, Vec3::new(0.0, -l * 0.98 + if i % 2 == 0 { 0.05 } else { -0.05 }, 0.0)).off((still.turn.inverse() * d * 0.14).into()); p.s.to(&mut p.w.h[1], q, if i == 0 { 0.6 } else { 0.3 }, Ease::Soft); }
    p.s.returns(p.rig, brush, p.w.h[1].t, 0.7, Ease::Soft, [0.0, 0.2, 0.0]);
    let e = p.w.h[1].t;
    p.w.holds(&mut p.s, 1, one, l * 0.92, &still, g * Vec3::new(0.6, 0.0, 0.6), 0.5, 0.14);
    p.w.h[0].t = p.w.h[0].t.max(p.w.h[1].t);
    p.s.deed(e, Deed::Clean);
    let _ = lap;
    (p.w.h[1].t.max(e) + 0.1, still)
}

/// Somebody is still attached to it: a trunk, with whatever is on it. It is let down into the warm; and if there is a face, that is done last, and carefully.
fn somebody(mut p: Play) -> Score {
    let (m, k, awake) = (p.m, p.j.tall / 1.65, p.awake());
    let stops = p.stops();
    let peg = p.pegs[0];
    // hung by the collar: the end of the neck a hand's breadth under the peg. Hands and feet hang as they like
    let hang = 0.16 + 0.436 * k;
    let at = Spot::On(peg, Vec3::new(0.0, -hang, -0.02));
    p.s.seat(0, 0.0, 0.0, at, Quat::IDENTITY, Ease::Line);
    let f = if p.j.awake { (p.j.fight * 0.5).max(0.12) } else { 0.0 };
    p.s.fight(0, 0.0, 0.1, f);
    p.w.goes(&mut p.s, 0.3, 1.8, -34.0, Ease::Soft);
    let t = p.runs(0, 0.2, 3.0 / m.tempo.max(0.5), p.line.near(Vec3::new(DOWN, 3.40, FRONT)).0, Ease::Oil);
    p.swings(0, t - 0.3, 7.0);
    p.say(t - 1.4, Voice::Victim, "line");
    // ---- she takes them by the shoulders, and they are let down between her hands, as far as the neck
    let deep = p.line.near(Vec3::new(DOWN - 0.02, WATER + 0.36 + 0.10 * k, FRONT)).0;
    let legs = p.j.has & (Part::LegL.bit() | Part::LegR.bit()) != 0;
    // (whoever has legs stands on the bottom of it)
    let low = if legs { p.line.near(Vec3::new(DOWN, 0.52 + 1.22 * k + 0.16, FRONT)).0 } else { deep };
    let shoulder = |i: usize| Spot::limb([J::ShoulderL, J::ShoulderR][i], [[-1.0f32, 1.0][i] * 0.03, 0.05, -0.02]);
    // (she comes from before them: her left is at their right)
    let whose = [1usize, 0];
    p.w.h[0].t = t - 0.2;
    p.w.h[1].t = t;
    let reach = p.line.at(low).0;
    let down = t + 0.2 + m.secsish(2.4);
    for i in 0..2 {
        let h = &mut p.w.h[i];
        h.t = down - 1.2;
        p.s.open(h, 0.8, 0.4, Ease::Soft);
        p.s.point(h, Way::dir([[0.35f32, -0.35][i], -0.35, 0.85]), 0.6);
        p.s.to(h, shoulder(whose[i]).off([0.0, 0.10, -0.22]), 0.8, Ease::Soft);
        p.s.to(h, shoulder(whose[i]), 0.4, Ease::Soft);
        p.s.open(h, 0.25, 0.2, Ease::Soft);
    }
    p.runs(0, t + 0.2, m.secsish(2.4), low, Ease::Oil);
    let _ = reach;
    p.s.sound(down - 0.7, "arm.mill.slosh", Spot::On(p.rig.bone("water"), Vec3::new(DOWN - POT[0], 0.0, FRONT - POT[2])), 0.8, 0.8);
    p.s.fx(down - 0.8, 0.7, Fx::Water, Spot::at([DOWN - 0.1, WATER + 0.05, FRONT - 0.2]), [0.2, 1.0, -0.4], 1.1);
    p.steams(down - 0.5, 9.0, 1.3);
    p.s.fight(0, down - 0.7, 0.1, if p.j.awake { (p.j.fight + 0.35).min(1.0) } else { 0.0 });
    p.s.fight(0, down + 0.6, 2.0, f * 0.8);
    p.say(down + 0.2, Voice::Victim, "wet");
    // ---- shoulders, arms, the back of the neck: round, and round
    let mut e = down + 0.6;
    let hot = p.j.option == 1;
    let rounds = [3, 5, 2, 3][p.j.option.min(3) as usize];
    let spots = [(J::ShoulderL, [0.0f32, -0.10, -0.05]), (J::Chest, [0.05, 0.02, -0.10]), (J::ShoulderR, [0.0, -0.10, -0.05]), (J::Chest, [-0.05, -0.08, -0.10]), (J::Neck, [0.06, 0.02, -0.05])];
    if hot { p.s.lamp_from(FIRE, 0.0, 0.5); p.s.lamp(FIRE, e, 2.0, 1.6); p.s.hum_to(e, 9.0, "arm.on.mill.boil", Spot::at([POT[0], WATER, POT[2]]), [0.2, 0.6], [0.8, 1.0]); p.steams(e, 10.0, 2.0); }
    for r in 0..rounds {
        for i in 0..2 {
            let (j, o) = spots[(r * 2 + i) % spots.len()];
            let c = Spot::limb(j, o);
            let h = &mut p.w.h[i];
            h.t = h.t.max(e);
            p.s.point(h, Way::dir([[0.25f32, -0.25][i], -0.30, 0.9]), 0.4);
            for q in 0..5 { let a = q as f32 * 1.7; p.s.to(h, c.off([0.05 * a.cos(), 0.05 * a.sin(), -0.01]), 0.27, Ease::Soft); }
        }
        e = p.w.h[0].t.max(p.w.h[1].t);
        if r == 0 { p.say(e - 0.4, Voice::Victim, "hands"); }
        p.s.sound(e, "arm.mill.slosh", Spot::at([DOWN, WATER, FRONT]), 0.3, 1.1);
    }
    if p.j.option == 3 {
        // the old colour comes off in flakes, and one colour is put on: with the brush, collar first
        let brush = p.rig.bone("brush.p");
        let tool = p.rig.arms[p.w.h[1].arm].tool;
        p.s.fx(e - 2.0, 1.6, Fx::Shards, Spot::limb(J::Chest, [0.0, 0.0, -0.12]), [0.0, 0.0, -1.0], 0.6);
        p.s.rides(p.rig, brush, e, 0.8, Spot::on(tool, [0.0, -0.19, -0.02]), Quat::from_rotation_x(1.9), Ease::Soft, [0.0, 0.3, 0.0]);
        p.w.h[1].t = e + 0.8;
        for i in 0..8 { let x = if i % 2 == 0 { 0.10 } else { -0.10 }; p.s.to(&mut p.w.h[1], Spot::limb(J::Chest, [x, 0.12 - 0.035 * i as f32, -0.22]), 0.42, Ease::Soft); }
        e = p.w.h[1].t;
        p.s.returns(p.rig, brush, e, 0.8, Ease::Soft, [0.0, 0.3, 0.0]);
        p.say(e - 1.5, Voice::Staff, "colour");
    }
    // ---- and the face, last. With the cloth; round the eyes; behind the ears
    if p.j.has & Part::Head.bit() != 0 {
        let tool = p.rig.arms[p.w.h[1].arm].tool;
        p.s.rides(p.rig, p.cloth, e, 0.8, Spot::on(tool, [0.0, -0.17, -0.02]), Quat::from_rotation_x(0.4), Ease::Soft, [0.0, 0.3, 0.0]);
        // (one hand under the chin)
        let h = &mut p.w.h[0];
        h.t = h.t.max(e);
        p.s.point(h, Way::dir([0.0, 0.35, 0.95]), 0.5);
        p.s.to(h, Spot::limb(J::Neck, [0.0, 0.035, -0.14]), 0.8, Ease::Soft);
        p.s.open(h, 0.4, 0.3, Ease::Soft);
        let h = &mut p.w.h[1];
        h.t = e + 0.7;
        p.s.point(h, Way::dir([-0.1, -0.05, 1.0]), 0.5);
        let face = |x: f32, y: f32| Spot::limb(J::Face, [x, y, -0.030]);
        p.s.sees(0, e, Some(Spot::limb(J::Neck, [0.0, 0.24, -0.60])));
        p.s.to(h, face(0.0, 0.05).off([0.0, 0.0, -0.16]), 0.7, Ease::Soft);
        let first = h.t;
        for (x, y, secs) in [(0.0f32, 0.10f32, 0.5f32), (0.10, 0.06, 0.4), (0.12, -0.04, 0.45), (0.02, -0.09, 0.45), (-0.10, -0.04, 0.45), (-0.12, 0.05, 0.45), (-0.04, 0.09, 0.4), (0.0, 0.0, 0.5)] { p.s.to(h, face(x, y), secs, Ease::Soft); }
        if awake {
            // (the eyes shut by themselves, when the cloth comes)
            for x in 0..2 { p.s.lid(0, x, first - 0.1, 0.35, Some(0.08)); p.s.lid(0, x, first + 2.6, 0.8, Some(0.85)); p.s.lid(0, x, first + 4.4, 0.5, None); }
            p.s.fight(0, first, 1.5, 0.10);
        }
        // and a moment longer than it needs
        e = h.t + 0.9;
        p.say(first + 1.8, Voice::Victim, "face");
        p.s.returns(p.rig, p.cloth, e, 0.9, Ease::Soft, [0.0, 0.3, 0.0]);
        p.s.sees(0, e + 0.5, None);
    }
    p.s.deed(e, if p.j.option == 2 { Deed::Better } else { Deed::Clean });
    for (i, h) in p.w.h.iter_mut().enumerate() { h.t = h.t.max(e); p.s.open(h, 0.8, 0.2, Ease::Soft); p.s.to(h, shoulder(whose[i]).off([0.0, 0.06, -0.10]), 0.6, Ease::Soft); }
    // ---- up, and through under the brushes; and away. She holds on to them as long as her arms are
    if p.j.option == 2 { p.say(e + 0.6, Voice::Staff, "window"); }
    let t = e + 0.9;
    let up = p.runs(0, t, 1.6, p.line.near(Vec3::new(DOWN, 1.95 + 1.24 * k * 0.8, FRONT)).0, Ease::Oil);
    for jt in [J::Seat, J::ShoulderL, J::ShoulderR, J::HipL] { p.drips(t + 0.6, 3.6, Spot::limb(jt, [0.0; 3]), 0.4); }
    p.say(up, Voice::Victim, "clean");
    for h in &mut p.w.h { p.s.home(h, 0.9); }
    // (they do not go under it: there is a way over it, along the top)
    let _ = (stops.take, stops.give);
    let e = over(&mut p, up + 0.1, k);
    p.s.fight(0, up, 1.5, f);
    p.away(0, e, None)
}
/// Across to the brushes above the water: a trunk is not dragged through it.
fn over(p: &mut Play, t: f32, k: f32) -> f32 {
    let peg = p.pegs[0];
    let rest = p.line.at(0.16).0;
    let to = p.line.near(Vec3::new(UP, 2.30 + 1.36 * k * 0.72, FRONT)).0;
    let (a, b) = (p.line.at(p.on[0]).0, p.line.at(to).0);
    let secs = 2.6;
    let mid = (a + b) * 0.5 + Vec3::Y * 0.30;
    for (d, m, e) in [(Dof::X, mid.x - rest.x, b.x - rest.x), (Dof::Y, mid.y - rest.y, b.y - rest.y)] { p.s.go(peg, d, t, secs * 0.5, m, Ease::Soft); p.s.go(peg, d, t + secs * 0.5, secs * 0.5, e, Ease::Soft); }
    p.on[0] = to;
    p.s.hum(t, secs, "arm.on.mill.chainrun", Spot::On(peg, Vec3::ZERO), 0.35, 0.8);
    t + secs
}
