//! The question post: one asks it the way. A black case as narrow at the shoulders as something that has been standing for a long time, a cowl round the head like a snake's,
//! and out of its back, over the roof, an arm that ends in a single finger. The finger tells the truth. In its breast is a map behind iron, and a needle that has gone the
//! same ways so often that they can be felt.
//!
//! `Job::at`: where that really is which has been asked for, in its own room, however far.

use super::head_rack::little_spine;
use super::throat::{alive, awake, in_hands, mind, shared, throat_in, user, with_shared, Limb, Manner, Mood, Throat};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::J;
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};

const fn one(id: &'static str, name: &'static str, about: &'static str) -> Choice {
    Choice { id, name, about, takes: takes::HEAD }
}
pub const MAKE: Make = Make {
    id: "post",
    name: "question post",
    sort: Sort::Head,
    room: [0.875, 0.75, 2.56],
    options: with_shared![
        one("way", "Ask the way", "It points. It is always right."),
        one("hour", "Ask the time", "Beaten out on the iron with one finger."),
        one("map", "Look at the map", "The needle goes to where you are, and taps."),
        one("lost", "Something it does not know", "Once round the whole horizon; and then it is laid on its own head."),
        one("twice", "Ask again", "The finger is there before the question."),
        one("always", "Is it always like this?", "It lifts, and thinks better of it."),
        Choice { id: "empty", name: "Ask, and there is nobody", about: "It points at the ground.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [1.42, 27.0, 5.0, 4.0],
};
/// What may be said there.
#[rustfmt::skip]
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "way", temper: Temper::Any, text: "There. As far as it takes." },
    Line { who: Voice::Head, about: "way", temper: Temper::Any, text: "That way. It is always right. I have tried to point wrong, and it won't." },
    Line { who: Voice::Head, about: "way", temper: Temper::Pleads, text: "That way. You will come back, if it isn't? It is, though." },
    Line { who: Voice::Head, about: "way", temper: Temper::Fights, text: "There. You have eyes. You have legs." },
    Line { who: Voice::Head, about: "way", temper: Temper::Talks, text: "There. I have sent eleven people that way, and two of them have come back to say thank you." },
    Line { who: Voice::Head, about: "way", temper: Temper::Fond, text: "That way. Mind yourself; it gets dark there before it does here." },
    Line { who: Voice::Head, about: "way", temper: Temper::Numb, text: "There." },
    Line { who: Voice::Head, about: "way.corner", temper: Temper::Any, text: "And there the other way. That is where they all go wrong." },
    Line { who: Voice::Head, about: "way.corner", temper: Temper::Any, text: "At that corner. They come back, and shout at me, and it was that corner." },
    Line { who: Voice::Head, about: "way.corner", temper: Temper::Pleads, text: "And there the other way. I did say so? Tell them that I said so." },
    Line { who: Voice::Head, about: "hour", temper: Temper::Any, text: "It does the counting. I only listen." },
    Line { who: Voice::Head, about: "hour", temper: Temper::Pleads, text: "As late as that? Then there will not be anybody else today." },
    Line { who: Voice::Head, about: "hour", temper: Temper::Talks, text: "One hears oneself getting older. Every hour, on the hour." },
    Line { who: Voice::Head, about: "hour", temper: Temper::Fond, text: "You have time. You have a little time." },
    Line { who: Voice::Head, about: "map", temper: Temper::Any, text: "You are here. So am I." },
    Line { who: Voice::Head, about: "map", temper: Temper::Any, text: "Here. It is worn through, just here." },
    Line { who: Voice::Head, about: "map", temper: Temper::Pleads, text: "This is us. I have looked for a way out of it as well. There are only the streets." },
    Line { who: Voice::Head, about: "map", temper: Temper::Talks, text: "Whoever asks, it goes there first. I could find it in my sleep: here. Here. Here." },
    Line { who: Voice::Head, about: "map", temper: Temper::Numb, text: "Here." },
    Line { who: Voice::Head, about: "map.there", temper: Temper::Any, text: "I should like to go there." },
    Line { who: Voice::Head, about: "map.there", temper: Temper::Any, text: "Somebody said that there are trees, there." },
    Line { who: Voice::Head, about: "map.there", temper: Temper::Fond, text: "If you ever get as far as this, would you come back, and say what it's like?" },
    Line { who: Voice::Head, about: "lost", temper: Temper::Any, text: "I don't know that. I can only say what I have been told." },
    Line { who: Voice::Head, about: "lost", temper: Temper::Any, text: "I have never heard of it. I hear everything that is said here." },
    Line { who: Voice::Head, about: "lost", temper: Temper::Any, text: "No. Is it far? I should like to know, when you have found it." },
    Line { who: Voice::Head, about: "lost", temper: Temper::Pleads, text: "I don't know it. You won't tell them that I didn't know it?" },
    Line { who: Voice::Head, about: "lost", temper: Temper::Fights, text: "No. Look for it yourself. You can turn pages." },
    Line { who: Voice::Head, about: "lost", temper: Temper::Talks, text: "There is no such place; or there is, and nobody has told the needle. It would have gone there." },
    Line { who: Voice::Head, about: "lost", temper: Temper::Fond, text: "I don't know that one. I am sorry. You look as if it mattered." },
    Line { who: Voice::Head, about: "lost", temper: Temper::Numb, text: "No." },
    Line { who: Voice::Head, about: "twice", temper: Temper::Any, text: "As I said. It is still there." },
    Line { who: Voice::Head, about: "twice", temper: Temper::Any, text: "The same way as before. It has not moved." },
    Line { who: Voice::Head, about: "twice", temper: Temper::Any, text: "There. You were looking at my hand, and not where it points." },
    Line { who: Voice::Head, about: "twice", temper: Temper::Pleads, text: "The same. I didn't say it wrong? I did not say it wrong." },
    Line { who: Voice::Head, about: "twice", temper: Temper::Fights, text: "There. There. There." },
    Line { who: Voice::Head, about: "twice", temper: Temper::Talks, text: "They all ask twice. I don't believe any more that it is the way that they are not sure of." },
    Line { who: Voice::Head, about: "twice", temper: Temper::Fond, text: "Still there. Go on. I'll point until you are round the corner." },
    Line { who: Voice::Head, about: "twice", temper: Temper::Numb, text: "There." },
    Line { who: Voice::Head, about: "always", temper: Temper::Any, text: "Always. It is louder on Fridays." },
    Line { who: Voice::Head, about: "always", temper: Temper::Any, text: "Yes. No. There used to be a tree." },
    Line { who: Voice::Head, about: "always", temper: Temper::Any, text: "I could not say. I have only ever been here." },
    Line { who: Voice::Head, about: "always", temper: Temper::Pleads, text: "Nobody has ever asked me that. Must you go?" },
    Line { who: Voice::Head, about: "always", temper: Temper::Fights, text: "Stand here for a night, and see." },
    Line { who: Voice::Head, about: "always", temper: Temper::Talks, text: "At four the lamps go out, and then for an hour there is nothing to point at." },
    Line { who: Voice::Head, about: "always", temper: Temper::Fond, text: "It is better when somebody asks." },
    Line { who: Voice::Head, about: "always", temper: Temper::Numb, text: "Yes." },
];
/// Where the neck ends, and how far it comes out to look at somebody.
const NECK: P3 = [0.0, 1.325, 0.0125];
const OUT: f32 = 0.18;
/// The shoulder of the arm, and where the root of the finger is when it lies on the roof, beside the letter.
const SHOULDER: Vec3 = Vec3::new(0.0, 2.048, 0.285);
const LIES: Vec3 = Vec3::new(0.105, 2.165, 0.125);
/// The middle of the map: that is here. And how far it goes each way.
const HERE: P3 = [0.0, 0.670, -0.2425];
const WIDE: [f32; 2] = [0.165, 0.185];

struct Dress { bone: Stuff, case: Stuff, edge: Stuff, pin: Stuff, paper: Stuff, lamp: Stuff, glow: [f32; 3], sign: Stuff }
fn dress(s: &Spec) -> Dress {
    let poor = s.variant == 1;
    if s.house == 1 { Dress { bone: S::BLACK_IRON, case: S::PLATE_DARK, edge: S::BLACK_IRON, pin: S::STEEL, paper: S::ENAMEL.lit(0.78).rust(0.0, 4.0), lamp: S::LAMP_COLD, glow: [0.62, 0.82, 1.0], sign: S::LAMP_RED } }
    else { Dress { bone: S::BONE, case: if poor { S::PLATE_RUST } else { S::PLATE_DARK }, edge: S::BLACK_IRON, pin: S::BRASS, paper: S::ENAMEL.rust(0.0, 4.0), lamp: S::LAMP_AMBER, glow: [1.0, 0.74, 0.40], sign: S::LAMP_COLD } }
}

/// How wide the cowl is so high up, from the middle of the neck.
fn cowl(y: f32) -> f32 {
    let p = [(1.06f32, 0.175f32), (1.20, 0.270), (1.40, 0.335), (1.62, 0.335), (1.84, 0.275), (2.02, 0.155), (2.10, 0.080)];
    for w in p.windows(2) { if y <= w[1].0 { return w[0].1 + (w[1].1 - w[0].1) * ((y - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0); } }
    0.08
}
fn build(k: &mut Bench, s: &Spec) {
    let w = dress(s);
    let poor = s.variant == 1;
    // ---- a foot, and a case that grows narrower the higher it gets
    k.stand([0.0, 0.0, 0.01], [0.86, 0.055, 0.70], S::BLACK_IRON);
    k.stand([0.0, 0.055, 0.02], [0.72, 0.060, 0.58], w.case);
    k.taper([0.0, 0.115, 0.030], [0.60, 0.48], [0.0, 1.050, 0.055], [0.36, 0.33], w.case).panel(F::Sides, 0.05);
    k.block([0.0, 0.0, 0.02], [0.72, 2.10, 0.58]);
    // its edges go up past the shoulders, spread, and come together again over the head: from in front that is all one sees of it at night
    k.both(|k| {
        k.gut(&[(Vec3::new(0.355, 0.03, -0.255), 0.044), (Vec3::new(0.300, 0.48, -0.225), 0.033), (Vec3::new(0.200, 1.02, -0.130), 0.030), (Vec3::new(0.300, 1.28, -0.075), 0.027), (Vec3::new(0.345, 1.55, -0.045), 0.026), (Vec3::new(0.265, 1.86, -0.020), 0.026), (Vec3::new(0.110, 2.055, 0.020), 0.030), (Vec3::new(0.0, 2.105, 0.045), 0.032)], 6, w.edge);
        k.gut(&[(Vec3::new(0.330, 0.03, 0.270), 0.036), (Vec3::new(0.275, 0.52, 0.260), 0.026), (Vec3::new(0.170, 1.06, 0.215), 0.022)], 5, w.edge);
    });
    // ---- the cowl: seven strips of plate, bent forward round whoever is in it
    let rows = [1.06f32, 1.22, 1.42, 1.64, 1.86, 2.02];
    let at = |i: usize, y: f32| { let a = (-104.0 + 208.0 * i as f32 / 7.0f32).to_radians(); let r = cowl(y); Vec3::new(a.sin() * r, y, 0.035 + a.cos() * r * 0.98) };
    for i in 0..7 { for r in rows.windows(2) { if poor && i == 5 && r[0] == 1.42 { continue; } k.quad([at(i, r[1]), at(i, r[0]), at(i + 1, r[0]), at(i + 1, r[1])], None, S::PLATE_DARK); } }
    // ribs over it, that end a little before its edge, in the air
    for (i, y) in [1.20f32, 1.36, 1.52, 1.68, 1.84].into_iter().enumerate() {
        for q in [-1.0f32, 1.0] {
            if poor && i == 1 && q > 0.0 { continue; }
            let p = |deg: f32, dy: f32, dr: f32, r: f32| { let a = deg.to_radians(); let c = cowl(y + dy) + dr; (Vec3::new(q * a.sin() * c, y + dy, 0.035 + a.cos() * c), r) };
            k.gut(&[p(6.0, 0.030, 0.020, 0.022), p(42.0, 0.036, 0.022, 0.020), p(80.0, 0.010, 0.018, 0.016), p(112.0, -0.030, 0.012, 0.011), p(132.0, -0.052, -0.012, 0.0035)], 5, w.bone);
        }
    }
    little_spine(k, &[[0.0, 0.92, 0.245], [0.0, 1.15, 0.300], [0.0, 1.42, 0.390], [0.0, 1.66, 0.392], [0.0, 1.90, 0.320]], [0.0, 0.0, 1.0], 0.115, 0.095, w.bone);
    // ---- what it sits on
    k.lathe([0.0, 1.035, 0.03], [0.0, 1.0, 0.0], &[[0.165, 0.0], [0.150, 0.035], [0.090, 0.060], [0.075, 0.090]], 9, S::IRON);
    k.lathe([0.0, 1.150, 0.135], [0.0, 0.0, 1.0], &[[0.036, 0.0], [0.048, 0.012], [0.048, 0.060], [0.036, 0.075]], 8, w.pin);
    k.tube([0.0, 1.060, 0.17], [0.0, 1.150, 0.17], 0.030, 6, S::IRON);
    let slide = k.bone("slide", NECK);
    k.on(slide, |k| {
        k.gut(&[(Vec3::new(0.0, -0.130, -0.02), 0.040), (Vec3::new(0.0, -0.172, 0.03), 0.034), (Vec3::new(0.0, -0.175, 0.16), 0.027), (Vec3::new(0.0, -0.172, 0.335), 0.032)], 6, w.bone);
        throat_in(k, 0, [0.0; 3], true, s.house);
    });
    // ---- a small lamp in the top of the cowl, and the letter by which one knows it from the other end of the street
    k.part("lamp", [0.0, 1.985, -0.045], |k| { k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, -0.3], &[[0.020, 0.0], [0.046, 0.030], [0.050, 0.050]], 8, S::IRON); k.lathe([0.0, -0.014, -0.013], [0.0, -1.0, -0.3], &[[0.040, 0.0], [0.030, 0.010]], 8, w.lamp); k.lamp([0.0, -0.06, -0.06], w.glow, 1.15); });
    k.part("sign", [0.0, 2.150, -0.045], |k| {
        k.cube([0.0, 0.0, 0.012], [0.130, 0.150, 0.030], S::BLACK_IRON);
        // (drawn finer than the rest, so that it is a letter)
        k.within(Affine3A::from_scale(Vec3::splat(0.32)), |k| { k.cube([0.0, 0.0, -0.016], [0.340, 0.406, 0.030], w.sign).draw(F::Front, |t, _| { let c = [12, 11, 13, 255]; t.rect(0, 0, t.w, 1, c); t.rect(0, t.h - 1, t.w, 1, c); t.rect(0, 0, 1, t.h, c); t.rect(t.w - 1, 0, 1, t.h, c); let q = (t.w - 3) / 2; t.write(q, (t.h - 5) / 2, "?", 1, c); }); });
        k.lamp([0.0, 0.0, -0.10], [0.70, 0.86, 1.0], 0.9);
    });
    k.tube([0.0, 2.075, -0.020], [0.0, 2.095, -0.030], 0.016, 6, S::IRON);
    // ---- the map
    map(k, &w);
    // ---- and what it has been given to show the way with. (Made before the arm: that goes after it)
    let nail = if s.house == 1 { S::BLADE } else { S::STEEL };
    k.part("tip.finger", LIES.into(), |k| {
        k.tube([-0.036, 0.0, 0.0], [0.036, 0.0, 0.0], 0.030, 7, S::STEEL);
        k.gut(&[(Vec3::new(0.0, 0.010, 0.0), 0.028), (Vec3::new(0.0, -0.045, 0.004), 0.023), (Vec3::new(0.0, -0.100, 0.003), 0.021), (Vec3::new(0.0, -0.150, 0.0), 0.026)], 6, w.bone);
        k.gut(&[(Vec3::new(0.0, 0.0, 0.026), 0.005), (Vec3::new(0.0, -0.080, 0.032), 0.009), (Vec3::new(0.0, -0.150, 0.024), 0.004)], 4, S::SINEW);
        k.part("tip.k1", [0.0, -0.152, 0.0], |k| {
            k.tube([-0.028, 0.0, 0.0], [0.028, 0.0, 0.0], 0.023, 7, S::STEEL);
            k.gut(&[(Vec3::ZERO, 0.021), (Vec3::new(0.0, -0.060, 0.003), 0.017), (Vec3::new(0.0, -0.126, 0.0), 0.021)], 6, w.bone);
            k.part("tip.k2", [0.0, -0.128, 0.0], |k| {
                k.tube([-0.023, 0.0, 0.0], [0.023, 0.0, 0.0], 0.018, 7, S::STEEL);
                k.gut(&[(Vec3::ZERO, 0.017), (Vec3::new(0.0, -0.048, 0.002), 0.014), (Vec3::new(0.0, -0.085, -0.002), 0.012)], 6, w.bone);
                k.gut(&[(Vec3::new(0.0, -0.074, -0.006), 0.012), (Vec3::new(0.0, -0.104, -0.008), 0.008), (Vec3::new(0.0, -0.134, -0.001), 0.0012)], 5, nail);
            });
        });
    });
    k.bare = true;
    let a = k.arm("arm", [SHOULDER.x, SHOULDER.y - 0.128, SHOULDER.z + 0.021], [0.0; 3], Size { upper: 0.62, fore: 0.58, heft: 0.085 }, Look::Bone, Tool::Bare(0.03));
    k.bare = false;
    k.at_home(a, [0.0, 0.265, -0.18], [0.0, -0.1, -1.0]);
    k.tube([0.0, 1.84, 0.335], [0.0, 1.925, 0.306], 0.062, 7, S::IRON);
}
/// Paper behind iron. What is drawn on it is not this town; it is some town. The needle knows the way all the same.
fn map(k: &mut Bench, w: &Dress) {
    let [x, y, z] = HERE;
    k.stand([x, y - 0.255, z + 0.045], [0.430, 0.510, 0.080], S::BLACK_IRON);
    const FINE: f32 = 0.30;
    k.within(Affine3A::from_scale_rotation_translation(Vec3::splat(FINE), glam::Quat::IDENTITY, Vec3::new(x, y, z)), |k| {
        let (a, b) = (0.375 / FINE, 0.415 / FINE);
        k.cube([0.0, 0.0, 0.012], [a, b, 0.03], w.paper.run(0.15).grain(0.3).edge(0.0)).draw(F::Front, |t, _| {
            let mut d = Dice::new(0x3A9);
            let ink = [96, 84, 70, 255];
            let (cu, cv) = (t.w / 2, t.h / 2);
            // blocks of houses, with streets between them, and a river that nobody has asked
            let mut us = vec![cu];
            let mut u = cu; while u > 2 { u -= d.int(4, 7); us.push(u); }
            let mut u = cu; while u < t.w - 2 { u += d.int(4, 7); us.push(u); }
            let mut vs = vec![cv];
            let mut v = cv; while v > 2 { v -= d.int(4, 8); vs.push(v); }
            let mut v = cv; while v < t.h - 2 { v += d.int(4, 8); vs.push(v); }
            for v in 1..t.h - 1 { for u in 1..t.w - 1 { if !us.contains(&u) && !vs.contains(&v) && !us.contains(&(u - 1)) { if d.chance(0.93) { t.put(u, v, if (u * 7 + v * 3) % 11 == 0 { [142, 128, 104, 255] } else { [164, 150, 122, 255] }); } } } }
            for v in 0..t.h { let u = (t.w as f32 * 0.78 - v as f32 * 0.42 + (v as f32 * 0.35).sin() * 2.0) as i32; for i in 0..3 { t.put(u + i, v, [86, 106, 112, 255]); } }
            for _ in 0..5 { let (mut u, mut v) = (cu, cv); for _ in 0..d.int(2, 4) { let long = d.int(4, 13); let (du, dv) = *d.pick(&[(1, 0), (-1, 0), (0, 1), (0, -1)]); for _ in 0..long { u += du; v += dv; t.put(u, v, ink); } } }
            t.rect(cu - 1, cv - 1, 3, 3, [150, 34, 24, 255]);
        });
    });
    // two rails, a bar that goes up and down between them, a needle that goes to and fro on it
    for q in [-1.0f32, 1.0] {
        k.tube([x + q * 0.198, y - 0.232, z - 0.022], [x + q * 0.198, y + 0.232, z - 0.022], 0.0075, 5, S::STEEL);
        for v in [-1.0f32, 1.0] { k.cube([x + q * 0.198, y + v * 0.236, z - 0.010], [0.026, 0.026, 0.034], w.pin); }
        // (behind iron, so that nobody helps)
        k.tube([x + q * 0.068, y - 0.262, z - 0.052], [x + q * 0.068, y + 0.262, z - 0.052], 0.0085, 5, S::BLACK_IRON);
    }
    for v in [-1.0f32, 1.0] { k.cube([x, y + v * 0.252, z - 0.030], [0.440, 0.022, 0.056], S::BLACK_IRON); }
    k.part("bar", [x, y, z - 0.022], |k| {
        k.tube([-0.200, 0.0, 0.0], [0.200, 0.0, 0.0], 0.0060, 5, S::STEEL);
        for q in [-1.0f32, 1.0] { k.cube([q * 0.198, 0.0, 0.0], [0.024, 0.030, 0.024], w.pin); }
        k.part("needle", [0.0, 0.0, 0.0], |k| {
            k.cube([0.0, 0.0, 0.0], [0.028, 0.026, 0.024], w.pin);
            k.cone([0.0, 0.0, 0.006], [0.0, -0.010, 0.0205], 0.0055, 0.0010, 5, S::BLADE);
            k.gut(&[(Vec3::new(0.0, 0.010, -0.008), 0.0050), (Vec3::new(0.0, 0.040, -0.016), 0.0045), (Vec3::new(0.0, 0.060, -0.010), 0.0020)], 4, w.bone);
        });
    });
    // a fresh scratch, in three goes; each grows from its root
    for i in 0..3 { k.part(&format!("scratch{i}"), [x, y, z - 0.0036 - 0.0004 * i as f32], |k| { k.cube([0.0, 0.05, 0.0], [0.0105, 0.100, 0.0016], S::ENAMEL_RED.lit(1.7).rust(0.0, 3.0).run(0.0)); }); }
}

// ------------------------------------------------------------------------------------------------ the finger

/// The finger, led by its root: where that is, how far it has been lifted (0 hangs down, 90 points level away from the wall, 180 up) and to which side it is turned. Its arm
/// goes after it.
#[derive(Clone, Copy)]
struct Finger { root: Id, k: [Id; 2], t: f32 }
/// It lies on the roof: a little downwards, a little bent.
const LYING: [f32; 2] = [84.0, 0.0];
const BENT: [f32; 2] = [-7.0, -13.0];
/// Dead, it hangs before it to one side.
const HANGS: Vec3 = Vec3::new(0.300, 1.600, -0.460);
/// Over the brow, like an eave.
const EAVE: Vec3 = Vec3::new(-0.300, 2.010, -0.330);
impl Finger {
    fn of(rig: &Rig) -> Finger {
        Finger { root: rig.bone("tip.finger"), k: [rig.bone("tip.k1"), rig.bone("tip.k2")], t: 0.0 }
    }
    fn mine(self, s: &mut Score) -> Finger {
        for b in [self.root, self.k[0], self.k[1]] { s.mine(b); }
        for d in [Dof::RX, Dof::RY, Dof::X, Dof::Y, Dof::Z] { s.set(self.root, d, 0.0); }
        s.set(self.root, Dof::RX, LYING[0]);
        for i in 0..2 { s.set(self.k[i], Dof::RX, BENT[i]); }
        self
    }
    fn tip(&self) -> Spot {
        Spot::On(self.k[1], Vec3::NEG_Y * 0.13)
    }
    fn to(&mut self, s: &mut Score, at: Vec3, look: [f32; 2], long: f32, e: Ease) {
        let d = at - LIES;
        // (the short way about)
        let was = s.now(self.root, Dof::RY, self.t);
        let yaw = was + (look[1] - was + 180.0).rem_euclid(360.0) - 180.0;
        for (f, v) in [(Dof::RX, look[0]), (Dof::RY, yaw), (Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z)] { s.go(self.root, f, self.t, long, v, e); }
        self.t += long;
    }
    /// The same, with a swing upwards on the way: over the roof, and over whoever stands there.
    fn over(&mut self, s: &mut Score, at: Vec3, look: [f32; 2], long: f32, up: f32, e: Ease) {
        let t = self.t;
        let y = s.now(self.root, Dof::Y, t);
        self.to(s, at, look, long, e);
        let to = at.y - LIES.y;
        s.go(self.root, Dof::Y, t, long * 0.45, y.max(to) + up, Ease::Soft);
        s.go(self.root, Dof::Y, t + long * 0.45, long * 0.55, to, Ease::Soft);
    }
    fn bends(&self, s: &mut Score, t: f32, long: f32, to: [f32; 2], e: Ease) {
        for i in 0..2 { s.go(self.k[i], Dof::RX, t + 0.03 * i as f32, long, to[i], e); }
    }
    fn home(&mut self, s: &mut Score, long: f32) {
        self.bends(s, self.t + long * 0.3, long * 0.6, BENT, Ease::Soft);
        self.over(s, LIES, LYING, long, 0.12, Ease::Soft);
        s.sound(self.t, "arm.mill.head.knuckle", self.tip(), 0.35, 0.8);
    }
}
/// Which way the finger stands that points at something far off, and where its root is then. It is lifted higher the farther that is.
fn points(at: Vec3) -> (Vec3, [f32; 2]) {
    let d = at - SHOULDER;
    let flat = Vec3::new(d.x, 0.0, d.z);
    let far = flat.length();
    let way = flat.normalize_or(Vec3::NEG_Z);
    let up = 3.0 + 31.0 * ((far - 6.0) / 150.0).clamp(0.0, 1.0);
    // (over the roof, if it is before it)
    (SHOULDER + way * 0.93 + Vec3::Y * (0.24 + 0.35 * up.to_radians().sin()), [90.0 + up, (-way.x).atan2(-way.z).to_degrees()])
}

// ------------------------------------------------------------------------------------------------ what it does by itself

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    alive(rig, p, n, 0);
    let (c, sd) = (n.clock, n.seed as u64);
    let h = &n.heads[0];
    let f = Finger::of(rig);
    let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    // ---- the finger lies on the roof and taps, four times, and thinks
    let beat = 5.4 + (sd % 13) as f32 * 0.17;
    let u = (c + (sd % 29) as f32).rem_euclid(beat);
    let tap: f32 = (0..4).map(|i| { let x = (u - 0.29 * i as f32) / 0.24; if (0.0..1.0).contains(&x) { (x * std::f32::consts::PI).sin().powf(0.7) } else { 0.0 } }).sum();
    let mut at = LIES;
    let mut look = LYING;
    let mut bent = [BENT[0] + 3.0 * tap, BENT[1] + 15.0 * tap];
    let mut mix = |k: f32, to: Vec3, l: [f32; 2], b: [f32; 2]| { let k = soft(k); at = at.lerp(to, k); for i in 0..2 { look[i] += (l[i] - look[i]) * k; bent[i] += (b[i] - bent[i]) * k; } };
    // ---- somebody comes by: it lifts a hand's breadth, stands, and lies down again
    let near = since(n.clocks.near, 0.5, 2.0);
    mix(near, LIES + Vec3::new(0.0, 0.055, 0.0), [LYING[0] + 11.0, 3.0 * stir(c * 0.8, sd ^ 1)], [-2.0, -4.0 + 6.0 * stir(c * 1.1, sd ^ 2)]);
    // ---- at night it points at the nearest lamp: that does not move, and neither does it
    let night = (n.clocks.night - 0.5) / 0.2;
    let bearing = ((mix_of(sd) % 300) as f32 - 150.0).to_radians();
    let lamp = Vec3::new(-bearing.sin() * 26.0, 4.0, -bearing.cos() * 26.0);
    let (a, l) = points(lamp);
    if h.awake() { mix(night * (1.0 - near * 0.5), a, [l[0] + 2.0 * stir(c * 0.3, sd ^ 3), l[1] + 1.5 * stir(c * 0.25, sd ^ 4)], [1.5 * stir(c * 0.9, sd ^ 5), 2.0 * stir(c * 1.0, sd ^ 6)]); }
    // ---- in the rain it lies over her like a roof; and whenever she is afraid
    let fear = if h.awake() { (h.fear - 0.5) * 4.0 } else { 0.0 };
    let shy = soft(fear) * 2.0 * stir(c * 11.0, sd ^ 7);
    mix((n.clocks.rain * 3.0).max(fear), EAVE + Vec3::new(0.0, 0.004 * shy, 0.0), [92.0 + shy, -90.0], [-6.0, -10.0 + shy]);
    // ---- looked at, it is drawn in behind the head
    let stare = since(n.clocks.stare, 0.6, 1.6);
    if h.awake() { mix(stare * (1.0 - soft(fear)), Vec3::new(0.0, 2.120, 0.560), [-24.0, 0.0], [-20.0, -34.0]); }
    // ---- whoever has gone quiet does not tap; and with nobody in it, or nobody awake, it hangs
    let dead = if h.awake() { 0.0 } else { 1.0 };
    mix(dead, HANGS + Vec3::new(0.012 * stir(c * 0.3, sd ^ 8), 0.0, 0.010 * stir(c * 0.33, sd ^ 9)), [3.0 + 2.0 * stir(c * 0.27, sd ^ 10), 10.0 * stir(c * 0.13, sd ^ 11)], [9.0, 14.0]);
    p.slide(f.root, at - LIES);
    p.turn(f.root, Vec3::X, look[0]);
    p.turn(f.root, Vec3::Y, look[1]);
    for i in 0..2 { p.turn(f.k[i], Vec3::X, bent[i]); }
    // ---- the needle goes back over an old scratch, lifts, and does another
    let (bar, needle) = (rig.bone("bar"), rig.bone("needle"));
    if h.awake() {
        let long = 9.0;
        let i = (c / long).floor();
        let x = c / long - i;
        let mut d = Dice::new(mix_of(sd ^ (i as i64 as u64).wrapping_mul(0x9E3779B9)));
        let mut d0 = Dice::new(mix_of(sd ^ (i as i64 as u64).wrapping_sub(1).wrapping_mul(0x9E3779B9)));
        let ways = |d: &mut Dice| { let a = [0.0f32, 0.0]; let b = [d.range(-1.0, 1.0) * WIDE[0] * 0.7, a[1]]; let e = [b[0], d.range(-1.0, 1.0) * WIDE[1] * 0.8]; [a, b, e] };
        let (v, was) = (ways(&mut d), ways(&mut d0)[2]);
        let lerp = |a: [f32; 2], b: [f32; 2], k: f32| { let k = soft(k); [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k] };
        let q = if x < 0.25 { lerp(was, v[0], x / 0.2) } else if x < 0.45 { lerp(v[0], v[1], (x - 0.25) / 0.18) } else { lerp(v[1], v[2], (x - 0.45) / 0.25) };
        p.slide(needle, Vec3::X * q[0]);
        p.slide(bar, Vec3::Y * q[1]);
        p.turn(needle, Vec3::X, if x < 0.22 { 16.0 } else { 0.0 });
    }
    for i in ["scratch0", "scratch1", "scratch2"] { p.grow[rig.bone(i) as usize] = Vec3::splat(GONE); }
    // ---- the lamps
    let lamp = |w: &str| rig.lamps.iter().position(|l| l.bone == rig.bone(w)).unwrap_or(0);
    let dusk = soft(n.clocks.night * 1.6);
    p.lamp[lamp("lamp")] = if h.awake() { 0.45 + 0.55 * dusk + 0.4 * near } else { 0.10 } * if stir(c * 7.0, sd ^ 20) > 0.93 { 0.6 } else { 1.0 };
    p.lamp[lamp("sign")] = if h.awake() { 0.35 + 0.65 * dusk } else { 0.12 };
    // ---- (and the arm goes after its finger)
    let tip = Spot::On(f.root, Vec3::Y * 0.020);
    p.reach[rig.arm("arm")] = Some(Reach { from: tip, to: tip, mix: 1.0, arc: Vec3::ZERO, way: (Way::With(f.root, Vec3::NEG_Y), Way::With(f.root, Vec3::NEG_Y), 1.0), roll: 0.0, open: 0.0, shake: Vec3::ZERO });
}
fn mix_of(v: u64) -> u64 {
    mix(v)
}

// ------------------------------------------------------------------------------------------------ what is asked of it

/// What the shared scores have to know of it: the limb is the finger.
struct Shows { f: Finger, slide: Id }
impl Limb for Shows {
    fn lies(&self, s: &mut Score, _: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let live = life > 0.5;
        let mut f = self.f;
        if t <= 0.0 && long <= 0.0 {
            f.mine(s);
            s.mine(self.slide);
            if !live { let d = HANGS - LIES; for (q, v) in [(Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z), (Dof::RX, 3.0)] { s.set(f.root, q, v); } s.set(f.k[0], Dof::RX, 9.0); s.set(f.k[1], Dof::RX, 14.0); }
            return t;
        }
        f.t = t;
        if live { f.home(s, long); } else {
            // (it is laid down in front, and what is in it runs out)
            f.bends(s, t + long * 0.4, long * 0.6, [9.0, 14.0], Ease::Soft);
            f.over(s, HANGS, [3.0, 0.0], long, 0.05, Ease::Soft);
        }
        f.t
    }
    fn tries(&self, s: &mut Score, _: &Rig, t: f32, i: usize) -> f32 {
        // it bends, and stretches as far as it goes, at nothing
        let to = [[-30.0, -46.0], [16.0, 20.0], [-52.0, -20.0], [-12.0, -64.0]][i.min(3)];
        self.f.bends(s, t, 0.16, to, Ease::Snap);
        self.f.bends(s, t + 0.26, 0.36, [9.0, 14.0], Ease::Soft);
        s.sound(t + 0.12, "arm.mill.head.knuckle", self.f.tip(), 0.35, 1.2);
        t + 0.66
    }
    fn at(&self, _: &Rig) -> Spot {
        self.f.tip()
    }
    fn comes(&self, s: &mut Score, _: &Rig, _: &Job, t: f32) -> f32 {
        let long = s.dice.range(0.6, 0.9);
        s.sound(t, "arm.mill.head.bar", Spot::On(self.slide, Vec3::ZERO), 0.4, 0.8);
        // (not as far as when it looks at somebody: whoever takes her stands close)
        s.go(self.slide, Dof::Z, t, long, -OUT * 0.45, Ease::Oil)
    }
    fn gives(&self, s: &mut Score, rig: &Rig, _: &Job, t: f32) -> Option<f32> {
        // (it stands high: she is lifted out of it first, and then taken down)
        let seat = rig.bone("seat0");
        let (hands, turned) = in_hands(rig);
        let up = s.perch(0, t, 0.26, Spot::On(seat, Vec3::new(0.0, 0.15, -0.05)), Quat::IDENTITY, Ease::Soft);
        Some(s.perch(0, up, 0.50, hands, turned, Ease::Soft))
    }
    fn goes(&self, s: &mut Score, _: &Rig, _: &Job, t: f32) -> f32 {
        let long = s.dice.range(0.7, 1.0);
        s.go(self.slide, Dof::Z, t, long, 0.0, Ease::Oil)
    }
    fn aside(&self, s: &mut Score, _: &Rig, _: &Job, t: f32, until: f32) {
        // (up and back, out of the way of the cloth)
        let mut f = self.f;
        f.t = t;
        f.to(s, LIES + Vec3::new(0.0, 0.16, 0.20), [140.0, 0.0], 0.6, Ease::Soft);
        f.t = f.t.max(until - 0.7);
        f.home(s, 0.7);
    }
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let f = Finger::of(rig);
    let slide = rig.bone("slide");
    let j = &Job { place: 0, ..*j };
    if shared(&mut s, rig, spec, j, &Shows { f, slide }) { return s.done(); }
    let m = mind(j);
    let k = s.dice.range(0.82, 1.20);
    let what = MAKE.options.get(j.option as usize).map_or("", |o| o.id);
    let mut f = f;
    if !matches!(what, "map") { f = f.mine(&mut s); }
    match what {
        "way" => way(&mut s, rig, &mut f, j, &m, k, false),
        "twice" => way(&mut s, rig, &mut f, j, &m, k, true),
        "hour" => hour(&mut s, rig, &mut f, j, &m, k),
        "map" => reads(&mut s, rig, j, &m, k),
        "lost" => lost(&mut s, rig, &mut f, j, &m, k),
        "always" => always(&mut s, rig, &mut f, j, &m, k),
        _ => nobody(&mut s, &mut f, k),
    }
    s.done()
}
/// The head comes out to look at whoever asks, and turns. Says when it is there.
fn leans_out(s: &mut Score, rig: &Rig, t: f32, long: f32, far: f32, m: &Mind) -> f32 {
    let (slide, seat) = (rig.bone("slide"), rig.bone("seat0"));
    s.mine(slide);
    if m.on { s.sees(0, t, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    s.sound(t, "arm.mill.head.bar", Spot::On(slide, Vec3::ZERO), 0.30, 1.0);
    let e = *s.dice.pick(&[Ease::Stalk, Ease::Soft, Ease::Snap]);
    let q = s.go(slide, Dof::Z, t, long, -OUT * far, e);
    let v = s.dice.range(-5.0, 5.0);
    s.go(seat, Dof::RY, t + long * 0.3, long * 0.7, v, Ease::Soft);
    q
}
fn goes_in_again(s: &mut Score, rig: &Rig, t: f32, long: f32) -> f32 {
    let (slide, seat) = (rig.bone("slide"), rig.bone("seat0"));
    s.go(seat, Dof::RY, t, long * 0.7, 0.0, Ease::Soft);
    s.go(seat, Dof::RX, t, long * 0.7, 0.0, Ease::Soft);
    s.go(slide, Dof::Z, t + long * 0.2, long * 0.8, 0.0, Ease::Oil)
}
/// The needle scratches the way into the paper: from here, along the streets, and out over the edge if it is far. Says when it is there, and which turnings there were.
fn scratches(s: &mut Score, rig: &Rig, at: Vec3, t: f32, k: f32) -> (f32, i32) {
    let (bar, needle) = (rig.bone("bar"), rig.bone("needle"));
    s.mine(bar);
    s.mine(needle);
    let flat = Vec3::new(at.x, 0.0, at.z);
    let far = (0.25 + flat.length() / 120.0).clamp(0.3, 1.0);
    // (as one stands before it: what lies behind the post is up, and what is behind oneself is down)
    let d = flat.normalize_or(Vec3::NEG_Z);
    let to = [d.x * WIDE[0] * far, d.z * WIDE[1] * far];
    let turns = s.dice.int(1, 2);
    let cut = s.dice.range(0.35, 0.7);
    let mut p = vec![[0.0f32, 0.0]];
    if s.dice.chance(0.5) { p.push([to[0] * cut, 0.0]); if turns == 2 { p.push([to[0] * cut, to[1]]); p.push(to); } else { p.push(to); } } else { p.push([0.0, to[1] * cut]); if turns == 2 { p.push([to[0], to[1] * cut]); p.push(to); } else { p.push(to); } }
    let mut t = t;
    for q in ["scratch0", "scratch1", "scratch2"] { let q = rig.bone(q); s.mine(q); s.set(q, Dof::Size, -1.0); s.set(q, Dof::Long, -1.0); }
    s.go(needle, Dof::RX, 0.0, 0.1, 16.0, Ease::Soft);
    s.go(needle, Dof::X, t, 0.24 * k, 0.0, Ease::Snap);
    s.go(bar, Dof::Y, t, 0.24 * k, 0.0, Ease::Snap);
    t += 0.26 * k;
    s.go(needle, Dof::RX, t, 0.07, 0.0, Ease::Hit);
    s.sound(t + 0.05, "arm.mill.head.tick", Spot::On(needle, Vec3::ZERO), 0.35, 1.4);
    t += 0.12;
    for (i, w) in p.windows(2).enumerate().take(3) {
        let (a, b) = (w[0], w[1]);
        let v = [b[0] - a[0], b[1] - a[1]];
        let l = v[0].hypot(v[1]);
        if l < 0.004 { continue; }
        let long = (0.18 + l * 3.0) * k * s.dice.range(0.8, 1.2);
        s.go(needle, Dof::X, t, long, b[0], Ease::Oil);
        s.go(bar, Dof::Y, t, long, b[1], Ease::Oil);
        let q = rig.bone(["scratch0", "scratch1", "scratch2"][i]);
        s.go(q, Dof::Size, t, 0.01, 0.0, Ease::Line);
        s.set(q, Dof::X, a[0]);
        s.set(q, Dof::Y, a[1]);
        s.set(q, Dof::RZ, (-v[0]).atan2(v[1]).to_degrees());
        s.go(q, Dof::Long, t, long, l / 0.100 - 1.0, Ease::Oil);
        s.hum(t, long, "arm.on.mill.head.paper", Spot::On(needle, Vec3::ZERO), 0.30, 1.5 + 0.1 * i as f32);
        t += long + s.dice.range(0.02, 0.12);
    }
    (t, turns)
}
/// The scratch has been read; it closes, as they all do.
fn heals(s: &mut Score, rig: &Rig, t: f32) {
    for q in ["scratch0", "scratch1", "scratch2"] { s.go(rig.bone(q), Dof::Size, t, 0.35, -1.0, Ease::Soft); }
    s.go(rig.bone("needle"), Dof::RX, t, 0.15, 16.0, Ease::Soft);
}

/// It shows the way. Truly; higher, the farther it is; one nod for each turning. The second time it is there before one has opened one's mouth.
#[allow(clippy::too_many_arguments)]
fn way(s: &mut Score, rig: &Rig, f: &mut Finger, j: &Job, m: &Mind, k: f32, again: bool) {
    let how = Manner::of(m);
    let c = Throat::of(rig, 0);
    let (root, l) = points(j.at);
    let on = awake(j);
    // ---- the needle, or the finger first; whoever is asked twice does not need the needle
    let needle = !again || s.dice.chance(0.35);
    let first = s.dice.chance(0.5);
    let out = if again { 0.12 } else { leans_out(s, rig, 0.0, 0.70 * k, if how.omits() { 0.35 } else { 1.0 }, m) };
    if again && on { s.sees(0, 0.35, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    let mut done = 0.0;
    let mut turns = s.dice.int(1, 3);
    let begin = if again { 0.02 } else if first { out * 0.7 } else { out * 0.85 + 0.9 * k };
    if needle { let (e, n) = scratches(s, rig, j.at, if first && !again { out + 0.5 * k } else { out * 0.8 }, k * 0.9); done = e; turns = n; }
    // ---- the finger comes up off the roof, over whoever stands there, and points
    let a = how.act(s, begin, if again { 0.55 } else { 1.15 } * k);
    f.t = a.t;
    // (close to its own face, whoever is afraid: it does not put it out all the way)
    let short = if how.tells() { 0.80 } else if how.is(Mood::Quiet) { 0.88 } else { 1.0 };
    let root = SHOULDER.lerp(root, short) + Vec3::Y * 0.05 * (1.0 - short);
    f.bends(s, f.t, 0.25, [-24.0, -30.0], Ease::Soft);
    let off = if !again && s.dice.chance(0.20) { s.dice.sign() * s.dice.range(9.0, 20.0) } else { 0.0 };
    s.sound(f.t, "arm.mill.head.knuckle", f.tip(), 0.45, 1.0);
    s.hum_to(f.t, a.long, "arm.on.mill.head.clockwork", Spot::On(f.root, Vec3::ZERO), [0.15, 0.30], [0.7, 1.0]);
    f.over(s, root, [l[0] + how.past * 60.0, l[1] + off], a.long, 0.16, a.ease);
    f.bends(s, f.t - 0.22, 0.20, [0.0, 0.0], Ease::Snap);
    s.sound(f.t - 0.04, "arm.mill.head.knuckle", f.tip(), 0.55, 1.25);
    a.house(s, &c, f.tip());
    if how.past > 0.0 { f.to(s, root, [l[0], l[1] + off], 0.2, Ease::Soft); }
    if off != 0.0 { let w = s.dice.range(0.15, 0.4); f.t += w; f.to(s, root, l, 0.24, Ease::Snap); }
    // (she looks along it herself, or she does not)
    if !how.omits() { let y = (l[1] + 180.0).rem_euclid(360.0) - 180.0; s.go(c.seat, Dof::RY, f.t - 0.45, 0.45, y.clamp(-40.0, 40.0), Ease::Snap); s.sees(0, f.t - 0.2, Some(f.tip())); }
    else { s.sees(0, f.t - 0.2, None); }
    let there = f.t;
    s.deed(there.max(if again { 0.5 } else { 1.8 }), Deed::Serve(0));
    if on && !how.is(Mood::Lost) { s.say(there + 0.10, Voice::Head, if again { "twice" } else { "way" }); }
    how.trembles(s, f.root, Dof::RX, there, 1.6, 1.6);
    // ---- a nod for each turning
    f.t = there + 0.35 * k;
    for i in 0..turns {
        let g = if i % 2 == 0 { -11.0 } else { 11.0 };
        let t = f.t;
        if how.tremor <= 0.0 { s.go(f.root, Dof::RX, t, 0.14 * k, l[0] - 9.0, Ease::Snap); s.go(f.root, Dof::RX, t + 0.18 * k, 0.20 * k, l[0], Ease::Soft); }
        f.bends(s, t, 0.13, [-10.0, g], Ease::Snap);
        f.bends(s, t + 0.18, 0.16, [0.0, 0.0], Ease::Soft);
        s.sound(t + 0.1, "arm.mill.head.knuckle", f.tip(), 0.35, 1.1 + 0.08 * i as f32);
        f.t += s.dice.range(0.42, 0.62) * k;
    }
    // ---- kindly: once more, at the corner where people go wrong
    if how.kind() {
        let y = s.now(f.root, Dof::RY, f.t);
        let g = s.dice.sign() * s.dice.range(20.0, 34.0);
        let near = SHOULDER.lerp(root, 0.86) - Vec3::Y * 0.06;
        f.to(s, near, [l[0] - 24.0, y + g], 0.42, Ease::Snap);
        for i in 0..2 { let t = f.t + 0.24 * i as f32; f.bends(s, t, 0.09, [-6.0, -16.0], Ease::Hit); f.bends(s, t + 0.10, 0.10, [0.0, 0.0], Ease::Out); }
        s.say(f.t, Voice::Head, "way.corner");
        f.t += 0.75;
        f.to(s, root, [l[0], y], 0.40, Ease::Soft);
    }
    // ---- it holds it as long as one looks
    let hold = if again { s.dice.range(0.3, 1.2) } else { s.dice.range(0.6, 1.7) } * how.pace.recip().clamp(0.7, 1.3);
    f.t = (f.t + hold).max(done + 0.3);
    if on { s.sees(0, f.t - hold * 0.5, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    if needle { heals(s, rig, f.t); }
    let back = goes_in_again(s, rig, f.t, 0.9 * k);
    f.home(s, 0.95 * k);
    s.end(f.t.max(back) + 0.1);
}

/// So many strokes with a fingernail on the iron. A stroke too many is taken back.
fn hour(s: &mut Score, rig: &Rig, f: &mut Finger, j: &Job, m: &Mind, k: f32) {
    let how = Manner::of(m);
    let on = awake(j);
    let many = (j.much.round() as i32).clamp(1, 12);
    if on { s.sees(0, 0.1, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    // ---- on the edge of the roof, on the box with the letter, or on the iron beside her ear
    let (at, look) = [(Vec3::new(0.100, 2.293, 0.357), [74.0, 0.0]), (Vec3::new(0.0, 2.431, 0.317), [74.0, 0.0]), (Vec3::new(0.262, 2.259, 0.056), [30.0, 0.0])][s.dice.below(3)];
    f.bends(s, 0.05, 0.25, [-14.0, -34.0], Ease::Soft);
    f.to(s, at, [look[0] + 16.0, look[1]], 0.42 * k, Ease::Snap);
    f.t += how.waits * 0.6;
    let one = (0.27 * k / how.pace).min(2.6 / many as f32);
    let pairs = s.dice.chance(0.4);
    let wrong = s.dice.chance(0.18) && many < 12;
    let strike = |s: &mut Score, f: &Finger, t: f32, loud: f32| {
        s.go(f.root, Dof::RX, t, one * 0.32, look[0], Ease::Hit);
        s.go(f.root, Dof::RX, t + one * 0.36, one * 0.46, look[0] + 16.0, Ease::Out);
        s.go(f.k[1], Dof::RX, t, one * 0.3, -18.0, Ease::Hit);
        s.go(f.k[1], Dof::RX, t + one * 0.36, one * 0.4, -34.0, Ease::Out);
        s.sound(t + one * 0.31, "arm.mill.head.knuckle", f.tip(), loud, 1.0);
        s.cue(t + one * 0.31, What::Jolt(0.015));
    };
    for i in 0..many {
        let t = f.t;
        strike(s, f, t, 0.62 * how.hard);
        // (she counts along: her head goes with it by a hair)
        let c = rig.bone("seat0");
        s.go(c, Dof::RX, t + one * 0.3, 0.05, -1.4, Ease::Out);
        s.go(c, Dof::RX, t + one * 0.3 + 0.06, 0.14, 0.0, Ease::Soft);
        f.t += one * if pairs && i % 2 == 1 { 1.5 } else { 1.0 } * if i + 2 >= many && many > 3 { 1.25 } else { 1.0 };
    }
    let last = f.t - one * 0.6;
    s.deed(last.max(0.6), Deed::Serve(0));
    if on { s.say(last + 0.2, Voice::Head, "hour"); }
    if wrong {
        // one too many. It is taken back: the finger goes to and fro
        strike(s, f, f.t + 0.1, 0.35);
        f.t += 0.1 + one + 0.25;
        for g in [10.0f32, -10.0, 7.0] { f.to(s, at + Vec3::Y * 0.05, [look[0] + 26.0, look[1] + g], 0.16, Ease::Soft); }
    }
    f.t += 0.25 * k;
    f.home(s, 0.6 * k);
    s.end(f.t + 0.1);
}

/// Where one is. The needle goes there and taps, twice; and may go on to somewhere she would rather be.
fn reads(s: &mut Score, rig: &Rig, j: &Job, m: &Mind, k: f32) {
    let on = awake(j);
    let (bar, needle) = (rig.bone("bar"), rig.bone("needle"));
    s.mine(bar);
    s.mine(needle);
    // ---- from whichever side
    let (x, y) = (s.dice.sign() * WIDE[0] * s.dice.range(0.5, 1.0), s.dice.sign() * WIDE[1] * s.dice.range(0.3, 1.0));
    s.set(needle, Dof::RX, 16.0);
    let mut t = 0.05;
    s.go(needle, Dof::X, t, 0.24 * k, x, Ease::Snap);
    s.go(bar, Dof::Y, t, 0.24 * k, y, Ease::Snap);
    t += 0.30 * k;
    let across = s.dice.chance(0.5);
    s.go(if across { needle } else { bar }, if across { Dof::X } else { Dof::Y }, t, 0.24 * k, 0.0, Ease::Snap);
    s.go(if across { bar } else { needle }, if across { Dof::Y } else { Dof::X }, t + 0.16 * k, 0.24 * k, 0.0, Ease::Snap);
    s.hum(0.05, 0.7 * k, "arm.on.mill.head.clockwork", Spot::On(bar, Vec3::ZERO), 0.22, 1.5);
    t += 0.44 * k;
    let taps = |s: &mut Score, t: f32| { for i in 0..2 { let u = t + 0.24 * i as f32; s.go(needle, Dof::RX, u, 0.06, 0.0, Ease::Hit); s.go(needle, Dof::RX, u + 0.09, 0.09, 16.0, Ease::Out); s.sound(u + 0.05, "arm.mill.head.tick", Spot::On(needle, Vec3::ZERO), 0.45, 1.3); } t + 0.5 };
    t = taps(s, t);
    s.deed(t - 0.2, Deed::Serve(0));
    let c = rig.bone("seat0");
    if on { s.sees(0, 0.1, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); s.go(c, Dof::RX, 0.3, 0.5, -5.0, Ease::Soft); s.say(t, Voice::Head, "map"); }
    // ---- and there is a place she likes. It is not on the way to anywhere
    if on && !Manner::of(m).omits() && s.dice.chance(0.45) {
        let (x, y) = (-WIDE[0] * 0.62, WIDE[1] * 0.55);
        t += 0.25;
        s.go(needle, Dof::X, t, 0.55 * k, x, Ease::Stalk);
        s.go(bar, Dof::Y, t + 0.1, 0.55 * k, y, Ease::Stalk);
        t += 0.75 * k;
        s.go(needle, Dof::RX, t, 0.12, 4.0, Ease::Soft);
        s.say(t, Voice::Head, "map.there");
        t += s.dice.range(0.5, 1.1);
        s.go(needle, Dof::RX, t, 0.12, 16.0, Ease::Soft);
    }
    t += s.dice.range(0.3, 1.1);
    if on { s.go(c, Dof::RX, t, 0.4, 0.0, Ease::Soft); }
    s.end(t + 0.45);
}

/// She does not know it. Once round the horizon, all of it, in case; and then the finger is laid on her own head.
fn lost(s: &mut Score, rig: &Rig, f: &mut Finger, j: &Job, m: &Mind, k: f32) {
    let on = awake(j);
    let c = Throat::of(rig, 0);
    leans_out(s, rig, 0.0, 0.6 * k, 1.0, m);
    let g = s.dice.sign();
    let up = 104.0;
    let at = |deg: f32| { let a = deg.to_radians(); SHOULDER + Vec3::new(-a.sin(), 0.0, -a.cos()) * 0.66 + Vec3::Y * 0.42 };
    f.bends(s, 0.1, 0.3, [0.0, 0.0], Ease::Snap);
    let from = -g * 60.0;
    f.over(s, at(from), [up, from], 0.55 * k, 0.10, Ease::Soft);
    // ---- it stops, at something that is not it either
    let stop = if s.dice.chance(0.55) { s.dice.range(110.0, 230.0) } else { 999.0 };
    let mut deg = 0.0f32;
    let step = 24.0;
    let long = 1.45 * k;
    s.hum_to(f.t, long, "arm.on.mill.head.clockwork", Spot::On(f.root, Vec3::ZERO), [0.25, 0.25], [1.2, 0.8]);
    while deg < 330.0 {
        deg += step;
        // (round and round: never the short way back)
        let a = from + g * deg;
        let d = at(a) - LIES;
        for (q, v) in [(Dof::RX, up), (Dof::RY, a), (Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z)] { s.go(f.root, q, f.t, long * step / 330.0, v, Ease::Line); }
        f.t += long * step / 330.0;
        if deg >= stop && deg < stop + step { f.bends(s, f.t, 0.10, [-6.0, -14.0], Ease::Hit); let w = s.dice.range(0.25, 0.6); f.bends(s, f.t + w - 0.1, 0.1, [0.0, 0.0], Ease::Out); f.t += w; }
        if on && (deg / step) as i32 % 4 == 0 { s.sees(0, f.t, Some(f.tip())); }
    }
    let w = s.dice.range(0.15, 0.45) * k;
    f.t += w;
    // ---- and is laid on her own crown
    let high = if m.size.y > 0.1 { m.size.y } else { 0.42 };
    let head = Vec3::from(NECK) + Vec3::new(0.0, 0.0, -OUT);
    let (a, rest) = (s.now(f.root, Dof::RY, f.t), Vec3::new(0.0, high.min(0.50) + 0.265, -0.225));
    let to = (a / 360.0).round() * 360.0;
    let d = head + rest - LIES;
    let e = f.t + 0.62 * k;
    for (q, v) in [(Dof::RY, to), (Dof::X, d.x), (Dof::Z, d.z)] { s.go(f.root, q, f.t, 0.62 * k, v, Ease::Soft); }
    s.go(f.root, Dof::Y, f.t, 0.30 * k, d.y + 0.20, Ease::Soft);
    s.go(f.root, Dof::Y, f.t + 0.30 * k, 0.32 * k, d.y, Ease::Soft);
    s.go(f.root, Dof::RX, f.t, 0.62 * k, -22.0, Ease::Soft);
    f.bends(s, f.t + 0.2 * k, 0.42 * k, [-16.0, -26.0], Ease::Soft);
    f.t = e;
    s.sound(e, "arm.mill.head.tick", f.tip(), 0.25, 0.8);
    s.go(c.seat, Dof::RX, e, 0.25, -5.0, Ease::Soft);
    s.deed(e, Deed::Serve(0));
    if on { s.say(e + 0.1, Voice::Head, "lost"); s.sees(0, e, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    let taps = s.dice.int(1, 3);
    for i in 0..taps { let t = e + 0.25 + 0.26 * i as f32; f.bends(s, t, 0.09, [-14.0, -14.0], Ease::Out); f.bends(s, t + 0.10, 0.08, [-16.0, -26.0], Ease::Hit); s.sound(t + 0.18, "arm.mill.head.tick", f.tip(), 0.18, 0.75); }
    f.t = e + 0.3 + 0.26 * taps as f32 + s.dice.range(0.2, 0.9);
    let back = goes_in_again(s, rig, f.t + 0.15, 0.8 * k);
    let was = s.now(f.root, Dof::RY, f.t);
    f.bends(s, f.t + 0.3, 0.5, BENT, Ease::Soft);
    f.over(s, LIES, [LYING[0], was], 0.80 * k, 0.24, Ease::Soft);
    s.sound(f.t, "arm.mill.head.knuckle", f.tip(), 0.35, 0.8);
    s.end(f.t.max(back) + 0.1);
}

/// "Is it always like this?" It lifts, thinks better of it, and lies down.
fn always(s: &mut Score, rig: &Rig, f: &mut Finger, j: &Job, m: &Mind, k: f32) {
    let on = awake(j);
    let how = Manner::of(m);
    if on { s.sees(0, 0.05, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    f.t = s.dice.range(0.1, 0.4) + how.waits;
    let high = s.dice.range(0.10, 0.34);
    f.bends(s, f.t, 0.4, [-3.0, -4.0], Ease::Soft);
    f.to(s, LIES + Vec3::new(s.dice.clone().range(-0.05, 0.05), high, -0.05), [LYING[0] + 26.0 + high * 60.0, s.dice.clone().range(-14.0, 14.0)], 0.62 * k, Ease::Stalk);
    let w = s.dice.range(0.25, 1.0);
    f.t += w;
    // ---- (it might have said it: at you; or at her)
    if s.dice.chance(0.40) {
        let own = s.dice.chance(0.5);
        let l = if own { [22.0, 0.0] } else { [70.0, 0.0] };
        f.to(s, LIES + Vec3::new(0.0, high + 0.05, if own { -0.36 } else { -0.10 }), l, 0.40, Ease::Snap);
        f.bends(s, f.t - 0.1, 0.12, [-6.0, -12.0], Ease::Snap);
        let w = s.dice.range(0.3, 0.7);
        f.t += w;
    }
    s.deed(f.t, Deed::Serve(0));
    if on { s.say(f.t, Voice::Head, "always"); s.sees(0, f.t + 0.1, None); }
    f.home(s, 0.75 * k);
    // it is not quite still afterwards
    let t = f.t;
    f.bends(s, t + 0.10, 0.10, [BENT[0] + 3.0, BENT[1] + 14.0], Ease::Out);
    f.bends(s, t + 0.24, 0.08, BENT, Ease::Hit);
    s.sound(t + 0.32, "arm.mill.head.knuckle", f.tip(), 0.3, 1.0);
    s.end(t + 0.5);
}

/// There is nobody in it, or nobody who is awake. It comes over by itself, and points at the ground.
fn nobody(s: &mut Score, f: &mut Finger, k: f32) {
    let d = HANGS - LIES;
    for (q, v) in [(Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z), (Dof::RX, 3.0)] { s.set(f.root, q, v); }
    s.set(f.k[0], Dof::RX, 9.0);
    s.set(f.k[1], Dof::RX, 14.0);
    // (beside her, and not through her: the arm comes down past the cowl)
    let (at, look) = [(Vec3::new(0.420, 1.480, -0.500), [10.0f32, 0.0f32]), (Vec3::new(-0.430, 1.500, -0.460), [16.0, 14.0]), (Vec3::new(0.360, 1.520, -0.600), [22.0, -20.0])][s.dice.below(3)];
    let long = s.dice.range(0.45, 1.0) * k;
    s.sound(0.05, "arm.mill.groan", Spot::On(f.root, Vec3::ZERO), 0.3, 1.5);
    f.bends(s, 0.1, long, [0.0, 0.0], Ease::Notch(3));
    f.to(s, at, look, long, *s.dice.clone().pick(&[Ease::Notch(3), Ease::Oil, Ease::Snap]));
    s.sound(f.t, "arm.mill.head.knuckle", f.tip(), 0.45, 0.9);
    s.deed(f.t + 0.05, Deed::Serve(0));
    if s.dice.chance(0.5) {
        // it scratches there, at nothing
        for i in 0..s.dice.int(2, 4) { let g = if i % 2 == 0 { 1.0 } else { -1.0 }; f.to(s, at + Vec3::new(0.03 * g, -0.02, 0.0), [look[0], look[1] + 7.0 * g], 0.17, Ease::Soft); s.sound(f.t, "arm.mill.head.tick", f.tip(), 0.25, 0.7); }
    } else { f.t += s.dice.range(0.3, 0.9); }
    s.fx(f.t, 0.3, Fx::Dust, f.tip(), [0.0, -1.0, 0.0], 0.2);
    f.bends(s, f.t, 0.5, [9.0, 14.0], Ease::Soft);
    f.to(s, HANGS, [3.0, 0.0], 0.55 * k, Ease::Drop);
    s.end(f.t + 0.1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Figure;
    use crate::check;

    /// The finger tells the truth: whoever is in it, however they feel, and wherever that is, when it has served it points there, and it is lifted higher the farther it is.
    #[test]
    fn it_points_where_it_really_is() {
        let spec = Spec::default();
        let (rig, fig) = (MAKE.bones(&spec), Figure::new(1.65));
        let (root, last) = (rig.bone("tip.finger") as usize, rig.bone("tip.k2") as usize);
        let mut lifted: Vec<(f32, f32)> = vec![];
        for what in ["way", "twice"] {
            for seed in 0..24u64 {
                let (a, far) = (seed as f32 * 0.71, 8.0 + 6.0 * seed as f32);
                let at = Vec3::new(a.sin() * far, 1.0, a.cos() * far);
                let mind = Mind { there: true, on: true, class: (seed % 5) as u8, fear: [0.1, 0.9][(seed % 4 == 3) as usize], glad: [0.0, 0.8][(seed % 4 == 1) as usize], mute: [0.0, 0.8, 1.0][(seed % 3) as usize], ..Default::default() };
                let s = (MAKE.score)(&rig, &spec, &Job { option: MAKE.option(what).unwrap(), seed, has: 1, tall: 1.65, grade: 3, awake: true, at, mind, ..Default::default() });
                let t = s.cues.iter().find(|c| c.what == What::Deed(Deed::Serve(0))).expect("it serves").t;
                let (_, f, _) = check::moment(&MAKE, &spec, &rig, Some(&s), &fig, t);
                let d = f.bones[last].transform_point3(Vec3::NEG_Y * 0.13) - Vec3::from(f.bones[root].translation);
                let (d, w) = (d, at - SHOULDER);
                let off = Vec3::new(d.x, 0.0, d.z).angle_between(Vec3::new(w.x, 0.0, w.z)).to_degrees();
                assert!(off < 4.0, "{what}, {seed}: it points {off:.0} degrees past it");
                if mind.fear < 0.5 { lifted.push((far, (d.y / d.length()).asin().to_degrees())); }
            }
        }
        let near: Vec<f32> = lifted.iter().filter(|l| l.0 < 30.0).map(|l| l.1).collect();
        let away: Vec<f32> = lifted.iter().filter(|l| l.0 > 110.0).map(|l| l.1).collect();
        let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
        assert!(mean(&near) + 10.0 < mean(&away), "{near:?} {away:?}");
    }
}
