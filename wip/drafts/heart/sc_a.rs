//! A washing line of arms and legs that climbs out of a steaming copper, up the shaft and out of sight. (-28; runs it: nobody)
//!
//! Nobody but the Missus: a pair of hands on a yoke, with a clean collar on it and an apron, and nothing in either. She stands behind the copper and looks across it, as far as one can say so, and
//! goes round its rim on a little cart. She has been at it for eleven years, and nobody knows whose they were.
//! In front of her an old washing goes round for ever, hand over hand, up out of the suds and over a wheel and down again. What a job is about comes on a line of its own, behind that: in from the
//! left, down before her; through the water; and up between two brushes at the right. In the water there are some whom nobody has fetched.
//!
//! `in`: the line, at the left of whoever looks on, y 5.3, heading -x. `out.0`: the same line at the other side, on its way up the shaft to the Store; `out.1`: a branch of it just there, a little
//! lower and further back, to the pegs next door. `Job.kind` says which.
//! A loose limb is thing 0; several are things 0, 1, .. in the order of `Part`. A trunk, with whatever is still on it, is who 0, hung up by the collar.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Feeling, Part, J};
use crate::dice::{mix, stir};
use crate::kit::{F, Id, P3};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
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
    view: [2.4, 12.0, 4.0, 8.4],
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
    l(V, "line", Jokes, "One hangs about, and then one is in hot water. I have had employers like that."),
    l(V, "wet", Any, "It is hot. It is really very hot."),
    l(V, "wet", Talks, "I have not been warm all through since they opened me."),
    l(V, "wet", Fights, "Not under! Keep my mouth out of it, not under!"),
    l(V, "wet", Pleads, "Only as far as the neck. Please. Only as far as the neck."),
    l(V, "below", Any, "There is somebody in here. Something has got hold of my hand."),
    l(V, "below", Talks, "It is all right. It is only a hand. It only wants to hold on to something."),
    l(V, "below", Fights, "Get it off! There is one in the water, get it off me!"),
    l(V, "below", Numb, "Hello, down there. You are cold, too."),
    l(V, "hands", Any, "Whose hands are you?"),
    l(V, "hands", Talks, "You have done this for somebody before. One can feel it."),
    l(V, "hands", Pleads, "Could you go on a little? It need not be clean. Only go on."),
    l(V, "hands", Soft, "Thank you. I do not know where to look when I say it."),
    l(V, "hands", Numb, "They are careful. How odd, to be careful with this."),
    l(V, "face", Any, "You do the face last. My lady always did the face last."),
    l(V, "face", Talks, "Behind the ears as well. She thinks of everything. Does she think?"),
    l(V, "face", Proud, "There was nothing on it. But go on."),
    l(V, "torn", Any, "No. Wait. She has not finished. She has not finished!"),
    l(V, "torn", Talks, "She is still holding on. Look, she is still holding on."),
    l(V, "torn", Numb, "Goodbye, hands."),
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
    l(St, "shut", Any, "It has shut on her. They do that. It is only the heat."),
    l(St, "shut", Soft, "Look, it has taken her hand. She will not get it off until it wants to."),
    l(St, "palms", Any, "She does that with every one of them. Nobody knows what she is measuring."),
    l(St, "palms", Sour, "It will not fit you, either, Missus. Get on."),
    l(St, "below", Any, "There are some in the copper that were never fetched. Do not mind them. They only want to come along."),
    l(St, "below", Fond, "Tap them on the knuckles. She does. They let go."),
    l(St, "slips", Any, "Soap. No, not that one, Missus. The other one."),
    l(St, "slips", Sour, "That one has been in there since spring. Put it back."),
    l(St, "hurry", Any, "The line does not wait. It is not as if she could shout for it."),
    l(St, "hurry", Sour, "She holds on every time. And every time it goes."),
    l(St, "window", Exact, "For the window. Left hand, ladies', as new."),
    l(St, "window", Fond, "One would not think that it had ever belonged to anybody."),
    l(St, "colour", Any, "White goes with everything."),
    l(St, "colour", Sour, "White. They all get white. Who was who, nobody knows in the end."),
    l(St, "faces", Any, "She leaves the faces as they are. We have told her. She puts down the brush."),
    l(St, "tag", Any, "The tag has come off. Well. It is somebody's."),
    // ---- whoever looks on
    l(W, "waves", Any, "That one waved. That arm there. It waved."),
    l(W, "waves", Soft, "I had that coat. The sleeve, I mean. I had that sleeve."),
    l(W, "waves", Sour, "How much is the third from the left?"),
];

// ------------------------------------------------------------------------------------------------ how it is made

/// The copper: its middle, how high its rim is, how high the water stands, and how far out her cart goes round.
const POT: P3 = [0.25, 0.0, 0.35];
const RIM: f32 = 1.40;
const WATER: f32 = 1.20;
const ROUND: f32 = 1.40;
/// How high her shoulders are.
const YOKE: f32 = 1.94;
/// The line a job comes on: how far back it runs, where it goes down and where it comes up.
const JOB: f32 = 0.76;
const DOWN: f32 = 0.66;
const UP: f32 = -1.24;
const HIGH: f32 = 5.30;
const WR: f32 = 0.31;
const PEGS: usize = 4;
/// The old washing: where that rope of limbs hangs; how far in front it goes up, and how far behind it comes down. How many are on it, and how fast it goes.
const ROPE: [f32; 3] = [-0.46, -0.44, 0.18];
const OLD: usize = 13;
const PACE: f32 = 0.15;
/// Those in the water whom nobody has fetched: where, and how far they turn away.
const DROWNED: usize = 5;
const BELOW: [[f32; 3]; DROWNED] = [[0.04, -0.62, 10.0], [0.60, -0.52, -25.0], [1.14, -0.32, -50.0], [-0.55, 1.02, 40.0], [-0.14, -0.16, 20.0]];
/// The drum: the post it hangs from, and where it is as long as nobody wants it. How far it has to come round to be over the copper.
const POST: P3 = [2.92, 3.24, 0.92];
const DRUM: P3 = [-1.02, -0.60, -2.14];
const DR: f32 = 0.46;
const LOOSE: usize = 6;
const SWING: f32 = 48.0;
/// The tub with the paint: seen from the copper it is at so many degrees.
const TUB: f32 = 75.0;
fn tub() -> Vec3 {
    round(TUB, 0.0, ROUND + 0.62)
}
/// A place round the copper: so many degrees from the back of it, to the left of whoever looks on; so high; so far from its middle.
fn round(deg: f32, y: f32, r: f32) -> Vec3 {
    Vec3::new(POT[0], y, POT[2]) + Quat::from_rotation_y(deg.to_radians()) * Vec3::new(0.0, 0.0, r)
}
/// The middle of the drum, when it has come round so far and down so far.
fn drum_at(deg: f32, down: f32) -> Vec3 {
    Vec3::from(POST) + Quat::from_rotation_y(deg.to_radians()) * Vec3::from(DRUM) - Vec3::Y * down
}

/// The way of the line in front of her: in at the left, down into the copper, along under the water, up between the brushes, and away.
fn line(kind: u8) -> Track {
    let v = |x: f32, y: f32| Vec3::new(x, y, JOB);
    let mut p = vec![v(3.30, HIGH), v(DOWN, HIGH), v(DOWN, 1.25), v(0.44, 0.62), v(-0.52, 0.62), v(-0.70, 1.62), v(UP, 2.36), v(UP, HIGH)];
    if kind == 1 { p.extend([v(-2.05, HIGH), Vec3::new(-3.30, HIGH - 0.55, JOB + 0.52)]); } else { p.push(v(-3.30, HIGH)); }
    Track::new(&p, 0.30, false)
}
fn old() -> Track {
    let [x, a, b] = ROPE;
    Track::new(&[Vec3::new(x, 0.72, a), Vec3::new(x, HIGH, a), Vec3::new(x, HIGH, b), Vec3::new(x, 0.72, b)], 0.30, true)
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    idle::build(k);
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    let shell = S::SHELL.rust(0.10, 4.0);
    // ---- a wet floor with a gutter
    k.stand([0.0, 0.0, 0.10], [6.6, 0.08, 4.6], S::TREAD.lit(0.8));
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
    // ---- the copper, and what is in it
    k.vessel([px, 0.42, pz], &[[0.98, 0.0], [1.20, 0.16], [1.30, 0.48], [1.29, 0.84], [1.33, RIM - 0.42]], 0.05, 20, if black { S::PLATE_DARK } else { S::COPPER }, if black { S::OIL } else { S::COPPER_PIPE.lit(0.6) });
    k.gut(&(0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; (Vec3::new(px + a.sin() * ROUND, RIM + 0.005, pz + a.cos() * ROUND), 0.030) }).collect::<Vec<_>>(), 6, S::STEEL);
    k.ring([px, 0.0, pz], 10, 1.335, |k, _| { k.tube([0.0, RIM - 0.06, 0.0], [0.0, RIM - 0.02, -0.06], 0.018, 5, S::IRON); });
    for (a, b) in [(0.7f32, 0.045f32), (0.95, 0.045)] { k.lathe([px, a, pz], [0.0, 1.0, 0.0], &[[1.30, 0.0], [1.325, 0.010], [1.325, b - 0.010], [1.30, b]], 20, if black { S::IRON } else { S::BRASS }); }
    k.part("water", [px, WATER, pz], |k| {
        k.lathe([0.0, -0.06, 0.0], [0.0, 1.0, 0.0], &[[1.22, 0.0], [1.255, 0.06]], 20, S::GLASS.dyed(0x7C8478, 0.75).lit(1.5)).draw(F::Top, |t, d| for _ in 0..260 { let (u, v) = (d.int(1, t.w - 2), d.int(1, t.h - 2)); t.lift(u, v, 5.0); if d.chance(0.5) { t.lift(u + 1, v, 3.5); } });
        for (a, r, q) in [(0.75f32, 1.08f32, 0.17f32), (1.10, 1.12, 0.10), (2.25, 1.10, 0.14), (3.22, 1.10, 0.19), (3.45, 1.02, 0.10), (4.75, 1.10, 0.13), (5.70, 1.09, 0.15)] { k.lathe([a.sin() * r, -0.01, a.cos() * r], [0.0, 1.0, 0.0], &[[q, 0.0], [q * 0.92, q * 0.30], [q * 0.55, q * 0.52], [0.01, q * 0.58]], 7, S::SHELL.lit(1.06)); }
    });
    // ---- a gallows over it all, with three wheels
    k.both(|k| {
        k.gut(&[(Vec3::new(3.02, 0.04, 1.62), 0.17), (Vec3::new(3.05, 1.2, 1.68), 0.12), (Vec3::new(3.04, 3.2, 1.72), 0.10), (Vec3::new(3.02, 4.9, 1.66), 0.12), (Vec3::new(2.80, 5.56, 1.62), 0.13)], 8, S::BLACK_IRON);
        k.spine(&[[3.10, 0.6, 1.86], [3.14, 2.4, 1.94], [3.10, 4.6, 1.90]], [0.6, 0.0, 1.0], 0.24, 0.17, bone);
        k.block([3.02, 0.0, 1.66], [0.4, 3.0, 0.4]);
    });
    k.beam([-3.0, 5.62, 1.62], [3.0, 5.62, 1.62], 0.18, 0.20, S::BLACK_IRON);
    let [rx, ra, rb] = ROPE;
    for (x, z) in [(DOWN + 0.10, 0.10f32), (UP - 0.10, 0.44), (rx, -0.62)] { k.beam([x, 5.66, 1.70], [x, 5.66, z], 0.12, 0.14, S::BLACK_IRON); }
    let disc = |k: &mut Bench| {
        k.lathe([0.0, 0.0, -0.05], [0.0, 0.0, 1.0], &[[WR, 0.0], [WR - 0.03, 0.03], [WR - 0.03, 0.07], [WR, 0.10]], 14, S::BLACK_IRON);
        for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.tube([a.cos() * 0.17, a.sin() * 0.17, -0.062], [a.cos() * 0.17, a.sin() * 0.17, 0.062], 0.045, 7, S::RUSTED); }
        k.tube([0.0, 0.0, -0.10], [0.0, 0.0, 0.10], 0.045, 7, S::STEEL);
    };
    for (n, x, near) in [("wheel.a", DOWN + WR, DOWN + 0.10), ("wheel.b", UP - WR, UP - 0.10)] {
        k.part(n, [x, HIGH - WR, JOB], disc);
        for q in [-0.085f32, 0.085] { k.beam([x, HIGH - WR, JOB + q], [near, 5.66, JOB + q], 0.030, 0.05, S::IRON); }
    }
    k.part_r("wheel.o", [rx, HIGH - WR, (ra + rb) * 0.5], [0.0, 90.0, 0.0], disc);
    for q in [-0.085f32, 0.085] { k.beam([rx + q, HIGH - WR, (ra + rb) * 0.5], [rx + q, 5.66, (ra + rb) * 0.5], 0.030, 0.05, S::IRON); }
    // the chains; and a branch of the one, that ends next door
    let row = |t: &Track, from: f32| { let long = t.long() - from; let n = (long / 0.22) as usize; (0..=n).map(|i| { let p = t.at((from + long * i as f32 / n as f32).min(t.long() - 1e-3)).0; (p, if i & 1 == 0 { 0.019 } else { 0.012 }) }).collect::<Vec<_>>() };
    k.gut(&row(&line(0), 0.0), 4, S::STEEL);
    k.gut(&row(&line(1), line(1).long() - 1.9), 4, S::STEEL);
    k.gut(&row(&old(), 0.0), 4, S::STEEL);
    // ---- the brushes it goes up between. What has stayed behind in them nobody has picked out
    let hair = if black { S::RUBBER.lit(1.5) } else { S::BONE_RIBS.dyed(0x7A4A26, 0.75) };
    for (n, x) in [("brush0", UP + 0.31), ("brush1", UP - 0.31)] {
        k.part(n, [x, 2.72, JOB], |k| {
            k.tube([0.0, -0.14, 0.0], [0.0, 1.64, 0.0], 0.036, 6, S::STEEL);
            let mut l = vec![[0.05, 0.0]];
            for q in 0..9 { let y = 0.03 + 0.168 * q as f32; l.push([0.245, y]); l.push([0.165, y + 0.10]); }
            l.push([0.05, 1.54]);
            k.lathe([0.0; 3], [0.0, 1.0, 0.0], &l, 9, hair);
            for (a, y) in [(0.7f32, 0.55f32), (3.1, 1.12)] { let d = Vec3::new(a.cos(), 0.0, a.sin()); k.gut(&[(d * 0.14 + Vec3::Y * y, 0.012), (d * 0.24 + Vec3::Y * (y + 0.02), 0.011), (d * 0.285 + Vec3::Y * (y - 0.02), 0.006)], 5, shell); }
            k.gut(&[(Vec3::new(0.0, 0.92, -0.20), 0.006), (Vec3::new(0.05, 0.80, -0.27), 0.012), (Vec3::new(0.02, 0.58, -0.25), 0.008), (Vec3::new(0.04, 0.44, -0.28), 0.003)], 4, S::NEST);
        });
    }
    for y in [2.58f32, 4.36] { k.beam([UP + 0.42, y, JOB], [UP - 0.42, y, JOB], 0.09, 0.07, S::IRON); k.beam([UP - 0.40, y, JOB], [-3.02, y, 1.67], 0.07, 0.07, S::IRON); }
    // ---- the old washing. Whoever it was, it has been round so often that it does not matter. Hand over hand, as if they climbed
    let shades = [shell, S::WARNING.lit(0.8), S::SHELL.dyed(0x9A6A4A, 0.7), shell, S::ENAMEL_GREEN, shell, S::SHELL.dyed(0x6B4A3A, 0.8), S::ENAMEL_RED];
    let t = old();
    for i in 0..OLD {
        let (p, _) = t.at(t.long() * i as f32 / OLD as f32);
        let (m, leg) = (shades[(i * 3) % shades.len()], i % 5 == 3);
        let on = k.part(&format!("old{i}"), p.into(), |k| { clip(k, brass); if leg { hangs_leg(k, m) } else { hangs_arm(k, m, i) } });
        k.on(on, |k| { k.part(&format!("grip{i}"), [0.0, if leg { 0.0 } else { -0.018 }, 0.0], |k| if leg { foot(k) } else { fingers(k, m, i) }); });
    }
    // ---- the pegs of the line in front of her. They are parked where it comes in
    let way = line(0);
    for i in 0..PEGS { let (p, _) = way.at(0.16 + 0.30 * i as f32); k.part(&format!("peg{i}"), p.into(), |k| { clip(k, brass); k.cube([0.0, -0.115, -0.045], [0.07, 0.09, 0.008], S::STEEL); }); }
    // ---- the drum, on an arm that can bring it over the copper and let it down. Forty clean hands
    let post = Vec3::from(POST);
    k.tube([post.x, 0.05, post.z], [post.x, post.y + 0.14, post.z], 0.065, 8, S::IRON);
    k.stand([post.x, 0.05, post.z], [0.34, 0.14, 0.34], S::PLATE_DARK);
    let boom = k.part("boom", POST, |k| {
        k.tube([0.0, -0.10, 0.0], [0.0, 0.10, 0.0], 0.095, 8, S::STEEL);
        k.beam([0.0, 0.0, 0.0], [DRUM[0], 0.0, DRUM[2]], 0.08, 0.10, S::IRON);
        k.tendons([0.0, 0.08, 0.0], [DRUM[0] * 0.3, 0.04, DRUM[2] * 0.3], [DRUM[0] * 0.8, 0.04, DRUM[2] * 0.8], 3, 0.016, S::SINEW_DARK);
    });
    let hang = k.on(boom, |k| k.part("hang", DRUM, |k| {
        k.tube([0.0, 0.66, 0.0], [0.0, 0.54, 0.0], 0.055, 8, S::STEEL);
        k.beam([0.0, 0.56, 0.0], [0.0, 0.56, 0.30], 0.07, 0.07, S::IRON);
        k.beam([0.0, 0.58, 0.28], [0.0, -0.04, 0.28], 0.06, 0.06, S::IRON);
    }));
    k.on(hang, |k| {
        k.part("drum", [0.0; 3], |k| {
            k.tube([0.0, 0.0, -0.21], [0.0, 0.0, 0.30], 0.032, 6, S::STEEL);
            for z in [-0.20f32, 0.20] {
                let n = 16;
                for i in 0..n { let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU); k.beam([a.cos() * DR, a.sin() * DR, z], [b.cos() * DR, b.sin() * DR, z], 0.030, 0.030, brass); }
                for i in 0..3 { let a = i as f32 / 3.0 * PI; k.beam([a.cos() * DR, a.sin() * DR, z], [-a.cos() * DR, -a.sin() * DR, z], 0.014, 0.014, S::STEEL); }
            }
            for i in 0..18 { let a = i as f32 / 18.0 * TAU; k.beam([a.cos() * DR, a.sin() * DR, -0.21], [a.cos() * DR, a.sin() * DR, 0.21], 0.010, 0.010, S::STEEL); }
        });
        for i in 0..LOOSE { k.part(&format!("loose{i}"), [0.0, 0.085 - DR, -0.12 + 0.05 * i as f32], |k| { let m = [shell, S::SHELL.dyed(0x9A6A4A, 0.7), shell, S::WARNING, S::SHELL.dyed(0x6B4A3A, 0.8), shell][i]; loose_hand(k, m); if i == 0 { k.turned([0.0; 3], [0.0, 0.0, 168.0], |k| k.moved([0.035, -0.135, 0.012], |k| loose_hand(k, S::SHELL.dyed(0x9A6A4A, 0.7)))); } }); }
    });
    // ---- a lamp over the copper
    k.part("lamp", [0.40, 3.62, -0.02], |k| { k.lathe([0.0, 0.10, 0.0], [0.0, -1.0, 0.0], &[[0.04, 0.0], [0.08, 0.06], [0.25, 0.16], [0.26, 0.21]], 12, if black { S::PLATE_DARK } else { S::ENAMEL }); k.lathe([0.0, -0.06, 0.0], [0.0, -1.0, 0.0], &[[0.09, 0.0], [0.11, 0.05], [0.05, 0.11]], 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER.lit(1.1) }); k.lamp([0.0, -0.26, -0.04], if black { [0.48, 0.74, 0.98] } else { [0.95, 0.80, 0.52] }, 5.6); });
    k.pipe(&[[0.40, 3.71, -0.02], [0.40, 5.20, -0.02], [0.52, 5.58, 0.20], [DOWN + 0.10, 5.66, 0.42]], 0.018, 5, S::IRON);
    // ---- the tub with the paint
    let tub = tub();
    let (x, z) = (tub.x, tub.z);
    k.stand([x, 0.05, z], [0.50, 0.34, 0.50], S::PLATE_DARK);
    k.vessel([x, 0.39, z], &[[0.24, 0.0], [0.31, 0.10], [0.33, 0.52], [0.35, 0.56]], 0.03, 12, S::ENAMEL, S::SHELL);
    k.tube([x, 0.40, z], [x, 0.86, z], 0.30, 12, S::SHELL.lit(1.05));
    for q in 0..5 { let a = 0.8 + q as f32 * 1.3; k.gut(&[(Vec3::new(x + a.cos() * 0.345, 0.945, z + a.sin() * 0.345), 0.020), (Vec3::new(x + a.cos() * 0.348, 0.945 - 0.12 - 0.05 * (q % 3) as f32, z + a.sin() * 0.348), 0.016), (Vec3::new(x + a.cos() * 0.346, 0.945 - 0.20 - 0.09 * (q % 3) as f32, z + a.sin() * 0.346), 0.005)], 5, S::SHELL); }
    // ---- the Missus. After her whatever she may take in her hands: it has to be made later than they are
    let yoke = missus(k, black, bone, brass);
    k.on(yoke, |k| { k.part("cloth", [0.150, 0.105, -0.03], |k| k.turned([0.0; 3], [0.0, 90.0, 0.0], |k| cloth(k, if black { S::HIDE.lit(0.7) } else { S::SHELL.dyed(0xB8B4A0, 0.6) }))); });
    k.part("brush.p", [x + 0.14, 0.90, z - 0.18], |k| { k.turned([0.0; 3], [-18.0, 0.0, -22.0], |k| { k.tube([0.0, 0.0, 0.0], [0.0, 0.34, 0.0], 0.014, 6, S::HIDE); k.cube([0.0, -0.02, 0.0], [0.075, 0.07, 0.030], S::STEEL); k.cube([0.0, -0.09, 0.0], [0.070, 0.09, 0.026], S::SHELL); }); });
    for (i, [x, z, deg]) in BELOW.into_iter().enumerate() {
        let m = [shell, S::SHELL.dyed(0x9A6A4A, 0.7), shell, S::SHELL.dyed(0x6B4A3A, 0.8), shell][i];
        let on = k.part_r(&format!("drown{i}"), [x, WATER - 0.26, z], [0.0, deg, 0.0], |k| {
            k.gut(&[(Vec3::new(0.0, -0.44, 0.03), 0.050), (Vec3::new(0.0, -0.24, 0.015), 0.044), (Vec3::new(0.0, -0.05, 0.0), 0.030)], 7, m);
            k.tube([0.0, -0.055, 0.0], [0.0, -0.030, 0.0], 0.034, 7, S::IRON);
            k.cube([0.0, 0.015, 0.0], [0.070, 0.095, 0.040], m);
            k.gut(&[(Vec3::new(0.034, 0.0, -0.004), 0.011), (Vec3::new(0.062, 0.034, -0.016), 0.009), (Vec3::new(0.066, 0.064, -0.034), 0.006)], 4, m);
        });
        k.on(on, |k| { k.part(&format!("dfing{i}"), [0.0, 0.058, 0.0], |k| for f in 0..4 { let x = -0.026 + 0.0175 * f as f32; let up = [0.92f32, 1.05, 1.0, 0.84][f]; k.gut(&[(Vec3::new(x, 0.0, 0.0), 0.0098), (Vec3::new(x * 1.15, 0.044 * up, -0.010), 0.0092), (Vec3::new(x * 1.3, 0.082 * up, -0.030), 0.006)], 4, m); }); });
    }
    k.block([px, 0.0, pz], [2.8, 1.9, 2.8]);
    k.block([x, 0.0, z], [0.7, 1.0, 0.7]);
    k.block([post.x, 0.0, post.z], [0.4, 3.0, 0.4]);
    k.socket("in", [3.30, HIGH, JOB], [-1.0, 0.0, 0.0]);
    k.socket("out.0", [-3.30, HIGH, JOB], [-1.0, 0.0, 0.0]);
    k.socket("out.1", [-3.30, HIGH - 0.55, JOB + 0.52], [-1.0, 0.0, 0.0]);
}
/// A pair of hands, a yoke they hang from, a clean collar, an apron. It is what is not there that one looks at. She looks at whoever looks on.
fn missus(k: &mut Bench, black: bool, bone: crate::paint::Stuff, brass: crate::paint::Stuff) -> Id {
    let white = S::SHELL.rust(0.03, 4.0).lit(0.97);
    let linen = if black { S::RUBBER.lit(1.3) } else { white };
    let cart = k.part("missus", [POT[0], RIM, POT[2]], |k| {
        k.cube([0.0, 0.10, ROUND], [0.34, 0.09, 0.20], S::IRON);
        for x in [-0.12f32, 0.12] { k.tube([x, 0.045, ROUND - 0.05], [x, 0.045, ROUND + 0.05], 0.042, 8, brass); }
    });
    let post = k.on(cart, |k| k.part("post", [0.0, 0.14, ROUND], |k| { k.spine(&[[0.0, -0.01, 0.0], [0.0, 0.20, 0.03], [0.0, 0.40, 0.0]], [0.0, 0.0, 1.0], 0.10, 0.075, bone); }));
    let back = [0.0, 180.0, 0.0];
    let yoke = k.on(post, |k| k.part("yoke", [0.0, 0.40, 0.0], |k| {
        k.turned([0.0; 3], back, |k| {
            // collar bones, and nothing they belong to
            k.gut(&[(Vec3::new(-0.25, 0.02, 0.0), 0.040), (Vec3::new(-0.14, 0.055, 0.02), 0.028), (Vec3::new(0.0, 0.045, 0.01), 0.036), (Vec3::new(0.14, 0.055, 0.02), 0.028), (Vec3::new(0.25, 0.02, 0.0), 0.040)], 7, bone);
            // the collar: starched, buttoned, empty; and dark inside
            k.lathe([0.0, 0.085, 0.0], [0.0, 1.0, 0.0], &[[0.100, 0.0], [0.082, 0.05], [0.090, 0.055]], 12, white);
            k.lathe([0.0, 0.137, 0.0], [0.0, 1.0, 0.0], &[[0.074, 0.0], [0.070, 0.006]], 10, S::OIL);
            for m in [-1.0f32, 1.0] { k.hull([[0.012 * m, 0.03, 0.115], [0.11 * m, 0.04, 0.085], [0.11 * m, 0.04, 0.070], [0.012 * m, 0.03, 0.100], [0.004 * m, 0.125, 0.092], [0.075 * m, 0.125, 0.060], [0.075 * m, 0.125, 0.048], [0.004 * m, 0.125, 0.080]], white); }
            k.tube([0.0, 0.055, 0.112], [0.0, 0.055, 0.124], 0.012, 6, brass);
            // sleeves, puffed, as one wears them for this; they end above where an elbow would be
            for m in [-1.0f32, 1.0] { k.lathe([0.155 * m, 0.035, 0.0], [m, -0.10, 0.0], &[[0.050, 0.0], [0.112, 0.040], [0.128, 0.095], [0.112, 0.150], [0.078, 0.185]], 10, white); }
            // the bib and the bow, and the band of it, that somebody has ironed
            k.hull([[-0.13, -0.32, 0.12], [0.13, -0.32, 0.12], [0.13, -0.32, 0.105], [-0.13, -0.32, 0.105], [-0.11, 0.0, 0.10], [0.11, 0.0, 0.10], [0.11, 0.0, 0.085], [-0.11, 0.0, 0.085]], linen);
            for m in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(0.105 * m, 0.0, 0.095), 0.016), (Vec3::new(0.12 * m, 0.075, 0.03), 0.016), (Vec3::new(0.09 * m, 0.03, -0.08), 0.016), (Vec3::new(-0.05 * m, -0.18, -0.115), 0.016), (Vec3::new(-0.13 * m, -0.315, -0.095), 0.016)], 4, linen); }
            k.lathe([0.0, -0.345, 0.0], [0.0, 1.0, 0.0], &[[0.158, 0.0], [0.150, 0.02], [0.158, 0.045]], 14, linen);
            for m in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(0.0, -0.32, -0.155), 0.020), (Vec3::new(0.09 * m, -0.27, -0.185), 0.030), (Vec3::new(0.13 * m, -0.33, -0.180), 0.026), (Vec3::new(0.0, -0.33, -0.160), 0.014)], 5, linen); k.sheet([0.01 * m, -0.33, -0.165], [0.05 * m, 0.0, -0.01], [0.05 * m, -0.34, -0.03], linen); }
        });
    }));
    // (it swings a little behind her when she goes)
    k.on(yoke, |k| { k.part("skirt", [0.0, -0.34, 0.0], |k| k.turned([0.0; 3], back, |k| {
        let n = 7;
        for i in 0..n {
            let (a, b) = (-1.15 + 2.3 * i as f32 / n as f32, -1.15 + 2.3 * (i + 1) as f32 / n as f32);
            let p = |a: f32, r: f32, y: f32| Vec3::new(a.sin() * r, y, a.cos() * r);
            let r1 = |q: usize| if q % 2 == 0 { 0.255 } else { 0.225 };
            k.quad([p(a, 0.152, 0.0), p(a, r1(i), -0.40), p(b, r1(i + 1), -0.40), p(b, 0.152, 0.0)], None, linen);
        }
    })); });
    k.on(yoke, |k| {
        k.bare = true;
        let size = Size { upper: 0.66, fore: 0.60, heft: 0.078 };
        let a = k.arm("lefty", [0.27, 0.02, 0.0], [0.0, 0.0, -90.0], size, Look::Clinic, Tool::Hand(0.21));
        let b = k.arm("righty", [-0.27, 0.02, 0.0], [0.0, 0.0, 90.0], size, Look::Clinic, Tool::Hand(0.21));
        k.sideways.push(a);
        k.sideways.push(b);
        k.bare = false;
        // (folded before the apron. Measured from her shoulders, whose up is outward)
        k.at_home(a, [0.46, -0.21, -0.27], [0.55, -0.62, -0.30]);
        k.at_home(b, [-0.40, -0.19, -0.31], [-0.55, -0.62, -0.30]);
    });
    yoke
}
/// A peg on its hook: two jaws of bone and a spring.
fn clip(k: &mut Bench, m: crate::paint::Stuff) {
    k.gut(&[(Vec3::new(0.0, -0.05, 0.0), 0.010), (Vec3::new(0.0, 0.0, 0.0), 0.013), (Vec3::new(0.0, 0.035, 0.02), 0.012), (Vec3::new(0.0, 0.03, 0.045), 0.006)], 5, S::STEEL);
    for z in [-0.018f32, 0.018] { k.cube_r([0.0, -0.10, z], [0.055, 0.13, 0.022], [z * 260.0, 0.0, 0.0], S::BONE); }
    k.tube([-0.036, -0.09, 0.0], [0.036, -0.09, 0.0], 0.017, 6, m);
}
/// An arm that hangs by its wrist; no two have been let go in the same way. Its fingers are a part of their own.
fn hangs_arm(k: &mut Bench, m: crate::paint::Stuff, n: usize) {
    let q = |i: usize| ((n * 7 + i * 5) % 9) as f32 / 9.0 - 0.45;
    let w = 1.0 + 0.10 * q(6);
    k.cube([0.0, -0.055, 0.0], [0.064, 0.085, 0.040], m);
    k.gut(&[(Vec3::new(0.034, -0.05, -0.004), 0.011), (Vec3::new(0.060, -0.012, -0.018), 0.009), (Vec3::new(0.064, 0.020, -0.036), 0.006)], 4, m);
    let e = Vec3::new(0.03 * q(1), -0.31, 0.05 + 0.08 * q(2));
    k.gut(&[(Vec3::new(0.0, -0.10, 0.0), 0.032 * w), (Vec3::new(0.01, -0.17, 0.012), 0.044 * w), (e + Vec3::Y * 0.04, 0.039 * w)], 7, m);
    k.tube((e - Vec3::X * 0.038).into(), (e + Vec3::X * 0.038).into(), 0.040, 7, S::IRON);
    let r = e + Vec3::new(0.05 * q(3), -0.28, -0.05 + 0.10 * q(4));
    k.gut(&[(e - Vec3::Y * 0.035, 0.040 * w), (e.lerp(r, 0.45), 0.050 * w), (r, 0.058 * w)], 7, m);
    if n % 4 == 1 { k.gut(&[(e.lerp(r, 0.30), 0.056), (e.lerp(r, 0.62), 0.064), (r + Vec3::Y * 0.02, 0.075)], 8, [S::HIDE, S::RUBBER, S::WEBBING][n % 3]); }
    k.gut(&[(r, 0.032), (r - Vec3::Y * 0.045, 0.019), (r + Vec3::new(0.02, -0.11, 0.01), 0.005)], 5, S::NEST);
}
fn fingers(k: &mut Bench, m: crate::paint::Stuff, n: usize) {
    for f in 0..4 {
        // (one of them has kept three)
        if n % 6 == 4 && f == 3 { continue; }
        let x = -0.024 + 0.0160 * f as f32;
        let up = [0.92f32, 1.06, 1.0, 0.84][f];
        k.gut(&[(Vec3::new(x, 0.0, 0.0), 0.0092), (Vec3::new(x * 1.15, 0.042 * up, -0.008), 0.0088), (Vec3::new(x * 1.3, 0.078 * up, -0.028), 0.0055)], 4, m);
    }
}
fn hangs_leg(k: &mut Bench, m: crate::paint::Stuff) {
    k.gut(&[(Vec3::new(0.0, -0.03, 0.0), 0.034), (Vec3::new(0.0, -0.17, 0.025), 0.054), (Vec3::new(0.0, -0.33, 0.0), 0.044)], 7, m);
    k.tube([-0.047, -0.35, 0.0], [0.047, -0.35, 0.0], 0.045, 7, S::IRON);
    k.gut(&[(Vec3::new(0.0, -0.38, 0.0), 0.046), (Vec3::new(0.01, -0.54, -0.03), 0.063), (Vec3::new(0.02, -0.69, -0.02), 0.070)], 7, m);
    k.gut(&[(Vec3::new(0.02, -0.69, -0.02), 0.036), (Vec3::new(0.02, -0.74, -0.02), 0.020), (Vec3::new(0.03, -0.80, 0.0), 0.005)], 5, S::NEST);
}
fn foot(k: &mut Bench) {
    k.gut(&[(Vec3::new(0.0, -0.005, 0.03), 0.026), (Vec3::new(0.0, 0.012, -0.05), 0.036), (Vec3::new(0.0, 0.006, -0.15), 0.022)], 6, S::RUBBER);
}
/// A hand by itself.
fn loose_hand(k: &mut Bench, m: crate::paint::Stuff) {
    k.cube([0.0, 0.0, 0.0], [0.070, 0.095, 0.040], m);
    k.tube([0.0, 0.045, 0.0], [0.0, 0.085, 0.0], 0.026, 6, S::IRON);
    for f in 0..4 { let x = -0.026 + 0.0175 * f as f32; k.gut(&[(Vec3::new(x, -0.045, 0.0), 0.0095), (Vec3::new(x, -0.085, -0.020), 0.009), (Vec3::new(x, -0.100, -0.055), 0.006)], 4, m); }
    k.gut(&[(Vec3::new(0.035, 0.0, 0.0), 0.011), (Vec3::new(0.062, -0.035, -0.012), 0.009), (Vec3::new(0.060, -0.065, -0.030), 0.006)], 4, m);
}
/// A cloth that hangs over something, in folds.
fn cloth(k: &mut Bench, m: crate::paint::Stuff) {
    let p = |i: usize, j: usize| { let (x, y) = (i as f32 / 4.0 - 0.5, j as f32 / 3.0); Vec3::new(x * 0.24 * (1.0 - 0.25 * y), -0.28 * y, 0.026 * ((i * 2 + j) as f32 * 1.7).sin()) };
    for i in 0..4 { for j in 0..3 { k.quad([p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)], None, m); } }
}
