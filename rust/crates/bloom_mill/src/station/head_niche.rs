//! The answering box: the front of a chest, let into the wall beside a door. Five ribs from either side nearly meet before her face; they open from below upwards when somebody rings,
//! and she looks at them by the light of a small lamp. Two ears of bone that turn after steps; six flaps along the sill, one for each who may be at home; and a fist, on the
//! inside, where the house is.
//!
//! Its foot is at the lower edge of the box, a metre and a tenth over the step. `Now::state`: how many are in; less than nought, if she has been told to say that nobody is.
//! `Job::much`: how many she says there are.

use super::throat::{alive, awake, mind, shared, throat_in, user, with_shared, Limb, Manner, Mood, Throat};
use super::*;
use crate::body::J;
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease, Fx, Voice, What};
use crate::stuff as S;
use glam::Affine3A;

const fn one(id: &'static str, name: &'static str, about: &'static str) -> Choice {
    Choice { id, name, about, takes: takes::HEAD }
}
pub const MAKE: Make = Make {
    id: "niche",
    name: "answering box",
    sort: Sort::Head,
    room: [0.72, 0.56, 0.84],
    options: with_shared![
        one("answer", "Ring", "It looks at you. A flap falls for everybody who is in."),
        one("nobody", "Ring, and nobody comes", "It listens for longer than it need."),
        one("refuse", "Not to you", "The ribs shut, and it says so through them."),
        one("lie", "Nobody, it has been told to say", "Three small things are not as they are otherwise."),
        one("friend", "Somebody it knows", "No lamp in the face."),
        one("night", "At night", "One rib, and one eye."),
        Choice { id: "empty", name: "Ring, and it is empty", about: "It rings somewhere.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [0.42, 24.0, 3.0, 1.9],
};
/// What may be said there.
#[rustfmt::skip]
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "answer", temper: Temper::Any, text: "They are in. I have knocked." },
    Line { who: Voice::Head, about: "answer", temper: Temper::Any, text: "Somebody is coming. I heard a chair." },
    Line { who: Voice::Head, about: "answer", temper: Temper::Pleads, text: "I have knocked. You won't say that I was slow?" },
    Line { who: Voice::Head, about: "answer", temper: Temper::Fights, text: "I have knocked. It isn't I who keeps you waiting." },
    Line { who: Voice::Head, about: "answer", temper: Temper::Talks, text: "There are more of them than there used to be. I go by the stairs." },
    Line { who: Voice::Head, about: "answer", temper: Temper::Fond, text: "They're in, and they will be glad. Mind the step." },
    Line { who: Voice::Head, about: "answer", temper: Temper::Numb, text: "In." },
    Line { who: Voice::Head, about: "nobody", temper: Temper::Any, text: "I have knocked. There is nobody." },
    Line { who: Voice::Head, about: "nobody", temper: Temper::Any, text: "They have gone out. It gets cold behind me when they do." },
    Line { who: Voice::Head, about: "nobody", temper: Temper::Pleads, text: "There is nobody. I knocked as hard as it lets me." },
    Line { who: Voice::Head, about: "nobody", temper: Temper::Fights, text: "Nobody. You can knock on me as much as you like." },
    Line { who: Voice::Head, about: "nobody", temper: Temper::Talks, text: "There is a clock in there, and a tap. That is all there is." },
    Line { who: Voice::Head, about: "nobody", temper: Temper::Fond, text: "There's nobody in. I could tell them that you came. I should like to have something to tell them." },
    Line { who: Voice::Head, about: "nobody", temper: Temper::Numb, text: "Nobody." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Any, text: "They will not see you. I am only saying it." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Any, text: "No. It is not I who says so. It is only I who has to." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Any, text: "I know who you are. That is why." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Pleads, text: "Please go. If you stay, they will say that I asked you to." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Fights, text: "No. They said your name, and then they said no." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Talks, text: "There is a list. It is not a long one. I am not to say who else is on it." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Fond, text: "I would let you in. I would. It is not my door." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Numb, text: "No." },
    Line { who: Voice::Head, about: "lie", temper: Temper::Any, text: "There is nobody in. I was... There is nobody in." },
    Line { who: Voice::Head, about: "lie", temper: Temper::Any, text: "They have gone out. I could not say for how long." },
    Line { who: Voice::Head, about: "lie", temper: Temper::Any, text: "No. Nobody. I will say that you were here." },
    Line { who: Voice::Head, about: "lie", temper: Temper::Pleads, text: "There is nobody in. Please believe me. It is important that you believe me." },
    Line { who: Voice::Head, about: "lie", temper: Temper::Fights, text: "I am to say that there is nobody in. So I say it." },
    Line { who: Voice::Head, about: "lie", temper: Temper::Talks, text: "There's nobody in. That is the clock. That is only a chair, by itself." },
    Line { who: Voice::Head, about: "lie", temper: Temper::Fond, text: "There is nobody in. It is a pity. It really is a great pity." },
    Line { who: Voice::Head, about: "lie", temper: Temper::Numb, text: "Nobody." },
    Line { who: Voice::Head, about: "friend", temper: Temper::Any, text: "There you are. It is open." },
    Line { who: Voice::Head, about: "friend", temper: Temper::Any, text: "I heard you at the corner. Go in." },
    Line { who: Voice::Head, about: "friend", temper: Temper::Any, text: "I know your step. I had it open before you were at the gate." },
    Line { who: Voice::Head, about: "friend", temper: Temper::Pleads, text: "Quickly, go in, so that I can shut it." },
    Line { who: Voice::Head, about: "friend", temper: Temper::Fights, text: "You are late. Go in." },
    Line { who: Voice::Head, about: "friend", temper: Temper::Talks, text: "I count steps, and there is one that I never have to count. Go in." },
    Line { who: Voice::Head, about: "friend", temper: Temper::Fond, text: "There you are. I have been listening for you since it got dark." },
    Line { who: Voice::Head, about: "friend", temper: Temper::Numb, text: "It is open." },
    Line { who: Voice::Head, about: "night", temper: Temper::Any, text: "Do you know what hour it is? I always do." },
    Line { who: Voice::Head, about: "night", temper: Temper::Any, text: "It is late. Who is that?" },
    Line { who: Voice::Head, about: "night", temper: Temper::Any, text: "Not so loud. They have the lamp out." },
    Line { who: Voice::Head, about: "night", temper: Temper::Pleads, text: "Who is it? Say something. I can hear you breathing." },
    Line { who: Voice::Head, about: "night", temper: Temper::Fights, text: "Say who you are, or go." },
    Line { who: Voice::Head, about: "night", temper: Temper::Talks, text: "There are fourteen stairs. Somebody has just stood still on the ninth." },
    Line { who: Voice::Head, about: "night", temper: Temper::Fond, text: "You'll catch your death out there. Who is it?" },
    Line { who: Voice::Head, about: "night", temper: Temper::Numb, text: "It is night." },
];
const NECK: P3 = [0.0, 0.125, 0.0];
/// How high the ribs pass before her: so that her eyes are between the second and the third.
const RIBS: [f32; 5] = [0.180, 0.298, 0.412, 0.545, 0.672];
/// Where the knuckles are, and where the lamp.
const FIST: Vec3 = Vec3::new(-0.335, 0.300, 0.120);
const LAMP: Vec3 = Vec3::new(0.0, 0.742, -0.085);
/// How wide a rib stands open for whoever is let in, in degrees.
const OPEN: f32 = 82.0;

struct Dress { bone: Stuff, case: Stuff, edge: Stuff, pin: Stuff, card: Stuff, flap: Stuff, lamp: Stuff, glow: [f32; 3] }
fn dress(s: &Spec) -> Dress {
    let poor = s.variant == 1;
    if s.house == 1 { Dress { bone: S::BLACK_IRON, case: S::PLATE_DARK, edge: S::BLACK_IRON, pin: S::STEEL, card: S::ENAMEL.lit(0.82).rust(0.0, 3.0), flap: S::STEEL, lamp: S::LAMP_COLD, glow: [0.66, 0.86, 1.0] } }
    else { Dress { bone: S::BONE, case: if poor { S::PLATE_RUST } else { S::PLATE_DARK }, edge: S::BLACK_IRON, pin: S::BRASS, card: S::ENAMEL.rust(if poor { 0.1 } else { 0.0 }, 3.0), flap: S::ENAMEL_GREEN.rust(if poor { 0.2 } else { 0.0 }, 3.0), lamp: S::LAMP_AMBER, glow: [1.0, 0.76, 0.42] } }
}

fn build(k: &mut Bench, s: &Spec) {
    let w = dress(s);
    let poor = s.variant == 1;
    // ---- a plate on the wall, and the hollow before it
    k.stand([0.0, 0.0, 0.264], [0.70, 0.82, 0.032], w.case).panel(F::Front, 0.03);
    let r = |y: f32| { let p = [(0.0f32, 0.285f32), (0.20, 0.318), (0.45, 0.322), (0.66, 0.265), (0.78, 0.130)]; let mut v = 0.13; for q in p.windows(2) { if y >= q[0].0 && y <= q[1].0 { v = q[0].1 + (q[1].1 - q[0].1) * (y - q[0].0) / (q[1].0 - q[0].0); } } v };
    let rows = [0.0f32, 0.20, 0.45, 0.66, 0.78];
    let at = |i: usize, y: f32| { let a = (-92.0 + 184.0 * i as f32 / 6.0f32).to_radians(); let q = r(y); let full = |v: f32| v.signum() * v.abs().powf(0.66); Vec3::new(full(a.sin()) * q, y, full(a.cos()) * q * 0.79 - 0.005) };
    for i in 0..6 { for y in rows.windows(2) { k.quad([at(i, y[1]), at(i, y[0]), at(i + 1, y[0]), at(i + 1, y[1])], None, S::SOOTED); } }
    // (what grows on the inside of it)
    k.both(|k| { k.gut(&[(Vec3::new(0.10, 0.02, 0.232), 0.010), (Vec3::new(0.13, 0.22, 0.242), 0.013), (Vec3::new(0.10, 0.48, 0.242), 0.011), (Vec3::new(0.06, 0.68, 0.185), 0.008)], 5, S::SINEW_DARK); });
    // ---- the arch, like something's collar bones; and the sill, that is its lower jaw
    k.both(|k| { k.gut(&[(Vec3::new(0.285, 0.0, -0.195), 0.030), (Vec3::new(0.325, 0.16, -0.050), 0.030), (Vec3::new(0.330, 0.42, -0.020), 0.029), (Vec3::new(0.275, 0.65, -0.020), 0.030), (Vec3::new(0.135, 0.775, -0.030), 0.030), (Vec3::new(0.0, 0.812, -0.040), 0.036)], 7, w.edge); });
    k.stand([0.0, 0.0, -0.205], [0.560, 0.022, 0.085], w.edge);
    k.stand([0.0, 0.080, -0.205], [0.560, 0.018, 0.085], w.edge).band(F::Front, 0.0, 0.03, w.pin);
    k.stand([0.0, 0.0, -0.176], [0.545, 0.090, 0.022], S::BLACK_IRON);
    for q in [-1.0f32, 1.0] { k.stand([q * 0.272, 0.0, -0.206], [0.018, 0.092, 0.082], w.edge); k.beam([q * 0.255, 0.045, -0.17], [q * 0.265, 0.045, 0.255], 0.050, 0.075, S::IRON); }
    k.stand([0.0, 0.0, 0.03], [0.52, 0.020, 0.40], S::IRON);
    // ---- six cards with a name on each, and a flap before every one of them
    let mut d = Dice::new(0x51C);
    for i in 0..6 {
        let x = 0.2175 - 0.087 * i as f32;
        k.within(Affine3A::from_scale_rotation_translation(Vec3::splat(0.22), glam::Quat::IDENTITY, Vec3::new(x, 0.051, -0.196)), |k| {
            let words: Vec<bool> = (0..12).map(|_| d.chance(0.72)).collect();
            k.cube([0.0, 0.0, 0.0], [0.078 / 0.22, 0.056 / 0.22, 0.03], w.card.run(0.1).edge(0.0)).draw(F::Front, |t, _| { for u in 1..t.w - 1 { if words[u as usize % 12] { t.put(u, 2, [46, 40, 52, 255]); t.put(u, 3, [70, 62, 76, 255]); } if words[(u as usize * 5 + 3) % 12] && u < t.w - 4 { t.put(u, 5, [120, 108, 104, 255]); } } });
        });
        k.part(&format!("flap{i}"), [x, 0.023, -0.232], |k| {
            k.cube([0.0, 0.0285, 0.0], [0.080, 0.056, 0.008], w.flap);
            k.tube([-0.041, 0.0, 0.0], [0.041, 0.0, 0.0], 0.0055, 5, w.pin);
            k.cone([0.0, 0.044, -0.003], [0.0, 0.044, -0.014], 0.0065, 0.0045, 5, w.pin);
        });
    }
    // ---- what it holds her with, and the rod that goes from her to the bolt of the door
    throat_in(k, 0, NECK, true, s.house);
    k.lathe([0.0, 0.015, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.085, 0.012], [0.060, 0.020]], 8, S::IRON);
    k.tube([0.300, 0.062, 0.115], [0.355, 0.062, 0.115], 0.020, 6, S::IRON);
    k.part("bolt", [0.120, 0.062, 0.115], |k| {
        k.tube([0.0, 0.0, 0.0], [0.225, 0.0, 0.0], 0.0075, 5, S::ROD);
        k.gut(&[(Vec3::new(0.004, 0.0, 0.0), 0.0080), (Vec3::new(-0.022, 0.006, -0.020), 0.0075), (Vec3::new(-0.030, 0.028, -0.038), 0.0060), (Vec3::new(-0.018, 0.044, -0.046), 0.0020)], 5, S::STEEL);
        k.tube([0.110, 0.0, 0.0], [0.135, 0.0, 0.0], 0.0140, 6, w.pin);
    });
    // ---- five ribs from either side
    for (i, y) in RIBS.into_iter().enumerate() {
        for (j, q) in [1.0f32, -1.0].into_iter().enumerate() {
            let wide = [0.300f32, 0.318, 0.318, 0.292, 0.235][i];
            k.part(&format!("rib{i}{j}"), [q * wide, y + 0.024, -0.030], |k| {
                k.tube([0.0, -0.020, 0.0], [0.0, 0.020, 0.0], 0.0175, 6, w.pin);
                if poor && i == 3 && j == 1 { k.gut(&[(Vec3::ZERO, 0.017), (Vec3::new(q * 0.012, 0.004, -0.090), 0.014), (Vec3::new(-q * 0.010, 0.006, -0.125), 0.004)], 5, w.bone); return; }
                let l = wide - 0.020;
                k.gut(&[(Vec3::ZERO, 0.0185), (Vec3::new(q * 0.022, 0.000, -0.110), 0.0165), (Vec3::new(-q * 0.050, -0.012, -0.208), 0.0135), (Vec3::new(-q * l * 0.62, -0.024, -0.250), 0.0095), (Vec3::new(-q * l, -0.024, -0.236), 0.0030)], 6, w.bone);
            });
        }
    }
    // ---- two ears
    for (j, q) in [1.0f32, -1.0].into_iter().enumerate() {
        k.part(&format!("ear{j}"), [q * 0.232, 0.752, -0.010], |k| {
            k.gut(&[(Vec3::new(-q * 0.020, -0.035, 0.010), 0.020), (Vec3::new(0.0, 0.0, 0.0), 0.017), (Vec3::new(q * 0.012, 0.034, -0.018), 0.018)], 6, w.pin);
            k.lathe([q * 0.012, 0.034, -0.012], [q * 0.12, 0.42, -1.0], &[[0.017, 0.0], [0.021, 0.030], [0.036, 0.064], [0.066, 0.094], [0.076, 0.104]], 8, if s.house == 1 { S::STEEL } else { S::GULLET }).clad(F::Ends, S::OIL);
        });
    }
    // ---- a lamp in the arch, that looks at whoever comes
    k.part("eye", LAMP.into(), |k| {
        k.lathe([0.0, 0.0, 0.030], [0.0, 0.0, -1.0], &[[0.024, 0.0], [0.034, 0.020], [0.034, 0.055], [0.040, 0.066]], 8, w.edge);
        k.lathe([0.0, 0.0, -0.030], [0.0, 0.0, -1.0], &[[0.033, 0.0], [0.028, 0.012], [0.010, 0.020]], 8, w.lamp);
        k.lamp([0.0, -0.02, -0.12], w.glow, 1.6);
        k.part("lid", [0.0, 0.030, -0.030], |k| { k.loft(&[([0.0, 0.004, 0.0], [0.084, 0.012], 2.6), ([0.0, -0.012, -0.034], [0.076, 0.010], 2.6), ([0.0, -0.036, -0.044], [0.050, 0.008], 2.4)], [0.0, -0.6, -1.0], 7, w.edge); });
    });
    // ---- and what is on the inside: an arm as long as a hand, and a fist
    k.tube([FIST.x, FIST.y, FIST.z], [FIST.x, FIST.y, 0.255], 0.020, 6, S::IRON);
    k.part("knock", FIST.into(), |k| {
        k.tube([-0.022, 0.0, 0.0], [0.022, 0.0, 0.0], 0.020, 6, S::STEEL);
        k.gut(&[(Vec3::ZERO, 0.0165), (Vec3::new(0.0, 0.060, -0.010), 0.0130), (Vec3::new(0.0, 0.125, 0.0), 0.0160), (Vec3::new(0.0, 0.150, 0.012), 0.0260), (Vec3::new(0.0, 0.180, 0.022), 0.0250), (Vec3::new(0.0, 0.198, 0.016), 0.0120)], 6, S::IRON);
        for i in 0..4 { let x = -0.027 + 0.018 * i as f32; k.lathe([x, 0.168, 0.036], [0.0, 0.0, 1.0], &[[0.0100, 0.0], [0.0110, 0.010], [0.0045, 0.018]], 5, S::STEEL); }
        k.gut(&[(Vec3::new(0.026, 0.142, 0.004), 0.010), (Vec3::new(0.030, 0.168, 0.026), 0.0085), (Vec3::new(0.014, 0.186, 0.036), 0.0055)], 4, S::IRON);
    });
    k.cube([FIST.x, FIST.y + 0.172, 0.243], [0.080, 0.080, 0.014], w.pin);
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// Which way an ear has to be turned to hear somebody there: up, and to the side.
fn hears(j: usize, at: Vec3) -> [f32; 2] {
    let q = if j == 0 { 1.0f32 } else { -1.0 };
    let d = (at - Vec3::new(q * 0.232, 0.76, -0.01)).normalize_or(Vec3::NEG_Z);
    // (as made it looks a little up, and a little outwards)
    [(d.y.asin().to_degrees() - 22.0).clamp(-40.0, 40.0), ((-d.x).atan2(-d.z).to_degrees() + q * 7.0).clamp(-170.0, 170.0)]
}
/// Laid back, as an animal does it.
const FLAT: [f32; 2] = [66.0, 118.0];
/// Into the house: over its shoulder, to where the stairs are.
const INWARDS: [f32; 2] = [-10.0, 148.0];

struct Parts { rib: [[Id; 2]; 5], ear: [Id; 2], flap: [Id; 6], eye: Id, lid: Id, knock: Id, bolt: Id, lamp: usize }
impl Parts {
    fn of(r: &Rig) -> Parts {
        let b = |n: &str| r.bone(n);
        let eye = b("eye");
        Parts { rib: [["rib00", "rib01"], ["rib10", "rib11"], ["rib20", "rib21"], ["rib30", "rib31"], ["rib40", "rib41"]].map(|v| v.map(b)), ear: ["ear0", "ear1"].map(b), flap: ["flap0", "flap1", "flap2", "flap3", "flap4", "flap5"].map(b), eye, lid: b("lid"), knock: b("knock"), bolt: b("bolt"), lamp: r.lamps.iter().position(|l| l.bone == eye).unwrap_or(0) }
    }
    /// So many degrees open, of the rib on that side (0: at their left).
    fn turn(j: usize, open: f32) -> f32 {
        if j == 0 { -open } else { open }
    }
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    alive(rig, p, n, 0);
    let q = Parts::of(rig);
    let (c, sd) = (n.clock, n.seed as u64);
    let h = &n.heads[0];
    let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    let (near, stare) = (since(n.clocks.near, 0.6, 1.6), since(n.clocks.stare, 0.5, 1.2));
    let fear = if h.awake() { soft((h.fear - 0.45) * 4.0) } else { 0.0 };
    let glad = if h.awake() { soft((h.glad - 0.2) * 4.0) * (1.0 - fear) } else { 0.0 };
    let night = soft((n.clocks.night - 0.45) * 5.0);
    let up = if h.awake() { 1.0 } else { 0.0 };
    // ---- the ribs breathe, from below upwards. By day they stand a finger open; looked at, they close by one; whoever it is glad of is let see in before they have rung
    let ajar = 9.0 * (1.0 - night) + 46.0 * glad * near * (1.0 - 0.7 * night) - 7.0 * stare * (1.0 - glad) - 9.0 * fear;
    // (at night a noise opens one)
    let one = (mix(sd ^ (c / 60.0) as u64) % 3) as usize + 1;
    for i in 0..5 {
        for j in 0..2 {
            let b = stir(c * 0.9 - i as f32 * 0.55, sd ^ 3) * 2.2 * up * (1.0 - 0.8 * fear) + fear * 0.7 * stir(c * 12.0, sd ^ (10 + i as u64 * 2 + j as u64));
            let noise = if i == one && j == (sd % 2) as usize { 30.0 * night * near * up * (1.0 - glad) } else { 0.0 };
            let slack = (1.0 - up) * [16.0, 5.0, 9.0, 3.0, 12.0][(i + j * 2) % 5];
            p.turn(q.rib[i][j], Vec3::Y, Parts::turn(j, (ajar * up + slack).max(-3.0) + b + noise));
        }
    }
    // ---- the ears turn after steps: one to the street, one to the stairs; and both to whoever is there. Flat, when she is afraid; hanging, when nobody is in
    for j in 0..2 {
        let g = if j == 0 { 1.0f32 } else { -1.0 };
        let s = sd ^ (40 + j as u64);
        // (now and then something happens somewhere)
        let k = (c * 0.19 + j as f32 * 0.5 + (sd % 7) as f32).floor();
        let u = soft(((c * 0.19 + j as f32 * 0.5 + (sd % 7) as f32) - k) * 5.0);
        let place = |k: f32| { let r = mix(s ^ k as i64 as u64); let a = [(r % 50) as f32 - 15.0, ((r >> 8) % 130) as f32 - 50.0]; if (j == (sd % 2) as usize) && r & 3 != 0 { [INWARDS[0] + a[0] * 0.2, INWARDS[1] - a[1] * 0.2] } else { a } };
        let (a, b) = (place(k - 1.0), place(k));
        let mut v = [a[0] + (b[0] - a[0]) * u, g * (a[1] + (b[1] - a[1]) * u)];
        if let Some(e) = n.eyes { let t = hears(j, e - Vec3::Y * 0.5); for i in 0..2 { v[i] += (t[i] - v[i]) * near; } }
        for (i, f) in [FLAT[0], g * FLAT[1]].into_iter().enumerate() { v[i] += (f - v[i]) * fear; }
        for (i, f) in [-52.0f32, g * 20.0].into_iter().enumerate() { v[i] += (f - v[i]) * (1.0 - up); }
        p.turn(q.ear[j], Vec3::X, v[0] + 2.0 * stir(c * 1.3, s ^ 5) * up);
        p.turn(q.ear[j], Vec3::Y, v[1] + 2.0 * stir(c * 1.1, s ^ 6) * up);
    }
    // ---- she follows whoever goes by, through the gaps; and the lamp does
    if let Some(e) = n.eyes {
        let d = e - Vec3::new(0.0, 0.40, 0.0);
        let (a, b) = ((-d.x).atan2((-d.z).max(0.15)).to_degrees(), (d.y / d.length().max(0.2)).asin().to_degrees());
        if h.awake() { p.turn(rig.bone("seat0"), Vec3::X, b.clamp(-12.0, 14.0) * 0.5 * near); p.turn(rig.bone("seat0"), Vec3::Y, a.clamp(-20.0, 20.0) * near); }
        p.turn(q.eye, Vec3::X, (b - 6.0).clamp(-34.0, 24.0) * near - 14.0 * (1.0 - near));
        p.turn(q.eye, Vec3::Y, a.clamp(-40.0, 40.0) * near);
    } else { p.turn(q.eye, Vec3::X, -14.0); }
    let blink = if stir(c * 0.9, sd ^ 60) > 0.86 { 1.0 } else { 0.0 };
    p.turn(q.lid, Vec3::X, if h.awake() { 46.0 * (0.25 + 0.75 * near.max(night * 0.5)) * (1.0 - blink) } else { 0.0 });
    p.lamp[q.lamp] = if h.awake() { 0.22 + 0.55 * night + 0.45 * near * (1.0 - glad * 0.8) } else { 0.05 };
    // ---- the fist opens and shuts on its hinge, like somebody who does not know whether to knock
    p.turn(q.knock, Vec3::X, -10.0 + up * 5.0 * stir(c * 0.8, sd ^ 70) + (1.0 - up) * -34.0);
}

// ------------------------------------------------------------------------------------------------ what is asked of it

/// What the shared scores have to know of it. `what`: which of them it is; for she has a cage before her, and whoever wants to get at her has to open that first.
struct Box_ { q: Parts, what: u8 }
/// "torn", "mend" and "wiped" as they are numbered everywhere.
const TORN: u8 = 2;
const MEND: u8 = 5;
impl Box_ {
    fn ribs(&self, s: &mut Score, t: f32, long: f32, open: f32, spread: f32, up: bool) -> f32 {
        let mut e = t;
        for i in 0..5 { for j in 0..2 { let u = t + spread * if up { i } else { 4 - i } as f32 + if j == 1 { 0.03 } else { 0.0 }; e = e.max(s.go(self.q.rib[i][j], Dof::RY, u, long, Parts::turn(j, open), Ease::Snap)); } }
        e
    }
}
/// How the ears hang when nobody uses them.
const DROOPS: [f32; 2] = [-52.0, 20.0];
impl Limb for Box_ {
    fn lies(&self, s: &mut Score, _: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let live = life > 0.5;
        let g = |j: usize| if j == 0 { 1.0f32 } else { -1.0 };
        if t <= 0.0 && long <= 0.0 {
            for b in self.q.rib.into_iter().flatten().chain(self.q.ear).chain([self.q.knock, self.q.lid]) { s.mine(b); }
            for i in 0..5 { for j in 0..2 { s.set(self.q.rib[i][j], Dof::RY, Parts::turn(j, if live && self.what == TORN { 54.0 + [6.0, -9.0, 0.0, 8.0, -4.0][(i + j * 3) % 5] } else if live { 9.0 } else { OPEN * 0.93 + [3.0, -4.0, 5.0, -2.0, 0.0][(i + j) % 5] })); } }
            // (somebody has bent them open already, and pulls)
            if self.what == TORN { for i in 0..5 { for j in 0..2 { let v = OPEN + [14.0, 2.0, 22.0, 6.0, 10.0][(i * 2 + j) % 5]; s.go(self.q.rib[i][j], Dof::RY, 0.0, 0.11, Parts::turn(j, v), Ease::Out); } } }
            for j in 0..2 { let v = if live { [0.0, 0.0] } else { DROOPS }; s.set(self.q.ear[j], Dof::RX, v[0]); s.set(self.q.ear[j], Dof::RY, g(j) * v[1]); }
            s.set(self.q.knock, Dof::RX, if live { -10.0 } else { -44.0 });
            s.set(self.q.lid, Dof::RX, if live { 20.0 } else { 0.0 });
            return t;
        }
        for j in 0..2 { let v = if live { [0.0, 0.0] } else { DROOPS }; let u = t + 0.12 * j as f32; s.go(self.q.ear[j], Dof::RX, u, long * 0.8, v[0], if live { Ease::Snap } else { Ease::Soft }); s.go(self.q.ear[j], Dof::RY, u, long * 0.8, g(j) * v[1], Ease::Soft); }
        s.go(self.q.knock, Dof::RX, t, long * 0.7, if live { -10.0 } else { -44.0 }, if live { Ease::Soft } else { Ease::Drop });
        s.go(self.q.lid, Dof::RX, t, long * 0.5, if live { 20.0 } else { 0.0 }, Ease::Soft);
        // ---- seen to: they stand open for as long as it lasts
        if self.what == MEND { let sp = if t < 0.5 { 0.015 } else { 0.07 }; self.ribs(s, if t < 0.5 { 0.0 } else { t + long * 0.3 }, 0.30, if t < 0.5 { OPEN } else if live { 9.0 } else { 14.0 }, sp, true); return t + long; }
        // (what holds the ribs up lets go of them, one here and one there: they were shut before)
        if s.now(self.q.rib[2][0], Dof::RY, t).abs() < 40.0 { for i in 0..5 { for j in 0..2 { let v = if live { 9.0 } else { [16.0, 5.0, 9.0, 3.0, 12.0][(i + j * 2) % 5] }; s.go(self.q.rib[i][j], Dof::RY, t + 0.05 * ((i * 3 + j) % 5) as f32, long * 0.6, Parts::turn(j, v), Ease::Soft); } } }
        t + long
    }
    fn tries(&self, s: &mut Score, _: &Rig, t: f32, i: usize) -> f32 {
        match i % 3 {
            // the fist knocks, once; or an ear pricks itself up; or a rib gives
            0 => { knocks(s, &self.q, t, &[0.0], 0.45, -44.0) + 0.1 }
            1 => { let e = self.q.ear[0]; let (a, b) = (s.now(e, Dof::RX, t), s.now(e, Dof::RY, t)); s.go(e, Dof::RX, t, 0.14, 14.0, Ease::Snap); s.go(e, Dof::RY, t, 0.14, b - 40.0, Ease::Snap); s.go(e, Dof::RX, t + 0.34, 0.4, a, Ease::Soft); s.go(e, Dof::RY, t + 0.34, 0.4, b, Ease::Soft); s.sound(t + 0.08, "arm.mill.head.finger", Spot::On(e, Vec3::ZERO), 0.25, 1.4); t + 0.75 }
            _ => { for (i, j) in [(1usize, 0usize), (3, 1)] { let b = self.q.rib[i][j]; let v = s.now(b, Dof::RY, t); s.go(b, Dof::RY, t, 0.12, v * 0.8 + Parts::turn(j, 3.0), Ease::Hit); s.go(b, Dof::RY, t + 0.2, 0.4, v, Ease::Soft); } s.sound(t + 0.1, "arm.mill.head.bar", Spot::On(self.q.rib[1][0], Vec3::ZERO), 0.3, 1.2); t + 0.62 }
        }
    }
    fn at(&self, _: &Rig) -> Spot {
        Spot::On(self.q.knock, Vec3::Y * 0.17)
    }
    fn comes(&self, s: &mut Score, _: &Rig, _: &Job, t: f32) -> f32 {
        // (one cannot get at her before they are open)
        if s.now(self.q.rib[2][0], Dof::RY, t).abs() > 40.0 { return t; }
        let sp = s.dice.range(0.05, 0.11);
        let up = s.dice.chance(0.5);
        s.sound(t, "arm.mill.head.bar", Spot::On(self.q.rib[0][0], Vec3::ZERO), 0.4, 0.9);
        self.ribs(s, t, 0.42, OPEN, sp, up)
    }
    fn goes(&self, s: &mut Score, _: &Rig, j: &Job, t: f32) -> f32 {
        // (round somebody they shut; round nobody they stay as they are)
        if j.option != 0 { return t; }
        let sp = s.dice.range(0.06, 0.12);
        let up = s.dice.chance(0.5);
        let e = self.ribs(s, t, 0.36, 9.0, sp, up);
        s.sound(e - 0.1, "arm.mill.head.bar", Spot::On(self.q.rib[2][0], Vec3::ZERO), 0.45, 0.8);
        e
    }
    fn aside(&self, s: &mut Score, _: &Rig, _: &Job, t: f32, until: f32) {
        // (nobody gets a cloth between them)
        self.ribs(s, t + 0.05, 0.40, OPEN, 0.05, true);
        s.sound(t + 0.1, "arm.mill.head.bar", Spot::On(self.q.rib[0][0], Vec3::ZERO), 0.3, 1.0);
        self.ribs(s, until - 0.45, 0.40, 9.0, 0.04, false);
    }
    fn fastens(&self, s: &mut Score, _: &Rig, _: &Job, t: f32) -> f32 {
        // the rod to the bolt: from here on the door is hers
        let b = self.q.bolt;
        s.mine(b);
        s.set(b, Dof::X, 0.060);
        s.set(b, Dof::RX, -95.0);
        s.go(b, Dof::X, t, 0.30, 0.0, Ease::Oil);
        let e = s.go(b, Dof::RX, t + 0.30, 0.20, 0.0, Ease::Hit);
        s.sound(e, "arm.mill.latch", Spot::On(b, Vec3::ZERO), 0.45, 1.3);
        e + 0.05
    }
    fn undoes(&self, s: &mut Score, _: &Rig, _: &Job, t: f32) -> f32 {
        let b = self.q.bolt;
        s.mine(b);
        let e = s.go(b, Dof::RX, t, 0.22, -95.0, Ease::Notch(2));
        s.sound(t, "arm.mill.unlatch", Spot::On(b, Vec3::ZERO), 0.45, 1.2);
        s.go(b, Dof::X, e, 0.30, 0.060, Ease::Oil)
    }
}
/// Knuckles on the inside of the wall, at those moments; and back to where they were.
fn knocks(s: &mut Score, q: &Parts, t: f32, at: &[f32], loud: f32, rest: f32) -> f32 {
    let mut e = t;
    s.go(q.knock, Dof::RX, (t - 0.16).max(0.0), 0.16, -26.0, Ease::Soft);
    for (i, a) in at.iter().enumerate() {
        let u = t + a;
        s.go(q.knock, Dof::RX, u, 0.065, 21.0, Ease::Hit);
        e = s.go(q.knock, Dof::RX, u + 0.075, 0.095, -20.0, Ease::Out);
        s.sound(u + 0.06, "arm.mill.head.knuckle", Spot::On(q.knock, Vec3::new(0.0, 0.17, 0.05)), loud, 0.72 + 0.03 * (i % 2) as f32);
        s.fx(u + 0.06, 0.12, Fx::Dust, Spot::On(q.knock, Vec3::new(0.0, 0.17, 0.05)), [0.0, -1.0, 0.0], 0.15);
    }
    s.go(q.knock, Dof::RX, e, 0.30, rest, Ease::Soft)
}
/// How one knocks for whoever is in: everybody here has a knock of their own.
fn rhythm(s: &mut Score) -> Vec<f32> {
    let k = s.dice.range(0.85, 1.2);
    let v: &[f32] = [&[0.0f32, 0.22, 0.44][..], &[0.0, 0.18, 0.58], &[0.0, 0.40, 0.58, 0.76], &[0.0, 0.17, 0.34, 0.70, 0.87], &[0.0, 0.55]][s.dice.below(5)];
    v.iter().map(|x| x * k).collect()
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Parts::of(rig);
    let j = &Job { place: 0, ..*j };
    let b = Box_ { q, what: j.option };
    if shared(&mut s, rig, spec, j, &b) { return s.done(); }
    let m = mind(j);
    let k = s.dice.range(0.84, 1.20);
    match MAKE.options.get(j.option as usize).map_or("", |o| o.id) {
        "answer" => answers(&mut s, rig, &b, j, &m, k, false),
        "nobody" => nobody(&mut s, rig, &b, j, &m, k),
        "refuse" => refuses(&mut s, rig, &b, j, &m, k),
        "lie" => lies(&mut s, rig, &b, j, &m, k),
        "friend" => answers(&mut s, rig, &b, j, &m, k, true),
        "night" => at_night(&mut s, rig, &b, j, &m, k),
        _ => empty(&mut s, &b, k),
    }
    s.done()
}
/// Everything that is seen of it belongs to the score, as it stands by itself.
fn begins(s: &mut Score, b: &Box_, ajar: f32, how: &Manner) {
    for r in b.q.rib.into_iter().flatten().chain(b.q.ear).chain([b.q.knock, b.q.lid, b.q.eye]) { s.mine(r); }
    for i in 0..5 { for j in 0..2 { s.set(b.q.rib[i][j], Dof::RY, Parts::turn(j, ajar)); } }
    s.set(b.q.knock, Dof::RX, -10.0);
    s.set(b.q.lid, Dof::RX, 20.0);
    s.set(b.q.eye, Dof::RX, -8.0);
    // (whoever is afraid has laid them flat)
    for j in 0..2 { let v = if how.tells() { FLAT } else { [0.0, 0.0] }; s.set(b.q.ear[j], Dof::RX, v[0]); s.set(b.q.ear[j], Dof::RY, if j == 0 { v[1] } else { -v[1] }); }
    s.mine_lamp(b.q.lamp);
    s.lamp(b.q.lamp, 0.0, 0.0, 0.45);
}
fn ears(s: &mut Score, b: &Box_, t: f32, long: f32, to: [f32; 2], one: bool) -> f32 {
    let mut e = t;
    for j in 0..2 { if one && j == 0 { continue; } let g = if j == 0 { 1.0f32 } else { -1.0 }; let u = t + if j == 0 { 0.0 } else { 0.10 }; s.go(b.q.ear[j], Dof::RX, u, long, to[0], Ease::Snap); e = s.go(b.q.ear[j], Dof::RY, u, long, g * to[1], Ease::Snap); }
    e
}
/// The bell goes; the ribs open from below upwards; a lamp in the face; and she reads it. Says when she has.
#[allow(clippy::too_many_arguments)]
fn looks(s: &mut Score, rig: &Rig, b: &Box_, m: &Mind, k: f32, open: f32, lamp: f32) -> f32 {
    let how = Manner::of(m);
    s.sound(0.0, "arm.mill.head.ring", Spot::On(b.q.eye, Vec3::ZERO), 0.35, 1.5);
    // (the ears were there before the bell was)
    if !how.tells() { ears(s, b, 0.02, 0.18, [0.0, 0.0], false); }
    let t = (0.12 + how.waits * s.dice.range(0.5, 1.0)).min(0.9);
    let spread = s.dice.range(0.045, 0.110) * k / how.pace;
    let e = b.ribs(s, t, 0.40 * k / how.pace, open * how.far, spread, true);
    for i in 0..5 { s.sound(t + spread * i as f32, "arm.mill.head.bar", Spot::On(b.q.rib[i][0], Vec3::ZERO), 0.22, 0.9 + 0.07 * i as f32); }
    s.go(b.q.lid, Dof::RX, t, 0.2, if lamp > 0.8 { 58.0 } else { 14.0 }, Ease::Snap);
    s.lamp(b.q.lamp, t + 0.1, 0.12, lamp);
    s.go(b.q.eye, Dof::RX, t, 0.35, -2.0, Ease::Snap);
    if m.on {
        s.sees(0, t, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO)));
        let (seat, v) = (rig.bone("seat0"), s.dice.range(-6.0, 6.0));
        s.go(seat, Dof::RY, t + 0.2, 0.35, v, Ease::Soft);
        s.go(seat, Dof::Z, t + 0.2, 0.45, -0.030 * how.far, Ease::Soft);
    }
    e + s.dice.range(0.35, 0.85) * k
}
/// And shut again, from whichever end.
fn shuts(s: &mut Score, rig: &Rig, b: &Box_, t: f32, k: f32) {
    let seat = rig.bone("seat0");
    s.go(seat, Dof::Z, t, 0.4, 0.0, Ease::Soft);
    s.go(seat, Dof::RY, t, 0.4, 0.0, Ease::Soft);
    s.lamp(b.q.lamp, t + 0.2, 0.4, 0.45);
    s.go(b.q.lid, Dof::RX, t + 0.2, 0.3, 20.0, Ease::Soft);
    s.go(b.q.eye, Dof::RX, t + 0.2, 0.4, -8.0, Ease::Soft);
    let (sp, up) = (s.dice.range(0.05, 0.13), s.dice.chance(0.5));
    let e = b.ribs(s, t + 0.10, 0.36 * k, 9.0, sp, up);
    s.sound(e - 0.08, "arm.mill.head.bar", Spot::On(b.q.rib[2][0], Vec3::ZERO), 0.35, 0.8);
    let e = ears(s, b, t + 0.3, 0.4, [0.0, 0.0], false).max(e);
    s.end(e + 0.15);
}
/// So many flaps fall; one of them may stick, and is helped by the next. Says when the last is down.
fn falls(s: &mut Score, b: &Box_, t: f32, many: usize) -> f32 {
    let mut order = [0usize, 1, 2, 3, 4, 5];
    match s.dice.below(3) { 0 => {} 1 => order.reverse(), _ => s.dice.shuffle(&mut order) }
    let sticks = if many > 0 && s.dice.chance(0.22) { s.dice.below(many) } else { 9 };
    let (mut t, mut e) = (t, t);
    for (i, f) in order.into_iter().take(many).enumerate() {
        let q = b.q.flap[f];
        if i == sticks {
            let a = s.go(q, Dof::RX, t, 0.08, -24.0, Ease::Hit);
            s.sound(a, "arm.mill.head.plate", Spot::On(q, Vec3::ZERO), 0.2, 1.4);
            let w = s.dice.range(0.35, 0.8);
            e = s.go(q, Dof::RX, a + w, 0.10, -112.0, Ease::Hit);
        } else { e = s.go(q, Dof::RX, t, 0.16, -112.0, Ease::Hit).max(e); }
        s.sound(e - 0.04, "arm.mill.head.plate", Spot::On(q, Vec3::ZERO), 0.42, 0.95 + 0.05 * f as f32);
        s.go(q, Dof::RX, e, 0.06, -100.0, Ease::Out);
        s.go(q, Dof::RX, e + 0.06, 0.06, -110.0, Ease::Soft);
        t += s.dice.range(0.11, 0.30);
    }
    e
}
fn up_again(s: &mut Score, b: &Box_, t: f32) -> f32 {
    let mut e = t;
    for (i, q) in b.q.flap.into_iter().enumerate() { if s.now(q, Dof::RX, t).abs() > 1.0 { e = s.go(q, Dof::RX, t + 0.05 * i as f32, 0.20, 0.0, Ease::Snap); s.sound(e, "arm.mill.head.plate", Spot::On(q, Vec3::ZERO), 0.18, 1.3); } }
    e
}
fn many(j: &Job) -> usize {
    (j.much.round().clamp(0.0, 6.0)) as usize
}

/// Who is in: a flap for each, and the knuckles, on the inside. For somebody she knows there is no lamp, and no waiting.
#[allow(clippy::too_many_arguments)]
fn answers(s: &mut Score, rig: &Rig, b: &Box_, j: &Job, m: &Mind, k: f32, friend: bool) {
    let how = Manner::of(m);
    let on = awake(j);
    // (kindly: open before anybody has rung)
    begins(s, b, if friend || how.kind() { 40.0 } else { 9.0 }, &how);
    let k = if friend { k * 0.70 } else { k };
    let seen = if friend { looks(s, rig, b, m, k * 0.8, OPEN * 1.04, 0.10) - 0.35 } else { looks(s, rig, b, m, k, OPEN * 0.72, 1.25) };
    // ---- she thinks of who is there
    let n = many(j);
    let ins = seen + 0.05;
    ears(s, b, ins, 0.16, INWARDS, true);
    let e = falls(s, b, ins + 0.15, n);
    let r = rhythm(s);
    let at = if n > 0 && !how.is(Mood::Quiet) { knocks(s, &b.q, e - 0.25, &r, 0.75 * how.hard, -10.0) } else { e + 0.3 };
    let serve = e.max(if friend { 0.7 } else { 1.4 });
    s.deed(serve, Deed::Serve(0));
    // (whoever has gone quiet lets the flaps speak)
    if on && !how.omits() { s.say(serve + 0.1, Voice::Head, if friend { "friend" } else { "answer" }); }
    if on { s.sees(0, serve - 0.2, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    ears(s, b, at.max(serve) - 0.1, 0.25, [0.0, 0.0], false);
    let w = s.dice.range(0.5, 1.1) * k;
    let t = at.max(serve + 0.5) + w;
    let u = up_again(s, b, t);
    shuts(s, rig, b, t + 0.1, k);
    s.end(u + 0.1);
}

/// She knocks; both ears go inwards; and she listens for longer than one would have to. Then they come back.
fn nobody(s: &mut Score, rig: &Rig, b: &Box_, j: &Job, m: &Mind, k: f32) {
    let on = awake(j);
    begins(s, b, 9.0, &Manner::of(m));
    let seen = looks(s, rig, b, m, k * 0.85, OPEN * 0.70, 1.2) - 0.2;
    let r = rhythm(s);
    let e = knocks(s, &b.q, seen, &r, 0.7, -14.0);
    // ---- it is quiet
    let g = ears(s, b, e - 0.35, 0.20, INWARDS, false);
    let c = Throat::of(rig, 0);
    if on { s.sees(0, g - 0.2, Some(Spot::On(b.q.knock, Vec3::new(0.0, 0.17, 0.2)))); s.go(c.seat, Dof::RY, g - 0.1, 0.4, 16.0, Ease::Soft); }
    let mut t = g + s.dice.range(0.5, 1.3) * k;
    if s.dice.chance(0.40) { t = knocks(s, &b.q, t, &r[..r.len().min(2)], 0.85, -14.0) + s.dice.range(0.3, 0.9) * k; }
    // a flap half falls, as if somebody had; and stays there
    if s.dice.chance(0.35) { let q = b.q.flap[s.dice.below(6)]; let a = s.go(q, Dof::RX, t - 0.4, 0.10, -34.0, Ease::Hit); s.sound(a, "arm.mill.head.plate", Spot::On(q, Vec3::ZERO), 0.25, 1.5); }
    ears(s, b, t, 0.45, [0.0, 0.0], false);
    s.go(c.seat, Dof::RY, t, 0.35, 0.0, Ease::Soft);
    if on { s.sees(0, t + 0.05, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO))); }
    s.deed(t + 0.25, Deed::Serve(0));
    if on && !Manner::of(m).omits() { s.say(t + 0.35, Voice::Head, "nobody"); }
    let u = up_again(s, b, t + 1.0);
    shuts(s, rig, b, t + 0.9 * k, k);
    s.end(u + 0.1);
}

/// Not to you: one rib after another shuts, and what she says comes through them.
fn refuses(s: &mut Score, rig: &Rig, b: &Box_, j: &Job, m: &Mind, k: f32) {
    let on = awake(j);
    begins(s, b, 9.0, &Manner::of(m));
    let seen = looks(s, rig, b, m, k * 0.75, OPEN * 0.62, 1.25) - 0.15;
    let up = s.dice.chance(0.5);
    let last = if up { 4 } else { 0 };
    let spread = s.dice.range(0.07, 0.15) * k;
    let mut e = seen;
    for i in 0..5 {
        let o = if up { i } else { 4 - i };
        let wait = if o == last { s.dice.range(0.25, 0.7) * k } else { 0.0 };
        for g in 0..2 { e = s.go(b.q.rib[o][g], Dof::RY, seen + spread * i as f32 + wait + 0.02 * g as f32, 0.16, Parts::turn(g, -1.0), Ease::Hit); }
        s.sound(e, "arm.mill.head.bar", Spot::On(b.q.rib[o][0], Vec3::ZERO), 0.45, 0.7 + 0.06 * i as f32);
    }
    s.cue(e, What::Jolt(0.03));
    s.deed(e.max(1.0), Deed::Serve(0));
    let c = Throat::of(rig, 0);
    s.go(c.seat, Dof::Z, e - 0.2, 0.3, 0.003, Ease::Soft);
    if on { s.say(e + 0.1, Voice::Head, "refuse"); }
    // ---- the lamp stays in their face, or goes out
    if s.dice.chance(0.5) { s.lamp(b.q.lamp, e + 0.1, 0.05, 0.0); s.go(b.q.lid, Dof::RX, e + 0.1, 0.08, -4.0, Ease::Hit); } else { s.lamp(b.q.lamp, e + 0.1, 0.3, 1.6); }
    let w = s.dice.range(0.7, 1.4) * k;
    let t = e + w;
    for i in 0..5 { for g in 0..2 { s.go(b.q.rib[i][g], Dof::RY, t + 0.05 * i as f32, 0.4, Parts::turn(g, 9.0), Ease::Soft); } }
    s.lamp(b.q.lamp, t, 0.4, 0.45);
    s.go(b.q.lid, Dof::RX, t, 0.3, 20.0, Ease::Soft);
    s.go(b.q.eye, Dof::RX, t, 0.4, -8.0, Ease::Soft);
    s.go(c.seat, Dof::Z, t, 0.4, 0.0, Ease::Soft);
    s.go(c.seat, Dof::RY, t, 0.4, 0.0, Ease::Soft);
    s.end(t + 0.75);
}

/// She has been told to say that nobody is in. The ears go to where the steps are; the knuckles do not knock; the lamp goes out a moment too early; and her eyes go to the
/// door, and back. One of the four she remembers not to do. Whoever has learnt it can tell.
fn lies(s: &mut Score, rig: &Rig, b: &Box_, j: &Job, m: &Mind, k: f32) {
    let on = awake(j);
    begins(s, b, 9.0, &Manner::of(m));
    let without = s.dice.below(4);
    let seen = looks(s, rig, b, m, k * 0.9, OPEN * 0.62, 1.2);
    let c = Throat::of(rig, 0);
    // ---- the ears know where they are in there: they go after somebody who is walking
    let mut t = seen;
    if without != 0 {
        ears(s, b, t, 0.16, INWARDS, false);
        let g = [1.0f32, -1.0];
        for j_ in 0..2 { s.go(b.q.ear[j_], Dof::RY, t + 0.45, 0.6, g[j_] * (INWARDS[1] - 26.0), Ease::Soft); }
    }
    // ---- the fist lifts itself; and does not
    if without == 1 { let r = rhythm(s); knocks(s, &b.q, t + 0.2, &r[..2], 0.4, -10.0); }
    else { s.go(b.q.knock, Dof::RX, t + 0.15, 0.22, -24.0, Ease::Soft); s.go(b.q.knock, Dof::RX, t + 0.55, 0.25, 5.0, Ease::Stalk); s.go(b.q.knock, Dof::RX, t + 0.95, 0.40, -10.0, Ease::Soft); }
    t += s.dice.range(0.55, 0.95) * k;
    // ---- her eyes: to the door, and back
    if without != 2 {
        s.eyes(0, t, Some(Spot::On(b.q.bolt, Vec3::new(0.9, 0.1, 0.0))));
        s.go(c.seat, Dof::RY, t + 0.05, 0.12, -7.0, Ease::Snap);
        let w = s.dice.range(0.22, 0.45);
        s.eyes(0, t + w, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO)));
        s.go(c.seat, Dof::RY, t + w, 0.18, 0.0, Ease::Soft);
        s.eyes(0, t + w + 0.9, None);
        t += w + 0.1;
    }
    if without != 3 { s.lamp(b.q.lamp, t - 0.05, 0.05, 0.0); s.go(b.q.lid, Dof::RX, t - 0.05, 0.08, -2.0, Ease::Hit); }
    ears(s, b, t + 0.1, 0.2, [0.0, 0.0], false);
    s.deed(t + 0.15, Deed::Serve(0));
    if on { s.say(t + 0.2, Voice::Head, "lie"); }
    s.cue(t, What::Dread(0.03));
    let w = s.dice.range(0.7, 1.2);
    shuts(s, rig, b, t + w, k * 0.8);
}

/// At night: one rib, one eye, and nothing for a while.
fn at_night(s: &mut Score, rig: &Rig, b: &Box_, j: &Job, m: &Mind, k: f32) {
    let on = awake(j);
    let k = k / Manner::of(m).pace.clamp(0.8, 1.2);
    begins(s, b, -1.0, &Manner::of(m));
    s.lamp(b.q.lamp, 0.0, 0.0, 0.15);
    s.set(b.q.lid, Dof::RX, 0.0);
    s.sound(0.0, "arm.mill.head.ring", Spot::On(b.q.eye, Vec3::ZERO), 0.22, 1.5);
    ears(s, b, 0.05, 0.25, [0.0, 0.0], false);
    // ---- which rib, and which eye is behind it
    let g = s.dice.below(2);
    let i = 1 + s.dice.below(2);
    let t = s.dice.range(0.3, 0.8) * k;
    let r = b.q.rib[i][g];
    let open = s.dice.range(30.0, 46.0);
    s.go(r, Dof::RY, t, 0.55 * k, Parts::turn(g, open), Ease::Stalk);
    s.sound(t + 0.1, "arm.mill.head.bar", Spot::On(r, Vec3::ZERO), 0.22, 0.8);
    let c = Throat::of(rig, 0);
    s.go(c.seat, Dof::RY, t + 0.1, 0.5 * k, if g == 0 { 13.0 } else { -13.0 }, Ease::Soft);
    s.go(c.seat, Dof::Z, t + 0.1, 0.5 * k, -0.035, Ease::Soft);
    if on {
        s.sees(0, t, Some(Spot::Of(user(rig), J::Face, Vec3::ZERO)));
        // (the other one stays shut)
        let shut = if g == 0 { 1 } else { 0 };
        s.lid(0, shut, 0.0, 0.0, Some(0.05));
    }
    s.go(b.q.lid, Dof::RX, t + 0.3, 0.25, 22.0, Ease::Soft);
    s.lamp(b.q.lamp, t + 0.35, 0.3, 0.60);
    let says = t + 0.55 * k + s.dice.range(0.25, 1.0) * k;
    let n = many(j);
    let e = falls(s, b, says - 0.1, n.min(3));
    s.deed(e.max(says), Deed::Serve(0));
    if on { s.say(says + 0.1, Voice::Head, "night"); }
    let u = e.max(says) + s.dice.range(0.6, 1.1) * k;
    s.go(r, Dof::RY, u, 0.40, Parts::turn(g, -1.0), Ease::Hit);
    s.sound(u + 0.36, "arm.mill.head.bar", Spot::On(r, Vec3::ZERO), 0.3, 0.7);
    if on { for e in 0..2 { s.lid(0, e, u + 0.3, 0.25, Some(1.0)); s.lid(0, e, u + 0.6, 0.02, None); } }
    s.go(c.seat, Dof::RY, u, 0.4, 0.0, Ease::Soft);
    s.go(c.seat, Dof::Z, u, 0.4, 0.0, Ease::Soft);
    s.lamp(b.q.lamp, u + 0.2, 0.2, 0.15);
    s.go(b.q.lid, Dof::RX, u + 0.2, 0.2, 0.0, Ease::Soft);
    let v = up_again(s, b, u + 0.1);
    s.end(v.max(u + 0.6) + 0.05);
}

/// It rings, somewhere. The ribs do not open; one of them twitches.
fn empty(s: &mut Score, b: &Box_, k: f32) {
    for r in b.q.rib.into_iter().flatten().chain([b.q.knock]) { s.mine(r); }
    let slack = |i: usize, j: usize| [16.0f32, 5.0, 9.0, 3.0, 12.0][(i + j * 2) % 5];
    for i in 0..5 { for j in 0..2 { s.set(b.q.rib[i][j], Dof::RY, Parts::turn(j, slack(i, j))); } }
    s.set(b.q.knock, Dof::RX, -44.0);
    let rings = s.dice.int(1, 3);
    for i in 0..rings { s.sound(0.05 + 0.32 * i as f32, "arm.mill.head.ring", Spot::at([0.0, 0.4, 0.6]), 0.25, 1.1); }
    let t = 0.3 + s.dice.range(0.1, 0.5) * k;
    let (i, g) = (s.dice.below(5), s.dice.below(2));
    let r = b.q.rib[i][g];
    s.go(r, Dof::RY, t, 0.10, Parts::turn(g, slack(i, g) + 16.0), Ease::Out);
    s.go(r, Dof::RY, t + 0.14, 0.12, Parts::turn(g, slack(i, g) + 4.0), Ease::Drop);
    s.go(r, Dof::RY, t + 0.30, 0.4, Parts::turn(g, slack(i, g)), Ease::Soft);
    s.sound(t + 0.25, "arm.mill.head.bar", Spot::On(r, Vec3::ZERO), 0.3, 0.7);
    if s.dice.chance(0.5) { let e = b.q.ear[1 - g]; s.go(e, Dof::RX, t + 0.2, 0.12, 14.0, Ease::Snap); s.go(e, Dof::RX, t + 0.45, 0.5, 0.0, Ease::Soft); }
    s.deed((0.8 * k).max(t), Deed::Serve(0));
    let w = s.dice.range(0.7, 1.4);
    s.end(t + w);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(rig: &Rig, what: &str, seed: u64, much: f32) -> (Score, f32) {
        let mind = Mind { there: true, on: true, class: (seed % 5) as u8, fear: [0.1, 0.9][(seed % 4 == 3) as usize], mute: [0.0, 0.8][(seed % 4 == 2) as usize], ..Default::default() };
        let s = (MAKE.score)(rig, &Spec::default(), &Job { option: MAKE.option(what).unwrap(), seed, has: 1, tall: 1.65, grade: 3, awake: true, much, at: Vec3::new(0.0, 1.5, -1.0), mind, ..Default::default() });
        let t = s.cues.iter().find(|c| c.what == What::Deed(Deed::Serve(0))).expect("it serves").t;
        (s, t)
    }
    /// Whoever rings can count the flaps.
    #[test]
    fn a_flap_falls_for_everybody_who_is_in() {
        let rig = MAKE.bones(&Spec::default());
        let q = Parts::of(&rig);
        for many in 0..=6usize {
            for what in ["answer", "friend"] {
                for seed in 0..12u64 {
                    let (s, t) = asked(&rig, what, seed, many as f32);
                    assert_eq!(q.flap.iter().filter(|f| s.now(**f, Dof::RX, t + 0.13) < -90.0).count(), many, "{what}, {seed}");
                }
            }
        }
    }
    /// She has been told to say that nobody is in. Whoever has learnt what to look for can tell: the ears go after somebody, it does not knock, and the lamp goes out too early. She thinks of
    /// one of them at most.
    #[test]
    fn one_can_tell_when_she_lies() {
        let rig = MAKE.bones(&Spec::default());
        let q = Parts::of(&rig);
        let mut without = [0; 3];
        for seed in 0..60u64 {
            let (s, t) = asked(&rig, "lie", seed, 0.0);
            let steps = (0..60).map(|i| t * i as f32 / 60.0);
            let ears = steps.clone().any(|u| s.now(q.ear[0], Dof::RY, u).abs() > 100.0 && s.now(q.ear[1], Dof::RY, u).abs() > 100.0);
            let quiet = !s.cues.iter().any(|c| matches!(c.what, What::Sound("arm.mill.head.knuckle", ..)));
            let dark = s.now(q.lid, Dof::RX, t) < 1.0;
            for (i, sign) in [ears, quiet, dark].into_iter().enumerate() { without[i] += !sign as i32 }
            assert!([ears, quiet, dark].into_iter().filter(|x| *x).count() >= 2, "{seed}: ears {ears}, no knock {quiet}, lamp out {dark}");
        }
        assert!(without.iter().all(|n| *n > 2), "she always remembers the same: {without:?}");
    }
}
