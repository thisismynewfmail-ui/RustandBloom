//! The till. A trunk with a counter for shoulders; whoever knows what things cost stands on it by the neck, and has been given one hand back: it turns
//! things over, takes coins out of palms, rings them, counts change into a row. The drawer is fastened to her: two rods go from it up behind her ears, and
//! every time it opens it goes right through her.
//!
//! What the numbers of a job mean: `much` what it comes to, as it is to stand on the drums; `kind` how many coins (0: as it comes), of change (`sale`) or laid down (`short`); `at` where whoever
//! pays stands, or the door that a thief makes for. Serve(0) is the second at which it is said, paid, refused; Serve(1): it has hold of them.
//! `Now::state`: 0 open, about .25 somebody near has something in their hand (the figures begin to creep), 1 the shop is shut.

use super::throat::{self, with_shared, Limb, Manner, Mood, Throat};
use super::*;
use crate::body::J;
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{Stuff, Weave};
use crate::rig::{Arm, Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat};

pub const MAKE: Make = Make {
    id: "till",
    name: "attended till",
    sort: Sort::Head,
    room: [1.0, 0.875, 1.5625],
    options: with_shared![
        Choice { id: "price", name: "What is it worth?", about: "It turns it over once, and does not take it.", takes: takes::HEAD },
        Choice { id: "naught", name: "Hold out an empty hand", about: "It opens beneath yours, and waits.", takes: takes::HEAD },
        Choice { id: "sale", name: "Pay", about: "Looked at, rung, swallowed. The drawer goes through her.", takes: takes::HEAD },
        Choice { id: "short", name: "Pay too little", about: "Counted, looked at, and pushed back one by one.", takes: takes::HEAD },
        Choice { id: "refuse", name: "Be refused", about: "A hand laid flat over it.", takes: takes::HEAD },
        Choice { id: "thief", name: "Take something", about: "It comes down like a trap.", takes: takes::HEAD },
        Choice { id: "count", name: "Cash up", about: "The drawer is held out, and her head with it.", takes: takes::HEAD },
        Choice { id: "empty", name: "Nobody in it", about: "The drawer comes out, and goes in.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [1.02, 24.0, 12.0, 2.7],
};

/// The end of the neck: `berths::seat_at` has the same.
const NECK: P3 = [-0.169, 1.019, 0.081];
/// How high the counter is.
const TOP: f32 = 0.915;
/// Where the arm comes up out of it, how high its shoulder is over that, and how long it is.
const ROOT: P3 = [0.365, TOP, 0.075];
const LIFT: f32 = 0.075;
const LONG: [f32; 2] = [0.39, 0.37];

// ------------------------------------------------------------------------------------------------ what it is made of

/// What such things are made of, in which house.
#[derive(Clone, Copy)]
pub(super) struct Dress {
    pub bone: Stuff,
    pub iron: Stuff,
    /// what lies uppermost and is wiped
    pub top: Stuff,
    /// what shines
    pub trim: Stuff,
    pub gut: Stuff,
    pub lamp: Stuff,
    pub rgb: [f32; 3],
    /// paper and enamel that figures stand on, and what they are written in
    pub card: Stuff,
    pub ink: [u8; 4],
    /// mended with whatever there was
    pub poor: bool,
}
pub(super) fn dress(s: &Spec) -> Dress {
    let poor = s.variant == 1;
    if s.house == 1 {
        Dress { bone: S::BLACK_IRON.lit(1.3).rust(0.06, 5.0), iron: S::BLACK_IRON, top: S::PLATE_DARK.lit(1.2).rust(if poor { 0.34 } else { 0.10 }, 6.0), trim: S::STEEL, gut: S::SINEW_DARK, lamp: S::LAMP_COLD, rgb: [0.62, 0.82, 1.0], card: S::BLACK_IRON.rust(0.0, 4.0).grain(0.4).edge(0.0).run(0.0), ink: [196, 222, 236, 255], poor }
    } else {
        Dress { bone: S::BONE.rust(if poor { 0.20 } else { 0.09 }, 6.0), iron: S::BLACK_IRON.rust(if poor { 0.26 } else { 0.10 }, 7.0), top: S::ENAMEL_GREEN.rust(if poor { 0.40 } else { 0.07 }, 5.0), trim: S::BRASS.rust(if poor { 0.22 } else { 0.08 }, 5.0), gut: S::SINEW, lamp: S::LAMP_AMBER, rgb: [1.0, 0.62, 0.25], card: S::ENAMEL.weave(Weave::Cast).lit(1.12).rust(0.0, 4.0).grain(0.35).edge(0.0).run(0.0), ink: [26, 21, 19, 255], poor }
    }
}
/// Something that has to be read: it is painted `by` times as finely as everything else. (What is made inside is measured `by` times as large.)
pub(super) fn fine<R>(k: &mut Bench, by: f32, f: impl FnOnce(&mut Bench) -> R) -> R {
    k.within(Affine3A::from_scale(Vec3::splat(1.0 / by)), f)
}
/// Figures, three squares by five.
pub(super) const FIGURE: [[u8; 5]; 10] = [[7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [6, 1, 2, 4, 7], [6, 1, 2, 1, 6], [5, 5, 7, 1, 1], [7, 4, 6, 1, 6], [3, 4, 7, 5, 7], [7, 1, 2, 2, 2], [7, 5, 7, 5, 7], [7, 5, 7, 1, 6]];
/// A drum with the ten figures round it, about its own middle, its axle along x. Nought looks to the front, slanting upwards; turned by 36 degrees more it says one more.
pub(super) fn figures(k: &mut Bench, r: f32, wide: f32, m: Stuff, ink: [u8; 4]) {
    fine(k, 5.0, |k| {
        k.tube([-wide * 2.5, 0.0, 0.0], [wide * 2.5, 0.0, 0.0], r * 5.0, 10, m).draw(F::Skin, |t, _| {
            for (n, g) in FIGURE.iter().enumerate() {
                let u = ((n + 3) % 10) as f32 * t.w as f32 / 10.0 + (t.w as f32 / 10.0 - 5.0) * 0.5;
                let v = (t.h - 3) / 2;
                for (y, row) in g.iter().enumerate() { for x in 0..3 { if row >> (2 - x) & 1 == 1 { t.put((u + 0.5) as i32 + y as i32, v + x, ink); } } }
            }
        });
    });
}
/// A thin arm without hoses, whose parts are dressed by whoever wants it: foot, upper, fore, wrist, tool. Its elbow is up. Says which arm it is.
pub(super) fn bare_arm(k: &mut Bench, name: &str, at: P3, deg: P3, long: [f32; 3], lift: f32, home: (Vec3, Vec3)) -> usize {
    let foot = k.bone_r(&format!("{name}.foot"), at, deg);
    let part = |k: &mut Bench, on: Id, what: &str, at: P3| k.on(on, |k| k.bone(&format!("{name}.{what}"), at));
    let upper = part(k, foot, "upper", [0.0, lift, 0.0]);
    let fore = part(k, upper, "fore", [0.0, long[0], 0.0]);
    let wrist = part(k, fore, "wrist", [0.0, long[1], 0.0]);
    let tool = part(k, wrist, "tool", [0.0; 3]);
    k.arms.push(Arm { name: name.into(), foot, upper, fore, wrist, tool, lift, lead: 0.0, l1: long[0], l2: long[1], l3: long[2], bend: 1.0, fingers: vec![], home, free: false });
    k.arms.len() - 1
}
/// Something small comes out of the hand of whoever uses the thing, in a curve, and is there. From then on it is again where it is told to be from its joint (`lies`: how far off that
/// place is). Says when. (Nothing here is there all of a sudden, and nothing is gone.)
pub(super) fn from_the_hand(s: &mut Score, rig: &Rig, b: Id, t: f32, long: f32, to: Spot, lies: Vec3) -> f32 {
    s.rides(rig, b, 0.0, 0.0, Spot::Of(throat::user(rig), J::HandR, PALM_OF), Quat::IDENTITY, Ease::Line, [0.0; 3]);
    s.go(b, Dof::Size, t, 0.01, 0.0, Ease::Line);
    let e = s.rides(rig, b, t, long, to, Quat::from_rotation_x(2.6), Ease::Line, [0.0, 0.07, 0.0]);
    s.returns(rig, b, e, 0.01, Ease::Line, [0.0; 3]);
    for (d, v) in [(Dof::X, lies.x), (Dof::Y, lies.y), (Dof::Z, lies.z)] { s.go(b, d, e, 0.01, v, Ease::Line); }
    e + 0.01
}
/// And it is taken: it goes over into their hand, and is theirs. Says when.
pub(super) fn is_taken(s: &mut Score, rig: &Rig, b: Id, t: f32, long: f32) -> f32 {
    let e = s.rides(rig, b, t, long, Spot::Of(throat::user(rig), J::HandR, PALM_OF), Quat::IDENTITY, Ease::Soft, [0.0, 0.05, 0.0]);
    for d in [Dof::X, Dof::Y, Dof::Z, Dof::RX, Dof::RY, Dof::RZ] { s.go(b, d, t, long, 0.0, Ease::Soft); }
    s.go(b, Dof::Size, e, 0.01, -1.0, Ease::Line);
    s.returns(rig, b, e + 0.02, 0.01, Ease::Line, [0.0; 3]);
    e
}
const PALM_OF: Vec3 = Vec3::new(0.0, -0.05, 0.0);
/// A thin ring, lying down.
pub(super) fn hoop(k: &mut Bench, c: P3, r: f32, thick: f32, m: Stuff) {
    let c = Vec3::from(c);
    k.gut(&(0..=9).map(|i| { let a = (i as f32 * 40.0).to_radians(); (c + Vec3::new(a.sin() * r, 0.0, a.cos() * r), thick) }).collect::<Vec<_>>(), 4, m);
}
/// Bones one over the other along a way, their spurs to the back: fewer corners than those of the great machines have, for things that one stands before.
pub(super) fn backbone(k: &mut Bench, path: &[(P3, f32)], back: P3, m: Stuff, wire: Stuff) {
    let one = k.cast(|k| {
        k.loft(&[([0.0, -0.42, 0.0], [0.90, 0.84], 2.4), ([0.0, 0.0, 0.0], [0.64, 0.60], 2.2), ([0.0, 0.42, 0.0], [0.90, 0.84], 2.4)], [0.0, 1.0, 0.0], 6, m);
        k.gut(&[(Vec3::new(0.0, 0.06, 0.26), 0.18), (Vec3::new(0.0, -0.06, 0.66), 0.12), (Vec3::new(0.0, -0.34, 1.02), 0.035)], 4, m);
        for s in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(s * 0.28, 0.05, 0.10), 0.15), (Vec3::new(s * 0.84, 0.0, 0.30), 0.035)], 4, m); }
    });
    let pts = crate::shapes::curve(&path.iter().map(|p| Vec3::from(p.0)).collect::<Vec<_>>(), 5);
    let long: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let wide = |s: f32| { let x = (s / long).clamp(0.0, 1.0) * (path.len() - 1) as f32; let i = (x as usize).min(path.len() - 2); path[i].1 + (path[i + 1].1 - path[i].1) * (x - i as f32) };
    let mut s = 0.0;
    while s < long {
        let w = wide(s);
        let (c, d) = crate::shapes::along(&pts, s + w * 0.42);
        let b = Vec3::from(back);
        let z = (b - d * b.dot(d)).normalize_or(Vec3::Z);
        k.put(&one, Affine3A::from_mat3_translation(Mat3::from_cols(d.cross(z), d, z) * Mat3::from_diagonal(Vec3::new(w, w * 0.90, w)), c));
        s += w * 0.92;
    }
    let line: Vec<(Vec3, f32)> = path.iter().map(|p| (Vec3::from(p.0), p.1 * 0.25)).collect();
    k.gut(&line, 5, wire);
}

/// The hand, on the tool of its arm: a palm of bone and wire, three fingers and a thumb of steel, each in two parts. It lies turned back on the way the arm points, and a little aside, so
/// that whatever thumb and finger have hold of is just at the end of that way.
const BACK: f32 = 24.25;
const ASIDE: f32 = 11.31;
/// From the wrist to there; and where that is, in the hand's own measure: fingers along -y, its back at -z, the thumb at -x.
const GRIP: f32 = 0.2069;
const PINCH: Vec3 = Vec3::new(-0.037, -0.185, 0.085);
/// The pads of its fingertips as it rests on them; the ball of the hand; the hollow of it; the end of the first finger, stretched out.
const TIPS: Vec3 = Vec3::new(0.0, -0.291, 0.082);
const PALM: Vec3 = Vec3::new(0.0, -0.085, 0.026);
const HOLLOW: Vec3 = Vec3::new(0.0, -0.165, 0.024);
const FORE: Vec3 = Vec3::new(-0.039, -0.285, 0.012);
const FINGERS: [(&str, &str, P3, f32, f32, f32); 3] = [("tip.fore", "tip.fore.end", [-0.039, -0.112, 0.0], 0.090, 0.086, 0.0118), ("tip.mid", "tip.mid.end", [0.0, -0.120, 0.0], 0.098, 0.094, 0.0124), ("tip.ring", "tip.ring.end", [0.039, -0.110, 0.0], 0.088, 0.084, 0.0112)];
const THUMB: [&str; 2] = ["tip.thumb", "tip.thumb.end"];

fn hand(k: &mut Bench, d: &Dress) {
    let steel = S::STEEL.rust(0.02, 4.0);
    // (bones in the back of it, and something like a tendon to every finger)
    k.gut(&[(Vec3::new(0.0, 0.016, 0.0), 0.024), (Vec3::new(0.0, -0.014, 0.0), 0.031), (Vec3::new(0.0, -0.040, 0.002), 0.030)], 7, d.iron);
    for (_, _, root, _, _, r) in FINGERS {
        let e = Vec3::from(root);
        k.gut(&[(Vec3::new(e.x * 0.45, -0.020, -0.004), r * 0.95), (Vec3::new(e.x * 0.8, -0.070, -0.007), r * 0.74), (e, r * 1.20)], 5, d.bone);
        k.gut(&[(Vec3::new(e.x * 0.3, -0.004, -0.024), 0.0040), (Vec3::new(e.x * 0.75, -0.064, -0.018), 0.0046), (e + Vec3::new(0.0, 0.0, -r), 0.0036)], 4, d.gut);
    }
    k.loft(&[([0.0, -0.026, 0.014], [0.060, 0.016], 3.0), ([0.0, -0.070, 0.015], [0.092, 0.022], 3.0), ([0.0, -0.112, 0.010], [0.088, 0.012], 3.0)], [0.0, -1.0, 0.0], 8, S::RUBBER);
    for (n, e, root, a, b, r) in FINGERS {
        let one = k.bone_r(n, root, [-14.0, 0.0, 0.0]);
        k.on(one, |k| {
            k.tube([-r * 1.05, 0.0, 0.0], [r * 1.05, 0.0, 0.0], r * 1.12, 6, d.iron);
            k.gut(&[(Vec3::ZERO, r * 0.86), (Vec3::new(0.0, -a * 0.45, 0.0), r * 0.62), (Vec3::new(0.0, -a, 0.0), r * 0.80)], 5, steel);
            let two = k.bone_r(e, [0.0, -a, 0.0], [-22.0, 0.0, 0.0]);
            k.on(two, |k| {
                k.tube([-r * 0.95, 0.0, 0.0], [r * 0.95, 0.0, 0.0], r * 0.98, 6, d.iron);
                k.gut(&[(Vec3::ZERO, r * 0.74), (Vec3::new(0.0, -b * 0.40, 0.0), r * 0.56), (Vec3::new(0.0, -b * 0.74, 0.001), r * 0.72), (Vec3::new(0.0, -b, 0.004), r * 0.26)], 5, steel);
            });
        });
    }
    // the thumb comes from the side, and meets the others
    let r = 0.0140;
    let one = k.bone_r(THUMB[0], [-0.046, -0.040, 0.012], [-10.0, 0.0, -44.0]);
    k.on(one, |k| {
        k.tube([-r * 1.1, 0.0, 0.0], [r * 1.1, 0.0, 0.0], r * 1.15, 6, d.iron);
        k.gut(&[(Vec3::ZERO, r * 0.94), (Vec3::new(0.0, -0.042, 0.0), r * 0.66), (Vec3::new(0.0, -0.084, 0.0), r * 0.82)], 5, steel);
        let two = k.bone_r(THUMB[1], [0.0, -0.084, 0.0], [-12.0, 0.0, 12.0]);
        k.on(two, |k| {
            k.tube([-r, 0.0, 0.0], [r, 0.0, 0.0], r * 0.98, 6, d.iron);
            k.gut(&[(Vec3::ZERO, r * 0.78), (Vec3::new(0.0, -0.034, 0.0), r * 0.60), (Vec3::new(0.0, -0.060, 0.0), r * 0.78), (Vec3::new(0.0, -0.082, 0.003), r * 0.28)], 5, steel);
        });
    });
}
/// A coin, lying down.
fn coin(k: &mut Bench, m: Stuff) {
    k.tube([0.0, -0.0042, 0.0], [0.0, 0.0042, 0.0], 0.0240, 9, m);
}
/// Where the loose ones are when nobody has laid them anywhere, and where the dish stands.
const NEST: P3 = [0.150, TOP + 0.012, -0.085];
const DISH: P3 = [0.158, TOP, -0.360];
/// The mouth of what they go down.
const MOUTH: Vec3 = Vec3::new(0.150, TOP + 0.225, -0.085);
const COINS: [&str; 5] = ["coin0", "coin1", "coin2", "coin3", "coin4"];
const DRUMS: [&str; 5] = ["drum0", "drum1", "drum2", "drum3", "drum4"];
const RODS: [&str; 2] = ["tip.rod0", "tip.rod1"];

fn build(k: &mut Bench, s: &Spec) {
    let d = dress(s);
    // ---- what it stands on: a basin of bone on an iron plate
    k.taper([0.0, 0.0, 0.03], [0.88, 0.70], [0.0, 0.07, 0.03], [0.80, 0.62], d.iron);
    k.taper([0.0, 0.07, 0.07], [0.30, 0.26], [0.0, 0.70, 0.08], [0.46, 0.40], S::SINEW_DARK);
    k.both(|k| {
        k.gut(&[(Vec3::new(0.05, 0.13, -0.24), 0.034), (Vec3::new(0.20, 0.15, -0.25), 0.040), (Vec3::new(0.35, 0.27, -0.16), 0.050), (Vec3::new(0.42, 0.36, 0.03), 0.052), (Vec3::new(0.34, 0.40, 0.24), 0.050), (Vec3::new(0.10, 0.36, 0.34), 0.046)], 7, d.bone);
        k.gut(&[(Vec3::new(0.38, 0.33, 0.02), 0.045), (Vec3::new(0.32, 0.18, -0.02), 0.036), (Vec3::new(0.34, 0.06, -0.06), 0.052)], 6, d.bone);
        k.gut(&[(Vec3::new(0.20, 0.15, -0.25), 0.036), (Vec3::new(0.22, 0.06, -0.20), 0.046)], 6, d.bone);
    });
    // ---- the trunk: ribs round something dark, and in it something that beats
    for i in 0..5 {
        let y = 0.665 - i as f32 * 0.072;
        let (w, z) = (0.415 - 0.012 * (i as f32 - 1.5).abs(), 0.345 - 0.006 * i as f32);
        for q in [-1.0f32, 1.0] {
            // (one is missing, and there is a strap where it was)
            if d.poor && i == 2 && q < 0.0 { continue; }
            let p = |a: f32, up: f32, r: f32| { let a = a.to_radians(); (Vec3::new(q * (0.03 + a.sin().max(0.0).powf(0.72) * w), y + up, 0.03 + a.cos() * z), r) };
            k.gut(&[p(6.0, 0.045, 0.018), p(42.0, 0.05, 0.020), p(80.0, 0.02, 0.021), p(112.0, -0.015, 0.021), p(144.0, -0.045, 0.019), p(178.0, -0.045, 0.019)], 5, d.bone);
        }
    }
    if d.poor { k.beam([-0.43, 0.36, -0.03], [-0.435, 0.66, 0.0], 0.045, 0.008, S::HIDE); k.beam([-0.30, 0.46, -0.27], [-0.10, 0.60, -0.335], 0.008, 0.040, S::WEBBING); }
    k.gut(&[(Vec3::new(0.0, 0.70, -0.325), 0.030), (Vec3::new(0.0, 0.60, -0.335), 0.022), (Vec3::new(0.0, 0.46, -0.325), 0.026), (Vec3::new(0.0, 0.32, -0.30), 0.012)], 6, d.bone);
    k.part("heart", [-0.05, 0.545, -0.17], |k| {
        k.gut(&[(Vec3::new(0.055, 0.075, 0.035), 0.012), (Vec3::new(0.02, 0.035, 0.0), 0.040), (Vec3::new(-0.01, -0.02, -0.01), 0.052), (Vec3::new(-0.04, -0.075, 0.0), 0.018)], 7, d.lamp.lit(if s.house == 1 { 0.6 } else { 0.72 }));
        k.gut(&[(Vec3::new(0.05, 0.07, 0.03), 0.013), (Vec3::new(0.09, 0.14, 0.06), 0.012), (Vec3::new(0.06, 0.20, 0.16), 0.012)], 5, d.gut);
        k.gut(&[(Vec3::new(-0.03, -0.06, 0.0), 0.013), (Vec3::new(-0.05, -0.14, 0.05), 0.011), (Vec3::new(-0.02, -0.22, 0.12), 0.012)], 5, S::HOSE);
        k.lamp([0.0, 0.0, -0.10], d.rgb.map(|c| c * 0.8), 0.55);
    });
    // ---- the counter, and what is under it: a case for the drawer, and on the other side a collar bone
    k.stand([-0.20, 0.70, 0.06], [0.54, 0.16, 0.70], d.iron);
    k.stand([0.28, 0.70, 0.06], [0.42, 0.03, 0.70], d.iron);
    k.stand([0.475, 0.70, 0.06], [0.03, 0.16, 0.70], d.iron);
    k.stand([0.28, 0.72, 0.40], [0.42, 0.14, 0.02], d.iron);
    k.gut(&[(Vec3::new(0.02, 0.72, -0.34), 0.026), (Vec3::new(-0.18, 0.755, -0.355), 0.022), (Vec3::new(-0.36, 0.80, -0.35), 0.026), (Vec3::new(-0.47, 0.835, -0.30), 0.034)], 6, d.bone);
    k.turned([0.0, TOP - 0.0275, 0.0], [90.0, 0.0, 0.0], |k| {
        k.plate([0.0, TOP - 0.0275, 0.0], &[[-0.50, 0.43], [0.50, 0.43], [0.50, -0.30], [0.43, -0.43], [0.17, -0.435], [0.09, -0.385], [-0.05, -0.385], [-0.13, -0.435], [-0.44, -0.43], [-0.50, -0.36]], 0.055, d.top).clad(F::Skin, d.trim);
    });
    // where the fingers drum there are three hollows in it; and a plate of steel on which it rings what it is given
    for (x, z) in [(0.206f32, -0.318f32), (0.250, -0.336), (0.292, -0.322)] { k.cube_r([x, TOP + 0.0005, z], [0.013, 0.003, 0.040], [0.0, (0.25 - x) * 160.0, 0.0], S::BLACK_IRON.rust(0.0, 4.0)); }
    k.stand([0.045, TOP - 0.004, -0.205], [0.075, 0.009, 0.075], S::BLADE);
    // ---- the drawer
    let drawer = k.part("drawer", [0.275, 0.79, -0.03], |k| {
        k.cube([0.0, -0.045, 0.02], [0.345, 0.016, 0.62], d.iron);
        k.cube([0.0, -0.002, -0.325], [0.375, 0.118, 0.022], d.trim).inlay(F::Front, 0.03, d.top);
        k.cube([0.0, -0.01, 0.32], [0.345, 0.075, 0.018], d.iron);
        for x in [-0.168, -0.056, 0.056, 0.168] { k.cube([x, -0.012, 0.0], [0.010, 0.062, 0.63], d.iron); }
        for z in [-0.14, 0.05] { k.cube([0.0, -0.016, z], [0.335, 0.05, 0.008], d.iron); }
        // a hand's breadth of handle, worn bright
        k.gut(&[(Vec3::new(-0.055, 0.0, -0.335), 0.008), (Vec3::new(-0.045, -0.006, -0.362), 0.009), (Vec3::new(0.045, -0.006, -0.362), 0.009), (Vec3::new(0.055, 0.0, -0.335), 0.008)], 5, S::STEEL);
        for (x, m) in [(-0.112f32, S::BRASS), (0.0, S::STEEL), (0.112, S::COPPER)] { for i in 0..3 { let z = -0.255 + i as f32 * 0.075; k.tube([x, -0.036, z], [x, -0.012 - 0.008 * i as f32, z], 0.026, 7, m); } }
        // the yoke that the rods stand on
        k.beam([0.10, -0.01, 0.335], [-0.62, -0.01, 0.335], 0.018, 0.03, d.iron);
    });
    // ---- behind her: it goes on, up and over
    let back = k.bone("back", [-0.06, 0.86, 0.36]);
    k.on(back, |k| {
        let on = |x: f32, y: f32, z: f32| [x + 0.06, y - 0.86, z - 0.36];
        backbone(k, &[(on(-0.06, 0.88, 0.37), 0.112), (on(-0.13, 1.06, 0.405), 0.104), (on(-0.169, 1.26, 0.415), 0.094), (on(-0.16, 1.46, 0.37), 0.080), (on(-0.12, 1.60, 0.24), 0.062)], [0.0, 0.2, 1.0], d.bone, S::SINEW_DARK);
        for i in 0..4 {
            let y = 1.06 + i as f32 * 0.125;
            let w = 0.335 - (i as f32 - 1.2).abs() * 0.022;
            let cx = [-0.13f32, -0.155, -0.169, -0.165][i];
            for q in [-1.0f32, 1.0] {
                if d.poor && i == 1 && q > 0.0 { continue; }
                k.gut(&[(on(cx, y, 0.40).into(), 0.020), (on(cx + q * w * 0.62, y + 0.035, 0.365).into(), 0.018), (on(cx + q * w, y + 0.01, 0.21).into(), 0.014), (on(cx + q * w * 1.02, y - 0.035, 0.07).into(), 0.009), (on(cx + q * w * 0.94, y - 0.06, -0.02).into(), 0.004)], 5, d.bone);
            }
        }
        // a lamp on a thin bone, over the place where the money lies
        k.gut(&[(on(-0.12, 1.60, 0.24).into(), 0.020), (on(-0.02, 1.665, 0.12).into(), 0.012), (on(0.09, 1.64, -0.02).into(), 0.009), (on(0.13, 1.565, -0.09).into(), 0.008)], 5, d.iron);
        k.within(Affine3A::from_rotation_translation(crate::kit::turn([10.0, 0.0, 12.0]), on(0.13, 1.565, -0.09).into()), |k| {
            k.lathe([0.0, 0.012, 0.0], [0.0, -1.0, 0.0], &[[0.012, 0.0], [0.020, 0.018], [0.058, 0.055], [0.064, 0.072]], 9, d.top);
            k.lathe([0.0, -0.040, 0.0], [0.0, -1.0, 0.0], &[[0.026, 0.0], [0.034, 0.020], [0.020, 0.040]], 7, d.lamp.lit(1.1));
            k.lamp([0.0, -0.09, 0.0], d.rgb, 1.9);
        });
    });
    // ---- the throat
    let seat = throat::throat_in(k, 0, NECK, true, s.house);
    k.lathe([NECK[0], TOP, NECK[2]], [0.0, 1.0, 0.0], &[[0.115, -0.01], [0.105, 0.012], [0.070, 0.024]], 9, d.iron);
    // two rods, from the yoke up through the counter to behind her ears
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.cube([NECK[0] + q * 0.165, TOP + 0.001, 0.12], [0.026, 0.004, 0.30], S::OIL);
        k.ram_between(RODS[i], drawer, [NECK[0] + q * 0.165 - 0.275, 0.0, 0.335], seat, [q * 0.168, 0.175, 0.105], 0.0095, 0.30);
    }
    // ---- what it comes to: five drums on one axle, under her chin; the last is for the small change. What counts stands between two wires
    for (i, n) in DRUMS.into_iter().enumerate() {
        k.part(n, [NECK[0] + 0.124 - i as f32 * 0.062, 0.978, -0.268], |k| if i == 4 { figures(k, 0.060, 0.054, S::ENAMEL_RED.weave(Weave::Cast).rust(0.0, 4.0).grain(0.35).edge(0.0).run(0.0), [226, 218, 196, 255]) } else { figures(k, 0.060, 0.054, d.card, d.ink) });
    }
    k.part("tip.yoke", [0.0; 3], |k| {
        k.tube([NECK[0] - 0.175, 0.978, -0.268], [NECK[0] + 0.175, 0.978, -0.268], 0.014, 6, S::STEEL);
        for a in [122.0f32, 166.0] { let (sn, c) = a.to_radians().sin_cos(); k.tube([NECK[0] - 0.170, 0.978 + sn * 0.069, -0.268 + c * 0.069], [NECK[0] + 0.170, 0.978 + sn * 0.069, -0.268 + c * 0.069], 0.0035, 4, d.trim); }
        k.moved([NECK[0], 0.0, 0.0], |k| k.both(|k| {
            k.gut(&[(Vec3::new(0.172, TOP - 0.005, -0.256), 0.022), (Vec3::new(0.168, 0.950, -0.265), 0.013), (Vec3::new(0.170, 0.978, -0.268), 0.022)], 6, d.trim);
            k.gut(&[(Vec3::new(0.170, 0.984, -0.278), 0.007), (Vec3::new(0.170, 1.014, -0.313), 0.006), (Vec3::new(0.170, 1.039, -0.304), 0.005)], 4, d.trim);
        }));
    });
    // ---- what the coins go down: rings like those of a windpipe, on straws of glass
    k.moved([NEST[0], TOP, NEST[2]], |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.050, -0.004], [0.046, 0.010], [0.036, 0.014]], 8, d.trim);
        k.ring([0.0; 3], 5, 0.034, |k, _| { k.gut(&[(Vec3::new(0.0, 0.005, 0.0), 0.0035), (Vec3::new(0.0, 0.145, 0.002), 0.0032), (Vec3::new(0.0, 0.182, -0.026), 0.004)], 4, S::GLASS.lit(1.5)); });
        for (y, r) in [(0.050f32, 0.033f32), (0.098, 0.033), (0.146, 0.036), (0.182, 0.062)] { hoop(k, [0.0, y, 0.0], r, 0.0046, d.trim); }
    });
    for (i, n) in COINS.into_iter().enumerate() { k.part(n, NEST, |k| coin(k, [S::BRASS, S::STEEL, S::BRASS, S::COPPER, S::BRASS][i].rust(0.0, 4.0))); }
    k.part("dish", DISH, |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.050, 0.006], [0.058, 0.016], [0.054, 0.018], [0.040, 0.009]], 9, d.trim); });
    // ---- and the one hand it has been given back
    k.lathe(ROOT, [0.0, 1.0, 0.0], &[[0.088, -0.01], [0.082, 0.018], [0.058, 0.030], [0.052, 0.046]], 8, d.iron);
    k.ring(ROOT, 6, 0.070, |k, _| k.bolt([0.0, 0.012, 0.0], [0.0, 1.0, 0.0], 0.009, S::STEEL));
    let r = waits().aim;
    k.bone("lap", r.tip.into());
    let at = r.tip - Vec3::from(ROOT);
    let a = bare_arm(k, "hand", ROOT, [0.0; 3], [LONG[0], LONG[1], GRIP], LIFT, (at, r.way));
    let (foot, upper, fore, wrist, tool) = { let a = &k.arms[a]; (a.foot, a.upper, a.fore, a.wrist, a.tool) };
    k.on(foot, |k| {
        k.gut(&[(Vec3::new(0.0, 0.02, 0.0), 0.046), (Vec3::new(0.0, 0.045, 0.0), 0.034), (Vec3::new(0.0, 0.060, 0.0), 0.030)], 7, d.gut);
        k.both(|k| { k.cube([0.028, 0.072, 0.0], [0.010, 0.05, 0.034], d.iron); });
    });
    let (l1, l2) = (LONG[0], LONG[1]);
    k.on(upper, |k| {
        k.tube([-0.036, 0.0, 0.0], [0.036, 0.0, 0.0], 0.021, 7, S::STEEL);
        k.gut(&[(Vec3::ZERO, 0.024), (Vec3::new(0.0, l1 * 0.15, 0.002), 0.019), (Vec3::new(0.0, l1 * 0.48, 0.007), 0.0135), (Vec3::new(0.0, l1 * 0.80, 0.002), 0.017), (Vec3::new(0.0, l1 * 0.985, 0.0), 0.027)], 6, d.bone);
        k.gut(&[(Vec3::new(0.012, 0.03, 0.015), 0.004), (Vec3::new(0.018, l1 * 0.45, 0.025), 0.011), (Vec3::new(0.012, l1 * 0.92, 0.018), 0.004)], 5, d.gut);
        k.gut(&[(Vec3::new(-0.015, 0.03, 0.013), 0.0035), (Vec3::new(-0.017, l1 * 0.48, 0.019), 0.007), (Vec3::new(-0.012, l1 * 0.90, 0.015), 0.0035)], 5, S::HOSE);
    });
    k.on(fore, |k| {
        k.tube([-0.033, 0.0, 0.0], [0.033, 0.0, 0.0], 0.025, 7, d.iron);
        k.tube([-0.038, 0.0, 0.0], [0.038, 0.0, 0.0], 0.010, 6, S::STEEL);
        // two bones, that turn over one another; and between them what pulls the fingers
        for q in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(q * 0.012, 0.0, 0.0), 0.016), (Vec3::new(q * 0.020, l2 * 0.28, -q * 0.004), 0.0110), (Vec3::new(q * 0.020, l2 * 0.62, q * 0.004), 0.0095), (Vec3::new(q * 0.013, l2 * 0.955, 0.0), 0.0145)], 5, d.bone); }
        for (x, z) in [(-0.007f32, 0.013f32), (0.007, 0.014), (0.0, -0.012)] { k.gut(&[(Vec3::new(x * 0.6, 0.015, z), 0.004), (Vec3::new(x, l2 * 0.42, z * 1.5), 0.0065), (Vec3::new(x * 0.8, l2 * 0.94, z), 0.0034)], 4, d.gut); }
    });
    k.on(wrist, |k| { k.lathe([0.0, 0.021, 0.0], [0.0, -1.0, 0.0], &[[0.014, 0.0], [0.025, 0.012], [0.025, 0.030], [0.014, 0.042]], 7, S::STEEL); });
    k.on(tool, |k| {
        k.turned([0.0; 3], [BACK, 0.0, ASIDE], |k| hand(k, &d));
        k.part_r("coin", [0.0, -GRIP, 0.0], [90.0, 0.0, 0.0], |k| coin(k, S::BRASS.rust(0.0, 4.0)));
    });
    // for the night, when the shop is shut
    k.part("strap", [0.268, TOP, -0.095], |k| {
        k.gut(&[(Vec3::new(-0.060, -0.004, 0.0), 0.012), (Vec3::new(-0.052, 0.050, 0.0), 0.013), (Vec3::new(0.0, 0.078, 0.0), 0.014), (Vec3::new(0.052, 0.050, 0.0), 0.013), (Vec3::new(0.060, -0.004, 0.0), 0.012)], 4, if d.poor { S::WEBBING } else { S::HIDE });
        k.cube([0.034, 0.070, 0.0], [0.020, 0.020, 0.036], d.trim);
        for x in [-0.060, 0.060] { k.lathe([x, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.020, -0.004], [0.018, 0.006], [0.010, 0.012]], 6, d.trim); }
    });
    k.block([0.0, 0.0, 0.0], [0.94, TOP, 0.80]);
}

// ------------------------------------------------------------------------------------------------ how the hand moves

/// How its fingers are, against how they were made: the first, the middle and the ring finger, each at the root, at the second joint, and spread; the thumb about x, y and z, and at its second joint.
type Shape = [f32; 13];
const RESTS: Shape = [0.0; 13];
const PINCHES: Shape = [15.2, -78.5, 0.0, 4.0, -40.0, 0.0, 12.0, -28.0, 5.0, -8.3, 12.5, 36.6, -12.9];
const READY: Shape = [24.0, -50.0, -3.0, 12.0, -30.0, 0.0, 18.0, -18.0, 6.0, 4.0, 4.0, 6.0, 0.0];
const FLAT: Shape = [12.0, 20.0, -4.0, 12.0, 20.0, 0.0, 12.0, 20.0, 4.0, 6.0, 0.0, -8.0, 10.0];
const POINTS: Shape = [14.0, 22.0, 0.0, -64.0, -80.0, 0.0, -66.0, -82.0, 0.0, -36.0, 18.0, 52.0, -42.0];
const FIST: Shape = [-66.0, -82.0, 0.0, -64.0, -80.0, 0.0, -66.0, -82.0, 0.0, -36.0, 18.0, 52.0, -42.0];
const OFFERS: Shape = [8.0, 4.0, 4.0, 5.0, 0.0, 0.0, 5.0, 2.0, -4.0, -2.0, 0.0, -4.0, 0.0];
const TRAP: Shape = [26.0, -46.0, -16.0, 28.0, -44.0, 0.0, 26.0, -46.0, 16.0, -4.0, -6.0, -22.0, -26.0];
const HOOKS: Shape = [2.0, -66.0, 0.0, 2.0, -66.0, 0.0, 2.0, -66.0, 0.0, -14.0, 8.0, 0.0, -20.0];
const LIMP: Shape = [-12.0, -20.0, -2.0, -18.0, -26.0, 1.0, -24.0, -32.0, 3.0, -8.0, 8.0, 12.0, -16.0];
const COVERS: Shape = [6.0, 12.0, 0.0, 26.0, 6.0, 0.0, 28.0, 8.0, 6.0, 4.0, 0.0, -10.0, 0.0];
/// Where hooked fingers have hold.
const CROOK: Vec3 = Vec3::new(0.0, -0.200, 0.100);

/// The parts and the ways they turn that a [`Shape`] is written for.
const JOINTS: [(usize, Dof); 13] = [(0, Dof::RX), (1, Dof::RX), (0, Dof::RZ), (2, Dof::RX), (3, Dof::RX), (2, Dof::RZ), (4, Dof::RX), (5, Dof::RX), (4, Dof::RZ), (6, Dof::RX), (6, Dof::RY), (6, Dof::RZ), (7, Dof::RX)];
fn fingers(rig: &Rig) -> [Id; 8] {
    [FINGERS[0].0, FINGERS[0].1, FINGERS[1].0, FINGERS[1].1, FINGERS[2].0, FINGERS[2].1, THUMB[0], THUMB[1]].map(|n| rig.bone(n))
}

/// What the arm has to be told so that the hand lies as it is wanted: where the grip goes, which way the arm points there, and how far it is rolled about that.
#[derive(Clone, Copy, Debug)]
pub(super) struct Aim { pub tip: Vec3, pub way: Vec3, pub roll: f32 }
/// The hand's own directions when its fingers point along `f` and its back looks to `b`.
fn axes(f: Vec3, b: Vec3) -> Mat3 {
    let f = f.normalize_or(Vec3::NEG_Z);
    let b = (b - f * b.dot(f)).normalize_or(Vec3::Y);
    Mat3::from_cols(f.cross(b), -f, -b)
}
/// For an arm that stands upright at `root` and is told where the end of its tool goes, `long` from its wrist: what is on the tool (turned by `lies` there) comes to have its place `what` at `at`.
pub(super) fn aims(root: Vec3, lies: Quat, long: f32, at: Vec3, what: Vec3, f: Vec3, b: Vec3) -> Aim {
    let m = axes(f, b);
    let tool = m * Mat3::from_quat(lies).transpose();
    let way = tool * Vec3::NEG_Y;
    let wrist = at - m * what;
    // (by itself it stands as the arm does; what is wanting is rolled. A wrist goes round from flat to open by the thumb, and never the other way)
    let arm = Vec3::new(wrist.x - root.x, 0.0, wrist.z - root.z).normalize_or(Vec3::NEG_Z);
    let own = (arm - way * arm.dot(way)).normalize_or(crate::kit::across(way).1);
    let want = tool * Vec3::NEG_Z;
    let roll = own.cross(want).dot(way).atan2(own.dot(want)).to_degrees();
    Aim { tip: wrist + way * long, way, roll: if roll < -110.0 { roll + 360.0 } else { roll } }
}
/// The same for the hand.
fn aim(at: Vec3, what: Vec3, f: Vec3, b: Vec3) -> Aim {
    aims(ROOT.into(), crate::kit::turn([BACK, 0.0, ASIDE]), GRIP, at, what, f, b)
}
/// How the hand is, all of it.
#[derive(Clone, Copy, Debug)]
struct Stand { aim: Aim, shape: Shape }
/// On the tips of its fingers, over the hollows they have made: it waits.
fn waits() -> Stand {
    Stand { aim: aim(Vec3::new(0.250, TOP + 0.004, -0.336), TIPS, Vec3::new(-0.10, -0.22, -0.97), Vec3::Y), shape: RESTS }
}
/// Flat, drawn back beside the gullet: somebody is looking at it.
fn ducks() -> Stand {
    Stand { aim: aim(Vec3::new(0.268, TOP + 0.003, -0.135), PALM, Vec3::new(0.04, 0.0, -1.0), Vec3::Y), shape: FLAT }
}
/// Open, on its back: it has given up asking.
fn open() -> Stand {
    Stand { aim: aim(Vec3::new(0.236, TOP + 0.003, -0.215), Vec3::new(0.0, -0.09, -0.030), Vec3::new(-0.20, 0.03, -1.0), Vec3::NEG_Y), shape: OFFERS }
}
/// As it falls when nobody moves it; and shut, when whoever moved it has only been switched off.
fn limp(off: bool) -> Stand {
    Stand { aim: aim(Vec3::new(0.255, TOP + 0.003, -0.190), Vec3::new(0.0, -0.09, -0.030), Vec3::new(0.10, 0.02, -1.0), Vec3::new(-0.22, -1.0, 0.0)), shape: if off { FIST } else { LIMP } }
}
/// Under its strap, for the night.
fn strapped() -> Stand {
    Stand { aim: aim(Vec3::new(0.262, TOP + 0.003, -0.180), PALM, Vec3::new(-0.04, -0.02, -1.0), Vec3::Y), shape: FLAT }
}
fn between(a: Stand, b: Stand, k: f32, hump: f32) -> Stand {
    if k <= 0.0 { return a; }
    let q = Quat::IDENTITY.slerp(Quat::from_rotation_arc(a.aim.way.normalize(), b.aim.way.normalize()), k);
    let mut shape = a.shape;
    for (s, t) in shape.iter_mut().zip(b.shape) { *s += (t - *s) * k; }
    Stand { aim: Aim { tip: a.aim.tip.lerp(b.aim.tip, k) + Vec3::Y * hump * 4.0 * k * (1.0 - k), way: q * a.aim.way, roll: a.aim.roll + (b.aim.roll - a.aim.roll) * k }, shape }
}
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Up between `a` and `b`, and down again between `c` and `d`.
fn hump(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    soft((x - a) / (b - a)) * soft((d - x) / (d - c))
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
    let m = &n.heads[0];
    let seed = crate::dice::mix(n.seed as u64 ^ 0x7111);
    let c = n.clock + (seed % 1000) as f32 * 0.31;
    let awake = m.awake();
    let shut = soft((n.state - 0.6) * 4.0);
    let (fear, quiet) = (soft((m.fear - 0.35) / 0.3) * awake as u8 as f32, soft((m.mute - 0.62) / 0.16) * awake as u8 as f32);
    let stare = since(n.clocks.stare, 0.30, 1.6) * (1.0 - shut);
    // ---- where the hand is: it waits; it ducks when it is looked at; it lies open once it has given up; it is strapped down at night; and with nobody to move it, it lies as it fell
    let mut h = waits();
    let mut coin = 0.0;
    let mut drum = 1.0 - stare;
    // somebody passes: it squares the dish
    let near = n.clocks.near;
    let square = if near >= 0.0 { hump(near, 0.25, 0.85, 1.75, 2.5) } else { 0.0 } * (1.0 - quiet) * (1.0 - shut) * (1.0 - stare);
    if square > 0.0 {
        let to = Vec3::from(DISH) + Vec3::new(0.060 - 0.012 * soft((near - 0.95) / 0.25) + 0.010 * soft((near - 1.35) / 0.2), 0.012, 0.004);
        h = between(h, Stand { aim: aim(to, PINCH, Vec3::new(-0.75, -0.45, -0.55), Vec3::new(0.1, 0.8, -0.5)), shape: PINCHES }, square, 0.05);
        drum = 0.0;
        let d = rig.bone("dish");
        p.slide(d, Vec3::new(-0.012 * soft((near - 0.95) / 0.25) + 0.010 * soft((near - 1.35) / 0.2), 0.0, 0.0));
        p.turn(d, Vec3::Y, 14.0 * soft((near - 1.05) / 0.3) * soft((6.0 - near) / 3.0));
    }
    // now and then it takes a coin between two fingers, and turns it over, and over
    let every = 23.0 + (seed >> 12) as f32 % 9.0;
    let x = c.rem_euclid(every);
    let plays = hump(x, 0.0, 0.8, 5.6, 6.4) * (1.0 - quiet) * (1.0 - stare) * (1.0 - square) * (1.0 - fear) * (1.0 - shut);
    if plays > 0.0 && awake {
        let turn = (0..5).map(|i| soft((x - 1.2 - i as f32 * 0.85) / 0.34)).sum::<f32>();
        let a = aim(Vec3::new(0.232, TOP + 0.085, -0.300), PINCH, Vec3::new(-0.45, -0.52, -0.72), Vec3::new(-0.1, 0.75, -0.65));
        h = between(h, Stand { aim: a, shape: PINCHES }, plays, 0.0);
        coin = (plays > 0.75) as u8 as f32;
        p.turn(rig.bone("coin"), Vec3::X, turn * 180.0);
        drum *= 1.0 - plays;
    }
    // afraid it holds on to the edge
    if fear > 0.0 { h = between(h, Stand { aim: aim(Vec3::new(0.300, TOP - 0.030, -0.440), CROOK, Vec3::new(-0.05, -0.12, -1.0), Vec3::Y), shape: HOOKS }, fear * (1.0 - shut), 0.05); drum *= 1.0 - fear; }
    if stare > 0.0 { h = between(h, ducks(), stare, 0.0); }
    if quiet > 0.0 { h = between(h, open(), quiet, 0.07); drum *= 1.0 - quiet; }
    if shut > 0.0 { h = between(h, strapped(), shut, 0.03); }
    if !awake { h = between(h, limp(m.there), 1.0, 0.0); drum = 0.0; coin = 0.0; }
    let r = waits().aim;
    let lap = rig.bone("lap");
    // (it lives: a hair to and fro)
    let stir_ = Vec3::new(stir(c * 0.6, seed), stir(c * 0.8, seed ^ 3) * 0.5, stir(c * 0.5, seed ^ 5)) * 0.0022 * awake as u8 as f32;
    p.slide(lap, h.aim.tip - r.tip);
    p.turn[lap as usize] = Quat::from_rotation_arc(r.way.normalize(), h.aim.way.normalize());
    let (at, way) = (Spot::On(lap, Vec3::ZERO), Way::With(lap, r.way));
    p.reach[rig.arm("hand")] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: h.aim.roll, open: 0.0, shake: stir_ });
    // ---- the fingers: they drum, one after another, three times or four, and wait, and drum
    let f = fingers(rig);
    let tempo = 1.0 + 0.4 * m.glad.max(0.0) - 0.45 * shut;
    let bar = (c * 0.42 * tempo).rem_euclid(1.0);
    let burst = if stir((c * 0.42 * tempo).floor() * 1.7 + 0.5, seed ^ 9) > -0.25 { hump(bar, 0.0, 0.04, 0.62, 0.70) } else { 0.0 };
    let tap = |i: f32| { let u = (bar * 6.4 + i * 0.17).rem_euclid(1.0); let u = if u < 0.30 { soft(u / 0.30) } else if u < 0.44 { 1.0 - (u - 0.30) / 0.14 } else { 0.0 }; u * burst * drum * 21.0 };
    let mut shape = h.shape;
    for (i, k) in [(0usize, 0.0), (3, 1.0), (6, 2.0)] { let v = tap(k); shape[i] += v; shape[i + 1] -= v * 0.35; }
    for ((b, d), v) in JOINTS.iter().zip(shape) { let axis = match d { Dof::RX => Vec3::X, Dof::RY => Vec3::Y, _ => Vec3::Z }; p.turn(f[*b], axis, v); }
    // ---- what is not there just now
    let gone = |on: f32| Vec3::splat(on.max(GONE));
    p.grow[rig.bone("coin") as usize] = gone(coin);
    for n in COINS { p.grow[rig.bone(n) as usize] = gone(0.0); }
    p.grow[rig.bone("strap") as usize] = gone(if shut > 0.02 { 1.0 } else { 0.0 });
    p.slide(rig.bone("strap"), Vec3::NEG_Y * 0.10 * (1.0 - shut));
    // ---- the figures creep up when there is something to be had; and tremble
    let creep = hump(n.state, 0.03, 0.16, 0.36, 0.5) * awake as u8 as f32;
    let step = |x: f32| x.floor() + soft((x.fract() - 0.55) / 0.45);
    for (i, d) in DRUMS.into_iter().enumerate() {
        let v = [0.0, 0.0, 0.5, 1.7, 5.5][i] * (1.0 + (c * [0.0, 0.0, 0.13, 0.21, 0.34][i]).sin());
        p.turn(rig.bone(d), Vec3::X, step(v) * 36.0 * creep + stir(c * 9.0, seed ^ (60 + i as u64)) * (0.6 + 4.0 * fear) * awake as u8 as f32);
    }
    // ---- the drawer chatters with fear; the thing in her chest beats; the back leans over her
    if fear > 0.0 { p.slide(rig.bone("drawer"), Vec3::NEG_Z * 0.0045 * fear * (0.5 + 0.5 * stir(c * 17.0, seed ^ 70)).powi(2) * soft(stir(c * 0.7, seed ^ 71) * 3.0 + 0.8)); }
    let beat = { let x = (c * throat::beats(m) / 60.0).rem_euclid(1.0); hump(x, 0.0, 0.10, 0.12, 0.34) + 0.55 * hump(x, 0.30, 0.38, 0.40, 0.62) };
    let heart = rig.bone("heart");
    p.grow[heart as usize] = Vec3::splat(1.0 + 0.10 * beat);
    let b = rig.bone("back");
    p.turn(b, Vec3::X, stir(c * 0.21, seed ^ 81) * 1.2 - 2.6 * fear - 1.6 * shut);
    p.turn(b, Vec3::Z, stir(c * 0.17, seed ^ 83) * 0.9);
    for (l, lamp) in rig.lamps.iter().enumerate() {
        if lamp.bone == heart { p.lamp[l] = if m.there { 0.16 + 0.84 * beat * if awake { 1.0 } else { 0.35 } } else { 0.05 }; }
        if lamp.bone == b { p.lamp[l] = (0.55 + 0.45 * soft(n.clocks.night * 2.0)) * (1.0 - 0.88 * shut) * if awake { 1.0 } else { 0.55 } * if stir(c * 3.1, seed ^ 85) > 0.93 { 0.6 } else { 1.0 }; }
    }
}

// ------------------------------------------------------------------------------------------------ what it does with it

/// The hand while a score is written: the time it has got to, and where it is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Palm { pub h: Hand }
impl Palm {
    pub(super) fn goes(&mut self, s: &mut Score, a: Aim, secs: f32, e: Ease, arc: P3) {
        self.goes_to(s, Spot::At(a.tip), a, secs, e, arc);
    }
    /// The same for a place that moves by itself, which the grip goes to; `a` says how the hand lies there, as nearly as one knows.
    pub(super) fn goes_to(&mut self, s: &mut Score, at: Spot, a: Aim, secs: f32, e: Ease, arc: P3) {
        s.point(&self.h, Way::Dir(a.way), secs * 0.94);
        s.roll(&self.h, a.roll, secs, Ease::Soft);
        s.over(&mut self.h, at, secs, e, arc);
    }
    pub(super) fn waits(&mut self, s: &mut Score, secs: f32) {
        s.wait(&mut self.h, secs);
    }
}

/// What a score of the till has to do with.
struct Work<'a> {
    rig: &'a Rig,
    j: &'a Job,
    q: Throat,
    m: Manner,
    /// all of it so many times as long, by the dice
    k: f32,
    arm: usize,
    drawer: Id,
    coin: Id,
    loose: [Id; 5],
    drums: [Id; 5],
    fingers: [Id; 8],
    lap: Id,
}
impl<'a> Work<'a> {
    fn of(rig: &'a Rig, j: &'a Job, k: f32) -> Work<'a> {
        let mind = throat::mind(j);
        Work { rig, j, q: Throat::of(rig, 0), m: Manner::of(&mind), k, arm: rig.arm("hand"), drawer: rig.bone("drawer"), coin: rig.bone("coin"), loose: COINS.map(|c| rig.bone(c)), drums: DRUMS.map(|d| rig.bone(d)), fingers: fingers(rig), lap: rig.bone("lap") }
    }
    fn secs(&self, long: f32) -> f32 {
        self.m.secs(long * self.k)
    }
    /// How somebody in that mood goes about a thing that has nothing to do with it.
    fn e(&self, own: Ease) -> Ease {
        match self.m.mood { Mood::Afraid => Ease::Snap, Mood::Cross => Ease::Hit, Mood::Quiet | Mood::Lost => Ease::Soft, _ => own }
    }
    /// Where it lies while it has nothing to do.
    fn home(&self) -> Stand {
        if self.m.omits() { open() } else { waits() }
    }
    fn user(&self, j: J, p: P3) -> Spot {
        Spot::Of(throat::user(self.rig), j, p.into())
    }
    /// The hand is the score's from now on, and begins where the habit has left it.
    fn takes_the_hand(&self, s: &mut Score) -> Palm {
        let r = waits().aim;
        s.rests(self.arm, Spot::On(self.lap, Vec3::ZERO), Way::With(self.lap, r.way));
        s.leaves(self.arm, 0.16);
        let p = Palm { h: s.hand(self.arm) };
        let first = self.home();
        s.roll(&p.h, first.aim.roll, 0.0, Ease::Line);
        self.holds(s, &first.shape);
        for b in self.loose.into_iter().chain([self.coin]) { s.mine(b); s.set(b, Dof::Size, -1.0); }
        p
    }
    /// Its fingers are like that from the first.
    fn holds(&self, s: &mut Score, shape: &Shape) {
        for b in self.fingers { s.mine(b); }
        for ((b, d), v) in JOINTS.iter().zip(shape) { s.set(self.fingers[*b], *d, *v); }
    }
    /// Its fingers go there, no two at the same moment; this goes on beside whatever the hand does.
    fn shapes(&self, s: &mut Score, p: &Palm, to: &Shape, secs: f32, e: Ease) {
        self.shapes_at(s, p.h.t, to, secs, e);
    }
    fn shapes_at(&self, s: &mut Score, t: f32, to: &Shape, secs: f32, e: Ease) {
        let mut late = [0.0f32, 0.12, 0.26, 0.05];
        if s.dice.chance(0.5) { late.swap(0, 2); }
        for ((b, d), v) in JOINTS.iter().zip(to) { s.go(self.fingers[*b], *d, t + late[b / 2] * secs, secs * 0.74, *v, e); }
    }
    /// It goes back to where it lies.
    fn goes_home(&self, s: &mut Score, p: &mut Palm, secs: f32) {
        let r = waits().aim;
        let to = self.home();
        self.shapes(s, p, &to.shape, secs * 0.9, Ease::Soft);
        s.point(&p.h, Way::With(self.lap, r.way), secs * 0.94);
        s.roll(&p.h, to.aim.roll, secs, Ease::Soft);
        s.over(&mut p.h, Spot::On(self.lap, Vec3::ZERO), secs, Ease::Soft, [0.0, 0.05, 0.0]);
    }
    /// Its first finger strikes the counter where it is, so many times.
    fn knocks(&self, s: &mut Score, p: &mut Palm, times: usize, hard: f32) {
        let f = self.fingers[0];
        for _ in 0..times {
            let v = s.now(f, Dof::RX, p.h.t);
            let t = s.go(f, Dof::RX, p.h.t, 0.10, v + 26.0, Ease::Out);
            let t = s.go(f, Dof::RX, t, 0.055, v, Ease::Hit);
            s.sound(t, "arm.mill.head.knuckle", Spot::On(f, Vec3::ZERO), 0.35 * hard, s.dice.clone().range(1.25, 1.5));
            p.h.t = t + s.dice.range(0.05, 0.12);
        }
    }
    // ---- her
    fn sees(&self, s: &mut Score, t: f32, at: Spot) {
        s.sees(0, t, Some(at));
    }
    /// She leans out so far, and bows so much, and turns.
    fn leans(&self, s: &mut Score, t: f32, long: f32, out: f32, bow: f32, turn: f32, e: Ease) -> f32 {
        let far = self.m.far;
        s.go(self.q.seat, Dof::Z, t, long, -out * far, e);
        s.go(self.q.seat, Dof::RX, t, long, -bow * far, e);
        s.go(self.q.seat, Dof::RY, t, long, turn * far, e)
    }
    fn squints(&self, s: &mut Score, t: f32, until: f32, to: f32) {
        for e in 0..2 { s.lid(0, e, t, 0.02, Some(1.0)); s.lid(0, e, t + 0.03, 0.16, Some(to)); s.lid(0, e, until, 0.14, Some(1.0)); s.lid(0, e, until + 0.16, 0.02, None); }
    }
    // ---- the figures
    /// What it comes to runs up on the drums. One of them is late.
    fn runs(&self, s: &mut Score, t: f32, long: f32, v: f32) -> f32 {
        let all = (v.max(0.0) * 10.0).round().min(99_999.0) as u32;
        let late = s.dice.below(5);
        let past = s.dice.chance(0.3);
        let mut end = t;
        for (i, b) in self.drums.into_iter().enumerate() {
            let n = all / 10u32.pow(4 - i as u32) % 10;
            let steps = n + 10 * [0, 0, 1, 1, 2][i];
            if steps == 0 { continue; }
            let l = long * s.dice.range(0.72, 1.0) + if i == late { 0.28 } else { 0.0 };
            let to = steps as f32 * 36.0;
            let mut e = s.go(b, Dof::RX, t + 0.03 * i as f32, l, to + if past && i == late { 36.0 } else { 0.0 }, if steps > 14 { Ease::Out } else { Ease::Notch(steps as u8) });
            if past && i == late { e = s.go(b, Dof::RX, e + 0.09, 0.09, to, Ease::Hit); }
            s.sound(e, "arm.mill.head.drum", Spot::On(b, Vec3::ZERO), 0.35, 0.9 + 0.08 * i as f32);
            end = end.max(e);
        }
        s.hum(t, (end - t - 0.1).max(0.1), "arm.on.mill.head.clockwork", Spot::On(self.drums[2], Vec3::ZERO), 0.25, 1.2);
        end
    }
    /// All of them fall back to nought.
    fn naughts(&self, s: &mut Score, t: f32) -> f32 {
        let mut order = [0usize, 1, 2, 3, 4];
        s.dice.shuffle(&mut order);
        let mut end = t;
        for (i, o) in order.into_iter().enumerate() {
            let b = self.drums[o];
            if s.now(b, Dof::RX, t).abs() < 0.5 { continue; }
            end = end.max(s.go(b, Dof::RX, t + 0.045 * i as f32, 0.20, 0.0, Ease::Hit));
            s.sound(t + 0.045 * i as f32 + 0.17, "arm.mill.head.drum", Spot::On(b, Vec3::ZERO), 0.30, 0.8);
        }
        end
    }
    // ---- the drawer
    /// It shoots out, and goes right through her. Says when it is out.
    fn opens(&self, s: &mut Score, t: f32, far: f32) -> f32 {
        let hard = self.m.hard;
        let e = s.go(self.drawer, Dof::Z, t, 0.15, -0.34 * far, Ease::Snap);
        s.sound(t, "arm.mill.head.drawer", Spot::On(self.drawer, Vec3::NEG_Z * 0.3), 0.75 * hard.min(1.3), 1.0);
        s.cue(t + 0.12, What::Jolt(0.03 * hard));
        s.cue(t + 0.04, What::Hurt(0.05 * hard));
        let (bow, z) = (s.now(self.q.seat, Dof::RX, t), s.now(self.q.seat, Dof::Z, t));
        let kick = s.dice.range(6.0, 9.0) * far;
        s.go(self.q.seat, Dof::RX, t + 0.03, 0.08, bow.max(0.0) + kick, Ease::Out);
        s.go(self.q.seat, Dof::Z, t + 0.03, 0.08, z.max(-0.01) + 0.015, Ease::Out);
        s.go(self.q.seat, Dof::RZ, t + 0.03, 0.08, s.dice.clone().range(-3.0, 3.0), Ease::Out);
        s.go(self.q.seat, Dof::RX, t + 0.17, 0.5, bow.min(0.0) * 0.4, Ease::Soft);
        s.go(self.q.seat, Dof::Z, t + 0.17, 0.5, z.min(0.0) * 0.4, Ease::Soft);
        s.go(self.q.seat, Dof::RZ, t + 0.17, 0.5, 0.0, Ease::Soft);
        self.q.runs(s, t, 0.5, 0.55, false);
        s.power(0, t + 0.03, 0.0, Some(1.9));
        s.power(0, t + 0.12, 0.30, Some(1.0));
        s.power(0, t + 0.45, 0.02, None);
        for e in 0..2 { s.lid(0, e, t + 0.03, 0.03, Some(1.2)); s.lid(0, e, t + 0.12, 0.05, Some(0.0)); s.lid(0, e, t + 0.24 + 0.05 * e as f32, 0.10, Some(1.0)); s.lid(0, e, t + 0.42, 0.02, None); }
        e
    }
    /// The hand hooks its front, gives it a pull, and lets it run home; it may stick half way. Says when it is shut.
    fn shuts(&self, s: &mut Score, p: &mut Palm) -> f32 {
        let f = Vec3::new(-0.06, -0.14, -1.0);
        self.shapes(s, p, &HOOKS, self.secs(0.24), Ease::Soft);
        p.goes(s, aim(Vec3::new(0.275, 0.852, -0.700), CROOK, f, Vec3::Y), self.secs(0.30), Ease::Soft, [0.0, 0.07, 0.0]);
        let t = p.h.t;
        s.sound(t, "arm.mill.head.finger", Spot::On(self.drawer, Vec3::NEG_Z * 0.33), 0.3, 0.9);
        let pull = self.secs(0.16);
        if s.dice.chance(0.13) {
            // it sticks: once more, and it is her head that jerks with it
            let e = s.go(self.drawer, Dof::Z, t, pull, -0.25, Ease::Hit);
            p.goes(s, aim(Vec3::new(0.275, 0.852, -0.610), CROOK, f, Vec3::Y), pull, Ease::Hit, [0.0; 3]);
            s.sound(e, "arm.mill.groan", Spot::On(self.drawer, Vec3::ZERO), 0.4, 1.5);
            s.go(self.q.seat, Dof::RX, e - 0.03, 0.07, -5.0, Ease::Out);
            s.go(self.q.seat, Dof::RX, e + 0.05, 0.25, 0.0, Ease::Soft);
            let w = s.dice.range(0.20, 0.45) * self.k;
            p.waits(s, w);
            s.go(self.drawer, Dof::Z, p.h.t, 0.06, -0.27, Ease::Out);
            p.goes(s, aim(Vec3::new(0.275, 0.852, -0.630), CROOK, f, Vec3::Y), 0.06, Ease::Out, [0.0; 3]);
        }
        let t = p.h.t;
        let from = s.now(self.drawer, Dof::Z, t);
        s.go(self.drawer, Dof::Z, t, pull, from * 0.42, Ease::In);
        p.goes(s, aim(Vec3::new(0.275, 0.856, -0.36 + from * 0.42), CROOK, f, Vec3::Y), pull, Ease::In, [0.0; 3]);
        let e = s.go(self.drawer, Dof::Z, p.h.t, 0.15, 0.0, Ease::Hit);
        s.sound(e - 0.03, "arm.mill.head.drawer", Spot::On(self.drawer, Vec3::NEG_Z * 0.3), 0.6 * self.m.hard, 0.8);
        s.cue(e - 0.03, What::Jolt(0.02));
        // it goes through her this way as well
        s.go(self.q.seat, Dof::RX, e - 0.10, 0.09, -4.5, Ease::Out);
        s.go(self.q.seat, Dof::RX, e + 0.04, 0.45, 0.0, Ease::Soft);
        e
    }
    // ---- the coins
    fn puts(&self, s: &mut Score, i: usize, t: f32, long: f32, at: Vec3, e: Ease) -> f32 {
        let d = at - Vec3::from(NEST);
        let b = self.loose[i];
        s.go(b, Dof::X, t, long, d.x, if e == Ease::Drop { Ease::Line } else { e });
        s.go(b, Dof::Z, t, long, d.z, if e == Ease::Drop { Ease::Line } else { e });
        s.go(b, Dof::Y, t, long, d.y, e)
    }
    fn is_there(&self, s: &mut Score, b: Id, t: f32, on: bool) {
        s.go(b, Dof::Size, t, 0.01, if on { 0.0 } else { -1.0 }, Ease::Line);
    }
    /// A loose one lies there from that moment on.
    fn lies(&self, s: &mut Score, i: usize, t: f32, at: Vec3) {
        self.puts(s, i, t, 0.001, at, Ease::Line);
        self.is_there(s, self.loose[i], t, true);
    }
    /// One falls from there to there, and jumps, and spins until it lies.
    fn falls(&self, s: &mut Score, i: usize, t: f32, from: Vec3, to: Vec3, loud: f32) -> f32 {
        let b = self.loose[i];
        let high = (from.y - to.y).max(0.004);
        let fall = (2.0 * high / 9.81).sqrt().max(0.04);
        self.lies(s, i, t, from);
        let e = self.puts(s, i, t + 0.002, fall, to, Ease::Drop);
        s.sound(e, "arm.mill.head.coin", Spot::At(to), loud, s.dice.clone().range(1.0, 1.35));
        let up = (high * 0.22).min(0.03);
        let j = to - Vec3::from(NEST);
        let e2 = s.go(b, Dof::Y, e, 0.05, j.y + up, Ease::Out);
        s.go(b, Dof::Y, e2, 0.05, j.y, Ease::Drop);
        let tilt = s.dice.sign() * (6.0 + high * 90.0).min(34.0);
        s.go(b, Dof::RX, t, fall, tilt, Ease::Line);
        s.go(b, Dof::RX, e, 0.09, -tilt * 0.4, Ease::Soft);
        s.go(b, Dof::RX, e + 0.09, 0.10, 0.0, Ease::Soft);
        e + 0.12
    }
    /// The one it has between thumb and finger is let go over the gullet, and goes down ring by ring. Says when it is through.
    fn swallows(&self, s: &mut Score, t: f32) -> f32 {
        let b = self.loose[4];
        self.is_there(s, self.coin, t, false);
        self.lies(s, 4, t, MOUTH);
        let mut u = t + 0.002;
        let mut from = MOUTH;
        for (i, y) in [0.178f32, 0.146, 0.098, 0.050, 0.002].into_iter().enumerate() {
            let to = Vec3::new(NEST[0] + s.dice.range(-0.012, 0.012), TOP + y, NEST[2] + s.dice.range(-0.012, 0.012));
            let long = ((from.y - to.y) * [3.2, 1.9, 1.35, 1.1, 1.0][i]).clamp(0.045, 0.10);
            u = self.puts(s, 4, u, long, to, Ease::In);
            s.sound(u, "arm.mill.head.coin", Spot::At(to), 0.30 - 0.03 * i as f32, 1.5 - 0.13 * i as f32);
            from = to;
        }
        let round = 620.0 * s.dice.sign();
        s.go(b, Dof::RX, t, u - t, round, Ease::Line);
        self.is_there(s, b, u + 0.02, false);
        s.go(b, Dof::RX, u + 0.05, 0.01, 0.0, Ease::Line);
        // one sees it go down in the straws, and in her
        self.q.runs(s, u, 0.45, 0.35, false);
        u
    }
    /// Whatever lies there is pushed over the edge into the hand that waits for it; the side of its own hand goes along. Says when.
    fn pushes(&self, s: &mut Score, p: &mut Palm, lying: &[(usize, Vec3)], secs: f32) -> f32 {
        let x = lying.iter().map(|c| c.1.x).sum::<f32>() / lying.len().max(1) as f32;
        let z = lying.iter().map(|c| c.1.z).fold(-9.0f32, f32::max) + 0.020;
        let (f, b, side) = (Vec3::new(-0.96, -0.10, -0.10), Vec3::new(0.0, 0.92, -0.40), Vec3::new(-0.050, -0.235, 0.014));
        self.shapes(s, p, &FLAT, secs * 0.5, Ease::Soft);
        p.goes(s, aim(Vec3::new(x - 0.06, TOP + 0.010, z + 0.012), side, f, b), secs * 0.52, Ease::Soft, [0.0, 0.05, 0.03]);
        let far = -0.408 - z;
        let t = p.h.t;
        p.goes(s, aim(Vec3::new(x - 0.06, TOP + 0.010, z + far), side, f, b), secs * 0.48, self.e(Ease::Soft), [0.0; 3]);
        for (i, at) in lying {
            let to = Vec3::new(at.x, at.y, at.z + far + 0.010);
            self.puts(s, *i, t + 0.02, secs * 0.46, to, self.e(Ease::Soft));
            let e = p.h.t + s.dice.range(0.0, 0.07);
            let e = self.puts(s, *i, e, 0.10, Vec3::new(at.x * 0.7, TOP - 0.055, -0.475), Ease::Drop);
            s.go(self.loose[*i], Dof::RX, e - 0.10, 0.10, -70.0, Ease::Line);
            self.is_there(s, self.loose[*i], e, false);
            s.sound(e, "arm.mill.head.coin", Spot::At(Vec3::new(at.x, TOP - 0.05, -0.47)), 0.22, s.dice.clone().range(0.9, 1.2));
        }
        p.h.t
    }
    /// It is afraid: it holds on to the edge, and the drawer chatters.
    fn clings(&self, s: &mut Score, p: &mut Palm, secs: f32) {
        self.shapes(s, p, &HOOKS, secs * 0.8, Ease::Snap);
        p.goes(s, aim(Vec3::new(0.300, TOP - 0.030, -0.440), CROOK, Vec3::new(-0.05, -0.12, -1.0), Vec3::Y), secs, Ease::Snap, [0.0, 0.05, 0.0]);
        s.shake(&p.h, 0.7, 0.003, 11.0);
        self.chatters(s, p.h.t - secs * 0.5, 0.6);
    }
    fn chatters(&self, s: &mut Score, t: f32, long: f32) {
        let mut u = t;
        let was = s.now(self.drawer, Dof::Z, t);
        while u < t + long {
            let v = s.dice.range(0.004, 0.011);
            u = s.go(self.drawer, Dof::Z, u, 0.035, was - v, Ease::Out);
            s.sound(u, "arm.mill.head.drawer", Spot::On(self.drawer, Vec3::NEG_Z * 0.3), 0.12, 1.8);
            u = s.go(self.drawer, Dof::Z, u, 0.035, was, Ease::Hit) + s.dice.range(0.0, 0.05);
        }
    }
    /// How it takes something small from above: the hand comes down over it with its back to whoever stands there.
    fn from_above(&self, s: &mut Score, at: Vec3) -> Aim {
        let x = s.dice.range(-0.30, 0.05);
        aim(at, PINCH, Vec3::new(x, -0.80, -0.55), Vec3::new(x * 0.4, 0.50, -0.86))
    }
}

/// The hand, for the scores that all machines have in common.
struct Grip { off: bool }
impl Grip {
    fn lying(&self, life: f32) -> (Stand, bool) {
        if life > 0.5 { (waits(), true) } else { (limp(self.off), false) }
    }
}
impl Limb for Grip {
    fn lies(&self, s: &mut Score, rig: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let j = Job::default();
        let w = Work::of(rig, &j, 1.0);
        let (to, home) = self.lying(life);
        let r = waits().aim;
        if t <= 0.0 && long <= 0.0 {
            s.rests(w.arm, Spot::On(w.lap, Vec3::ZERO), Way::With(w.lap, r.way));
            s.leaves(w.arm, 0.10);
            for b in w.loose.into_iter().chain([w.coin]) { s.mine(b); s.set(b, Dof::Size, -1.0); }
            s.mine(w.lap);
            w.holds(s, &to.shape);
            // (it is told at once, so that what comes after is measured from here)
            let mut p = Palm { h: s.hand_at(w.arm, 0.0) };
            s.roll(&p.h, to.aim.roll, 0.0, Ease::Line);
            p.goes(s, to.aim, 0.02, Ease::Line, [0.0; 3]);
            return t;
        }
        let mut p = Palm { h: s.hand_at(w.arm, t) };
        w.shapes(s, &p, &to.shape, long, if home { Ease::Soft } else { Ease::Oil });
        if home {
            s.point(&p.h, Way::With(w.lap, r.way), long * 0.94);
            s.roll(&p.h, to.aim.roll, long, Ease::Soft);
            s.over(&mut p.h, Spot::On(w.lap, Vec3::ZERO), long, Ease::Soft, [0.0, 0.07, 0.0]);
        } else {
            p.goes(s, to.aim, long, Ease::Soft, [0.0, 0.05, 0.0]);
        }
        t + long
    }
    fn tries(&self, s: &mut Score, rig: &Rig, t: f32, i: usize) -> f32 {
        let j = Job::default();
        let w = Work::of(rig, &j, 1.0);
        let rest = limp(self.off).shape;
        let mut p = Palm { h: s.hand_at(w.arm, t) };
        match i % 4 {
            // a fist, and open again
            0 => { w.shapes(s, &p, &FIST, 0.22, Ease::Hit); p.waits(s, 0.30); w.shapes(s, &p, &OFFERS, 0.24, Ease::Out); p.waits(s, 0.30); w.shapes(s, &p, &rest, 0.35, Ease::Soft); p.waits(s, 0.30); }
            // one finger after another
            1 => for f in [4usize, 2, 0] { let b = w.fingers[f]; let v = s.now(b, Dof::RX, p.h.t); s.go(b, Dof::RX, p.h.t, 0.10, v + 34.0, Ease::Snap); s.go(b, Dof::RX, p.h.t + 0.13, 0.22, v, Ease::Soft); p.waits(s, 0.11); },
            // thumb and finger look for one another
            2 => { w.shapes(s, &p, &PINCHES, 0.20, Ease::Stalk); p.waits(s, 0.27); let f = w.fingers[0]; for _ in 0..2 { let v = s.now(f, Dof::RX, p.h.t); s.go(f, Dof::RX, p.h.t, 0.05, v + 9.0, Ease::Out); s.go(f, Dof::RX, p.h.t + 0.06, 0.05, v, Ease::Hit); p.waits(s, 0.13); } w.shapes(s, &p, &rest, 0.35, Ease::Soft); p.waits(s, 0.28); }
            // the first one points at nobody
            _ => { w.shapes(s, &p, &POINTS, 0.18, Ease::Snap); p.waits(s, 0.42); w.shapes(s, &p, &rest, 0.35, Ease::Soft); p.waits(s, 0.30); }
        }
        p.h.t
    }
    fn at(&self, rig: &Rig) -> Spot {
        Spot::On(rig.arms[rig.arm("hand")].tool, Vec3::new(0.0, -0.12, 0.0))
    }
    /// The two rods go home behind the ears: the drawer tries them.
    fn fastens(&self, s: &mut Score, rig: &Rig, _: &Job, t: f32) -> f32 {
        let (d, q) = (rig.bone("drawer"), Throat::of(rig, 0));
        let e = s.go(d, Dof::Z, t, 0.12, -0.060, Ease::Snap);
        s.go(q.seat, Dof::RX, t + 0.02, 0.09, 5.0, Ease::Out);
        s.sound(t + 0.08, "arm.mill.head.port", Spot::On(rig.bone("tip.rod0.rod"), Vec3::ZERO), 0.5, 0.8);
        s.sound(t + 0.14, "arm.mill.head.port", Spot::On(rig.bone("tip.rod1.rod"), Vec3::ZERO), 0.5, 0.75);
        s.cue(t + 0.08, What::Hurt(0.03));
        let e = s.go(d, Dof::Z, e + 0.10, 0.12, 0.0, Ease::Hit);
        s.go(q.seat, Dof::RX, e - 0.10, 0.22, 0.0, Ease::Soft);
        s.sound(e, "arm.mill.head.drawer", Spot::On(d, Vec3::NEG_Z * 0.3), 0.4, 1.0);
        e + 0.05
    }
    fn undoes(&self, s: &mut Score, rig: &Rig, _: &Job, t: f32) -> f32 {
        let (d, q) = (rig.bone("drawer"), Throat::of(rig, 0));
        for (i, r) in ["tip.rod0.rod", "tip.rod1.rod"].into_iter().enumerate() {
            let t = t + 0.20 * i as f32;
            s.sound(t, "arm.mill.head.draw", Spot::On(rig.bone(r), Vec3::ZERO), 0.4, 0.8 + 0.1 * i as f32);
            s.go(q.seat, Dof::RZ, t, 0.10, if i == 0 { 3.0 } else { -3.0 }, Ease::Out);
            s.go(q.seat, Dof::RZ, t + 0.11, 0.18, 0.0, Ease::Soft);
        }
        // there is nobody on it any more: the drawer runs out by itself, a hand's breadth
        let e = s.go(d, Dof::Z, t + 0.42, 0.5, -0.085, Ease::Soft);
        s.go(d, Dof::Z, e + 1.6, 0.6, 0.0, Ease::Soft);
        t + 0.45
    }
    /// It knows where the leads are. Whoever it trusts it helps; of whoever it does not trust it has the sleeve, until it goes dead.
    fn helps(&self, s: &mut Score, rig: &Rig, j: &Job, lead: usize, t: f32, long: f32) {
        let mind = throat::mind(j);
        if self.off || mind.mute > 0.7 { return; }
        let w = Work::of(rig, j, 1.0);
        let trusts = mind.glad > 0.15 || mind.fear < 0.25 && mind.glad > -0.1;
        let mut p = Palm { h: s.hand_at(w.arm, t - 0.30) };
        if trusts {
            if lead > 0 { return; }
            // to the nape, thumb and finger; it draws with them; and then it falls where it is
            w.shapes(s, &p, &READY, 0.2, Ease::Soft);
            let at = Vec3::new(NECK[0] + 0.02, NECK[1] + 0.12, NECK[2] + 0.235);
            p.goes_to(s, Spot::On(w.q.seat, Vec3::new(0.012, 0.115, 0.225)), aim(at, PINCH, Vec3::new(-0.90, -0.10, 0.10), Vec3::new(0.25, 0.75, 0.65)), 0.34, Ease::Stalk, [0.10, 0.10, 0.04]);
            w.shapes(s, &p, &PINCHES, 0.10, Ease::Hit);
            p.waits(s, (long * 0.45).max(0.1));
            p.goes_to(s, Spot::On(w.q.seat, Vec3::new(0.06, 0.10, 0.30)), aim(at + Vec3::new(0.05, 0.0, 0.07), PINCH, Vec3::new(-0.90, -0.10, 0.10), Vec3::new(0.25, 0.75, 0.65)), 0.20, Ease::Out, [0.0; 3]);
            w.shapes(s, &p, &OFFERS, 0.12, Ease::Out);
            p.waits(s, 0.08);
            let to = limp(false);
            w.shapes(s, &p, &to.shape, 0.4, Ease::Oil);
            p.goes(s, to.aim, 0.5, Ease::In, [0.06, 0.03, 0.0]);
            s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(to.aim.tip), 0.35, 0.7);
        } else if lead == 0 {
            // it has them by the sleeve. It lets go when there is nothing left in it to hold with
            w.shapes(s, &p, &TRAP, 0.14, Ease::Out);
            let at = w.user(J::WristL, [0.0, 0.02, 0.0]);
            p.goes_to(s, at, aim(Vec3::new(0.02, 1.16, -0.34), PINCH, Vec3::new(-0.75, -0.15, -0.55), Vec3::new(0.0, 0.85, -0.5)), 0.24, Ease::Snap, [0.02, 0.10, -0.03]);
            w.shapes(s, &p, &PINCHES, 0.09, Ease::Hit);
            s.deed(p.h.t + 0.05, Deed::Serve(1));
            s.shake(&p.h, long + 0.5, 0.006, 8.0);
            p.waits(s, long + 0.45);
            let to = limp(false);
            w.shapes(s, &p, &to.shape, 0.5, Ease::Soft);
            p.waits(s, 0.22);
            p.goes(s, to.aim, 0.45, Ease::In, [0.0, 0.02, 0.0]);
            s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(to.aim.tip), 0.4, 0.7);
        }
    }
    /// It keeps out of the way of the cloth, flat; or, if it likes it, it lies there open.
    fn aside(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32, until: f32) {
        let mind = throat::mind(j);
        if self.off || !throat::awake(j) { return; }
        let w = Work::of(rig, j, 1.0);
        let mut p = Palm { h: s.hand_at(w.arm, t + 0.05) };
        let to = if mind.glad > 0.3 { open() } else { ducks() };
        w.shapes(s, &p, &to.shape, 0.5, Ease::Soft);
        p.goes(s, Aim { tip: to.aim.tip + if mind.glad > 0.3 { Vec3::ZERO } else { Vec3::Y * 0.035 }, ..to.aim }, 0.55, Ease::Soft, [0.0, 0.05, 0.0]);
        if mind.glad > 0.3 { let k = s.dice.range(1.2, 2.2); p.waits(s, k); w.shapes(s, &p, &LIMP, 0.8, Ease::Soft); p.waits(s, 1.0); w.shapes(s, &p, &OFFERS, 0.8, Ease::Soft); }
        p.h.t = p.h.t.max(until - 0.3);
        w.goes_home(s, &mut p, 0.7);
    }
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let what = MAKE.options.get(j.option as usize).map_or("", |o| o.id);
    if throat::shared(&mut s, rig, spec, j, &Grip { off: matches!(what, "dark" | "wake") || matches!(what, "mend" | "wiped") && !throat::awake(j) }) {
        if what == "torn" {
            // her chin takes the figures along. They run, and come up again by themselves
            let mut d = s.dice.fork("figures");
            for (i, n) in DRUMS.into_iter().enumerate() {
                let (b, t) = (rig.bone(n), 0.07 + 0.004 * i as f32);
                s.go(b, Dof::Y, t, 0.045, -0.105, Ease::Hit);
                s.go(b, Dof::RX, t, d.range(0.5, 0.9), 360.0 * d.sign() * d.int(1, 3) as f32, Ease::Out);
                s.go(b, Dof::Y, t + 0.80, 0.35, 0.0, Ease::Soft);
            }
            let yoke = rig.bone("tip.yoke");
            s.go(yoke, Dof::Y, 0.07, 0.045, -0.105, Ease::Hit);
            s.go(yoke, Dof::Y, 0.88, 0.35, 0.0, Ease::Soft);
            s.sound(0.10, "arm.mill.head.drum", Spot::On(rig.bone(DRUMS[2]), Vec3::ZERO), 0.9, 0.7);
        }
        return s.done();
    }
    let k = s.dice.range(0.86, 1.18);
    let w = Work::of(rig, j, k);
    if what == "empty" {
        empty(&mut s, &w);
        return s.done();
    }
    let mut p = w.takes_the_hand(&mut s);
    s.fight(0, 0.0, 0.1, 0.35);
    match what {
        "price" => price(&mut s, &w, &mut p),
        "naught" => naught(&mut s, &w, &mut p),
        "sale" => sale(&mut s, &w, &mut p),
        "short" => short(&mut s, &w, &mut p),
        "refuse" => refuse(&mut s, &w, &mut p),
        "thief" => thief(&mut s, &w, &mut p),
        _ => count(&mut s, &w, &mut p),
    }
    s.sees(0, s.long - 0.1, None);
    s.done()
}

/// Where somebody lays what they want to know the price of; where whoever pays holds out their hand, as nearly as one knows; and where they have their face.
const WARE: Vec3 = Vec3::new(0.02, TOP + 0.03, -0.36);
const HELD_OUT: Vec3 = Vec3::new(0.02, 1.03, -0.53);

/// What is it worth? She leans out over the thing; the hand turns it once, and does not take it; the figures run.
fn price(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let thing = w.user(J::HandR, [0.0; 3]);
    let face = w.user(J::Face, [0.0; 3]);
    let eyes_first = s.dice.chance(0.5) || w.m.omits();
    let (t_eye, t_hand) = if eyes_first { (0.0, w.secs(0.42)) } else { (w.secs(0.45), 0.0) };
    let turn = s.dice.range(-5.0, 9.0);
    // ---- the eyes
    if !w.m.omits() {
        w.sees(s, t_eye, thing);
        w.leans(s, t_eye, w.secs(0.5), s.dice.clone().range(0.045, 0.070), s.dice.clone().range(11.0, 17.0), turn, w.e(Ease::Stalk));
        let t = t_eye + w.secs(0.55);
        w.squints(s, t, t + w.secs(0.7), 0.55);
    }
    // ---- the hand
    p.h.t = t_hand;
    let mut said = w.secs(1.5) + if eyes_first { 0.0 } else { 0.1 };
    match w.m.mood {
        Mood::Quiet => {
            // it lies where it is, and one finger lifts itself
            let f = w.fingers[0];
            let t = p.h.t + w.m.waits;
            s.go(f, Dof::RX, t, 0.35, 24.0, Ease::Notch(3));
            s.go(f, Dof::RX, t + 0.9, 0.5, OFFERS[0], Ease::Soft);
            said = t + 0.5;
            p.h.t = t + 1.4;
        }
        Mood::Afraid => {
            // from as far off as it can, with one finger; and back at once, to where it can hold on to something
            w.shapes(s, p, &POINTS, 0.16, Ease::Snap);
            let a = aim(HELD_OUT + Vec3::new(0.03, 0.0, 0.05), FORE, Vec3::new(-0.25, -0.12, -1.0), Vec3::Y);
            p.goes_to(s, Spot::At(a.tip), a, w.secs(0.34), Ease::Snap, [0.0, 0.08, 0.0]);
            s.shake(&p.h, 0.5, w.m.tremor.max(0.004), 10.0);
            for _ in 0..s.dice.int(1, 2) { let b = Aim { tip: a.tip + Vec3::new(0.0, 0.03, 0.07), ..a }; p.goes(s, b, 0.10, Ease::Out, [0.0; 3]); p.goes(s, a, 0.11, Ease::Snap, [0.0; 3]); s.sound(p.h.t, "arm.mill.head.tick", Spot::At(a.tip), 0.3, 1.2); }
            w.clings(s, p, 0.28);
        }
        _ => {
            w.shapes(s, p, &READY, w.secs(0.30), Ease::Soft);
            let from = Vec3::new(-0.42, -0.66, -0.62);
            let a = aim(HELD_OUT + Vec3::Y * 0.02, PINCH, from, Vec3::new(-0.15, 0.62, -0.77));
            let act = w.m.act(s, p.h.t, 0.42 * w.k);
            p.h.t = act.t;
            p.goes_to(s, thing, a, act.long, if act.halts.is_some() { act.ease } else { w.e(Ease::Stalk) }, [0.05, 0.14, 0.0]);
            act.house(s, &w.q, Grip { off: false }.at(w.rig));
            w.shapes(s, p, &PINCHES, 0.10, Ease::Hit);
            s.sound(p.h.t + 0.08, "arm.mill.head.finger", thing, 0.3, 1.2);
            p.waits(s, 0.10);
            // once round, one way or the other; there may be something written underneath
            let round = s.dice.sign() * s.dice.range(65.0, 105.0);
            let long = w.secs(s.dice.range(0.28, 0.46));
            let e = *s.dice.pick(&[Ease::Snap, Ease::Soft, Ease::Notch(4)]);
            s.roll(&p.h, a.roll + round, long, w.e(e));
            p.waits(s, long + w.secs(s.dice.clone().range(0.05, 0.25)));
            if s.dice.chance(0.4) { s.roll(&p.h, a.roll + round * 0.2, long * 0.8, Ease::Soft); p.waits(s, long * 0.8); }
            w.shapes(s, p, &READY, 0.12, Ease::Out);
            said = said.max(p.h.t - w.secs(0.15));
        }
    }
    // ---- what it comes to
    let t = (said - w.secs(0.85)).max(0.05);
    w.runs(s, t, w.secs(0.85), j.much);
    s.deed(said, Deed::Serve(0));
    if w.q.n == 0 && throat::awake(j) { s.say(said, Voice::Head, "price"); }
    if !w.m.omits() { w.sees(s, said - 0.05, face); }
    w.leans(s, said, w.secs(0.5), 0.0, if w.m.kind() { 4.0 } else { 0.0 }, 0.0, Ease::Soft);
    if w.m.kind() { w.leans(s, said + w.secs(0.95), w.secs(0.45), 0.0, 0.0, 0.0, Ease::Soft); }
    // ---- and then: the counter is knocked on, or the thing is patted, or the hand only goes
    if !matches!(w.m.mood, Mood::Quiet | Mood::Afraid) {
        if w.m.kind() {
            w.shapes(s, p, &FLAT, 0.16, Ease::Soft);
            for _ in 0..2 { let a = aim(HELD_OUT + Vec3::new(0.0, 0.035, 0.02), PALM, Vec3::new(-0.35, -0.15, -1.0), Vec3::Y); p.goes(s, a, 0.13, Ease::Soft, [0.0, 0.02, 0.0]); p.goes(s, Aim { tip: a.tip - Vec3::Y * 0.022, ..a }, 0.09, Ease::Soft, [0.0; 3]); }
        } else if w.m.is(Mood::Cross) || s.dice.chance(0.35) {
            w.shapes(s, p, &POINTS, 0.16, Ease::Snap);
            p.goes(s, aim(WARE + Vec3::new(0.09, -0.026, 0.05), FORE, Vec3::new(-0.35, -0.42, -0.84), Vec3::new(-0.2, 0.9, -0.4)), w.secs(0.22), Ease::Hit, [0.0, 0.04, 0.0]);
            let n = s.dice.int(1, 3) as usize;
            w.knocks(s, p, n, w.m.hard);
        }
    }
    w.goes_home(s, p, w.secs(0.45));
    let t = p.h.t.max(said + w.secs(0.75));
    w.naughts(s, t - 0.15);
    s.end(t + 0.25);
}

/// Nothing in one's hand. Its own opens beneath, and waits; and shuts, finger by finger.
fn naught(s: &mut Score, w: &Work, p: &mut Palm) {
    let theirs = w.user(J::HandR, [0.0; 3]);
    w.sees(s, 0.0, theirs);
    if s.dice.chance(0.4) && !w.m.omits() { p.h.t = 0.05; let n = s.dice.int(1, 2) as usize; w.knocks(s, p, n, 0.8 * w.m.hard); }
    let act = w.m.act(s, p.h.t, 0.44 * w.k);
    p.h.t = act.t;
    w.shapes(s, p, &OFFERS, act.long * 0.9, Ease::Soft);
    // (whoever has given up holds it out only two thirds of the way; whoever is afraid keeps it near)
    let out = match w.m.mood { Mood::Quiet => 0.13, Mood::Afraid => 0.10, _ => 0.0 };
    let at = Vec3::new(0.03 + out * 0.5, TOP + 0.075, -0.455 + out);
    let f = Vec3::new(-0.45, 0.10, -0.90);
    p.goes(s, aim(at, HOLLOW, f, Vec3::new(0.10, -1.0, -0.10)), act.long, if act.halts.is_some() { act.ease } else { w.e(Ease::Soft) }, [0.02, 0.10, 0.0]);
    act.house(s, &w.q, Grip { off: false }.at(w.rig));
    if act.tremor > 0.0 { s.shake(&p.h, 1.2, act.tremor, 9.0); }
    s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(at), 0.2, 0.8);
    w.leans(s, act.t, w.secs(0.5), 0.030, 9.0, s.dice.clone().range(-4.0, 4.0), w.e(Ease::Soft));
    // ---- well?
    let said = p.h.t + w.secs(s.dice.range(0.35, 0.6));
    let beckons = if w.m.omits() { 0 } else { s.dice.int(0, 2) };
    p.waits(s, w.secs(0.18));
    for _ in 0..beckons {
        let mut c = OFFERS;
        for i in [0usize, 3, 6] { c[i] -= 34.0; c[i + 1] -= 30.0; }
        w.shapes(s, p, &c, 0.15, Ease::Snap);
        p.waits(s, 0.17);
        w.shapes(s, p, &OFFERS, 0.16, Ease::Out);
        p.waits(s, 0.19);
    }
    s.deed(said, Deed::Serve(0));
    if throat::awake(w.j) { s.say(said, Voice::Head, "naught"); }
    w.sees(s, said, w.user(J::Face, [0.0; 3]));
    // the drums go once all round, and come to nothing
    for (i, d) in w.drums.into_iter().enumerate() {
        let i = if s.dice.chance(0.5) { i } else { 4 - i } as f32;
        let t = said - 0.30 + 0.05 * i;
        let e = s.go(d, Dof::RX, t, w.secs(0.55), 360.0, Ease::Out);
        s.sound(e, "arm.mill.head.drum", Spot::On(d, Vec3::ZERO), 0.32, 0.9 + 0.05 * i);
        s.go(d, Dof::RX, e + 0.6, 0.001, 0.0, Ease::Line);
    }
    let w_ = w.secs(s.dice.range(0.15, 0.7)) * if w.m.is(Mood::Cross) { 0.4 } else { 1.0 };
    p.h.t = p.h.t.max(said + w_);
    // ---- it shuts, a finger at a time, and is drawn in
    let mut order = [2usize, 1, 0];
    if s.dice.chance(0.3) { order.reverse(); }
    for f in order {
        let (a, b) = (w.fingers[f * 2], w.fingers[f * 2 + 1]);
        s.go(a, Dof::RX, p.h.t, w.secs(0.13), FIST[f * 3], w.e(Ease::Snap));
        s.go(b, Dof::RX, p.h.t + 0.02, w.secs(0.13), FIST[f * 3 + 1], w.e(Ease::Snap));
        s.sound(p.h.t + 0.10, "arm.mill.head.finger", Spot::On(a, Vec3::ZERO), 0.25, 1.1 - 0.1 * f as f32);
        p.waits(s, w.secs(0.085));
    }
    w.leans(s, p.h.t, w.secs(0.5), 0.0, 0.0, 0.0, Ease::Soft);
    if w.m.tells() { w.clings(s, p, 0.35); }
    p.waits(s, 0.06);
    w.goes_home(s, p, w.secs(0.55));
    s.end(p.h.t + 0.1);
}

/// Money. Taken out of the palm, held to her eye, rung, swallowed; the drawer goes through her; change is counted, and pushed over.
fn sale(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let n = if j.kind > 0 { j.kind.min(4) as usize } else { s.dice.int(1, 3) as usize };
    // whoever stands too far off to give it has put it in the dish
    let dish = Vec3::from(DISH) + Vec3::Y * 0.013;
    let far = j.at != Vec3::ZERO && -j.at.z > 1.25;
    let (from, about) = if far { (Spot::At(dish), dish) } else { (w.user(J::HandR, [0.0; 3]), HELD_OUT) };
    if far { w.lies(s, 0, 0.0, dish); s.sound(0.0, "arm.mill.head.coin", from, 0.4, 1.1); }
    let omits = w.m.omits();
    w.sees(s, 0.0, if omits { w.user(J::Chest, [0.0; 3]) } else { from });
    w.runs(s, 0.05, w.secs(0.9), j.much);
    // ---- it comes over the palm, stops, looks, and takes it
    let act = w.m.act(s, 0.0, 0.46 * w.k);
    p.h.t = act.t;
    w.shapes(s, p, &READY, act.long * 0.7, Ease::Soft);
    let a = w.from_above(s, about);
    let arc = [s.dice.range(-0.04, 0.06), s.dice.range(0.10, 0.18), 0.0];
    p.goes_to(s, from, a, act.long, if act.halts.is_some() { act.ease } else { w.e(Ease::Stalk) }, arc);
    act.house(s, &w.q, Grip { off: false }.at(w.rig));
    if act.tremor > 0.0 { s.shake(&p.h, 0.4, act.tremor * 0.6, 10.0); }
    w.shapes(s, p, &PINCHES, 0.09, Ease::Hit);
    p.waits(s, 0.07);
    if far { w.is_there(s, w.loose[0], p.h.t, false); }
    w.is_there(s, w.coin, p.h.t, true);
    s.sound(p.h.t, "arm.mill.head.coin", from, 0.3, 1.4);
    p.waits(s, 0.05);
    // ---- to the eye and to the plate, one or the other first; whoever has gone quiet does neither
    let eye_first = s.dice.chance(0.5);
    let looks = !omits && (!w.m.is(Mood::Afraid) || s.dice.chance(0.5));
    let rings = !omits;
    for step in 0..2 {
        if (step == 0) == eye_first {
            if !looks { continue; }
            let face = Spot::Of(0, J::Face, Vec3::new(0.070, -0.012, -0.105));
            let a = aim(Vec3::new(-0.10, 1.245, -0.255), PINCH, Vec3::new(-0.88, 0.40, -0.16), Vec3::new(0.10, 0.20, -1.0));
            p.goes_to(s, face, a, w.secs(0.38), w.e(Ease::Soft), [0.07, 0.03, -0.05]);
            let t = p.h.t;
            w.sees(s, t - 0.15, Spot::On(w.rig.arms[w.arm].tool, Vec3::new(0.0, -GRIP, 0.0)));
            let hold = w.secs(s.dice.range(0.26, 0.60)) * if w.m.is(Mood::Cross) { 1.5 } else { 1.0 };
            w.squints(s, t - 0.1, t + hold, 0.45);
            // turned over between two fingers, once or twice
            for i in 0..s.dice.int(1, 2) { let b = w.coin; let v = s.now(b, Dof::RX, t); s.go(b, Dof::RX, t + 0.06 + 0.2 * i as f32, 0.14, v + 180.0, Ease::Snap); let f = w.fingers[0]; let v = s.now(f, Dof::RX, t); s.go(f, Dof::RX, t + 0.05 + 0.2 * i as f32, 0.07, v + 7.0, Ease::Out); s.go(f, Dof::RX, t + 0.13 + 0.2 * i as f32, 0.07, v, Ease::Soft); }
            p.waits(s, hold);
        } else if rings {
            let plate = Vec3::new(0.045, TOP + 0.030, -0.205);
            let a = aim(plate, PINCH, Vec3::new(-0.42, -0.76, -0.50), Vec3::new(-0.05, 0.52, -0.85));
            let up = Aim { tip: a.tip + Vec3::Y * 0.045, ..a };
            w.sees(s, p.h.t + 0.1, Spot::At(plate));
            p.goes(s, up, w.secs(0.30), w.e(Ease::Soft), [0.04, 0.03, 0.0]);
            let wrong = s.dice.chance(0.08) || w.m.is(Mood::Cross) && s.dice.chance(0.35);
            for again in 0..if wrong { 2 } else { 1 } {
                let bad = wrong && again == 0;
                for i in 0..s.dice.int(1, 3) {
                    p.goes(s, a, 0.06, Ease::Hit, [0.0; 3]);
                    s.sound(p.h.t, "arm.mill.head.coin", Spot::At(plate), 0.6 * w.m.hard, if bad { 0.72 } else { 1.7 } + 0.05 * i as f32);
                    p.goes(s, Aim { tip: a.tip + Vec3::Y * 0.030, ..a }, 0.08, Ease::Out, [0.0; 3]);
                }
                if bad {
                    // that is not how it ought to sound. It hears it out; it looks at whoever gave it
                    w.sees(s, p.h.t + 0.1, w.user(J::Face, [0.0; 3]));
                    s.go(w.q.seat, Dof::RZ, p.h.t, 0.25, 8.0, Ease::Soft);
                    let hold = w.secs(s.dice.range(0.45, 0.9));
                    p.waits(s, hold);
                    s.go(w.q.seat, Dof::RZ, p.h.t, 0.25, 0.0, Ease::Soft);
                    w.sees(s, p.h.t, Spot::At(plate));
                }
            }
        }
    }
    // ---- down it goes
    let a = aim(MOUTH + Vec3::Y * 0.018, PINCH, Vec3::new(-0.40, -0.80, -0.40), Vec3::new(-0.35, 0.40, -0.85));
    p.goes(s, a, w.secs(if omits { 0.42 } else { 0.30 }), w.e(Ease::Snap), [0.0, 0.06, 0.0]);
    w.shapes(s, p, &READY, 0.09, Ease::Out);
    let down = w.swallows(s, p.h.t + 0.03);
    w.sees(s, p.h.t, Spot::At(MOUTH));
    // ---- and through her
    let out = down + w.secs(s.dice.range(0.05, 0.22));
    let open = w.opens(s, out, 1.0);
    s.deed(out + 0.04, Deed::Serve(0));
    if !omits { w.sees(s, open + 0.25, w.user(J::HandR, [0.0; 3])); }
    // ---- change: one dip into the drawer, and then it deals: into a row, on a pile, or into the palm. Whoever has given up brings a heap, and does not count
    p.h.t = p.h.t.max(out + 0.10);
    let well = [0.163f32, 0.275, 0.387][s.dice.below(3)];
    let into = Vec3::new(well, 0.795, -0.545 + s.dice.range(-0.03, 0.05));
    p.goes(s, aim(into, PINCH, Vec3::new(-0.12, -0.90, -0.42), Vec3::new(0.0, 0.42, -0.90)), w.secs(0.34), w.e(Ease::Soft), [0.0, 0.05, 0.0]);
    w.shapes(s, p, &PINCHES, 0.10, Ease::Hit);
    s.sound(p.h.t + 0.05, "arm.mill.head.coin", Spot::At(into), 0.35, 0.95);
    p.waits(s, 0.10);
    w.is_there(s, w.coin, p.h.t, true);
    let kind = w.m.kind();
    let all = n + kind as usize;
    let mode = if omits { 3 } else if kind { 0 } else { s.dice.weighted(&[1.0, 0.8, if far { 0.0 } else { 0.7 }]) };
    let place = |i: usize| match mode { 1 => Vec3::new(0.030, TOP + 0.0055 + 0.0088 * i as f32, -0.340), 3 => Vec3::new(0.035 + 0.028 * (i as f32 - 0.8), TOP + 0.0055 + 0.005 * (i % 2) as f32, -0.330 + 0.020 * ((i * 7 % 3) as f32 - 1.0)), _ => Vec3::new(0.068 - 0.056 * i as f32, TOP + 0.0055, -0.342) };
    let mut lying = vec![];
    if mode == 2 {
        // into the palm, one after another, and each is let go a finger's breadth above it
        for i in 0..all {
            let a = w.from_above(s, HELD_OUT);
            p.goes_to(s, w.user(J::HandR, [0.0; 3]), a, if i == 0 { w.secs(0.36) } else { 0.11 }, w.e(Ease::Soft), [0.0, if i == 0 { 0.08 } else { 0.03 }, 0.0]);
            w.shapes(s, p, &READY, 0.06, Ease::Out);
            s.sound(p.h.t + 0.04, "arm.mill.head.coin", w.user(J::HandR, [0.0; 3]), 0.35, 1.1 + 0.07 * i as f32);
            p.waits(s, 0.05);
            if i + 1 == all { w.is_there(s, w.coin, p.h.t, false); } else { w.shapes(s, p, &PINCHES, 0.06, Ease::Hit); p.waits(s, 0.05); }
        }
    } else {
        for i in 0..all {
            let at = place(i);
            let up = at + Vec3::Y * if omits { 0.05 } else { 0.026 };
            let a = aim(up, PINCH, Vec3::new(-0.30, -0.78, -0.55), Vec3::new(-0.10, 0.52, -0.85));
            let long = if i == 0 { w.secs(0.36) } else if omits { 0.02 } else { w.secs(0.125) };
            p.goes(s, a, long, if i == 0 { w.e(Ease::Soft) } else { Ease::Snap }, [0.0, if i == 0 { 0.07 } else { 0.012 }, 0.0]);
            // (the thumb lets one go)
            let b = w.fingers[7];
            s.go(b, Dof::RX, p.h.t - 0.02, 0.05, PINCHES[12] + 16.0, Ease::Out);
            s.go(b, Dof::RX, p.h.t + 0.04, 0.05, PINCHES[12], Ease::Hit);
            w.falls(s, i, p.h.t, up, at, 0.42 * w.m.hard);
            lying.push((i, at));
            if !omits { p.waits(s, 0.045); w.sees(s, p.h.t, Spot::At(at)); }
        }
        w.is_there(s, w.coin, p.h.t, false);
        p.waits(s, w.secs(0.10));
        if kind {
            // ---- one too many. It is covered with a finger until the others have been taken
            let (last, at) = lying[all - 1];
            w.shapes(s, p, &COVERS, 0.20, Ease::Soft);
            p.goes(s, aim(at + Vec3::Y * 0.010, FORE, Vec3::new(-0.55, -0.30, -0.80), Vec3::new(-0.1, 0.95, -0.3)), w.secs(0.24), Ease::Soft, [0.0, 0.03, 0.0]);
            w.sees(s, p.h.t, w.user(J::Face, [0.0; 3]));
            s.smile(0, p.h.t, 0.4, Some(0.5));
            let hold = w.secs(s.dice.range(0.35, 0.8));
            // the others are in their hand; and now this one, quickly
            for (i, at) in &lying[..all - 1] { let t = p.h.t + s.dice.range(0.10, 0.3); let e = w.puts(s, *i, t, 0.16, Vec3::new(at.x, at.y, -0.415), Ease::Soft); let e = w.puts(s, *i, e, 0.10, Vec3::new(at.x * 0.7, TOP - 0.055, -0.475), Ease::Drop); w.is_there(s, w.loose[*i], e, false); s.sound(e, "arm.mill.head.coin", w.user(J::HandR, [0.0; 3]), 0.25, 1.1); }
            p.waits(s, hold);
            let to = Vec3::new(at.x + 0.01, at.y, -0.418);
            let t = p.h.t;
            p.goes(s, aim(to + Vec3::Y * 0.010, FORE, Vec3::new(-0.55, -0.30, -0.80), Vec3::new(-0.1, 0.95, -0.3)), 0.20, Ease::Soft, [0.0; 3]);
            let e = w.puts(s, last, t, 0.20, to, Ease::Soft);
            let e = w.puts(s, last, e, 0.10, Vec3::new(at.x * 0.7, TOP - 0.055, -0.475), Ease::Drop);
            w.is_there(s, w.loose[last], e, false);
            s.smile(0, p.h.t + 0.5, 0.4, Some(0.0));
            s.smile(0, p.h.t + 0.95, 0.02, None);
        } else {
            w.pushes(s, p, &lying, w.secs(if omits { 0.7 } else { 0.48 }));
        }
        w.sees(s, p.h.t, w.user(J::Face, [0.0; 3]));
    }
    // ---- shut
    if w.m.tells() { w.chatters(s, p.h.t - 0.1, 0.45); }
    let shut = w.shuts(s, p);
    w.goes_home(s, p, w.secs(0.55));
    w.naughts(s, shut + 0.15);
    s.end(p.h.t.max(shut + 0.55) + 0.1);
}

/// Not enough. Drawn apart and counted, looked at, and pushed back one by one. It keeps a finger on the last.
fn short(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let n = if j.kind > 0 { j.kind.min(4) as usize } else { s.dice.int(2, 4) as usize };
    // ---- they have been laid down, as they fell
    let mut lying: Vec<(usize, Vec3)> = (0..n).map(|i| (i, Vec3::new(0.030 + s.dice.range(-0.034, 0.034), TOP + 0.0055 + 0.005 * (i % 2) as f32, -0.335 + s.dice.range(-0.022, 0.022)))).collect();
    for (i, at) in &lying { let over = *at + Vec3::Y * 0.06; let e = from_the_hand(s, w.rig, w.loose[*i], 0.02 + 0.07 * *i as f32, 0.20, Spot::At(over), over - Vec3::from(NEST)); w.falls(s, *i, e, over, *at, 0.4); }
    w.sees(s, 0.1, Spot::At(WARE));
    w.leans(s, 0.1, w.secs(0.45), 0.035, 12.0, s.dice.clone().range(-3.0, 3.0), w.e(Ease::Soft));
    // ---- one finger draws them apart, into a row; the drum counts with it. Twice, if it cannot believe it
    let act = w.m.act(s, 0.12, 0.40 * w.k);
    p.h.t = act.t;
    w.shapes(s, p, &POINTS, act.long * 0.8, w.e(Ease::Soft));
    let f = Vec3::new(-0.38, -0.46, -0.80);
    let b = Vec3::new(-0.15, 0.88, -0.44);
    let on = |at: Vec3| aim(at + Vec3::Y * 0.010, FORE, f, b);
    let step = if s.dice.chance(0.5) { 1.0 } else { -1.0 };
    let place = |i: usize| Vec3::new(0.020 - step * 0.058 * (i as f32 - (n as f32 - 1.0) * 0.5), TOP + 0.0055, -0.298);
    p.goes(s, on(lying[0].1), act.long, if act.halts.is_some() { act.ease } else { w.e(Ease::Soft) }, [0.0, 0.05, 0.0]);
    act.house(s, &w.q, Grip { off: false }.at(w.rig));
    let small = w.drums[3];
    let total = j.much.max(0.0);
    let mut sum = 0.0;
    for i in 0..n {
        if i > 0 { p.goes(s, on(lying[i].1), w.secs(0.13), Ease::Snap, [0.0, 0.03, 0.0]); }
        let to = place(i);
        let long = w.secs(0.15);
        w.puts(s, lying[i].0, p.h.t, long, to, w.e(Ease::Snap));
        p.goes(s, on(to), long, w.e(Ease::Snap), [0.0; 3]);
        s.sound(p.h.t, "arm.mill.head.coin", Spot::At(to), 0.3, 1.0 + 0.08 * i as f32);
        lying[i].1 = to;
        sum += 1.0;
        s.go(small, Dof::RX, p.h.t - 0.05, 0.10, sum * 36.0, Ease::Hit);
        w.sees(s, p.h.t, Spot::At(to));
    }
    if s.dice.chance(0.35) || w.m.is(Mood::Cross) {
        for i in (0..n).rev() { p.goes(s, on(lying[i].1), w.secs(0.10), Ease::Snap, [0.0, 0.020, 0.0]); s.sound(p.h.t, "arm.mill.head.tick", Spot::At(lying[i].1), 0.35, 1.1); }
    }
    // ---- so much it is, and so much it ought to be: they stand beside one another
    let said = p.h.t + w.secs(0.15);
    if total > 0.0 { w.runs(s, said - 0.25, w.secs(0.5), total); }
    s.deed(said, Deed::Serve(0));
    if throat::awake(j) { s.say(said, Voice::Head, "short"); }
    if !w.m.omits() { w.sees(s, said, w.user(J::Face, [0.0; 3])); }
    w.leans(s, said, w.secs(0.4), 0.015, 2.0, 0.0, Ease::Soft);
    let look = w.secs(s.dice.range(0.35, 0.8)) * if w.m.is(Mood::Afraid) { 0.4 } else { 1.0 };
    p.waits(s, look);
    // ---- back they go; which one it finds it hardest to part with is a matter of taste
    let keep = s.dice.below(n);
    let mut order: Vec<usize> = (0..n).filter(|i| *i != keep).collect();
    if s.dice.chance(0.5) { order.reverse(); }
    order.push(keep);
    for (o, i) in order.into_iter().enumerate() {
        let (c, at) = lying[i];
        let last = o + 1 == n;
        p.goes(s, on(at), w.secs(if last { 0.24 } else { 0.14 }), if last { Ease::Stalk } else { w.e(Ease::Snap) }, [0.0, 0.03, 0.0]);
        if last {
            // a finger stays on it
            let hold = w.secs(s.dice.range(0.4, 1.3)) * if w.m.is(Mood::Afraid) { 0.3 } else { 1.0 };
            w.sees(s, p.h.t, Spot::At(at));
            for r in 0..2 { let v = s.now(w.fingers[1], Dof::RX, p.h.t); s.go(w.fingers[1], Dof::RX, p.h.t + 0.10 + hold * 0.4 * r as f32, 0.10, v - 9.0, Ease::Soft); s.go(w.fingers[1], Dof::RX, p.h.t + 0.22 + hold * 0.4 * r as f32, 0.10, v, Ease::Soft); }
            p.waits(s, hold);
            w.sees(s, p.h.t, w.user(J::Face, [0.0; 3]));
        }
        let to = Vec3::new(at.x, at.y, -0.418);
        let long = w.secs(if last { 0.34 } else { 0.17 });
        let t = p.h.t;
        p.goes(s, on(to), long, w.e(Ease::Soft), [0.0; 3]);
        let e = w.puts(s, c, t, long, to, w.e(Ease::Soft));
        let e = w.puts(s, c, e, 0.10, Vec3::new(at.x * 0.7, TOP - 0.055, -0.475), Ease::Drop);
        w.is_there(s, w.loose[c], e, false);
        s.sound(e, "arm.mill.head.coin", Spot::At(Vec3::new(at.x, TOP - 0.05, -0.47)), 0.3, 1.2 - 0.07 * o as f32);
    }
    w.leans(s, p.h.t, w.secs(0.4), 0.0, 0.0, 0.0, Ease::Soft);
    if w.m.tells() { w.clings(s, p, 0.3); }
    w.goes_home(s, p, w.secs(0.5));
    w.naughts(s, p.h.t - 0.30);
    s.end(p.h.t + 0.1);
}

/// Not to them, or not at this hour: the hand lies flat over it, and draws it back a hand's breadth. `kind` 1: the shop is shut, and the hand is under its strap; only a finger says so.
fn refuse(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let said;
    if j.kind == 1 {
        w.holds(s, &FLAT);
        let f = w.fingers[0];
        let t = w.m.waits + 0.15;
        s.go(f, Dof::RX, t, 0.22, 44.0, Ease::Stalk);
        s.go(w.fingers[1], Dof::RX, t, 0.22, 24.0, Ease::Soft);
        said = t + 0.55;
        let mut u = t + 0.40;
        for i in 0..s.dice.int(2, 4) { u = s.go(f, Dof::RZ, u, 0.13, if i & 1 == 0 { 15.0 } else { -15.0 }, Ease::Soft); }
        s.go(f, Dof::RZ, u, 0.12, -4.0, Ease::Soft);
        s.go(f, Dof::RX, u + 0.25, 0.10, 12.0, Ease::Hit);
        s.go(w.fingers[1], Dof::RX, u + 0.25, 0.10, 20.0, Ease::Soft);
        s.sound(u + 0.35, "arm.mill.head.knuckle", Spot::On(f, Vec3::ZERO), 0.4, 1.3);
        w.sees(s, 0.1, w.user(J::Face, [0.0; 3]));
        s.deed(said, Deed::Serve(0));
        if throat::awake(j) { s.say(said, Voice::Head, "refuse"); }
        let away = s.dice.sign() * 14.0;
        s.go(w.q.seat, Dof::RY, said, 0.5, away, Ease::Soft);
        s.go(w.q.seat, Dof::RY, u + 0.9, 0.7, 0.0, Ease::Soft);
        s.end(u + 1.7);
        return;
    }
    // ---- it is over it before one has let go, or it takes its time, and one sees it coming
    let slow = s.dice.chance(0.5) && !w.m.is(Mood::Cross);
    w.sees(s, 0.0, Spot::At(WARE));
    let act = w.m.act(s, 0.02, if slow { 0.80 } else { 0.28 } * w.k);
    p.h.t = act.t;
    let f = Vec3::new(-0.62, -0.05, -0.78);
    w.shapes(s, p, &FLAT, act.long * 0.9, Ease::Soft);
    p.goes(s, aim(WARE + Vec3::new(0.0, 0.004, -0.030), PALM, f, Vec3::Y), act.long, if act.halts.is_some() { act.ease } else if slow { Ease::Stalk } else { w.e(Ease::Hit) }, [0.0, if slow { 0.10 } else { 0.05 }, 0.0]);
    act.house(s, &w.q, Grip { off: false }.at(w.rig));
    s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(WARE), if slow { 0.35 } else { 0.75 } * w.m.hard, 0.75);
    if !slow { s.cue(p.h.t, What::Jolt(0.02)); }
    said = p.h.t + w.secs(0.35);
    s.deed(said, Deed::Serve(0));
    if throat::awake(j) { s.say(said, Voice::Head, "refuse"); }
    // ---- drawn back
    p.waits(s, w.secs(s.dice.clone().range(0.10, 0.45)));
    let back = w.secs(s.dice.range(0.35, 0.7));
    p.goes(s, aim(WARE + Vec3::new(0.012, 0.004, 0.080), PALM, f, Vec3::Y), back, if slow { Ease::Oil } else { w.e(Ease::Soft) }, [0.0; 3]);
    s.sound(p.h.t - back, "arm.mill.head.leaf", Spot::At(WARE), 0.25, 0.7);
    // she looks at them all the while, or she looks away
    if s.dice.chance(0.5) && !w.m.is(Mood::Cross) || w.m.is(Mood::Afraid) {
        let side = s.dice.sign();
        w.sees(s, said - 0.1, Spot::On(w.q.seat, Vec3::new(side * 1.5, 0.05, -1.4)));
        s.go(w.q.seat, Dof::RY, said - 0.1, w.secs(0.5), -side * 17.0, Ease::Soft);
    } else {
        w.sees(s, said - 0.1, w.user(J::Face, [0.0; 3]));
        w.leans(s, said - 0.1, w.secs(0.4), 0.02, -5.0, 0.0, w.e(Ease::Soft));
    }
    // ---- and one finger stands up
    if s.dice.chance(0.55) {
        let (a, b) = (w.fingers[0], w.fingers[1]);
        let t = p.h.t;
        s.go(a, Dof::RX, t, 0.18, 52.0, w.e(Ease::Snap));
        s.go(b, Dof::RX, t, 0.18, 24.0, Ease::Soft);
        let mut u = t + 0.24;
        for i in 0..s.dice.int(2, 4) { u = s.go(a, Dof::RZ, u, 0.12, if i & 1 == 0 { 14.0 } else { -16.0 }, Ease::Soft); }
        s.go(a, Dof::RZ, u, 0.10, -4.0, Ease::Soft);
        s.go(a, Dof::RX, u + 0.15, 0.09, 12.0, Ease::Hit);
        s.go(b, Dof::RX, u + 0.15, 0.09, 20.0, Ease::Soft);
        s.sound(u + 0.24, "arm.mill.head.knuckle", Spot::On(a, Vec3::ZERO), 0.45, 1.35);
        p.h.t = u + 0.30;
    } else { let t = w.secs(s.dice.range(0.4, 0.9)); p.waits(s, t); }
    if w.m.tells() { w.clings(s, p, 0.3); }
    s.go(w.q.seat, Dof::RY, p.h.t, w.secs(0.6), 0.0, Ease::Soft);
    w.leans(s, p.h.t, w.secs(0.6), 0.0, 0.0, 0.0, Ease::Soft);
    w.goes_home(s, p, w.secs(0.55));
    s.end(p.h.t + 0.1);
}

/// Somebody has taken something. It comes down like a trap; the figures ring; and then one finger goes after them, to the door (`at`), and stays there when they have gone.
fn thief(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let holds = s.dice.chance(0.45);
    let theirs = w.user(J::HandR, [0.0; 3]);
    let to = if j.at.length() > 0.5 { j.at } else { Vec3::new(0.4, 1.0, -4.0) };
    // ---- .3 s: no more than that
    s.leaves(w.arm, 0.07);
    w.shapes(s, p, &TRAP, 0.12, Ease::Out);
    s.go(w.fingers[0], Dof::RX, 0.0, 0.05, 30.0, Ease::Out);
    let f = Vec3::new(-0.45, -0.42, -0.80);
    let b = Vec3::new(-0.10, 0.88, -0.46);
    let at = WARE + Vec3::new(s.dice.range(-0.05, 0.06), 0.03, s.dice.range(-0.05, 0.0));
    let hit = s.dice.range(0.22, 0.30);
    if holds {
        p.goes_to(s, theirs, aim(HELD_OUT + Vec3::Y * 0.02, PINCH, f, b), hit, Ease::Hit, [0.0, 0.18, 0.0]);
        w.shapes(s, p, &PINCHES, 0.07, Ease::Hit);
        s.deed(p.h.t, Deed::Serve(1));
    } else {
        p.goes(s, aim(at, Vec3::new(0.0, -0.17, 0.11), f, b), hit, Ease::Hit, [0.0, 0.18, 0.0]);
        s.cue(p.h.t, What::Jolt(0.08));
        // what stands on it jumps
        let d = w.rig.bone("dish");
        let e = s.go(d, Dof::Y, p.h.t, 0.05, 0.016, Ease::Out);
        s.go(d, Dof::Y, e, 0.06, 0.0, Ease::Drop);
    }
    let t = p.h.t;
    s.deed(t, Deed::Serve(0));
    s.sound(t, "arm.mill.head.knuckle", Spot::At(at), 1.0, 0.62);
    if throat::awake(j) { s.say(t + 0.1, Voice::Head, "thief"); }
    w.sees(s, 0.0, theirs);
    w.leans(s, 0.02, 0.22, 0.055, 8.0, 0.0, Ease::Snap);
    for e in 0..2 { s.lid(0, e, 0.0, 0.05, Some(1.2)); s.lid(0, e, t + 1.6, 0.4, Some(1.0)); s.lid(0, e, t + 2.1, 0.02, None); }
    // ---- the drums ring: all of them, round and round, two times to five
    let rings = s.dice.int(2, 5);
    for r in 0..rings {
        let t = t + 0.02 + 0.21 * r as f32;
        for (i, d) in w.drums.into_iter().enumerate() {
            let dir = if (i + r as usize) & 1 == 0 { 1.0 } else { -1.0 };
            s.go(d, Dof::RX, t + 0.012 * i as f32, 0.17, dir * 360.0 * if r & 1 == 0 { 1.0 } else { 0.0 }, Ease::Hit);
        }
        s.sound(t + 0.15, "arm.mill.head.drum", Spot::On(w.drums[2], Vec3::ZERO), 0.7, 1.5);
    }
    let still = t + 0.02 + 0.21 * rings as f32 + 0.1;
    for d in w.drums { let v = (s.now(d, Dof::RX, still) / 360.0).round() * 360.0; s.go(d, Dof::RX, still, 0.001, v, Ease::Line); s.go(d, Dof::RX, still + 0.02, 0.001, 0.0, Ease::Line); }
    // ---- it has hold of them, for as long as it can
    if holds {
        let hold = 0.8;
        s.shake(&p.h, hold, 0.010, 9.0);
        p.waits(s, hold);
        w.shapes(s, p, &TRAP, 0.05, Ease::Out);
        p.goes(s, aim(HELD_OUT + Vec3::new(0.02, -0.02, 0.10), PINCH, f, b), 0.12, Ease::Out, [0.0, 0.02, 0.0]);
        w.shapes(s, p, &FIST, 0.08, Ease::Hit);
        p.waits(s, 0.12);
    } else { let r = s.dice.range(0.20, 0.45); p.waits(s, r); }
    // ---- one finger goes after them; and stays
    let hand = Vec3::new(0.17, 1.20, -0.36);
    let way = (to - hand).normalize_or(Vec3::NEG_Z);
    let way = Vec3::new(way.x, way.y.clamp(-0.35, 0.18), way.z);
    w.sees(s, p.h.t, Spot::At(to + Vec3::Y * 0.3));
    let turn = (-way.x).atan2(-way.z).to_degrees().clamp(-32.0, 32.0);
    w.leans(s, p.h.t, 0.30, 0.040, -3.0, turn, Ease::Snap);
    w.shapes(s, p, &POINTS, 0.16, Ease::Snap);
    let a = aim(hand + way * 0.20, FORE, way, Vec3::Y);
    p.goes(s, a, w.secs(0.34), if w.m.is(Mood::Afraid) { Ease::Snap } else { Ease::Snap }, [0.0, 0.08, 0.05]);
    s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(hand), 0.25, 1.4);
    if w.m.tremor > 0.0 { s.shake(&p.h, 2.0, w.m.tremor, 9.0); }
    // (it jabs, if it is angry)
    let jabs = if w.m.is(Mood::Cross) { 3 } else { s.dice.int(0, 2) };
    for _ in 0..jabs { p.goes(s, Aim { tip: a.tip - way * 0.045, ..a }, 0.10, Ease::Out, [0.0; 3]); p.goes(s, a, 0.08, Ease::Hit, [0.0; 3]); }
    let long = s.dice.range(0.9, 2.2) * if w.m.omits() { 1.6 } else { 1.0 };
    p.waits(s, long);
    // they are gone. It is still pointing; then it notices
    let droop = Aim { tip: a.tip + Vec3::new(0.0, -0.10, 0.05), ..aim(hand + Vec3::Y * -0.06 + way * 0.2, FORE, Vec3::new(way.x, way.y - 0.6, way.z), Vec3::Y) };
    p.goes(s, droop, 0.55, Ease::Soft, [0.0; 3]);
    w.sees(s, p.h.t - 0.2, Spot::At(WARE));
    w.leans(s, p.h.t - 0.3, 0.7, 0.0, 0.0, 0.0, Ease::Soft);
    if w.m.tells() { w.clings(s, p, 0.3); }
    w.goes_home(s, p, w.secs(0.55));
    s.end(p.h.t + 0.1);
}

/// The evening: the drawer is out and held out, and her head with it. It counts into piles, sweeps them in, and what stands on the drums is right, or it is not (`much`: how much too little).
fn count(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let end = s.dice.range(7.4, 9.4);
    let open = w.opens(s, 0.15, 1.0);
    // the keeper holds it: her head stays thrown back, as far as the rods want it
    s.go(w.q.seat, Dof::RX, open + 0.1, 0.35, 6.5, Ease::Soft);
    s.go(w.q.seat, Dof::Z, open + 0.1, 0.35, 0.014, Ease::Soft);
    w.sees(s, open + 0.1, Spot::On(w.q.seat, Vec3::new(0.05, 0.05, -0.9)));
    // and now and then it is jerked, to hurry her
    let mut u = open + s.dice.range(1.2, 2.2);
    let mut jerks = 0;
    while u < end - 2.0 && jerks < 4 {
        s.go(w.drawer, Dof::Z, u, 0.07, -0.29, Ease::Out);
        s.go(w.drawer, Dof::Z, u + 0.08, 0.09, -0.345, Ease::Hit);
        s.go(w.q.seat, Dof::RX, u + 0.02, 0.07, 1.0, Ease::Out);
        s.go(w.q.seat, Dof::RX, u + 0.12, 0.10, 9.0, Ease::Hit);
        s.go(w.q.seat, Dof::RX, u + 0.30, 0.4, 6.5, Ease::Soft);
        s.sound(u + 0.15, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.6, 1.1);
        s.cue(u + 0.16, What::Hurt(0.05));
        jerks += 1;
        u += s.dice.range(1.4, 3.6);
    }
    // ---- a dip, a pile of five, a sweep; again; each quicker than the last, unless one falls
    p.h.t = open + 0.1;
    let slips = if s.dice.chance(0.45) { s.dice.below(2) } else { 9 };
    let base = Vec3::new(0.045, TOP + 0.0055, -0.325);
    let mut quick = 1.0;
    let mut said = 0.0;
    let mut pile = 0;
    while p.h.t < end - 1.9 && pile < 4 {
        let well = Vec3::new([0.163f32, 0.275, 0.387][pile % 3], 0.795, -0.545);
        p.goes(s, aim(well, PINCH, Vec3::new(-0.10, -0.90, -0.42), Vec3::new(0.0, 0.42, -0.90)), w.secs(0.34 * quick), w.e(Ease::Soft), [0.0, 0.04, 0.0]);
        w.shapes(s, p, &PINCHES, 0.09, Ease::Hit);
        s.sound(p.h.t + 0.04, "arm.mill.head.coin", Spot::At(well), 0.35, 0.95);
        p.waits(s, 0.09);
        w.is_there(s, w.coin, p.h.t, true);
        let mut lying = vec![];
        for i in 0..5 {
            let at = base + Vec3::Y * 0.0088 * i as f32;
            let up = at + Vec3::Y * 0.024;
            let a = aim(up, PINCH, Vec3::new(-0.30, -0.78, -0.55), Vec3::new(-0.10, 0.52, -0.85));
            p.goes(s, a, w.secs(if i == 0 { 0.32 } else { 0.105 } * quick), if i == 0 { w.e(Ease::Soft) } else { Ease::Snap }, [0.0, if i == 0 { 0.07 } else { 0.010 }, 0.0]);
            let b = w.fingers[7];
            s.go(b, Dof::RX, p.h.t - 0.02, 0.04, PINCHES[12] + 16.0, Ease::Out);
            s.go(b, Dof::RX, p.h.t + 0.03, 0.04, PINCHES[12], Ease::Hit);
            w.falls(s, i, p.h.t, up, at, 0.30);
            s.go(w.drums[3], Dof::RX, p.h.t, 0.07, ((pile * 5 + i + 1) as f32) * 36.0, Ease::Hit);
            lying.push((i, at));
            p.waits(s, 0.02);
        }
        w.is_there(s, w.coin, p.h.t, false);
        if pile == slips {
            // the uppermost slides off, runs away on its edge, and is caught under a finger just before the edge
            let (i, at) = lying.pop().expect("there are five");
            let b = w.loose[i];
            let to = Vec3::new(-0.115, TOP + 0.026, -0.405);
            let t = p.h.t + 0.03;
            s.go(b, Dof::RX, t, 0.10, 90.0, Ease::Soft);
            w.puts(s, i, t, 0.10, Vec3::new(at.x - 0.02, TOP + 0.026, at.z), Ease::Soft);
            w.puts(s, i, t + 0.10, 0.62, to, Ease::Out);
            s.hum(t + 0.1, 0.6, "arm.on.mill.head.paper", Spot::On(b, Vec3::ZERO), 0.25, 1.6);
            w.sees(s, t + 0.15, Spot::On(b, Vec3::ZERO));
            w.shapes(s, p, &COVERS, 0.16, Ease::Snap);
            p.waits(s, 0.22);
            let flat = Vec3::new(to.x, TOP + 0.0055, to.z);
            p.goes(s, aim(flat + Vec3::Y * 0.010, FORE, Vec3::new(-0.80, -0.30, -0.52), Vec3::new(-0.1, 0.95, -0.3)), 0.38, Ease::Snap, [0.0, 0.05, 0.0]);
            s.go(b, Dof::RX, p.h.t - 0.04, 0.06, 0.0, Ease::Hit);
            w.puts(s, i, p.h.t - 0.04, 0.06, flat, Ease::Hit);
            s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(flat), 0.4, 1.2);
            let hold = s.dice.range(0.3, 0.7);
            p.waits(s, hold);
            w.sees(s, p.h.t, Spot::On(w.q.seat, Vec3::new(0.05, 0.05, -0.9)));
            let t = p.h.t;
            p.goes(s, aim(base + Vec3::new(-0.05, 0.006, 0.0), FORE, Vec3::new(-0.80, -0.30, -0.52), Vec3::new(-0.1, 0.95, -0.3)), 0.26, Ease::Soft, [0.0; 3]);
            let back = base + Vec3::new(-0.05, 0.0, 0.0);
            w.puts(s, i, t, 0.26, back, Ease::Soft);
            lying.push((i, back));
        }
        // ---- swept over the edge, into the drawer
        let secs = w.secs(0.42 * quick);
        w.pushes(s, p, &lying, secs);
        said = p.h.t;
        quick *= 0.88;
        pile += 1;
    }
    // ---- and it is right; or it is not, and then nobody moves for a while
    let short = j.much > 0.0 && s.dice.chance(0.99);
    let t = said.max(p.h.t) + 0.1;
    s.deed(t, Deed::Serve(0));
    if short {
        s.go(w.drums[4], Dof::RX, t, 0.5, -36.0 * (j.much.min(9.0)).max(1.0).round(), Ease::Notch(4));
        w.shapes(s, p, &FLAT, 0.3, Ease::Soft);
        let a = aim(Vec3::new(0.16, TOP + 0.003, -0.26), PALM, Vec3::new(-0.5, 0.0, -0.86), Vec3::Y);
        p.goes(s, a, 0.35, Ease::Soft, [0.0, 0.03, 0.0]);
        for e in 0..2 { s.lid(0, e, t + 0.3, 0.02, Some(1.0)); s.lid(0, e, t + 0.35, 0.35, Some(0.0)); s.lid(0, e, t + 1.6, 0.3, Some(1.0)); s.lid(0, e, t + 1.95, 0.02, None); }
        // what comes of it is another jerk
        s.go(w.drawer, Dof::Z, t + 0.9, 0.07, -0.25, Ease::Out);
        s.go(w.drawer, Dof::Z, t + 1.0, 0.10, -0.35, Ease::Hit);
        s.go(w.q.seat, Dof::RX, t + 0.93, 0.07, -2.0, Ease::Out);
        s.go(w.q.seat, Dof::RX, t + 1.05, 0.10, 11.0, Ease::Hit);
        s.sound(t + 1.08, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.8, 0.9);
        s.cue(t + 1.08, What::Hurt(0.10));
        p.waits(s, 0.9);
        if throat::awake(j) { s.say(t + 0.2, Voice::Head, "wrong"); }
    } else if throat::awake(j) { s.say(t, Voice::Head, "right"); }
    // the keeper lets go of it: it is she who draws it in
    let t = p.h.t.max(t + 0.2);
    let e = s.go(w.drawer, Dof::Z, t, 0.45, 0.0, Ease::Hit);
    s.go(w.q.seat, Dof::RX, t, 0.45, -7.0, Ease::Soft);
    s.go(w.q.seat, Dof::RX, t + 0.5, 0.6, 0.0, Ease::Soft);
    s.go(w.q.seat, Dof::Z, t, 0.6, 0.0, Ease::Soft);
    s.sound(e, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.8, 0.8);
    w.goes_home(s, p, w.secs(0.7));
    w.naughts(s, e + 0.1);
    s.end(p.h.t.max(e + 0.7));
}

/// There is nobody in it. The drawer comes out, and goes in again; the rods clack; a coin rolls.
fn empty(s: &mut Score, w: &Work) {
    let far = s.dice.range(0.35, 1.0);
    for b in w.loose { s.mine(b); s.set(b, Dof::Size, -1.0); }
    let t = s.dice.range(0.08, 0.3);
    let e = s.go(w.drawer, Dof::Z, t, 0.16, -0.34 * far, Ease::Snap);
    s.sound(t, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.7, 1.0);
    for (i, r) in ["tip.rod0.rod", "tip.rod1.rod"].into_iter().enumerate() { s.sound(e + 0.05 * i as f32, "arm.mill.head.port", Spot::On(w.rig.bone(r), Vec3::ZERO), 0.4, 0.9 + 0.1 * i as f32); }
    s.go(w.q.seat, Dof::RX, t + 0.03, 0.08, 7.0 * far, Ease::Out);
    s.go(w.q.seat, Dof::RX, t + 0.15, 0.4, 0.0, Ease::Soft);
    s.deed(e + 0.1, Deed::Serve(0));
    // ---- the figures begin, and there is nobody to tell them how far
    let d = w.drums[s.dice.below(5)];
    let v = s.dice.range(40.0, 160.0);
    s.go(d, Dof::RX, e, 0.5, v, Ease::Notch(4));
    s.go(d, Dof::RX, e + 0.75, 0.25, 0.0, Ease::Hit);
    if s.dice.chance(0.5) {
        let from = Vec3::new(-0.02, TOP + 0.026, -0.30);
        w.lies(s, 1, t + 0.1, from);
        s.set(w.loose[1], Dof::RZ, 90.0);
        let u = w.puts(s, 1, t + 0.11, 0.55, Vec3::new(0.05, TOP + 0.026, -0.385), Ease::Line);
        s.go(w.loose[1], Dof::RX, t + 0.11, 0.55, 420.0, Ease::Line);
        let u = w.puts(s, 1, u, 0.14, Vec3::new(0.10, 0.78, -0.48), Ease::Drop);
        w.is_there(s, w.loose[1], u, false);
        s.sound(u, "arm.mill.head.coin", Spot::at([0.15, 0.78, -0.5]), 0.4, 0.9);
    }
    let hang = s.dice.range(0.35, 0.9);
    let t = e + hang;
    if s.dice.chance(0.35) { s.go(w.drawer, Dof::Z, t, 0.3, -0.34 * far * 0.5, Ease::Notch(2)); s.go(w.drawer, Dof::Z, t + 0.45, 0.2, 0.0, Ease::Hit); s.sound(t + 0.62, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.6, 0.85); s.end(t + 0.8); }
    else { let e = s.go(w.drawer, Dof::Z, t, 0.34, 0.0, Ease::Hit); s.sound(e - 0.05, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.6, 0.85); s.end(e + 0.25); }
}

/// What comes to whoever is in it, where what is said is not a matter of what is so.
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "price", temper: Temper::Any, text: "That much. I only say what stands on the drums." },
    Line { who: Voice::Head, about: "price", temper: Temper::Any, text: "It was less yesterday. Everything was." },
    Line { who: Voice::Head, about: "price", temper: Temper::Fond, text: "It's a good one. You will be glad of it." },
    Line { who: Voice::Head, about: "price", temper: Temper::Talks, text: "I have turned over four hundred of these. This one has a chip in it." },
    Line { who: Voice::Head, about: "price", temper: Temper::Pleads, text: "Please take it. They count what is left on the counter." },
    Line { who: Voice::Head, about: "price", temper: Temper::Fights, text: "That is what it costs. You needn't look at me. I never had one." },
    Line { who: Voice::Head, about: "price", temper: Temper::Numb, text: "As it stands." },
    Line { who: Voice::Head, about: "naught", temper: Temper::Any, text: "There is nothing in it." },
    Line { who: Voice::Head, about: "naught", temper: Temper::Any, text: "You have to put something down first." },
    Line { who: Voice::Head, about: "naught", temper: Temper::Fond, text: "It's all right. People do that. I like to have it open." },
    Line { who: Voice::Head, about: "naught", temper: Temper::Talks, text: "An empty hand. I know what that is. I have only the one, and it is never empty for long." },
    Line { who: Voice::Head, about: "naught", temper: Temper::Pleads, text: "Is it for me? No. No, of course." },
    Line { who: Voice::Head, about: "naught", temper: Temper::Fights, text: "I can see that it's empty. I can see that from here." },
    Line { who: Voice::Head, about: "naught", temper: Temper::Numb, text: "Nothing." },
    Line { who: Voice::Head, about: "short", temper: Temper::Any, text: "It is not enough. I have counted it twice." },
    Line { who: Voice::Head, about: "short", temper: Temper::Any, text: "There is one wanting. I'm sorry. It won't open for less." },
    Line { who: Voice::Head, about: "short", temper: Temper::Fond, text: "Put it away again, quickly. I haven't seen it." },
    Line { who: Voice::Head, about: "short", temper: Temper::Talks, text: "I would say that it was enough. The drums would not." },
    Line { who: Voice::Head, about: "short", temper: Temper::Pleads, text: "Haven't you got one more? Look in the other pocket. Please look." },
    Line { who: Voice::Head, about: "short", temper: Temper::Fights, text: "Don't try it. It goes through me, not through you." },
    Line { who: Voice::Head, about: "short", temper: Temper::Numb, text: "Short." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Any, text: "I may not. I have been told so." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Any, text: "Not to you. It isn't I who says it." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Fond, text: "I would give it to you. You do know that." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Talks, text: "If I let go of it, it opens, and you know where that goes." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Pleads, text: "Please don't pull. It is the only one I have." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Fights, text: "Take your hand away from mine." },
    Line { who: Voice::Head, about: "refuse", temper: Temper::Numb, text: "No." },
    Line { who: Voice::Head, about: "shut", temper: Temper::Any, text: "We are shut. I am not. We are." },
    Line { who: Voice::Head, about: "shut", temper: Temper::Any, text: "Come back when it is light. I shall be here." },
    Line { who: Voice::Head, about: "shut", temper: Temper::Fond, text: "Go home. It's late. Somebody will be waiting." },
    Line { who: Voice::Head, about: "shut", temper: Temper::Talks, text: "They strap it down at night. It goes on counting." },
    Line { who: Voice::Head, about: "shut", temper: Temper::Pleads, text: "Is it you? Is it morning?" },
    Line { who: Voice::Head, about: "shut", temper: Temper::Fights, text: "It's shut. Can't you see that it is tied down?" },
    Line { who: Voice::Head, about: "shut", temper: Temper::Numb, text: "Shut." },
    Line { who: Voice::Head, about: "thief", temper: Temper::Any, text: "Put that back!" },
    Line { who: Voice::Head, about: "thief", temper: Temper::Any, text: "That has not been paid for! I know what has been paid for!" },
    Line { who: Voice::Head, about: "thief", temper: Temper::Fond, text: "Oh, don't. Please don't. They take it out of me." },
    Line { who: Voice::Head, about: "thief", temper: Temper::Talks, text: "That one! In the coat! There, there, there!" },
    Line { who: Voice::Head, about: "thief", temper: Temper::Pleads, text: "Somebody! I can't go after them! Somebody!" },
    Line { who: Voice::Head, about: "thief", temper: Temper::Fights, text: "I'll know you! I have all day to know you!" },
    Line { who: Voice::Head, about: "thief", temper: Temper::Numb, text: "There goes one." },
    Line { who: Voice::Head, about: "right", temper: Temper::Any, text: "It is right, to the coin." },
    Line { who: Voice::Head, about: "right", temper: Temper::Any, text: "Nothing over, and nothing missing. That was today." },
    Line { who: Voice::Head, about: "right", temper: Temper::Fond, text: "It's right. I was so hoping that it would be." },
    Line { who: Voice::Head, about: "right", temper: Temper::Talks, text: "Four rolls, and seven. I could tell you who gave me every one of them." },
    Line { who: Voice::Head, about: "right", temper: Temper::Pleads, text: "It's right. You may let it in again now. Please." },
    Line { who: Voice::Head, about: "right", temper: Temper::Fights, text: "It is right. It was right yesterday. Let go of my drawer." },
    Line { who: Voice::Head, about: "right", temper: Temper::Numb, text: "Right." },
    Line { who: Voice::Head, about: "wrong", temper: Temper::Any, text: "There is one missing. I have nowhere to put one." },
    Line { who: Voice::Head, about: "wrong", temper: Temper::Any, text: "It is short. It was short when it came to me." },
    Line { who: Voice::Head, about: "wrong", temper: Temper::Fond, text: "Count it again, my dear. You are tired." },
    Line { who: Voice::Head, about: "wrong", temper: Temper::Talks, text: "It's one. It's only the one. It rolled. It must have rolled." },
    Line { who: Voice::Head, about: "wrong", temper: Temper::Pleads, text: "Count it again. Please. Before you tell them." },
    Line { who: Voice::Head, about: "wrong", temper: Temper::Fights, text: "It wasn't I. It wasn't this hand. Look at it!" },
    Line { who: Voice::Head, about: "wrong", temper: Temper::Numb, text: "Short again." },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::station::{head_bell, head_fortune, head_terminal};

    /// Nothing is moved before it begins to move, and what has been moved is back where it was when it is over: nobody sees where it begins and ends. (Only a glass stays turned to the
    /// door, and the game says so from then on.)
    #[test]
    fn a_score_leaves_everything_where_it_found_it() {
        let spec = Spec::default();
        let mut bad = vec![];
        for m in [&MAKE, &head_terminal::MAKE, &head_fortune::MAKE, &head_bell::MAKE] {
            let rig = m.bones(&spec);
            for (o, c) in m.options.iter().enumerate() {
                for seed in 0..12u64 {
                    let mind = Mind { there: c.id != "empty", on: c.id != "wake", class: (seed % 5) as u8, fear: [0.1, 0.9][(seed % 4 == 3) as usize], glad: [0.0, 0.8][(seed % 4 == 1) as usize], mute: [0.0, 0.8][(seed % 4 == 2) as usize], ..Default::default() };
                    let j = Job { option: o as u8, seed, has: 1, tall: 1.65, grade: 3, awake: mind.on, much: 1.0 + (seed % 8) as f32, at: Vec3::new(0.5, 1.5, -1.0), mind, ..Default::default() };
                    let s = (m.score)(&rig, &spec, &j);
                    for t in [0.0, s.long] {
                        let mut p = rig.still();
                        s.pose(&mut p, t);
                        for (i, b) in rig.bones.iter().enumerate() {
                            if t > 0.0 && c.id == "witness" && matches!(b.name.as_str(), "table" | "pinion") { continue }
                            let (d, a, g) = (p.slide[i].length(), p.turn[i].angle_between(Quat::IDENTITY).to_degrees(), (p.grow[i] - Vec3::ONE).length());
                            if d > 0.004 || a > 1.5 || g > 0.03 { bad.push(format!("{}, {}, {seed}, at {t:.1}: {} is {:.0} mm, {a:.0} degrees and {g:.2} of its size off", m.id, c.id, b.name, d * 1000.0)); }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// Whatever comes to somebody in the middle of it, there are words for it: short ones, and nobody says what it is that they are in.
    #[test]
    fn there_is_something_to_say_to_everything() {
        let spec = Spec::default();
        for (m, said) in [(&MAKE, LINES), (&head_terminal::MAKE, head_terminal::LINES), (&head_fortune::MAKE, head_fortune::LINES), (&head_bell::MAKE, head_bell::LINES)] {
            for l in said { assert!(l.text.len() < 120 && l.text.ends_with(['.', '!', '?']) && !l.text.contains("machine") && !l.text.contains("robot"), "{}", l.text); }
            let rig = m.bones(&spec);
            for o in throat::OWN..m.options.len() as u8 {
                for seed in 0..12u64 {
                    let mind = Mind { there: true, on: true, class: (seed % 5) as u8, ..Default::default() };
                    let s = (m.score)(&rig, &spec, &Job { option: o, seed, awake: true, much: seed as f32, at: Vec3::new(0.5, 1.5, -1.0), mind, kind: [0, 255][(m.id == "bell" && seed % 3 == 0) as usize], ..Default::default() });
                    for c in &s.cues { if let What::Say(Voice::Head, about) = c.what { assert!(said.iter().any(|l| l.about == about), "{}: nothing is said about {about}", m.id); } }
                }
            }
        }
    }
}
