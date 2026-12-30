//! The Tongue. In the middle of the round window, on the inner end of the axle on which the great beam nods over the street, hangs what a balance has there: a rod, a yoke, and in the yoke a frame with
//! somebody in it. They go there and back once in every bar, upright, and at either end an iron at their heels touches a leaf of copper; that is the beat, and the whole house strikes by it.
//! Whoever hangs there does so for a day, because they swing more evenly than anybody. They see all of it from up there. (Under the roof over the street; nobody runs it.)
//!
//! `in`: along the rail from the great wheel; `out.0`: along the rail to the first pier. It hangs from what the house has there and has no floor: its feet are on the bars of the window behind it.
//!
//! What it does (`Deed`): `beat`: `Keep`; `on`: `Keep`; `off`, `slip`: `Pass(0)`; `motor`: `Serve(0)`. As long as somebody hangs there it goes by the beat of the house whatever it is asked, and without
//! a job as well (`Now::state` over a half: somebody does). With nobody in it a motor swings the empty yoke, and one hears it: it limps.

use super::tower_kit::*;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::J;
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::PI;

pub const MAKE: Make = Make {
    id: "regulator",
    name: "the Tongue",
    sort: Sort::Station,
    room: [3.6, 2.6, 7.8],
    options: &[
        Choice { id: "beat", name: "There and back", about: "Once in every bar. The house goes by it.", takes: takes::BODY },
        Choice { id: "on", name: "Hung up", about: "Whoever swings most evenly. For a day.", takes: takes::BODY },
        Choice { id: "off", name: "Somebody else's turn", about: "Caught, let down, and on by the rail. They go on swaying for a while.", takes: takes::BODY },
        Choice { id: "slip", name: "Off the screw", about: "The ring on the wire, with a long hook. After that a motor beats time.", takes: takes::BODY },
        Choice { id: "motor", name: "By the motor", about: "With nobody in it. One hears that.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [4.1, 24.0, -4.0, 8.4],
};
use Temper::*;
use Voice::{Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Victim, "hung", Any, "Why this one? Why have I been given a window?"),
    l(Victim, "hung", Talks, "It must be the best place in the house. One sees everything. I'd rather not have seen everything."),
    l(Victim, "hung", Pleads, "I don't swing evenly. I was shaking. That isn't the same, somebody has mixed that up."),
    l(Victim, "hung", Proud, "I was always told to stand up straight."),
    l(Victim, "hung", Bargains, "If I keep good time, is that written down? Does somebody see that?"),
    l(Victim, "hung", Fights, "I'll hang crooked. You'll see how crooked I can hang."),
    l(Victim, "hung", Numb, "They have gone round and round and looked at how we hang. I knew it would be me."),
    l(Victim, "aside", Any, "What are you doing with my feet? Put me down. Put me straight."),
    l(Victim, "aside", Warns, "They pull you to one side, and then they let go. That's all it is. It's what comes after."),
    l(Victim, "first", Any, "That was me. My heel knocked, and down there something fell."),
    l(Victim, "first", Talks, "Listen. That's my heel. That's my heel, and there, that's theirs."),
    l(Victim, "first", Warns, "You down there! It comes down when I knock! Take your hands away when you hear me knock!"),
    l(Victim, "first", Numb, "There. And there. And there."),
    l(Victim, "seventh", Any, "Seven. If I say something on every seventh I know which way I'm going."),
    l(Victim, "seventh", Any, "There is somebody on the left wall who has my coat on."),
    l(Victim, "seventh", Any, "Every time my heel knocks, somebody down there is let go of. I have tried to hold it back."),
    l(Victim, "seventh", Any, "One can see the street from the one end of it. A woman stops there every day. She sets her watch."),
    l(Victim, "seventh", Any, "Is it light out? I can only see out when I'm furthest to the left, and I always look too late."),
    l(Victim, "seventh", Talks, "Where I was there was a clock on the stairs. I wound it, on Sundays. I never thought."),
    l(Victim, "seventh", Talks, "The heads come past at the same time as yesterday. There's one that nods to me. I nod back, once in seven."),
    l(Victim, "seventh", Talks, "If I'm late, they're all late. I was never late, where I was."),
    l(Victim, "seventh", Pleads, "Could it be somebody else's turn? I have counted. It must be somebody else's turn."),
    l(Victim, "seventh", Pleads, "If I stopped, would all of it stop? Nobody will tell me. Please, would it?"),
    l(Victim, "seventh", Bargains, "I could be late, by a hair. Then everybody down there would have that much more time."),
    l(Victim, "seventh", Bargains, "Somebody up there wants me even. I can be even. I can be even for as long as you like, if I can stay up here."),
    l(Victim, "seventh", Proud, "I keep better time than the one before me. They have said so."),
    l(Victim, "seventh", Proud, "They set the hooter by me."),
    l(Victim, "seventh", Fights, "I kept my foot back, that time. Did you hear? Nothing fell. And then it did."),
    l(Victim, "seventh", Fights, "Turn it off. You there, on the balcony. There's a ring on a wire. Pull it."),
    l(Victim, "seventh", Warns, "Don't count along, down there. One can't leave off again."),
    l(Victim, "seventh", Warns, "If they ask you who hangs quietest, don't say. Don't say it's you."),
    l(Victim, "seventh", Numb, "There and back. There and back."),
    l(Victim, "seventh", Numb, "It isn't I who moves. It's the house."),
    l(Victim, "still", Any, "I am being still. I am. It was only the one foot."),
    l(Victim, "still", Fights, "Leave me be. I'll be still when I like."),
    l(Victim, "still", Numb, "Yes. Sorry. I had thought of something."),
    l(Victim, "caught", Any, "Is it over? Has it stopped? I can still feel it go."),
    l(Victim, "caught", Talks, "You've stopped it. No, that's nice of you, but you haven't. I'm still going."),
    l(Victim, "caught", Warns, "Whoever is next: look at the fires. Don't look at the walls."),
    l(Victim, "caught", Pleads, "And now I may go home. That was a whole day. That was more than anybody."),
    l(Victim, "caught", Proud, "Not one of them wrong. You may ask."),
    l(Victim, "caught", Numb, "Somebody will have to tell my feet."),
    l(Victim, "slip", Any, "Don't. If you take me off, what will all of them go by?"),
    l(Victim, "slip", Fights, "That's the ring! That's the one! Hang on it with your whole weight!"),
    l(Victim, "slip", Pleads, "Quickly. Before somebody notices how quiet it is."),
    l(Victim, "slip", Numb, "Oh. So it can stop."),
    l(Watcher, "seventh", Any, "One gets used to it. One sleeps by it, in our street."),
    l(Watcher, "seventh", Talks, "The last one said the days of the week."),
    l(Watcher, "motor", Any, "That's the motor. One can hear that there is nobody in it."),
    l(Watcher, "motor", Talks, "It limps. My wife says, it limps, there'll be somebody up there again by the evening."),
];

/// How high the pivot is, and the rail that runs under it.
const PIVOT: f32 = 5.5;
const RAIL: f32 = super::dock::RAIL;
/// So many degrees they go to either side.
pub const FAR: f32 = 10.5;
/// Where the leaves of copper are that their heels touch.
const LEAF: [f32; 3] = [0.86, 2.64, 0.13];
/// The teeth of the wheel over them: it goes on by half a one at every beat.
const TEETH: usize = 22;
/// How far the ring on its wire is drawn down.
const PULL: f32 = 0.55;

/// Where they are at a beat: at an even one all the way over at the one side (-x), at an odd one at the other.
fn swing(beat: f32) -> f32 {
    -FAR * (beat * PI).cos()
}
/// The same as the motor does it: not quite as far, all at one speed, and the way back takes less time than the way there.
fn limps(beat: f32) -> f32 {
    const LONG: f32 = 1.13;
    let u = beat.rem_euclid(2.0);
    let x = if u < LONG { u / LONG } else { 1.0 - (u - LONG) / (2.0 - LONG) };
    // (it is turned round at both ends with a jerk, and shakes from that)
    let jerk = after(u, 0.35) * (u * 38.0).sin() + after(u - LONG, 0.35) * ((u - LONG) * 38.0).sin();
    FAR * 0.72 * (x * 2.0 - 1.0) + 0.9 * jerk
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.2) } else { S::BONE };
    let bright = if black { S::STEEL } else { S::BRASS };
    // (the slit in the black house is narrower than the round window)
    let w = if black { 0.80 } else { 1.0 };
    idle::build(k);
    // ------------------------------------------------------------------ the axle of the great beam comes in through the middle of the window, and ends here
    k.tube([0.0, PIVOT, 0.30], [0.0, PIVOT, 2.10], 0.150, 10, S::STEEL);
    k.lathe([0.0, PIVOT, 0.60], [0.0, 0.0, 1.0], &[[0.22, 0.0], [0.42, 0.05], [0.47, 0.20], [0.38, 0.34], [0.24, 0.42]], 14, S::BLACK_IRON);
    for i in 0..8 { let a = i as f32 / 8.0 * PI * 2.0; k.bolt([a.sin() * 0.33, PIVOT + a.cos() * 0.33, 0.62], [0.0, 0.0, -1.0], 0.040, S::STEEL); }
    // five toes, that have hold of the bars of the window
    for i in 0..5 {
        let (sn, c) = ((i as f32 * 72.0 + 36.0).to_radians()).sin_cos();
        let q = |r: f32, z: f32| [sn * r * w, PIVOT + c * r, z];
        grown(k, &[(q(0.20, 1.10), 0.12), (q(0.72, 1.42), 0.085), (q(1.20, 1.72), 0.080), (q(1.52, 1.96), 0.095)], 7, bone);
        k.cube(q(1.52, 1.98), [0.36, 0.36, 0.07], S::BLACK_IRON);
        k.bolt(q(1.66, 1.95), [0.0, 0.0, -1.0], 0.035, S::STEEL);
    }
    // ------------------------------------------------------------------ a lyre round whoever hangs there: one horn whole, the other broken and mended with a length of pipe
    let z = 0.72;
    grown_soft(k, &[([0.24 * w, 5.96, 0.80], 0.10), ([0.92 * w, 6.44, z], 0.125), ([1.54 * w, 5.80, z], 0.150), ([1.70 * w, 4.60, z], 0.135), ([1.40 * w, 3.30, z], 0.115), ([1.04 * w, 2.42, z - 0.06], 0.100), ([0.42 * w, 1.94, z - 0.10], 0.085), ([-0.06, 1.88, z - 0.10], 0.070)], 3, 8, bone);
    grown_soft(k, &[([-0.24 * w, 5.96, 0.80], 0.10), ([-0.92 * w, 6.44, z], 0.125), ([-1.54 * w, 5.80, z], 0.145), ([-1.71 * w, 4.86, z], 0.120), ([-1.64 * w, 4.62, z + 0.03], 0.050)], 3, 8, bone);
    grown(k, &[([-1.12 * w, 2.66, z - 0.02], 0.045), ([-1.04 * w, 2.42, z - 0.06], 0.095), ([-0.42 * w, 1.94, z - 0.10], 0.085), ([0.02, 1.88, z - 0.10], 0.070)], 8, bone);
    k.main_pipe(&[[-1.67 * w, 4.98, z], [-1.52 * w, 3.74, z], [-1.07 * w, 2.40, z - 0.05]], 0.062, S::COPPER_PIPE);
    for (y, x) in [(4.78f32, -1.69f32), (2.62, -1.15)] { k.tube([x * w - 0.02, y - 0.10, z], [x * w + 0.02, y + 0.10, z - 0.01], 0.155, 9, S::WEBBING); }
    // what it is strung with, from the hub to the foot of it: behind them, three to a side
    for x in [0.16f32, 0.30, 0.44] { for q in [-1.0f32, 1.0] { k.tube([q * x * w, 5.70 + x, z + 0.02], [q * x * 0.62 * w, 1.98 + x * 0.35, z - 0.08], 0.011, 4, if x < 0.2 { S::SINEW } else { S::STEEL }); } }
    // ------------------------------------------------------------------ the bow at its foot, with the degrees on it, and what is written there
    for i in -4i32..=4 {
        let a = (i as f32 * 4.2).to_radians();
        k.cube_r([a.sin() * 3.34, PIVOT - a.cos() * 3.34, 0.52], [0.238, 0.19, 0.045], [0.0, 0.0, a.to_degrees()], if black { S::PLATE_DARK } else { S::ENAMEL.rust(-0.06, 3.0) }).draw(F::Front, |t, _| {
            let ink = if black { [150, 30, 24, 255] } else { [34, 30, 28, 255] };
            for x in 0..t.w { let long = if x == t.w / 2 { 4 } else if x % 2 == 0 { 2 } else { 0 }; for y in 0..long { t.put(x, y, ink); } }
        });
    }
    k.beam([-0.42 * w, 1.94, 0.60], [-0.42 * w, 2.20, 0.54], 0.05, 0.05, S::IRON);
    k.beam([0.42 * w, 1.94, 0.60], [0.42 * w, 2.20, 0.54], 0.05, 0.05, S::IRON);
    k.cube([0.0, 1.70, 0.56], [1.02, 0.24, 0.035], if black { S::PLATE_DARK } else { S::ENAMEL.rust(-0.12, 3.0) }).kept(F::Front, if black { "STILL" } else { "UPRIGHT" }, 1, if black { 0xA02418 } else { 0x2A2624 });
    k.beam([0.0, 1.80, 0.60], [0.0, 1.92, 0.62], 0.06, 0.05, S::IRON);
    // ------------------------------------------------------------------ the two leaves, each on a post of china; and from there the beat goes down into the house in two pipes
    for (n, q) in [("l", 1.0f32), ("r", -1.0)] {
        let x = q * (LEAF[0] + 0.10);
        k.beam([q * 0.62, 2.14, 0.54], [x, 2.20, 0.42], 0.07, 0.07, S::IRON);
        k.lathe([x, 2.14, 0.40], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.055, 0.03], [0.035, 0.06], [0.055, 0.09], [0.035, 0.12], [0.050, 0.15]], 8, S::ENAMEL);
        k.part(&format!("leaf.{n}"), [x, 2.28, 0.40], |k| {
            k.beam([0.0, -0.02, 0.0], [0.0, 0.20, -0.16], 0.075, 0.014, S::COPPER);
            k.beam([0.0, 0.19, -0.155], [-q * 0.05, 0.38, -0.27], 0.075, 0.014, S::COPPER);
            k.tube([-q * 0.075, 0.36, -0.27], [-q * 0.030, 0.36, -0.27], 0.034, 7, S::COPPER);
            k.part(&format!("spark.{n}"), [-q * 0.085, 0.36, -0.27], |k| { k.cube([0.0; 3], [0.022, 0.050, 0.050], S::ARC); k.lamp([-q * 0.05, 0.02, -0.06], [0.62, 0.80, 1.0], 5.5); });
        });
        k.pipe(&[[x, 2.16, 0.42], [x * 1.02, 1.72, 0.62], [x * 0.55, 1.10, 0.72], [q * 0.16, 0.66, 0.72], [q * 0.16, 0.0, 0.72]], 0.030, 6, S::COPPER_PIPE);
    }
    k.cube([0.0, 0.86, 0.72], [0.50, 0.30, 0.20], S::PLATE_DARK).panel(F::Front, 0.04);
    k.cube([0.0, 0.86, 0.61], [0.14, 0.05, 0.03], S::LAMP_AMBER);
    // ------------------------------------------------------------------ the wheel, that it lets go on by half a tooth each time
    k.gut(&[(Vec3::new(0.0, 5.86, 0.92), 0.09), (Vec3::new(0.0, 6.50, 1.00), 0.065), (Vec3::new(0.0, 6.90, 0.72), 0.075)], 7, bone);
    k.part("escape", [0.0, PIVOT + 1.36, 0.42], |k| {
        k.gear([0.0; 3], [0.0, 0.0, 1.0], 0.64, TEETH, 0.12, 0.035, bright);
        k.tube([0.0, 0.0, -0.05], [0.0, 0.0, 0.32], 0.050, 8, S::STEEL);
        // (it has been cast with holes in it, so that it is lighter; and one of them has been stopped)
        for i in 0..5 { let a = i as f32 / 5.0 * PI * 2.0; k.tube([a.sin() * 0.31, a.cos() * 0.31, -0.024], [a.sin() * 0.31, a.cos() * 0.31, 0.024], 0.085, 8, if i == 2 { S::RUSTED } else { S::BLACK_IRON.lit(0.35) }); }
    });
    // ------------------------------------------------------------------ the pendulum: a screw above the pivot with the weight on it that sets the beat, an anchor, and under it the yoke with a piece of the rail
    let tongue = k.part("tongue", [0.0, PIVOT, 0.0], |k| {
        k.tube([0.0, 0.0, -0.18], [0.0, 0.0, 0.44], 0.205, 12, S::BLACK_IRON);
        k.tube([0.0, 0.0, -0.225], [0.0, 0.0, -0.17], 0.115, 8, bright);
        let thread: Vec<[f32; 2]> = (0..=26).map(|i| [if i % 2 == 0 { 0.030 } else { 0.040 }, 0.16 + i as f32 * 0.072]).collect();
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &thread, 7, S::STEEL);
        k.cone([0.0, 2.02, 0.0], [0.0, 2.20, 0.0], 0.030, 0.008, 6, bright);
        // the anchor is a collar bone, with a pallet of steel let into either end
        grown(k, &[([-0.70, 1.20, 0.42], 0.034), ([-0.78, 0.96, 0.41], 0.058), ([-0.54, 0.56, 0.38], 0.078), ([0.0, 0.34, 0.34], 0.105), ([0.54, 0.56, 0.38], 0.078), ([0.78, 0.96, 0.41], 0.058), ([0.70, 1.20, 0.42], 0.034)], 8, bone);
        k.tube([0.0, 0.05, 0.34], [0.0, 0.40, 0.34], 0.085, 8, S::BLACK_IRON);
        for x in [-1.0f32, 1.0] { k.cube_r([x * 0.665, 1.24, 0.42], [0.085, 0.13, 0.12], [0.0, 0.0, x * 24.0], S::BLADE); }
        // two straps, and between them the yoke: a shoulder girdle, that bears the rail as shoulders bear a pole
        k.cube([0.0, 0.0, 0.0], [0.70, 0.15, 0.22], S::BLACK_IRON);
        k.both(|k| {
            k.beam([0.31, 0.02, 0.0], [0.31, -0.37, 0.0], 0.055, 0.13, S::IRON);
            k.tendons([0.10, 0.06, 0.10], [0.24, -0.34, 0.09], [0.50, -0.34, 0.09], 3, 0.018, if black { S::SINEW_DARK } else { S::SINEW });
        });
    });
    k.on(tongue, |k| {
        berth(k, s, [0.0, RAIL - PIVOT, 0.0], 0.55);
        k.part("bob", [0.0, 1.30, 0.0], |k| {
            k.lathe([0.0, -0.16, 0.0], [0.0, 1.0, 0.0], &[[0.045, 0.0], [0.190, 0.045], [0.235, 0.16], [0.190, 0.275], [0.045, 0.32]], 12, bright);
            k.gear([0.0, -0.205, 0.0], [0.0, 1.0, 0.0], 0.105, 14, 0.018, 0.045, S::STEEL);
        });
        // the bolt that holds the yoke straight while somebody rolls on to it
        k.part("bolt", [0.0, -0.02, 0.30], |k| { k.tube([0.46, 0.0, -0.02], [0.46, 0.0, 0.30], 0.028, 7, S::ROD); k.cube([0.46, 0.0, 0.02], [0.11, 0.11, 0.05], S::ENAMEL_RED); });
    });
    // ------------------------------------------------------------------ the ring on its wire, for whoever has a long hook; and what it trips
    let ring = k.part("ring", [1.34 * w, 0.62, 0.62], |k| {
        let r: Vec<(Vec3, f32)> = (0..=10).map(|i| { let a = i as f32 / 10.0 * PI * 2.0; (Vec3::new(a.sin() * 0.095, -0.11 + a.cos() * 0.095, 0.0), 0.016) }).collect();
        k.gut(&r, 5, S::ENAMEL_RED);
        k.tube([0.0, -0.03, 0.0], [0.0, 0.05, 0.0], 0.020, 6, S::IRON);
    });
    let trip = k.part("trip", [0.98 * w, 6.52, 0.40], |k| {
        k.tube([0.0, 0.0, -0.05], [0.0, 0.0, 0.30], 0.045, 7, S::STEEL);
        grown(k, &[([0.34, -0.10, 0.0], 0.026), ([0.0, 0.0, 0.0], 0.046), ([-0.40, 0.16, -0.10], 0.032), ([-0.66, 0.20, -0.26], 0.018)], 6, bone);
    });
    k.cable("wire", (trip, [0.34, -0.10, 0.0]), (ring, [0.0, 0.04, 0.0]), 5.8, 0.008, S::STEEL);
    super::foundry::taut(k);
    // ------------------------------------------------------------------ the motor, on the mended horn: a box of green enamel out of somebody's kitchen, and a finger that pushes the yoke
    k.cube([-1.62 * w, 5.24, 1.02], [0.50, 0.62, 0.52], S::ENAMEL_GREEN).panel(F::Sides, 0.05).vents(F::Front, [0.10, 0.36], [0.03, 0.14], [0.065, 0.0], [5, 1], crate::paint::VOID);
    k.beam([-1.60 * w, 5.24, 0.62], [-1.60 * w, 5.24, 0.86], 0.20, 0.10, S::IRON);
    k.tube([-1.38 * w, 5.40, 0.20], [-1.38 * w, 5.40, 0.90], 0.050, 8, S::STEEL);
    k.part("prod", [-1.38 * w, 5.40, 0.22], |k| {
        k.beam([0.0, 0.0, 0.0], [1.0 * w, 0.0, 0.0], 0.05, 0.085, S::IRON);
        k.tube([-0.06, 0.0, 0.0], [0.06, 0.0, 0.0], 0.09, 8, S::BLACK_IRON);
        k.tube([1.0 * w, 0.0, -0.05], [1.0 * w, 0.0, 0.05], 0.075, 9, S::RUBBER);
    });
    k.part("glow.motor", [-1.62 * w, 5.44, 0.74], |k| { k.cube([0.0; 3], [0.06, 0.06, 0.03], S::LAMP_RED); k.lamp([0.0, 0.0, -0.05], [1.0, 0.20, 0.10], 1.6); });
    // ------------------------------------------------------------------ light on the face of whoever it is, from one side: they are to be seen from the balcony
    k.part("glow.face", [1.52 * w, 4.34, 0.52], |k| k.cage_lamp([0.0; 3], [-0.9, 0.05, -0.55], 0.075, if black { S::LAMP_COLD } else { S::LAMP_AMBER }, if black { [0.62, 0.80, 1.0] } else { [1.0, 0.72, 0.38] }, 4.2));
    // the iron for their heels, that the keeper brings and takes away again (what a hand holds has to have been made before it): it hangs from the frame, and has a tip of copper at either end
    let sw = k.bones.iter().position(|b| b.name == "dock.swing").unwrap_or(0) as Id;
    k.on(sw, |k| k.part("heel", [0.0, HEEL, 0.10], |k| {
        k.cube([0.0, 0.0, 0.03], [0.58, 0.045, 0.06], S::IRON);
        k.both(|k| { k.tube([0.27, 0.0, 0.03], [0.325, 0.0, 0.03], 0.036, 7, S::COPPER); k.beam([0.13, 0.0, 0.03], [0.10, 0.17, 0.02], 0.030, 0.030, S::STEEL); });
        k.tube([-0.11, 0.16, 0.02], [0.11, 0.16, 0.02], 0.026, 6, S::RUBBER);
    }));
    // ------------------------------------------------------------------ the keeper: one thin arm on the whole horn. It oils, it listens, it lays two fingers on whoever will not be still
    k.bare = true;
    let a = k.arm("keeper", [1.00 * w, 6.46, 0.62], [0.0, 0.0, -28.0], Size { upper: 2.16, fore: 2.12, heft: 0.105 }, Look::Insect, Tool::Claw(3, 0.15));
    k.at_home(a, [-0.72, 0.62, -0.78], [0.35, -0.9, -0.1]);
    k.bare = false;
    match s.variant {
        1 => { k.cube_r([-1.62 * w, 4.80, 0.86], [0.30, 0.20, 0.02], [0.0, 0.0, 5.0], S::ENAMEL).sign(F::Front, "11", 1, 0x7A2018); }
        2 => { k.tube([-1.62 * w, 5.55, 1.02], [-1.62 * w, 5.78, 1.02], 0.12, 9, S::COPPER); k.pipe(&[[-1.62 * w, 5.70, 1.02], [-1.40 * w, 6.02, 1.02], [-1.10 * w, 6.30, 0.80]], 0.022, 5, S::HOSE); }
        _ => {}
    }
    k.socket("in", [-1.1, RAIL, -0.9], [0.77, 0.0, 0.63]);
    k.socket("out.0", [-2.8, RAIL, -0.5], [-1.0, 0.0, 0.0]);
}
/// How far under the joint of the frame's swinging part the iron for their heels is.
const HEEL: f32 = -2.34;

/// Whatever of it follows from how far the yoke is over: the wheel, the leaves, what flashes at them.
fn goes_with(rig: &Rig, p: &mut Pose, b: f32, held: bool) {
    let (n, u) = (b.floor(), b - b.floor());
    // (it stands, and then there is half a tooth all at once; with the motor every other one a little late)
    let late = if held || n as i32 % 2 == 0 { 0.0 } else { 0.13 };
    let went = n + ease((u - late) / 0.10) - ease((u - late - 0.10) / 0.12) * 0.12 * (1.0 - ease((u - late - 0.22) / 0.2));
    p.turn(rig.bone("escape"), Vec3::NEG_Z, (went * 180.0 / TEETH as f32).rem_euclid(360.0));
    let deg = if held { swing(b) } else { 0.0 };
    for (leaf, lamp, q) in [("leaf.l", "spark.l", 1.0f32), ("leaf.r", "spark.r", -1.0)] {
        let far = ((deg * q - FAR * 0.90) / (FAR * 0.10)).max(0.0);
        p.turn(rig.bone(leaf), Vec3::NEG_Z, q * 7.0 * far);
        // (by that one listens to it: `heard.rs`)
        p.turn(rig.bone(lamp), Vec3::NEG_Z, 7.0 * far);
        let i = super::foundry::lamp_on(rig, lamp);
        // (at the even beats they are at -x)
        let on = if (n as i32).rem_euclid(2) == 0 { q < 0.0 } else { q > 0.0 };
        p.lamp[i] *= if held && on { after(u, 0.16) } else { 0.0 };
    }
}

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64, n.clock);
    idle::knows(rig, p, n, [[-1.3, 2.4, -1.5], [1.3, 5.6, -0.35]]);
    let b = beat(n);
    let held = n.t.is_some() || n.state > 0.5;
    p.turn(rig.bone("tongue"), Vec3::Z, if held { swing(b) } else { limps(b) });
    goes_with(rig, p, b, held);
    // ---- the frame hangs a little behind what bears it; and with nobody in it there is none
    let sw = rig.bone("dock.swing") as usize;
    for (i, q) in ["cuff.l", "cuff.r", "loop.l", "loop.r"].into_iter().enumerate() { p.turn(rig.bone(&format!("dock.{q}")), Vec3::X, 4.0 * stir(c * 0.9, s ^ (20 + i as u64))); }
    p.turn[sw] = Quat::from_rotation_z((-1.6 * (b * PI).sin()).to_radians()) * Quat::from_rotation_x((0.5 * stir(c * 0.4, s ^ 3)).to_radians());
    if let Some(l) = rig.lamps.iter().position(|l| l.bone as usize == sw) { p.lamp[l] = if held { 1.0 - 0.5 * after(b - b.floor(), 0.3) } else { 0.0 }; }
    if !held { for x in ["dock.frame", "heel"] { p.grow[rig.bone(x) as usize] = Vec3::splat(GONE); } }
    if held { p.slide(rig.bone("bolt"), Vec3::Z * 0.20); }
    // ---- the finger of the motor lies on the strap and pushes it, or hangs down
    let lamp = super::foundry::lamp_on(rig, "glow.motor");
    let a = if held { -64.0 + 0.8 * stir(c * 0.3, s ^ 8) } else { prods(rig, limps(b)) };
    p.turn(rig.bone("prod"), Vec3::Z, a);
    p.lamp[lamp] *= if held { 0.0 } else { 0.35 + 0.65 * after(b.rem_euclid(2.0), 0.5) };
    p.lamp[super::foundry::lamp_on(rig, "glow.face")] *= if held { 1.0 } else { 0.35 };
    // ---- the weight on the screw trembles at every beat, and creeps
    p.slide(rig.bone("bob"), Vec3::Y * (0.05 * stir(c * 0.05, s ^ 4) - 0.004 * after(b - b.floor(), 0.4)));
    p.turn(rig.bone("bob"), Vec3::Y, 200.0 * stir(c * 0.05, s ^ 4));
    p.turn(rig.bone("trip"), Vec3::Z, 0.8 * stir(c * 0.5, s ^ 5));
    p.slide(rig.bone("ring"), Vec3::new(0.05 * stir(c * 0.4, s ^ 6), 0.0, 0.04 * stir(c * 0.35, s ^ 7)));
    if n.t.is_none() {
        idle::acts(rig, sp, p, n, "regulator", secs(14.0), &|q, i| act(q, rig, i));
        idle::notices(rig, sp, p, n, "regulator", &|q| notice(q, rig));
    }
}
/// How the finger of the motor has to stand to touch the yoke, when that is so many degrees over.
fn prods(rig: &Rig, deg: f32) -> f32 {
    let at = rig.bones[rig.bone("prod") as usize].rest.translation;
    let (sn, c) = deg.to_radians().sin_cos();
    // (the strap at the motor's side, by its middle)
    let (x, y) = (-0.36f32, -0.20f32);
    let to = [x * c - y * sn, PIVOT + x * sn + y * c];
    (to[1] - at.y).atan2(to[0] - at.x).to_degrees()
}

/// A drop of oil for the pivot; a hand laid on the horn, to feel whether it is even; a turn of the screw. It goes on under whatever else there is.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let mut h = s.hand_at(rig.arm("keeper"), 0.3);
    keeps(s, rig, &mut h, i % 3);
    s.end(secs(14.0));
}
/// One of the small things that the keeper does.
fn keeps(s: &mut Score, rig: &Rig, h: &mut Hand, which: u64) {
    match which {
        0 => {
            // (it dabs at the bearing, twice, and looks at its fingers)
            let at = Spot::at([0.10, PIVOT + 0.12, -0.30]);
            s.point(h, Way::Dir(Vec3::new(-0.4, -0.7, 0.5)), 0.6);
            s.open(h, 0.1, 0.4, Ease::Soft);
            s.to(h, at.off([0.10, 0.22, -0.16]), 1.5, Ease::Stalk);
            for _ in 0..2 { s.to(h, at, 0.35, Ease::Soft); s.wait(h, 0.25); s.fx(h.t, 0.5, Fx::Oil, at, [0.0, -1.0, 0.0], 0.25); s.to(h, at.off([0.06, 0.14, -0.10]), 0.4, Ease::Soft); }
            s.sound(h.t, "arm.mill.drip", at, 0.4, 1.2);
            s.home(h, 1.5);
        }
        1 => {
            // (the weight goes round by a notch, and back by half of one)
            let bob = rig.bone("bob");
            let at = Spot::on(bob, [0.16, -0.20, -0.10]);
            s.point(h, Way::Dir(Vec3::new(-0.7, -0.4, 0.3)), 0.6);
            s.open(h, 0.6, 0.4, Ease::Soft);
            s.to(h, at.off([0.16, 0.10, -0.10]), 1.4, Ease::Soft);
            s.to(h, at, 0.5, Ease::Stalk);
            s.open(h, 0.25, 0.25, Ease::Snap);
            let e = s.go(bob, Dof::RY, h.t + 0.1, 0.55, 40.0, Ease::Notch(2));
            s.sound(h.t + 0.2, "arm.mill.ratchet", at, 0.35, 1.3);
            s.go(bob, Dof::RY, e + 0.5, 0.4, 24.0, Ease::Notch(1));
            s.go(bob, Dof::RY, e + 4.0, 3.0, 0.0, Ease::Soft);
            s.wait(h, 1.7);
            s.open(h, 0.7, 0.25, Ease::Out);
            s.home(h, 1.5);
        }
        _ => {
            // (two fingers on the axle, for four beats: is it even?)
            let at = Spot::at([0.24, PIVOT + 0.10, 0.18]);
            s.point(h, Way::Dir(Vec3::new(-0.9, -0.2, 0.2)), 0.6);
            s.open(h, 0.45, 0.4, Ease::Soft);
            s.to(h, at.off([0.22, 0.10, -0.04]), 1.4, Ease::Soft);
            s.to(h, at, 0.6, Ease::Soft);
            s.wait(h, secs(4.0));
            s.to(h, at.off([0.20, 0.16, -0.10]), 0.6, Ease::Soft);
            s.home(h, 1.4);
        }
    }
}
/// Somebody has come out on the balcony: it points down at them, and beats time for them with one finger, until they breathe with it.
fn notice(s: &mut Score, rig: &Rig) {
    let you = rig.bone("you.near");
    let mut h = s.hand(rig.arm("keeper"));
    s.point(&h, Way::To(Spot::on(rig.bone("you"), [0.0; 3])), 0.5);
    s.open(&h, 0.15, 0.4, Ease::Soft);
    s.to(&mut h, Spot::on(you, [0.25, 0.35, 0.45]), 1.6, Ease::Soft);
    for i in 0..6 { s.to(&mut h, Spot::on(you, [0.25, if i % 2 == 0 { 0.24 } else { 0.35 }, 0.42]), secs(0.3), Ease::Soft); s.wait(&mut h, secs(0.7)); }
    s.home(&mut h, 1.6);
    s.end(12.0);
}

// ------------------------------------------------------------------------------------------------ with somebody in it

/// Where the old lady is, seen from there, over the wheels: the fires are farther down, and whoever looks at those has their chin on their chest.
const FIRES: P3 = [0.0, -16.0, -56.0];

/// They go there and back from the beat at `t` on, `many` beats long. At an even beat of the house they are at -x.
fn goes(s: &mut Score, rig: &Rig, j: &Job, t: f32, many: i32) -> f32 {
    let b = rig.bone("tongue");
    let n = (first(j) + t / BEAT).round() as i32;
    for i in 0..many { let to = if (n + i + 1) % 2 == 0 { -FAR } else { FAR }; s.go(b, Dof::RZ, t + secs(i as f32), BEAT * 0.9995, to, Ease::Sway); }
    t + secs(many as f32)
}
/// At every beat from `t` to `end` the iron touches a leaf: one hears it, it flashes, and they blink.
fn touches(s: &mut Score, rig: &Rig, j: &Job, t: f32, end: f32) {
    let mut q = next(j, t, 1.0, 0.0);
    while q <= end + 0.01 {
        let even = ((first(j) + q / BEAT).round() as i32).rem_euclid(2) == 0;
        let at = Spot::on(rig.bone(if even { "spark.r" } else { "spark.l" }), [0.0; 3]);
        s.sound(q, "arm.mill.tock", at, 0.75, if even { 1.0 } else { 0.89 });
        let much = s.dice.range(0.20, 0.45);
        s.fx(q, 0.09, Fx::Arc, at, [if even { 1.0 } else { -1.0 }, 0.6, -0.4], much);
        if j.awake && s.dice.chance(0.4) { for e in 0..2 { s.lid(0, e, q + 0.02, 0.05, Some(0.15)); s.lid(0, e, q + 0.10, 0.14, None); } }
        q += BEAT;
    }
}
/// What somebody says who hangs there: on every seventh swing, counted by the house, so that whoever listens knows when.
fn sevenths(s: &mut Score, j: &Job, t: f32, end: f32) {
    let mut q = next(j, t, 14.0, 0.0);
    while q < end - 1.5 {
        if j.awake {
            s.say(q + 0.15, Voice::Victim, "seventh");
            s.sees(0, q - 0.3, Some(if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([0.8, -5.5, -4.0]) }));
            s.sees(0, q + 3.4, Some(Spot::at(FIRES)));
        } else if s.dice.chance(0.5) { s.say(q + 0.4, Voice::Watcher, "seventh"); }
        q += secs(14.0);
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = Berth::of(rig);
    if j.option == 4 || j.has & 2 == 0 {
        // ---- nobody hangs there. The keeper lays a finger on the motor, as if that would help
        d.none(&mut s);
        s.set(rig.bone("heel"), Dof::Size, -1.0);
        by_motor(&mut s, rig, j);
        return s.done();
    }
    match j.option { 1 => is_hung(&mut s, rig, j, &d), 2 => is_taken_off(&mut s, rig, j, &d), 3 => slips(&mut s, rig, j, &d), _ => beats_time(&mut s, rig, j, &d) }
    s.done()
}

/// Sixty-four beats of a day. Nothing is done to them but that; and the keeper sees to it that it stays so.
fn beats_time(s: &mut Score, rig: &Rig, j: &Job, d: &Berth) {
    d.holds(s, rig, j, 0.0, 0.0);
    let calm = 0.06 + 0.10 * j.fight;
    s.fight(0, 0.0, 0.1, calm);
    s.sees(0, 0.0, Some(Spot::at(FIRES)));
    let end = secs(64.0);
    touches(s, rig, j, 0.0, end - 0.05);
    sevenths(s, j, 0.5, end);
    let mut h = s.hand(rig.arm("keeper"));
    // ---- somebody who is afraid, or angry, moves a foot; and then they hang a hair out of true, until two fingers have been laid on them
    let mut kinds: Vec<u64> = vec![0, 1, 2];
    s.dice.shuffle(&mut kinds);
    let moves = if j.awake && s.dice.chance(0.25 + 0.7 * j.fight) { s.dice.int(0, 2) } else { 9 };
    for i in 0..3 {
        h.t = h.t.max(secs(3.0 + 20.0 * i as f32) + s.dice.range(0.0, 2.0));
        if i == moves {
            let t = next(j, h.t, 2.0, 0.6);
            let foot = if s.dice.chance(0.5) { J::KneeL } else { J::KneeR };
            s.fight(0, t, 0.3, (0.35 + 0.6 * j.fight).min(1.0));
            s.pin(0, foot, t, 0.3, Spot::on(d.swing, [if foot == J::KneeL { -0.10 } else { 0.10 }, -1.74, -0.24]), 0.6, Ease::Snap);
            // (the frame turns about itself by that, a little farther each time)
            s.go(d.swing, Dof::RY, t, secs(1.0), 5.0, Ease::Soft);
            s.go(d.swing, Dof::RY, t + secs(1.0), secs(1.0), -9.0, Ease::Sway);
            s.go(d.swing, Dof::RY, t + secs(2.0), secs(1.0), 11.0, Ease::Sway);
            s.go(d.swing, Dof::RY, t + secs(3.0), secs(1.0), -8.0, Ease::Sway);
            s.cue(t + 0.2, What::Dread(0.4));
            s.sound(t + 0.1, "arm.mill.chain", Spot::On(d.swing, Vec3::ZERO), 0.5, 1.2);
            stills(s, rig, j, d, &mut h, t + secs(2.0), foot, calm);
        } else { keeps(s, rig, &mut h, kinds[i as usize]); }
    }
    s.home(&mut h, 1.0);
    s.end(end);
    s.deed(end - 0.01, Deed::Keep);
}
/// Two fingers are laid on somebody's shoulder, or on the crown of their head if one likes that sort of thing, and stay there until they hang still.
#[allow(clippy::too_many_arguments)]
fn stills(s: &mut Score, rig: &Rig, j: &Job, d: &Berth, h: &mut Hand, t: f32, foot: J, calm: f32) {
    h.t = h.t.max(t - 0.9);
    // (from in front, for their arms are over their heads: and measured from the trunk, for a shoulder turns with its arm)
    let k = j.tall / 1.65;
    let at = Spot::limb(J::Chest, [0.235 * k, 0.15 * k, -0.07]);
    s.point(h, Way::Dir(Vec3::new(-0.12, -0.60, 0.79)), 0.5);
    s.open(h, 0.35, 0.3, Ease::Soft);
    s.to(h, at.off([0.14, 0.20, -0.42]), 1.0, Ease::Stalk);
    s.to(h, at, 0.4, Ease::Soft);
    let on = h.t;
    s.sound(on, "arm.mill.finger", at, 0.4, 0.9);
    s.go(d.swing, Dof::RY, on, secs(1.5), 0.0, Ease::Soft);
    s.pin(0, foot, on + 0.3, 0.8, Spot::on(d.swing, [if foot == J::KneeL { -0.10 } else { 0.10 }, -1.74, -0.24]), 0.0, Ease::Soft);
    s.fight(0, on + 0.2, 1.2, calm * 0.5);
    s.sees(0, on + 0.2, Some(Spot::On(rig.arms[h.arm].tool, Vec3::ZERO)));
    if j.awake { s.say(on + 0.8, Voice::Victim, "still"); }
    let stays = secs(3.0) + 3.0 * j.cruel;
    s.wait(h, stays);
    s.sees(0, h.t, Some(Spot::at(FIRES)));
    s.fight(0, h.t, 2.0, calm);
    s.to(h, at.off([0.16, 0.16, -0.45]), 0.5, Ease::Out);
    s.home(h, 1.4);
}

/// The way they come, from the great wheel, and the way they go, to the first pier: from the middle of the piece of rail.
const COMES: [P3; 3] = [[-1.1, 0.0, -0.9], [-0.55, 0.0, -0.22], [0.0, 0.0, 0.0]];
const GOES: [P3; 3] = [[0.0, 0.0, 0.0], [-0.8, 0.0, 0.0], [-2.8, 0.0, -0.5]];

/// The motor is told to leave off, the yoke is bolted, they roll into it. The iron is hung to their heels. Then they are drawn to one side, as one does with any pendulum, and held there; and let go on the beat.
fn is_hung(s: &mut Score, rig: &Rig, j: &Job, d: &Berth) {
    let (tongue, heel, bolt, prod) = (rig.bone("tongue"), rig.bone("heel"), rig.bone("bolt"), rig.bone("prod"));
    for b in [tongue, bolt, prod, heel] { s.mine(b); }
    let face = super::foundry::lamp_on(rig, "glow.face");
    s.lamp(face, 0.0, 0.01, 0.4);
    // ---- what the motor was about; it is caught, and the bolt goes in
    let t0 = 0.0;
    s.set(prod, Dof::RZ, -10.0);
    s.go(prod, Dof::RZ, t0, 1.0, -64.0, Ease::Soft);
    s.set(tongue, Dof::RZ, 3.0);
    s.go(tongue, Dof::RZ, t0, 0.9, -1.2, Ease::Soft);
    let t = s.go(tongue, Dof::RZ, t0 + 0.9, 0.7, 0.0, Ease::Soft);
    s.set(bolt, Dof::Z, 0.20);
    s.go(bolt, Dof::Z, t, 0.2, 0.0, Ease::Hit);
    s.sound(t + 0.2, "arm.mill.latch", Spot::On(bolt, Vec3::ZERO), 0.6, 0.9);
    s.set(heel, Dof::Size, -1.0);
    // ---- they come
    let long = s.dice.range(2.6, 3.4) + 0.8 * j.cruel;
    let t = d.comes(s, rig, j, long.max(t + 0.6), &COMES, [140.0, 0.0], Ease::Oil);
    d.sways(s, t, 4.0);
    s.lamp(face, t - 0.8, 1.6, 1.15);
    s.sees(0, 0.4, Some(Spot::at([0.0, 6.6, -2.2])));
    if j.awake { s.say(t + 0.4, Voice::Victim, "hung"); }
    s.sees(0, t + 0.6, Some(Spot::at(FIRES)));
    // ---- the keeper has the iron in its fingers, shows it to them, and stoops with it
    let mut h = s.hand_at(rig.arm("keeper"), t - 1.0);
    let hand = Spot::On(rig.arms[h.arm].tool, Vec3::NEG_Y * 0.18);
    s.rides(rig, heel, 0.0, 0.0, hand, Quat::from_rotation_x(PI * 0.5), Ease::Line, [0.0; 3]);
    s.go(heel, Dof::Size, h.t - 0.3, 0.3, 0.0, Ease::Out);
    s.open(&h, 0.1, 0.2, Ease::Snap);
    s.point(&h, Way::DOWN, 0.6);
    if j.cruel > 0.4 { s.to(&mut h, Spot::on(d.swing, [0.62, -0.98, -0.72]), 1.3, Ease::Soft); s.sees(0, h.t - 0.4, Some(Spot::On(heel, Vec3::ZERO))); let w = 0.4 + 0.8 * j.cruel; s.wait(&mut h, w); }
    let place = Spot::on(d.swing, [0.0, HEEL, 0.10]);
    s.over(&mut h, place.off([0.12, 0.06, -0.52]), 1.2, Ease::Soft, [0.40, 0.0, -0.30]);
    s.to(&mut h, place.off([0.0, 0.10, -0.30]), 0.4, Ease::Soft);
    s.sees(0, h.t - 0.5, Some(Spot::on(d.swing, [0.0, HEEL + 0.4, -1.3])));
    if s.dice.chance(0.4) {
        // (at the first go it slips off again, and is looked at)
        let o = s.dice.sign();
        s.to(&mut h, place.off([0.05 * o, 0.05, -0.15]), 0.45, Ease::Soft);
        s.sound(h.t, "arm.mill.tap", place, 0.6, 1.2);
        s.to(&mut h, place.off([0.16 * o, 0.02, -0.26]), 0.16, Ease::Out);
        s.wait(&mut h, 0.45);
        s.to(&mut h, place.off([0.0, 0.10, -0.30]), 0.35, Ease::Soft);
    }
    let e = s.returns(rig, heel, h.t, 0.7, Ease::Soft, [0.0; 3]);
    s.to(&mut h, place.off([0.0, 0.05, -0.12]), 0.7, Ease::Soft);
    s.sound(e, "arm.mill.clip", place, 0.6, 1.1);
    s.open(&h, 0.8, 0.2, Ease::Out);
    s.to(&mut h, place.off([0.15, 0.10, -0.40]), 0.5, Ease::Out);
    // ---- by the heels to one side: three beats; and there one is held, and nothing is done
    let t = next(j, h.t + 0.3, 1.0, 0.0);
    h.t = t - 0.5;
    s.open(&h, 0.8, 0.1, Ease::Soft);
    s.point(&h, Way::Dir(Vec3::new(-0.5, -0.6, 0.6)), 0.4);
    let grip = Spot::on(heel, [0.27, 0.05, -0.02]);
    s.to(&mut h, grip, 0.45, Ease::Soft);
    s.open(&h, 0.1, 0.1, Ease::Snap);
    if s.dice.chance(0.45) {
        // (the bolt sits fast, and has to be asked twice)
        s.go(bolt, Dof::Z, t - 0.84, 0.14, 0.07, Ease::Out);
        s.go(bolt, Dof::Z, t - 0.70, 0.14, 0.0, Ease::Snap);
        s.sound(t - 0.70, "arm.mill.stall", Spot::On(bolt, Vec3::ZERO), 0.4, 1.3);
    }
    s.go(bolt, Dof::Z, t - 0.2, 0.15, 0.20, Ease::Out);
    s.sound(t - 0.2, "arm.mill.unlatch", Spot::On(bolt, Vec3::ZERO), 0.6, 1.0);
    let aside = s.go(tongue, Dof::RZ, t, secs(3.0), -FAR, Ease::Oil);
    s.hum(t, secs(3.0), "arm.on.mill.strain", Spot::On(tongue, Vec3::ZERO), 0.35, 0.8);
    if j.awake { s.say(t + 0.8, Voice::Victim, "aside"); }
    s.sees(0, t + 0.3, Some(Spot::at([-2.4, 4.6, -3.0])));
    let holds = s.dice.int(0, 1) as f32 * 2.0;
    let go = next(j, aside + secs(1.0 + holds + (2.0 * j.cruel).round()), 2.0, 0.0);
    s.cue(go - secs(2.0), What::Dread(0.7));
    h.t = go - 0.05;
    s.open(&h, 1.0, 0.08, Ease::Out);
    s.to(&mut h, Spot::at([0.9, 3.2, -0.9]), 0.4, Ease::Out);
    s.home(&mut h, 1.6);
    let end = goes(s, rig, j, go, 12);
    touches(s, rig, j, go + 0.5, end - 0.05);
    s.sound(go, "arm.mill.let", Spot::On(tongue, Vec3::ZERO), 0.8, 0.9);
    if j.awake { s.say(go + secs(1.25), Voice::Victim, "first"); }
    s.sees(0, go - 0.9, Some(Spot::at(FIRES)));
    s.sees(0, go + secs(0.6), Some(Spot::at([1.2, 2.9, -1.6])));
    s.sees(0, go + secs(3.0), Some(Spot::at(FIRES)));
    s.fight(0, go + secs(2.0), secs(5.0), 0.08);
    s.end(end);
    s.deed(end - 0.01, Deed::Keep);
}

/// Their day is over. The keeper goes along with them for a bar, takes them by the yoke, and does not let them go again. The iron comes off. And the motor begins.
fn is_taken_off(s: &mut Score, rig: &Rig, j: &Job, d: &Berth) {
    let (tongue, heel, bolt, prod) = (rig.bone("tongue"), rig.bone("heel"), rig.bone("bolt"), rig.bone("prod"));
    for b in [tongue, bolt, prod] { s.mine(b); }
    d.holds(s, rig, j, 0.0, 0.0);
    s.fight(0, 0.0, 0.1, 0.10);
    s.sees(0, 0.0, Some(Spot::at(FIRES)));
    s.set(bolt, Dof::Z, 0.20);
    s.set(prod, Dof::RZ, -64.0);
    // (from wherever they are to the next beat, and then as many as it takes to come to an even one)
    let b = first(j);
    s.set(tongue, Dof::RZ, swing(b));
    let caught = next(j, secs(5.0), 2.0, 0.0);
    goes(s, rig, j, 0.0, (caught / BEAT).round() as i32);
    touches(s, rig, j, 0.4, caught);
    let misses = s.dice.chance(0.45);
    let mut h = s.hand_at(rig.arm("keeper"), caught - secs(if misses { 5.0 } else { 3.0 }));
    s.point(&h, Way::Dir(Vec3::new(-0.6, -0.7, 0.3)), 0.5);
    s.open(&h, 0.9, 0.4, Ease::Soft);
    let on = Spot::on(tongue, [0.34, -0.30, -0.10]);
    if misses {
        // (the first time its fingers close on nothing: they have gone past)
        s.to(&mut h, on.off([0.42, 0.10, -0.12]), secs(1.6), Ease::Soft);
        h.t = caught - secs(2.0) - 0.10;
        s.to(&mut h, on.off([0.22, 0.02, -0.10]), 0.16, Ease::In);
        s.open(&h, 0.0, 0.08, Ease::Snap);
        s.sound(h.t + 0.08, "arm.mill.snap", Spot::On(rig.arms[h.arm].tool, Vec3::ZERO), 0.5, 1.4);
        s.wait(&mut h, 0.25);
        s.open(&h, 0.9, 0.3, Ease::Soft);
        s.to(&mut h, on.off([0.30, 0.10, -0.12]), 0.6, Ease::Soft);
    } else {
        s.to(&mut h, on.off([0.30, 0.10, -0.12]), secs(2.0), Ease::Soft);
    }
    h.t = caught - 0.25;
    s.to(&mut h, on, 0.25, Ease::Soft);
    s.open(&h, 0.0, 0.1, Ease::Snap);
    s.sound(caught, "arm.mill.taut", on, 0.7, 0.9);
    s.sees(0, caught + 0.2, Some(Spot::On(rig.arms[h.arm].tool, Vec3::ZERO)));
    // ---- held there for a beat, in which one hears what it is like without; and let down
    let t = s.go(tongue, Dof::RZ, caught + secs(1.0), secs(2.5), 0.0, Ease::Oil);
    if j.awake { s.say(caught + secs(1.2), Voice::Victim, "caught"); }
    s.go(bolt, Dof::Z, t, 0.2, 0.0, Ease::Hit);
    s.sound(t + 0.2, "arm.mill.latch", Spot::On(bolt, Vec3::ZERO), 0.6, 0.9);
    // ---- the iron comes off
    h.t = t + 0.2;
    s.open(&h, 0.8, 0.2, Ease::Out);
    let place = Spot::on(d.swing, [0.0, HEEL + 0.05, -0.02]);
    // (round their legs, and to it from in front)
    s.over(&mut h, place.off([0.14, 0.02, -0.52]), 1.1, Ease::Soft, [0.45, 0.0, -0.30]);
    s.to(&mut h, place, 0.35, Ease::Soft);
    s.open(&h, 0.0, 0.15, Ease::Snap);
    s.wait(&mut h, 0.25);
    if s.dice.chance(0.45) {
        // (it has grown fast in that one day)
        for i in 0..2 {
            s.to(&mut h, place.off([0.0, -0.05, -0.04]), 0.16, Ease::In);
            s.sound(h.t, "arm.mill.strain", place, 0.4, 1.2 + 0.1 * i as f32);
            s.to(&mut h, place, 0.22, Ease::Soft);
        }
    }
    s.sound(h.t, "arm.mill.unclip", place, 0.6, 1.0);
    let hand = Spot::On(rig.arms[h.arm].tool, Vec3::NEG_Y * 0.18);
    s.rides(rig, heel, h.t, 0.25, hand, Quat::from_rotation_x(PI * 0.5), Ease::Soft, [0.0; 3]);
    let off = h.t;
    s.to(&mut h, place.off([0.14, 0.0, -0.50]), 0.3, Ease::Out);
    s.over(&mut h, Spot::at([1.15, 5.4, -0.45]), 1.1, Ease::Soft, [0.3, 0.0, -0.3]);
    s.go(heel, Dof::Size, h.t, 0.3, -1.0, Ease::In);
    s.home(&mut h, 1.0);
    // ---- and off, to the left, and they go on swaying though nothing moves them any more
    let t = off + 0.5;
    s.fight(0, t, 0.6, 0.35 + 0.4 * j.fight);
    for i in 0..5 { s.go(d.swing, Dof::RZ, t + secs(i as f32), BEAT * 0.9995, [3.0, -3.4, 3.2, -2.8, 2.4][i], Ease::Sway); }
    let e = d.rolls(s, t, secs(4.4), &GOES, [0.0, 96.0], Ease::In);
    d.takes_away(s, rig, e);
    begins_to_limp(s, rig, j, e + 0.3);
}
/// The finger of the motor comes up, finds the yoke, and pushes. The last of a score after which nobody hangs there.
fn begins_to_limp(s: &mut Score, rig: &Rig, j: &Job, t: f32) {
    let (tongue, bolt, prod) = (rig.bone("tongue"), rig.bone("bolt"), rig.bone("prod"));
    s.go(bolt, Dof::Z, t, 0.2, 0.20, Ease::Out);
    let on = next(j, t + 0.9, 2.0, 0.0);
    s.go(prod, Dof::RZ, t + 0.2, on - t - 0.2, prods(rig, 0.0), Ease::Notch(3));
    s.sound(t + 0.2, "arm.mill.relay", Spot::On(prod, Vec3::ZERO), 0.6, 0.8);
    // (it takes it some time to get as far as it means to; and it is never quite right)
    const LONG: f32 = 1.13;
    let mut q = on;
    for i in 0..6 {
        let far = FAR * 0.72 * [0.45, 0.62, 0.80, 0.92, 1.0, 1.0][i];
        let (one, to) = if i % 2 == 0 { (LONG, far) } else { (2.0 - LONG, -far) };
        s.go(tongue, Dof::RZ, q, secs(one), to, Ease::Line);
        s.go(prod, Dof::RZ, q, secs(one), prods(rig, to), Ease::Line);
        s.sound(q + secs(one), "arm.mill.relay", Spot::On(prod, Vec3::ZERO), 0.45, if i % 2 == 0 { 0.9 } else { 1.1 });
        q += secs(one);
    }
    s.hum(on, q - on, "arm.on.mill.clockwork", Spot::On(prod, Vec3::ZERO), 0.4, 0.7);
    s.say(q - secs(3.0), Voice::Watcher, "motor");
    s.end(q);
}

/// Somebody on the balcony has a long hook. The ring comes down, the finger over them knocks the weight off its thread, and it runs down the screw; they go faster, and crooked; the yoke tips, and they roll out of it.
fn slips(s: &mut Score, rig: &Rig, j: &Job, d: &Berth) {
    let (tongue, heel, bolt, prod, bob, ring, trip) = (rig.bone("tongue"), rig.bone("heel"), rig.bone("bolt"), rig.bone("prod"), rig.bone("bob"), rig.bone("ring"), rig.bone("trip"));
    for b in [tongue, bolt, prod, bob, trip, ring] { s.mine(b); }
    d.holds(s, rig, j, 0.0, 0.0);
    s.fight(0, 0.0, 0.1, 0.12);
    s.sees(0, 0.0, Some(Spot::at(FIRES)));
    s.set(bolt, Dof::Z, 0.20);
    s.set(prod, Dof::RZ, -64.0);
    s.set(tongue, Dof::RZ, swing(first(j)));
    let at = next(j, secs(3.0), 2.0, 0.0);
    goes(s, rig, j, 0.0, (at / BEAT).round() as i32);
    touches(s, rig, j, 0.4, at);
    // ---- twice it is only drawn at, and nothing happens
    let below = Spot::On(ring, Vec3::ZERO);
    s.go(ring, Dof::Y, at - 2.4, 0.35, -PULL * 0.45, Ease::Soft);
    s.go(trip, Dof::RZ, at - 2.4, 0.35, -7.0, Ease::Soft);
    s.go(ring, Dof::Y, at - 1.9, 0.4, 0.0, Ease::Snap);
    s.go(trip, Dof::RZ, at - 1.9, 0.4, 0.0, Ease::Snap);
    s.sound(at - 2.1, "arm.mill.cord", below, 0.5, 1.0);
    s.sees(0, at - 2.0, Some(below));
    if j.awake { s.say(at - 1.6, Voice::Victim, "slip"); }
    s.go(ring, Dof::Y, at - 0.5, 0.5, -PULL, Ease::In);
    s.go(trip, Dof::RZ, at - 0.35, 0.35, -22.0, Ease::In);
    s.sound(at, "arm.mill.crack", Spot::On(bob, Vec3::ZERO), 0.7, 1.2);
    s.cue(at, What::Jolt(0.15));
    // ---- the weight runs down its thread, round and round, on to the hub
    let down = s.go(bob, Dof::Y, at, secs(1.0), -1.02, Ease::Drop);
    s.go(bob, Dof::RY, at, secs(1.0), 1900.0, Ease::Drop);
    s.sound(at + 0.1, "arm.mill.zing", Spot::On(bob, Vec3::ZERO), 0.6, 0.8);
    s.sound(down, "arm.mill.clang", Spot::On(tongue, Vec3::ZERO), 0.9, 0.8);
    s.cue(down, What::Jolt(0.25));
    s.fx(down, 0.25, Fx::Sparks, Spot::on(tongue, [0.0, 0.2, -0.1]), [0.3, 0.6, -0.7], 0.8);
    // ---- and now there is nothing that says how fast: each time they go sooner, and farther, and turn
    let mut q = at;
    let far = [FAR, 13.5, -15.0, 16.5, -13.0, 10.0, -6.5, -9.5];
    let long = [0.95f32, 0.86, 0.78, 0.74, 0.80, 0.72, 0.66, 0.9];
    for i in 0..8 {
        let v = far[i] * if i == 0 { 1.0 } else { s.dice.range(0.92, 1.06) };
        s.go(tongue, Dof::RZ, q, secs(long[i]), v, Ease::Sway);
        q += secs(long[i]);
        let side = if v < 0.0 { "leaf.r" } else { "leaf.l" };
        if i < 6 {
            // (they strike the leaves, and do not touch them any more)
            let at = Spot::on(rig.bone(side), [0.0, 0.34, -0.2]);
            s.sound(q, "arm.mill.tock", at, 0.8, 1.1 + 0.04 * i as f32);
            s.fx(q, 0.3, Fx::Sparks, at, [if v < 0.0 { 1.0 } else { -1.0 }, 0.7, -0.5], 0.7);
            s.go(rig.bone(side), Dof::RZ, q - 0.08, 0.10, if v < 0.0 { 26.0 } else { -26.0 }, Ease::Hit);
            s.go(rig.bone(side), Dof::RZ, q + 0.05, 0.7, 0.0, Ease::Snap);
        }
        s.go(d.swing, Dof::RY, q - secs(0.6), secs(0.7), [8.0, -14.0, 18.0, -20.0, 14.0, -8.0, 4.0, 0.0][i], Ease::Sway);
    }
    s.fight(0, at, 0.5, if j.awake { 0.9 } else { 0.0 });
    s.cue(at + 1.0, What::Dread(0.6));
    s.sees(0, at + 0.4, Some(Spot::At(if j.at != Vec3::ZERO { j.at } else { Vec3::new(0.8, -5.5, -4.0) })));
    let mut h = s.hand_at(rig.arm("keeper"), at + 0.6);
    // (the keeper snatches after them, and has nothing in its fingers)
    s.point(&h, Way::Dir(Vec3::new(-0.6, -0.7, 0.2)), 0.3);
    s.open(&h, 1.0, 0.2, Ease::Snap);
    for i in 0..3 { s.to(&mut h, Spot::on(tongue, [0.50, -0.30 + 0.1 * i as f32, -0.20]), 0.6, Ease::Stalk); s.open(&h, 0.0, 0.1, Ease::Snap); s.sound(h.t + 0.1, "arm.mill.snap", Spot::On(rig.arms[h.arm].tool, Vec3::ZERO), 0.5, 1.4); s.wait(&mut h, 0.2); s.open(&h, 1.0, 0.2, Ease::Out); s.to(&mut h, Spot::at([0.95, 5.3, -0.55]), 0.5, Ease::Out); }
    s.home(&mut h, 1.6);
    // ---- it has tipped to -x, and they roll out of it by themselves
    s.sound(q, "arm.mill.unhook", Spot::On(d.piece, Vec3::ZERO), 0.8, 0.8);
    s.go(heel, Dof::RX, q - 0.4, 0.4, 70.0, Ease::Drop);
    let e = d.rolls(s, q, secs(2.8), &GOES, [0.0, 96.0], Ease::In);
    d.takes_away(s, rig, e);
    s.go(heel, Dof::Size, e, 0.01, -1.0, Ease::Line);
    // ---- what is left goes on for a while, lighter; and then the motor has it
    let mut t = e;
    for v in [7.0f32, -5.0, 3.0, -1.0, 0.0] { t = s.go(tongue, Dof::RZ, t, secs(0.7), v, Ease::Sway); }
    s.go(bob, Dof::Y, t, 0.6, -0.9, Ease::Soft);
    begins_to_limp(s, rig, j, t);
}

/// With nobody in it.
fn by_motor(s: &mut Score, rig: &Rig, j: &Job) {
    let (tongue, prod) = (rig.bone("tongue"), rig.bone("prod"));
    // (this is what it does by itself when nobody hangs there; while a score runs the habit thinks that somebody does)
    for b in [tongue, prod] { s.mine(b); }
    let end = secs(32.0);
    const LONG: f32 = 1.13;
    let b = first(j).rem_euclid(2.0);
    s.set(tongue, Dof::RZ, limps(b));
    s.set(prod, Dof::RZ, prods(rig, limps(b)));
    let mut n = -b;
    while n < 32.0 {
        for (from, to, far) in [(0.0, LONG, FAR * 0.72), (LONG, 2.0, -FAR * 0.72)] {
            let (a, e) = (secs(n + from), secs(n + to));
            if e <= 0.02 || a >= end { continue; }
            let from = a.max(0.0);
            s.go(tongue, Dof::RZ, from, e - from, far, Ease::Line);
            s.go(prod, Dof::RZ, from, e - from, prods(rig, far), Ease::Line);
            s.sound(e.min(end), "arm.mill.relay", Spot::On(prod, Vec3::ZERO), 0.45, if far > 0.0 { 0.9 } else { 1.1 });
        }
        n += 2.0;
    }
    s.hum(0.0, end, "arm.on.mill.clockwork", Spot::On(prod, Vec3::ZERO), 0.4, 0.7);
    let mut h = s.hand_at(rig.arm("keeper"), secs(2.0));
    let at = Spot::on(prod, [0.45, 0.10, -0.02]);
    s.point(&h, Way::Dir(Vec3::new(-0.8, -0.6, 0.1)), 0.6);
    s.open(&h, 0.4, 0.4, Ease::Soft);
    s.to(&mut h, at.off([0.2, 0.25, -0.15]), 1.8, Ease::Soft);
    s.to(&mut h, at, 0.6, Ease::Soft);
    s.wait(&mut h, secs(6.0));
    s.to(&mut h, at.off([0.15, 0.30, -0.20]), 0.5, Ease::Out);
    // (and then it beats time itself, with one finger, for nobody)
    let q = Spot::at([0.62, 5.1, -0.70]);
    s.to(&mut h, q, 1.6, Ease::Soft);
    let mut t = next(j, h.t, 1.0, 0.0);
    while t < end - secs(6.0) { h.t = t - 0.30; s.to(&mut h, q.off([0.0, -0.13, 0.0]), 0.30, Ease::In); s.to(&mut h, q, 0.45, Ease::Out); t += BEAT; }
    s.home(&mut h, 1.6);
    s.say(secs(9.0), Voice::Watcher, "motor");
    s.deed(end * 0.5, Deed::Serve(0));
    s.end(end);
}

/// How somebody hangs there between two jobs, for as long as the house keeps them (`Now::state` over a half): for whoever draws it. `f`: where its parts are just now.
pub fn keeps_them(rig: &Rig, f: &crate::rig::Frame, tall: f32, awake: bool) -> crate::body::Held {
    let d = Berth::of(rig);
    let j = Job { tall, ..Default::default() };
    let at = |s: Spot| match s { Spot::On(b, p) => f.bones[b as usize] * glam::Affine3A::from_translation(p), _ => glam::Affine3A::IDENTITY };
    let mut h = crate::body::Held { seat: at(d.seat(rig, &j)), fight: if awake { 0.08 } else { 0.0 }, sees: Some(FIRES.into()), ..Default::default() };
    for (w, b, k) in [(J::WristL, d.cuffs[0], 1.0), (J::WristR, d.cuffs[1], 1.0), (J::AnkleL, d.loops[0], 0.7), (J::AnkleR, d.loops[1], 0.7)] { h.pins.push((w, f.bones[b as usize].translation.into(), k)); }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They are at the one side at every even beat and at the other at every odd one, whether it is a job or what it does by itself, and whatever beat it began on.
    #[test]
    fn whoever_hangs_there_is_the_beat() {
        let spec = Spec::default();
        let rig = MAKE.bones(&spec);
        let b = rig.bone("tongue") as usize;
        for (from, option) in [(0u32, 0u8), (7, 0), (4095, 0), (3, 1), (8, 1), (5, 2), (12, 3)] {
            let j = Job { option, seed: from as u64 + 3, has: 63, tall: 1.65, awake: true, beat: from, ..Default::default() };
            let s = score(&rig, &spec, &j);
            // (as long as nobody has hold of them)
            let off = s.cues.iter().find(|c| matches!(c.what, What::Sound("arm.mill.crack", ..))).map_or(f32::MAX, |c| c.t);
            let when: Vec<f32> = s.cues.iter().filter(|c| c.t < off && matches!(c.what, What::Sound("arm.mill.tock", ..))).map(|c| c.t).take(6).collect();
            assert!(when.len() >= 2, "{option}");
            for t in when {
                let n = first(&j) + t / BEAT;
                assert!((n - n.round()).abs() < 1e-2, "{option}, {from}: it touches at beat {n}");
                let mut p = rig.still();
                habit(&rig, &spec, &mut p, &Now { t: Some(t), beat: 4096.0 + n as f64, run: t, clock: t, rate: 1.0, ..Default::default() });
                s.pose(&mut p, t);
                let x = p.turn[b].to_axis_angle();
                let deg = x.1.to_degrees() * x.0.z.signum();
                let want = if n.round() as i64 % 2 == 0 { -FAR } else { FAR };
                assert!((deg - want).abs() < 0.4, "{option}, {from}: at beat {n} they are {deg} over");
            }
        }
    }
}
