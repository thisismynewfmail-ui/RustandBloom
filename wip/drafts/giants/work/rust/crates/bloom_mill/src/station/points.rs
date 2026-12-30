//! The Pointsman. Under the two wheels, on a mast, in a cage of ribs that one can see from everywhere, hangs somebody who was a signalman, on a hook at the nape as a coat hangs. He has no legs, for he goes
//! nowhere; he has eight arms, for there are eight gates. Whoever hangs on the wheels goes round over his head until he says who goes next and where to. He has a dial that shows how many hang there, and a bell.
//! (Its floor is at +15 or whatever the house says; run by a head, `neck.0`.)
//!
//! It takes nobody. `Job::place`: which gate it is about, 0 .. 7, as they stand in [`GATES`]. `gate.0` .. `gate.7`: where each of his wires leaves the cage, and which way it goes from there. `Now::state`: how many
//! hang on the wheels, as a share of all the hooks there are.
//!
//! What it does (`Deed`): `call`: `Serve(0)`, on the beat on which the lever goes over; `all`: `Serve(1)`; `ask`: `Ask`, `Serve(0)`; `bell`: `Serve(2)`; `dial`: `Serve(3)`.

use super::foundry::lamp_on;
use super::tower_kit::*;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Voice, What};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "points",
    name: "the Pointsman",
    sort: Sort::Station,
    room: [4.0, 4.0, 4.6],
    options: &[
        Choice { id: "call", name: "Call one", about: "A lever goes over, and up there a hook lets go of the ring.", takes: takes::NOTHING },
        Choice { id: "all", name: "All at once", about: "Eight levers, on one beat. He likes that; it does not happen often.", takes: takes::NOTHING },
        Choice { id: "ask", name: "You, or the other one?", about: "He stops at two who hang side by side, and asks them.", takes: takes::NOTHING },
        Choice { id: "bell", name: "Something has been sold", about: "He rings the bell under the roof. Everybody who hangs there looks up.", takes: takes::NOTHING },
        Choice { id: "dial", name: "Set the dial", about: "So many are to hang there. Below that he calls only the oldest.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.4, 22.0, -2.0, 9.5],
};
use Temper::*;
use Voice::{Head, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Head, "call", Any, "You, please. Yes. You."),
    l(Head, "call", Exact, "Hook thirty-one. An hour and four minutes. Your turn."),
    l(Head, "call", Fond, "You've been patient. You next. Mind the gap."),
    l(Head, "call", Sour, "You. No, don't look behind you. You."),
    l(Head, "call", Soft, "I left you out twice. I can't do it a third time. I'm sorry."),
    l(Head, "call", Keen, "And off comes number nine! Straight on, and down on the right!"),
    l(Head, "call", Any, "The one with the hand up. No, that's nothing to do with it. It's only that you're next."),
    l(Head, "all", Any, "All gates. Now."),
    l(Head, "all", Keen, "Eight! All eight! Listen to that!"),
    l(Head, "all", Exact, "Eight levers, one beat. It has been done in less, but not by me."),
    l(Head, "all", Soft, "All of you at once. Then none of you has to watch."),
    l(Head, "ask", Any, "You, or the other one?"),
    l(Head, "ask", Fond, "Now, which of you two is it to be? Take your time. You have one round."),
    l(Head, "ask", Exact, "Two hooks, one gate. You, or the other one?"),
    l(Head, "ask", Sour, "One of you. I don't mind which. Do you?"),
    l(Head, "ask", Soft, "I'm supposed to say. I'd rather you said."),
    l(Head, "ask", Keen, "Who's first? Hands up. Well. Somebody nod."),
    l(Head, "asked", Any, "Neither? Then it goes by the number."),
    l(Head, "asked", Exact, "No answer. That is an answer. The left one."),
    l(Head, "asked", Fond, "They always look at each other. Then I needn't choose. I take the one who looks away."),
    l(Head, "asked", Sour, "Too long. That one."),
    l(Head, "asked", Soft, "Don't either of you say it was you. It was me. It was my lever."),
    l(Head, "bell", Any, "Sold!"),
    l(Head, "bell", Exact, "One out. Seventeen past."),
    l(Head, "bell", Fond, "Hear that? That's one of you, that is. That's one of you gone out by the window."),
    l(Head, "bell", Sour, "Somebody's bought something. Look up, then. You all do."),
    l(Head, "bell", Soft, "That was the bell. Somebody has gone home. I like to think of it as home."),
    l(Head, "bell", Keen, "Out, out, out! And in a box with a ribbon!"),
    l(Head, "dial", Any, "So many, and not one more. I can count, you know."),
    l(Head, "dial", Exact, "Sixty-eight is right. Below that I am uneasy."),
    l(Head, "dial", Sour, "Who's been at my dial?"),
    l(Head, "dial", Fond, "It's nicer with more of them. It's company."),
    l(Head, "dial", Soft, "If it stands at nought nobody has to hang there. I tried it once. It was very quiet."),
    l(Watcher, "ask", Any, "Don't answer him. Whatever he asks, don't answer him."),
    l(Watcher, "bell", Any, "Every time that rings they all look up. Every one of them."),
    l(Watcher, "all", Any, "What does he want with all eight? Nobody has eight."),
];

/// The gates, in the order in which `Job::place` counts them: four roads and the way down from the great wheel; the way up, the skip and the drop from the small one.
pub const GATES: [&str; 8] = ["p1", "p2", "p3", "p4", "dn", "up", "skip", "drop"];
/// Where each has its lever in his ring, in degrees from the front to his left (that is where +x is).
const ROUND: [f32; 8] = [-19.0, 58.0, 96.0, 135.0, -96.0, -135.0, -58.0, 19.0];
/// Where they are, in the two houses, from the middle of the floor of the cab.
const FAR: [[P3; 8]; 2] = [
    [[6.0, 5.4, -16.2], [11.6, 5.4, -12.8], [15.0, 5.4, -8.6], [16.8, 5.4, -4.0], [-15.0, 5.4, -8.7], [-12.5, 0.9, 3.6], [-6.6, 0.9, -11.2], [7.2, 0.9, -10.8]],
    [[1.3, 5.4, -20.0], [8.3, 5.4, -17.6], [9.1, 5.4, -12.0], [9.2, 5.4, -4.0], [1.3, 5.4, 20.0], [-1.6, 0.9, 15.0], [-1.2, 0.9, -15.0], [1.6, 0.9, -15.0]],
];
/// The ring of levers: how far out, how high the pin is, and the grip over it.
const RING: f32 = 1.24;
const PIN: f32 = 0.92;
const GRIP: f32 = 0.84;
/// So many degrees a lever leans out when it rests, and in when it is over.
const LEANS: f32 = 13.0;
/// Where his head is.
const NECK: P3 = [0.0, 2.36, -0.06];
/// Something at such an angle, so far out and so high.
fn at(deg: f32, r: f32, y: f32) -> P3 {
    let (s, c) = deg.to_radians().sin_cos();
    [s * r, y, -c * r]
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.25) } else { S::BONE };
    let bright = if black { S::STEEL } else { S::BRASS };
    let h = s.house.min(1) as usize;
    idle::build(k);
    // ------------------------------------------------------------------ the floor, on the head of the mast; one can see through it
    k.tube([0.0, 0.0, 0.0], [0.0, 0.05, 0.0], 1.86, 24, S::GRATE);
    k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[1.72, 0.0], [1.96, 0.02], [1.96, 0.13], [1.80, 0.15]], 24, S::BLACK_IRON).band(F::Skin, 0.04, 0.07, S::HAZARD);
    k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.70, 0.0], [0.62, 0.10], [0.44, 0.24], [0.40, 0.62], [0.52, 0.80]], 14, S::BLACK_IRON);
    k.block([0.0, 0.0, 0.0], [3.4, 1.9, 3.4]);
    // ------------------------------------------------------------------ the cage: nine ribs and no tenth, for that is the door; one of them is a length of rail
    for i in 0..10 {
        if i == 5 { continue; }
        let deg = i as f32 * 36.0;
        if i == 3 { k.pipe(&[at(deg, 1.80, 0.10), at(deg, 1.94, 1.50), at(deg, 1.70, 3.00), at(deg, 0.92, 4.04)], 0.055, 7, S::RUSTED); for y in [0.9f32, 2.2] { k.cube(at(deg, 1.90 - 0.05 * (y - 1.2).abs(), y), [0.18, 0.05, 0.18], S::IRON); } continue; }
        let v = [(at(deg, 1.80, 0.10), 0.082), (at(deg, 1.97, 0.90), 0.066), (at(deg, 1.98, 1.90), 0.060), (at(deg, 1.66, 3.05), 0.054), (at(deg, 0.94, 4.02), 0.060)];
        grown_soft(k, &v, 2, 7, bone);
    }
    for (r, y, t) in [(1.97f32, 1.06f32, 0.030f32), (1.72, 2.94, 0.024)] {
        let v: Vec<(Vec3, f32)> = (0..=27).map(|i| (Vec3::from(at(-150.0 + i as f32 * 300.0 / 27.0 + 0.0, r, y)), t)).collect();
        k.within(glam::Affine3A::from_rotation_y(0.0), |k| { k.gut(&v, 6, if t > 0.025 { S::WARNING } else { S::STEEL }); });
    }
    // the crown of it, and in that the bell
    k.lathe([0.0, 3.98, 0.0], [0.0, 1.0, 0.0], &[[0.86, 0.0], [0.98, 0.03], [0.98, 0.11], [0.84, 0.14]], 18, S::BLACK_IRON);
    k.lathe([0.0, 4.36, 0.0], [0.0, 1.0, 0.0], &[[0.98, 0.0], [1.06, 0.02], [0.90, 0.08], [0.42, 0.17], [0.10, 0.26], [0.03, 0.42]], 18, if black { S::PLATE_DARK } else { S::COPPER });
    for i in 0..5 { let deg = i as f32 * 72.0 + 20.0; k.beam(at(deg, 0.90, 4.08), at(deg, 0.90, 4.40), 0.05, 0.05, S::IRON); }
    k.beam([-0.92, 4.30, 0.26], [0.92, 4.30, 0.26], 0.06, 0.08, S::IRON);
    k.part("bell", [0.0, 4.27, 0.26], |k| {
        k.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.13, 0.02], [0.17, 0.09], [0.19, 0.20], [0.25, 0.29], [0.30, 0.33], [0.27, 0.34]], 14, bright);
        k.part("clapper", [0.0, -0.05, 0.0], |k| { k.tube([0.0, 0.0, 0.0], [0.0, -0.28, 0.0], 0.014, 5, S::IRON); k.lathe([0.0, -0.26, 0.0], [0.0, -1.0, 0.0], &[[0.02, 0.0], [0.05, 0.03], [0.05, 0.07], [0.02, 0.10]], 7, S::IRON); });
    });
    // ------------------------------------------------------------------ eight levers in a ring; from the foot of each a wire goes up a rib and out over a wheel, and there its signal stands, a small one, for him
    for (i, deg) in ROUND.into_iter().enumerate() {
        let (sn, c) = deg.to_radians().sin_cos();
        k.turned([0.0; 3], [0.0, -deg, 0.0], |k| {
            // (from here on the front is where the lever stands)
            k.hull([[-0.10, 0.14, -RING - 0.20], [0.10, 0.14, -RING - 0.20], [0.10, 0.14, -RING + 0.20], [-0.10, 0.14, -RING + 0.20], [-0.07, PIN + 0.06, -RING - 0.09], [0.07, PIN + 0.06, -RING - 0.09], [0.07, PIN + 0.06, -RING + 0.09], [-0.07, PIN + 0.06, -RING + 0.09]], S::BLACK_IRON);
            k.tube([-0.12, PIN, -RING], [0.12, PIN, -RING], 0.038, 7, S::STEEL);
            k.cube([0.0, 0.66, -RING + 0.17], [0.15, 0.13, 0.016], if black { S::PLATE_DARK } else { S::ENAMEL }).stencil(F::Back, [0.045, 0.012], &GATES[i].to_uppercase()[..1], 1, if black { 0xB02418 } else { 0x241F1C });
            // a bracket out over the rail, with the signal on it
            k.beam([0.0, 2.94, -1.66], [0.0, 3.10, -2.18], 0.045, 0.05, S::IRON);
            k.tube([0.0, 3.02, -2.14], [0.0, 3.62, -2.14], 0.028, 6, S::STEEL);
            k.lathe([0.0, 3.62, -2.14], [0.0, 1.0, 0.0], &[[0.04, 0.0], [0.03, 0.04], [0.0, 0.10]], 6, bright);
            k.lathe([0.0, 2.92, -2.10], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.052, 0.02], [0.034, 0.05], [0.052, 0.08], [0.030, 0.11]], 7, S::ENAMEL);
            k.cube([0.0, 3.40, -2.10], [0.045, 0.045, 0.05], S::LAMP_AMBER.lit(1.2));
        });
        k.part_r(&format!("lever.{i}"), [sn * RING, PIN, -c * RING], [0.0, -deg, 0.0], |k| {
            k.beam([0.0, -0.36, 0.0], [0.0, GRIP - 0.16, 0.0], 0.032, 0.055, S::STEEL);
            k.tube([0.0, GRIP - 0.17, 0.0], [0.0, GRIP + 0.05, 0.0], 0.024, 7, if i >= 5 { S::ENAMEL_RED } else { bright });
            k.beam([0.0, GRIP - 0.18, -0.035], [0.0, GRIP - 0.02, -0.060], 0.012, 0.016, S::STEEL);
        });
        k.part_r(&format!("sig.{i}"), at(deg, 2.16, 3.44), [0.0, -deg, 0.0], |k| {
            k.cube([-0.24, 0.0, 0.0], [0.42, 0.10, 0.018], S::ENAMEL_RED).band(F::Front, 0.02, 0.02, S::ENAMEL);
            k.cube([-0.40, 0.0, -0.002], [0.05, 0.10, 0.022], S::ENAMEL);
            k.tube([0.0, 0.0, -0.02], [0.0, 0.0, 0.02], 0.030, 7, S::IRON);
            k.tube([0.075, -0.035, -0.012], [0.075, -0.035, 0.012], 0.040, 8, S::LAMP_RED);
            k.tube([0.060, 0.065, -0.012], [0.060, 0.065, 0.012], 0.040, 8, S::LAMP_GREEN);
        });
        let (a, b) = (k.bones.iter().position(|b| b.name == format!("lever.{i}")).unwrap_or(0) as Id, crate::kit::BASE);
        k.strand(&format!("wire.{i}"), (a, [0.0, -0.34, 0.0], [0.0, -1.0, 0.0]), (b, at(deg, 2.10, 2.92), [0.0, -1.0, 0.0]), 2.6, 5, 0.010, 4, false, [0.0, 0.0, 0.004], S::STEEL);
        super::foundry::taut(k);
        let way = Vec3::from(FAR[h][i]) - Vec3::from(at(deg, 2.10, 3.00));
        k.socket(&format!("gate.{i}"), at(deg, 2.10, 3.00), way.normalize().into());
    }
    // ------------------------------------------------------------------ the dial: how many hang there; and with a red needle how many are to. On both sides, for he wants to read it as well
    k.beam([-0.62, 2.96, -1.62], [0.62, 2.96, -1.62], 0.05, 0.06, S::IRON);
    k.tube([0.0, 3.44, -1.52], [0.0, 3.44, -1.40], 0.50, 24, bright);
    for (z, o) in [(-1.53f32, F::Ends), (-1.39, F::Ends)] {
        k.tube([0.0, 3.44, z - 0.006], [0.0, 3.44, z + 0.006], 0.45, 24, if black { S::PLATE_DARK } else { S::ENAMEL.rust(-0.08, 3.0) }).draw(o, |t, _| {
            let ink = if black { [176, 38, 26, 255] } else { [28, 24, 22, 255] };
            let c = (t.w as f32 * 0.5 - 0.5, t.h as f32 * 0.5 - 0.5);
            for i in 0..=28 { let a = (i as f32 / 28.0 * 270.0 + 135.0).to_radians(); for r in 0..(if i % 7 == 0 { 3 } else { 1 }) { let q = t.w as f32 * 0.44 - r as f32; t.put((c.0 + a.cos() * q).round() as i32, (c.1 + a.sin() * q).round() as i32, ink); } }
        });
    }
    for (n, z, m, w) in [("hang", -1.56f32, S::BLACK_IRON, 0.030f32), ("wish", -1.58, S::ENAMEL_RED, 0.020), ("hang.b", -1.36, S::BLACK_IRON, 0.030)] { k.part(n, [0.0, 3.44, z], |k| { k.cube([0.0, 0.15, 0.0], [w, 0.42, 0.010], m); k.tube([0.0, 0.0, -0.012], [0.0, 0.0, 0.012], 0.045, 8, bright); }); }
    // (and what sets it: a crank under it, on a shaft)
    k.beam([0.0, 2.60, -1.62], [0.0, 2.96, -1.60], 0.05, 0.05, S::IRON);
    k.tube([0.0, 2.62, -1.64], [0.0, 3.00, -1.58], 0.018, 6, S::STEEL);
    k.part("crank", [0.0, 2.62, -1.54], |k| { k.tube([0.0, 0.0, -0.08], [0.0, 0.0, 0.06], 0.035, 8, S::STEEL); k.gear([0.0, 0.0, 0.03], [0.0, 0.0, 1.0], 0.15, 16, 0.02, 0.025, bright); k.tube([0.0, 0.115, 0.03], [0.0, 0.115, 0.13], 0.020, 7, S::ENAMEL_RED); });
    // ------------------------------------------------------------------ himself. From a ring under the roof a hook comes down behind him, and goes in at the nape
    k.tube([0.0, 3.90, 0.10], [0.0, 4.02, 0.10], 0.30, 14, S::IRON);
    k.part("him", [0.0, 3.92, 0.10], |k| {
        let q = |p: P3| [p[0], p[1] - 3.92, p[2] - 0.10];
        k.tube([-0.05, 0.0, 0.0], [0.05, 0.0, 0.0], 0.10, 10, S::STEEL);
        grown_soft(k, &[(q([0.0, 3.92, 0.10]), 0.040), (q([0.0, 3.52, 0.34]), 0.052), (q([0.0, 2.92, 0.50]), 0.050), (q([0.0, 2.44, 0.40]), 0.040), (q([0.0, 2.24, 0.14]), 0.030)], 3, 7, S::IRON);
        k.spine(&[q([0.0, 3.62, 0.40]), q([0.0, 3.00, 0.58]), q([0.0, 2.44, 0.50]), q([0.0, 2.12, 0.24])], [0.0, 0.0, 1.0], 0.17, 0.12, bone);
        k.part("neck", q(NECK), |k| {
            super::throat::throat_in(k, 0, [0.0; 3], true, s.house);
            // (an eye shade, of green glass, on a wire of its own: it touches nobody)
            k.gut(&[(Vec3::new(0.10, -0.03, 0.05), 0.008), (Vec3::new(0.21, 0.10, 0.14), 0.007), (Vec3::new(0.225, 0.34, 0.06), 0.007), (Vec3::new(0.20, 0.42, -0.12), 0.007)], 5, S::STEEL);
            k.gut(&[(Vec3::new(-0.10, -0.03, 0.05), 0.008), (Vec3::new(-0.21, 0.10, 0.14), 0.007), (Vec3::new(-0.225, 0.34, 0.06), 0.007), (Vec3::new(-0.20, 0.42, -0.12), 0.007)], 5, S::STEEL);
            k.hull([[-0.20, 0.405, -0.20], [0.20, 0.405, -0.20], [0.20, 0.425, -0.12], [-0.20, 0.425, -0.12], [-0.13, 0.392, -0.33], [0.13, 0.392, -0.33], [0.20, 0.430, -0.12], [-0.20, 0.430, -0.12]], if black { S::ENAMEL_RED } else { S::LAMP_GREEN.lit(0.55) });
        });
    });
    k.part("glow.desk", [0.0, 2.92, -0.78], |k| { k.cone([0.0, 0.08, -0.02], [0.0, -0.04, 0.03], 0.05, 0.12, 10, S::ENAMEL_GREEN); k.tube([0.0, 0.08, -0.02], [0.0, 0.40, -0.40], 0.012, 5, S::IRON); k.tube([0.0, -0.03, 0.03], [0.0, -0.05, 0.035], 0.085, 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER }); k.lamp([0.0, -0.12, 0.10], if black { [0.66, 0.84, 1.0] } else { [1.0, 0.76, 0.44] }, 3.6); });
    k.beam([0.0, 3.30, -1.20], [0.0, 3.36, -1.40], 0.03, 0.03, S::IRON);
    k.part("glow.dial", [0.0, 4.02, -1.66], |k| { k.cone([0.0, 0.05, 0.0], [0.0, -0.03, -0.02], 0.03, 0.09, 8, S::IRON); k.tube([0.0, 0.04, 0.0], [0.0, 0.05, 0.80], 0.012, 5, S::IRON); k.tube([0.0, -0.025, -0.018], [0.0, -0.04, -0.024], 0.06, 8, S::LAMP_AMBER); k.lamp([0.0, -0.12, -0.18], [1.0, 0.72, 0.38], 2.6); });
    // ------------------------------------------------------------------ the collar from which his arms go out, eight, all of one sort but one: that is a pair of coal tongs
    for i in 0..4 { let deg = 45.0 + 90.0 * i as f32; k.beam(at(deg, 0.42, 1.94), at(deg, 0.80, 4.02), 0.022, 0.022, S::STEEL); }
    k.lathe([0.0, 1.88, 0.0], [0.0, 1.0, 0.0], &[[0.36, 0.0], [0.44, 0.02], [0.44, 0.10], [0.36, 0.12]], 16, S::BLACK_IRON);
    k.lathe([0.0, 0.78, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.07, 0.30], [0.07, 0.95], [0.12, 1.14]], 9, S::IRON);
    for i in 0..4 { let deg = 45.0 + 90.0 * i as f32; k.beam(at(deg, 0.08, 1.86), at(deg, 0.40, 1.92), 0.030, 0.045, S::IRON); }
    k.bare = true;
    for (i, deg) in ROUND.into_iter().enumerate() {
        let look = if i == 2 { Look::Mill } else if black { Look::Insect } else { Look::Bone };
        let a = k.arm(&format!("arm.{i}"), at(deg, 0.42, 1.98), [0.0, -deg, 0.0], Size { upper: 0.62, fore: 0.60, heft: 0.058 }, look, Tool::Tongs(0.13));
        k.at_home(a, [0.0, PIN + GRIP - 1.98 - 0.02, -(RING - 0.42 + (LEANS.to_radians().sin() * GRIP))], [0.0, -0.35, -1.0]);
    }
    k.bare = false;
    // ------------------------------------------------------------------ what counts the hooks: a wheel that goes on by a tooth whenever one goes by overhead
    k.part("tooth", [0.62, 3.40, 0.62], |k| { k.gear([0.0; 3], [0.7, 0.0, 0.7], 0.20, 14, 0.035, 0.03, bright); });
    k.beam([0.62, 3.40, 0.62], [0.90, 3.72, 0.86], 0.03, 0.03, S::IRON);
    k.beam([0.90, 3.72, 0.86], [0.60, 4.02, 0.60], 0.03, 0.03, S::IRON);
    // (what is listened to: a hook has gone by)
    k.bone("hook", [0.0, 3.40, 0.0]);
    match s.variant { 1 => { k.cube_r([0.78, 0.92, 1.36], [0.30, 0.22, 0.02], [0.0, -30.0, 4.0], if black { S::PLATE_DARK } else { S::ENAMEL }).kept(F::Back, "NO", 1, 0x8A2018); k.beam([0.78, 0.14, 1.38], [0.78, 0.92, 1.38], 0.03, 0.03, S::IRON); } 2 => { k.lathe([-0.95, 0.15, 0.95], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.12, 0.05], [0.12, 0.22], [0.08, 0.26]], 9, S::ENAMEL); } _ => {} }
}

/// How far a lever stands over by itself: they are never quite still.
fn rests(i: usize, c: f32, s: u64) -> f32 {
    LEANS + 1.2 * stir(c * 0.6, s ^ (30 + i as u64))
}
/// Where a hand of his is laid round its lever.
fn grip(rig: &Rig, i: usize) -> (Spot, Way) {
    let b = rig.bone(&format!("lever.{i}"));
    (Spot::on(b, [0.0, GRIP - 0.06, 0.0]), Way::With(b, Vec3::new(0.0, -0.35, -1.0)))
}
/// Which way he has to be turned to look there.
fn yaw(to: Vec3) -> f32 {
    (-to.x).atan2(-to.z).to_degrees()
}

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64, n.clock);
    idle::knows(rig, p, n, [[-1.6, 1.4, -1.8], [1.6, 3.2, -0.4]]);
    let b = beat(n);
    let hook = (b / 4.0).floor();
    let u = b - hook * 4.0;
    // ---- every four beats a hook goes by overhead, and he turns to the next one who hangs there; or to whoever has come
    let near = since(n.clocks.near.max(n.clocks.stare), 0.8, 1.4);
    let look = |i: f32| -70.0 + 140.0 * crate::dice::at(i as i32, 7, s);
    let to = look(hook) + (look(hook + 1.0) - look(hook)) * ease((u - 2.9) / 1.0);
    let you = n.eyes.map_or(0.0, |e| yaw(e - Vec3::new(0.0, 2.6, 0.0)).clamp(-110.0, 110.0));
    let up = 9.0 + 5.0 * stir(c * 0.3, s ^ 3);
    if n.t.is_none() {
        p.turn[rig.bone("neck") as usize] = Quat::from_rotation_y((to + (you - to) * near).to_radians()) * Quat::from_rotation_x((up + (n.eyes.map_or(0.0, |e| (e.y - 2.6).atan2(Vec3::new(e.x, 0.0, e.z).length().max(0.5)).to_degrees()) - up) * near).clamp(-40.0, 30.0).to_radians());
    }
    p.turn(rig.bone("him"), Vec3::X, 1.6 * stir(c * 0.23, s ^ 1));
    p.turn(rig.bone("him"), Vec3::Z, 2.0 * stir(c * 0.19, s ^ 2) + 1.2 * after(u, 1.4) * (u * 9.0).cos());
    super::throat::alive(rig, p, n, 0);
    p.turn(rig.bone("tooth"), Vec3::new(0.7, 0.0, 0.7).normalize(), (hook + ease(u / 0.12)) * 360.0 / 14.0 % 360.0);
    p.slide(rig.bone("hook"), Vec3::NEG_Y * if u < 2.0 { ease(u / 0.05) } else { 0.0 });
    // ---- eight levers, and a hand on each. They tremble one after another, as if something ran round
    for i in 0..8 {
        let ripple = hump((b * 0.5 - i as f32 * 0.25).rem_euclid(4.0), 0.5, 0.35);
        p.turn(rig.bone(&format!("lever.{i}")), Vec3::X, -rests(i, c, s) + 2.2 * ripple);
        p.turn(rig.bone(&format!("sig.{i}")), Vec3::Z, 1.5 * stir(c * 1.1, s ^ (50 + i as u64)) - 2.0 * ripple);
        let (at, way) = grip(rig, i);
        p.reach[rig.arm(&format!("arm.{i}"))] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 0.0, open: 0.22 + 0.30 * ripple, shake: Vec3::ZERO });
    }
    // ---- the dial says how many hang there; and it trembles, when one of them does
    let full = if n.state > 0.0 { n.state.clamp(0.0, 1.0) } else { 0.74 };
    // (nought is below on the left, and more is as clocks go: for whoever stands before it, and for him, who sees it from behind)
    let v = 135.0 - 270.0 * full + 1.5 * after(u, 0.8) * (u * 20.0).sin();
    p.turn(rig.bone("hang"), Vec3::NEG_Z, v);
    p.turn(rig.bone("hang.b"), Vec3::Z, v);
    p.turn(rig.bone("wish"), Vec3::NEG_Z, 135.0 - 270.0 * 0.81);
    p.turn(rig.bone("bell"), Vec3::Z, 0.8 * stir(c * 0.4, s ^ 6));
    p.lamp[lamp_on(rig, "glow.desk")] *= 0.94 + 0.06 * stir(c * 3.1, s ^ 7);
    if n.t.is_none() { idle::acts(rig, sp, p, n, "points", secs(16.0), &|q, i| act(q, rig, i)); }
}
/// A hand leaves its lever and comes back.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let n = [6usize, 7, 0, 1, 3][(i % 5) as usize];
    let a = rig.arm(&format!("arm.{n}"));
    let (held, way) = grip(rig, n);
    s.rests(a, held, way);
    let mut h = s.hand_at(a, 0.8);
    let shade = Spot::on(rig.bone("neck"), [if ROUND[n] > 0.0 { 0.24 } else { -0.24 }, 0.40, -0.18]);
    s.open(&h, 0.9, 0.3, Ease::Out);
    s.wait(&mut h, 0.25);
    match i % 3 {
        0 => {
            // (it puts the shade over his eyes a little straighter)
            s.point(&h, Way::Dir(Vec3::new(if ROUND[n] > 0.0 { -0.9 } else { 0.9 }, 0.1, 0.3)), 0.8);
            s.to(&mut h, shade.off([0.0, 0.03, -0.10]), 1.4, Ease::Soft);
            s.to(&mut h, shade, 0.5, Ease::Stalk);
            s.open(&h, 0.1, 0.2, Ease::Soft);
            s.wait(&mut h, 0.7);
            s.sound(h.t, "arm.mill.tick", shade, 0.3, 1.2);
        }
        1 => {
            // (it points at somebody who goes by, and counts them)
            for k in 0..4 { s.point(&h, Way::Dir(Vec3::from(at_(ROUND[n] + 12.0 * k as f32 - 18.0)).normalize()), 0.3); s.to(&mut h, Spot::at(at(ROUND[n] + 6.0 * k as f32 - 9.0, 1.28, 2.62)), if k == 0 { 1.1 } else { 0.35 }, Ease::Snap); s.wait(&mut h, secs(1.0) - 0.35); }
        }
        _ => {
            // (it flicks the dust off the next one's grip)
            let o = Spot::at(at(ROUND[n] + 16.0, RING - 0.12, PIN + GRIP + 0.10));
            s.to(&mut h, o, 1.0, Ease::Soft);
            for _ in 0..3 { s.to(&mut h, o.off([0.05, -0.04, 0.05]), 0.18, Ease::Snap); s.to(&mut h, o, 0.2, Ease::Out); }
        }
    }
    s.open(&h, 0.9, 0.2, Ease::Out);
    s.home(&mut h, 1.3);
    s.end(secs(16.0));
}
/// Out, and up to where they hang.
fn at_(deg: f32) -> P3 {
    at(deg, 1.0, 0.36)
}

/// A lever goes over, on the beat; its wire jumps, its signal falls. It stands so for as long as is wanted, and goes back.
fn throws(s: &mut Score, rig: &Rig, i: usize, t: f32, long: f32, loud: f32) {
    let (b, sig) = (rig.bone(&format!("lever.{i}")), rig.bone(&format!("sig.{i}")));
    let at = Spot::on(b, [0.0, GRIP, 0.0]);
    // (lifted out of its notch; and over)
    s.go(b, Dof::RX, t - 0.32, 0.12, -2.0, Ease::Soft);
    s.go(b, Dof::RX, t - 0.18, 0.18, 2.0 * LEANS + 3.0, Ease::In);
    s.go(b, Dof::RX, t, 0.12, 2.0 * LEANS, Ease::Out);
    s.sound(t, "arm.mill.points", at, loud, 1.0 + 0.03 * i as f32);
    s.go(sig, Dof::RZ, t + 0.05, 0.16, 48.0, Ease::Hit);
    s.go(sig, Dof::RZ, t + 0.21, 0.4, 44.0, Ease::Snap);
    s.sound(t + 0.18, "arm.mill.semaphore", Spot::on(sig, [0.0; 3]), 0.45 * loud, 1.0);
    s.sound(t + 0.03, "arm.mill.twang", Spot::On(sig, Vec3::ZERO), 0.35 * loud, 0.8 + 0.04 * i as f32);
    s.go(b, Dof::RX, t + long, 0.40, 0.0, Ease::Hit);
    s.go(sig, Dof::RZ, t + long + 0.1, 0.35, 0.0, Ease::Snap);
    s.sound(t + long + 0.36, "arm.mill.toggle", at, 0.4 * loud, 0.9);
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    for i in 0..8 { let (at, way) = grip(rig, i); s.rests(rig.arm(&format!("arm.{i}")), at, way); }
    let neck = rig.bone("neck");
    s.mine(neck);
    let i = (j.place as usize).min(7);
    let far = FAR[sp.house.min(1) as usize];
    // (he looks a little to one side of the gate: at whoever comes to it)
    let who = |i: usize, off: f32| yaw(Vec3::from(far[i])) + off;
    let turns = |s: &mut Score, t: f32, long: f32, y: f32, x: f32| { s.go(neck, Dof::RY, t, long, y.clamp(-150.0, 150.0), Ease::Soft); s.go(neck, Dof::RX, t, long, x, Ease::Soft); };
    match j.option {
        1 => {
            // ---- one after another they are lifted out of their notches; and then all of them, on one beat
            s.say(secs(0.6), Voice::Head, "all");
            turns(&mut s, 0.0, 1.2, 0.0, 14.0);
            let t = next(j, secs(4.0), 1.0, 0.0);
            let mut v: Vec<usize> = (0..8).collect();
            v.sort_by(|a, b| ROUND[*a].total_cmp(&ROUND[*b]));
            if s.dice.chance(0.5) { v.reverse(); }
            for (n, i) in v.into_iter().enumerate() {
                let b = rig.bone(&format!("lever.{i}"));
                s.go(b, Dof::RX, t - secs(2.0) + 0.11 * n as f32, 0.10, -3.5, Ease::Snap);
                s.sound(t - secs(2.0) + 0.11 * n as f32 + 0.08, "arm.mill.ratchet", Spot::on(b, [0.0, GRIP, 0.0]), 0.4, 0.8 + 0.07 * n as f32);
                throws(&mut s, rig, i, t, secs(3.0) + 0.09 * n as f32, if n < 3 { 1.0 } else { 0.45 });
            }
            s.sound(t, "arm.mill.bars", Spot::at([0.0, 1.8, 0.0]), 0.8, 1.0);
            s.cue(t, What::Jolt(0.15));
            s.say(t + 0.9, Voice::Watcher, "all");
            s.deed(t + 0.01, Deed::Serve(1));
            s.end(t + secs(5.0));
        }
        2 => {
            // ---- him; or him. Two hands, each points at one of them, by turns; and all the others keep still
            let (a, b) = (who(i, -11.0), who(i, 11.0));
            turns(&mut s, 0.0, 0.9, a, 8.0);
            s.say(1.0, Voice::Head, "ask");
            s.deed(1.6, Deed::Ask);
            let hands = [if i == 0 { 6 } else { 0usize }, if i == 7 { 1 } else { 7 }];
            let left = s.dice.chance(0.5);
            for (n, (h, y)) in hands.into_iter().zip([a, b]).enumerate() {
                let mut h = s.hand_at(rig.arm(&format!("arm.{h}")), 0.3 + 0.2 * n as f32);
                let d = Vec3::new(-y.to_radians().sin(), 0.26, -y.to_radians().cos());
                s.open(&h, 0.9, 0.3, Ease::Out);
                s.wait(&mut h, 0.2);
                s.point(&h, Way::Dir(d), 0.7);
                let q = Spot::At(Vec3::new(d.x, 0.0, d.z) * 1.16 + Vec3::Y * 2.52);
                s.to(&mut h, q, 1.1, Ease::Soft);
                s.open(&h, 0.0, 0.3, Ease::Soft);
                // (up, when it is that one's turn)
                for k in 0..3 { h.t = secs(2.0 + 2.0 * k as f32 + n as f32); s.to(&mut h, q.off([0.0, 0.16, 0.0]), 0.25, Ease::Snap); s.sound(h.t, "arm.mill.tick", q, 0.4, 0.9 + 0.2 * n as f32); s.to(&mut h, q, 0.5, Ease::Soft); }
                let chosen = (n == 0) == left;
                h.t = secs(8.6);
                if chosen { s.to(&mut h, q.off((d * 0.10).into()), 0.3, Ease::Snap); s.wait(&mut h, 1.6); }
                s.home(&mut h, 1.1);
            }
            for k in 0..3 { turns(&mut s, secs(1.9 + 2.0 * k as f32), 0.45, a, 9.0); turns(&mut s, secs(2.9 + 2.0 * k as f32), 0.45, b, 9.0); }
            s.say(secs(3.4), Voice::Watcher, "ask");
            s.say(secs(8.2), Voice::Head, "asked");
            turns(&mut s, secs(8.2), 0.5, if left { a } else { b }, 9.0);
            let t = next(j, secs(12.0), 1.0, 0.0);
            throws(&mut s, rig, i, t, secs(1.6), 0.9);
            s.deed(t + 0.01, Deed::Serve(0));
            s.end(t + secs(3.0));
        }
        3 => {
            // ---- a hand goes up to the bell rope; three times
            let a = rig.arm("arm.7");
            let (bell, clapper) = (rig.bone("bell"), rig.bone("clapper"));
            let mut h = s.hand_at(a, 0.1);
            s.open(&h, 0.9, 0.25, Ease::Out);
            s.wait(&mut h, 0.15);
            s.point(&h, Way::Dir(Vec3::new(0.0, 0.9, 0.3)), 0.7);
            let rope = Spot::at([0.12, 3.02, 0.02]);
            s.to(&mut h, rope, 1.0, Ease::Soft);
            let t = next(j, h.t + 0.4, 1.0, 0.0);
            turns(&mut s, 0.2, 0.8, 0.0, 26.0);
            for i in 0..3 {
                let q = t + secs(i as f32);
                h.t = q - 0.30;
                s.to(&mut h, rope.off([0.0, -0.22, 0.0]), 0.30, Ease::In);
                s.to(&mut h, rope, 0.45, Ease::Out);
                s.go(bell, Dof::RZ, q - 0.30, 0.30, if i % 2 == 0 { 22.0 } else { -22.0 }, Ease::In);
                s.go(clapper, Dof::RZ, q - 0.10, 0.10, if i % 2 == 0 { -24.0 } else { 24.0 }, Ease::In);
                s.sound(q, "arm.mill.bell", Spot::On(bell, Vec3::ZERO), 0.9 - 0.1 * i as f32, 1.0);
            }
            for (k, v) in [12.0f32, -8.0, 4.0, 0.0].into_iter().enumerate() { s.go(bell, Dof::RZ, t + secs(2.0) + 0.55 * k as f32, 0.55, v, Ease::Sway); s.go(clapper, Dof::RZ, t + secs(2.0) + 0.55 * k as f32, 0.55, -v * 0.8, Ease::Sway); }
            s.deed(t + 0.01, Deed::Serve(2));
            s.say(t + secs(2.2), Voice::Head, "bell");
            s.say(t + secs(4.4), Voice::Watcher, "bell");
            s.home(&mut h, 1.2);
            s.end(t + secs(5.5));
        }
        4 => {
            // ---- the crank goes round, and the red needle with it; and he looks whether it is right
            let mut h = s.hand_at(rig.arm("arm.0"), 0.1);
            let (wish, crank) = (rig.bone("wish"), rig.bone("crank"));
            s.open(&h, 0.9, 0.25, Ease::Out);
            s.wait(&mut h, 0.15);
            s.point(&h, Way::Dir(Vec3::new(0.05, 0.1, -1.0)), 0.6);
            let tip = Spot::on(crank, [0.0, 0.115, 0.10]);
            turns(&mut s, 0.1, 0.8, 0.0, 22.0);
            s.to(&mut h, tip, 1.2, Ease::Soft);
            s.open(&h, 0.1, 0.2, Ease::Snap);
            s.wait(&mut h, 0.2);
            let t = next(j, h.t, 1.0, 0.0);
            let by = 270.0 * (j.much - 0.5) * 0.7;
            let by = if by.abs() < 8.0 { 14.0 } else { by };
            h.t = t;
            s.go(wish, Dof::RZ, t, secs(2.0), by, Ease::Notch(4));
            s.go(crank, Dof::RZ, t, secs(2.0), 720.0 * by.signum(), Ease::Line);
            for _ in 0..8 { s.to(&mut h, tip, secs(0.25), Ease::Line); }
            s.sound(t, "arm.mill.ratchet", tip, 0.5, 1.1);
            s.deed(t + secs(2.0), Deed::Serve(3));
            s.say(t + 0.5, Voice::Head, "dial");
            s.open(&h, 0.9, 0.2, Ease::Out);
            s.home(&mut h, 1.2);
            s.end(t + secs(5.0));
        }
        _ => {
            // ---- he looks along at them as they go by; and at one of them for longer
            let to = who(i, s.dice.sign() * s.dice.range(6.0, 14.0));
            let from = to - s.dice.sign() * s.dice.range(40.0, 70.0);
            turns(&mut s, 0.0, 0.8, from, 10.0);
            turns(&mut s, 0.9, 1.3, to, 9.0);
            s.say(secs(1.9), Voice::Head, "call");
            let t = next(j, secs(4.0), 1.0, 0.0);
            s.cue(t - 0.8, What::Dread(0.5));
            if s.dice.chance(0.40) {
                // (the hand beside it has begun already; it is looked at, and puts it back)
                let k = (i + if s.dice.chance(0.5) { 1 } else { 7 }) % 8;
                let (b, q) = (rig.bone(&format!("lever.{k}")), t - 1.70);
                s.go(b, Dof::RX, q, 0.16, 8.5, Ease::In);
                s.sound(q, "arm.mill.ratchet", Spot::on(b, [0.0, GRIP, 0.0]), 0.5, 0.9);
                turns(&mut s, q + 0.12, 0.25, yaw(Vec3::from(far[k])), 14.0);
                s.go(b, Dof::RX, q + 0.62, 0.34, 0.0, Ease::Soft);
                turns(&mut s, q + 0.80, 0.45, to, 9.0);
            }
            // (the hand on that lever takes a better hold of it first)
            let h = s.hand_at(rig.arm(&format!("arm.{i}")), t - secs(1.2));
            s.open(&h, 0.9, 0.2, Ease::Out);
            let h = crate::score::Hand { t: t - secs(1.2) + 0.35, ..h };
            s.open(&h, 0.0, 0.15, Ease::Snap);
            if s.dice.chance(0.35) {
                // (it does not want to; he feels that before it has to go)
                let b = rig.bone(&format!("lever.{i}"));
                s.go(b, Dof::RX, t - 0.86, 0.13, 6.5, Ease::In);
                s.go(b, Dof::RX, t - 0.73, 0.22, 0.0, Ease::Snap);
                s.sound(t - 0.73, "arm.mill.stall", Spot::on(b, [0.0, GRIP, 0.0]), 0.45, 1.25);
            }
            throws(&mut s, rig, i, t, secs(2.4), 0.9);
            s.deed(t + 0.01, Deed::Serve(0));
            turns(&mut s, t + 0.2, 1.4, who(i, 0.0), 2.0);
            turns(&mut s, t + secs(2.3), 1.2, from * 0.3, 9.0);
            s.end(secs(8.0));
        }
    }
    s.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whichever gate it is about, one lever goes over, that one, on a beat; and what it does for the house is done in the same moment.
    #[test]
    fn every_gate_has_a_lever_and_it_goes_over_on_the_beat() {
        for house in [0u8, 1] {
            let spec = Spec { house, ..Default::default() };
            let rig = MAKE.bones(&spec);
            for i in 0..8u8 {
                for from in [0u32, 3, 14] {
                    let j = Job { option: 0, seed: 5 + i as u64, place: i as _, beat: from, ..Default::default() };
                    let s = score(&rig, &spec, &j);
                    let t = s.cues.iter().find(|c| matches!(c.what, What::Deed(Deed::Serve(0)))).expect("somebody is called").t;
                    let n = first(&j) + t / crate::score::BEAT;
                    assert!((n - n.round()).abs() < 0.03, "{i}: {n}");
                    for k in 0..8 { let v = s.now(rig.bone(&format!("lever.{k}")), Dof::RX, t + 0.5); assert_eq!(v > LEANS, k == i as usize, "{i}: lever {k} stands at {v}"); }
                }
            }
        }
    }
}
