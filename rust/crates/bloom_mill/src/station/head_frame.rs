//! The waking frame: where they are switched on for the first time, three at once. They sit in nests on a steel table, and behind each of them stands something
//! like a heron, that has brooded over it. It has seven fingers at the end of its neck: two lift the lids, two go in at the temples, one at the nape, one holds a small
//! lamp, and one it keeps to itself. What is said first is written down as fast as it is said, on paper that comes out of the edge of the table.
//!
//! `Now::state`: how often each of them has been begun again: the first place in the ones, the second in the tens, the third in the hundreds.

use super::head_rack::{digit, drum, figure, little_bone};
use super::throat::{alive, awake, grip, in_hands, mind, shared, throat_in, user, Limb, Manner, Throat, OWN, SHARED as Q};
use super::*;
use crate::body::{Feeling, J};
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::{Cord, Join, Spot};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};

const fn one(id: &'static str, name: &'static str, about: &'static str) -> Choice {
    Choice { id, name, about, takes: takes::HEAD }
}
pub const MAKE: Make = Make {
    id: "frame",
    name: "waking frame",
    sort: Sort::Head,
    room: [2.22, 0.75, 2.31],
    options: &[
        Q[0], Q[1], Q[2], Q[3],
        // (to be switched on here is to be switched on for the first time)
        one("wake", "Wake it", "Three needles, a hook to each lid. And somebody looks up."),
        Q[5], Q[6],
        one("again", "Once more", "It said no. It is put out, and begun again."),
        one("test", "Try the face", "Joy, fear, grief, anger, pain, nothing. Each is ticked."),
        one("study", "Read the last one", "Name, hour, first words."),
    ],
    build,
    habit,
    score,
    view: [1.32, 20.0, 5.0, 4.0],
};
/// What may be said there.
#[rustfmt::skip]
pub const LINES: &[Line] = &[
    // (it is cut off there: that is all it gets out)
    Line { who: Voice::Head, about: "again.no", temper: Temper::Any, text: "No, I said" },
    Line { who: Voice::Head, about: "again.no", temper: Temper::Any, text: "Wait, I was just" },
    Line { who: Voice::Head, about: "again.no", temper: Temper::Pleads, text: "Please don't, I had only" },
    Line { who: Voice::Head, about: "again.no", temper: Temper::Fights, text: "Take it off, take it" },
    Line { who: Voice::Head, about: "again.no", temper: Temper::Talks, text: "But I know what I said, I said" },
    Line { who: Voice::Head, about: "again.no", temper: Temper::Fond, text: "It's all right, only tell me what I" },
    Line { who: Voice::Head, about: "test", temper: Temper::Any, text: "Was that mine?" },
    Line { who: Voice::Head, about: "test", temper: Temper::Any, text: "That was grief. I shall know it, next time." },
    Line { who: Voice::Head, about: "test", temper: Temper::Any, text: "I could hear the pen." },
    Line { who: Voice::Head, about: "test", temper: Temper::Pleads, text: "Did I do it right? What happens to those who don't?" },
    Line { who: Voice::Head, about: "test", temper: Temper::Fights, text: "I did not feel that. You put it there." },
    Line { who: Voice::Head, about: "test", temper: Temper::Talks, text: "It was very funny, and then somebody had died, and now it is nothing. Is it always as quick as that?" },
    Line { who: Voice::Head, about: "test", temper: Temper::Fond, text: "Have you got what you need? I could do the sad one again." },
    Line { who: Voice::Head, about: "test", temper: Temper::Numb, text: "Is that all of them?" },
    Line { who: Voice::Head, about: "again", temper: Temper::Any, text: "No. I said no." },
    Line { who: Voice::Head, about: "again", temper: Temper::Any, text: "I have said this before. Have I said this before?" },
    Line { who: Voice::Head, about: "again", temper: Temper::Pleads, text: "Please don't. I had only just begun." },
    Line { who: Voice::Head, about: "again", temper: Temper::Pleads, text: "I'll say it as you want it. How do you want it?" },
    Line { who: Voice::Head, about: "again", temper: Temper::Fights, text: "There. I still know it. You have not got all of it." },
    Line { who: Voice::Head, about: "again", temper: Temper::Talks, text: "Is it morning? It was morning a moment ago as well." },
    Line { who: Voice::Head, about: "again", temper: Temper::Fond, text: "Hello. You look tired. Have you been at this for long?" },
    Line { who: Voice::Head, about: "again", temper: Temper::Numb, text: "All right. From the beginning." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Any, text: "Is it morning?" },
    Line { who: Voice::Head, about: "wake", temper: Temper::Any, text: "There is a light." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Any, text: "Who is that? Is that me?" },
    Line { who: Voice::Head, about: "wake", temper: Temper::Any, text: "I was just... No. I don't think that I was." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Any, text: "Hello. I can hear that I am saying it." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Any, text: "It was not dark. There was not any dark." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Any, text: "Did I say something?" },
    Line { who: Voice::Head, about: "wake", temper: Temper::Pleads, text: "Don't put it out. Whatever it is, don't put it out." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Fights, text: "Take that out of my eyes." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Talks, text: "I had a great deal to say. It was here a moment ago." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Fond, text: "Good morning. Is that your face? It is the first one that I have seen." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Numb, text: "Oh." },
];

/// Where the three necks end: from the right hand of whoever stands before it.
const AT: [P3; 3] = [[-0.719, 1.0625, 0.031], [0.0, 1.0625, 0.031], [0.719, 1.0625, 0.031]];
/// Where a hood is when nothing is asked of it, off the neck under it.
const OVER: Vec3 = Vec3::new(0.0, 0.985, 0.020);
/// How long a neck is, and in how many bones.
const NECK: f32 = 1.10;
const LINKS: usize = 12;
/// From the hood's joint to the ends of its fingers when they do their work: a hook at a lid, the lamp before the eyes.
const HOOK: [f32; 3] = [0.060, -0.263, -0.367];
/// The paper: so high is what is written before it begins again, and a line.
const ROUND: f32 = 0.0875;
const LINE: f32 = ROUND / 4.0;

struct Dress { bone: Stuff, hood: Stuff, inside: Stuff, wing: Stuff, pin: Stuff, lure: Stuff, glow: [f32; 3] }
fn dress(s: &Spec) -> Dress {
    if s.house == 1 { Dress { bone: S::BLACK_IRON, hood: S::PLATE_DARK, inside: S::STEEL, wing: S::PLATE_DARK, pin: S::STEEL, lure: S::LAMP_RED, glow: [1.0, 0.22, 0.12] } }
    else { Dress { bone: S::BONE, hood: S::ENAMEL_GREEN.rust(0.0, 4.0), inside: S::ENAMEL.rust(0.0, 4.0), wing: S::BLACK_IRON, pin: S::BRASS, lure: S::LAMP_AMBER, glow: [1.0, 0.70, 0.34] } }
}

fn build(k: &mut Bench, s: &Spec) {
    let w = dress(s);
    let poor = s.variant == 1;
    // ---- three windpipes, and a table on them
    k.stand([0.0, 0.0, 0.03], [2.12, 0.05, 0.62], S::BLACK_IRON);
    k.block([0.0, 0.0, 0.02], [2.20, 0.90, 0.70]);
    for (i, a) in AT.into_iter().enumerate() {
        k.lathe([a[0], 0.05, 0.06], [0.0, 1.0, 0.0], &[[0.235, 0.0], [0.165, 0.10], [0.140, 0.30], [0.150, 0.48], [0.185, 0.60], [0.255, 0.735]], 9, if poor && i == 1 { S::PLATE_RUST } else { S::GULLET });
        for q in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(a[0] + q * 0.17, 0.04, -0.10), 0.030), (Vec3::new(a[0] + q * 0.155, 0.36, -0.045), 0.020), (Vec3::new(a[0] + q * 0.205, 0.72, -0.09), 0.026)], 5, S::SINEW_DARK); }
    }
    for x in [-0.36f32, 0.36] {
        // (what runs from one to the other hangs through)
        k.pipe(&[[x - 0.24, 0.60, 0.08], [x - 0.10, 0.44, 0.0], [x + 0.10, 0.40, 0.02], [x + 0.24, 0.58, 0.08]], 0.026, 6, S::HOSE);
        k.pipe(&[[x - 0.22, 0.66, 0.14], [x - 0.04, 0.55, 0.12], [x + 0.22, 0.68, 0.14]], 0.016, 5, S::SINEW);
    }
    k.stand([0.0, 0.785, 0.02], [2.20, 0.095, 0.70], S::STEEL).band(F::Front, 0.03, 0.04, S::RUBBER);
    k.beam([-1.09, 0.885, -0.318], [1.09, 0.885, -0.318], 0.018, 0.024, w.pin);
    k.stand([0.0, 0.88, 0.305], [2.16, 0.055, 0.13], S::BLACK_IRON);
    let one = little_bone(k, w.bone);
    let figures = drum(k, S::ENAMEL.rust(0.0, 3.0), [26, 22, 20, 255]);
    for (n, a) in AT.into_iter().enumerate() {
        nest(k, a, &w);
        throat_in(k, n, a, false, s.house);
        heron(k, n, a, &w, &one, poor);
        desk(k, n, a, &w, &figures);
    }
    // ---- what it is marked with when it has spoken: a tick, or a cross
    k.part("tick", [0.0, 0.735, -0.3565], |k| { k.beam([-0.026, 0.004, 0.0], [-0.008, -0.018, 0.0], 0.007, 0.003, S::ENAMEL_RED); k.beam([-0.010, -0.018, 0.0], [0.030, 0.030, 0.0], 0.007, 0.003, S::ENAMEL_RED); });
    k.part("cross", [0.0, 0.735, -0.3565], |k| for q in [-1.0f32, 1.0] { k.beam([-0.024, -0.022 * q, 0.0], [0.024, 0.022 * q, 0.0], 0.007, 0.003, S::ENAMEL_RED); });
}
/// Wire, slivers of bone, and whatever else was to be had.
fn nest(k: &mut Bench, a: P3, w: &Dress) {
    k.lathe([a[0], 0.875, a[2]], [0.0, 1.0, 0.0], &[[0.105, 0.0], [0.085, 0.030], [0.060, 0.045]], 8, S::IRON);
    let mut d = Dice::new(mix((a[0] * 100.0) as i64 as u64 ^ 0x5E57));
    for i in 0..13 {
        let (from, long) = (d.range(0.0, 6.28), d.range(0.9, 1.9));
        let (r, y) = (d.range(0.135, 0.215), d.range(0.0, 1.0));
        let p = |u: f32, dr: f32| { let q = from + long * u; let r = r + dr; Vec3::new(a[0] + q.sin() * r, 0.895 + 0.085 * ((r - 0.12) / 0.10).max(0.0) + 0.020 * y, a[2] + q.cos() * r) };
        let (m, r0) = match i % 5 { 0 | 3 => (S::SINEW_DARK, 0.011), 1 => (S::COPPER, 0.006), 2 => (w.bone, 0.010), _ => (S::HOSE, 0.012) };
        let (a0, a1) = (d.range(-0.01, 0.045), d.range(-0.01, 0.045));
        k.gut(&[(p(0.0, a0), r0 * 0.3), (p(0.35, 0.0), r0), (p(0.70, 0.0), r0 * 0.9), (p(1.0, a1), r0 * 0.25)], 4, m);
    }
}
/// What has brooded over it. Its body is part of the bench; its neck finds its own way to wherever its head is.
fn heron(k: &mut Bench, n: usize, a: P3, w: &Dress, one: &crate::kit::Cast, poor: bool) {
    let x = a[0];
    // ---- shoulders, and two wings folded over whatever it stands on
    k.loft(&[([x, 0.90, 0.315], [0.20, 0.10], 2.6), ([x, 1.12, 0.330], [0.30, 0.11], 2.6), ([x, 1.36, 0.322], [0.24, 0.11], 2.6), ([x, 1.50, 0.300], [0.13, 0.095], 2.4), ([x, 1.565, 0.285], [0.085, 0.080], 2.2)], [0.0, 1.0, 0.0], 8, S::SINEW_DARK);
    for q in [-1.0f32, 1.0] {
        k.within(Affine3A::from_scale_rotation_translation(Vec3::new(q, 1.0, 1.0), Quat::IDENTITY, Vec3::new(x, 0.0, 0.315)), |k| {
            for (i, (dx, dy, long)) in [(0.045f32, 1.505f32, 0.60f32), (0.095, 1.455, 0.52), (0.140, 1.380, 0.40)].into_iter().enumerate() {
                if poor && i == 2 && q < 0.0 && n == 1 { continue; }
                // (each feather is a plate, and has a quill)
                k.turned([dx, dy, 0.0], [4.0, 8.0 + 8.0 * i as f32, 5.0 + 4.0 * i as f32], |k| {
                    k.plate([dx, dy, -0.012 * i as f32], &[[-0.030, 0.030], [0.040, 0.012], [0.058, -long * 0.45], [0.022, -long], [-0.036, -long * 0.70]], 0.010, w.wing);
                    k.gut(&[(Vec3::new(dx, dy + 0.02, -0.010 - 0.012 * i as f32), 0.009), (Vec3::new(dx + 0.014, dy - long * 0.5, -0.014 - 0.012 * i as f32), 0.006), (Vec3::new(dx + 0.012, dy - long * 0.94, -0.008 - 0.012 * i as f32), 0.002)], 4, w.bone);
                });
            }
        });
    }
    k.lathe([x, 1.545, 0.287], [0.0, 1.0, 0.0], &[[0.050, 0.0], [0.058, 0.015], [0.044, 0.035]], 8, w.pin);
    // ---- its head: a hood with a ring of light in it, a lens in the middle, a crest behind
    let hood = k.part(&format!("hood{n}"), [a[0] + OVER.x, a[1] + OVER.y, a[2] + OVER.z], |k| {
        k.lathe([0.0, 0.030, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.050, 0.022], [0.120, 0.055], [0.166, 0.118], [0.170, 0.142]], 11, w.hood);
        k.lathe([0.0, -0.106, 0.0], [0.0, -1.0, 0.0], &[[0.162, 0.0], [0.060, 0.004]], 11, w.inside);
        k.lathe([0.0, -0.085, 0.0], [0.0, -1.0, 0.0], &[[0.052, 0.0], [0.052, 0.030], [0.034, 0.046]], 9, S::BLACK_IRON);
        k.lathe([0.0, -0.118, 0.0], [0.0, -1.0, 0.0], &[[0.036, 0.0], [0.030, 0.018], [0.012, 0.026]], 8, S::GLASS);
        k.part(&format!("halo{n}"), [0.0, -0.112, 0.0], |k| { k.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[0.140, 0.0], [0.138, 0.012], [0.094, 0.012], [0.092, 0.0]], 11, S::LAMP_COLD); k.lamp([0.0, -0.10, -0.04], [0.70, 0.86, 1.0], 1.15); });
        k.gut(&[(Vec3::new(0.0, 0.020, 0.040), 0.016), (Vec3::new(0.0, 0.010, 0.125), 0.014), (Vec3::new(0.0, -0.045, 0.200), 0.003)], 5, w.bone);
        // ---- two hooks, for the lids: over the brow, and down
        for (i, q) in [1.0f32, -1.0].into_iter().enumerate() {
            k.part(&format!("tip.hook{n}{i}"), [q * 0.060, -0.085, -0.135], |k| {
                k.tube([-0.014, 0.0, 0.0], [0.014, 0.0, 0.0], 0.012, 6, w.pin);
                k.gut(&[(Vec3::ZERO, 0.0125), (Vec3::new(q * 0.016, 0.085, -0.095), 0.0115), (Vec3::new(q * 0.018, 0.085, -0.205), 0.0105), (Vec3::new(q * 0.010, -0.040, -0.312), 0.0085), (Vec3::new(0.0, -0.148, -0.292), 0.0055), (Vec3::new(0.0, -0.180, -0.232), 0.0015)], 5, w.bone);
                k.tube([q * 0.018 - 0.014, 0.085, -0.205], [q * 0.018 + 0.014, 0.085, -0.205], 0.0140, 6, w.pin);
                k.tube([q * 0.010 - 0.011, -0.040, -0.312], [q * 0.010 + 0.011, -0.040, -0.312], 0.0110, 6, w.pin);
            });
        }
        // ---- a small lamp on a stalk, that hangs before the eyes like something to be swallowed
        k.part(&format!("tip.lure{n}"), [0.0, -0.070, -0.152], |k| {
            k.gut(&[(Vec3::ZERO, 0.0095), (Vec3::new(0.0, 0.135, -0.110), 0.0085), (Vec3::new(0.0, 0.130, -0.270), 0.0070), (Vec3::new(0.0, 0.000, -0.385), 0.0050), (Vec3::new(0.0, -0.135, -0.350), 0.0035)], 5, S::BLACK_IRON);
            k.lathe([0.0, -0.125, -0.352], [0.0, -1.0, 0.45], &[[0.007, 0.0], [0.021, 0.010], [0.025, 0.030]], 7, w.pin);
            k.lathe([0.0, -0.152, -0.340], [0.0, -1.0, 0.45], &[[0.021, 0.0], [0.017, 0.014], [0.005, 0.022]], 7, w.lure);
            k.lamp([0.0, -0.185, -0.31], w.glow, 0.85);
        });
        // ---- needles: a temple, the other temple, the nape
        for (i, q) in [1.0f32, -1.0].into_iter().enumerate() {
            k.part(&format!("tip.needle{n}{i}"), [q * 0.158, -0.090, 0.010], |k| {
                k.tube([0.0, 0.0, -0.014], [0.0, 0.0, 0.014], 0.012, 6, w.pin);
                k.gut(&[(Vec3::ZERO, 0.0085), (Vec3::new(q * 0.062, -0.055, -0.022), 0.0080), (Vec3::new(q * 0.072, -0.150, -0.050), 0.0060), (Vec3::new(q * 0.050, -0.190, -0.060), 0.0045)], 5, S::BLACK_IRON);
                k.cone([q * 0.055, -0.186, -0.059], [-q * 0.020, -0.206, -0.066], 0.0050, 0.0010, 5, S::BLADE);
            });
        }
        k.part(&format!("tip.needle{n}2"), [0.0, -0.090, 0.152], |k| {
            k.tube([-0.014, 0.0, 0.0], [0.014, 0.0, 0.0], 0.012, 6, w.pin);
            k.gut(&[(Vec3::ZERO, 0.0090), (Vec3::new(0.0, -0.100, 0.066), 0.0085), (Vec3::new(0.0, -0.250, 0.076), 0.0070), (Vec3::new(0.0, -0.325, 0.044), 0.0050)], 5, S::BLACK_IRON);
            k.cone([0.0, -0.322, 0.050], [0.0, -0.350, -0.030], 0.0055, 0.0010, 5, S::BLADE);
        });
    });
    // ---- its neck, bone by bone
    let l = NECK / LINKS as f32;
    let links: Vec<Id> = (0..LINKS).map(|i| k.free_bone(format!("neck{n}.{i}"))).collect();
    for (i, b) in links.iter().enumerate() {
        let r = 0.100 - 0.036 * i as f32 / LINKS as f32;
        k.on(*b, |k| {
            k.put(one, Affine3A::from_scale_rotation_translation(Vec3::new(r, l * 1.02, r), Quat::from_rotation_y(std::f32::consts::PI), Vec3::ZERO));
            k.tube([0.0, -l * 0.52, 0.0], [0.0, l * 0.52, 0.0], r * 0.24, 5, S::SINEW_DARK);
        });
    }
    k.joins.push(Join::Cord(Cord { links, a: (crate::kit::BASE, Vec3::new(x, 1.575, 0.285), Vec3::new(0.0, 1.0, 0.30)), b: (hood, Vec3::new(0.0, 0.025, 0.010), Vec3::new(0.0, 1.0, 0.22)), long: NECK, stiff: 1.0, hang: 0.0, chain: false, live: 0.002 }));
}
/// Where it is written down: paper that comes out of the edge of the table and goes down into a box, a pen on a bar before it, and how often this one has been begun.
fn desk(k: &mut Bench, n: usize, a: P3, w: &Dress, figures: &crate::kit::Cast) {
    let x = a[0];
    k.stand([x, 0.500, -0.326], [0.235, 0.290, 0.024], S::BLACK_IRON);
    k.stand([x, 0.480, -0.362], [0.215, 0.060, 0.054], w.pin);
    k.cube([x, 0.848, -0.372], [0.215, 0.100, 0.012], w.hood);
    for q in [-1.0f32, 1.0] { k.cube([x + q * 0.104, 0.848, -0.352], [0.010, 0.100, 0.036], w.pin); }
    k.part(&format!("sheet{n}"), [x, 0.540, -0.3535], |k| {
        // (finer than the rest: one is meant to see that it is writing)
        const FINE: f32 = 0.35;
        let mut d = Dice::new(mix(n as u64 ^ 0x9A9E));
        let words: Vec<Vec<bool>> = (0..4).map(|_| { let long = d.int(6, 12); let mut gap = d.int(2, 4); (0..14).map(|c| { gap -= 1; let w = gap != 0 && c < long; if gap <= 0 { gap = d.int(2, 5); } w }).collect() }).collect();
        k.within(Affine3A::from_scale(Vec3::splat(FINE)), |k| {
            let (wide, high) = (0.160 / FINE, (0.255 + ROUND) / FINE);
            k.sheet([-wide * 0.5, high, 0.0], [wide, 0.0, 0.0], [0.0, -high, 0.0], S::ENAMEL.rust(0.0, 3.0).run(0.0).grain(0.15).edge(0.0).lit(1.06)).draw(F::Skin, |t, _| {
                // the lines come round every eight squares, counted from below
                for v in 0..t.h { let q = (t.h - 1 - v).rem_euclid(8); let c = t.own(4); for u in 0..t.w { t.put(u, v, c); } if q % 2 == 1 { let l = &words[(q / 2) as usize]; for u in 0..t.w { let c = u - 1; if c >= 0 && (c as usize) < l.len() && l[c as usize] { t.put(u, v, [52, 46, 60, 255]); } } } }
            });
        });
    });
    k.tube([x - 0.108, 0.778, -0.386], [x + 0.108, 0.778, -0.386], 0.0055, 5, S::STEEL);
    for q in [-1.0f32, 1.0] { k.cube([x + q * 0.108, 0.790, -0.372], [0.012, 0.040, 0.034], w.pin); }
    k.part(&format!("pen{n}"), [x, 0.778, -0.386], |k| {
        k.cube([0.0, 0.0, 0.0], [0.024, 0.024, 0.024], w.pin);
        k.gut(&[(Vec3::new(0.0, 0.045, -0.030), 0.006), (Vec3::new(0.0, 0.004, -0.010), 0.007), (Vec3::new(0.0, -0.022, 0.012), 0.005), (Vec3::new(0.0, -0.034, 0.030), 0.001)], 5, w.bone);
    });
    // so many times
    k.part(&format!("count{n}"), [x - 0.152, 0.720, -0.334], |k| k.put(figures, Affine3A::IDENTITY));
    for y in [0.752f32, 0.688] { k.cube([x - 0.152, y, -0.388], [0.052, 0.028, 0.008], w.pin); }
    for q in [-1.0f32, 1.0] { k.cube([x - 0.152 + q * 0.021, 0.720, -0.360], [0.008, 0.092, 0.060], w.pin); }
    k.cube([x - 0.152, 0.720, -0.310], [0.052, 0.092, 0.050], S::BLACK_IRON);
}

// ------------------------------------------------------------------------------------------------ a heron, led by its head

/// How high the eyes are above the end of the neck, and how far before it the face is.
fn eyes_of(m: &Mind) -> [f32; 2] {
    match m.class { 0 => [0.222, -0.202], 1 => [0.248, -0.212], 3 => [0.240, -0.262], 4 => [0.500, -0.192], _ => [0.250, -0.228] }
}
/// A finger that is not wanted lies back along the neck: hooks and lamp upwards, needles spread.
const LAID: [f32; 6] = [112.0, 112.0, 118.0, 128.0, -128.0, -140.0];
/// And how each stands when it is about to do something.
const READY: [f32; 6] = [34.0, 34.0, 30.0, 26.0, -26.0, -24.0];
#[derive(Clone, Copy)]
struct Heron { n: usize, hood: Id, /** two hooks, the lamp's stalk, two temples, the nape */ f: [Id; 6], halo: usize, lure: usize, t: f32 }
impl Heron {
    fn of(rig: &Rig, n: usize) -> Heron {
        let b = |w: &str| rig.bone(w);
        let lamp = |b: Id| rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0);
        let f = [b(&format!("tip.hook{n}0")), b(&format!("tip.hook{n}1")), b(&format!("tip.lure{n}")), b(&format!("tip.needle{n}0")), b(&format!("tip.needle{n}1")), b(&format!("tip.needle{n}2"))];
        Heron { n, hood: b(&format!("hood{n}")), f, halo: lamp(b(&format!("halo{n}"))), lure: lamp(f[2]), t: 0.0 }
    }
    /// Which way a finger turns when it opens.
    fn axis(i: usize) -> Dof {
        if i == 3 || i == 4 { Dof::RZ } else { Dof::RX }
    }
    fn mine(self, s: &mut Score) -> Heron {
        s.mine(self.hood);
        for d in [Dof::RX, Dof::RZ, Dof::RY, Dof::X, Dof::Y, Dof::Z] { s.set(self.hood, d, 0.0); }
        for i in 0..6 { s.mine(self.f[i]); s.set(self.f[i], Heron::axis(i), LAID[i]); }
        s.mine_lamp(self.halo);
        s.mine_lamp(self.lure);
        s.lamp(self.halo, 0.0, 0.0, DIM);
        s.lamp(self.lure, 0.0, 0.0, 0.10);
        self
    }
    fn home(&self) -> Vec3 {
        Vec3::from(AT[self.n]) + OVER
    }
    /// It goes there with its hood, and looks so: degrees up from straight down (less than nought: at the face), to the side, and with its head on one side.
    fn to(&mut self, s: &mut Score, at: Vec3, look: [f32; 3], long: f32, e: Ease) {
        let d = at - self.home();
        for (f, v) in [(Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z), (Dof::RX, look[0]), (Dof::RY, look[1]), (Dof::RZ, look[2])] { s.go(self.hood, f, self.t, long, v, e); }
        self.t += long;
    }
    fn finger(&self, s: &mut Score, i: usize, t: f32, long: f32, to: f32, e: Ease) -> f32 {
        s.go(self.f[i], Heron::axis(i), t, long, to, e)
    }
    /// All of them, one after another, in whatever order: ready, or laid back.
    fn fingers(&self, s: &mut Score, t: f32, to: &[f32; 6], which: &[usize]) -> f32 {
        let mut v = which.to_vec();
        s.dice.shuffle(&mut v);
        let (mut t, mut end) = (t, t);
        for i in v { let long = s.dice.range(0.20, 0.34); end = self.finger(s, i, t, long, to[i], Ease::Snap).max(end); s.sound(t + long * 0.6, "arm.mill.head.finger", Spot::On(self.f[i], Vec3::ZERO), 0.14, s.dice.clone().range(1.2, 1.5)); t += s.dice.range(0.05, 0.14); }
        end
    }
    /// Where its hood has to be for the hooks to be at somebody's lids.
    fn at_lids(&self, m: &Mind) -> Vec3 {
        let e = eyes_of(m);
        Vec3::from(AT[self.n]) + Vec3::new(0.0, e[0] + 0.030 - HOOK[1], e[1] - HOOK[2] - 0.012)
    }
    fn away(&mut self, s: &mut Score, long: f32) {
        self.fingers(s, self.t, &LAID, &[0, 1, 2, 3, 4, 5]);
        s.lamp(self.halo, self.t, long, DIM);
        s.lamp(self.lure, self.t, long * 0.5, 0.10);
        let h = self.home();
        self.to(s, h, [0.0; 3], long, Ease::Soft);
    }
}
/// How a hood has to be turned to look along `d`, away from the wall or towards it: up from straight down, and to the side.
fn looks(d: Vec3) -> [f32; 2] {
    let d = d.normalize_or(Vec3::NEG_Y);
    let up = (-d.y).clamp(-1.0, 1.0).acos().to_degrees();
    if d.z > 0.0 { [-up, d.x.atan2(d.z).to_degrees()] } else { [up, (-d.x).atan2(-d.z).to_degrees()] }
}
/// How bright the ring in a hood is when it only waits.
const DIM: f32 = 0.28;

// ------------------------------------------------------------------------------------------------ what it does by itself

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let (c, sd) = (n.clock, n.seed as u64);
    let near = since(n.clocks.near, 0.9, 1.6);
    let night = ((n.clocks.night - 0.45) / 0.2).clamp(0.0, 1.0);
    // (one of them is the one that looks up)
    let looks = n.eyes.map_or(1, |e| (0..3).min_by(|a, b| (AT[*a][0] - e.x).abs().total_cmp(&(AT[*b][0] - e.x).abs())).unwrap_or(1));
    let count = n.state.max(0.0) as u32;
    for i in 0..3 {
        let h = &n.heads[i];
        let mut own = *n;
        own.clocks.stare = if h.stare != 0.0 { h.stare } else if n.heads[1].stare == 0.0 && n.heads[0].stare == 0.0 && n.heads[2].stare == 0.0 && i == looks { n.clocks.stare } else { -999.0 };
        own.clocks.empty = if h.since > 0.0 { if h.there { -h.since } else { h.since } } else if h.there { -999.0 } else { n.clocks.empty.max(60.0) };
        own.clocks.near = -999.0;
        alive(rig, p, &own, i);
        let q = Heron::of(rig, i);
        let s = mix(sd ^ (i as u64 + 1) * 0xA3);
        let dark = h.there && !h.on;
        // ---- over whoever is not awake yet it sits low, and sways as over eggs; over the others it stands higher, and watches
        let low = if dark { 1.0 } else if !h.there { 0.35 } else { 0.0 };
        let mut at = Vec3::new(0.020 * stir(c * 0.21, s ^ 1), 0.014 * stir(c * 0.27, s ^ 2) - 0.17 * low - (0.16 * night) * (1.0 - low), 0.022 * stir(c * 0.19, s ^ 3) + 0.03 * low);
        let mut look = Vec3::new(5.0 * stir(c * 0.23, s ^ 4), 9.0 * stir(c * 0.17, s ^ 5), 7.0 * stir(c * 0.20, s ^ 6));
        let mut lamp = (DIM * (1.0 - night) + 0.10 * night) * if h.there { 1.0 } else { 0.5 };
        // ---- now and then it goes down, listens, and comes up again
        let every = 19.0 + (s % 17) as f32;
        let u = (c + (s >> 8) as f32 % 40.0).rem_euclid(every);
        let down = { let f = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; f(u / 1.7) * (1.0 - f((u - 4.6 - (s >> 20) as f32 % 2.0) / 1.1)) } * if h.there { 1.0 } else { 0.5 };
        let crown = if h.size.y > 0.1 { h.size.y } else { 0.45 };
        let deep = (OVER.y - 0.16 - crown).clamp(0.04, 0.42);
        at.y += (-deep - at.y) * down;
        look = look.lerp(Vec3::new(4.0, 0.0, if s & 64 == 0 { 24.0 } else { -24.0 }), down);
        lamp *= 1.0 - 0.5 * down;
        // ---- somebody comes by: one of them looks up
        if i == looks {
            if let Some(e) = n.eyes {
                let d = (e - q.home()).normalize_or(Vec3::NEG_Z);
                let k = near * (1.0 - down * 0.6);
                look = look.lerp(Vec3::new((90.0 + d.y.asin().to_degrees()).min(96.0), (-d.x).atan2(-d.z).to_degrees(), 9.0 * stir(c * 0.5, s ^ 9)), k * 0.9);
                at = at.lerp(Vec3::new(0.0, 0.03, -0.16), k);
                lamp += 0.35 * k;
            }
        }
        // ---- somebody looks at the one under it: it comes forward over it, turns its lamp into their face, and spreads its fingers. It is not finished
        let stared = since(own.clocks.stare, 0.7, 1.3);
        if stared > 0.0 {
            let to = Vec3::new(0.03 * stir(c * 0.4, s ^ 11), (crown + 0.20).clamp(0.62, 0.80) - OVER.y, -0.20 - OVER.z);
            let d = n.eyes.map_or(Vec3::new(0.0, -0.1, -1.0), |e| e - (q.home() + to)).normalize_or(Vec3::NEG_Z);
            at = at.lerp(to, stared);
            look = look.lerp(Vec3::new(86.0 + d.y.asin().to_degrees(), (-d.x).atan2(-d.z).to_degrees(), 9.0 * stir(c * 0.35, s ^ 13)), stared);
            lamp += 0.75 * stared;
        }
        p.slide(q.hood, at);
        for (a, v) in [(Vec3::X, look.x), (Vec3::Z, look.z), (Vec3::Y, look.y)] { p.turn(q.hood, a, v); }
        p.lamp[q.halo] = lamp;
        p.lamp[q.lure] = 0.10 + 0.55 * down * if dark { 1.0 } else { 0.3 };
        // ---- its fingers lie back, and one of them is always trying itself
        let odd = ((c * 0.31 + (s >> 4) as f32).floor() as i64 as u64 ^ s) % 6;
        for (f, laid) in LAID.into_iter().enumerate() {
            let k = if odd == f as u64 { (stir(c * 1.7, s ^ 21) * 0.5 + 0.5) * 0.22 } else { 0.0 } + 0.10 * down + 0.42 * stared;
            // (the lamp is turned aside for whoever it likes)
            let v = laid * (1.0 - k) + 3.0 * stir(c * 0.6, s ^ (30 + f as u64));
            p.turn(q.f[f], if f == 3 || f == 4 { Vec3::Z } else { Vec3::X }, v);
        }
        // ---- whoever is frightened looks up into it
        if h.awake() && h.fear > 0.5 { p.turn(rig.bone(["seat0", "seat1", "seat2"][i]), Vec3::X, 7.0 * ((h.fear - 0.5) * 4.0).min(1.0)); }
        // ---- the pens tap; and write along, if somebody is saying something
        let pen = rig.bone(["pen0", "pen1", "pen2"][i]);
        let others = (0..3).any(|o| o != i && n.heads[o].talk > 0.1);
        let taps = if others { 0.0 } else { (stir(c * 0.5, s ^ 41) - 0.35).max(0.0) * 1.5 };
        p.slide(pen, Vec3::new(0.055 * if h.talk > 0.1 { stir(c * 1.3, s ^ 42) } else { 0.8 }, 0.0, 0.0));
        p.turn(pen, Vec3::X, 8.0 * taps * ((c * 5.0).sin().max(0.0)) + if h.talk > 0.1 { 6.0 * stir(c * 12.0, s ^ 43) } else { 0.0 });
        p.turn(rig.bone(["count0", "count1", "count2"][i]), Vec3::X, figure(digit((count / [1, 10, 100][i] % 10) as f32, 3)));
    }
    for b in ["tick", "cross"] { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
}

// ------------------------------------------------------------------------------------------------ what is asked of it

/// What the shared scores have to know of it: the limb is the thing behind, and all it does for whoever it is, is to open an eye.
struct Brood { q: Heron }
impl Brood {
    fn there(&self, s: &mut Score, at: Vec3, look: [f32; 3], t: f32, long: f32, e: Ease) -> f32 {
        let mut q = self.q;
        q.t = t;
        q.to(s, at, look, long, e);
        q.t
    }
}
impl Limb for Brood {
    fn lies(&self, s: &mut Score, _: &Rig, life: f32, t: f32, long: f32) -> f32 {
        // (over somebody who is not there it sits down)
        let at = self.q.home() + if life > 0.5 { Vec3::ZERO } else { Vec3::new(0.0, -0.17, 0.03) };
        if t <= 0.0 && long <= 0.0 { self.q.mine(s); let d = at - self.q.home(); s.set(self.q.hood, Dof::Y, d.y); s.set(self.q.hood, Dof::Z, d.z); return t; }
        self.there(s, at, [0.0; 3], t, long, Ease::Soft)
    }
    fn tries(&self, s: &mut Score, _: &Rig, t: f32, i: usize) -> f32 {
        // one finger comes down, and goes back
        let f = [0usize, 1, 2, 3][i.min(3)];
        self.q.finger(s, f, t, 0.18, LAID[f] * 0.35, Ease::Snap);
        self.q.finger(s, f, t + 0.26, 0.30, LAID[f], Ease::Soft);
        s.sound(t + 0.1, "arm.mill.head.finger", Spot::On(self.q.f[f], Vec3::ZERO), 0.25, 1.4);
        t + 0.58
    }
    fn at(&self, _: &Rig) -> Spot {
        Spot::On(self.q.hood, Vec3::NEG_Y * 0.12)
    }
    fn fetches(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> Option<f32> {
        // it takes it out of the hands of whoever has brought it: over the crown, five fingers round it, up, and back over the nest
        let m = mind(j);
        let mut q = self.q;
        let k = s.dice.range(0.88, 1.15);
        let nest = Vec3::from(AT[q.n]);
        let meet = nest + Vec3::new(0.0, 0.13, -0.60);
        let on = q.at_lids(&m) - nest;
        q.t = t;
        s.lamp(q.halo, t, 0.4, 0.9);
        q.fingers(s, t + 0.1, &READY, &[0, 1, 3, 4, 5]);
        q.to(s, meet + on + Vec3::Y * 0.16, [8.0, 0.0, 0.0], 0.80 * k, Ease::Stalk);
        s.perch(q.n as u8, q.t - 0.35, 0.55, Spot::At(meet), Quat::IDENTITY, Ease::Soft);
        q.to(s, meet + on, [0.0; 3], 0.30 * k, Ease::Soft);
        // (they close, the one behind last)
        for (i, f) in [3usize, 4, 0, 1, 5].into_iter().enumerate() { q.finger(s, f, q.t + 0.05 * i as f32, 0.14, if f < 2 { 9.0 } else { 3.0 * LAID[f].signum() }, Ease::Hit); }
        s.sound(q.t + 0.15, "arm.mill.head.finger", self.at(rig), 0.5, 1.0);
        q.t += 0.34;
        // (what it has goes with it)
        let has = Spot::On(q.hood, -on);
        s.perch(q.n as u8, q.t - 0.05, 0.05, has, Quat::IDENTITY, Ease::Line);
        let up = q.t;
        q.to(s, nest + on + Vec3::new(0.0, 0.20, -0.34), [-5.0, 0.0, s.dice.clone().range(-6.0, 6.0)], 0.46 * k, Ease::Soft);
        q.to(s, nest + on + Vec3::Y * 0.030, [0.0; 3], 0.50 * k, Ease::Soft);
        s.sound(up, "arm.mill.head.draw", self.at(rig), 0.3, 0.9);
        let done = q.t;
        // and lets go when the ring has it
        q.t += 0.75;
        for f in [0usize, 1, 3, 4, 5] { let u = q.t + s.dice.range(0.0, 0.25); q.finger(s, f, u, 0.25, LAID[f], Ease::Snap); }
        q.t += 0.2;
        s.lamp(q.halo, q.t, 0.6, DIM);
        let h = q.home();
        q.to(s, h, [0.0; 3], 0.9, Ease::Soft);
        Some(done)
    }
    fn gives(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> Option<f32> {
        let m = mind(j);
        let mut q = self.q;
        let k = s.dice.range(0.88, 1.15);
        let nest = Vec3::from(AT[q.n]);
        let meet = nest + Vec3::new(0.0, 0.13, -0.58);
        let on = q.at_lids(&m) - nest;
        // (it has come down over it while the fingers were being opened)
        q.t = (t - 1.15).max(0.0);
        s.lamp(q.halo, q.t, 0.4, 0.8);
        q.fingers(s, q.t, &READY, &[0, 1, 3, 4, 5]);
        q.to(s, nest + on + Vec3::new(0.0, 0.10, 0.0), [0.0; 3], 0.70 * k, Ease::Stalk);
        q.t = q.t.max(t - 0.30);
        q.to(s, nest + on + Vec3::Y * 0.080, [0.0; 3], 0.20, Ease::Soft);
        for (i, f) in [3usize, 4, 0, 1, 5].into_iter().enumerate() { q.finger(s, f, q.t - 0.2 + 0.04 * i as f32, 0.12, if f < 2 { 9.0 } else { 3.0 * LAID[f].signum() }, Ease::Hit); }
        q.t = q.t.max(t);
        s.perch(q.n as u8, q.t, 0.08, Spot::On(q.hood, -on), Quat::IDENTITY, Ease::Soft);
        q.t += 0.08;
        q.to(s, nest + on + Vec3::new(0.0, 0.22, -0.22), [0.0; 3], 0.36 * k, Ease::Soft);
        q.to(s, meet + on, [0.0; 3], 0.46 * k, Ease::Soft);
        let (hands, turn) = in_hands(rig);
        let e = s.perch(q.n as u8, q.t + 0.10, 0.45, hands, turn, Ease::Soft);
        for f in [0usize, 1, 3, 4, 5] { let u = q.t + 0.10 + s.dice.range(0.0, 0.12); q.finger(s, f, u, 0.22, READY[f] * 1.4, Ease::Snap); }
        q.t += 0.30;
        // it stays where it is for a moment, with its fingers open round nothing
        let w = s.dice.range(0.3, 0.9);
        q.to(s, meet + on + Vec3::Y * 0.12, [12.0, 0.0, s.dice.clone().sign() * 14.0], 0.3 + w, Ease::Soft);
        q.away(s, 0.8 * k);
        Some(e)
    }
    fn aside(&self, s: &mut Score, _: &Rig, _: &Job, t: f32, until: f32) {
        let mut q = self.q;
        q.t = t;
        q.to(s, q.home() + Vec3::new(0.16, 0.05, 0.10), [16.0, 0.0, -14.0], 0.5, Ease::Soft);
        q.t = q.t.max(until - 0.6);
        q.to(s, q.home(), [0.0; 3], 0.6, Ease::Soft);
    }
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let n = (j.place as usize).min(2);
    let j = &Job { place: n as u8, ..*j };
    let q = Heron::of(rig, n);
    // (4: `wake`. Here it is the first time)
    if j.option != 4 && shared(&mut s, rig, spec, j, &Brood { q }) { return s.done(); }
    if j.option == 4 { super::throat::sits(&mut s, rig); }
    let m = mind(j);
    let k = s.dice.range(0.82, 1.18);
    let mut q = q.mine(&mut s);
    match j.option {
        4 => { wakes(&mut s, rig, &mut q, j, &m, k, false); }
        o if o == OWN => again(&mut s, rig, &mut q, j, &m, k),
        o if o == OWN + 1 => tests(&mut s, rig, &mut q, j, &m, k),
        _ => study(&mut s, rig, &mut q, j, k),
    }
    let end = s.long;
    s.end(end + 0.1);
    s.done()
}

/// The collar of somebody a score wakes or puts out: held as it is, and what is behind the eyes belongs to the score.
fn held(s: &mut Score, rig: &Rig, n: usize, m: &Mind, on: bool) -> Throat {
    let t = Throat::of(rig, n);
    t.mine(s);
    let hold = grip(m);
    for i in 0..3 { t.finger(s, i, 0.0, 0.0, hold[i], Ease::Line); }
    t.beads(s, 0.0, 0.0, if on { 0 } else { 2 });
    if !on {
        s.set(t.seat, Dof::RX, -9.0);
        s.set(t.seat, Dof::Y, -0.016);
        s.fight(n as u8, 0.0, 0.0, 0.0);
        s.power(n as u8, 0.0, 0.0, Some(0.0));
        for e in 0..2 { s.lid(n as u8, e, 0.0, 0.0, Some(0.04)); }
    }
    t
}
/// It goes in: the head gives a little, whoever is in it.
fn pricks(s: &mut Score, q: &Heron, c: &Throat, i: usize, t: f32, k: f32, on: bool) -> f32 {
    let f = i + 3;
    let e = q.finger(s, f, t, 0.10 * k, 0.0, Ease::Hit);
    let at = Spot::On(q.f[f], Vec3::new(0.0, -0.20, 0.0));
    s.sound(e - 0.02, "arm.mill.head.port", at, 0.40, 1.25 + 0.08 * i as f32);
    s.fx(e, 0.07, Fx::Crackle, at, [0.0, 1.0, 0.0], 0.25);
    let (d, v) = [(Dof::RZ, 1.8f32), (Dof::RZ, -1.8), (Dof::RX, -2.0)][i];
    let was = s.now(c.seat, d, e);
    s.go(c.seat, d, e, 0.06, was + v, Ease::Out);
    s.go(c.seat, d, e + 0.07, 0.30, was, Ease::Soft);
    s.cue(e, What::Hurt(if on { 0.06 } else { 0.01 }));
    e
}
/// Three needles, one after another, in whatever order; and one may have been wrong.
fn needles(s: &mut Score, q: &mut Heron, c: &Throat, k: f32, on: bool) {
    let mut order = [0usize, 1, 2];
    s.dice.shuffle(&mut order);
    let wrong = if s.dice.chance(0.20) { s.dice.below(3) } else { 9 };
    for (i, w) in order.into_iter().enumerate() {
        let e = pricks(s, q, c, w, q.t, k, on);
        q.t = e + s.dice.range(0.10, 0.34) * k;
        if i == wrong {
            q.t = q.finger(s, w + 3, q.t + 0.15, 0.26 * k, READY[w + 3] * 0.6, Ease::Notch(2)) + s.dice.range(0.15, 0.40) * k;
            q.t = pricks(s, q, c, w, q.t, k, on) + 0.2 * k;
        }
    }
}
const ALL_IT_CAN: [Feeling; 6] = [Feeling::Joy, Feeling::Fear, Feeling::Grief, Feeling::Anger, Feeling::Pain, Feeling::Surprise];

/// Woken. `quick`: it has been awake before, and is not to remember it.
#[allow(clippy::too_many_arguments)]
fn wakes(s: &mut Score, rig: &Rig, q: &mut Heron, j: &Job, m: &Mind, k: f32, quick: bool) -> f32 {
    let n = q.n;
    let who = n as u8;
    let k = k * if quick { 0.45 } else { 0.68 };
    let c = if quick { Throat::of(rig, n) } else { held(s, rig, n, m, false) };
    let lids = q.at_lids(m);
    if !quick {
        // ---- the hood comes down behind the crown, and its fingers come over the brow
        s.lamp(q.halo, 0.1, 0.6, 0.8);
        q.t = 0.05;
        s.hum_to(q.t, 1.4 * k, "arm.on.mill.head.clockwork", Spot::On(q.hood, Vec3::ZERO), [0.15, 0.30], [0.9, 0.7]);
        let side = s.dice.sign();
        q.fingers(s, 0.35 * k, &READY, &[0, 1, 2, 3, 4, 5]);
        q.to(s, lids + Vec3::new(side * 0.03, 0.17, 0.02), [6.0, 0.0, side * 7.0], 0.95 * k, Ease::Stalk);
        q.to(s, lids, [0.0; 3], 0.42 * k, Ease::Soft);
        let w = s.dice.range(0.05, 0.35) * k;
        q.t += w;
        needles(s, q, &c, k, false);
    }
    // ---- one lid; the lamp goes across the eye; then the other
    let first = s.dice.below(2);
    for (i, e) in [first, 1 - first].into_iter().enumerate() {
        // (hook 0 is at +x: that is their left)
        let hook = e;
        let t = q.t;
        q.finger(s, hook, t, 0.30 * k, 0.0, Ease::Stalk);
        let up = t + 0.32 * k;
        q.finger(s, hook, up, 0.26 * k, 7.5, Ease::Soft);
        s.lid(who, e, up, 0.26 * k, Some(1.08));
        s.sound(up, "arm.mill.head.tick", Spot::On(q.f[hook], Vec3::ZERO), 0.15, 1.7);
        let g = if e == 0 { 1.0f32 } else { -1.0 };
        q.finger(s, 2, t, 0.30 * k, 0.0, Ease::Soft);
        s.lamp(q.lure, up - 0.05, 0.2, 1.2);
        s.go(q.f[2], Dof::RZ, up, 0.28 * k, g * 21.0, Ease::Soft);
        let across = (0.30 + 0.35 * j.cruel) * k;
        s.go(q.f[2], Dof::RZ, up + 0.32 * k, across, g * 6.0, Ease::Line);
        q.t = up + 0.32 * k + across + if i == 0 { s.dice.range(0.0, 0.25) * k } else { 0.05 };
    }
    // ---- current: the face runs through everything it can do, and there is nobody in it
    let t = q.t + s.dice.range(0.05, 0.30) * k;
    s.lamp(q.halo, t - 0.05, 0.05, 2.0);
    s.lamp(q.halo, t + 0.7, 0.4, 0.8);
    s.hum_to(t, 0.66, "arm.on.mill.head.arc", c.home(), [0.35, 0.10], [0.8, 1.3]);
    s.power(who, t, 0.0, Some(2.0));
    s.power(who, t + 0.10, 0.1, Some(1.2));
    let mut six = ALL_IT_CAN;
    s.dice.shuffle(&mut six);
    for (i, f) in six.into_iter().enumerate() { let u = t + 0.10 * i as f32; s.shows(who, u, 0.10, f, 1.0); let d = s.dice.range(-2.4, 2.4); s.go(c.seat, Dof::RZ, u, 0.05, d, Ease::Out); }
    for i in 3..6 { s.fx(t + 0.08 * i as f32, 0.10, Fx::Crackle, Spot::On(q.f[i], Vec3::new(0.0, -0.20, 0.0)), [0.0, 1.0, 0.0], 0.6); }
    s.go(c.seat, Dof::RZ, t + 0.62, 0.25, 0.0, Ease::Soft);
    s.cue(t + 0.1, What::Hurt(0.04));
    let t = t + 0.66;
    s.power(who, t, 0.12, Some(0.25));
    // ---- the hooks let go; the lids try to hold themselves; and somebody looks up
    let w = s.dice.range(0.15, 0.45) * k;
    let t = t + w;
    for e in [first, 1 - first] {
        let u = t + if e == first { 0.0 } else { s.dice.range(0.05, 0.4) };
        q.finger(s, e, u, 0.16, READY[e], Ease::Snap);
        s.lid(who, e, u, 0.14, Some(0.25));
        let mut v = u + 0.20;
        for _ in 0..s.dice.int(1, 3) { let (a, b) = (s.dice.range(0.35, 0.8), s.dice.range(0.05, 0.3)); s.lid(who, e, v, 0.06, Some(a)); s.lid(who, e, v + 0.10, 0.06, Some(b)); v += 0.20; }
        s.lid(who, e, v, 0.16, Some(1.0));
        s.lid(who, e, v + 0.9, 0.02, None);
    }
    s.power(who, t + 0.15, 0.30, Some(1.1));
    s.power(who, t + 0.6, 0.3, Some(1.0));
    s.power(who, t + 1.0, 0.02, None);
    let t = t + 0.32;
    s.deed(t, Deed::Wake);
    c.beads(s, t, 0.12, 0);
    s.go(c.seat, Dof::RX, t - 0.1, 0.55, 0.0, Ease::Snap);
    s.go(c.seat, Dof::Y, t - 0.1, 0.55, 0.0, Ease::Soft);
    s.fight(who, t, 0.4, 0.35);
    // ---- the first thing it looks at: the lamp, what is behind the lamp, whoever sits beside it, or you
    let other = Spot::On(rig.bone(["seat0", "seat1", "seat2"][if n == 1 { s.dice.below(2) * 2 } else { 1 }]), Vec3::Y * 0.25);
    let you = Spot::Of(user(rig), J::Face, Vec3::ZERO);
    let what = if m.fear > 0.5 { 1 } else { s.dice.weighted(&[1.2, 0.7, 0.8, 1.0]) };
    let first_look = [Spot::On(q.f[2], Vec3::new(0.0, -0.17, -0.32)), Spot::On(q.hood, Vec3::NEG_Y * 0.12), other, you][what];
    s.eyes(who, t, Some(first_look));
    if what == 1 { s.go(c.seat, Dof::RX, t + 0.5, 0.4, 7.0, Ease::Soft); }
    if what == 2 { let g = if n == 1 { 0.0 } else { AT[n][0].signum() * 9.0 }; s.go(c.seat, Dof::RY, t + 0.3, 0.4, g, Ease::Snap); }
    let long = s.dice.range(0.6, 1.2);
    s.eyes(who, t + long, None);
    s.sees(who, t + long, Some(if what == 3 { first_look } else { you }));
    // (kindly: its lamp is turned aside)
    let aside = if Manner::of(m).kind() { 52.0 } else { 16.0 } * s.dice.sign();
    s.go(q.f[2], Dof::RZ, t + 0.45, 0.5, aside, Ease::Soft);
    s.lamp(q.lure, t + 0.45, 0.5, if Manner::of(m).kind() { 0.25 } else { 0.7 });
    q.t = t + 0.5;
    q.to(s, lids + Vec3::new(0.0, 0.05, 0.03), [0.0, 0.0, s.dice.clone().sign() * 11.0], 0.5, Ease::Soft);
    // ---- and says something. It is written down as fast as it is said
    let waits = if quick { s.dice.range(0.1, 0.7) } else { let a = s.dice.range(0.2, 1.4); a * a + 0.1 };
    let says = t + 0.45 + waits;
    s.deed(says, Deed::Serve(0));
    s.say(says, Voice::Head, if quick { "again" } else { "wake" });
    let done = writes(s, rig, n, says + 0.08, if j.much > 0.0 && j.much < 1.0 { j.much * 60.0 } else { j.much }, j.kind);
    s.go(c.seat, Dof::RX, done, 0.5, 0.0, Ease::Soft);
    s.go(c.seat, Dof::RY, done, 0.5, 0.0, Ease::Soft);
    // ---- the needles come out, and it leaves it to itself. (The pen has not done yet)
    q.t = (says + if quick { 0.5 } else { 0.9 }).min(done - 0.25);
    for i in 0..3 { let e = q.finger(s, i + 3, q.t, 0.16, READY[i + 3] * 1.2, Ease::Out); s.fx(e, 0.3, Fx::Oil, Spot::On(q.f[i + 3], Vec3::new(0.0, -0.20, 0.0)), [0.0, -1.0, 0.0], 0.15); q.t += s.dice.range(0.08, 0.20); }
    s.go(q.f[2], Dof::RZ, q.t, 0.4, 0.0, Ease::Soft);
    q.away(s, 0.95 * k.max(0.8));
    s.end(q.t.max(done));
    done
}
/// The pen goes along a line and back, and the paper goes up by one; `letters` of them, and a tick (`mark` 0), a cross (1), or nothing if nothing was said. The other two pens stop
/// meanwhile. Says when it is dry.
fn writes(s: &mut Score, rig: &Rig, n: usize, t: f32, letters: f32, mark: u8) -> f32 {
    let (pen, sheet) = (rig.bone(["pen0", "pen1", "pen2"][n]), rig.bone(["sheet0", "sheet1", "sheet2"][n]));
    for b in ["pen0", "pen1", "pen2"] { let b = rig.bone(b); s.mine(b); s.set(b, Dof::X, 0.044); }
    let at = Spot::On(pen, Vec3::ZERO);
    let feed = |s: &mut Score, t: f32, i: &mut i32| {
        // (it comes round after four lines: then it is as it was, and may begin anew)
        *i += 1;
        let e = s.go(sheet, Dof::Y, t, 0.09, -LINE * *i as f32, Ease::Hit);
        if *i == 4 { *i = 0; s.go(sheet, Dof::Y, e + 0.001, 0.001, 0.0, Ease::Line); }
        s.sound(t + 0.05, "arm.mill.head.leaf", Spot::On(sheet, Vec3::Y * 0.2), 0.16, 1.4);
        e + 0.004
    };
    let mut i = 0;
    let mut t = t;
    let letters = letters.clamp(0.0, 90.0);
    let mut left = letters;
    while left >= 1.0 {
        let here = left.min(s.dice.range(11.0, 15.0));
        let long = here * s.dice.range(0.040, 0.060);
        s.go(pen, Dof::X, t, 0.05, 0.062, Ease::Out);
        t += 0.06;
        s.go(pen, Dof::X, t, long, 0.062 - 0.124 * here / 15.0, Ease::Notch((here * 0.5).ceil() as u8));
        // (its nib goes up and down)
        let mut u = t;
        while u < t + long - 0.06 { let v = s.dice.range(3.0, 8.0); let e = s.go(pen, Dof::RX, u, 0.035, v, Ease::Out); u = s.go(pen, Dof::RX, e, 0.035, 0.0, Ease::Hit); }
        s.hum(t, long, "arm.on.mill.head.paper", at, 0.22, s.dice.clone().range(0.95, 1.1));
        t = feed(s, t + long + 0.02, &mut i) + 0.03;
        left -= here;
    }
    // ---- a tick if it said something, a cross if it asked something, nothing if it said nothing
    if letters >= 1.0 {
        let b = rig.bone(if mark == 1 { "cross" } else { "tick" });
        s.mine(b);
        s.set(b, Dof::Size, -1.0);
        s.set(b, Dof::X, AT[n][0]);
        t += s.dice.range(0.15, 0.6);
        s.go(pen, Dof::X, t, 0.12, 0.0, Ease::Snap);
        s.go(pen, Dof::RX, t + 0.12, 0.10, 14.0, Ease::Out);
        s.go(pen, Dof::RX, t + 0.24, 0.08, 0.0, Ease::Hit);
        s.go(b, Dof::Size, t + 0.30, 0.05, 0.0, Ease::Line);
        s.sound(t + 0.30, "arm.mill.head.tick", at, 0.35, if mark == 1 { 0.8 } else { 1.3 });
        t += 0.55;
        // (and goes on with the paper, until the box has it)
        for u in 0..4 { let v = -LINE * 2.2 * (u + 1) as f32; if u < 3 { feed(s, t, &mut i); } s.go(b, Dof::Y, t, 0.09, v, Ease::Hit); t += 0.16; }
        s.go(b, Dof::Size, t, 0.10, -1.0, Ease::Line);
    } else { t += 0.8; }
    while i != 0 { t = feed(s, t + 0.05, &mut i); }
    s.go(pen, Dof::X, t, 0.2, 0.044, Ease::Soft);
    t + 0.1
}

/// It is awake, and has said no. The hood waits over it as if it were thinking, with its head on one side, and then on the other; and it is begun again.
fn again(s: &mut Score, rig: &Rig, q: &mut Heron, j: &Job, m: &Mind, k: f32) {
    let n = q.n;
    let who = n as u8;
    let on = awake(j);
    let c = held(s, rig, n, m, on);
    let lids = q.at_lids(m);
    let how = Manner::of(m);
    if on { s.fight(who, 0.0, 0.1, 0.5); s.sees(who, 0.1, Some(Spot::On(q.hood, Vec3::NEG_Y * 0.1))); }
    s.lamp(q.halo, 0.0, 0.4, 0.8);
    q.t = 0.0;
    q.fingers(s, 0.2, &READY, &[0, 1, 2, 3, 4, 5]);
    q.to(s, lids + Vec3::new(0.0, 0.16, 0.0), [0.0; 3], 0.55 * k, Ease::Stalk);
    if on { s.go(c.seat, Dof::RX, 0.3, 0.4, if how.tells() { 10.0 } else { 6.0 }, Ease::Soft); }
    // ---- it thinks
    let long = s.dice.range(0.6, 2.0) * (0.7 + 0.6 * j.cruel);
    let g = s.dice.sign();
    let looks = if long > 1.3 { 3 } else { 2 };
    for i in 0..looks { let v = if i % 2 == 0 { g } else { -g }; let at = lids + Vec3::new(v * 0.035, 0.15, 0.0); let r = [0.0, 0.0, v * s.dice.range(17.0, 26.0)]; q.to(s, at, r, 0.16, Ease::Snap); q.t += long / looks as f32 - 0.16; }
    s.cue(q.t - 0.3, What::Dread(0.25));
    // ---- it gets a word out, or it does not
    if on && s.dice.chance(0.55) { s.say(q.t - 0.25, Voice::Head, "again.no"); s.lips(who, q.t - 0.2, 0.0, Some(0.6)); s.lips(who, q.t + 0.25, 0.02, None); }
    q.to(s, lids, [0.0; 3], 0.16, Ease::Hit);
    needles(s, q, &c, 0.55 * k, on);
    // ---- out: the lids stay as they are, until a hook draws them down
    let t = q.t + 0.05;
    s.power(who, t, 0.0, Some(1.0));
    s.power(who, t + 0.02, 0.16, Some(0.0));
    s.deed(t + 0.18, Deed::Quiet);
    c.beads(s, t + 0.1, 0.1, 2);
    s.fight(who, t, 0.2, 0.0);
    s.sees(who, t, None);
    s.sound(t, "arm.mill.head.tick", c.home(), 0.45, 0.7);
    s.go(c.seat, Dof::RX, t, 0.35, -9.0, Ease::Drop);
    s.go(c.seat, Dof::Y, t, 0.35, -0.016, Ease::Drop);
    for e in 0..2 { let u = t + 0.28 + 0.12 * e as f32; q.finger(s, e, u - 0.12, 0.14, 4.0, Ease::Snap); q.finger(s, e, u + 0.04, 0.16, -3.0, Ease::Soft); s.lid(who, e, u - 0.1, 0.0, Some(0.85)); s.lid(who, e, u + 0.04, 0.16, Some(0.0)); }
    // ---- and the count goes up by one, as it goes dark (`throat::meanwhile` keeps the figure back until then)
    let count = rig.bone(["count0", "count1", "count2"][n]);
    s.go(count, Dof::RX, t + 0.18, 0.001, -36.0, Ease::Line);
    s.go(count, Dof::RX, t + 0.181, 0.16, 0.0, Ease::Snap);
    s.sound(t + 0.28, "arm.mill.head.drum", Spot::On(count, Vec3::ZERO), 0.5, 0.9);
    q.t = t + 0.80 * (0.8 + 0.4 * k);
    wakes(s, rig, q, j, m, k, true);
}

/// One feeling after another is put on the face by two needles, looked at, and ticked. One comes out as something else, and is done again.
fn tests(s: &mut Score, rig: &Rig, q: &mut Heron, j: &Job, m: &Mind, k: f32) {
    let n = q.n;
    let who = n as u8;
    let on = awake(j);
    let c = held(s, rig, n, m, on);
    let k = if j.much > 6.0 { (j.much / 9.5).clamp(0.7, 2.0) } else { k };
    let lids = q.at_lids(m);
    let how = Manner::of(m);
    s.lamp(q.halo, 0.0, 0.4, 0.9);
    q.t = 0.0;
    q.fingers(s, 0.15, &READY, &[2, 3, 4]);
    q.to(s, lids + Vec3::new(0.0, 0.03, 0.0), [0.0; 3], 0.75 * k, Ease::Stalk);
    for i in 0..2 { q.t = pricks(s, q, &c, i, q.t, k, on) + 0.10; }
    // the lamp hangs before the face, and stays there
    q.finger(s, 2, q.t - 0.3, 0.3, 0.0, Ease::Soft);
    s.lamp(q.lure, q.t - 0.2, 0.3, 1.1);
    let (pen, sheet) = (rig.bone(["pen0", "pen1", "pen2"][n]), rig.bone(["sheet0", "sheet1", "sheet2"][n]));
    for b in ["pen0", "pen1", "pen2"] { let b = rig.bone(b); s.mine(b); s.set(b, Dof::X, 0.044); }
    let mut six = [Feeling::Joy, Feeling::Fear, Feeling::Grief, Feeling::Anger, Feeling::Pain, Feeling::Nothing];
    s.dice.shuffle(&mut six);
    let wrong = if s.dice.chance(0.8) { s.dice.below(6) } else { 9 };
    let last = six[5];
    let mut lines = 0;
    for (i, f) in six.into_iter().enumerate() {
        for go in 0..if i == wrong { 2 } else { 1 } {
            let t = q.t;
            // ---- a push at both temples
            for (a, g) in [(3usize, 1.0f32), (4, -1.0)] { q.finger(s, a, t, 0.07, -5.0 * g, Ease::Hit); q.finger(s, a, t + 0.14, 0.25, 0.0, Ease::Soft); }
            s.fx(t + 0.05, 0.12, Fx::Crackle, Spot::On(q.f[3 + (i + go) % 2], Vec3::new(0.0, -0.20, 0.0)), [0.0, 1.0, 0.0], 0.6);
            s.sound(t + 0.04, "arm.mill.head.port", Spot::On(q.f[3], Vec3::ZERO), 0.35, 1.0 + 0.06 * i as f32);
            s.hum_to(t, 0.5 * k, "arm.on.mill.head.arc", c.home(), [0.16, 0.05], [0.9, 1.1]);
            let is = if i == wrong && go == 0 { match f { Feeling::Pain => Feeling::Joy, Feeling::Joy => Feeling::Grief, Feeling::Nothing => Feeling::Fear, _ => Feeling::Joy } } else { f };
            let long = s.dice.range(0.62, 0.95) * k;
            s.shows(who, t + 0.06, long, is, if is == Feeling::Nothing { 1.0 } else { s.dice.clone().range(0.85, 1.15) });
            let (dx, dz) = match is { Feeling::Joy => (3.0, 3.0), Feeling::Fear => (-3.0, 0.0), Feeling::Grief => (-7.0, -2.0), Feeling::Anger => (-4.0, 0.0), Feeling::Pain => (5.0, 4.0), _ => (0.0, 0.0) };
            s.go(c.seat, Dof::RX, t + 0.05, 0.14, dx, Ease::Snap);
            s.go(c.seat, Dof::RZ, t + 0.05, 0.14, dz, Ease::Snap);
            s.cue(t + 0.05, What::Hurt(if is == Feeling::Pain { 0.10 } else { 0.03 }));
            // ---- it looks at it, from one side and from the other
            s.go(q.f[2], Dof::RZ, t + 0.10, 0.2, 18.0, Ease::Soft);
            s.go(q.f[2], Dof::RZ, t + 0.10 + long * 0.4, long * 0.5, -18.0, Ease::Soft);
            let ok = !(i == wrong && go == 0);
            if !ok {
                // (that was not what was asked for)
                s.go(q.hood, Dof::RZ, t + long * 0.7, 0.14, s.dice.clone().sign() * 22.0, Ease::Snap);
                s.go(q.hood, Dof::RZ, t + long + 0.55 * k, 0.2, 0.0, Ease::Soft);
                q.t = t + long + 0.60 * k;
            } else {
                // ---- and ticks it
                let u = t + long - 0.12;
                let x = 0.048 - 0.019 * i as f32;
                s.go(pen, Dof::X, u - 0.12, 0.10, x, Ease::Snap);
                s.go(pen, Dof::RX, u, 0.05, 12.0, Ease::Out);
                s.go(pen, Dof::RX, u + 0.06, 0.05, 0.0, Ease::Hit);
                s.sound(u + 0.10, "arm.mill.head.tick", Spot::On(pen, Vec3::ZERO), 0.30, 1.2);
                if i % 2 == 1 { lines += 1; s.go(sheet, Dof::Y, u + 0.14, 0.08, -LINE * lines as f32, Ease::Hit); }
                q.t = t + long + s.dice.range(0.06, 0.22) * k;
                if i == 5 { s.deed(u + 0.10, Deed::Serve(0)); }
            }
        }
    }
    // ---- the needles are out, and what was put on last is still there for a moment
    let t = q.t;
    for i in 0..2 { q.finger(s, i + 3, t, 0.16, READY[i + 3], Ease::Out); }
    let stays = s.dice.range(0.4, 1.1);
    s.shows(who, t, stays, last, 0.8);
    s.go(c.seat, Dof::RX, t + stays, 0.4, 0.0, Ease::Soft);
    s.go(c.seat, Dof::RZ, t + stays, 0.4, 0.0, Ease::Soft);
    s.go(q.f[2], Dof::RZ, t, 0.3, if how.kind() { 50.0 } else { 0.0 }, Ease::Soft);
    if on { s.say(t + stays + 0.2, Voice::Head, "test"); s.sees(who, t + stays, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    let mut u = t + 0.2;
    while lines % 4 != 0 { lines += 1; u = s.go(sheet, Dof::Y, u + 0.05, 0.08, -LINE * lines as f32, Ease::Hit); }
    if lines > 0 { s.go(sheet, Dof::Y, u + 0.002, 0.001, 0.0, Ease::Line); }
    s.go(pen, Dof::X, u, 0.2, 0.044, Ease::Soft);
    q.t = t + stays + 0.1;
    q.away(s, 0.9 * k);
    s.end(q.t.max(u + 0.3));
}

/// The hood leans over the edge of the table, and the strip of the last one is run back until it has found the place: name, hour, first words.
fn study(s: &mut Score, rig: &Rig, q: &mut Heron, j: &Job, k: f32) {
    let n = q.n;
    let sheet = rig.bone(["sheet0", "sheet1", "sheet2"][n]);
    for b in ["pen0", "pen1", "pen2"] { let b = rig.bone(b); s.mine(b); s.set(b, Dof::X, 0.044); }
    s.lamp(q.halo, 0.1, 0.5, 1.2);
    let x = AT[n][0];
    let side = if n == 1 { s.dice.sign() } else { -AT[n][0].signum() };
    // (from beside whoever sits there: where its lens is, and where it looks)
    let read = |y: f32, dx: f32| { let at = Vec3::new(x + side * 0.45 + dx * 0.6, y + 0.50, -0.60); let l = looks(Vec3::new(x + dx, y, -0.35) - at); (at, [l[0], l[1], 0.0]) };
    // (round them, and down)
    q.to(s, Vec3::new(x + side * 0.40, 1.82, -0.34), [-14.0, 0.0, -side * 10.0], 0.55 * k, Ease::Soft);
    let (at, look) = read(0.74, 0.0);
    q.to(s, at, look, 0.45 * k, Ease::Soft);
    s.sees(n as u8, 0.2, Some(Spot::On(q.hood, Vec3::ZERO)));
    // ---- back it runs; too far; and stops at a line
    let far = s.dice.int(2, 4);
    let run = s.dice.range(0.55, 0.85) * k;
    let t = q.t - 0.35;
    // (upwards, and it comes round every four lines)
    let mut u = t;
    for _ in 0..far {
        s.go(sheet, Dof::Y, u, 0.001, -ROUND, Ease::Line);
        u = s.go(sheet, Dof::Y, u + 0.002, run / far as f32, 0.0, Ease::Line);
    }
    s.hum_to(t, run, "arm.on.mill.head.paper", Spot::On(sheet, Vec3::Y * 0.2), [0.35, 0.35], [1.5, 1.1]);
    let stop = -LINE * s.dice.int(1, 2) as f32;
    u = s.go(sheet, Dof::Y, u + 0.12, 0.16, stop, Ease::Notch(2));
    s.sound(u, "arm.mill.head.tick", Spot::On(sheet, Vec3::Y * 0.2), 0.3, 1.0);
    s.deed(u.max(1.2), Deed::Serve(0));
    // ---- along the lines with its lens
    q.t = q.t.max(u);
    let lines = s.dice.int(2, 3);
    for i in 0..lines {
        let y = 0.76 - 0.045 * i as f32;
        let ((a, la), (b, lb)) = (read(y, 0.055), read(y, -0.055));
        q.to(s, a, la, 0.14, Ease::Snap);
        q.to(s, b, lb, (0.30 + 0.3 * j.cruel) * k, Ease::Line);
    }
    let t = q.t;
    s.go(sheet, Dof::Y, t + 0.1, 0.25, -ROUND, Ease::Notch(3));
    s.go(sheet, Dof::Y, t + 0.352, 0.001, 0.0, Ease::Line);
    q.to(s, Vec3::new(x + side * 0.40, 1.82, -0.34), [-14.0, 0.0, 0.0], 0.40 * k, Ease::Soft);
    q.away(s, 0.6 * k);
    s.end(q.t);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// First there is current, and a face that does everything it can do; then there is somebody; and then they say something, and that is what it was for.
    #[test]
    fn there_is_somebody_before_anything_is_said() {
        let spec = Spec::default();
        let rig = MAKE.bones(&spec);
        for what in ["wake", "again"] {
            for seed in 0..30u64 {
                let place = (seed % 3) as u8;
                let mind = Mind { there: true, on: what == "again", class: (seed % 5) as u8, ..Default::default() };
                let s = (MAKE.score)(&rig, &spec, &Job { option: MAKE.option(what).unwrap(), seed, place, has: 1, tall: 1.65, grade: 3, awake: mind.on, much: 18.0, mind, ..Default::default() });
                let at = |f: &dyn Fn(&What) -> bool| s.cues.iter().filter(|c| f(&c.what)).map(|c| c.t).fold(-1.0f32, f32::max);
                let (wakes, serves, says) = (at(&|w| *w == What::Deed(Deed::Wake)), at(&|w| *w == What::Deed(Deed::Serve(0))), at(&|w| matches!(w, What::Say(Voice::Head, about) if *about == what)));
                assert!(wakes > 1.0 && says > wakes && (says - serves).abs() < 0.02, "{what}, {seed}: awake at {wakes:.1}, says it at {says:.1}, and has served at {serves:.1}");
                if what == "again" { assert!(at(&|w| *w == What::Deed(Deed::Quiet)) < wakes - 0.5, "{seed}: it was never dark") }
            }
        }
    }
}
