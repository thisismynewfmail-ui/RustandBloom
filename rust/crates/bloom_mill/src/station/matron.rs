//! The Matron. She goes on a rail before those who wait, backwards, with her face as high as theirs: under a hood as wide as an umbrella, with a lamp in it, a real head at the end of four metres of spine;
//! a short cape, and under that nothing any more but keys; and six thin arms, for the comb, the cloth, the lamp and the pen, and two only to hold something with. She combs them, puts their collars straight,
//! wipes the oil off their hands; there, now you look like somebody. And then she asks everybody for a name, whom they would like to go before them, and writes it down, and tells that one who has said it.
//! She wants to be thanked. (Two of them, on 0 and on -7, on the left; run by a head, `neck.0`.)
//!
//! Her origin is the rail (`matron_kit.rs`). It takes nobody: whoever she is about hangs where they hang, and her hands go by where they really are; for trying it out somebody is hung up before her.
//!
//! What she does (`Deed`): `tidy`: `Serve(0)`; `name`: `Ask`, `Serve(1)` when it is written; `first`: `Serve(2)`; `lamp`: `Serve(3)`; `thank`: `Ask`, `Serve(4)`.

use super::foundry::lamp_on;
use super::matron_kit::*;
use super::*;
use crate::arm::{Size, Tool};
use crate::body::{Feeling, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Hand, Voice, What};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "matron",
    name: "the Matron",
    sort: Sort::Station,
    room: [3.0, 3.0, 5.6],
    options: &[
        Choice { id: "tidy", name: "Make them tidy", about: "The hair, the collar, the hands. One wants to look like somebody.", takes: takes::NOTHING },
        Choice { id: "name", name: "Whom before you?", about: "Everybody has to give her a name. She has time.", takes: takes::NOTHING },
        Choice { id: "first", name: "Tell the other one", about: "She goes to whoever was named, and says who it was that said it.", takes: takes::NOTHING },
        Choice { id: "lamp", name: "Hold the lamp", about: "Would you? Only as long as I see to the next one.", takes: takes::NOTHING },
        Choice { id: "thank", name: "And what does one say?", about: "She waits for it, with her hands folded.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [-2.6, 34.0, 4.0, 6.4],
};
use Temper::*;
use Voice::{Head, Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Head, "tidy", Any, "There. Now you look like somebody."),
    l(Head, "tidy", Exact, "The parting is on the left. I looked at your photograph."),
    l(Head, "tidy", Fond, "Who did this for you before? You must miss that."),
    l(Head, "tidy", Sour, "One doesn't go down there looking like that."),
    l(Head, "tidy", Soft, "Hold still. It is the last time that anybody does it properly."),
    l(Head, "tidy", Keen, "Oh, it does want cutting. No. No, there's no need."),
    l(Head, "hands", Any, "Such oily hands. What have you been holding on to?"),
    l(Head, "hands", Fond, "Warm hands. They all say that they will be cold."),
    l(Head, "name", Any, "Whom would you like to go before you? Take your time. They can hear you."),
    l(Head, "name", Exact, "One name. First name and family name. I write it down as you say it."),
    l(Head, "name", Fond, "It needn't be anybody you dislike. Most people say a friend."),
    l(Head, "name", Sour, "A name. Everybody has given me one."),
    l(Head, "name", Soft, "If you say your own I have to write that down as well."),
    l(Head, "name", Keen, "Quickly, before you think about it. Who?"),
    l(Head, "none", Any, "Nobody? Then I shall come back when you have had time to think."),
    l(Head, "none", Sour, "I have all day. You have until the bell."),
    l(Head, "first", Any, "It was you who was named, dear. I promised to tell you who said it."),
    l(Head, "first", Exact, "At ten past, by the one three places behind you. I have it in writing."),
    l(Head, "first", Fond, "Don't look round. They're ever so sorry."),
    l(Head, "lamp", Any, "Would you hold that for me? Higher. So that I can see what I'm doing to her."),
    l(Head, "lamp", Fond, "You've a steady hand. I noticed that at once."),
    l(Head, "lamp", Exact, "Not on her face. On her hands. Thank you."),
    l(Head, "thank", Any, "And what does one say?"),
    l(Head, "thank", Fond, "It's only a small word. They all have it somewhere."),
    l(Head, "thank", Sour, "I didn't hear anything."),
    l(Head, "thanked", Any, "Not at all. We'll do that again tomorrow, then. Not everybody gets a tomorrow."),
    l(Head, "thanked", Fond, "There. That didn't cost you anything. I shall keep you a little."),
    l(Victim, "asked", Pleads, "Nobody. Please. I don't want to say anybody."),
    l(Victim, "asked", Bargains, "If I say one, do I get off?"),
    l(Victim, "asked", Fights, "Put yourself down."),
    l(Victim, "asked", Talks, "I don't know any names. I'm no good with names. I never was, ask anybody."),
    l(Victim, "asked", Proud, "I shall not."),
    l(Victim, "asked", Numb, "Me."),
    l(Victim, "asked", Warns, "Don't any of you answer her! Not one of you!"),
    l(Victim, "asked", Any, "The one with the green coat. I don't know what she's called. I'm sorry. I'm sorry."),
    l(Watcher, "name", Any, "She has asked me already. I said somebody who's gone."),
    l(Watcher, "thank", Any, "Say it. Say it, and she goes on to the next."),
    l(Watcher, "thank", Warns, "Don't say it! Whoever says it she keeps!"),
];

/// Where the end of her spine is when she is drawn up, and by how much that is above and behind her face.
const HER: P3 = [0.0, -1.45, 0.20];
const NECK: P3 = [0.0, 0.12, -0.05];
const MIEN: P3 = [0.0, 0.36, -0.23];
/// So far down she can let herself.
const DEEP: f32 = 4.55;
const TAGS: usize = 12;
const LEAVES: usize = 9;
const ARMS: [&str; 6] = ["left", "right", "comb", "cloth", "lamp", "pen"];

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.2) } else { S::BONE };
    let bright = if black { S::STEEL } else { S::BRASS };
    let white = if black { S::PLATE_DARK } else { S::ENAMEL };
    idle::build(k);
    let car = carriage(k, s, 1.10, 1.0);
    // ------------------------------------------------------------------ what she has up there with her: a row of combs in a tray, none of them hers; and a basin on a hook
    k.on(car, |k| {
        k.cube([0.30, -0.40, -0.42], [0.10, 0.05, 0.42], white);
        for (i, (h, m)) in [(0.13f32, S::HIDE), (0.10, bright), (0.15, S::BONE), (0.08, S::ENAMEL_GREEN), (0.12, S::ENAMEL_RED)].into_iter().enumerate() { k.cube_r([0.30, -0.40 + h * 0.5, -0.57 + 0.075 * i as f32], [0.012, h, 0.05], [0.0, 0.0, -8.0 + 5.0 * i as f32], m); }
        k.gut(&[(Vec3::new(0.17, -0.345, -0.24), 0.018), (Vec3::new(0.27, -0.37, -0.32), 0.016), (Vec3::new(0.30, -0.385, -0.42), 0.015)], 6, S::IRON);
        if s.variant != 1 { k.lathe([-0.30, -0.44, 0.40], [0.25, 1.0, 0.0], &[[0.05, 0.0], [0.13, 0.02], [0.17, 0.07], [0.18, 0.075], [0.16, 0.06], [0.11, 0.028]], 12, white); k.gut(&[(Vec3::new(-0.17, -0.345, 0.24), 0.014), (Vec3::new(-0.27, -0.33, 0.32), 0.012), (Vec3::new(-0.28, -0.35, 0.40), 0.012)], 6, S::IRON); }
    });
    // ------------------------------------------------------------------ herself, from the shoulders: a staff of vertebrae behind her head, a yoke, ribs; and a tail of bones that ends in nothing
    let her = k.part("her", HER, |k| {
        k.spine(&[[0.0, 0.88, 0.20], [0.0, 0.62, 0.33], [0.0, 0.30, 0.30], [0.0, 0.02, 0.12]], [0.0, 0.0, 1.0], 0.105, 0.120, bone);
        k.spine(&[[0.0, 0.0, 0.11], [0.0, -0.30, 0.15], [0.0, -0.58, 0.12], [0.0, -0.78, 0.02], [0.0, -0.86, -0.10], [0.0, -0.82, -0.20]], [0.0, 0.0, 1.0], 0.115, 0.034, bone);
        k.ribs([0.0, -0.10, 0.10], [0.0, -0.44, 0.13], [0.0, 0.0, 1.0], 5, 0.40, 0.27, 0.014, bone);
        k.gut(&[(Vec3::new(-0.42, -0.10, 0.02), 0.022), (Vec3::new(-0.30, -0.02, 0.04), 0.034), (Vec3::new(0.0, 0.0, 0.08), 0.048), (Vec3::new(0.30, -0.02, 0.04), 0.034), (Vec3::new(0.42, -0.10, 0.02), 0.022)], 7, bone);
        k.hose_still(&[[0.05, 0.80, 0.24], [0.12, 0.50, 0.40], [0.09, 0.12, 0.26], [0.03, -0.20, 0.20]], 0.017, S::HOSE);
        // a collar, starched; and a watch pinned below it, upside down, so that she can read it
        k.lathe([0.0, -0.02, -0.03], [0.0, 1.0, 0.0], &[[0.105, 0.0], [0.150, 0.012], [0.142, 0.058], [0.122, 0.066], [0.100, 0.058]], 14, if black { S::ENAMEL_RED } else { S::ENAMEL });
        k.cube([-0.135, -0.075, -0.150], [0.030, 0.050, 0.008], S::HIDE);
        k.turned([-0.135, -0.135, -0.156], [0.0, 14.0, 180.0], |k| { k.dial("watch", [-0.135, -0.135, -0.156], [0.0, 0.10, -1.0], 0.040); });
    });
    // the cape: leaves of plate, dark, and red within; they open when she stoops
    for i in 0..LEAVES {
        let a = (i as f32 / (LEAVES - 1) as f32 - 0.5) * 292.0 + 180.0;
        let (sn, c) = a.to_radians().sin_cos();
        let long = 0.40 + 0.05 * ((i * 5) % 3) as f32;
        k.on(her, |k| k.part_r(&format!("leaf.{i}"), [sn * 0.245, -0.035, -c * 0.175 + 0.03], [0.0, -a, 0.0], |k| {
            let v = |x: f32, y: f32, z: f32| [x, y, z];
            k.hull([v(-0.075, -long, -0.110), v(0.075, -long, -0.110), v(0.075, -long, -0.098), v(-0.075, -long, -0.098), v(-0.052, 0.012, -0.012), v(0.052, 0.012, -0.012), v(0.052, 0.012, 0.0), v(-0.052, 0.012, 0.0)], if black { S::PLATE_DARK } else { S::BLACK_IRON.lit(0.75) }).clad(F::Back, S::ENAMEL_RED).band(F::Front, 0.0, 0.03, if black { S::ENAMEL_RED } else { S::ENAMEL });
        }));
    }
    // what she has at her belt: keys, scissors, a whistle, a buttonhook, a thimble; each on a chain
    k.on(her, |k| {
        k.lathe([0.0, -0.47, 0.13], [0.0, 1.0, 0.0], &[[0.12, 0.0], [0.135, 0.01], [0.135, 0.035], [0.12, 0.045]], 12, bright);
        for (i, (x, z, long)) in [(-0.13f32, 0.06f32, 0.20f32), (-0.10, 0.02, 0.27), (0.12, 0.04, 0.17), (-0.05, 0.0, 0.33), (0.07, 0.01, 0.24)].into_iter().enumerate() {
            k.part(&format!("hung.{i}"), [x, -0.47, z], |k| {
                k.tube([0.0, 0.0, 0.0], [0.0, -long, 0.0], 0.004, 4, S::STEEL);
                match i {
                    0 | 3 => for a in 0..4 { k.turned([0.0, -long, 0.0], [0.0, 0.0, -24.0 + 16.0 * a as f32], |k| { k.cube([0.0, -long - 0.045, 0.004 * a as f32], [0.010, 0.09, 0.004], if a % 2 == 0 { bright } else { S::STEEL }); k.cube([0.010, -long - 0.080, 0.004 * a as f32], [0.018, 0.018, 0.004], if a % 2 == 0 { bright } else { S::STEEL }); }); },
                    1 => for e in [-1.0f32, 1.0] { k.turned([0.0, -long, 0.0], [0.0, 0.0, 9.0 * e], |k| { k.tube([0.012 * e, -long + 0.010, -0.003], [0.012 * e, -long + 0.010, 0.003], 0.013, 7, S::STEEL); k.beam([0.0, -long, 0.0], [0.0, -long - 0.11, 0.0], 0.008, 0.003, S::BLADE); }); },
                    2 => { k.tube([0.0, -long - 0.02, -0.025], [0.0, -long - 0.02, 0.012], 0.011, 7, bright); k.cube([0.0, -long - 0.02, 0.028], [0.012, 0.010, 0.032], bright); }
                    _ => { k.lathe([0.0, -long, 0.0], [0.0, -1.0, 0.0], &[[0.004, 0.0], [0.010, 0.008], [0.013, 0.030]], 7, S::STEEL); }
                }
            });
        }
    });
    // ------------------------------------------------------------------ the hood. In the one house white and starched, with wings; in the other a flat hat of black lacquer. The lamp burns in it
    let hood = k.on(her, |k| k.part("hood", [0.0, 0.79, 0.15], |k| {
        const N: usize = 24;
        let ring = |r: f32, y: f32, pleat: f32| -> Vec<Vec3> {
            (0..N).map(|i| {
                let (sn, c) = (i as f32 / N as f32 * TAU).sin_cos();
                let wing = if black { 0.0 } else { sn.abs().powi(3) };
                let q = r * (1.0 + 0.28 * wing) * (1.0 + pleat * if i & 1 == 0 { 1.0 } else { -1.0 });
                Vec3::new(sn * q, y + 0.62 * wing * r * r, -c * q * if black { 1.0 } else { 0.94 } - 0.05 * r)
            }).collect()
        };
        let p = if black { 0.0 } else { 1.0 };
        k.skin(&[ring(0.05, 0.13, 0.0), ring(0.13, 0.115, 0.0), ring(0.30, 0.050, 0.020 * p), ring(0.47, -0.030, 0.034 * p), ring(0.605, -0.100, 0.045 * p)], [true, false], white);
        k.skin(&[ring(0.600, -0.112, 0.045 * p), ring(0.46, -0.052, 0.034 * p), ring(0.29, 0.020, 0.020 * p), ring(0.12, 0.070, 0.0)], [false, true], if black { S::ENAMEL_RED } else { S::ENAMEL.lit(0.85) });
        k.gut(&(0..=N).map(|i| { let q = &ring(0.603, -0.106, 0.045 * p)[i % N]; (*q, 0.009) }).collect::<Vec<_>>(), 5, if black { S::STEEL } else { bright });
        // what stretches it: six ribs, as in an umbrella
        for i in 0..6 { let (sn, c) = ((i as f32 + 0.5) / 6.0 * TAU).sin_cos(); let w = if black { 0.0 } else { sn.abs().powi(3) }; k.gut(&[(Vec3::new(sn * 0.05, -0.02, -c * 0.05), 0.007), (Vec3::new(sn * 0.30, -0.02 + 0.05 * w, -c * 0.28), 0.006), (Vec3::new(sn * 0.56 * (1.0 + 0.28 * w), -0.115 + 0.20 * w, -c * 0.52 - 0.02), 0.004)], 4, S::STEEL); }
        k.lathe([0.0, 0.10, 0.0], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.090, 0.02], [0.070, 0.05], [0.030, 0.07]], 10, bright);
        k.part("glow.hood", [0.0, 0.0, -0.12], |k| {
            k.lathe([0.0, 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.055, 0.012], [0.062, 0.035], [0.048, 0.050]], 9, S::IRON);
            k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.046, 0.020], [0.040, 0.050], [0.014, 0.066]], 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER });
            k.lamp([0.0, -0.10, 0.0], if black { [0.70, 0.86, 1.0] } else { [1.0, 0.80, 0.52] }, 4.6);
        });
        // a tag on the rim for every name that she has been given
        tags(k, "tag", TAGS, |i| { let a = 40.0 + 280.0 * i as f32 / (TAGS - 1) as f32; let (sn, c) = a.to_radians().sin_cos(); let w = if black { 0.0 } else { sn.abs().powi(3) }; let r = 0.60 * (1.0 + 0.28 * w); ([sn * r, -0.115 + 0.223 * w, -c * r * if black { 1.0 } else { 0.94 } - 0.03], -a) }, 0.075, black);
    }));
    let _ = hood;
    k.on(her, |k| k.part("neck", NECK, |k| { super::throat::throat_in(k, 0, [0.0; 3], true, s.house); }));
    // ------------------------------------------------------------------ the list: a roll on her hip, over a board, and down it hangs as long as it is
    let board = k.on(her, |k| k.part_r("board", [0.27, -0.30, -0.27], [-28.0, 18.0, 0.0], |k| {
        k.cube([0.0, 0.0, 0.0], [0.20, 0.012, 0.26], S::HIDE).clad(F::Top, S::BLACK_IRON);
        k.tube([-0.10, 0.028, 0.125], [0.10, 0.028, 0.125], 0.030, 9, if black { S::PLATE_DARK } else { S::ENAMEL });
        k.tube([-0.115, 0.028, 0.125], [0.115, 0.028, 0.125], 0.010, 6, bright);
        k.cube([0.0, 0.0085, -0.01], [0.15, 0.004, 0.24], if black { S::PLATE_DARK.lit(1.5) } else { S::ENAMEL.rust(-0.2, 3.0) }).draw(F::Top, |t, d| written(t, d, black));
        k.beam([0.0, -0.005, 0.10], [-0.16, 0.10, 0.34], 0.020, 0.020, S::IRON);
    }));
    let mut on = board;
    for i in 0..7 {
        let at = if i == 0 { [0.0, 0.004, -0.132] } else { [0.0, -0.17, 0.0] };
        on = k.on(on, |k| k.part_r(&format!("list.{i}"), at, if i == 0 { [28.0, 0.0, 0.0] } else { [0.0; 3] }, |k| { k.cube([0.0, -0.085, 0.0], [0.15, 0.172, 0.003], if black { S::PLATE_DARK.lit(1.5) } else { S::ENAMEL.rust(-0.2, 3.0) }).draw(F::Front, |t, d| written(t, d, black)); }));
    }
    // ------------------------------------------------------------------ six arms
    k.bare = true;
    let size = Size { upper: 0.70, fore: 0.72, heft: 0.040 };
    let thin = Size { upper: 0.66, fore: 0.70, heft: 0.033 };
    for (name, at, deg, size, tool, clinic) in [
        ("left", [-0.35f32, -0.05f32, 0.00f32], [-14.0f32, 0.0, 58.0f32], size, Tool::Hand(0.165), true),
        ("right", [0.35, -0.05, 0.00], [-14.0, 0.0, -58.0], size, Tool::Hand(0.165), true),
        ("cloth", [-0.28, -0.06, 0.12], [10.0, 0.0, 74.0], thin, Tool::Hand(0.145), false),
        ("comb", [0.28, -0.06, 0.12], [10.0, 0.0, -44.0], thin, Tool::Hand(0.145), false),
        ("lamp", [-0.18, -0.02, 0.16], [22.0, 0.0, 34.0], thin, Tool::Hand(0.145), false),
        ("pen", [0.18, -0.02, 0.16], [22.0, 0.0, -78.0], thin, Tool::Hand(0.145), false),
    ] { k.on(her, |k| k.arm(name, at, deg, size, look(s.house, clinic), tool)); }
    k.bare = false;
    let tool = |k: &Bench, n: &str| -> Id { k.arms.iter().find(|a| a.name == n).map_or(0, |a| a.tool) };
    // the comb: of bone, with long teeth; two are out
    let t = tool(k, "comb");
    k.on(t, |k| k.part("toothed", [0.0, -0.150, -0.035], |k| { k.cube([0.0, 0.0, 0.0], [0.190, 0.030, 0.013], if black { S::STEEL } else { S::BONE }); for i in 0..15 { if i == 4 || i == 11 { continue; } let x = -0.088 + 0.0126 * i as f32; k.beam([x, -0.012, 0.0], [x * 1.02, -0.082, 0.0], 0.0058, 0.0075, if black { S::STEEL } else { S::BONE }); } }));
    // the cloth, over the fingers: it was white
    let t = tool(k, "cloth");
    let mut on = k.on(t, |k| k.part("cloth.0", [0.0, -0.125, -0.030], |k| { k.cube([0.0, 0.0, 0.0], [0.150, 0.055, 0.045], S::WEBBING.dyed(0xB9B3A2, 0.92)); }));
    for i in 1..4 { on = k.on(on, |k| k.part(&format!("cloth.{i}"), [0.0, if i == 1 { 0.0 } else { -0.075 }, if i == 1 { 0.022 } else { 0.0 }], |k| { k.cube([0.0, -0.040, 0.0], [0.150 + 0.012 * i as f32, 0.082, 0.007], S::WEBBING.dyed(if i == 3 { 0x6E5A48 } else { 0xA79F8E }, 0.90)); })); }
    // the lamp, by its ring
    let t = tool(k, "lamp");
    k.on(t, |k| k.part("glow.lamp", [0.0, -0.115, -0.030], |k| {
        k.gut(&[(Vec3::new(-0.038, -0.055, 0.0), 0.0055), (Vec3::new(-0.034, -0.010, 0.0), 0.0055), (Vec3::new(0.0, 0.006, 0.0), 0.0055), (Vec3::new(0.034, -0.010, 0.0), 0.0055), (Vec3::new(0.038, -0.055, 0.0), 0.0055)], 5, S::STEEL);
        k.lathe([0.0, -0.050, 0.0], [0.0, -1.0, 0.0], &[[0.016, 0.0], [0.052, 0.020], [0.058, 0.042], [0.044, 0.052]], 9, bright);
        k.lathe([0.0, -0.100, 0.0], [0.0, -1.0, 0.0], &[[0.038, 0.0], [0.048, 0.035], [0.048, 0.080], [0.036, 0.110]], 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER });
        k.lathe([0.0, -0.208, 0.0], [0.0, -1.0, 0.0], &[[0.050, 0.0], [0.058, 0.020], [0.058, 0.044], [0.030, 0.052]], 9, bright);
        for i in 0..3 { let (sn, c) = (i as f32 / 3.0 * TAU).sin_cos(); k.beam([sn * 0.054, -0.085, c * 0.054], [sn * 0.054, -0.225, c * 0.054], 0.007, 0.007, S::IRON); }
        k.lamp([0.0, -0.155, 0.0], if black { [0.72, 0.88, 1.0] } else { [1.0, 0.74, 0.40] }, 3.4);
    }));
    // the pen
    let t = tool(k, "pen");
    k.on(t, |k| k.part_r("nibbed", [0.0, -0.130, -0.030], [-24.0, 0.0, 0.0], |k| { k.cone([0.0, 0.165, 0.0], [0.0, -0.050, 0.0], 0.0045, 0.0085, 7, if black { S::BLACK_IRON } else { S::HIDE }); k.tube([0.0, -0.048, 0.0], [0.0, -0.070, 0.0], 0.0090, 7, bright); k.cone([0.0, -0.070, 0.0], [0.0, -0.105, 0.0], 0.0070, 0.0012, 5, S::BLADE); }));
    // (one more tag, that is being written just now; and what the black house says instead of a word)
    k.on(her, |k| k.part("given", [0.27, -0.33, -0.30], |k| { k.cube([0.0, -0.04, 0.0], [0.060, 0.078, 0.006], if black { S::PLATE_DARK } else { S::STEEL.lit(0.8) }); }));
    if black { for (i, w) in ["STILL", "NAME", "YOU", "HOLD", "WELL?"].into_iter().enumerate() { k.part(&format!("card.{i}"), [0.0; 3], |k| { k.cube([0.0, 0.0, 0.0], [0.16 * w.len() as f32 * 0.60 + 0.06, 0.20, 0.010], S::ENAMEL).kept(F::Front, w, 1, 0x9A1E14); }); } }
    // ------------------------------------------------------------------ the spine that lets her down
    backbone(k, "back", (car, [0.0, -0.44, 0.0], [0.0, -1.0, 0.12]), (her, [0.0, 0.90, 0.20], [0.0, 1.0, 0.0]), 42, 0.110, [0.115, 0.098], bone);
    k.socket("mien", [0.0, HER[1] + MIEN[1], HER[2] + MIEN[2]], [0.0, 0.0, -1.0]);
}
/// Names in a column, crossed out one after the other.
fn written(t: &mut crate::paint::Tile, d: &mut crate::dice::Dice, black: bool) {
    let ink = if black { [150, 34, 24, 255] } else { [40, 34, 46, 255] };
    let mut y = 1;
    while y < t.h - 1 {
        let w = d.int(t.w / 3, t.w - 2);
        for x in 1..w { if d.chance(0.86) { t.put(x, y, ink); } }
        y += 2;
    }
}

/// While she travels she lies forward on the air under her rail, her face first and her keys behind her: so many degrees, and so much higher.
const LIES: f32 = -74.0;
const UP: f32 = 0.27;
/// How far her shoulders are from where they are when she is drawn up, so that her face is as high as that one's and no nearer than it may be.
fn lowered(n: &Now) -> Vec3 {
    let (face, there) = whom(n);
    let r = n.rides.unwrap_or(Rides { down: 1.0, ..Default::default() });
    let mine = Vec3::from(HER) + Vec3::from(MIEN);
    // (a hand's breadth above it: she looks down, a little)
    let y = (face.y + 0.07 - mine.y).clamp(-DEEP - HER[1], 0.0);
    // (and as near as she may)
    // (whoever hangs on the other side of the way is reached as well: then she leans out, by the whole length of her spine)
    let z = (face.z + APART - mine.z).clamp(-2.4, 0.55);
    let x = if there { face.x.clamp(-0.35, 0.35) } else { 0.0 };
    Vec3::new(x, y, z) * s01(r.down)
}
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64, n.clock);
    let her = rig.bone("her");
    let r = n.rides.unwrap_or(Rides { down: 1.0, ..Default::default() });
    idle::knows(rig, p, n, [[-1.2, -4.6, -2.2], [1.2, -1.0, -0.6]]);
    runs(rig, p, n, "back");
    let to = lowered(n);
    // ---- she hangs from the one end, and everything about her comes a little later than that
    let go = r.speed.clamp(-1.5, 1.5);
    let drawn = 1.0 - s01(r.down);
    let lies = Quat::from_rotation_x((LIES * drawn).to_radians());
    let to = to + Vec3::Y * UP * drawn;
    p.slide(her, to + Vec3::new(stir(c * 0.23, s) * 0.020, stir(c * 0.31, s ^ 2) * 0.014, 0.0));
    p.turn(her, Vec3::X, LIES * drawn + 7.0 * go * (1.0 - drawn) + 1.2 * stir(c * 0.21, s ^ 3));
    p.turn(her, Vec3::Z, 1.6 * stir(c * 0.17, s ^ 4));
    p.turn(her, Vec3::Y, 3.0 * stir(c * 0.13, s ^ 5));
    for i in 0..LEAVES { let b = rig.bone(&format!("leaf.{i}")); p.turn(b, Vec3::X, 5.0 * drawn - 3.0 + 2.4 * stir(c * 0.6 + i as f32 * 0.4, s ^ 6) - 6.0 * go.abs()); }
    for i in 0..5 { let b = rig.bone(&format!("hung.{i}")); p.turn(b, Vec3::X, 24.0 * drawn - 9.0 * go * (1.0 - drawn) + 3.5 * stir(c * 1.1, s ^ (40 + i))); p.turn(b, Vec3::Z, 3.5 * stir(c * 0.9, s ^ (50 + i))); }
    for i in 0..7 { p.turn(rig.bone(&format!("list.{i}")), Vec3::X, if i == 0 { 3.0 - 24.0 * drawn } else { 0.5 } + (1.0 + 0.5 * i as f32 + 2.0 * drawn) * stir(c * 0.5 - i as f32 * 0.35, s ^ 8) - 3.0 * go); }
    for i in 1..4 { p.turn(rig.bone(&format!("cloth.{i}")), Vec3::X, 4.0 * stir(c * 0.8 - i as f32 * 0.5, s ^ 9) - 5.0 * go); }
    // (she has been given so many names)
    let given = if n.state > 0.0 { (n.state * TAGS as f32).round() as usize } else { 7 };
    tag_sways(rig, p, "tag", TAGS, c, go.abs() * 0.6);
    for i in 0..TAGS { if i >= given { p.grow[rig.bone(&format!("tag.{i}")) as usize] = Vec3::splat(GONE); } }
    p.grow[rig.bone("given") as usize] = Vec3::splat(GONE);
    if sp.house == 1 { for i in 0..5 { p.grow[rig.bone(&format!("card.{i}")) as usize] = Vec3::splat(GONE); } }
    // ---- when somebody comes in the hood turns; and then, a while later, the face under it
    let near = since(n.clocks.near.max(n.clocks.stare), 0.7, 1.8);
    let late = since(n.clocks.near.max(n.clocks.stare) - 1.3, 0.9, 1.4);
    let mine = Vec3::from(HER) + to + lies * Vec3::from(MIEN);
    let (face, _) = whom(n);
    let you = n.eyes.unwrap_or(face);
    // (which way that is for her, as she hangs or lies)
    let seen = |q: Vec3| towards(Vec3::ZERO, lies.inverse() * (q - mine));
    let [hy, hx] = seen(you);
    let hood = rig.bone("hood");
    p.turn(hood, Vec3::Y, hy.clamp(-115.0, 115.0) * near * (1.0 - drawn) + 4.0 * stir(c * 0.19, s ^ 10));
    p.turn(hood, Vec3::X, 52.0 * drawn - 4.0 - 7.0 * near + 2.0 * stir(c * 0.27, s ^ 11));
    if n.t.is_none() {
        let [y, x] = seen(face.lerp(you, late));
        let (y, x) = (y.clamp(-88.0, 88.0), (x + (hx - x) * late).clamp(-30.0, 24.0 + 50.0 * drawn));
        p.turn[rig.bone("neck") as usize] = Quat::from_rotation_y((y + 3.0 * stir(c * 0.2, s ^ 12)).to_radians()) * Quat::from_rotation_x(x.to_radians()) * Quat::from_rotation_z((5.0 * stir(c * 0.11, s ^ 13)).to_radians());
    }
    super::throat::alive(rig, p, n, 0);
    // (the second hand of her watch goes by the beat of the house)
    let b = super::tower_kit::beat(n);
    p.turn(rig.bone("watch"), Vec3::NEG_Z, (b.floor() + s01((b.fract() - 0.0) / 0.12)) * 12.0 % 360.0);
    p.lamp[lamp_on(rig, "glow.hood")] *= (0.62 + 0.38 * s01(r.down)) * (0.96 + 0.04 * stir(c * 2.7, s ^ 14));
    p.lamp[lamp_on(rig, "glow.lamp")] *= 0.55 + 0.05 * stir(c * 2.2, s ^ 15);
    // (the lamp hangs plumb, however she holds it)
    p.turn(rig.bone("glow.lamp"), Vec3::X, 6.0 * stir(c * 0.8, s ^ 16) - 8.0 * go);
    // ---- six hands. Two are folded, one before the other; the others hold what they have
    let up = drawn;
    // (the lamp she holds out before her as she goes)
    hand_lies(rig, p, "left", her, [-0.045, -0.44 + 0.10 * up, -0.34 + 0.16 * up], [0.75, -0.55, -0.20], 70.0, 0.30, c, s ^ 20);
    hand_lies(rig, p, "right", her, [0.060, -0.40 + 0.10 * up, -0.36 + 0.16 * up], [-0.75, -0.55, -0.20], -70.0, 0.22, c, s ^ 21);
    hand_lies(rig, p, "comb", her, [0.56 - 0.18 * up, 0.12 - 0.20 * up, -0.34 + 0.12 * up], [-0.25, 0.92, -0.30], 0.0, 0.10, c, s ^ 22);
    hand_lies(rig, p, "cloth", her, [-0.50 + 0.16 * up, -0.34, -0.30 + 0.16 * up], [0.10, -0.95, -0.30], 0.0, 0.10, c, s ^ 23);
    hand_goes(rig, p, "lamp", (her, [-0.62, 0.02, -0.24], [0.0, -1.0, -0.10]), (her, [-0.30, 0.62, -0.10], [0.0, -0.31, -0.95]), up, 0.0, 0.05, c, s ^ 24);
    hand_lies(rig, p, "pen", her, [0.30, -0.235, -0.28], [-0.10, -0.95, 0.25], 0.0, 0.10, c, s ^ 25);
    if n.t.is_none() { idle::acts(rig, sp, p, n, "matron", 16.0 * super::tower_kit::secs(1.0), &|q, i| act(q, rig, i)); }
}
/// How her hands lie, for a score that begins from there.
fn rests(s: &mut Score, rig: &Rig) {
    let her = rig.bone("her");
    for (n, at, way, roll) in [("left", [-0.045f32, -0.44f32, -0.34f32], [0.75f32, -0.55f32, -0.20f32], 70.0f32), ("right", [0.060, -0.40, -0.36], [-0.75, -0.55, -0.20], -70.0), ("comb", [0.56, 0.12, -0.34], [-0.25, 0.92, -0.30], 0.0), ("cloth", [-0.50, -0.34, -0.30], [0.10, -0.95, -0.30], 0.0), ("lamp", [-0.62, 0.02, -0.24], [0.0, -1.0, -0.10], 0.0), ("pen", [0.30, -0.235, -0.28], [-0.10, -0.95, 0.25], 0.0)] {
        let a = rig.arm(n);
        s.rests(a, Spot::on(her, at), Way::With(her, Vec3::from(way).normalize()));
        s.rolled(a, roll);
    }
}
/// Between one and the next she writes something down; blows on the comb; counts the tags on her hood; or turns her watch up and looks at it.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    rests(s, rig);
    let her = rig.bone("her");
    match i % 4 {
        0 => { writes(s, rig, 1.0, 5); }
        1 => {
            // (two fingers go along the rim; and at one of the tags they stop)
            let hood = rig.bone("hood");
            let mut h = s.hand_at(rig.arm("right"), 0.6);
            s.point(&h, Way::With(her, Vec3::new(-0.2, 0.9, -0.3)), 1.0);
            s.open(&h, 0.5, 0.4, Ease::Soft);
            for k in 0..4 { let a = (62.0 - 17.0 * k as f32 + 20.0).to_radians(); s.to(&mut h, Spot::on(hood, [a.sin() * 0.63, -0.17, -a.cos() * 0.60]), if k == 0 { 1.6 } else { 0.7 }, Ease::Stalk); s.wait(&mut h, if k == 3 { 1.9 } else { 0.35 }); s.sound(h.t - 0.2, "arm.mill.tick", Spot::on(hood, [0.5, -0.1, -0.3]), 0.16, 1.7); }
            s.home(&mut h, 1.6);
        }
        2 => {
            // (the comb is looked at against the light, and what is in it is drawn out)
            let (mut a, mut b) = (s.hand_at(rig.arm("comb"), 0.4), s.hand_at(rig.arm("left"), 0.7));
            s.point(&a, Way::With(her, Vec3::new(-0.7, 0.2, -0.6)), 0.9);
            s.to(&mut a, Spot::on(her, [0.20, 0.22, -0.62]), 1.4, Ease::Soft);
            s.point(&b, Way::With(her, Vec3::new(0.8, 0.2, -0.5)), 0.9);
            s.open(&b, 0.25, 0.4, Ease::Soft);
            s.to(&mut b, Spot::on(her, [0.06, 0.20, -0.62]), 1.3, Ease::Soft);
            for _ in 0..3 { s.to(&mut b, Spot::on(her, [-0.10, 0.13, -0.66]), 0.9, Ease::Stalk); s.wait(&mut b, 0.25); s.to(&mut b, Spot::on(her, [0.07, 0.21, -0.62]), 0.6, Ease::Soft); }
            a.t = b.t;
            s.home(&mut a, 1.4);
            s.home(&mut b, 1.3);
        }
        _ => {
            let mut h = s.hand_at(rig.arm("left"), 0.8);
            let w = Spot::on(her, [-0.13, -0.19, -0.23]);
            s.point(&h, Way::With(her, Vec3::new(0.0, 0.8, 0.5)), 0.9);
            s.to(&mut h, w, 1.3, Ease::Soft);
            s.go(rig.bone("neck"), Dof::RX, h.t - 0.3, 0.6, -20.0, Ease::Soft);
            s.wait(&mut h, 2.4);
            s.go(rig.bone("neck"), Dof::RX, h.t, 0.8, 0.0, Ease::Soft);
            s.home(&mut h, 1.4);
        }
    }
    s.end(16.0 * super::tower_kit::secs(1.0));
}
/// So many strokes of the pen, on the list; and the roll goes on by a line.
fn writes(s: &mut Score, rig: &Rig, t: f32, words: usize) -> f32 {
    let board = rig.bone("board");
    let mut h = s.hand_at(rig.arm("pen"), t);
    let line = |x: f32, z: f32| Spot::on(board, [x, 0.115, z + 0.02]);
    s.point(&h, Way::With(board, Vec3::new(-0.12, -1.0, 0.10)), 0.5);
    s.to(&mut h, line(-0.055, 0.0), 0.7, Ease::Soft);
    for i in 0..words {
        let x = -0.055 + 0.11 * (i + 1) as f32 / words as f32;
        s.to(&mut h, line(x - 0.008, 0.004), 0.16, Ease::Snap);
        s.to(&mut h, line(x, -0.004), 0.13, Ease::Snap);
        s.sound(h.t, "arm.mill.pen", Spot::on(board, [0.0, 0.02, 0.0]), 0.25, 1.1 + 0.05 * i as f32);
    }
    s.to(&mut h, line(0.02, 0.03).off([0.0, 0.05, 0.0]), 0.4, Ease::Soft);
    s.home(&mut h, 0.8);
    h.t
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let face = face_of(j);
    hangs_there(&mut s, j, face);
    rests(&mut s, rig);
    let (her, neck, hood) = (rig.bone("her"), rig.bone("neck"), rig.bone("hood"));
    let (glow, lamp) = (lamp_on(rig, "glow.hood"), lamp_on(rig, "glow.lamp"));
    let speaks = sp.house != 1;
    // (whoever is black does not say it: she holds it up)
    let card = |s: &mut Score, rig: &Rig, i: usize, t: f32, long: f32| {
        if speaks { return; }
        let (c, a) = (rig.bone(&format!("card.{i}")), rig.arm("right"));
        let mut h = s.hand_at(a, t - 0.9);
        s.point(&h, Way::With(her, Vec3::new(0.0, 1.0, -0.15)), 0.7);
        s.open(&h, 0.1, 0.3, Ease::Soft);
        s.to(&mut h, Spot::on(her, [0.24, 0.02, -0.52]), 0.9, Ease::Soft);
        s.set(c, Dof::Size, 1.0 / GONE - 1.0);
        s.shown(c, t - 0.5, long + 0.5, true);
        s.rides(rig, c, 0.0, 0.0, Spot::on(her, [0.24, 0.13, -0.53]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.sound(t - 0.4, "arm.mill.tick", Spot::on(her, [0.24, 0.13, -0.53]), 0.3, 0.9);
        h.t = t + long;
        s.home(&mut h, 1.0);
    };
    let nods = |s: &mut Score, t: f32, much: f32| { s.go(neck, Dof::RX, t, 0.35, -much, Ease::Soft); s.go(neck, Dof::RX, t + 0.45, 0.5, 0.0, Ease::Soft); };
    // ---- she bends to them. The light comes nearer, and then the face in it
    s.sees(0, 0.6, Some(Spot::on(neck, [0.0, 0.22, -0.18])));
    let slow = 1.0 + 0.6 * j.cruel;
    s.lamp(glow, 0.0, 1.4, 1.5);
    s.go(hood, Dof::RX, 0.0, 1.6, -5.0, Ease::Soft);
    let near = s.go(her, Dof::Z, 0.2, 1.5 * slow, -0.06, Ease::Oil);
    let side = s.dice.sign();
    s.go(neck, Dof::RZ, 0.8, 1.1, side * 7.0, Ease::Soft);
    let t = near + 0.3;
    let end = match j.option {
        1 => {
            // ---- a name
            s.say(t, Voice::Head, "name");
            card(&mut s, rig, 1, t + 0.3, 5.0);
            s.deed(t + 1.0, Deed::Ask);
            // (the lamp goes up beside them, on the other side from the hand that writes)
            let mut b = s.hand_at(rig.arm("lamp"), t - 0.4);
            s.to(&mut b, Spot::At(face + Vec3::new(-0.52, 0.30, 0.52)), 1.5, Ease::Soft);
            s.lamp(lamp, t, 1.0, 1.9);
            let mut h = s.hand_at(rig.arm("pen"), t + 0.4);
            s.to(&mut h, Spot::on(rig.bone("board"), [-0.05, 0.16, 0.0]), 0.9, Ease::Soft);
            // (it hangs over the paper. One can hear it drip)
            let wait = s.dice.range(3.2, 5.0) * slow;
            s.shows(0, t + 1.5, 0.8, Feeling::Fear, 0.7);
            s.cue(t + 2.0, What::Dread(0.6));
            for k in 0..2 { let q = t + 1.8 + wait * (0.35 + 0.3 * k as f32); s.sees(0, q, Some(Spot::At(face + Vec3::new(if k == 0 { 1.6 } else { -1.5 }, -0.1, -0.6)))); s.sees(0, q + 0.7, Some(Spot::on(neck, [0.0, 0.22, -0.18]))); }
            if s.dice.chance(0.5) { s.go(neck, Dof::RY, t + 2.0 + 0.3 * wait, 0.4, 24.0 * side, Ease::Soft); s.go(neck, Dof::RY, t + 2.8 + 0.3 * wait, 0.5, 0.0, Ease::Soft); }
            s.say(t + 1.4 + wait * 0.8, Voice::Victim, "asked");
            s.say(t + 2.4, Voice::Watcher, "name");
            let w = writes(&mut s, rig, t + 2.2 + wait, 7);
            s.deed(w - 0.9, Deed::Serve(1));
            // (a tag for the rim; it is hung up where the others hang)
            let (g, a) = (rig.bone("given"), rig.arm("left"));
            let mut h = s.hand_at(a, w - 1.0);
            let hand = Spot::on(rig.arms[a].tool, [0.0, -0.16, -0.02]);
            s.shown(g, w - 0.2, 60.0, true);
            s.rides(rig, g, 0.0, 0.0, hand, Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.point(&h, Way::With(her, Vec3::new(0.1, 0.9, -0.3)), 0.8);
            s.to(&mut h, Spot::on(her, [-0.10, 0.02, -0.46]), 1.0, Ease::Soft);
            s.open(&h, 0.1, 0.2, Ease::Snap);
            let rim = Spot::on(hood, [-0.20, -0.17, -0.55]);
            s.to(&mut h, rim, 1.5, Ease::Stalk);
            s.rides(rig, g, h.t, 0.05, Spot::on(hood, [-0.20, -0.115, -0.55]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.sound(h.t, "arm.mill.tick", rim, 0.4, 1.4);
            s.open(&h, 0.7, 0.3, Ease::Out);
            s.home(&mut h, 1.4);
            s.home(&mut b, 1.6);
            nods(&mut s, w - 0.4, 9.0);
            h.t + 0.6
        }
        2 => {
            // ---- it was you; and she says who it was. The pen points over there, behind them
            s.say(t, Voice::Head, "first");
            card(&mut s, rig, 2, t + 0.3, 3.4);
            let mut h = s.hand_at(rig.arm("pen"), t + 1.6);
            s.point(&h, Way::Dir(Vec3::new(side * 0.55, 0.05, -0.85)), 0.9);
            s.to(&mut h, Spot::At(face + Vec3::new(side * 0.46, 0.10, 0.40)), 1.3, Ease::Stalk);
            s.deed(h.t, Deed::Serve(2));
            s.sees(0, h.t + 0.3, Some(Spot::At(face + Vec3::new(side * 1.9, -0.1, -1.6))));
            s.shows(0, h.t + 0.6, 0.6, Feeling::Grief, 0.8);
            s.go(neck, Dof::RY, h.t - 0.5, 0.7, -14.0 * side, Ease::Soft);
            s.wait(&mut h, 2.6 * slow);
            s.go(neck, Dof::RY, h.t, 0.6, 0.0, Ease::Soft);
            s.sees(0, h.t - 0.4, Some(Spot::on(neck, [0.0, 0.22, -0.18])));
            s.home(&mut h, 1.3);
            h.t + 0.6
        }
        3 => {
            // ---- the ring of the lamp goes over the fingers of a hand that cannot be drawn away
            s.say(t, Voice::Head, "lamp");
            card(&mut s, rig, 3, t + 0.2, 2.6);
            let (g, a) = (rig.bone("glow.lamp"), rig.arm("lamp"));
            let (w, hd) = if side > 0.0 { (J::WristR, J::HandR) } else { (J::WristL, J::HandL) };
            let mut h = s.hand_at(a, t + 0.8);
            let own = Spot::on(rig.arms[a].tool, [0.0, -0.115, -0.030]);
            s.rides(rig, g, 0.0, 0.0, own, Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.point(&h, Way::DOWN, 0.6);
            s.to(&mut h, Spot::limb(hd, [0.0, 0.0, 0.0]).off([0.0, 0.16, -0.02]), 1.7, Ease::Soft);
            s.lamp(lamp, t + 1.0, 1.0, 2.0);
            s.to(&mut h, Spot::limb(hd, [0.0, 0.0, 0.0]).off([0.0, 0.05, -0.02]), 0.6, Ease::Stalk);
            s.rides(rig, g, h.t, 0.12, Spot::limb(hd, [0.0, -0.02, 0.0]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.sound(h.t, "arm.mill.chain", Spot::limb(w, [0.0; 3]), 0.35, 1.3);
            s.open(&h, 0.8, 0.3, Ease::Out);
            s.deed(h.t + 0.1, Deed::Serve(3));
            let given = h.t;
            // (two fingers lift it a little, by the wrist: higher)
            let mut b = s.hand_at(rig.arm("left"), given - 0.4);
            s.point(&b, Way::To(Spot::limb(w, [0.0; 3])), 0.6);
            s.to(&mut b, Spot::limb(w, [0.0, -0.05, 0.0]).off([0.0, -0.03, 0.05]), 1.3, Ease::Soft);
            s.to(&mut b, Spot::limb(w, [0.0, -0.05, 0.0]).off([0.0, 0.0, 0.05]), 0.5, Ease::Stalk);
            s.to(&mut h, Spot::on(her, [-0.30, 0.10, -0.50]), 1.0, Ease::Soft);
            s.wait(&mut b, 1.0);
            s.home(&mut b, 1.3);
            // (and then she sees to the next one, by that light, and they hold it)
            s.go(neck, Dof::RY, given + 1.6, 1.0, -52.0 * side, Ease::Soft);
            s.go(her, Dof::RY, given + 1.8, 1.4, -24.0 * side, Ease::Soft);
            s.shows(0, given + 1.2, 0.8, Feeling::Fear, 0.6);
            let long = s.dice.range(3.6, 5.4) * slow;
            s.go(her, Dof::RY, given + 2.4 + long, 1.3, 0.0, Ease::Soft);
            s.go(neck, Dof::RY, given + 2.2 + long, 0.9, 0.0, Ease::Soft);
            h.t = given + 2.8 + long;
            s.to(&mut h, Spot::limb(hd, [0.0, 0.0, 0.0]).off([0.0, 0.05, -0.02]), 1.2, Ease::Soft);
            s.open(&h, 0.05, 0.2, Ease::Snap);
            s.rides(rig, g, h.t + 0.1, 0.12, own, Quat::IDENTITY, Ease::Line, [0.0; 3]);
            h.t += 0.3;
            s.home(&mut h, 1.5);
            h.t + 0.4
        }
        4 => {
            // ---- she waits for it. Nothing else happens
            s.say(t, Voice::Head, "thank");
            card(&mut s, rig, 4, t + 0.2, 4.0);
            s.deed(t + 0.8, Deed::Ask);
            s.go(neck, Dof::RZ, t + 0.6, 1.2, -13.0 * side, Ease::Soft);
            s.go(hood, Dof::RZ, t + 0.9, 1.3, -6.0 * side, Ease::Soft);
            let wait = s.dice.range(3.4, 6.2) * slow;
            s.cue(t + 1.4, What::Dread(0.5));
            s.shows(0, t + 1.0, 0.8, Feeling::Fear, 0.5);
            s.say(t + 2.0, Voice::Watcher, "thank");
            // (a finger beats on the back of the other hand, once in a beat)
            let mut h = s.hand_at(rig.arm("right"), t + 1.0);
            let beat = super::tower_kit::secs(1.0);
            let rest = Spot::on(her, [0.060, -0.40, -0.36]);
            let mut k = 0;
            while speaks && h.t + beat < t + 1.0 + wait { h.t = t + 1.0 + beat * k as f32; s.to(&mut h, rest.off([0.0, 0.035, 0.0]), 0.22, Ease::Out); s.to(&mut h, rest, 0.07, Ease::Hit); s.sound(h.t, "arm.mill.finger", rest, 0.28, 1.5); k += 1; }
            let said = t + 1.2 + wait;
            s.say(said - 0.6, Voice::Victim, "asked");
            s.deed(said, Deed::Serve(4));
            s.say(said + 0.5, Voice::Head, "thanked");
            nods(&mut s, said + 0.2, 12.0);
            s.go(neck, Dof::RZ, said + 0.3, 1.0, 0.0, Ease::Soft);
            s.go(hood, Dof::RZ, said + 0.3, 1.0, 0.0, Ease::Soft);
            let w = writes(&mut s, rig, said + 1.2, 2);
            w + 0.4
        }
        _ => {
            // ---- the hair. From the brow back and down behind the ear, three times on the one side and twice on the other
            let mut a = s.hand_at(rig.arm("comb"), t - 0.7);
            let head = |x: f32, y: f32, z: f32| Spot::limb(J::Head, [x, y, z]);
            card(&mut s, rig, 0, t, 2.2);
            let mut q = side;
            let turns = if s.dice.chance(0.5) { [3, 2] } else { [2, 3] };
            for n in turns {
                s.point(&a, Way::Body(J::Head, Vec3::new(-q * 0.35, -0.90, 0.10)), 0.6);
                for i in 0..n {
                    s.to(&mut a, head(q * 0.10, 0.345, -0.08), if i == 0 { 1.0 } else { 0.55 }, Ease::Soft);
                    s.to(&mut a, head(q * 0.10, 0.300, -0.07), 0.22, Ease::Soft);
                    s.point(&a, Way::Body(J::Head, Vec3::new(-q * 0.85, -0.45, -0.10)), 0.9);
                    s.sound(a.t, "arm.mill.brush", head(q * 0.1, 0.2, 0.0), 0.22, 1.4);
                    let tug = s.dice.chance(0.30 + 0.4 * j.cruel);
                    s.over(&mut a, head(q * 0.265, 0.14, 0.05), 0.65 * slow, Ease::Soft, [0.0, 0.04, 0.0]);
                    if tug { s.to(&mut a, head(q * 0.258, 0.115, 0.055), 0.16, Ease::Hit); s.cue(a.t, What::Hurt(0.15)); s.wait(&mut a, 0.25); }
                    s.to(&mut a, head(q * 0.245, -0.03, 0.0), 0.60 * slow, Ease::Soft);
                    s.point(&a, Way::Body(J::Head, Vec3::new(-q * 0.35, -0.90, 0.10)), 0.5);
                    s.to(&mut a, head(q * 0.29, 0.07, 0.0), 0.30, Ease::Out);
                }
                q = -q;
            }
            let combed = a.t;
            s.home(&mut a, 1.3);
            // ---- the collar, with the tips of two hands: first the one side, then the other, and then both once more
            let (mut l, mut r) = (s.hand_at(rig.arm("left"), t + 2.4 * slow), s.hand_at(rig.arm("right"), t + 2.8 * slow));
            if !speaks { r.t = r.t.max(t + 3.6); l.t = l.t.max(t + 3.2); }
            let collar = |x: f32| Spot::limb(J::Neck, [x, -0.035, -0.075]);
            for (h, x) in [(&mut l, 0.135f32), (&mut r, -0.135)] {
                s.point(h, Way::Body(J::Neck, Vec3::new(-x * 5.0, -0.10, 0.55)), 0.8);
                s.open(h, 0.35, 0.5, Ease::Soft);
                s.to(h, collar(x * 1.9).off([0.0, 0.0, 0.14]), 1.3, Ease::Soft);
                s.to(h, collar(x), 0.5, Ease::Stalk);
                s.open(h, 0.08, 0.2, Ease::Snap);
                s.to(h, collar(x * 1.12).off([0.0, -0.022, 0.0]), 0.35, Ease::Snap);
                s.wait(h, 0.5 * slow);
            }
            let both = s.meet(&mut [&mut l, &mut r]);
            s.sound(both, "arm.mill.wipe", collar(0.0), 0.25, 1.2);
            for (h, x) in [(&mut l, 0.135f32), (&mut r, -0.135)] { s.to(h, collar(x).off([0.0, 0.010, 0.0]), 0.20, Ease::Snap); s.open(h, 0.6, 0.3, Ease::Out); }
            // ---- the hands: she holds one by the wrist, and wipes the oil off it
            let (w, hd) = if side > 0.0 { (J::WristL, J::HandL) } else { (J::WristR, J::HandR) };
            s.home(&mut r, 1.2);
            s.point(&l, Way::To(Spot::limb(w, [0.0; 3])), 0.5);
            s.to(&mut l, Spot::limb(w, [0.0, -0.045, 0.0]).off([0.0, 0.0, 0.06]), 1.1, Ease::Soft);
            s.open(&l, 0.2, 0.2, Ease::Snap);
            let mut c = s.hand_at(rig.arm("cloth"), l.t - 1.0);
            s.say(c.t, Voice::Head, "hands");
            s.point(&c, Way::To(Spot::limb(hd, [0.0; 3])), 0.7);
            s.to(&mut c, Spot::limb(hd, [0.0, 0.0, 0.0]).off([0.0, 0.02, 0.09]), 1.1, Ease::Soft);
            for i in 0..5 { let v = if i % 2 == 0 { 0.045 } else { -0.035 }; s.to(&mut c, Spot::limb(hd, [0.0, 0.0, 0.0]).off([v, 0.03 * (i % 3) as f32 - 0.02, 0.085]), 0.32 * slow, Ease::Soft); s.sound(c.t, "arm.mill.wipe", Spot::limb(hd, [0.0; 3]), 0.2, 1.0); }
            l.t = c.t;
            s.open(&l, 0.7, 0.3, Ease::Out);
            s.home(&mut l, 1.3);
            s.home(&mut c, 1.4);
            // ---- and she leans back, and looks at it
            let done = c.t.max(l.t).max(combed + 0.8) - 0.4;
            s.go(her, Dof::Z, done - 0.6, 1.0, 0.05, Ease::Soft);
            s.go(neck, Dof::RZ, done - 0.4, 0.9, -9.0 * side, Ease::Soft);
            s.deed(done, Deed::Serve(0));
            s.say(done + 0.3, Voice::Head, "tidy");
            done + 2.8
        }
    };
    // ---- and draws back
    s.go(her, Dof::Z, end - 0.8, 1.2, 0.0, Ease::Oil);
    s.go(hood, Dof::RX, end - 0.8, 1.2, 0.0, Ease::Soft);
    s.go(neck, Dof::RZ, end - 0.8, 1.0, 0.0, Ease::Soft);
    s.lamp(glow, end - 0.6, 1.0, 1.0);
    s.lamp(lamp, end - 0.6, 1.0, 1.0);
    s.end(end + 0.6);
    let _: Option<Hand> = None;
    s.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever hangs higher or lower, nearer or farther, her face is as high as theirs, and never nearer than an arm's length.
    #[test]
    fn her_face_is_as_high_as_theirs_and_no_nearer_than_that() {
        for house in [0u8, 1] {
            let sp = Spec { house, ..Default::default() };
            let rig = MAKE.bones(&sp);
            for face in [Vec3::new(0.0, -2.2, -0.9), Vec3::new(0.2, -3.05, -1.02), Vec3::new(-0.3, -4.3, -1.2), Vec3::new(0.0, -4.45, -0.8)] {
                let mut p = rig.still();
                habit(&rig, &sp, &mut p, &Now { clock: 3.0, rides: Some(Rides { down: 1.0, whom: Some(face), ..Default::default() }), ..Default::default() });
                let f = rig.solve(&p, &[]);
                let mine = f.bones[rig.bone("neck") as usize].transform_point3(Vec3::new(0.0, 0.24, -0.18));
                assert!((mine.y - face.y).abs() < 0.16, "{face:?}: {mine:?}");
                assert!(mine.distance(face) > 0.60, "{face:?}: {mine:?}");
            }
        }
    }
}
