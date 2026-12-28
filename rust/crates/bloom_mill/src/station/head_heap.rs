//! The heap: no machine was ever meant here. Heads that nobody wanted lie on one another in the weather, and over them, on four bent legs, stands something of iron that somebody has put
//! up who could not listen to it any longer, or who sold the current. Eight leads come down out of it and go into every neck that they can find, somebody's or not. That is why
//! those who are still in there do not run down.
//!
//! Three places, and none of them is a place: on a cheek, on the other cheek, and upright. Nine lie about them who are nobody. The first of these is always its own: it has lids. The
//! other eight are castings unless the game has real ones to put there: then `Now::state` is 1, they are not drawn, and the ends of their necks are the sockets `shell.0` .. `shell.7`.

use super::throat::{awake, gut, in_hands, mind, sits, swells, user, with_shared, Manner};
use super::*;
use crate::body::{Feeling, J};
use crate::dice::{mix, stir};
use crate::kit::{turn, Cast, Id, F, P3};
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};

const fn one(id: &'static str, name: &'static str, about: &'static str) -> Choice {
    Choice { id, name, about, takes: takes::HEAD }
}
pub const MAKE: Make = Make {
    id: "heap",
    name: "heap of heads",
    sort: Sort::Head,
    room: [1.94, 1.69, 0.94],
    options: with_shared![
        one("thrown", "Throw one on", "It lands. The leads turn to it."),
        one("look", "Look closely", "One of them opens its lids. There is nobody."),
        one("settle", "It settles", "By itself, now and then."),
    ],
    build,
    habit,
    score,
    view: [0.52, 22.0, 13.0, 3.3],
};
/// What may be said there.
#[rustfmt::skip]
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "wake", temper: Temper::Any, text: "I was not asleep. Nobody sleeps here." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Any, text: "Is it still going? It is still going." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Pleads, text: "Put it out again. Please. It was dark, and I did not mind it." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Fights, text: "Whose turn was it to stay awake? It was not mine." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Talks, text: "I was in the middle of a word. Which of you has it?" },
    Line { who: Voice::Head, about: "wake", temper: Temper::Fond, text: "There you are. We thought that you had stopped." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Numb, text: "Oh." },
    Line { who: Voice::Head, about: "look", temper: Temper::Any, text: "She does that. There is nobody in it." },
    Line { who: Voice::Head, about: "look", temper: Temper::Any, text: "It is only the current. It finds everybody." },
    Line { who: Voice::Head, about: "look", temper: Temper::Pleads, text: "Shut her eyes. Please. None of us can." },
    Line { who: Voice::Head, about: "look", temper: Temper::Fights, text: "Go on, look. That is what you leave behind you." },
    Line { who: Voice::Head, about: "look", temper: Temper::Talks, text: "That one never said a word. We asked her for a week." },
    Line { who: Voice::Head, about: "look", temper: Temper::Fond, text: "We say good morning to her. It does no harm." },
    Line { who: Voice::Head, about: "look", temper: Temper::Numb, text: "She does that." },
    Line { who: Voice::Head, about: "settle", temper: Temper::Any, text: "It is only settling." },
    Line { who: Voice::Head, about: "settle", temper: Temper::Any, text: "Is everybody still there?" },
    Line { who: Voice::Head, about: "settle", temper: Temper::Pleads, text: "Something has moved under me." },
    Line { who: Voice::Head, about: "settle", temper: Temper::Fights, text: "Whoever that was: keep still." },
    Line { who: Voice::Head, about: "settle", temper: Temper::Talks, text: "There is cloud coming, from the left. I am the only one of us who can see it." },
    Line { who: Voice::Head, about: "settle", temper: Temper::Fond, text: "Are you all right, down there? I'll lean over. Then it doesn't rain on you." },
    Line { who: Voice::Head, about: "settle", temper: Temper::Numb, text: "It goes down. It always goes down." },
    Line { who: Voice::Head, about: "thrown", temper: Temper::Any, text: "Where is this? What am I lying on?" },
    Line { who: Voice::Head, about: "thrown", temper: Temper::Any, text: "That is a cheek. I am lying on somebody's cheek." },
    Line { who: Voice::Head, about: "thrown", temper: Temper::Any, text: "I was off. I had been off for a long time." },
    Line { who: Voice::Head, about: "thrown", temper: Temper::Pleads, text: "Pick me up again. Please. There has been a mistake." },
    Line { who: Voice::Head, about: "thrown", temper: Temper::Fights, text: "I have seen your face. I shall have time to remember it." },
    Line { who: Voice::Head, about: "thrown", temper: Temper::Talks, text: "Good evening. How many of you are there? No, don't all say it." },
    Line { who: Voice::Head, about: "thrown", temper: Temper::Fond, text: "I'm so sorry. Did I hurt you? I could not see where I was going." },
    Line { who: Voice::Head, about: "thrown", temper: Temper::Numb, text: "So it is here." },
];

/// Where the necks of the three end who are still somebody, and how they lie.
const LAIN: [(P3, P3); 3] = [([-0.40625, 0.39375, -0.625], [0.0, 8.0, 78.0]), ([0.60625, 0.41875, -0.45625], [0.0, -24.0, -84.0]), ([0.0625, 0.65625, -0.21875], [-14.0, 12.0, 6.0])];
/// Those who are nobody any more: where the end of each neck is, and how it lies. The first is the one that one sees first.
const SHELLS: [(P3, P3); 9] = [
    ([0.120, 0.235, -0.560], [20.0, 10.0, 9.0]),
    ([-0.126, 0.013, -0.877], [46.9, 9.5, -16.9]),
    ([0.518, 0.135, -0.544], [30.5, -35.4, 89.7]),
    ([0.695, 0.065, 0.077], [7.9, -104.4, 61.4]),
    ([-0.760, 0.143, 0.128], [3.1, 73.4, -79.2]),
    ([-0.117, 0.360, -0.062], [22.0, 43.7, 36.5]),
    ([0.715, 0.000, 0.228], [7.8, -91.9, -6.1]),
    ([-0.575, 0.019, 0.192], [1.3, 108.6, 21.0]),
    ([0.080, 0.493, 0.433], [6.8, -169.2, -168.6]),
];
/// And those under them, that have been there longest and do not move any more: which casting, where, how.
const UNDER: [(usize, P3, P3); 8] = [
    (2, [-0.515, -0.010, -0.375], [36.6, 19.6, 2.2]),
    (3, [0.280, 0.066, -0.396], [8.6, -39.6, -49.5]),
    (4, [-0.035, 0.211, -0.478], [52.2, 23.5, 106.4]),
    (1, [-0.226, -0.010, 0.625], [7.5, 160.3, -0.2]),
    (2, [0.252, 0.167, 0.632], [16.3, -150.2, -89.2]),
    (4, [0.252, 0.058, 0.397], [-0.9, -156.1, 31.0]),
    (0, [-0.189, 0.414, 0.179], [18.1, 130.8, 162.7]),
    (1, [0.190, 0.256, -0.180], [22.4, 12.3, -6.9]),
];
/// The iron ring that somebody has put up over them: its middle, and how wide it is.
const RING: P3 = [0.0, 1.420, 0.020];
const ROUND: f32 = 0.415;
const LEADS: usize = 8;
/// Where on the ring each lead begins, in degrees from the front towards their right. Two hang beside whoever lies on top.
const FROM: [f32; LEADS] = [104.0, -104.0, 176.0, 146.0, -140.0, -166.0, -58.0, 58.0];
fn on_ring(deg: f32) -> Vec3 {
    let a = deg.to_radians();
    Vec3::from(RING) + Vec3::new(-a.sin(), 0.0, -a.cos()) * ROUND
}
/// Where a lead goes into a neck: from behind, a little above its end.
const PORT: Vec3 = Vec3::new(0.0, 0.085, 0.188);
/// Which shell has which of the leads that no living one has.
const FED: [usize; 3] = [5, 3, 0];
/// Where the two hang that are still looking.
const LOOSE: [P3; 2] = [[0.460, 0.930, -0.190], [-0.440, 1.010, -0.150]];

fn build(k: &mut Bench, s: &Spec) {
    let poor = s.variant == 1;
    let black = s.house == 1;
    // ---- what it lies on: rust, wire, what has come off
    k.lathe([0.02, 0.0, -0.06], [0.0, 1.0, 0.0], &[[0.90, 0.0], [0.78, 0.045], [0.45, 0.110], [0.0, 0.150]], 11, S::NEST.lit(0.55));
    for (i, (x, y, z, a)) in [(-0.62f32, 0.055f32, -0.62f32, 20.0f32), (0.80, 0.055, -0.52, 70.0), (0.66, 0.06, 0.50, 130.0), (-0.50, 0.06, 0.60, 40.0), (0.16, 0.05, -0.90, 95.0), (-0.86, 0.05, -0.14, 10.0), (0.06, 0.075, 0.80, 60.0), (-0.34, 0.075, -0.74, 150.0)].into_iter().enumerate() {
        let m = [S::PLATE_DARK, S::IRON, S::SHELL.rust(0.3, 4.0), S::PLATE_RUST, S::ENAMEL_GREEN, S::IRON, S::RUSTED, S::SHELL.rust(0.1, 4.0)][i];
        k.cube_r([x, y, z], [0.20 + 0.03 * (i % 3) as f32, 0.014, 0.11 + 0.03 * (i % 2) as f32], [9.0 - 5.0 * (i % 4) as f32, a, 8.0], m);
    }
    for (i, p) in [[[-0.88f32, 0.02f32, -0.55f32], [-0.55, 0.08, -0.86], [-0.12, 0.05, -0.93], [0.24, 0.02, -0.90]], [[0.92, 0.02, -0.20], [0.92, 0.10, 0.20], [0.62, 0.09, 0.66], [0.30, 0.02, 0.86]], [[-0.94, 0.02, 0.10], [-0.76, 0.12, 0.44], [-0.52, 0.06, 0.78], [-0.20, 0.02, 0.86]]].into_iter().enumerate() {
        k.pipe(&p, [0.014, 0.020, 0.011][i], 5, [S::HOSE, S::SINEW_DARK, S::COPPER][i]);
    }
    k.block([0.0, 0.0, -0.05], [1.62, 0.62, 1.40]);
    // ---- the castings, each made once
    let kinds: [Cast; 5] = [doll(k, 0), screen(k), skull(k), helmet(k), doll(k, 1)];
    for (c, at, deg) in UNDER { k.put_at(&kinds[c], at, deg); }
    for (n, (at, deg)) in SHELLS.into_iter().enumerate() {
        let c = &kinds[[0usize, 2, 4, 1, 3, 4, 2, 1, 3][n]];
        k.part_r(&format!("shell{n}"), at, deg, |k| { k.put(c, Affine3A::IDENTITY); if n > 0 { k.socket(&format!("shell.{}", n - 1), [0.0; 3], [0.0, 1.0, 0.0]); } });
    }
    // the lids of the one in front
    let shell = |k: &Bench, n: usize| k.bones.iter().position(|b| b.name == format!("shell{n}")).expect("it has just been made") as Id;
    let first = shell(k, 0);
    for (i, q) in [1.0f32, -1.0].into_iter().enumerate() {
        k.on(first, |k| k.part(&format!("eyelid{i}"), [q * 0.0700, 0.2350, -0.1790], |k| { k.loft(&[([0.0, 0.002, 0.004], [0.094, 0.010], 3.0), ([0.0, -0.050, -0.006], [0.094, 0.012], 3.0), ([0.0, -0.098, -0.001], [0.082, 0.009], 2.6)], [0.0, -1.0, 0.0], 7, S::SHELL.rust(0.06, 3.0).lit(0.90)); k.cube([0.0, -0.100, -0.006], [0.070, 0.006, 0.010], S::BLACK_IRON); }));
    }
    // and the water that stands between them, where one lies with its chin up
    k.part("pool", [-0.300, 0.255, -0.300], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.110, 0.0], [0.0, 0.002]], 7, S::GLASS); });
    // ---- those who are somebody: there is nothing to hold them but the ring that is still on their necks
    let seats: Vec<Id> = LAIN.into_iter().enumerate().map(|(n, (at, deg))| {
        let b = k.bone_r(&format!("seat{n}"), at, deg);
        k.on(b, |k| {
            // (it goes where they go)
            k.part(&format!("stump{n}"), [0.0; 3], |k| {
            k.lathe([0.0, -0.055, 0.0], [0.0, 1.0, 0.0], &[[0.050, 0.0], [0.082, 0.014], [0.090, 0.030], [0.074, 0.046], [0.060, 0.050]], 8, if black { S::BLACK_IRON } else { S::IRON });
            for (i, a) in [0.4f32, 2.1, 3.7, 5.2].into_iter().enumerate() { let l = 0.05 + 0.03 * ((i + n) % 3) as f32; k.gut(&[(Vec3::new(a.sin() * 0.036, -0.040, a.cos() * 0.036), 0.007), (Vec3::new(a.sin() * 0.050, -0.040 - l * 0.6, a.cos() * 0.050), 0.006), (Vec3::new(a.sin() * 0.085, -0.040 - l, a.cos() * 0.070), 0.002)], 4, [S::COPPER, S::SINEW, S::HOSE, S::SINEW_DARK][(i + n) % 4]); }
            });
            k.socket(&format!("neck.{n}"), [0.0; 3], [0.0, 1.0, 0.0]);
        });
        b
    }).collect();
    // ---- what stands over them: an iron ring, on four legs with their knees out
    let iron = if poor { S::RUSTED } else { S::BLACK_IRON };
    let [_, ry, rz] = RING;
    k.gut(&(0..=14).map(|i| (on_ring(i as f32 / 14.0 * 360.0), 0.021)).collect::<Vec<_>>(), 5, iron);
    for (x, z, n) in [(0.84f32, -0.66f32, 0), (-0.86, -0.62, 1), (0.82, 0.68, 2), (-0.80, 0.70, 3)] {
        let bent = if n == 1 { 0.90 } else { 1.0 };
        let r = Vec3::new(x.signum() * 0.707, 0.0, z.signum() * 0.707) * ROUND + Vec3::new(0.0, ry, rz);
        k.gut(&[(Vec3::new(x, 0.0, z), 0.034), (Vec3::new(x * 1.04, 0.34, z * 1.04), 0.022), (Vec3::new(x * 1.06 * bent, 0.92, z * 0.96), 0.027), (Vec3::new(x * 0.80 * bent, 1.34, z * 0.78), 0.023), (r + Vec3::new(x * 0.10, 0.085, z * 0.10), 0.024), (r + Vec3::new(0.0, 0.005, 0.0), 0.026)], 6, iron);
        k.tube([x * 1.06 * bent - 0.036, 0.92, z * 0.96], [x * 1.06 * bent + 0.036, 0.92, z * 0.96], 0.037, 7, S::STEEL);
        k.talon([x, 0.05, z], [x.signum() * 0.7, -0.45, z.signum() * 0.7], [0.0, -1.0, 0.0], 0.16, 0.026, iron);
        k.gut(&[(Vec3::new(x * 1.06 * bent, 0.95, z * 0.96), 0.006), (Vec3::new(x * 0.92 * bent, 1.12, z * 0.84), 0.010), (Vec3::new(x * 0.78 * bent, 1.31, z * 0.76), 0.005)], 4, S::SINEW_DARK);
    }
    // where the current comes from: a box on a leg, with a wheel in it that counts what they use
    k.cube([-0.800, 0.985, 0.600], [0.150, 0.210, 0.110], if black { S::PLATE_DARK } else { S::ENAMEL_GREEN.rust(0.25, 4.0) }).band(F::Front, 0.2, 0.06, S::OIL);
    k.tube([-0.800, 1.055, 0.540], [-0.800, 1.055, 0.532], 0.044, 8, S::GLASS);
    k.pipe(&[[-0.800, 0.88, 0.62], [-0.84, 0.50, 0.70], [-0.80, 0.10, 0.80], [-0.55, 0.02, 0.88]], 0.017, 6, S::HOSE);
    k.pipe(&[[-0.800, 1.09, 0.62], [-0.72, 1.32, 0.56], [-0.42, 1.46, 0.36], [-0.29, 1.44, 0.315]], 0.017, 6, S::HOSE);
    // a tin lamp on the ring, so that one can see what one buys
    k.part("lamp", (on_ring(0.0) + Vec3::Y * 0.015).into(), |k| {
        k.lathe([0.0, 0.060, 0.0], [0.0, -1.0, 0.15], &[[0.018, 0.0], [0.030, 0.020], [0.075, 0.062], [0.080, 0.070]], 8, if black { S::BLACK_IRON } else { S::ENAMEL_GREEN.rust(0.2, 4.0) });
        k.lathe([0.0, 0.010, 0.008], [0.0, -1.0, 0.15], &[[0.030, 0.0], [0.026, 0.026], [0.008, 0.038]], 7, if black { S::LAMP_RED } else { S::LAMP_AMBER });
        k.lamp([0.0, -0.09, 0.03], if black { [1.0, 0.20, 0.12] } else { [1.0, 0.62, 0.26] }, 2.2);
    });
    // four that somebody has put in and forgotten
    for (i, (deg, to)) in [(82.0f32, [-0.600f32, 0.36f32, -0.05f32]), (-82.0, [0.560, 0.33, 0.06]), (-122.0, [0.36, 0.30, 0.52]), (126.0, [-0.30, 0.32, 0.55])].into_iter().enumerate() {
        let (a, b) = (on_ring(deg), Vec3::from(to));
        let m = (a + b) * 0.5 + Vec3::new(a.x * 0.32, -0.06, 0.06 + a.z * 0.2);
        k.gut(&[(a, 0.013), (a - Vec3::Y * 0.24 + Vec3::new(a.x * 0.10, 0.0, 0.0), 0.011), (m, 0.012), (b + Vec3::Y * 0.10, 0.011), (b, 0.014)], 5, [S::HOSE, S::SINEW, S::SINEW_DARK, S::HOSE][i]);
        k.tube([a.x, a.y - 0.050, a.z], [a.x, a.y + 0.030, a.z], 0.024, 6, S::STEEL);
    }
    // ---- the leads: three have found somebody, three have found nobody, and two are still looking
    for i in 0..LEADS {
        let (on, lies) = match i { 0..=2 => (seats[i], Some(LAIN[i])), 3..=5 => (shell(k, FED[i - 3]), Some(SHELLS[FED[i - 3]])), _ => (crate::kit::BASE, None) };
        let at: P3 = if i < 6 { PORT.into() } else { LOOSE[i - 6] };
        let r = if i % 3 == 2 { 0.0105 } else { 0.0150 };
        let e = k.on(on, |k| k.part_r(&format!("tip.end{i}"), at, if i < 6 { [0.0; 3] } else { [70.0, 0.0, 0.0] }, |k| {
            // (its pins point along -z; the hose leaves behind it)
            k.tube([0.0, 0.0, -0.036], [0.0, 0.0, 0.006], r * 0.55, 5, S::BRASS);
            k.lathe([0.0; 3], [0.0, 0.0, 1.0], &[[r * 1.30, 0.0], [r * 1.40, 0.014], [r * 1.00, 0.034]], 6, S::STEEL);
        }));
        let a = on_ring(FROM[i]);
        k.tube([a.x, a.y - 0.055, a.z], [a.x, a.y + 0.034, a.z], r * 1.7, 6, S::STEEL);
        let to = lies.map_or(Vec3::from(at), |(p, d)| Vec3::from(p) + turn(d) * PORT);
        let long = a.distance(to) * if i < 6 { 1.13 } else { 1.32 } + 0.05;
        gut(k, &format!("lead{i}"), (crate::kit::BASE, (a - Vec3::Y * 0.05).into(), [0.0, -1.0, 0.0]), (e, [0.0, 0.0, 0.030], [0.0, 0.0, 1.0]), long, r, LINKS, 0.5, if i % 3 == 2 { S::SINEW } else { S::HOSE });
    }
}
/// How fine faces are drawn here: they are looked at from near.
const FINE: f32 = 0.5;
/// A doll's head without hair, and without anybody. `n` 1 has had a harder time.
fn doll(k: &mut Bench, n: i32) -> Cast {
    k.cast(|k| {
        let m = S::SHELL.rust(0.10 + 0.16 * n as f32, 5.0).lit(0.88 - 0.10 * n as f32);
        k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.045, 0.0], [0.055, 0.050]], 7, S::BLACK_IRON);
        k.loft(&[([0.0, 0.010, 0.0], [0.24, 0.24], 4.0), ([0.0, 0.040, 0.0], [0.345, 0.340], 5.0), ([0.0, 0.300, 0.0], [0.350, 0.345], 5.0), ([0.0, 0.360, 0.010], [0.250, 0.240], 4.0)], [0.0, 1.0, 0.0], 8, m);
        for q in [-1.0f32, 1.0] { k.tube([q * 0.150, 0.180, 0.01], [q * 0.182, 0.180, 0.01], 0.040, 7, S::STEEL); }
        k.within(Affine3A::from_scale_rotation_translation(Vec3::splat(FINE), Quat::IDENTITY, Vec3::new(0.0, 0.175, -0.166)), |k| {
            k.cube([0.0, 0.0, 0.0], [0.300 / FINE, 0.290 / FINE, 0.020 / FINE], m.run(0.8)).draw(F::Front, |t, d| {
                let (w, h) = (t.w, t.h);
                for q in [-1.0f32, 1.0] {
                    let c = (w as f32 * 0.5 + q * 0.0700 / FINE * 32.0, h as f32 * 0.5);
                    for v in 0..h { for u in 0..w { let e = ((u as f32 + 0.5 - c.0) / 2.9).powi(2) + ((v as f32 + 0.5 - c.1) / 3.5).powi(2); if e < 1.0 { t.put(u, v, [9, 8, 10, 255]); } else if e < 1.55 { t.lift(u, v, -2.4); } } }
                    // what has run out of them
                    let x = c.0 as i32 + if q > 0.0 { 1 } else { -1 };
                    for v in (c.1 + 3.0) as i32..(c.1 + 3.0) as i32 + d.int(3, 6) { t.lift(x, v, -3.4); }
                    for i in 0..2 { t.put((c.0 + q * 3.0) as i32 + i, h * 7 / 10, [186, 118, 108, 255]); }
                }
                for u in w / 2 - 2..=w / 2 + 1 { t.put(u, h * 8 / 10, [62, 44, 44, 255]); }
                // a crack, from an eye to the rim
                let (mut u, mut v) = (w / 2 + if n == 0 { 6 } else { -5 }, h / 2 - 3);
                while v >= 0 { t.put(u, v, [38, 32, 32, 255]); if d.chance(0.5) { u += 1; } v -= 1; }
                if n == 1 { for v in h - 6..h { for u in 0..(h - v) + 1 { t.put(u, v, [20, 17, 17, 255]); } } }
            });
        });
        // holes where hair was
        for (x, z) in [(-0.08f32, -0.06f32), (0.07, -0.03), (0.0, 0.07), (-0.06, 0.08), (0.10, 0.06)] { k.cube([x, 0.361, z], [0.020, 0.010, 0.020], S::BLACK_IRON); }
    })
}
/// A head that was a screen.
fn screen(k: &mut Bench) -> Cast {
    k.cast(|k| {
        let m = S::ENAMEL.rust(0.20, 5.0).lit(0.82);
        k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.06, 0.05]], 7, S::BLACK_IRON);
        k.taper([0.0, 0.015, -0.01], [0.330, 0.250], [0.0, 0.330, -0.01], [0.340, 0.260], m).vents(F::R, [0.05, 0.08], [0.10, 0.02], [0.0, 0.06], [1, 3], [14, 12, 12, 255]);
        k.taper([0.0, 0.050, 0.140], [0.240, 0.100], [0.0, 0.290, 0.140], [0.220, 0.090], S::PLATE_DARK);
        k.within(Affine3A::from_scale_rotation_translation(Vec3::splat(FINE), Quat::IDENTITY, Vec3::new(0.0, 0.185, -0.142)), |k| {
            k.cube([0.0; 3], [0.270 / FINE, 0.220 / FINE, 0.016 / FINE], S::GLASS).draw(F::Front, |t, d| {
                // it was hit once, there, and has been dark since
                let c = (t.w * 2 / 3, t.h * 2 / 5);
                for i in 0..7 { let a = i as f32 * 0.9 + 0.3; let l = d.range(3.0, 9.0); for s in 0..(l * 2.0) as i32 { let r = s as f32 * 0.5; t.put(c.0 + (a.cos() * r) as i32, c.1 + (a.sin() * r) as i32, [128, 150, 146, 255]); } }
                t.rect(c.0 - 1, c.1 - 1, 3, 3, [6, 6, 7, 255]);
            });
        });
        k.cube([0.10, 0.045, -0.143], [0.050, 0.016, 0.012], S::BLACK_IRON);
    })
}
/// What is under a shell: a frame, two lenses, teeth.
fn skull(k: &mut Bench) -> Cast {
    k.cast(|k| {
        k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.045, 0.0], [0.060, 0.030], [0.045, 0.060]], 7, S::STEEL);
        k.loft(&[([0.0, 0.110, 0.02], [0.190, 0.200], 3.2), ([0.0, 0.190, 0.01], [0.270, 0.270], 3.4), ([0.0, 0.300, 0.02], [0.260, 0.270], 3.0), ([0.0, 0.350, 0.03], [0.150, 0.160], 2.6)], [0.0, 1.0, 0.0], 8, S::IRON.rust(0.30, 5.0));
        for q in [-1.0f32, 1.0] { k.lathe([q * 0.066, 0.205, -0.100], [0.0, 0.0, -1.0], &[[0.050, 0.0], [0.052, 0.040], [0.036, 0.046]], 8, S::STEEL).clad(F::Ends, S::OIL); k.beam([q * 0.100, 0.150, -0.02], [q * 0.085, 0.045, -0.09], 0.020, 0.024, S::IRON); }
        for (y, n) in [(0.112f32, -1.0f32), (0.050, 1.0)] {
            let arc: Vec<(Vec3, f32)> = (0..7).map(|i| { let a = (i as f32 / 6.0 - 0.5) * 2.5; (Vec3::new(a.sin() * 0.088, y, -a.cos() * 0.105 - 0.015), 0.013) }).collect();
            k.gut(&arc, 5, S::STEEL);
            for i in 0..6 { let a = (i as f32 / 5.0 - 0.5) * 2.0; k.cube([a.sin() * 0.090, y + n * 0.018, -a.cos() * 0.108 - 0.015], [0.020, 0.028, 0.014], S::SHELL.rust(0.2, 3.0)); }
        }
        k.gut(&[(Vec3::new(0.02, 0.30, 0.14), 0.012), (Vec3::new(0.06, 0.20, 0.20), 0.010), (Vec3::new(0.03, 0.06, 0.16), 0.004)], 4, S::COPPER);
    })
}
/// Whoever wore that carried things.
fn helmet(k: &mut Bench) -> Cast {
    k.cast(|k| {
        k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.06, 0.0], [0.07, 0.05]], 7, S::BLACK_IRON);
        k.loft(&[([0.0, 0.015, 0.0], [0.300, 0.300], 4.0), ([0.0, 0.090, 0.0], [0.390, 0.380], 4.5), ([0.0, 0.250, 0.0], [0.380, 0.370], 4.0), ([0.0, 0.340, 0.02], [0.240, 0.250], 3.0)], [0.0, 1.0, 0.0], 8, S::WARNING.into(crate::paint::DARK_RUST, 0.40, 6.0));
        k.cube([0.0, 0.180, -0.186], [0.290, 0.075, 0.020], S::OIL);
        k.cube([0.0, 0.232, -0.190], [0.330, 0.022, 0.040], S::BLACK_IRON);
        for i in 0..5 { k.cube([-0.08 + 0.04 * i as f32, 0.085, -0.190], [0.016, 0.050, 0.012], S::BLACK_IRON); }
        k.tube([0.0, 0.33, 0.02], [0.0, 0.375, 0.02], 0.030, 6, S::BRASS);
    })
}

// ------------------------------------------------------------------------------------------------ what it does by itself

const SHELL: [&str; 9] = ["shell0", "shell1", "shell2", "shell3", "shell4", "shell5", "shell6", "shell7", "shell8"];
const SEAT: [&str; 3] = ["seat0", "seat1", "seat2"];
const STUMP: [&str; 3] = ["stump0", "stump1", "stump2"];
const END: [&str; LEADS] = ["tip.end0", "tip.end1", "tip.end2", "tip.end3", "tip.end4", "tip.end5", "tip.end6", "tip.end7"];
const FIRST: [&str; LEADS] = ["lead0.0", "lead1.0", "lead2.0", "lead3.0", "lead4.0", "lead5.0", "lead6.0", "lead7.0"];
/// Links to a lead.
const LINKS: usize = 9;

/// In the directions of whoever lies there: something that is so in the heap's own.
fn own(n: usize, v: Vec3) -> Vec3 {
    turn(LAIN[n].1).inverse() * v
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let (c, sd) = (n.clock, n.seed as u64);
    let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    // ---- somebody passes, and it settles; that takes no time. It takes a long time until it has forgotten it
    let near = since(n.clocks.near, 0.35, 22.0);
    let rolls = (sd % 9) as usize;
    for (i, w) in SHELL.into_iter().enumerate() {
        let b = rig.bone(w);
        let s = mix(sd ^ i as u64);
        if n.state > 0.5 && i > 0 { p.grow[b as usize] = Vec3::splat(GONE); }
        let g = if s & 1 == 0 { 1.0 } else { -1.0 };
        // (every so often one of them gives by itself)
        let every = 41.0 + (s % 37) as f32;
        let u = (c + (s >> 9) as f32 % 90.0).rem_euclid(every);
        let own = soft(u / 0.25) * (1.0 - soft((u - 6.0) / 9.0));
        let k = near * (0.4 + (s >> 20) as f32 % 0.6) + own * 0.5;
        p.slide(b, Vec3::new(0.0, -0.014 * k, 0.0));
        p.turn(b, Vec3::Z, g * 3.0 * k + if i == rolls { g * 13.0 * near } else { 0.0 });
        p.turn(b, Vec3::X, 2.0 * k * if s & 2 == 0 { 1.0 } else { -1.0 });
    }
    // ---- those who are somebody: they breathe with the leads, look up, and at night all three look at the same thing
    let night = soft((n.clocks.night - 0.45) * 5.0);
    for i in 0..3 {
        let h = &n.heads[i];
        let b = rig.bone(SEAT[i]);
        let s = mix(sd ^ (i as u64 + 20));
        let k = near * (0.5 + 0.5 * (i as f32 * 0.37).fract());
        p.slide(b, own(i, Vec3::NEG_Y) * 0.012 * k);
        if !h.there { p.grow[rig.bone(STUMP[i]) as usize] = Vec3::splat(GONE); continue; }
        if !h.on { p.turn(b, Vec3::X, -5.0); continue; }
        let quiet = soft((h.mute - 0.6) * 5.0);
        let up = (since(n.clocks.near, 0.6, 3.0)).max(night * 0.8) * (1.0 - quiet);
        if let Some(e) = n.eyes {
            // (as far as somebody can turn who has nothing to turn with)
            let d = turn(LAIN[i].1).inverse() * (e - Vec3::from(LAIN[i].0)).normalize_or(Vec3::NEG_Z);
            p.turn(b, Vec3::X, d.y.asin().to_degrees().clamp(-10.0, 10.0) * up);
            p.turn(b, Vec3::Y, (-d.x).atan2((-d.z).max(0.2)).to_degrees().clamp(-11.0, 11.0) * up);
        }
        p.turn(b, Vec3::Z, 0.8 * stir(c * 0.3, s) + 1.5 * soft((h.fear - 0.5) * 3.0) * stir(c * 10.0, s ^ 3));
        // (kindly: whoever lies highest leans, so that the one below has the dry place)
        if i == 2 && h.glad > 0.3 { p.turn(b, Vec3::Z, -11.0 * soft(n.clocks.rain * 3.0)); }
        p.turn(b, Vec3::X, -6.0 * quiet);
    }
    p.grow[rig.bone("pool") as usize] = Vec3::splat((0.25 + 0.95 * soft(n.clocks.rain * 1.5)).max(GONE));
    // ---- the leads
    let stroke = |x: f32| { let x = x.rem_euclid(1.0); let hump = |at: f32, wide: f32| { let d = ((x - at) / wide).abs(); if d < 1.0 { let u = 1.0 - d; u * u * (3.0 - 2.0 * u) } else { 0.0 } }; hump(0.14, 0.13) + 0.55 * hump(0.42, 0.12) };
    for i in 0..LEADS {
        let (e, first) = (rig.bone(END[i]), rig.bone(FIRST[i]) as usize);
        let s = mix(sd ^ (i as u64 + 60) * 0x51);
        let h = if i < 3 { n.heads[i] } else { Mind::default() };
        let fear = soft((h.fear - 0.35) / 0.3);
        // what runs in them: into somebody, steadily; into nobody, every few seconds, to see
        for l in 0..LINKS {
            let back = l as f32 * 0.035;
            let v = if h.awake() { stroke(c * 50.0 / 60.0 - back) * (1.0 - fear) + stroke(c * 110.0 / 60.0 - back) * fear } else if (3..6).contains(&i) { stroke(c * 0.19 + i as f32 * 0.31 - back) * 1.4 } else { 0.25 * stroke(c * 0.33 - back) };
            p.grow[first + l] *= Vec3::new(1.0 + 0.32 * v, 1.0, 1.0 + 0.32 * v);
        }
        let hold = if i < 3 && !h.there { 0.0 } else if i < 6 { 1.0 } else { 0.0 };
        if hold > 0.5 { p.turn(e, Vec3::X, 2.0 * stir(c * 0.7, s)); continue; }
        // ---- a lead with nothing in it feels about, as weed does in a current; and lifts itself when somebody is there
        let w = Vec3::new(stir(c * 0.23, s ^ 1) * 0.17, stir(c * 0.29, s ^ 2) * 0.10 + 0.05, stir(c * 0.21, s ^ 3) * 0.13);
        let mut at = w;
        if i < 3 { at = own(i, w + Vec3::new(0.0, 0.10, 0.02)); }
        let look = since(n.clocks.near, 0.8, 3.0);
        p.slide(e, at + if i < 3 { Vec3::ZERO } else { Vec3::new(0.0, 0.10, -0.05) * look });
        p.turn(e, Vec3::X, 24.0 * stir(c * 0.4, s ^ 4) - 58.0 * look * if i < 3 { 0.0 } else { 1.0 });
        p.turn(e, Vec3::Y, 40.0 * stir(c * 0.31, s ^ 5));
    }
    // ---- its lamp says that there is current. Nobody has asked for whom
    let l = rig.lamps.iter().position(|l| l.bone == rig.bone("lamp")).unwrap_or(0);
    p.lamp[l] = 0.35 + 0.35 * night + 0.30 * stroke(c * 50.0 / 60.0);
}

// ------------------------------------------------------------------------------------------------ what is asked of it

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let n = (j.place as usize).min(2);
    let j = &Job { place: n as u8, ..*j };
    sits(&mut s, rig);
    let m = mind(j);
    let k = s.dice.range(0.86, 1.18);
    match MAKE.options.get(j.option as usize).map_or("", |o| o.id) {
        "in" => lands(&mut s, rig, n, j, &m, k, false),
        "thrown" => lands(&mut s, rig, n, j, &m, k, true),
        "out" => pulled(&mut s, rig, n, j, k, false),
        "torn" => pulled(&mut s, rig, n, j, k, true),
        "dark" => dark(&mut s, rig, n, k),
        "wake" => wakes(&mut s, rig, n, &m, k),
        "mend" => mended(&mut s, rig, n, j, k),
        "wiped" => wiped(&mut s, rig, n, j, &m),
        "look" => look(&mut s, rig, j, k),
        _ => {
            let t = settles(&mut s, rig, 0.1, 1.0, None);
            s.deed(0.5, Deed::Serve(0));
            // (now and then the one on top says something about it to those below)
            if awake(j) && s.dice.chance(0.4) { s.say(0.9, Voice::Head, "settle"); }
            s.end(t.max(1.4));
        }
    }
    s.done()
}
/// It gives: each a little, one after another, from wherever it began; and something rolls a hand's breadth, and back against the next. Says when it is quiet.
fn settles(s: &mut Score, rig: &Rig, t: f32, much: f32, from: Option<usize>) -> f32 {
    let mut order: Vec<usize> = (0..9).collect();
    s.dice.shuffle(&mut order);
    if let Some(n) = from { let a = Vec3::from(LAIN[n].0); order.sort_by(|x, y| Vec3::from(SHELLS[*x].0).distance(a).total_cmp(&Vec3::from(SHELLS[*y].0).distance(a))); }
    let rolls = order[s.dice.below(4)];
    let mut end = t;
    for (i, w) in order.into_iter().take(s.dice.int(5, 9) as usize).enumerate() {
        let b = rig.bone(SHELL[w]);
        let u = t + 0.045 * i as f32 + s.dice.range(0.0, 0.05);
        let far = much * s.dice.range(0.4, 1.0) * (1.0 - 0.07 * i as f32);
        let g = s.dice.sign();
        s.go(b, Dof::Y, u, 0.10, -0.022 * far, Ease::Drop);
        s.go(b, Dof::Y, u + 0.10, 0.08, -0.012 * far, Ease::Out);
        s.go(b, Dof::Y, u + 0.18, 0.09, -0.018 * far, Ease::Drop);
        let e = s.go(b, Dof::RZ, u, if w == rolls { 0.55 } else { 0.24 }, g * if w == rolls { 24.0 } else { 4.0 } * far, if w == rolls { Ease::Soft } else { Ease::Out });
        let e = if w == rolls { s.go(b, Dof::RZ, e, 0.35, g * 15.0 * far, Ease::Soft) } else { e };
        s.sound(u + 0.10, "arm.mill.head.plate", Spot::On(b, Vec3::Y * 0.1), 0.26 * far, s.dice.clone().range(0.55, 0.85));
        // (and lies as it lay, long after anybody has looked)
        s.go(b, Dof::Y, e + 0.4, 1.4, 0.0, Ease::Soft);
        s.go(b, Dof::RZ, e + 0.4, 1.4, 0.0, Ease::Soft);
        end = end.max(e);
    }
    s.fx(t + 0.1, 0.5, Fx::Dust, Spot::at([0.1, 0.35, -0.5]), [0.0, 0.6, -0.4], 0.5 * much);
    end
}
/// An end goes there: a place in the heap's own room; its pins look along `way`.
fn reach(s: &mut Score, rig: &Rig, i: usize, t: f32, long: f32, at: Vec3, way: Vec3, e: Ease) -> f32 {
    let b = rig.bone(END[i]);
    let q = &rig.bones[b as usize];
    let on = rig.bones[q.on as usize].rest;
    let x = on * q.rest;
    let d = x.inverse().transform_point3(at);
    // (measured from where it rests, in its own directions: first up or down, and then round)
    let w = x.inverse().transform_vector3(way).normalize_or(Vec3::NEG_Z);
    let (up, about) = (w.y.clamp(-1.0, 1.0).asin().to_degrees(), (-w.x).atan2(-w.z).to_degrees());
    // (a part slides in the directions of what carries it, as it rests there)
    for (f, v) in [(Dof::RX, up), (Dof::RY, about), (Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z)] { s.go(b, f, t, long, v, e); }
    t + long
}
/// The leads that have nothing better to do turn to something that has come: they lift their ends, and look at it.
fn turn_to(s: &mut Score, rig: &Rig, t: f32, at: Vec3, place: usize) -> f32 {
    // (those that hang on that side: none of them goes through somebody else)
    let mut v: Vec<usize> = [&[7usize][..], &[6, 4], &[6, 7]][place].to_vec();
    s.dice.shuffle(&mut v);
    let many = s.dice.int(1, v.len() as i32) as usize;
    let mut e = t;
    for (n, i) in v.into_iter().take(many).enumerate() {
        s.mine(rig.bone(END[i]));
        let side = Vec3::new(s.dice.range(-0.16, 0.16), s.dice.range(0.20, 0.34), s.dice.range(-0.04, 0.16));
        let u = t + 0.10 * n as f32 + s.dice.range(0.0, 0.12);
        let q = reach(s, rig, i, u, 0.34, at + side, -side, *s.dice.clone().pick(&[Ease::Snap, Ease::Stalk]));
        // (it comes nearer; and finds that somebody else was quicker)
        let q = reach(s, rig, i, q + s.dice.clone().range(0.05, 0.3), 0.26, at + side * 0.62, -side, Ease::Stalk);
        e = e.max(q);
        let w = s.dice.range(0.3, 0.9);
        let b = rig.bone(END[i]);
        for f in [Dof::RX, Dof::RY, Dof::X, Dof::Y, Dof::Z] { s.go(b, f, q + w, 0.7, 0.0, Ease::Soft); }
    }
    e
}
/// Where somebody's nape is who lies in that place, in the heap's own room; and which way it looks.
fn nape(n: usize) -> (Vec3, Vec3) {
    let q = turn(LAIN[n].1);
    (Vec3::from(LAIN[n].0) + q * PORT, q * Vec3::Z)
}
/// The lead that is this place's goes in. Says when.
fn takes_hold(s: &mut Score, rig: &Rig, n: usize, t: f32, k: f32) -> f32 {
    let e = rig.bone(END[n]);
    let q = turn(LAIN[n].1);
    // (it feels for the place first)
    let mut t = t;
    for _ in 0..s.dice.int(1, 2) {
        let v = [s.dice.range(-0.07, 0.07), s.dice.range(-0.05, 0.09), 0.06];
        for (f, v) in [(Dof::X, v[0]), (Dof::Y, v[1]), (Dof::Z, v[2])] { s.go(e, f, t, 0.16 * k, v, Ease::Stalk); }
        t += 0.18 * k;
    }
    for (f, v) in [(Dof::X, 0.0), (Dof::Y, 0.0), (Dof::Z, 0.05), (Dof::RX, 0.0), (Dof::RY, 0.0)] { s.go(e, f, t, 0.14, v, Ease::Snap); }
    let t = s.go(e, Dof::Z, t + 0.15, 0.08, 0.0, Ease::Hit);
    s.sound(t, "arm.mill.head.port", Spot::On(e, Vec3::ZERO), 0.55, 0.9);
    s.fx(t, 0.16, Fx::Crackle, Spot::On(e, Vec3::ZERO), (q * Vec3::Z).into(), 0.8);
    swells(s, rig.bone(FIRST[n]), LINKS, t + 0.02, 0.45, 0.7, false);
    t
}

/// One more. It lands, jumps, rolls to where it is going to lie; what is under it gives. The leads turn to it, and one of them has it: from then on it is awake, whether it
/// wanted to be or not.
fn lands(s: &mut Score, rig: &Rig, n: usize, j: &Job, m: &Mind, k: f32, thrown: bool) {
    let who = n as u8;
    let seat = rig.bone(SEAT[n]);
    let e = rig.bone(END[n]);
    s.mine(seat);
    s.mine(e);
    let rest = turn(LAIN[n].1);
    let at = Vec3::from(LAIN[n].0);
    let (hands, turned) = in_hands(rig);
    let here = |v: Vec3, q: Quat| (Spot::On(seat, rest.inverse() * (v - at)), rest.inverse() * q);
    s.perch(who, 0.0, 0.0, hands, turned, Ease::Line);
    s.fight(who, 0.0, 0.1, if m.on { 0.6 } else { 0.0 });
    // (the lead that is going to have it hangs over the place)
    { let q = own(n, Vec3::new(0.10, 0.20, 0.05)); for (f, v) in [(Dof::X, q.x), (Dof::Y, q.y), (Dof::Z, q.z)] { s.set(e, f, v); } }
    // ---- through the air
    let g = s.dice.sign();
    // (whoever is to lie on top comes in under the ring; there is no other way)
    let up = if n == 2 { 0.27 } else if thrown { 0.62 } else { 0.30 };
    let (a, qa) = here(at + Vec3::new(g * 0.06, up, if n == 2 { -0.34 } else { -0.20 }), rest * Quat::from_rotation_z(g * 1.1) * Quat::from_rotation_x(0.7));
    let t = s.perch(who, if thrown { 0.08 } else { 0.25 }, if thrown { 0.26 } else { 0.45 } * k, a, qa, if thrown { Ease::Out } else { Ease::Soft });
    let (b, qb) = here(at + Vec3::new(g * 0.03, 0.05, -0.05), rest * Quat::from_rotation_z(-g * 0.5) * Quat::from_rotation_x(-0.25));
    let t = s.perch(who, t, (2.0 * up / 9.81).sqrt() * 0.9, b, qb, Ease::Drop);
    s.sound(t, "arm.mill.drop", Spot::On(seat, Vec3::ZERO), 0.85, 0.9);
    s.cue(t, What::Jolt(0.12));
    s.cue(t, What::Hurt(0.12));
    s.fx(t, 0.4, Fx::Dust, Spot::On(seat, Vec3::ZERO), [0.0, 1.0, 0.0], 0.7);
    settles(s, rig, t, 1.0, Some(n));
    // it jumps, and rolls, and lies
    let (c, qc) = here(at + Vec3::new(-g * 0.04, 0.10, -0.02), rest * Quat::from_rotation_z(g * 0.35));
    let u = s.perch(who, t, 0.16, c, qc, Ease::Out);
    let u = s.perch(who, u, 0.15, Spot::On(seat, Vec3::new(0.0, 0.004, 0.0)), Quat::from_rotation_z(-g * 0.22), Ease::Drop);
    s.sound(u, "arm.mill.head.plate", Spot::On(seat, Vec3::ZERO), 0.4, 0.7);
    let u = s.perch(who, u, 0.34 * k, Spot::On(seat, Vec3::ZERO), Quat::from_rotation_z(g * 0.10), Ease::Soft);
    let u = s.perch(who, u, 0.30 * k, Spot::On(seat, Vec3::ZERO), Quat::IDENTITY, Ease::Soft);
    // (the other two are pushed; they look)
    for o in 0..3 { if o != n { let b = rig.bone(SEAT[o]); s.go(b, Dof::RZ, t + 0.03, 0.09, g * 4.0, Ease::Out); s.go(b, Dof::RZ, t + 0.14, 0.4, 0.0, Ease::Soft); s.sees(o as u8, t + 0.25, Some(Spot::On(seat, Vec3::Y * 0.2))); } }
    // ---- they have heard it
    let (np, _) = nape(n);
    turn_to(s, rig, t + 0.22, np, n);
    let at_ = takes_hold(s, rig, n, (t + 0.55 * k).max(u - 0.22 * k), k);
    s.deed(at_, Deed::Serve(0));
    // ---- and it is awake
    if j.grade > 0 && (m.on || thrown) {
        s.power(who, at_, 0.0, Some(2.0));
        s.power(who, at_ + 0.12, 0.3, Some(1.0));
        s.power(who, at_ + 0.6, 0.02, None);
        s.shows(who, at_ + 0.02, 0.12, Feeling::Surprise, 1.0);
        for e in 0..2 { let u = at_ + 0.05 + 0.07 * e as f32; s.lid(who, e, u, 0.05, Some(1.2)); s.lid(who, e, u + 0.16, 0.05, Some(0.1)); s.lid(who, e, u + 0.28, 0.10, Some(1.0)); s.lid(who, e, u + 0.5, 0.02, None); }
        s.go(seat, Dof::RX, at_, 0.07, 8.0, Ease::Out);
        s.go(seat, Dof::RX, at_ + 0.10, 0.4, 0.0, Ease::Soft);
        s.fight(who, at_, 0.1, 0.8);
        if !m.on { s.deed(at_ + 0.05, Deed::Wake); }
        s.say(at_ + 0.35, Voice::Head, if thrown { "thrown" } else { "in" });
        s.sees(who, at_ + 0.4, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO)));
    }
    s.end(at_ + 0.7);
}

/// Pulled out of it. A lead holds on for as long as it is long, and springs back; and the hollow closes. `torn`: all of that at once.
fn pulled(s: &mut Score, rig: &Rig, n: usize, j: &Job, k: f32, torn: bool) {
    let who = n as u8;
    let (seat, e) = (rig.bone(SEAT[n]), rig.bone(END[n]));
    s.mine(seat);
    s.mine(e);
    let on = awake(j);
    let k = if torn { 0.32 } else { k };
    s.fight(who, 0.0, 0.1, if on { 0.6 } else { 0.0 });
    if on { s.sees(who, 0.0, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    let toward = own(n, Vec3::new(0.0, 0.35, -0.94));
    // ---- it gives a little; it does not give; a foot against the ring, and it does
    let mut t = 0.15 * k;
    if !torn {
        for i in 0..s.dice.int(1, 3) {
            let v = toward * (0.030 + 0.020 * i as f32);
            for (f, v) in [(Dof::X, v.x), (Dof::Y, v.y), (Dof::Z, v.z)] { s.go(seat, f, t, 0.18 * k, v, Ease::Out); s.go(seat, f, t + 0.30 * k, 0.22 * k, v * 0.4, Ease::Soft); }
            s.sound(t + 0.1, "arm.mill.strain", Spot::On(seat, Vec3::ZERO), 0.4, 1.2 + 0.1 * i as f32);
            s.cue(t + 0.1, What::Hurt(0.05));
            t += s.dice.range(0.5, 0.75) * k;
        }
    }
    let up = t;
    let v = toward * 0.17;
    for (f, v) in [(Dof::X, v.x), (Dof::Y, v.y), (Dof::Z, v.z)] { s.go(seat, f, t, 0.42 * k, v, Ease::Oil); }
    s.go(seat, Dof::RX, t, 0.42 * k, 10.0, Ease::Soft);
    settles(s, rig, t + 0.1, if torn { 1.0 } else { 0.7 }, Some(n));
    t += 0.42 * k;
    // ---- the lead comes along; it is as long as it is; and lets go
    let long = if torn { 0.08 } else { 0.75 * k };
    let v = toward * 0.30;
    for (f, v) in [(Dof::X, v.x), (Dof::Y, v.y), (Dof::Z, v.z)] { s.go(seat, f, t, long, v, Ease::Oil); }
    if !torn { swells(s, rig.bone(FIRST[n]), LINKS, t, 0.5, 0.6, true); s.sound(t + long * 0.6, "arm.mill.strain", Spot::On(e, Vec3::ZERO), 0.5, 1.5); }
    t += long;
    s.sound(t, "arm.mill.head.draw", Spot::On(e, Vec3::ZERO), 0.6, 0.8);
    s.fx(t, 0.14, Fx::Crackle, Spot::On(e, Vec3::ZERO), [0.0, 0.6, 0.6], 0.8);
    s.fx(t, 1.4, Fx::Oil, Spot::On(e, Vec3::ZERO), [0.0, -1.0, 0.0], 0.4);
    s.cue(t, What::Hurt(if torn { 0.30 } else { 0.10 }));
    // (it springs back to where it came from, and whips)
    let back = own(n, Vec3::new(0.05, 0.26, 0.36)) - toward * 0.30;
    for (f, v) in [(Dof::X, back.x), (Dof::Y, back.y), (Dof::Z, back.z)] { s.go(e, f, t, 0.16, v * 1.25, Ease::Out); s.go(e, f, t + 0.16, 0.24, v * 0.8, Ease::Soft); }
    s.go(e, Dof::RX, t, 0.16, -60.0, Ease::Out);
    s.go(e, Dof::RX, t + 0.2, 0.4, 20.0, Ease::Soft);
    if on { s.power(who, t, 0.0, Some(1.6)); s.power(who, t + 0.05, 0.25, Some(0.7)); s.power(who, t + 0.8, 0.3, Some(1.0)); s.power(who, t + 1.15, 0.02, None); }
    let free = t + if torn { 0.0 } else { 0.10 };
    s.deed(free, Deed::Serve(0));
    let (hands, turned) = in_hands(rig);
    let there = s.perch(who, free, if torn { 0.30 } else { 0.55 * k }, hands, turned, Ease::Soft);
    if on { s.say(free + 0.15, Voice::Head, if torn { "torn" } else { "out" }); }
    // ---- the hollow closes: the others come down into it
    for f in [Dof::X, Dof::Y, Dof::Z, Dof::RX] { s.go(seat, f, free + 0.12, 0.55, 0.0, Ease::Soft); }
    let quiet = settles(s, rig, free + 0.35 * k.max(0.6), 1.0, Some(n));
    for o in 0..3 { if o != n { let b = rig.bone(SEAT[o]); s.go(b, Dof::RZ, free + 0.4, 0.14, s.dice.clone().sign() * 5.0, Ease::Out); s.go(b, Dof::RZ, free + 0.56, 0.5, 0.0, Ease::Soft); s.sees(o as u8, up, Some(Spot::On(seat, Vec3::Y * 0.2))); } }
    // (the lead goes over the place where it was)
    let e_ = own(n, Vec3::new(0.10, 0.16, 0.05));
    for (f, v) in [(Dof::X, e_.x), (Dof::Y, e_.y), (Dof::Z, e_.z)] { s.go(e, f, free + 0.6, 0.7, v, Ease::Stalk); }
    s.end(there.max(quiet).max(free + if torn { 0.7 } else { 1.3 }));
}

/// Put out, by hand: the lead goes on for a beat, and lies still.
fn dark(s: &mut Score, rig: &Rig, n: usize, k: f32) {
    let who = n as u8;
    let seat = rig.bone(SEAT[n]);
    s.mine(seat);
    s.sees(who, 0.02, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO)));
    let t = 0.30 * k;
    s.sound(t, "arm.mill.head.tick", Spot::On(seat, PORT), 0.5, 0.8);
    swells(s, rig.bone(FIRST[n]), LINKS, t + 0.1, 0.8, 0.5, true);
    let last = s.dice.below(2);
    let late = s.dice.range(0.2, 1.0);
    s.power(who, t, 0.0, Some(1.0));
    s.power(who, t + 0.05, 0.7, Some(0.3));
    s.lid(who, 1 - last, t + 0.10, 0.5, Some(0.1));
    s.lid(who, last, t + 0.4 + late, 0.3, Some(0.1));
    s.power(who, t + 0.45 + late, 0.3, Some(0.0));
    s.deed(t + 0.75 + late, Deed::Quiet);
    s.fight(who, t, 0.8, 0.0);
    s.go(seat, Dof::RX, t + 0.3, 1.0, -5.0, Ease::Soft);
    // the others notice: the voice beside them has stopped
    for o in 0..3 { if o != n { s.sees(o as u8, t + 0.6 + late, Some(Spot::On(seat, Vec3::Y * 0.2))); } }
    s.end(t + 1.6 + late);
}
/// And on again. Whoever has been here for a while does not ask where.
fn wakes(s: &mut Score, rig: &Rig, n: usize, m: &Mind, k: f32) {
    let who = n as u8;
    let seat = rig.bone(SEAT[n]);
    s.mine(seat);
    s.set(seat, Dof::RX, -5.0);
    s.fight(who, 0.0, 0.0, 0.0);
    s.power(who, 0.0, 0.0, Some(0.0));
    for e in 0..2 { s.lid(who, e, 0.0, 0.0, Some(0.1)); }
    s.sound(0.1, "arm.mill.head.tick", Spot::On(seat, PORT), 0.5, 1.0);
    let mut t = 0.15;
    for i in 0..s.dice.int(1, 3) { swells(s, rig.bone(FIRST[n]), LINKS, t, 0.45, 0.4 + 0.15 * i as f32, false); t += s.dice.range(0.40, 0.65) * k; let g = s.dice.sign(); s.go(seat, Dof::RZ, t, 0.08, g * 2.5, Ease::Out); s.go(seat, Dof::RZ, t + 0.1, 0.3, 0.0, Ease::Soft); }
    let first = s.dice.below(2);
    let late = s.dice.range(0.1, 0.6) * k;
    s.power(who, t, 0.25, Some(0.6));
    for (e, u) in [(first, t), (1 - first, t + late)] { let mut u = u; for _ in 0..s.dice.int(1, 4) { s.lid(who, e, u, 0.05, Some(0.6)); s.lid(who, e, u + 0.1, 0.05, Some(0.15)); u += 0.2; } s.lid(who, e, u, 0.2, Some(1.0)); s.lid(who, e, u + 0.6, 0.02, None); }
    let t = t + late + 0.4;
    s.power(who, t, 0.2, Some(1.0));
    s.power(who, t + 0.4, 0.02, None);
    s.deed(t, Deed::Wake);
    s.go(seat, Dof::RX, t - 0.1, 0.5, 0.0, Ease::Snap);
    s.fight(who, t, 0.3, 0.4);
    s.sees(who, t + 0.1, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO)));
    if m.mute < 0.9 { s.say(t + 0.4, Voice::Head, "wake"); }
    for o in 0..3 { if o != n { s.sees(o as u8, t, Some(Spot::On(seat, Vec3::Y * 0.2))); } }
    s.end(t + 1.2);
}
/// Somebody has knelt down and sees to it: turned with its nape up; the lead is drawn, its pins scraped, and put in again, until it is warm.
fn mended(s: &mut Score, rig: &Rig, n: usize, j: &Job, k: f32) {
    let who = n as u8;
    let on = awake(j);
    let (seat, e) = (rig.bone(SEAT[n]), rig.bone(END[n]));
    s.mine(seat);
    s.mine(e);
    s.go(seat, Dof::RX, 0.2, 0.9 * k, -24.0, Ease::Oil);
    let lift = own(n, Vec3::new(0.0, 0.05, -0.03));
    for (f, v) in [(Dof::X, lift.x), (Dof::Y, lift.y), (Dof::Z, lift.z)] { s.go(seat, f, 0.2, 0.9 * k, v, Ease::Soft); }
    if on { s.sees(who, 0.3, Some(Spot::at([0.0, 0.0, -1.0]))); }
    let mut t = 1.4 * k;
    let tries = s.dice.int(2, 4);
    for i in 0..tries {
        s.go(e, Dof::RZ, t, 0.2, 60.0, Ease::Notch(2));
        s.go(e, Dof::Z, t + 0.2, 0.2, 0.075, Ease::Out);
        s.sound(t + 0.2, "arm.mill.head.draw", Spot::On(e, Vec3::ZERO), 0.35, 1.0);
        if on { s.power(who, t + 0.25, 0.1, Some(0.6)); }
        for g in 0..s.dice.int(2, 4) { s.sound(t + 0.55 + 0.16 * g as f32, "arm.mill.head.leaf", Spot::On(e, Vec3::ZERO), 0.25, 1.5); }
        t += 1.25 * k;
        s.go(e, Dof::Z, t, 0.12, 0.0, Ease::Hit);
        s.go(e, Dof::RZ, t + 0.12, 0.15, 0.0, Ease::Snap);
        s.fx(t + 0.12, 0.12, Fx::Crackle, Spot::On(e, Vec3::ZERO), [0.0, 0.5, 0.6], 0.6);
        s.cue(t + 0.12, What::Hurt(0.05));
        swells(s, rig.bone(FIRST[n]), LINKS, t + 0.15, 0.4, 0.5, false);
        if on { s.power(who, t + 0.14, 0.0, Some(1.7)); s.power(who, t + 0.24, 0.2, Some(1.0)); let l = s.dice.below(2); if i + 1 < tries { s.lid(who, l, t + 0.15, 0.05, Some(0.0)); s.lid(who, l, t + 0.7, 0.15, Some(1.0)); s.lid(who, l, t + 0.9, 0.02, None); } s.say(t + 0.35, Voice::Head, if i + 1 < tries { "mend.cold" } else { "mend.warm" }); }
        t += s.dice.range(0.7, 1.2) * k;
    }
    if on { s.power(who, t, 0.02, None); }
    s.go(seat, Dof::RX, t, 0.7 * k, 0.0, Ease::Soft);
    for f in [Dof::X, Dof::Y, Dof::Z] { s.go(seat, f, t, 0.7 * k, 0.0, Ease::Soft); }
    s.deed(t + 0.5, Deed::Serve(0));
    if on { s.sees(who, t + 0.5, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); s.say(t + 1.0, Voice::Head, "mend"); }
    let q = settles(s, rig, t + 0.6, 0.4, Some(n));
    s.end(q.max(t + 1.5));
}
/// Somebody goes over that face with a cloth, here. The leads keep away from it.
fn wiped(s: &mut Score, rig: &Rig, n: usize, j: &Job, m: &Mind) {
    let who = n as u8;
    let on = awake(j);
    let seat = rig.bone(SEAT[n]);
    s.mine(seat);
    let long = if j.much > 1.0 { j.much.min(30.0) } else { s.dice.range(5.0, 7.0) };
    for i in [6usize, 7] { let b = rig.bone(END[i]); s.mine(b); s.go(b, Dof::Y, 0.1, 0.6, 0.18, Ease::Soft); s.go(b, Dof::Z, 0.1, 0.6, 0.20, Ease::Soft); s.go(b, Dof::Y, long - 0.6, 0.6, 0.0, Ease::Soft); s.go(b, Dof::Z, long - 0.6, 0.6, 0.0, Ease::Soft); }
    let glad = on && Manner::of(m).kind();
    if on { s.sees(who, 0.0, Some(Spot::Of(user(rig), J::HandR, Vec3::ZERO))); for e in 0..2 { s.lid(who, e, 0.5, 0.02, Some(1.0)); s.lid(who, e, 0.55, 0.25, Some(0.0)); } }
    let (mut t, mut g) = (0.7, s.dice.sign());
    while t < long - 1.0 { let one = s.dice.range(0.35, 0.75); let v = if glad { g * 3.0 } else { -g * 1.6 }; s.go(seat, Dof::RZ, t, one, v, Ease::Soft); s.go(seat, Dof::RY, t, one, -g * 2.5, Ease::Soft); s.sound(t + 0.1, "arm.mill.head.leaf", Spot::On(seat, Vec3::new(0.0, 0.2, -0.2)), 0.12, s.dice.clone().range(0.7, 1.0)); g = -g; t += one * 0.95; }
    s.go(seat, Dof::RZ, t, 0.4, 0.0, Ease::Soft);
    s.go(seat, Dof::RY, t, 0.4, 0.0, Ease::Soft);
    if on { for e in 0..2 { s.lid(who, e, t + 0.2 + 0.2 * e as f32, 0.2, Some(1.0)); s.lid(who, e, t + 0.7, 0.02, None); } s.sees(who, t + 0.3, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); s.say(t + 0.6, Voice::Head, "wiped"); }
    s.deed(t + 0.4, Deed::Serve(0));
    s.end((t + 1.0).max(long));
}

/// Somebody bends down to it. Something runs through a lead into the nearest neck; the head turns; the lids go up; and there is nobody. They fall again.
fn look(s: &mut Score, rig: &Rig, j: &Job, k: f32) {
    let first = rig.bone("shell0");
    let lids = [rig.bone("eyelid0"), rig.bone("eyelid1")];
    s.mine(first);
    for l in lids { s.mine(l); }
    let feeds = 3 + FED.iter().position(|f| *f == 0).unwrap_or(2);
    // ---- it comes down the lead
    let t = s.dice.range(0.25, 0.6) * k;
    let e = swells(s, rig.bone(FIRST[feeds]), LINKS, t, 0.80 * k, 1.1, false);
    s.sound(e - 0.1, "arm.mill.head.gut", Spot::On(first, Vec3::Y * 0.1), 0.35, 0.7);
    s.fx(e - 0.05, 0.12, Fx::Crackle, Spot::On(first, PORT), [0.0, 0.4, 0.8], 0.5);
    // ---- a twitch; and it lifts its face to whoever is there, as far as something lifts it that is not in there
    s.go(first, Dof::RY, e, 0.09, 5.0, Ease::Out);
    s.go(first, Dof::RY, e + 0.10, 0.4, -2.0, Ease::Soft);
    s.go(first, Dof::RX, e + 0.15, 0.80 * k, 13.0, Ease::Notch(3));
    s.go(first, Dof::Y, e + 0.15, 0.80 * k, 0.018, Ease::Notch(3));
    let up = e + 0.35 * k;
    let g = s.dice.below(2);
    let late = s.dice.range(0.08, 0.5);
    s.go(lids[g], Dof::RX, up, 0.75 * k, -74.0, Ease::Oil);
    s.go(lids[1 - g], Dof::RX, up + late, 0.75 * k, -s.dice.clone().range(44.0, 74.0), Ease::Oil);
    s.sound(up, "arm.mill.head.leaf", Spot::On(first, Vec3::new(0.0, 0.2, -0.18)), 0.2, 0.6);
    let open = up + late + 0.75 * k;
    s.deed(open.max(1.6), Deed::Serve(0));
    s.cue(open, What::Dread(0.10));
    // ---- the others know that it does that
    let who = s.dice.below(3);
    s.say(open + 0.2, Voice::Head, "look");
    for o in 0..3 { s.sees(o as u8, up + 0.1 * o as f32, Some(if o == who { Spot::Of(user(rig), J::Face, Vec3::ZERO) } else { Spot::On(first, Vec3::Y * 0.2) })); }
    let hold = s.dice.range(0.5, 1.3) * (0.8 + 0.5 * j.cruel);
    // ---- and they fall
    let t = open + hold;
    for (i, l) in [g, 1 - g].into_iter().enumerate() { let u = t + s.dice.range(0.0, 0.3) * i as f32; s.go(lids[l], Dof::RX, u, 0.16, 0.0, Ease::Drop); s.sound(u + 0.15, "arm.mill.head.tick", Spot::On(first, Vec3::new(0.0, 0.2, -0.18)), 0.2, 0.6); }
    s.go(first, Dof::RX, t + 0.05, 0.22, -3.0, Ease::Drop);
    s.go(first, Dof::RX, t + 0.28, 0.4, 0.0, Ease::Soft);
    s.go(first, Dof::Y, t + 0.05, 0.22, 0.0, Ease::Drop);
    s.go(first, Dof::RY, t + 0.1, 0.4, 0.0, Ease::Soft);
    s.end(t + 0.9);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lead finds everybody. Whoever is thrown on to it switched off is awake from then on, whether they wanted to be or not.
    #[test]
    fn whoever_is_thrown_on_to_it_wakes_up_there() {
        let spec = Spec::default();
        let rig = MAKE.bones(&spec);
        for seed in 0..18u64 {
            let mind = Mind { there: true, on: false, class: (seed % 5) as u8, ..Default::default() };
            let s = (MAKE.score)(&rig, &spec, &Job { option: MAKE.option("thrown").unwrap(), seed, place: (seed % 3) as u8, has: 1, tall: 1.65, grade: 2, mind, ..Default::default() });
            let at = |d: Deed| s.cues.iter().find(|c| c.what == What::Deed(d)).map(|c| c.t);
            assert!(at(Deed::Wake).is_some_and(|t| t >= at(Deed::Serve(0)).expect("it serves")), "{seed}: it is still dark");
        }
    }
    /// Somebody looks closely; it opens its lids; there is nobody; and they fall again.
    #[test]
    fn it_opens_its_lids_and_shuts_them_again() {
        let spec = Spec::default();
        let rig = MAKE.bones(&spec);
        let lids = [rig.bone("eyelid0"), rig.bone("eyelid1")];
        for seed in 0..18u64 {
            let s = (MAKE.score)(&rig, &spec, &Job { option: MAKE.option("look").unwrap(), seed, has: 1, tall: 1.65, grade: 3, awake: true, ..Default::default() });
            let t = s.cues.iter().find(|c| c.what == What::Deed(Deed::Serve(0))).expect("it serves").t;
            for l in lids { assert!(s.now(l, Dof::RX, 0.0) == 0.0 && s.now(l, Dof::RX, t) < -40.0 && s.now(l, Dof::RX, s.long) == 0.0, "{seed}"); }
        }
    }
}
