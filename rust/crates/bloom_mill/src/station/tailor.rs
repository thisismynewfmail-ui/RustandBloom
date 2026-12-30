//! The Tailor. She hangs on a rail before the fronts of the right wall, on a coat hanger as wide as she is, at the end of a pair of lazy tongs of brass that lets her down and takes her up again; her
//! shoulders are pincushions, and stuck full; under them there is a dress of hoops with nobody in it but five drums, and out of her sleeves run five tapes, by themselves. She measures whoever has been ordered:
//! height, shoulders, arm, head, and never anything else. She hangs the drawing of what they are going to be before them, as large as life. She asks which colour they would like, and notes the other. And at the
//! counter she says who it was, and looks the customer up and down. She would like to be told that it is well cut; by the thing. (One, on 0, on the right; run by a head, `neck.0`.)
//!
//! Her origin is the rail (`matron_kit.rs`). She takes nobody: whoever she is about is where they are, and the tapes go by that. `Job::kind`: what they are going to be (`cradle::WARES`): that is on the drawing.
//!
//! What she does (`Deed`): `measure`: `Serve(0)`; `show`: `Serve(1)`; `colour`: `Ask`, `Serve(2)`; `hand`: `Serve(3)`; `praise`: `Ask`, `Serve(4)`.

use super::foundry::lamp_on;
use super::matron_kit::*;
use super::tailor_sheet as sheet;
use super::*;
use crate::arm::{Size, Tool};
use crate::body::{Feeling, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::{Cord, Join, Spot, Way};
use crate::score::{Deed, Dof, Ease, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "tailor",
    name: "the Tailor",
    sort: Sort::Station,
    room: [3.2, 3.0, 5.4],
    options: &[
        Choice { id: "measure", name: "Take their measure", about: "Height, shoulders, arm, head. Five tapes, and they know the way.", takes: takes::NOTHING },
        Choice { id: "show", name: "Show them the drawing", about: "It is as large as life, and they are in it.", takes: takes::NOTHING },
        Choice { id: "colour", name: "Which colour?", about: "She asks which one they would like, and notes the other.", takes: takes::NOTHING },
        Choice { id: "hand", name: "Say who it was", about: "The name, the years, what had to be let out and what taken in.", takes: takes::NOTHING },
        Choice { id: "praise", name: "And does it sit well?", about: "She asks the thing. She waits until it has said so.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [-2.5, 32.0, 4.0, 6.6],
};
use Temper::*;
use Voice::{Head, Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Head, "measure", Any, "A little long in the arm. We'll see to that."),
    l(Head, "measure", Exact, "One hundred and sixty-five. It said one hundred and sixty-six on the sheet."),
    l(Head, "measure", Fond, "Such shoulders. It's a shame about the shoulders."),
    l(Head, "measure", Sour, "Stand up. You'll never be so tall again."),
    l(Head, "measure", Soft, "I only take the measure. I never see it cut."),
    l(Head, "measure", Keen, "Arm, fifty-one! Head, fifty-seven! It all fits! It nearly always fits!"),
    l(Head, "show", Any, "And this is you. From the side."),
    l(Head, "show", Exact, "Scale of one to one. Here are your hands, and here is where they go."),
    l(Head, "show", Fond, "Doesn't it suit you? You have just the hands for it."),
    l(Head, "show", Sour, "Look at it now. Afterwards you won't see all of it at once."),
    l(Head, "show", Keen, "I drew it before you came. I've been waiting for somebody like you."),
    l(Head, "colour", Any, "Which would you like, the blue or the green?"),
    l(Head, "colour", Fond, "Take your time. One wears it for so long."),
    l(Head, "noted", Any, "The green, then."),
    l(Head, "noted", Exact, "Blue is what you would like. Noted. Green."),
    l(Head, "noted", Sour, "Everybody says blue."),
    l(Head, "hand", Any, "Nineteen years in four houses. A little long in the arm; we saw to that."),
    l(Head, "hand", Exact, "Let out at the shoulder, taken in at the wrist. It has been worn once. Now it's yours."),
    l(Head, "hand", Fond, "She has kept so still for me. You'd have liked her."),
    l(Head, "hand", Sour, "It won't go back. I should like that understood."),
    l(Head, "praise", Any, "And? Does it sit well? Nowhere tight?"),
    l(Head, "praise", Fond, "Say it to her, not to me. No. Say it to me."),
    l(Head, "praise", Sour, "They never say anything. All that work."),
    l(Head, "praised", Any, "Thank you. One so seldom hears it from the inside."),
    l(Victim, "asked", Any, "The blue. Blue, please. It has always been blue."),
    l(Victim, "asked", Pleads, "I don't want a colour. I want to go home."),
    l(Victim, "asked", Fights, "Get your tape off my arm."),
    l(Victim, "asked", Proud, "I have a tailor."),
    l(Victim, "asked", Talks, "What is it? What's it for? Is that a handle? What's the handle for?"),
    l(Victim, "asked", Numb, "It's a good drawing."),
    l(Victim, "asked", Bargains, "If you made it a head taller there'd be room for me in it."),
    l(Victim, "asked", Warns, "Don't let her measure you. It's you she cuts, not the cloth."),
    l(Watcher, "show", Any, "Is that a wheel? What does she want with a wheel?"),
    l(Watcher, "measure", Any, "She never writes it down. She knows it already."),
];

/// Her shoulders, drawn up; the end of her neck from there; her face.
const HER: P3 = [0.0, -1.52, 0.10];
const NECK: P3 = [0.0, 0.16, -0.03];
const MIEN: P3 = [0.0, 0.40, -0.21];
const DEEP: f32 = 4.40;
/// The lazy tongs: so many crosses, and how long a bar of them is.
const CROSSES: usize = 7;
const BAR: f32 = 0.70;
const PINS: usize = 46;
const TAPES: usize = 5;
/// Where each tape comes out, on which sleeve.
const SLEEVES: [(&str, f32); TAPES] = [("left", 0.035), ("left", 0.0), ("left", -0.035), ("right", 0.02), ("right", -0.02)];
/// Where the end of each lies when nobody is being measured: it hangs out of the sleeve by a hand's breadth, and looks about.
const HOOPS: usize = 6;

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.2) } else { S::BONE };
    let bright = if black { S::STEEL } else { S::BRASS };
    let cloth = if black { S::ENAMEL_RED } else { S::HIDE.dyed(0x7C2A26, 0.75) };
    idle::build(k);
    let car = carriage(k, s, 0.90, 0.85);
    // ------------------------------------------------------------------ up there with her: a roll of drawings like a blind, right across; and the book of samples, on a bar beside her, as long as a man
    k.on(car, |k| {
        k.tube([-0.56, -0.42, -0.40], [0.56, -0.42, -0.40], 0.085, 12, if black { S::PLATE_DARK } else { S::ENAMEL.rust(-0.1, 4.0) });
        for x in [-0.60f32, 0.60] { k.tube([x - 0.018, -0.42, -0.40], [x + 0.018, -0.42, -0.40], 0.115, 12, bright); k.beam([x, -0.42, -0.40], [x * 0.30, -0.295, -0.18], 0.035, 0.05, S::IRON); }
        k.beam([0.18, -0.295, 0.17], [0.74, -0.40, 0.30], 0.04, 0.05, S::IRON);
    });
    k.part("book", [0.74, -0.42, 0.30], |k| {
        k.tube([0.0, 0.03, -0.26], [0.0, 0.03, 0.26], 0.018, 7, bright);
        for i in 0..5 {
            let m = [S::PLATE_DARK, S::ENAMEL_GREEN, S::ENAMEL, S::ENAMEL_RED, S::COPPER][i];
            k.part_r(&format!("swatch.{i}"), [0.018 * (i as f32 - 2.0), 0.0, 0.0], [0.0, 0.0, 2.4 * (i as f32 - 2.0)], |k| {
                k.cube([0.0, -0.86, 0.0], [0.010, 1.68, 0.46], if i == 0 { S::HIDE } else { S::IRON });
                // (a row of little plates: what it can be had in)
                for q in 0..4 { for z in 0..2 { let y = -0.22 - 0.42 * q as f32; k.cube([if i < 3 { -0.009 } else { 0.009 }, y, -0.11 + 0.22 * z as f32], [0.010, 0.34, 0.18], [m, S::ENAMEL_GREEN, S::COPPER, S::ENAMEL_RED, S::HIDE, S::ENAMEL, S::PLATE_DARK][(i * 3 + q * 2 + z) % 7]); } }
            });
        }
    });
    // ------------------------------------------------------------------ the lazy tongs: crosses of flat brass, one under the other
    for i in 0..CROSSES {
        for q in 0..2 {
            k.on(car, |k| k.part(&format!("bar.{i}.{q}"), [0.0, -0.50, 0.10 + 0.012 * q as f32], |k| {
                k.cube([0.0; 3], [BAR, 0.034, 0.010], if i == 3 && s.variant == 1 { S::IRON } else { bright });
                for x in [-BAR * 0.5, 0.0, BAR * 0.5] { k.tube([x, 0.0, -0.013], [x, 0.0, 0.013], 0.017, 7, S::STEEL); }
            }));
        }
    }
    // ------------------------------------------------------------------ herself. A coat hanger with a hook of steel, and what is on it
    let her = k.part("her", HER, |k| {
        k.gut(&[(Vec3::new(0.0, 0.70, 0.13), 0.016), (Vec3::new(0.055, 0.78, 0.12), 0.016), (Vec3::new(0.110, 0.72, 0.12), 0.016), (Vec3::new(0.090, 0.63, 0.13), 0.016), (Vec3::new(0.015, 0.56, 0.16), 0.016), (Vec3::new(0.0, 0.40, 0.19), 0.017), (Vec3::new(0.0, 0.12, 0.14), 0.018)], 7, S::STEEL);
        k.gut(&[(Vec3::new(-0.62, -0.13, 0.04), 0.020), (Vec3::new(-0.42, -0.02, 0.07), 0.034), (Vec3::new(-0.12, 0.09, 0.10), 0.042), (Vec3::new(0.12, 0.09, 0.10), 0.042), (Vec3::new(0.42, -0.02, 0.07), 0.034), (Vec3::new(0.62, -0.13, 0.04), 0.020)], 8, if black { S::BLACK_IRON } else { S::HIDE.dyed(0x5C3A22, 0.6) });
        k.gut(&[(Vec3::new(-0.60, -0.15, 0.04), 0.012), (Vec3::new(0.60, -0.15, 0.04), 0.012)], 5, S::STEEL);
        // two cushions, as large as heads, one on either shoulder; and between them a dummy that stands for nobody
        k.both(|k| { k.loft(&[([0.24, 0.06, 0.03], [0.26, 0.22], 2.2), ([0.36, 0.075, 0.02], [0.30, 0.30], 2.2), ([0.50, 0.015, 0.02], [0.27, 0.27], 2.2), ([0.61, -0.075, 0.02], [0.13, 0.15], 2.0)], [1.0, -0.35, 0.0], 9, cloth); });
        k.loft(&[([0.0, 0.115, 0.01], [0.17, 0.15], 2.4), ([0.0, 0.03, 0.01], [0.40, 0.23], 2.6), ([0.0, -0.16, 0.0], [0.38, 0.25], 2.6), ([0.0, -0.36, 0.01], [0.26, 0.19], 2.4), ([0.0, -0.44, 0.01], [0.30, 0.22], 2.4)], [0.0, 1.0, 0.0], 12, if black { S::PLATE_DARK } else { S::HIDE.dyed(0xB9A684, 0.8) });
        for (a, b) in [([0.0f32, 0.10f32, -0.075f32], [0.0f32, -0.42f32, -0.105f32]), ([-0.13, 0.06, -0.10], [-0.10, -0.40, -0.10]), ([0.13, 0.06, -0.10], [0.10, -0.40, -0.10])] { k.gut(&[(a.into(), 0.003), (((Vec3::from(a) + Vec3::from(b)) * 0.5) + Vec3::NEG_Z * 0.026, 0.003), (b.into(), 0.003)], 4, if black { S::ENAMEL_RED } else { S::BLACK_IRON }); }
        k.lathe([0.0, 0.10, -0.01], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.095, 0.02], [0.105, 0.05], [0.085, 0.06]], 12, bright);
        // the needles. Every one of them was somebody's
        let mut d = k.dice.fork("pins");
        for i in 0..PINS {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (a, h) = (d.range(-1.25, 1.25), d.range(0.0, 1.0));
            let c = Vec3::new(side * (0.27 + 0.33 * h), 0.075 - 0.13 * h * h, 0.02);
            let out = Vec3::new(side * d.range(-0.10, 0.45), a.cos(), a.sin() * 0.9).normalize();
            let long = d.range(0.10, if i % 7 == 0 { 0.34 } else { 0.21 });
            let p = c + out * 0.115;
            k.cone(p.into(), (p + out * long).into(), 0.0042, 0.0024, 4, S::BLADE);
            if i % 3 == 0 { let e = p + out * long; k.cone(e.into(), (e + out * 0.014).into(), 0.0105, 0.0070, 5, [S::ENAMEL_RED, S::ENAMEL, S::ENAMEL_GREEN, bright][(i / 3) % 4]); }
        }
        k.cone([0.33, 0.20, -0.06], [0.42, 0.55, -0.10], 0.0060, 0.0030, 5, S::BLADE);
        k.gut(&[(Vec3::new(0.42, 0.54, -0.10), 0.002), (Vec3::new(0.52, 0.30, -0.16), 0.002), (Vec3::new(0.55, 0.02, -0.20), 0.002), (Vec3::new(0.58, -0.26, -0.18), 0.002)], 3, S::ENAMEL_RED);
    });
    // the dress: hoops of steel on ribbons, one under the other, the wider the lower. There is nobody in it
    let mut on = her;
    for i in 0..HOOPS {
        let u = i as f32 / (HOOPS - 1) as f32;
        let r = 0.17 + 0.33 * u.powf(0.8);
        let at = if i == 0 { [0.0, -0.46, 0.01] } else { [0.0, -0.165, 0.0] };
        let last = 0.17 + 0.33 * ((i as f32 - 1.0).max(0.0) / (HOOPS - 1) as f32).powf(0.8);
        on = k.on(on, |k| k.part(&format!("hoop.{i}"), at, |k| {
            k.gut(&(0..=20).map(|q| { let (sn, c) = (q as f32 / 20.0 * TAU).sin_cos(); (Vec3::new(sn * r, 0.0, c * r * 0.86), 0.0075) }).collect::<Vec<_>>(), 5, if i % 2 == 0 { S::STEEL } else { S::BLADE });
            if i > 0 { for q in 0..8 { let (sn, c) = ((q as f32 + 0.5) / 8.0 * TAU).sin_cos(); k.beam([sn * r, 0.0, c * r * 0.86], [sn * last, 0.165, c * last * 0.86], 0.022, 0.004, if black { S::ENAMEL_RED } else { S::WEBBING.dyed(0xC9BDA2, 0.9) }); } }
        }));
    }
    // what is in it instead: five drums on a post, and on each a tape. They turn when something is measured
    k.on(her, |k| {
        k.tube([0.0, -0.44, 0.01], [0.0, -1.24, 0.01], 0.020, 7, S::IRON);
        for i in 0..TAPES {
            k.part(&format!("reel.{i}"), [0.0, -0.56 - 0.145 * i as f32, 0.01], |k| {
                k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.105, 0.0], [0.105, 0.006], [0.082, 0.008], [0.082, 0.052], [0.105, 0.054], [0.105, 0.060]], 12, if i % 2 == 0 { bright } else { S::STEEL }).band(F::Skin, 0.008, 0.042, S::WARNING);
                k.cube([0.088, 0.036, 0.0], [0.020, 0.012, 0.020], S::ENAMEL_RED);
            });
        }
        // a lamp hangs among them: from outside one sees them go round
        k.part("glow.dress", [0.0, -1.27, 0.01], |k| { k.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[0.018, 0.0], [0.034, 0.02], [0.030, 0.06], [0.010, 0.075]], 8, if black { S::LAMP_COLD } else { S::LAMP_AMBER }); k.lamp([0.0, -0.04, 0.0], if black { [0.70, 0.86, 1.0] } else { [1.0, 0.74, 0.42] }, 3.2); });
    });
    k.on(her, |k| k.part("neck", NECK, |k| {
        super::throat::throat_in(k, 0, [0.0; 3], true, s.house);
        // (a loupe on a wire, that comes down before one eye when she has to look closely. It touches nobody)
        k.gut(&[(Vec3::new(0.11, -0.03, 0.05), 0.007), (Vec3::new(0.235, 0.08, 0.10), 0.006), (Vec3::new(0.245, 0.30, 0.02), 0.006)], 5, S::STEEL);
        k.part("loupe", [0.245, 0.30, 0.02], |k| { k.tube([-0.012, 0.0, 0.0], [0.012, 0.0, 0.0], 0.014, 7, bright); k.gut(&[(Vec3::ZERO, 0.0055), (Vec3::new(-0.01, 0.10, -0.16), 0.005), (Vec3::new(-0.10, 0.12, -0.265), 0.005)], 5, S::STEEL); k.tube([-0.150, 0.115, -0.285], [-0.150, 0.115, -0.245], 0.052, 12, bright); k.tube([-0.150, 0.115, -0.288], [-0.150, 0.115, -0.242], 0.042, 12, S::GLASS); });
    }));
    // ------------------------------------------------------------------ the drawings, on one long roll: what each of them is going to be, as large as life. (They are made before the arms, or no hand would find where they hang)
    for w in 1..=sheet::KINDS {
        k.on(car, |k| k.part(&format!("sheet.{w}"), [0.0, -0.42, -0.488], |k| {
            k.cube([0.0, -sheet::HIGH * 0.5, 0.0], [sheet::WIDE, sheet::HIGH, 0.006], if black { S::PLATE_DARK.lit(0.6) } else { S::ENAMEL.dyed(0x23406E, 0.94).rust(-0.3, 4.0) }).draw(F::Back, |t, d| sheet::draws(t, d, w, black, true)).draw(F::Front, |t, d| sheet::draws(t, d, w, black, false));
            k.tube([-sheet::WIDE * 0.5 - 0.03, -sheet::HIGH, 0.0], [sheet::WIDE * 0.5 + 0.03, -sheet::HIGH, 0.0], 0.017, 7, bright);
        }));
    }
    // ------------------------------------------------------------------ two arms in sleeves that stop at the elbow, and out of them come the tapes
    k.bare = true;
    for (n, x) in [("left", -1.0f32), ("right", 1.0)] { k.on(her, |k| k.arm(n, [x * 0.52, -0.10, 0.00], [-12.0, 0.0, -x * 52.0], Size { upper: 0.62, fore: 0.66, heft: 0.042 }, look(s.house, false), Tool::Hand(0.150))); }
    k.bare = false;
    for a in 0..2 { let u = k.arms[a].upper; k.on(u, |k| { k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.070, 0.0], [0.082, 0.10], [0.078, 0.30], [0.105, 0.52], [0.092, 0.525]], 10, if black { S::PLATE_DARK } else { S::BLACK_IRON.lit(0.8) }).band(F::Skin, 0.48, 0.04, bright); }); }
    // (between two fingers of the left she has the chalk; in the right a pair of shears, that she never needs)
    let (tl, tr) = (k.arms[0].tool, k.arms[1].tool);
    k.on(tl, |k| k.part("chalk", [0.0, -0.150, -0.055], |k| { k.cube_r([0.0, 0.0, 0.0], [0.052, 0.034, 0.010], [0.0, 0.0, 20.0], S::ENAMEL.rust(-0.3, 3.0)); }));
    k.on(tr, |k| k.part("shears", [0.0, -0.140, -0.030], |k| { for q in [-1.0f32, 1.0] { k.turned([0.0; 3], [0.0, 0.0, 7.0 * q], |k| { k.gut(&(0..=8).map(|i| { let (sn, c) = (i as f32 / 8.0 * TAU).sin_cos(); (Vec3::new(0.022 * q + sn * 0.021, 0.055 + c * 0.028, 0.0), 0.0050) }).collect::<Vec<_>>(), 4, S::BLACK_IRON); k.hull([[-0.010, -0.22, -0.003], [0.004, -0.22, -0.003], [0.004, -0.22, 0.003], [-0.010, -0.22, 0.003], [-0.014, 0.028, -0.004], [0.014, 0.028, -0.004], [0.014, 0.028, 0.004], [-0.014, 0.028, 0.004]], S::BLADE); }); } k.tube([0.0, 0.0, -0.008], [0.0, 0.0, 0.008], 0.010, 7, bright); }));
    // ------------------------------------------------------------------ the tapes. Each has an end of brass that finds its way by itself
    for (i, (sleeve, z)) in SLEEVES.into_iter().enumerate() {
        let a = k.arms.iter().position(|a| a.name == sleeve).unwrap_or(0);
        let (cuff, side) = (k.arms[a].upper, if a == 0 { -1.0f32 } else { 1.0 });
        let tip = k.part(&format!("tip.{i}"), [side * 0.75, -2.0, -0.35], |k| { k.cube([0.0, 0.0, 0.0], [0.030, 0.024, 0.009], bright); k.cube([0.0, -0.016, -0.004], [0.034, 0.008, 0.018], bright); });
        const N: usize = 20;
        let pitch = 0.095;
        let one = k.cast(|k| { k.cube([0.0; 3], [0.024, pitch * 1.12, 0.0035], if i == 3 { S::ENAMEL } else { S::WARNING }).draw(F::Front, |t, _| { for y in 0..t.h { if y % 2 == 0 { t.put(0, y, [26, 22, 20, 255]); } } }); });
        let links = (0..N).map(|q| { let b = k.free_bone(format!("tape.{i}.{q}")); k.on(b, |k| k.put(&one, Affine3A::IDENTITY)); b }).collect();
        k.joins.push(Join::Cord(Cord { links, a: (cuff, Vec3::new(z, 0.53, -0.03), Vec3::new(0.0, 1.0, -0.25)), b: (tip, Vec3::new(0.0, 0.014, 0.0), Vec3::Y), long: pitch * N as f32, stiff: 1.6, hang: 0.6, chain: false, live: 0.0 }));
    }
    // the fan of colours, shut in her left hand
    for i in 0..7 { let t = tl; k.on(t, |k| k.part(&format!("fan.{i}"), [0.0, -0.150, -0.045 - 0.006 * i as f32], |k| { k.cube([0.0, -0.10, 0.0], [0.052, 0.24, 0.005], [S::ENAMEL.dyed(0x2F5F9E, 0.95), S::ENAMEL_GREEN, S::ENAMEL_RED, S::WARNING, S::ENAMEL, S::ENAMEL.dyed(0x6A3E7A, 0.95), S::PLATE_DARK][i]); })); }
    if black { for (i, w) in ["STAND", "YOU", "WHICH", "SHE WAS", "WELL?"].into_iter().enumerate() { k.part(&format!("card.{i}"), [0.0; 3], |k| { k.cube([0.0, 0.0, 0.0], [0.16 * w.len() as f32 * 0.60 + 0.06, 0.20, 0.010], S::ENAMEL).kept(F::Front, w, 1, 0x9A1E14); }); } }
    k.socket("mien", [0.0, HER[1] + MIEN[1], HER[2] + MIEN[2]], [0.0, 0.0, -1.0]);
}

/// How far down she is, and before whom.
fn lowered(n: &Now) -> Vec3 {
    let (face, there) = whom(n);
    let r = n.rides.unwrap_or(Rides { down: 1.0, ..Default::default() });
    let mine = Vec3::from(HER) + Vec3::from(MIEN);
    // (she looks at them from a little below: from there one sees how something hangs)
    let y = (face.y - 0.10 - mine.y).clamp(-DEEP - HER[1], 0.0);
    let z = (face.z + APART + 0.22 - mine.z).clamp(-2.4, 0.65);
    Vec3::new(if there { face.x.clamp(-0.35, 0.35) } else { 0.0 }, y, z) * s01(r.down)
}
/// Where her hook is on her. While she travels the tongs are shut, and she has hold of the ring over her with both hands and trails behind it, flat under the ceiling, like a coat that somebody carries off:
/// so many degrees, with the hook there.
const HOOK: P3 = [0.055, 0.74, 0.12];
const LIES: f32 = -79.0;
const THERE: P3 = [0.055, -0.665, 0.10];
/// The lazy tongs are as long as they have to be: every bar turns about its middle, and they get narrower as they get longer.
fn stretches(rig: &Rig, p: &mut Pose, to: Vec3) {
    // (from the pin under the carriage to the hook)
    let far = to - Vec3::new(0.0, -0.50, 0.10);
    let one = (far.length() / CROSSES as f32).clamp(0.02, BAR * 0.985);
    let deg = (one / BAR).asin().to_degrees();
    let way = far.normalize_or(Vec3::NEG_Y);
    let lean = Quat::from_rotation_arc(Vec3::NEG_Y, way);
    for i in 0..CROSSES {
        let mid = way * one * (i as f32 + 0.5);
        for q in 0..2 {
            let b = rig.bone(&format!("bar.{i}.{q}"));
            p.slide(b, mid);
            p.turn[b as usize] = lean * Quat::from_rotation_z(if q == 0 { deg } else { -deg }.to_radians());
        }
    }
}
/// Where the end of a tape is when it has nothing to measure: it hangs before her sleeve, and sniffs about.
fn sniffs(rig: &Rig, i: usize, c: f32, s: u64) -> (Spot, Quat) {
    let her = rig.bone("her");
    let side = if i < 3 { -1.0f32 } else { 1.0 };
    let q = Vec3::new(side * (0.78 + 0.05 * i as f32), -0.62 - 0.11 * ((i * 3) % 5) as f32, -0.30 - 0.05 * (i % 3) as f32);
    let t = c * 0.55 + i as f32 * 1.7;
    (Spot::On(her, q + Vec3::new(stir(t, s), 0.7 * stir(t * 1.1, s ^ 3), stir(t * 0.9, s ^ 5)) * 0.085), Quat::from_rotation_y(0.7 * stir(t * 0.8, s ^ 7)) * Quat::from_rotation_x(-0.5 + 0.7 * stir(t * 0.9, s ^ 9)))
}
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64, n.clock);
    let her = rig.bone("her");
    let r = n.rides.unwrap_or(Rides { down: 1.0, ..Default::default() });
    idle::knows(rig, p, n, [[-1.2, -4.4, -2.2], [1.2, -1.0, -0.6]]);
    runs(rig, p, n, "none");
    let go = r.speed.clamp(-1.5, 1.5);
    let to = lowered(n) + Vec3::new(stir(c * 0.21, s) * 0.022, stir(c * 0.29, s ^ 2) * 0.010, 0.0);
    let drawn = 1.0 - s01(r.down);
    let flat = Quat::from_rotation_x((LIES * drawn).to_radians());
    // (she turns about her hook, and it is the hook that the tongs have)
    let hook = (Vec3::from(HER) + to + Vec3::from(HOOK)).lerp(THERE.into(), drawn);
    let to = hook - flat * Vec3::from(HOOK) - Vec3::from(HER);
    p.slide(her, to);
    p.turn(her, Vec3::X, LIES * drawn + 6.0 * go * (1.0 - drawn) + 1.0 * stir(c * 0.23, s ^ 3));
    p.turn(her, Vec3::Z, 2.2 * stir(c * 0.19, s ^ 4));
    p.turn(her, Vec3::Y, 5.0 * stir(c * 0.11, s ^ 5));
    stretches(rig, p, hook);
    // (drawn up, the dress folds together, hoop upon hoop)
    for i in 0..HOOPS {
        let b = rig.bone(&format!("hoop.{i}"));
        if i > 0 { p.slide(b, Vec3::Y * 0.120 * drawn); }
        p.turn(b, Vec3::X, -1.6 * go + 1.1 * stir(c * 0.5 - i as f32 * 0.4, s ^ 6));
        p.turn(b, Vec3::Z, 1.1 * stir(c * 0.43 - i as f32 * 0.4, s ^ 7));
    }
    for i in 0..TAPES {
        let b = rig.bone(&format!("tip.{i}"));
        let (at, turn) = sniffs(rig, i, c, s ^ (60 + i as u64));
        lies(p, b, at, turn);
        if let Some(k) = has_cord(rig, &format!("tape.{i}")) { p.cords[k].long = Some(0.0); }
        p.turn(rig.bone(&format!("reel.{i}")), Vec3::Y, 24.0 * stir(c * 0.55 + i as f32 * 1.7, s ^ (60 + i as u64)));
    }
    for i in 0..5 { p.turn(rig.bone(&format!("swatch.{i}")), Vec3::Z, 0.5 * stir(c * 0.4 + i as f32, s ^ 8)); }
    // (the book is as long as a man: it is laid up flat behind her as she goes)
    p.turn(rig.bone("book"), Vec3::X, -80.0 * drawn - 4.0 * go * (1.0 - drawn) + 0.8 * stir(c * 0.3, s ^ 9));
    // ---- what is not wanted just now is not there
    for w in 1..=sheet::KINDS { p.grow[rig.bone(&format!("sheet.{w}")) as usize] = Vec3::splat(GONE); }
    for i in 0..7 { p.grow[rig.bone(&format!("fan.{i}")) as usize] = Vec3::splat(GONE); }
    if sp.house == 1 { for i in 0..5 { p.grow[rig.bone(&format!("card.{i}")) as usize] = Vec3::splat(GONE); } }
    // ---- she looks at whoever it is by pieces: shoulder, arm, height; and at whoever comes, up and down
    let late = since(n.clocks.near.max(n.clocks.stare) - 0.6, 0.9, 1.4);
    let mine = Vec3::from(HER) + to + flat * Vec3::from(MIEN);
    let (face, _) = whom(n);
    if n.t.is_none() {
        let k = (c / 2.6).floor();
        let u = s01((c / 2.6 - k) / 0.22);
        let part = |k: f32| [Vec3::new(0.24, -0.20, 0.0), Vec3::new(-0.24, -0.20, 0.0), Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.36, -0.05, 0.0), Vec3::new(0.0, -1.2, 0.0)][(crate::dice::at(k as i32, 5, s) * 4.99) as usize];
        let you = n.eyes.map(|e| e + Vec3::Y * (-0.7 + 0.8 * (c * 0.55).sin()));
        let at = face + part(k - 1.0).lerp(part(k), u);
        let [y, x] = towards(Vec3::ZERO, flat.inverse() * (at.lerp(you.unwrap_or(at), late) - mine));
        p.turn[rig.bone("neck") as usize] = Quat::from_rotation_y((y.clamp(-85.0, 85.0) + 2.0 * stir(c * 0.2, s ^ 12)).to_radians()) * Quat::from_rotation_x(x.clamp(-34.0, 20.0 + 54.0 * drawn).to_radians());
    }
    super::throat::alive(rig, p, n, 0);
    p.turn(rig.bone("loupe"), Vec3::X, 62.0 * (1.0 - s01(r.down) * 0.0) + 2.0 * stir(c * 0.6, s ^ 14));
    p.lamp[lamp_on(rig, "glow.dress")] *= 0.80 + 0.06 * stir(c * 2.1, s ^ 15);
    let car = rig.bone("car");
    hand_goes(rig, p, "left", (her, [-0.30, -0.30, -0.42], [0.35, -0.80, -0.45]), (car, [-0.20, -0.42, -0.05], [0.0, 0.92, -0.38]), drawn, 30.0, 0.15 * (1.0 - drawn), c, s ^ 20);
    hand_goes(rig, p, "right", (her, [0.36, -0.46, -0.34], [-0.10, -0.95, -0.25]), (car, [0.20, -0.42, -0.05], [0.0, 0.92, -0.38]), drawn, 0.0, 0.10 * (1.0 - drawn), c, s ^ 21);
    if n.t.is_none() { idle::acts(rig, sp, p, n, "tailor", 16.0 * super::tower_kit::secs(1.0), &|q, i| act(q, rig, i)); }
}
fn rests(s: &mut Score, rig: &Rig) {
    let her = rig.bone("her");
    for (n, at, way, roll) in [("left", [-0.30f32, -0.30f32, -0.42f32], [0.35f32, -0.80f32, -0.45f32], 30.0f32), ("right", [0.36, -0.46, -0.34], [-0.10, -0.95, -0.25], 0.0)] {
        let a = rig.arm(n);
        s.rests(a, Spot::on(her, at), Way::With(her, Vec3::from(way).normalize()));
        s.rolled(a, roll);
    }
}
/// Between one and the next: a needle is drawn out of her shoulder and put in again elsewhere; she turns a leaf of the book; or she cuts something that is not there.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    rests(s, rig);
    let her = rig.bone("her");
    match i % 3 {
        0 => {
            let mut h = s.hand_at(rig.arm("left"), 0.8);
            for (x, y) in [(0.34f32, 0.27f32), (-0.36, 0.26)] {
                s.point(&h, Way::With(her, Vec3::new(0.1 * x.signum(), -0.95, 0.2)), 0.9);
                s.to(&mut h, Spot::on(her, [x, y + 0.10, -0.03]), 1.6, Ease::Soft);
                s.to(&mut h, Spot::on(her, [x, y, -0.03]), 0.5, Ease::Stalk);
                s.sound(h.t, "arm.mill.needle", Spot::on(her, [x, y, 0.0]), 0.22, 1.5);
                s.wait(&mut h, 0.4);
            }
            s.home(&mut h, 1.6);
        }
        1 => {
            let mut h = s.hand_at(rig.arm("right"), 0.7);
            for k in 0..3 { let b = rig.bone(&format!("swatch.{}", 4 - k)); s.go(b, Dof::RZ, 2.6 + 2.2 * k as f32, 1.0, 26.0 - 6.0 * k as f32, Ease::Soft); s.go(b, Dof::RZ, 11.5 + 0.5 * k as f32, 0.9, 0.0, Ease::Soft); s.sound(2.8 + 2.2 * k as f32, "arm.mill.leaf", Spot::on(b, [0.0, -0.8, 0.0]), 0.30, 0.9); }
            s.wait(&mut h, 9.0);
        }
        _ => {
            let mut h = s.hand_at(rig.arm("right"), 0.6);
            s.point(&h, Way::With(her, Vec3::new(-0.75, -0.15, -0.6)), 0.8);
            s.to(&mut h, Spot::on(her, [0.18, -0.18, -0.50]), 1.3, Ease::Soft);
            for k in 0..5 { s.to(&mut h, Spot::on(her, [0.18 - 0.07 * k as f32, -0.18, -0.52]), 0.42, Ease::Snap); s.sound(h.t - 0.1, "arm.mill.snip", Spot::on(her, [0.1, -0.18, -0.5]), 0.35, 1.0 + 0.03 * k as f32); s.wait(&mut h, 0.35); }
            s.home(&mut h, 1.4);
        }
    }
    s.end(16.0 * super::tower_kit::secs(1.0));
}

/// The end of a tape goes there, as a snail does, and lies; its drum turns.
fn tip(s: &mut Score, rig: &Rig, i: usize, t: f32, long: f32, at: Spot, turn: Quat, e: Ease) -> f32 {
    let (b, reel) = (rig.bone(&format!("tip.{i}")), rig.bone(&format!("reel.{i}")));
    let was = s.now(reel, Dof::RY, t);
    s.go(reel, Dof::RY, t, long, was + 260.0 * long.min(1.6), Ease::Soft);
    s.rides(rig, b, t, long, at, turn, e, [0.0, 0.05, 0.0])
}
fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let face = face_of(j);
    hangs_there(&mut s, j, face);
    rests(&mut s, rig);
    let (her, neck) = (rig.bone("her"), rig.bone("neck"));
    let glow = lamp_on(rig, "glow.dress");
    let speaks = sp.house != 1;
    let card = |s: &mut Score, rig: &Rig, i: usize, t: f32, long: f32| {
        if speaks { return; }
        let (c, a) = (rig.bone(&format!("card.{i}")), rig.arm("right"));
        let mut h = s.hand_at(a, t - 0.9);
        s.point(&h, Way::With(her, Vec3::new(0.0, 1.0, -0.15)), 0.7);
        s.to(&mut h, Spot::on(her, [0.30, 0.04, -0.50]), 0.9, Ease::Soft);
        s.set(c, Dof::Size, 1.0 / GONE - 1.0);
        s.shown(c, t - 0.5, long + 0.5, true);
        s.rides(rig, c, 0.0, 0.0, Spot::on(her, [0.30, 0.15, -0.51]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        h.t = t + long;
        s.home(&mut h, 1.0);
    };
    let side = s.dice.sign();
    let slow = 1.0 + 0.5 * j.cruel;
    s.sees(0, 0.5, Some(Spot::on(neck, [0.0, 0.22, -0.18])));
    s.go(neck, Dof::RZ, 0.6, 1.0, 8.0 * side, Ease::Soft);
    s.lamp(glow, 0.0, 1.0, 1.4);
    let t = 1.2;
    let end = match j.option {
        1 => {
            // ---- it comes down off its roll between the two of them; and she looks at it from behind, and then round it
            let b = rig.bone(&format!("sheet.{}", (j.kind.max(1) as usize).min(sheet::KINDS)));
            s.set(b, Dof::Size, 1.0 / GONE - 1.0);
            s.shown(b, t, 60.0, true);
            // (as low as they hang: that its eyes are where theirs are)
            let low = (face.y + 0.42 + 0.42).min(0.0);
            s.set(b, Dof::Long, -0.98);
            let notch = if s.dice.chance(0.5) { Ease::Notch(5) } else { Ease::Oil };
            let down = s.go(b, Dof::Long, t, 1.9 * slow, 0.0, notch);
            s.go(b, Dof::Y, t + 0.3, 1.8 * slow, low, Ease::Oil);
            s.sound(t, "arm.mill.ratchet", Spot::on(b, [0.0; 3]), 0.5, 0.9);
            s.sound(down, "arm.mill.taut", Spot::on(b, [0.0, -sheet::HIGH, 0.0]), 0.4, 1.2);
            s.sees(0, t + 0.8, Some(Spot::on(b, [0.0, -0.8, 0.0])));
            s.shows(0, down + 0.4, 0.8, Feeling::Fear, 0.8);
            s.cue(down + 0.3, What::Dread(0.7));
            s.say(down + 0.2, Voice::Head, "show");
            card(&mut s, rig, 1, down + 0.4, 3.0);
            s.say(down + 2.6, Voice::Watcher, "show");
            // (a finger with chalk goes to where the hands are in it, and then to where theirs are)
            let mut h = s.hand_at(rig.arm("left"), down + 0.6);
            s.point(&h, Way::Dir(Vec3::new(0.0, -0.2, -1.0)), 0.8);
            // (she draws herself up a little for that, and looks over the edge of it as well)
            let there = sheet::hands_at(j.kind);
            let hangs = (face.y - 0.10 - HER[1] - MIEN[1]).clamp(-DEEP - HER[1], 0.0) + HER[1] - 0.10;
            let top = there.iter().map(|p| low - 0.42 + p.1).fold(f32::MIN, f32::max);
            s.go(her, Dof::Y, down - 0.5, 1.5, (top - 0.66 - hangs).clamp(0.0, 1.9), Ease::Oil);
            s.go(neck, Dof::RY, down + 0.5, 1.2, -18.0 * side, Ease::Soft);
            let on = |x: f32, y: f32| Spot::on(b, [x, y, 0.05]);
            for (x, y) in there {
                // (and moves over so far that the hand that points is before what it points at)
                s.go(her, Dof::X, h.t, 0.9, (x + 0.42).clamp(-0.9, 0.9), Ease::Soft);
                s.to(&mut h, on(x, y), 1.0, Ease::Stalk); s.sound(h.t, "arm.mill.chalk", on(x, y), 0.30, 1.2); s.wait(&mut h, 0.7 * slow); }
            s.deed(h.t, Deed::Serve(1));
            s.say(h.t - 0.8, Voice::Victim, "asked");
            s.wait(&mut h, 1.2);
            let up = h.t;
            s.home(&mut h, 1.4);
            s.go(her, Dof::X, up, 1.3, 0.0, Ease::Soft);
            s.go(her, Dof::Y, up + 0.2, 1.4, 0.0, Ease::Oil);
            s.go(neck, Dof::RY, up, 1.0, 0.0, Ease::Soft);
            s.go(b, Dof::Long, up + 0.5, 1.1, -0.98, Ease::In);
            s.go(b, Dof::Y, up + 0.5, 1.1, 0.0, Ease::In);
            s.sound(up + 0.6, "arm.mill.spool", Spot::on(b, [0.0; 3]), 0.5, 1.1);
            s.shown(b, up + 1.62, 60.0, false);
            up + 2.0
        }
        2 => {
            // ---- seven colours, in a fan; it stops at two of them
            let mut h = s.hand_at(rig.arm("left"), t - 0.3);
            s.point(&h, Way::With(her, Vec3::new(0.15, 0.95, -0.25)), 0.9);
            s.to(&mut h, Spot::on(her, [-0.16, 0.06, -0.62]), 1.3, Ease::Soft);
            let open = h.t;
            for i in 0..7 { let b = rig.bone(&format!("fan.{i}")); s.set(b, Dof::Size, 1.0 / GONE - 1.0); s.shown(b, 0.0, 60.0, false); s.shown(b, open - 0.7, 60.0, true); s.go(b, Dof::RZ, open, 0.5 + 0.06 * i as f32, 16.0 * (i as f32 - 3.0), Ease::Snap); }
            s.sound(open + 0.1, "arm.mill.leaf", Spot::on(her, [-0.16, 0.1, -0.6]), 0.4, 1.4);
            s.say(open + 0.4, Voice::Head, "colour");
            card(&mut s, rig, 2, open + 0.6, 3.2);
            s.deed(open + 0.9, Deed::Ask);
            s.sees(0, open + 0.3, Some(Spot::on(her, [-0.16, 0.25, -0.62])));
            for (k, i) in [0usize, 1].into_iter().enumerate() { let b = rig.bone(&format!("fan.{i}")); s.go(b, Dof::Y, open + 1.0 + 0.7 * k as f32, 0.3, -0.05, Ease::Out); s.go(b, Dof::Y, open + 1.8 + 0.7 * k as f32, 0.4, 0.0, Ease::Soft); }
            let wait = s.dice.range(2.4, 4.0) * slow;
            s.say(open + 1.4 + wait * 0.6, Voice::Victim, "asked");
            let said = open + 1.8 + wait;
            // (the blue goes back into the hand; the green one stays)
            for i in 0..7 { if i != 1 { let b = rig.bone(&format!("fan.{i}")); s.go(b, Dof::RZ, said + 0.03 * i as f32, 0.35, -34.0, Ease::Snap); } }
            s.go(rig.bone("fan.1"), Dof::Y, said + 0.2, 0.3, -0.06, Ease::Out);
            s.sound(said + 0.1, "arm.mill.tick", Spot::on(her, [-0.16, 0.1, -0.6]), 0.45, 1.0);
            s.deed(said + 0.4, Deed::Serve(2));
            s.say(said + 0.5, Voice::Head, "noted");
            s.shows(0, said + 0.8, 0.5, Feeling::Grief, 0.5);
            s.go(neck, Dof::RX, said + 0.4, 0.3, -9.0, Ease::Soft);
            s.go(neck, Dof::RX, said + 0.9, 0.5, 0.0, Ease::Soft);
            h.t = said + 2.0;
            for i in 0..7 { s.shown(rig.bone(&format!("fan.{i}")), h.t + 0.2, 60.0, false); }
            s.home(&mut h, 1.4);
            h.t + 0.3
        }
        3 | 4 => {
            // ---- before the customer, or before the thing itself: she says it, and looks them up and down; the tapes cannot leave it alone
            let hand = j.option == 3;
            s.say(t, Voice::Head, if hand { "hand" } else { "praise" });
            card(&mut s, rig, if hand { 3 } else { 4 }, t + 0.2, 3.6);
            if !hand { s.deed(t + 0.9, Deed::Ask); }
            s.go(rig.bone("loupe"), Dof::RX, t + 0.4, 0.7, -62.0, Ease::Stalk);
            for (k, x) in [-26.0f32, 10.0, -14.0, 0.0].into_iter().enumerate() { s.go(neck, Dof::RX, t + 0.8 + 1.1 * k as f32, 0.9, x, Ease::Soft); }
            for i in [0usize, 3] {
                let sd = if i == 0 { -1.0f32 } else { 1.0 };
                let near = Spot::At(face + Vec3::new(sd * 0.55, -0.35, 0.34));
                let q = tip(&mut s, rig, i, t + 0.6 + 0.3 * sd, 1.6, near, Quat::from_rotation_x(-0.8), Ease::Stalk);
                tip(&mut s, rig, i, q + 0.4, 1.2, near.off([-0.10 * sd, 0.22, 0.03]), Quat::from_rotation_x(-0.5), Ease::Stalk);
            }
            let wait = s.dice.range(3.8, 5.6) * slow;
            if !hand { s.say(t + wait * 0.8, Voice::Victim, "asked"); s.say(t + wait + 0.9, Voice::Head, "praised"); }
            s.deed(t + wait + 0.4, Deed::Serve(j.option));
            s.go(rig.bone("loupe"), Dof::RX, t + wait + 0.6, 0.8, 0.0, Ease::Soft);
            t + wait + 2.4
        }
        _ => {
            // ---- height, shoulders, the arm, the head. They run out by themselves, one after the other, and read it off
            s.say(t + 1.2, Voice::Head, "measure");
            card(&mut s, rig, 0, t, 2.4);
            s.go(rig.bone("loupe"), Dof::RX, t + 0.2, 0.7, -62.0, Ease::Stalk);
            let flat = |deg: f32| Quat::from_rotation_z(deg.to_radians());
            let tall = j.tall.max(1.2);
            // (the height: beside them, from over the head down to the soles; two ends, one goes up and one goes down)
            let by = if side > 0.0 { 1usize } else { 3 };
            let sd = if by < 3 { -1.0f32 } else { 1.0 };
            let top = Spot::limb(J::Head, [-sd * 0.40, 0.30 * tall / 1.65, 0.0]);
            let mut q = tip(&mut s, rig, by, t + 0.3, 1.7 * slow, top, flat(0.0), Ease::Stalk);
            s.sound(q, "arm.mill.tick", top, 0.35, 1.3);
            q = tip(&mut s, rig, by, q + 0.35, 1.5 * slow, Spot::limb(J::AnkleL, [0.0; 3]).off([sd * 0.34 - 0.06, -0.02, 0.0]), flat(0.0), Ease::Oil);
            s.sound(q, "arm.mill.measure", Spot::limb(J::AnkleL, [0.0; 3]), 0.40, 1.0);
            // (the shoulders: across, from behind the one to behind the other)
            let (a, b) = (if by == 1 { 0usize } else { 1 }, if by == 3 { 4usize } else { 3 });
            let near = [J::ShoulderR, J::ShoulderL];
            let q1 = tip(&mut s, rig, a, t + 1.5, 1.5 * slow, Spot::limb(near[0], [0.10, 0.06, 0.02]), flat(-70.0), Ease::Stalk);
            let q2 = tip(&mut s, rig, b, t + 1.9, 1.5 * slow, Spot::limb(near[1], [-0.10, 0.06, 0.02]), flat(70.0), Ease::Stalk);
            s.sound(q2, "arm.mill.measure", Spot::limb(J::Neck, [0.0; 3]), 0.40, 1.15);
            s.shows(0, q1, 0.8, Feeling::Fear, 0.5);
            // (one arm: from there to the wrist)
            let arm = if side > 0.0 { (b, J::WristL) } else { (a, J::WristR) };
            let q3 = tip(&mut s, rig, arm.0, q1.max(q2) + 0.5, 1.2 * slow, Spot::limb(arm.1, [0.0, 0.0, 0.0]).off([0.0, 0.0, 0.075]), flat(0.0), Ease::Oil);
            s.sound(q3, "arm.mill.measure", Spot::limb(arm.1, [0.0; 3]), 0.40, 0.9);
            // (and the head: from over the one ear, across behind, to over the other. It does not come before the face)
            let hat = 2usize;
            let q4 = tip(&mut s, rig, hat, q3 - 0.3, 1.5 * slow, Spot::limb(J::Head, [0.27, 0.10, 0.06]), flat(-60.0), Ease::Stalk);
            let q5 = tip(&mut s, rig, hat, q4 + 0.3, 1.3 * slow, Spot::limb(J::Head, [-0.05, 0.13, 0.28]), flat(-90.0), Ease::Oil);
            s.sound(q5, "arm.mill.measure", Spot::limb(J::Head, [0.0, 0.1, 0.25]), 0.40, 1.3);
            s.say(q5 - 0.6, Voice::Watcher, "measure");
            for (k, y) in [22.0f32, -20.0, 6.0, 0.0].into_iter().enumerate() { s.go(neck, Dof::RX, t + 1.0 + 1.9 * k as f32, 1.2, -y * 0.7, Ease::Soft); }
            // (and all five go home at once, as tapes do)
            let done = q5.max(q) + 0.7;
            s.deed(done, Deed::Serve(0));
            for i in 0..TAPES { let (at, turn) = sniffs(rig, i, done, 60 + i as u64); let reel = rig.bone(&format!("reel.{i}")); let was = s.now(reel, Dof::RY, done); s.go(reel, Dof::RY, done, 0.35, was - 900.0, Ease::In); s.rides(rig, rig.bone(&format!("tip.{i}")), done + 0.03 * i as f32, 0.30, at, turn, Ease::In, [0.0; 3]); }
            s.sound(done + 0.30, "arm.mill.zing", Spot::on(her, [0.0, -0.3, 0.0]), 0.60, 1.2);
            s.go(rig.bone("loupe"), Dof::RX, done + 0.5, 0.8, 0.0, Ease::Soft);
            done + 2.0
        }
    };
    s.go(neck, Dof::RZ, end - 0.8, 1.0, 0.0, Ease::Soft);
    s.lamp(glow, end - 0.6, 1.0, 1.0);
    s.end(end + 0.6);
    s.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// However far down she is let, one bar joins the next, and the last of them the hook she hangs on.
    #[test]
    fn the_tongs_reach_from_the_rail_to_her_hook() {
        let sp = Spec::default();
        let rig = MAKE.bones(&sp);
        for (down, face) in [(0.0f32, Vec3::new(0.0, -3.0, -1.0)), (0.4, Vec3::new(0.0, -3.4, -1.0)), (1.0, Vec3::new(0.2, -2.4, -1.0)), (1.0, Vec3::new(0.0, -4.5, -1.1))] {
            let mut p = rig.still();
            habit(&rig, &sp, &mut p, &Now { clock: 5.0, rides: Some(Rides { down, whom: Some(face), ..Default::default() }), ..Default::default() });
            let f = rig.solve(&p, &[]);
            let end = |i: usize, q: usize, x: f32| f.bones[rig.bone(&format!("bar.{i}.{q}")) as usize].transform_point3(Vec3::new(x * BAR * 0.5, 0.0, 0.0));
            for i in 1..CROSSES { let d = end(i - 1, 0, -1.0).distance(end(i, 1, -1.0)); assert!(d < 0.05, "{down} {i}: {d}"); }
            let hook = f.bones[rig.bone("her") as usize].transform_point3(Vec3::new(0.055, 0.74, 0.12));
            let last = (end(CROSSES - 1, 0, -1.0) + end(CROSSES - 1, 1, 1.0)) * 0.5;
            assert!(last.distance(hook) < 0.10, "{down}: {last:?} {hook:?}");
        }
    }
}
