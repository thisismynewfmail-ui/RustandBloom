//! The handshake. Two arms of bone come down out of two shoulders with no body between them, and where they meet over the table they lie heel to heel, as if somebody up there were holding a
//! bird. Behind the table stands a brass arc as on a pair of scales, with a finger for a needle: how hard a hand holds, to be read from the gallery. Wooden hands hang on hooks, by size. One of
//! them is not of wood.
//!
//! It asks somebody for their hand, and what the hand does then it goes on doing for good: a fist round an iron, two hands round a flame, a hand that takes hold of whoever takes hold of it. For
//! that it is shut joint by joint ([`Score::bends`]), pinned, and only then parted from its leads: first those that open it.
//!
//! Between the shoulders, where a head would be, is a neck with a place for one: whoever sits in it says please. Where nobody does it is a head of wood, as hatters have them, and that bows as well.
//!
//! What stands on the two little tables beside it is what it works with: whatever is a part of the machine is in one hand or in the other or where it was made, and never anywhere else. The score is
//! in `clasp_score.rs`.

use super::cradle::{self, fine};
use super::*;
use crate::dice::stir;
use crate::arm::{Make as Manner, Size, Tool};
use crate::body::J;
use crate::kit::{Id, F, P3};
use crate::paint::{Ramp, Rgba, Stuff, Weave};
use crate::rig::{Reach, Spot, Way};
use crate::score::Voice::*;
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;
use Temper::*;

pub const MAKE: Make = Make {
    id: "clasp",
    name: "the handshake",
    sort: Sort::Station,
    room: [5.6, 4.6, 5.0],
    options: &[
        Choice { id: "grip", name: "Shake hands", about: "For a grip. She takes hold as one takes somebody's hand, and goes on.", takes: takes::BODY | takes::TRUNK | takes::LIMB },
        Choice { id: "open", name: "Give me your hand", about: "For whatever is to take hold and let go. A wooden one is laid in hers until hers comes to meet it.", takes: takes::BODY | takes::TRUNK | takes::LIMB },
        Choice { id: "fold", name: "Fold your hands", about: "Both, round the collar the steering turns in. Twenty-six kilos.", takes: takes::BODY | takes::TRUNK | takes::LIMB },
        Choice { id: "blade", name: "Hold this", about: "The iron comes into the palm, and a pin through both.", takes: takes::BODY | takes::TRUNK | takes::LIMB },
        Choice { id: "pinch", name: "Hold it up to the light", about: "A needle between finger and thumb. It takes a stitch by itself.", takes: takes::BODY | takes::TRUNK | takes::LIMB },
        Choice { id: "bolt", name: "Open. Shut. Open.", about: "Three times to the word. The third time nobody has said it.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "shelter", name: "Would you mind the draught", about: "Both hands, round a candle. Then the candle is blown out.", takes: takes::BODY | takes::TRUNK | takes::LIMB },
        Choice { id: "cuff", name: "Laced over", about: "Leather over the place where it ended: nine holes and a bow.", takes: takes::BODY | takes::LIMB },
    ],
    build,
    habit,
    score: super::clasp_score::score,
    view: [1.35, 12.0, 6.0, 4.6],
};

// ------------------------------------------------------------------------------------------------ where everything is

/// The arm at the street and the one at the fire: where their shoulders are. They go out sideways, as shoulders do, and so its elbows stand away from it.
pub const STREET: P3 = [-1.02, 3.62, 0.80];
pub const FIRE: P3 = [1.02, 3.62, 0.80];
const SIZE: Size = Size { upper: 1.62, fore: 1.58, heft: 0.145 };
pub const HAND: f32 = 0.42;
/// Where the heels of its hands lie together.
pub const HEELS: P3 = [0.0, 2.62, 0.30];
/// The hub of the scales, and what comes out of it over the table: a shaft with a little anvil at its end, on which a wrist lies. The peg on that goes round, and takes the hand with it.
pub const HUB: P3 = [0.05, 0.965, 0.30];
const RIM: [f32; 2] = [1.02, 1.25];
/// So far to either side the scale goes, and so many degrees are a kilo.
pub const SWEEP: f32 = 62.0;
pub const KILO: f32 = 124.0 / 35.0;
/// The end of the neck between the shoulders, by itself.
pub const UPRIGHT: P3 = [0.0, 3.66, 0.42];
/// The little tables, the one at the street and the one at the fire: how high, and the middle of each.
pub const TRAY: [P3; 2] = [[-1.72, 1.02, -0.06], [1.72, 1.02, -0.06]];
/// The hook the first wooden hand hangs on, and the second, a left one, on the other side.
pub const HOOK: [P3; 2] = [[-1.80, 1.86, 1.42], [1.42, 1.86, 1.42]];
/// Hands come off the belt here, and what is left over goes there.
pub const BELT: P3 = [-1.6, 1.1, 1.98];
pub const REST: P3 = [1.6, 0.4, 1.98];

const WOODEN: Ramp = [0x2E2013, 0x4A3520, 0x6B4E2F, 0x8C6A42, 0xAB875A, 0xC9A87C];
const WAX: Ramp = [0x6E675A, 0x8F8876, 0xAFA891, 0xC9C3AC, 0xDED9C6, 0xEFECDF];
/// Limewood, oiled by hands.
pub const WOOD: Stuff = Stuff::new(WOODEN, Weave::Brushed).run(0.1).polish(0.35).grain(0.5).edge(0.4);

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.rust(0.06, 5.0) } else { S::BONE.rust(0.07, 6.0) };
    let brass = if black { S::STEEL.rust(0.04, 4.0) } else { S::BRASS.rust(0.05, 4.0) };
    let dark = S::BLACK_IRON.rust(0.09, 7.0).run(0.3);
    idle::build(k);
    // (the table before every arm: what a hand goes to has to be there when it is the hand's turn)
    cradle::build(k, s);
    // ---- what it stands on
    k.stand([0.0, 0.0, 0.05], [5.44, 0.020, 4.20], S::PLATE_DARK);
    k.stand([0.0, 0.0, -0.90], [2.30, 0.026, 1.66], cradle::felt(black).rust(0.0, 1.0));
    for (x, z) in [(-2.66f32, -2.0f32), (2.66, -2.0), (-2.66, 2.1), (2.66, 2.1)] { k.bolt([x, 0.024, z], [0.0, 1.0, 0.0], 0.030, S::STEEL); }
    // ---- two shoulders: a blade, a collar bone that ends in the air, and one long bone each to stand on
    k.both(|k| {
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        k.gut(&[(v(2.02, 0.02, 1.62), 0.150), (v(2.04, 0.30, 1.66), 0.088), (v(2.08, 1.10, 1.72), 0.072), (v(1.96, 2.05, 1.66), 0.070), (v(1.66, 2.95, 1.42), 0.082), (v(1.20, 3.50, 1.04), 0.120), (v(1.02, 3.62, 0.86), 0.150)], 8, bone);
        k.gut(&[(v(2.10, 0.30, 1.78), 0.016), (v(2.20, 1.15, 1.84), 0.034), (v(2.06, 2.10, 1.78), 0.030), (v(1.72, 3.00, 1.54), 0.014)], 5, S::SINEW_DARK);
        k.lathe([2.02, 0.0, 1.62], [0.0, 1.0, 0.0], &[[0.30, 0.0], [0.30, 0.05], [0.20, 0.09], [0.165, 0.16]], 10, dark);
        for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.bolt([2.02 + a.cos() * 0.25, 0.052, 1.62 + a.sin() * 0.25], [0.0, 1.0, 0.0], 0.024, S::STEEL); }
        // the blade
        k.loft(&[([1.16, 3.72, 1.10], [0.42, 0.075], 2.2), ([1.34, 3.40, 1.26], [0.52, 0.060], 2.2), ([1.46, 3.02, 1.42], [0.40, 0.050], 2.2), ([1.56, 2.62, 1.54], [0.20, 0.045], 2.2), ([1.62, 2.38, 1.60], [0.05, 0.030], 2.0)], [0.25, -0.90, 0.36], 8, bone);
        k.gut(&[(v(0.98, 3.74, 1.16), 0.020), (v(1.30, 3.66, 1.24), 0.042), (v(1.66, 3.54, 1.30), 0.018)], 6, bone);
        // the collar bone: it goes to where a breastbone would be, and there is none
        k.gut(&[(v(1.04, 3.76, 0.74), 0.068), (v(0.82, 3.88, 0.60), 0.046), (v(0.56, 3.84, 0.52), 0.044), (v(0.34, 3.76, 0.50), 0.062), (v(0.29, 3.745, 0.50), 0.052)], 7, bone);
        k.gut(&[(v(0.34, 3.71, 0.51), 0.020), (v(0.36, 3.52, 0.56), 0.013), (v(0.52, 3.30, 0.78), 0.006)], 5, S::SINEW);
    });
    k.block([2.05, 0.0, 1.65], [0.70, 3.0, 0.70]);
    k.block([-2.05, 0.0, 1.65], [0.70, 3.0, 0.70]);
    // ---- between the two collar bones, where a neck would come out, somebody has hung a lamp for the hours when nobody is there
    k.gut(&[(Vec3::new(-0.31, 3.745, 0.50), 0.030), (Vec3::new(-0.10, 3.70, 0.42), 0.020), (Vec3::new(0.12, 3.71, 0.42), 0.020), (Vec3::new(0.31, 3.745, 0.50), 0.030)], 6, S::SINEW_DARK);
    cradle::lamp(k, s, [0.02, 2.72, 0.42], 0.98, 4.6, false);
    // ---- the scales: a bone that carries them, a barrel, the arc
    let v = |x: f32, y: f32, z: f32| Vec3::new(HUB[0] + x, y, z);
    k.gut(&[(v(0.0, 0.0, 1.02), 0.20), (v(0.0, 0.16, 1.02), 0.12), (v(0.02, 0.55, 1.04), 0.085), (v(0.0, 0.95, 1.00), 0.105), (v(0.0, 1.10, 0.96), 0.13)], 8, bone);
    k.lathe([HUB[0], 0.0, 1.02], [0.0, 1.0, 0.0], &[[0.34, 0.0], [0.34, 0.04], [0.24, 0.075], [0.21, 0.13]], 10, dark);
    k.tube([HUB[0], HUB[1], 0.34], [HUB[0], HUB[1], 1.72], 0.112, 12, dark);
    for z in [0.36f32, 0.92, 1.68] { k.flange([HUB[0], HUB[1], z], [0.0, 0.0, 1.0], 0.112, 6, dark); }
    k.cube([HUB[0], 1.20, 1.86], [0.52, 0.56, 0.32], S::PLATE_DARK).panel(F::Sides, 0.05);
    k.block([0.0, 0.0, 1.25], [0.7, 1.6, 1.4]);
    scale(k, bone, brass, black);
    // ---- what the shaft carries
    k.part("wheel", [HUB[0], HUB[1], HUB[2] - 0.015], |k| {
        let ring: Vec<P3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; [a.cos() * 0.235, a.sin() * 0.235, 0.0] }).collect();
        k.pipe(&ring, 0.016, 6, S::STEEL);
        for i in 0..4 { let a = i as f32 / 4.0 * TAU + 0.4; k.beam([a.cos() * 0.09, a.sin() * 0.09, 0.0], [a.cos() * 0.225, a.sin() * 0.225, 0.0], 0.022, 0.014, dark); }
        k.lathe([0.0, 0.0, 0.03], [0.0, 0.0, -1.0], &[[0.105, 0.0], [0.105, 0.03], [0.085, 0.045]], 10, dark);
        // (a turnip-shaped handle on the one spoke, worn bright)
        k.lathe([0.4f32.cos() * 0.235, 0.4f32.sin() * 0.235, 0.0], [0.0, 0.0, -1.0], &[[0.012, 0.0], [0.024, 0.03], [0.028, 0.06], [0.014, 0.085]], 7, WOOD);
    });
    let quill = k.part("quill", HUB, |k| {
        k.tube([0.0, 0.0, -0.06], [0.0, 0.0, 1.24], 0.042, 10, S::ROD);
        k.lathe([0.0, 0.0, -0.03], [0.0, 0.0, -1.0], &[[0.046, 0.0], [0.060, 0.010], [0.060, 0.036], [0.040, 0.050]], 10, brass);
        k.gut(&[(Vec3::new(0.0, 0.0, -0.06), 0.034), (Vec3::new(0.0, 0.004, -0.105), 0.030), (Vec3::new(0.0, 0.022, -0.125), 0.026)], 7, dark);
        k.lathe([0.0, 0.006, -0.125], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.048, 0.014], [0.050, 0.026], [0.034, 0.032]], 10, S::STEEL);
        k.lathe([0.0, 0.032, -0.125], [0.0, 1.0, 0.0], &[[0.036, 0.0], [0.030, 0.006], [0.0, 0.007]], 10, S::RUBBER);
    });
    k.on(quill, |k| k.part("shoe", [0.0, 0.020, -0.125], |k| {
        // (a ring round the anvil, with teeth, and a peg on it that stands at the back of a hand)
        k.lathe([0.0, -0.010, 0.0], [0.0, 1.0, 0.0], &[[0.052, 0.0], [0.064, 0.002], [0.064, 0.014], [0.052, 0.016]], 14, brass);
        k.gut(&[(Vec3::new(-0.050, 0.0, -0.012), 0.013), (Vec3::new(-0.096, 0.004, -0.030), 0.012), (Vec3::new(-0.106, 0.030, -0.040), 0.011), (Vec3::new(-0.106, 0.092, -0.042), 0.011)], 6, brass);
        k.cube([-0.106, 0.076, -0.034], [0.046, 0.054, 0.014], S::RUBBER);
    }));
    // ---- the arms. (What they hold has to be made after them, and what they hold on to before)
    let (l, r) = (k.long_arm("l", STREET, [0.0, 0.0, 90.0], SIZE, Manner::Bone, Tool::Hand(HAND)), k.long_arm("r", FIRE, [0.0, 0.0, -90.0], SIZE, Manner::Bone, Tool::Hand(HAND)));
    for (a, x) in [(l, -1.0f32), (r, 1.0)] {
        // (as it lies at home, measured from its own shoulder)
        let foot = k.rest_of(k.arms[a].foot).inverse();
        let (tip, way) = home(x);
        k.at_home(a, foot.transform_point3(tip).into(), foot.transform_vector3(way).into());
    }
    neck(k, bone, s.house);
    rack(k, bone, black);
    trays(k, bone, brass, black);
    ends(k, brass);
    k.socket("in.1", BELT, [0.0, 0.0, -1.0]);
    k.socket("out.1", REST, [0.0, 0.0, 1.0]);
    flaps(k, black);
}
/// How a hand of its own is held while there is nobody to hold: turned up, its heel against that of the other.
pub fn home(x: f32) -> (Vec3, Vec3) {
    let way = Vec3::new(-x * 0.10, 0.90, -0.42).normalize();
    (Vec3::new(HEELS[0] + x * 0.150, HEELS[1], HEELS[2]) + way * HAND, way)
}
/// The angle of the needle for so many kilos.
pub fn needle(kilos: f32) -> f32 {
    -SWEEP + kilos * KILO
}

/// The arc, painted piece by piece so that its figures stand on it as on the face of a clock; and the needle, which is a finger.
fn scale(k: &mut Bench, bone: Stuff, brass: Stuff, black: bool) {
    let at = |deg: f32, r: f32, z: f32| { let (s, c) = deg.to_radians().sin_cos(); Vec3::new(HUB[0] + s * r, HUB[1] + c * r, HUB[2] + z) };
    const N: usize = 14;
    let one = 2.0 * SWEEP / N as f32;
    for i in 0..N {
        // (whoever looks at it from the hall has the fire on their left: it begins there)
        let (a, b) = (SWEEP - one * i as f32, SWEEP - one * (i + 1) as f32);
        let (p, q) = (at(a, (RIM[0] + RIM[1]) * 0.5, 0.022), at(b, (RIM[0] + RIM[1]) * 0.5, 0.022));
        k.beam(p.into(), q.into(), 0.030, RIM[1] - RIM[0] + 0.045, if black { S::BLACK_IRON.rust(0.05, 5.0) } else { S::PLATE_DARK });
        let kg = (i as f32 + 0.5) * 2.5;
        let full = i % 2 == 0;
        // (so that a figure is where its stroke is, a piece goes from half a stroke before it to half a stroke behind)
        fine(k, [at(a, RIM[1], 0.0), at(a, RIM[0], 0.0), at(b, RIM[0], 0.0), at(b, RIM[1], 0.0)], Vec3::NEG_Z, 52, 48, if kg > 25.0 { S::ENAMEL_RED } else { S::ENAMEL }, |t| {
            // (enamel: one has to be able to read it from the hall, and rust has only got in where a piece ends)
            let (ground, dim, ink): (Rgba, Rgba, Rgba) = if kg > 25.0 { ([140, 34, 26, 255], [122, 28, 22, 255], [236, 228, 208, 255]) } else { ([212, 202, 176, 255], [198, 187, 160, 255], [30, 24, 18, 255]) };
            for y in 0..t.h { for x in 0..t.w {
                let rim = x.min(t.w - 1 - x).min(y).min(t.h - 1 - y);
                let eats = rim < 5 && (x * 7 + y * 13 + i as i32 * 29).rem_euclid(23) * (rim + 2) < 11;
                t.put(x, y, if eats { [[74, 38, 20, 255], [106, 56, 24, 255]][((x + y) & 1) as usize] } else if (x / 3 + y / 4 + i as i32) % 5 == 0 { dim } else { ground });
            } }
            for x in 1..t.w - 1 { for y in [1, 2, t.h - 4, t.h - 3, t.h - 2] { t.put(x, y, ink); } }
            for m in 0..5 { let x = (m as f32 + 0.5) / 5.0 * t.w as f32; for y in 0..if m == 0 { 14 } else { 6 } { for d in 0..2 { t.put(x as i32 + d, t.h - 5 - y, ink); } } }
            if full { let s = (i as i32 * 5 / 2).to_string(); t.write(7, 7, &s, 4, ink); }
        });
    }
    // three ribs that hold it, out of the barrel
    for deg in [-47.0f32, 2.0, 47.0] {
        let (a, b) = (at(deg, 0.08, 0.10), at(deg, RIM[0] + 0.02, 0.045));
        let m = a.lerp(b, 0.5) + Vec3::Z * 0.055;
        k.gut(&[(a, 0.040), (a.lerp(m, 0.4), 0.026), (m, 0.021), (b, 0.028)], 6, bone);
    }
    k.part("needle", [HUB[0], HUB[1], HUB[2] - 0.055], |k| {
        let v = |y: f32, r: f32| (Vec3::new(0.0, y, 0.0), r);
        k.gut(&[v(-0.30, 0.050), v(-0.24, 0.056), v(-0.19, 0.030), v(-0.06, 0.020), v(0.10, 0.032)], 7, S::BLACK_IRON.rust(0.05, 5.0));
        k.lathe([0.0, 0.0, 0.02], [0.0, 0.0, -1.0], &[[0.066, 0.0], [0.066, 0.02], [0.040, 0.034], [0.010, 0.040]], 9, brass);
        // three joints, the last with a nail of steel
        k.gut(&[v(0.09, 0.036), v(0.14, 0.025), v(0.36, 0.019), v(0.47, 0.030)], 6, bone);
        k.gut(&[v(0.46, 0.030), v(0.52, 0.021), v(0.66, 0.016), v(0.74, 0.024)], 6, bone);
        k.gut(&[v(0.73, 0.024), v(0.78, 0.017), v(0.88, 0.013), v(0.93, 0.015)], 6, bone);
        k.gut(&[(Vec3::new(0.0, 0.90, -0.004), 0.013), (Vec3::new(0.0, 1.00, -0.008), 0.009), (Vec3::new(0.0, 1.10, -0.004), 0.002)], 5, S::BLADE);
    });
}

/// A neck out of the barrel, and at its end the place for a head; where nobody is in it there is a wooden one.
fn neck(k: &mut Bench, bone: Stuff, house: u8) {
    let a = k.arm("bow", [HUB[0], 1.42, 1.52], [0.0; 3], Size { upper: 1.42, fore: 1.36, heft: 0.185 }, Manner::Spine, Tool::Bare(0.10));
    let foot = k.rest_of(k.arms[a].foot).inverse();
    let (at, up) = (Vec3::from(UPRIGHT), Vec3::new(0.0, 0.97, -0.22).normalize());
    k.at_home(a, foot.transform_point3(at - up * 0.06).into(), foot.transform_vector3(up).into());
    let tool = k.arms[a].tool;
    k.on(tool, |k| {
        // (its tool points up: so what stands on it is upside down for it)
        let q = k.bone_r("tutor", [0.0, -0.16, 0.0], [0.0, 0.0, 180.0]);
        k.on(q, |k| {
            k.gut(&[(Vec3::new(0.0, -0.20, 0.0), 0.060), (Vec3::new(0.0, -0.15, 0.0), 0.050)], 7, bone);
            throat::made(k, 0, [0.0; 3], house, false, [false, false]);
            // a hatter's block: a brow, a nose, and that is all
            k.part("tip0.block", [0.0; 3], |k| {
                k.loft(&[([0.0, 0.004, 0.0], [0.115, 0.120], 2.2), ([0.0, 0.060, -0.004], [0.120, 0.135], 2.2), ([0.0, 0.110, -0.020], [0.190, 0.225], 2.3), ([0.0, 0.190, -0.022], [0.232, 0.270], 2.3), ([0.0, 0.270, -0.012], [0.240, 0.285], 2.3), ([0.0, 0.340, 0.0], [0.200, 0.240], 2.2), ([0.0, 0.382, 0.006], [0.100, 0.120], 2.0)], [0.0, 1.0, 0.0], 12, WOOD);
                k.gut(&[(Vec3::new(0.0, 0.262, -0.146), 0.010), (Vec3::new(0.0, 0.205, -0.166), 0.018), (Vec3::new(0.0, 0.178, -0.158), 0.013)], 6, WOOD);
                // (it was turned out of two pieces, and the glue has given)
                k.cube([0.0, 0.226, 0.0], [0.243, 0.004, 0.288], S::PLATE_DARK);
                k.lathe([0.0, 0.384, 0.006], [0.0, 1.0, 0.0], &[[0.018, 0.0], [0.018, 0.012], [0.006, 0.016]], 6, S::BRASS);
            });
        });
    });
}

/// A right hand, hanging from its wrist: its palm looks to -x, its thumb is in front. `on`: what it is made of; the joints of fingers and thumb are parts of their own, `<name>.f` and `<name>.t`.
fn hand(k: &mut Bench, name: &str, at: P3, deg: P3, size: f32, m: Stuff, shank: bool) -> Id {
    let q = k.bone_r(name, at, deg);
    k.on(q, |k| {
        let s = |p: P3| Vec3::from(p) * size;
        let r = |a: f32| a * size;
        k.loft(&[(s([0.0, 0.006, 0.0]).into(), [r(0.040), r(0.052)], 2.6), (s([0.0, -0.030, 0.0]).into(), [r(0.038), r(0.072)], 2.8), (s([0.0, -0.070, 0.0]).into(), [r(0.034), r(0.084)], 3.0), (s([0.0, -0.084, 0.0]).into(), [r(0.030), r(0.084)], 3.0)], [0.0, -1.0, 0.0], 8, m);
        let f = k.bone(&format!("{name}.f"), s([0.0, -0.080, 0.0]).into());
        k.on(f, |k| for i in 0..4 {
            let z = -0.032 + 0.0213 * i as f32;
            let l = [0.066, 0.074, 0.070, 0.056][i];
            k.gut(&[(s([0.0, 0.004, z]), r(0.0100)), (s([-0.002, -l * 0.45, z]), r(0.0098)), (s([-0.006, -l * 0.62, z]), r(0.0094)), (s([-0.012, -l, z]), r(0.0078))], 5, m);
        });
        let t = k.bone(&format!("{name}.t"), s([-0.004, -0.024, -0.036]).into());
        k.on(t, |k| { k.gut(&[(Vec3::ZERO, r(0.0125)), (s([-0.008, -0.026, -0.020]), r(0.0115)), (s([-0.016, -0.056, -0.022]), r(0.0085))], 5, m); });
        if shank {
            k.beam(s([0.0, 0.0, 0.0]).into(), [0.0, 0.165, 0.0], 0.026, 0.026, S::BRASS);
            k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[r(0.030), 0.0], [r(0.031), 0.014], [0.018, 0.022]], 8, S::BRASS);
        }
    });
    q
}
/// How a thing lies in one of its hands that has it by such a place (`at`, measured as the thing is), the hand coming from where `way` points away from; `x`: which way the thing runs there that lies
/// across its palm.
pub fn held(at: P3, way: P3, x: P3) -> Affine3A {
    crate::phrases::lies_in(HAND, at.into(), way.into(), x.into())
}
/// By a bar that lies along x, so high over the foot of the thing: from above.
pub fn bar(high: f32) -> Affine3A {
    held([0.0, high, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0])
}
/// How the first wooden hand hangs on its hook, and the second.
pub const HUNG: [P3; 2] = [[0.0, 90.0, 0.0], [0.0, -90.0, 0.0]];

/// Wooden hands on hooks, by size.
fn rack(k: &mut Bench, bone: Stuff, black: bool) {
    let y = HOOK[0][1] + 0.19;
    let hook = |k: &mut Bench, x: f32| { k.gut(&[(Vec3::new(x, y + 0.02, 1.52), 0.010), (Vec3::new(x, y - 0.02, 1.50), 0.010), (Vec3::new(x, y - 0.035, 1.44), 0.010), (Vec3::new(x, y - 0.010, 1.395), 0.006)], 5, S::STEEL); };
    k.beam([-2.62, y + 0.03, 1.53], [-1.12, y + 0.03, 1.53], 0.05, 0.05, S::BLACK_IRON.rust(0.08, 6.0));
    k.gut(&[(Vec3::new(-2.60, y + 0.03, 1.54), 0.030), (Vec3::new(-2.30, y + 0.16, 1.62), 0.028), (Vec3::new(-2.00, y - 0.1, 1.64), 0.024)], 5, bone);
    k.gut(&[(Vec3::new(-1.14, y + 0.03, 1.54), 0.030), (Vec3::new(-1.35, y + 0.20, 1.62), 0.026), (Vec3::new(-1.80, y + 0.42, 1.66), 0.024)], 5, bone);
    // (the small ones to the street; the fourth is the one that is wanted most)
    for (i, (x, size)) in [(-2.52f32, 0.92f32), (-2.30, 1.00), (-2.06, 1.08), (-1.80, 1.12), (-1.54, 1.24), (-1.22, 1.42)].into_iter().enumerate() {
        hook(k, x);
        let at = [x, HOOK[0][1], HOOK[0][2]];
        if i == 4 {
            // one of them is not of wood. It has been there for longer than the others, and nobody has asked
            let m = Stuff::new(WAX, Weave::Enamel).run(0.1).polish(0.4).grain(0.3).edge(0.3);
            let q = hand(k, "real", at, HUNG[0], 1.10, m, false);
            k.on(q, |k| {
                k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.026, 0.0], [0.028, 0.040], [0.027, 0.085], [0.021, 0.088]], 9, m);
                k.lathe([0.0, 0.083, 0.0], [0.0, 1.0, 0.0], &[[0.029, 0.0], [0.029, 0.010], [0.014, 0.014]], 9, S::BRASS);
                for (j, z) in [-0.012f32, 0.0, 0.011].into_iter().enumerate() { k.gut(&[(Vec3::new(0.004 * j as f32, 0.090, z), 0.0045), (Vec3::new(0.012, 0.130, z * 1.8), 0.0045), (Vec3::new(0.0, 0.162, z * 0.6), 0.0040)], 4, cradle::lead(j * 3)); }
                // whoever she was: a thread round one finger, so as not to forget something
                k.lathe([-0.002, -0.118, -0.0117], [0.0, 1.0, 0.0], &[[0.0125, 0.0], [0.0125, 0.005]], 6, if black { S::STEEL } else { cradle::lead(0) });
            });
        } else if i == 3 {
            hand(k, "wood.a", at, HUNG[0], size, WOOD, true);
        } else {
            hand(k, &format!("wood.{i}"), at, HUNG[0], size, WOOD.dyed([0x6B4326, 0xB08A58, 0x8A5A30, 0, 0, 0x4A3020][i], 0.35), true);
        }
    }
    // and one left one, by itself, across the way
    hook(k, HOOK[1][0]);
    k.gut(&[(Vec3::new(HOOK[1][0], y + 0.02, 1.53), 0.022), (Vec3::new(1.62, y + 0.10, 1.62), 0.024), (Vec3::new(1.90, y + 0.06, 1.66), 0.026)], 5, bone);
    k.within(Affine3A::from_translation(HOOK[1].into()) * Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.0)), |k| { left(k, "wood.b"); });
}
/// The fellow of a wooden hand: a left one, its palm to the other side.
fn left(k: &mut Bench, name: &str) -> Id {
    let q = k.bone_r(name, [0.0; 3], HUNG[1]);
    let size = 1.12;
    k.on(q, |k| {
        let s = |p: P3| Vec3::new(-p[0], p[1], p[2]) * size;
        let r = |a: f32| a * size;
        k.loft(&[(s([0.0, 0.006, 0.0]).into(), [r(0.040), r(0.052)], 2.6), (s([0.0, -0.030, 0.0]).into(), [r(0.038), r(0.072)], 2.8), (s([0.0, -0.070, 0.0]).into(), [r(0.034), r(0.084)], 3.0), (s([0.0, -0.084, 0.0]).into(), [r(0.030), r(0.084)], 3.0)], [0.0, -1.0, 0.0], 8, WOOD);
        let f = k.bone(&format!("{name}.f"), s([0.0, -0.080, 0.0]).into());
        k.on(f, |k| for i in 0..4 {
            let z = -0.032 + 0.0213 * i as f32;
            let l = [0.066, 0.074, 0.070, 0.056][i];
            k.gut(&[(s([0.0, 0.004, z]), r(0.0100)), (s([-0.002, -l * 0.45, z]), r(0.0098)), (s([-0.006, -l * 0.62, z]), r(0.0094)), (s([-0.012, -l, z]), r(0.0078))], 5, WOOD);
        });
        let t = k.bone(&format!("{name}.t"), s([-0.004, -0.024, -0.036]).into());
        k.on(t, |k| { k.gut(&[(Vec3::ZERO, r(0.0125)), (s([-0.008, -0.026, -0.020]), r(0.0115)), (s([-0.016, -0.056, -0.022]), r(0.0085))], 5, WOOD); });
        k.beam([0.0; 3], [0.0, 0.165, 0.0], 0.026, 0.026, S::BRASS);
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[r(0.030), 0.0], [r(0.031), 0.014], [0.018, 0.022]], 8, S::BRASS);
    });
    q
}

/// Where everything on the little tables stands: the foot of each thing, from the middle of its table.
pub const PLACE: &[(&str, usize, P3)] = &[
    ("pad", 1, [-0.16, 0.135, -0.25]),
    ("snips", 1, [0.07, 0.105, -0.26]),
    ("nail", 1, [0.21, 0.150, -0.26]),
    ("cuff0", 1, [-0.18, 0.054, -0.01]),
    ("cuff1", 1, [-0.18, 0.054, 0.16]),
    ("barrel", 1, [0.05, 0.022, 0.12]),
    ("spring", 1, [0.19, 0.014, 0.02]),
    ("iron", 0, [0.21, 0.022, -0.16]),
    ("candle", 0, [0.08, 0.002, 0.03]),
    ("bellows", 0, [-0.11, 0.040, -0.24]),
    ("glass", 0, [0.17, 0.0, 0.24]),
    ("leather", 0, [-0.02, 0.046, 0.26]),
    ("sewing", 0, [0.07, 0.080, -0.30]),
    ("toggle", 0, [-0.19, 0.022, 0.28]),
    ("hasp", 0, [-0.19, 0.036, -0.02]),
    ("knob", 0, [-0.07, 0.047, 0.13]),
    ("cup", 0, [-0.20, 0.047, 0.14]),
    ("solder", 0, [0.02, 0.018, -0.13]),
];
pub fn place(name: &str) -> P3 {
    let (_, i, p) = PLACE.iter().find(|p| p.0 == name).expect("it stands on one of the two");
    [TRAY[*i][0] + p[0], TRAY[*i][1] + p[1], TRAY[*i][2] + p[2]]
}

/// Two little tables on bone feet, and on them what it works with, each in its place on the cloth.
fn trays(k: &mut Bench, bone: Stuff, brass: Stuff, black: bool) {
    let cloth = cradle::felt(black);
    for (i, t) in TRAY.into_iter().enumerate() {
        let x = if i == 0 { -1.0f32 } else { 1.0 };
        let v = |dx: f32, y: f32, dz: f32| Vec3::new(t[0] + dx * x, y, t[2] + dz);
        k.gut(&[(v(0.10, 0.0, 0.12), 0.085), (v(0.10, 0.09, 0.12), 0.050), (v(0.13, 0.40, 0.14), 0.032), (v(0.06, 0.72, 0.08), 0.034), (v(0.0, 0.96, 0.0), 0.075)], 7, bone);
        for (dx, dz) in [(-0.22f32, -0.28f32), (0.22, -0.28), (0.0, 0.32)] { k.gut(&[(v(0.05, 0.80, 0.06), 0.022), (v(dx * 0.6, 0.93, dz * 0.6), 0.020), (v(dx, 0.985, dz), 0.014)], 5, bone); }
        k.cube([t[0], t[1] - 0.022, t[2]], [0.60, 0.030, 0.80], S::BLACK_IRON.rust(0.06, 5.0)).band(F::Sides, 0.0, 0.031, brass);
        k.cube([t[0], t[1] - 0.012, t[2]], [0.55, 0.026, 0.75], cloth);
    }
    k.block([TRAY[0][0], 0.0, TRAY[0][2]], [0.62, 1.2, 0.82]);
    k.block([TRAY[1][0], 0.0, TRAY[1][2]], [0.62, 1.2, 0.82]);
    let steel = S::STEEL.rust(0.03, 4.0);
    // ---- the pad: a cushion of leather on a plate, a bar to hold it by, and five pins in it. It stands on them in a block of cork
    k.cube([place("pad")[0], TRAY[1][1] + 0.045, place("pad")[2]], [0.15, 0.092, 0.13], WOOD.dyed(0x7A5A3A, 0.4));
    let pad = k.part("pad", place("pad"), |k| {
        k.loft(&[([0.0, 0.0, 0.0], [0.130, 0.110], 3.2), ([0.0, 0.016, 0.0], [0.160, 0.138], 3.0), ([0.0, 0.040, 0.0], [0.156, 0.134], 3.0), ([0.0, 0.052, 0.0], [0.124, 0.104], 3.0)], [0.0, 1.0, 0.0], 12, S::HIDE.dyed(0x7A1D18, if black { 0.0 } else { 0.55 }));
        k.cube([0.0, 0.058, 0.0], [0.13, 0.014, 0.108], steel);
        for x in [-0.052f32, 0.052] { k.tube([x, 0.060, 0.0], [x, 0.135, 0.0], 0.009, 6, brass); }
        k.tube([-0.070, 0.135, 0.0], [0.070, 0.135, 0.0], 0.0145, 8, WOOD);
    });
    k.on(pad, |k| for i in 0..5 {
        k.part(&format!("pin{i}"), [0.0, 0.0, -0.036 + 0.018 * i as f32], |k| {
            k.lathe([0.0, -0.006, 0.0], [0.0, 1.0, 0.0], &[[0.0095, 0.0], [0.0110, 0.006], [0.0095, 0.012], [0.004, 0.015]], 7, brass);
            k.cone([0.0, -0.004, 0.0], [0.0, -0.105, 0.0], 0.0042, 0.0012, 5, S::BLADE);
        });
    });
    // ---- a small jaw of bone with teeth of steel: whatever has to be parted is bitten through
    let q = k.part_r("snips", place("snips"), [0.0, 0.0, 0.0], |k| {
        k.tube([-0.060, 0.085, 0.0], [0.060, 0.085, 0.0], 0.012, 7, WOOD);
        k.gut(&[(Vec3::new(0.0, 0.085, 0.0), 0.012), (Vec3::new(0.0, 0.040, 0.012), 0.013), (Vec3::new(0.0, 0.0, 0.018), 0.016)], 6, bone);
        k.gut(&[(Vec3::new(-0.034, -0.004, 0.018), 0.010), (Vec3::new(-0.032, -0.050, 0.012), 0.010), (Vec3::new(0.0, -0.086, 0.010), 0.010), (Vec3::new(0.032, -0.050, 0.012), 0.010), (Vec3::new(0.034, -0.004, 0.018), 0.010)], 6, bone);
        for i in 0..5 { let a = (i as f32 - 2.0) * 0.45; k.cone([a.sin() * 0.030, -0.048 - a.cos() * 0.034, 0.010], [a.sin() * 0.026, -0.046 - a.cos() * 0.032, -0.012], 0.0065, 0.0020, 4, S::BLADE); }
    });
    k.on(q, |k| k.part("snips.jaw", [0.0, 0.0, 0.004], |k| {
        k.tube([-0.036, 0.0, 0.0], [0.036, 0.0, 0.0], 0.009, 6, steel);
        k.gut(&[(Vec3::new(-0.030, 0.0, -0.010), 0.008), (Vec3::new(-0.029, -0.046, -0.016), 0.008), (Vec3::new(0.0, -0.078, -0.016), 0.009), (Vec3::new(0.029, -0.046, -0.016), 0.008), (Vec3::new(0.030, 0.0, -0.010), 0.008)], 6, bone);
        for i in 0..4 { let a = (i as f32 - 1.5) * 0.45; k.cone([a.sin() * 0.027, -0.044 - a.cos() * 0.031, -0.016], [a.sin() * 0.025, -0.043 - a.cos() * 0.030, 0.004], 0.0060, 0.0020, 4, S::BLADE); }
    }));
    // ---- two brass cuffs, each of two halves on a hinge. They stand open
    for i in 0..2 {
        let half = |k: &mut Bench, from: f32| for j in 0..5 {
            let a = (from + 18.0 + 36.0 * j as f32).to_radians();
            k.cube_r([a.cos() * 0.048, 0.0, a.sin() * 0.048], [0.013, 0.056, 0.036], [0.0, -a.to_degrees(), 0.0], brass);
        };
        let n = format!("cuff{i}");
        // (they lie on their sides, the hinge on top: so they are let down over an arm that lies there)
        let q = k.part_r(&n, place(&n), [0.0, 0.0, -90.0], |k| { half(k, 0.0); k.tube([-0.052, -0.030, 0.0], [-0.052, 0.030, 0.0], 0.0075, 6, steel); k.bolt([0.0, 0.010, 0.054], [0.0, 0.0, 1.0], 0.006, steel); });
        k.on(q, |k| { let j = k.bone(&format!("{n}.jaw"), [-0.052, 0.0, 0.0]); k.on(j, |k| k.moved([0.052, 0.0, 0.0], |k| { half(k, 180.0); k.tube([0.052, -0.022, -0.004], [0.052, 0.022, -0.004], 0.0065, 6, steel); })); });
    }
    // ---- a clock spring, and the key it is wound with
    let q = k.part("spring", place("spring"), |k| {
        let line: Vec<P3> = (0..=26).map(|i| { let a = i as f32 / 26.0 * TAU * 3.0; let r = 0.012 + 0.032 * i as f32 / 26.0; [a.cos() * r, 0.0, a.sin() * r] }).collect();
        for w in line.windows(2) { k.beam(w[0], w[1], 0.0022, 0.016, S::BLADE); }
        k.tube([0.0, -0.010, 0.0], [0.0, 0.010, 0.0], 0.009, 6, brass);
    });
    k.on(q, |k| k.part("spring.key", [0.0, 0.010, 0.0], |k| {
        k.tube([0.0; 3], [0.0, 0.060, 0.0], 0.006, 6, brass);
        k.cube([0.0, 0.080, 0.0], [0.062, 0.040, 0.010], brass);
        k.tube([-0.062, 0.080, 0.0], [0.062, 0.080, 0.0], 0.008, 6, WOOD);
    }));
    // ---- one long pin with a head as large as a coin, for a fist and what is in it
    k.part("nail", place("nail"), |k| {
        k.lathe([0.0, -0.004, 0.0], [0.0, 1.0, 0.0], &[[0.026, 0.0], [0.028, 0.008], [0.016, 0.018]], 9, steel);
        k.cone([0.0, 0.0, 0.0], [0.0, -0.150, 0.0], 0.0085, 0.0025, 6, S::BLADE);
        k.tube([-0.055, 0.030, 0.0], [0.055, 0.030, 0.0], 0.0095, 6, WOOD);
        k.tube([0.0, 0.010, 0.0], [0.0, 0.030, 0.0], 0.007, 6, steel);
    });
    k.cube([place("nail")[0], TRAY[1][1] + 0.050, place("nail")[2]], [0.055, 0.10, 0.055], WOOD.dyed(0x7A5A3A, 0.4));
    // ---- the knob of a wireless, the cup of a sister, the hasp of a basket, the toggle of a bell rope: whatever a hand is to learn
    k.part("knob", place("knob"), |k| {
        k.lathe([0.0, -0.045, 0.0], [0.0, 1.0, 0.0], &[[0.050, 0.0], [0.050, 0.010], [0.016, 0.014], [0.016, 0.034], [0.034, 0.042], [0.037, 0.060], [0.030, 0.074], [0.010, 0.080]], 10, S::RUBBER.dyed(0x4A2414, 0.6));
        k.cube([0.0, 0.034, -0.020], [0.006, 0.006, 0.026], WOOD);
        k.tube([-0.050, -0.040, 0.0], [0.050, -0.040, 0.0], 0.007, 6, steel);
    });
    k.part("cup", place("cup"), |k| {
        k.vessel([0.0, -0.045, 0.0], &[[0.026, 0.0], [0.036, 0.012], [0.040, 0.050], [0.044, 0.088]], 0.005, 10, S::ENAMEL.rust(0.04, 4.0), S::ENAMEL);
        k.gut(&[(Vec3::new(0.040, 0.030, 0.0), 0.006), (Vec3::new(0.064, 0.022, 0.0), 0.006), (Vec3::new(0.062, -0.014, 0.0), 0.006), (Vec3::new(0.037, -0.020, 0.0), 0.006)], 5, S::ENAMEL);
    });
    let q = k.part("hasp", place("hasp"), |k| {
        k.cube([0.0, -0.025, 0.0], [0.050, 0.014, 0.110], S::IRON.rust(0.06, 4.0));
        k.gut(&[(Vec3::new(0.0, -0.018, -0.030), 0.007), (Vec3::new(0.0, 0.022, -0.030), 0.007), (Vec3::new(0.0, 0.022, -0.006), 0.007), (Vec3::new(0.0, -0.018, -0.006), 0.007)], 5, steel);
    });
    k.on(q, |k| k.part("hasp.leaf", [0.0, -0.012, 0.052], |k| { k.cube([0.0, 0.006, -0.050], [0.034, 0.008, 0.100], S::IRON.rust(0.04, 4.0)); k.tube([-0.022, 0.0, 0.0], [0.022, 0.0, 0.0], 0.008, 6, steel); }));
    k.part("toggle", place("toggle"), |k| {
        k.gut(&[(Vec3::new(-0.062, 0.0, 0.0), 0.010), (Vec3::new(-0.030, 0.0, 0.0), 0.015), (Vec3::new(0.030, 0.0, 0.0), 0.015), (Vec3::new(0.062, 0.0, 0.0), 0.010)], 7, WOOD);
        k.lathe([0.0, -0.008, 0.0], [0.0, 1.0, 0.0], &[[0.019, 0.0], [0.019, 0.016]], 8, brass);
        // (a hand's breadth of the rope)
        k.gut(&[(Vec3::new(0.0, 0.010, 0.0), 0.007), (Vec3::new(0.004, 0.060, 0.0), 0.008), (Vec3::new(-0.003, 0.110, 0.0), 0.007), (Vec3::new(0.002, 0.150, 0.0), 0.009)], 5, S::WEBBING.dyed(0x8A7A5A, 0.8));
    });
    // ---- what a grip is built on
    // (its muzzle is at -y, its breech where it is held; it lies there on its side)
    k.part_r("barrel", place("barrel"), [90.0, 0.0, 0.0], |k| {
        k.tube([0.0, -0.200, 0.0], [0.0, 0.080, 0.0], 0.0150, 9, steel);
        k.tube([0.0, -0.202, 0.0], [0.0, -0.188, 0.0], 0.0185, 9, steel);
        k.lathe([0.0, 0.060, 0.0], [0.0, 1.0, 0.0], &[[0.020, 0.0], [0.025, 0.010], [0.025, 0.070], [0.022, 0.078], [0.022, 0.150], [0.015, 0.160]], 9, dark());
    });
    // ---- an iron with an eye in it, for whoever has to hold something for good
    k.part_r("iron", place("iron"), [90.0, 0.0, 0.0], |k| {
        k.cube([0.0, 0.0, 0.0], [0.030, 0.200, 0.022], dark());
        k.cube([0.0, 0.112, 0.0], [0.046, 0.034, 0.036], dark());
        k.taper([0.0, 0.126, 0.0], [0.046, 0.036], [0.0, 0.190, 0.0], [0.064, 0.050], S::IRON.rust(0.05, 4.0));
        for y in [-0.034f32, 0.034] { k.bolt([0.0, y, -0.012], [0.0, 0.0, -1.0], 0.007, steel); }
    });
    // ---- a candle in a tin
    let q = k.part("candle", place("candle"), |k| {
        k.vessel([0.0; 3], &[[0.044, 0.0], [0.052, 0.012], [0.054, 0.016]], 0.004, 10, steel, steel);
        k.lathe([0.0, 0.004, 0.0], [0.0, 1.0, 0.0], &[[0.015, 0.0], [0.0145, 0.070], [0.012, 0.076], [0.004, 0.074]], 8, S::ENAMEL.rust(0.0, 1.0));
        k.gut(&[(Vec3::new(0.013, 0.070, 0.004), 0.004), (Vec3::new(0.018, 0.040, 0.005), 0.005), (Vec3::new(0.019, 0.016, 0.005), 0.007)], 5, S::ENAMEL.rust(0.0, 1.0));
        k.tube([0.0, 0.074, 0.0], [0.0, 0.086, 0.0], 0.0016, 4, S::PLATE_DARK);
        for x in [-0.050f32, 0.050] { k.beam([x * 0.7, 0.012, 0.042], [x, 0.034, 0.118], 0.010, 0.004, steel); }
        k.tube([-0.066, 0.036, 0.120], [0.066, 0.036, 0.120], 0.0075, 6, steel);
    });
    k.on(q, |k| k.part("flame", [0.0, 0.082, 0.0], |k| {
        k.gut(&[(Vec3::ZERO, 0.003), (Vec3::new(0.0, 0.012, 0.0), 0.0095), (Vec3::new(0.0, 0.028, 0.0), 0.0075), (Vec3::new(0.0, 0.052, 0.0), 0.0012)], 6, S::LAMP_AMBER.dyed(0xFFD98A, 0.6).lit(1.6));
    }));
    let q = k.part("bellows", place("bellows"), |k| {
        k.cube([0.0, -0.030, 0.0], [0.115, 0.012, 0.150], WOOD);
        k.cone([0.0, -0.022, -0.070], [0.0, -0.022, -0.150], 0.012, 0.005, 6, brass);
        for x in [-0.045f32, 0.045] { k.gut(&[(Vec3::new(x, -0.026, 0.070), 0.007), (Vec3::new(x, 0.030, 0.110), 0.007), (Vec3::new(x, 0.090, 0.090), 0.007)], 5, steel); }
        k.tube([-0.060, 0.092, 0.088], [0.060, 0.092, 0.088], 0.010, 6, WOOD);
    });
    k.on(q, |k| {
        k.part("bellows.bag", [0.0, -0.024, 0.0], |k| { k.loft(&[([0.0, 0.0, 0.0], [0.100, 0.132], 3.0), ([0.0, 0.018, 0.0], [0.116, 0.146], 3.0), ([0.0, 0.034, 0.0], [0.098, 0.130], 3.0), ([0.0, 0.052, 0.0], [0.116, 0.146], 3.0), ([0.0, 0.068, 0.0], [0.100, 0.132], 3.0)], [0.0, 1.0, 0.0], 10, S::HIDE); });
        k.part("bellows.lid", [0.0, 0.050, 0.0], |k| { k.cube([0.0; 3], [0.115, 0.012, 0.150], WOOD); });
    });
    k.part("glass", place("glass"), |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.034, 0.0], [0.036, 0.010], [0.028, 0.016]], 9, brass);
        k.vessel([0.0, 0.014, 0.0], &[[0.028, 0.0], [0.040, 0.022], [0.042, 0.048], [0.026, 0.086], [0.024, 0.100]], 0.004, 10, S::GLASS, S::GLASS);
    });
    // ---- a sleeve of leather, and nine crosses it is laced with
    let q = k.part_r("leather", place("leather"), [0.0, 0.0, -90.0], |k| {
        k.lathe([0.0, -0.045, 0.0], [0.0, 1.0, 0.0], &[[0.037, 0.0], [0.043, 0.004], [0.045, 0.050], [0.048, 0.100], [0.050, 0.108], [0.041, 0.106]], 10, S::HIDE.dyed(0x3A2114, 0.4));
        for (i, x) in [-0.013f32, 0.013].into_iter().enumerate() { for j in 0..9 { let y = -0.036 + 0.011 * j as f32; k.cube([x, y, -0.0445 - 0.0004 * j as f32], [0.0065, 0.0055, 0.006], if i == 0 && j == 4 { S::COPPER } else { brass }); } }
    });
    k.on(q, |k| {
        for j in 0..9 { let y = -0.036 + 0.011 * j as f32; k.part(&format!("lace{j}"), [0.0, y, -0.0490], |k| { k.beam([-0.014, -0.0055, 0.0], [0.014, 0.0055, 0.0], 0.0042, 0.0030, S::WEBBING.dyed(0xC8BFA8, 0.9)); k.beam([0.014, -0.0055, -0.002], [-0.014, 0.0055, -0.002], 0.0042, 0.0030, S::WEBBING.dyed(0xC8BFA8, 0.9)); }); }
        // where the two ends of the lace come out just now, and from there to a hand each
        let tie = k.bone("tie", [0.0, -0.036, -0.052]);
        for (i, a) in ["l", "r"].into_iter().enumerate() {
            let x = i as f32 * 2.0 - 1.0;
            let tool = k.arms.iter().find(|q| q.name == a).expect("it has been made").tool;
            k.strand(&format!("tie{i}"), (tie, [0.0; 3], [x * 0.3, 0.0, -1.0]), (tool, [0.0, -HAND * 1.12, -0.03], [0.0, -1.0, -0.2]), 0.42, 4, 0.0032, 4, false, [0.35, 0.8, 0.003], S::WEBBING.dyed(0xC8BFA8, 0.9));
        }
        k.part("bow", [0.0, 0.058, -0.053], |k| {
            let m = S::WEBBING.dyed(0xC8BFA8, 0.9);
            for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::ZERO, 0.004), (Vec3::new(x * 0.020, 0.012, -0.010), 0.004), (Vec3::new(x * 0.036, 0.004, -0.008), 0.004), (Vec3::new(x * 0.020, -0.006, -0.004), 0.004), (Vec3::ZERO, 0.004)], 4, m); }
            k.part("bow.ends", [0.0; 3], |k| for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::ZERO, 0.004), (Vec3::new(x * 0.014, -0.030, -0.010), 0.0035), (Vec3::new(x * 0.020, -0.070, -0.004), 0.0035)], 4, m); });
        });
    });
    // ---- a needle as long as a finger, with its thread, and an iron for solder
    k.part("sewing", place("sewing"), |k| {
        k.cone([0.0, 0.050, 0.0], [0.0, -0.070, 0.0], 0.0036, 0.0008, 5, S::BLADE.lit(1.0));
        k.lathe([0.0, 0.050, 0.0], [0.0, 1.0, 0.0], &[[0.0050, 0.0], [0.0052, 0.012], [0.0016, 0.018]], 6, S::BLADE);
        k.gut(&[(Vec3::new(0.0, 0.058, 0.0), 0.0018), (Vec3::new(0.014, 0.070, 0.010), 0.0018), (Vec3::new(0.024, 0.040, 0.024), 0.0018), (Vec3::new(0.020, -0.010, 0.030), 0.0018)], 4, cradle::lead(0));
    });
    let (needle, tool) = (k.bones.iter().rposition(|b| b.name == "sewing").expect("it has just been made") as Id, k.arms.iter().find(|a| a.name == "r").expect("it has been made").tool);
    k.strand("thread", (needle, [0.0, 0.060, 0.0], [0.0, 1.0, 0.0]), (tool, [0.0, -HAND * 1.12, -0.03], [0.0, -1.0, 0.0]), 0.46, 6, 0.0026, 4, false, [0.3, 0.7, 0.002], cradle::lead(0));
    k.part("solder", place("solder"), |k| {
        k.gut(&[(Vec3::new(0.0, 0.0, 0.090), 0.012), (Vec3::new(0.0, 0.0, 0.050), 0.015), (Vec3::new(0.0, 0.0, 0.0), 0.013)], 7, WOOD);
        k.tube([0.0, 0.0, 0.0], [0.0, 0.0, -0.080], 0.006, 6, steel);
        k.cone([0.0, 0.0, -0.076], [0.0, 0.0, -0.130], 0.014, 0.003, 6, S::COPPER);
    });
    // ---- a drop of solder, and two caps for two shoulders: they are nowhere until they are wanted
    k.part("bead", [0.0, 0.5, 1.0], |k| { k.lathe([0.0, -0.008, 0.0], [0.0, 1.0, 0.0], &[[0.004, 0.0], [0.010, 0.005], [0.008, 0.012], [0.002, 0.016]], 7, S::MOLTEN); });
    for i in 0..2 { k.part(&format!("cap{i}"), [0.1 * i as f32, 0.5, 1.0], |k| { k.lathe([0.0, -0.006, 0.0], [0.0, 1.0, 0.0], &[[0.062, 0.0], [0.066, 0.016], [0.048, 0.044], [0.018, 0.056]], 10, brass); for a in 0..4 { let a = a as f32 / 4.0 * TAU; k.bolt([a.cos() * 0.052, 0.014, a.sin() * 0.052], [0.0, 1.0, 0.0], 0.007, steel); } }); }
}
fn dark() -> Stuff {
    S::BLACK_IRON.rust(0.05, 5.0)
}

/// Where a limb is drawn apart from whoever it is on: two ends of steel, and three strands of leads from the one to the other, for either side. There is nothing of it as long as nobody is.
fn ends(k: &mut Bench, brass: Stuff) {
    for i in 0..2 {
        let end = |k: &mut Bench, n: &str| k.part(n, [0.2 * i as f32, 0.45, 1.0], |k| {
            k.lathe([0.0, -0.004, 0.0], [0.0, 1.0, 0.0], &[[0.034, 0.0], [0.040, 0.004], [0.040, 0.014], [0.028, 0.020]], 10, S::STEEL.rust(0.02, 3.0));
            for j in 0..3 { let a = j as f32 / 3.0 * TAU; k.tube([a.cos() * 0.018, 0.012, a.sin() * 0.018], [a.cos() * 0.018, 0.028, a.sin() * 0.018], 0.0065, 5, brass); }
        });
        let (a, b) = (end(k, &format!("end.a{i}")), end(k, &format!("end.b{i}")));
        for j in 0..3 {
            let t = j as f32 / 3.0 * TAU;
            let p = Vec3::new(t.cos() * 0.018, 0.026, t.sin() * 0.018);
            let m = std::array::from_fn(|q| cradle::lead(i * 4 + j * 3 + q));
            cradle::strand(k, &format!("cut{i}{j}"), (a, p, Vec3::Y), (b, p, Vec3::Y), 0.22 + 0.03 * j as f32, 2, 0.0065, m, 40 + (i * 3 + j) as u64);
        }
    }
}
/// The two flaps in the wall behind.
fn flaps(k: &mut Bench, black: bool) {
    for (n, p, w) in [("flap.in", BELT, [0.62f32, 0.44f32]), ("flap.out", REST, [0.70, 0.56])] {
        let z = p[2] + 0.06;
        for (x, y, a, b) in [(-1.0f32, 0.0f32, 0.05f32, w[1] + 0.10), (1.0, 0.0, 0.05, w[1] + 0.10), (0.0, 1.0, w[0] + 0.10, 0.05), (0.0, -1.0, w[0] + 0.10, 0.05)] { k.cube([p[0] + x * (w[0] * 0.5 + 0.025), p[1] + y * (w[1] * 0.5 + 0.025), z], [a, b, 0.10], dark()); }
        k.cube([p[0], p[1], z + 0.05], [w[0], w[1], 0.02], S::PLATE_DARK);
        let low = p[1] - w[1] * 0.5 - 0.05;
        for x in [-1.0f32, 1.0] { k.cube([p[0] + x * (w[0] * 0.5 + 0.025), low * 0.5 + 0.01, z], [0.045, low, 0.06], S::BLACK_IRON); }
        // (it hangs from its upper edge)
        k.part(n, [p[0], p[1] + w[1] * 0.5, z - 0.03], |k| {
            k.cube([0.0, -w[1] * 0.5, 0.0], [w[0] - 0.02, w[1] - 0.01, 0.016], if black { S::PLATE_DARK } else { S::ENAMEL.rust(0.12, 6.0) }).band(F::Front, 0.0, 0.05, S::RUBBER);
            k.tube([-w[0] * 0.5, 0.0, 0.0], [w[0] * 0.5, 0.0, 0.0], 0.014, 6, S::STEEL);
        });
    }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// What is there only in the middle of something, and never otherwise.
pub fn hidden(rig: &Rig) -> impl Iterator<Item = Id> + '_ {
    ["bead", "cap0", "cap1", "end.a0", "end.b0", "end.a1", "end.b1", "tie0.0", "tie0.1", "tie0.2", "tie0.3", "tie1.0", "tie1.1", "tie1.2", "tie1.3", "thread.0", "thread.1", "thread.2", "thread.3", "thread.4", "thread.5", "bow", "lace0", "lace1", "lace2", "lace3", "lace4", "lace5", "lace6", "lace7", "lace8"].into_iter().map(|b| rig.bone(b))
}

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.4, 1.2, -2.0], [1.4, 2.6, 0.4]]);
    throat::alive(rig, p, n, 0);
    cradle::habit(rig, p, n);
    let (c, sd) = (n.clock, n.seed as u64);
    let free = idle(n);
    for b in hidden(rig) { p.grow[b as usize] = Vec3::splat(GONE); }
    // ---- where nobody sits it is the block that looks
    let there = n.heads[0].there;
    p.grow[rig.bone("tip0.block") as usize] = Vec3::splat(if there { GONE } else { 1.0 });
    // ---- the needle is never quite at nought, for something always leans on it: at the top of every breath a little
    let breath = (c * 0.86).sin();
    p.turn(rig.bone("needle"), Vec3::Z, needle(0.0) + 1.4 + breath * 0.8 + stir(c * 7.0, sd ^ 3) * 0.25);
    p.turn(rig.bone("wheel"), Vec3::Z, stir(c * 0.05, sd ^ 5) * 3.0);
    p.grow[rig.bone("flame") as usize] = Vec3::splat(GONE);
    p.turn(rig.bone("snips.jaw"), Vec3::X, 16.0 + 3.0 * breath);
    for i in 0..2 { p.turn(rig.bone(&format!("cuff{i}.jaw")), Vec3::Y, 96.0); }
    p.turn(rig.bone("hasp.leaf"), Vec3::X, -38.0);
    // ---- wooden hands swing on their hooks when something heavy has fallen in the house; and the one that is not of wood shuts, and opens, as it was used to
    for (i, h) in ["wood.0", "wood.1", "wood.2", "wood.5", "real"].into_iter().enumerate() { p.turn(rig.bone(h), Vec3::X, stir(c * 0.9, sd ^ (20 + i as u64)) * 1.6); }
    let u = (c / 9.3 + sd as f32 * 0.37).fract() * 9.3;
    let shuts = |at: f32| { let d = ((u - at) / 1.1).abs(); if d < 1.0 { let x = 1.0 - d; x * x * (3.0 - 2.0 * x) } else { 0.0 } };
    // (when somebody stands before it, it stops, and is as still as the others)
    let seen = since(n.clocks.near, 0.25, 6.0);
    let hold = (shuts(1.4) * 34.0 + shuts(3.5) * 62.0 + shuts(5.9) * 20.0) * (1.0 - seen) + 6.0;
    p.turn(rig.bone("real.f"), Vec3::Z, -hold);
    p.turn(rig.bone("real.t"), Vec3::Z, -hold * 0.6);
    // ---- the two arms: they hold what is not there, and breathe
    let (l, r) = (rig.arm("l"), rig.arm("r"));
    for (a, x) in [(l, -1.0f32), (r, 1.0)] {
        let (tip, way) = home(x);
        let o = Vec3::new(x * 0.012 * breath + stir(c * 0.4, sd ^ 31) * 0.012, breath * 0.020 + stir(c * 0.31, sd ^ 32) * 0.02, stir(c * 0.35, sd ^ 33) * 0.02);
        let (at, w) = (Spot::At(tip + o), Way::Dir((way + Vec3::new(x * 0.03 * breath, 0.0, 0.0)).normalize()));
        p.reach[a] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: 0.0, open: 0.62 + 0.05 * breath, shake: Vec3::ZERO });
    }
    if free > 0.0 { idle::acts(rig, sp, p, n, MAKE.id, REHEARSAL, &|s, i| super::clasp_score::rehearses(s, rig, i)); }
    // ---- and the neck: up between the shoulders where it belongs; whoever comes near is looked at, and bowed to
    let near = since(n.clocks.near, 0.9, 1.6) * free;
    let you = n.eyes.unwrap_or(Vec3::new(0.3, 1.6, -4.4));
    let slow = Vec3::new(stir(c * 0.23, sd ^ 41) * 0.05, stir(c * 0.19, sd ^ 42) * 0.03, stir(c * 0.21, sd ^ 43) * 0.04);
    let at = Vec3::from(UPRIGHT) + slow + Vec3::new(0.0, -0.34, -0.42) * near;
    let to = Vec3::new(stir(c * 0.11, sd ^ 44) * 1.6, 1.1, -2.4).lerp(you, near);
    let (up, roll) = looks(at, to, 0.10 + 0.22 * near);
    let (s, w) = (Spot::At(at), Way::Dir(up));
    p.reach[rig.arm("bow")] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll, open: 0.0, shake: Vec3::ZERO });
}
/// So long is what it practises while nobody is there: thirty-two beats, and then something else.
pub const REHEARSAL: f32 = cradle::beats(32.0);

/// How the neck has to stand so that whoever is on it, with the end of their own at `at`, looks there: which way is up for them, and how far they are turned about that. `bows`: how far the look
/// may tip them over.
pub fn looks(at: Vec3, to: Vec3, bows: f32) -> (Vec3, f32) {
    let d = to - (at + Vec3::Y * 0.24);
    let flat = Vec3::new(d.x, 0.0, d.z);
    let yaw = (-d.x).atan2(-d.z);
    let nod = d.y.atan2(flat.length().max(0.2)).clamp(-1.0, 0.5) * bows.clamp(0.0, 1.0) + bows * 0.10 * -1.0;
    let up = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(nod) * Vec3::Y;
    (up, yaw.to_degrees())
}
/// The place of a joint of hers, for eyes.
pub fn joint(j: J) -> Spot {
    Spot::Limb(j, Vec3::ZERO)
}

// ------------------------------------------------------------------------------------------------ what is said there

const fn l(who: crate::score::Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- whoever sits between the shoulders, and says please
    l(Head, "shake hands", Any, "Shake hands, please."),
    l(Head, "shake hands", Fond, "Good {day}. Shake hands, please. One does, when one is introduced."),
    l(Head, "shake hands", Soft, "Would you shake hands, please? It is only a wooden one."),
    l(Head, "shake hands", Sour, "Your hand. Please."),
    l(Head, "shake hands, again", Any, "Shake hands, please. As you would at home."),
    l(Head, "shake hands, again", Exact, "I said: shake hands, please. There are four beats, and those were four."),
    l(Head, "shake hands, again", Soft, "Please. I should so like it to be you that does it."),
    l(Head, "shake hands, last", Any, "Shake hands, please. I shall not say it a fourth time; nobody here ever has."),
    l(Head, "shake hands, last", Soft, "Please, {name}. After this it is not I who asks."),
    l(Head, "pleased", Any, "How do you do."),
    l(Head, "pleased", Fond, "How do you do. That is a good hand, that is a hand one remembers."),
    l(Head, "pleased", Sour, "Yes, yes. How do you do."),
    l(Head, "a little more", Any, "A little firmer. Twelve would be civil."),
    l(Head, "a little more", Exact, "Nine. We need sixteen."),
    l(Head, "a little more", Fond, "Firmer. As if you were not going to see them again."),
    l(Head, "keep it so", Any, "Thank you. And now keep it so."),
    l(Head, "keep it so", Exact, "Thank you. That is how it stays."),
    l(Head, "keep it so", Soft, "There. You need not do anything more. It will do it for you."),
    l(Head, "five that open", Any, "Nine leads. Four that shut it, five that open it. You keep the four."),
    l(Head, "five that open", Exact, "The five that open it. One, please, to a beat."),
    l(Head, "a click", Any, "A click. That is all one ever hears of it."),
    l(Head, "a click", Fond, "There. It sits as if it had grown."),
    l(Head, "next", Any, "Thank you. The next one, please."),
    l(Head, "next", Sour, "That was that. Next."),
    l(Head, "next", Soft, "Mind the edge as you go out. You cannot fall, but mind it."),
    l(Head, "your hand", Any, "Give me your hand, please."),
    l(Head, "your hand", Fond, "Give me your hand, please. Palm up, as if it were raining."),
    l(Head, "your hand", Sour, "Hand. Palm up. Please."),
    l(Head, "your hand, again", Any, "Your hand, please. It will be given back to you nine times."),
    l(Head, "your hand, again", Soft, "Please. It is quite clean; I see to that."),
    l(Head, "your hand, last", Any, "Your hand, please. It is going to be there in any case."),
    l(Head, "your hand, last", Exact, "For the third time, and the last: your hand, please."),
    l(Head, "again, please", Any, "And again, please."),
    l(Head, "again, please", Fond, "And again. You need not look at it. It learns better if you do not."),
    l(Head, "again, please", Exact, "Again. That was the easy one."),
    l(Head, "no", Any, "No."),
    l(Head, "no", Soft, "No. It was not."),
    l(Head, "no", Fond, "No. But it was very nicely done."),
    l(Head, "fold", Any, "Fold your hands, please."),
    l(Head, "fold", Fond, "Fold your hands, please. As one does when one has finished."),
    l(Head, "fold", Sour, "Both hands. Round that. Please."),
    l(Head, "fold, again", Any, "Fold your hands, please. The one over the other; it does not matter which."),
    l(Head, "fold, again", Soft, "You have done it a thousand times. Please."),
    l(Head, "fold, last", Any, "Fold your hands, please. It is easier if one does it oneself."),
    l(Head, "fold, last", Exact, "A third time. Fold them, please."),
    l(Head, "beautifully", Any, "Beautifully. Eleven."),
    l(Head, "beautifully", Exact, "Eleven kilos. It wants twenty-six."),
    l(Head, "another five", Any, "Another five, please."),
    l(Head, "another five", Fond, "Another five. Think of something you would not let go of."),
    l(Head, "another five", Exact, "Another five, please. Those are for the kerbs."),
    l(Head, "it carries", Any, "It carries."),
    l(Head, "it carries", Fond, "Look at that. It would carry the two of us."),
    l(Head, "first those that move", Any, "First those that move."),
    l(Head, "first those that move", Soft, "First those that move. You will hardly notice. You were not moving them."),
    l(Head, "now those that feel", Any, "And now those that feel."),
    l(Head, "now those that feel", Fond, "And now those that feel. What was the last thing? Do tell me. I collect them."),
    l(Head, "hold this", Any, "Hold this, please."),
    l(Head, "hold this", Sour, "Hold this. The other way up. Please."),
    l(Head, "hold this, again", Any, "Would you hold this for me, please? Only for a moment."),
    l(Head, "hold this, last", Any, "Hold this, please. Somebody has to, and it says you on the zinc."),
    l(Head, "to the light", Any, "Hold it up to the light, please."),
    l(Head, "to the light", Fond, "Your eyes are younger than mine. Hold it up to the light, would you?"),
    l(Head, "to the light, again", Any, "Up to the light, please. One cannot see the eye of it down there."),
    l(Head, "to the light, last", Any, "To the light, please. I have asked twice."),
    l(Head, "it holds", Any, "It holds."),
    l(Head, "=open", Any, "Open."),
    l(Head, "=open", Soft, "Open, please."),
    l(Head, "=open", Any, "And open."),
    l(Head, "=open", Exact, "Open. All five."),
    l(Head, "=open", Fond, "Open. As if you had dropped something."),
    l(Head, "=shut", Any, "Shut."),
    l(Head, "=shut", Soft, "And shut, please."),
    l(Head, "=shut", Any, "And shut."),
    l(Head, "=shut", Exact, "Shut. Thumb last."),
    l(Head, "good", Any, "Good. And once more."),
    l(Head, "good", Fond, "Good. It is quicker than most."),
    l(Head, "the draught", Any, "There is a draught. Would you mind?"),
    l(Head, "the draught", Fond, "There is a draught from the hall. Would you mind? I have no hands."),
    l(Head, "the draught, again", Any, "It is going to go out. Would you mind, please?"),
    l(Head, "the draught, again", Soft, "Please. It is the only one there is down here."),
    l(Head, "the draught, last", Any, "It is nearly out. Please."),
    l(Head, "how kind", Any, "How kind. Nobody ever has to be told how."),
    l(Head, "how kind", Exact, "Heel to heel. They all do it like that."),
    l(Head, "four and five", Any, "Five. Left over right."),
    l(Head, "four and five", Fond, "Five. You could dance in that."),
    l(Head, "a bow", Any, "And a bow. A plain one; it is not a present yet."),
    l(Head, "a bow", Sour, "Bow."),
    l(Head, "not here", Any, "Nothing here for you. You may sit for a moment."),
    l(Head, "not here", Soft, "Not here. One stroke with nothing in it. Shut your eyes, if you like."),
    l(Head, "not here", Exact, "Nothing is wanted here. A hundred and four beats."),
    l(Head, "helped", Any, "There. It has been done for you."),
    l(Head, "helped", Sour, "Then with help."),
    l(Head, "helped", Soft, "I am sorry. I did ask."),
    l(Head, "here for you", Any, "Somebody has come to ask you themselves."),
    l(Head, "here for you", Fond, "Look who is standing there. They would like to ask you themselves."),
    l(Head, "did not come", Any, "They were going to come. We shall not wait."),
    l(Head, "did not come", Soft, "They were going to come and ask you. I am sure that something has come up."),
    // ---- whoever has signed, and stands there
    l(Owner, "asks her", Any, "Would you, {name}? For me?"),
    l(Owner, "asks her", Any, "Go on, {name}. It is only a hand."),
    l(Owner, "asks her", Any, "I said I would ask you myself. So I am asking."),
    // ---- whoever sits at the table
    l(Victim, "for you", Any, "For you. Yes."),
    l(Victim, "for you", Pleads, "If I do it, will you stay till it is over?"),
    l(Victim, "for you", Proud, "You need only have said so. You never did."),
    l(Victim, "for you", Fights, "For you. Not for that."),
    l(Victim, "for you", Numb, "Yes."),
    l(Victim, "will not", Fights, "No. No! Let it be. Let go of it!"),
    l(Victim, "will not", Any, "I would rather not."),
    l(Victim, "will not", Proud, "One shakes hands with people."),
    l(Victim, "does it", Any, "There."),
    l(Victim, "does it", Pleads, "I am doing it. Look, I am doing it. Please say that that is all."),
    l(Victim, "does it", Bargains, "And if it holds well, may I go?"),
    l(Victim, "does it", Talks, "I had an aunt who shook hands like an empty glove, and one was never.. oh. Now I have done it."),
    l(Victim, "does it", Warns, "Do not do it because it says please! It says please to everybody!"),
    l(Victim, "does it", Proud, "Since you ask properly."),
    l(Victim, "does it", Fights, "I am doing it myself. You are not doing it. Nobody is doing it to me."),
    l(Victim, "holds", Any, "It is quite a small hand. Whose is it?"),
    l(Victim, "holds", Talks, "Somebody has worn it smooth just there, where the thumb goes. How many of us have there been?"),
    l(Victim, "holds", Proud, "How do you do. We have not been introduced."),
    l(Victim, "bent", Any, "My fingers do not bend any further than that. They do not.. oh."),
    l(Victim, "bent", Pleads, "That is as far as they bend. Please. Hands do not bend further than that."),
    l(Victim, "bent", Talks, "I once carried a tray like that. All one evening."),
    l(Victim, "pinned", Any, "Oh!"),
    l(Victim, "pinned", Numb, "Yes. I heard it."),
    l(Victim, "pinned", Fights, "Take those pins out! Take them out of my hand!"),
    l(Victim, "pinned", Talks, "I counted five. One for each. That is very.. that is very thorough."),
    l(Victim, "nothing in it", Any, "There is nothing in it any more. Why does it go on?"),
    l(Victim, "nothing in it", Pleads, "It is empty. I can let go now. May I let go now?"),
    l(Victim, "nothing in it", Numb, "Empty."),
    l(Victim, "it won't open", Any, "It won't open. I am telling it to open, and it won't."),
    l(Victim, "it won't open", Bargains, "If it opens again I will sign it, whatever it is. It only has to open."),
    l(Victim, "it won't open", Fights, "Open! Open, will you! That is my hand!"),
    l(Victim, "it won't open", Numb, "It does not open. No."),
    l(Victim, "a wooden one", Any, "It is a wooden one. I thought.. it was so careful."),
    l(Victim, "a wooden one", Talks, "I used to hold my sister's hand like that, at the pictures, when it got dark."),
    l(Victim, "a wooden one", Proud, "I know that it is made of wood. So does the hand."),
    l(Victim, "by itself", Any, "I did not do that. It went by itself."),
    l(Victim, "by itself", Warns, "Watch your hands! They learn it before you do!"),
    l(Victim, "not me", Any, "That was not me."),
    l(Victim, "not me", Pleads, "That was not me. Was that me? Please say that it was me."),
    l(Victim, "nothing there", Any, "They have gone. I cannot find them. I had them just now."),
    l(Victim, "nothing there", Fights, "Where are they? What have you done with them?"),
    l(Victim, "there they are", Any, "Oh. There they are. They are such a long way off."),
    l(Victim, "there they are", Pleads, "There. Leave them on. Please leave them on, that is all I ask."),
    l(Victim, "warm", Any, "That is warm."),
    l(Victim, "warm", Talks, "A candle. That is nice and warm. I had not thought that anything would be nice."),
    l(Victim, "holding on", Any, "They are holding on. That is all I can.. they are holding on."),
    l(Victim, "holding on", Numb, "Holding on. And now nothing."),
    l(Victim, "holding on", Proud, "Tell them that they were holding on. When they ask."),
    l(Victim, "harder", Any, "That is all the grip I have."),
    l(Victim, "harder", Bargains, "Thirty. I can give you thirty, if you leave me the other one."),
    l(Victim, "harder", Pleads, "I am holding on as tight as I can. I am not letting go. Look."),
    l(Victim, "cold", Any, "It is cold."),
    l(Victim, "cold", Talks, "Cold as a pump handle. We had one in the yard. One did not touch it in January."),
    l(Victim, "threads it", Any, "There is the eye. I can see right through it."),
    l(Victim, "threads it", Talks, "I was never any good at this. One has to think of the eye as large, they say. It is not large."),
    l(Victim, "off", Any, "It is still holding it. Do you see? It is still holding it."),
    l(Victim, "it goes on", Any, "It goes on. Who is doing that?"),
    l(Victim, "it goes on", Fights, "Stop it. Make it stop doing that!"),
    l(Victim, "it goes on", Numb, "It goes on without me. Good."),
    l(Victim, "quicker than me", Any, "It is quicker than I am."),
    l(Victim, "quicker than me", Bargains, "It has learnt it. That is enough, isn't it? It has learnt it."),
    l(Victim, "nobody said it", Any, "But nobody said it."),
    l(Victim, "nobody said it", Pleads, "You did not say it. Somebody say that somebody said it."),
    l(Victim, "nobody said it", Warns, "It is doing it by itself! Yours will too! Do not let them teach it anything!"),
    l(Victim, "it is out", Any, "You have put it out. What am I holding, then?"),
    l(Victim, "it is out", Numb, "It is out."),
    l(Victim, "laced", Any, "Like a boot. It is laced like a boot."),
    l(Victim, "laced", Proud, "Not so tight. One likes to be able to breathe, even there."),
    l(Victim, "bitten", Any, "It bit the thread off. With what?"),
    // ---- whoever hangs near by, or sits at the next table
    l(Watcher, "saw that", Any, "Did you hear that? Five at once."),
    l(Watcher, "saw that", Talks, "I shall say that mine hurt. I shall say that I cannot."),
    l(Watcher, "saw that", Warns, "Put your hands behind you when you get there! Do not let it see them!"),
    l(Watcher, "saw that", Pleads, "She only shook hands. She only shook hands with it."),
    l(Watcher, "saw that", Bargains, "I have an old one at home, a spare. Would they take that?"),
    l(Watcher, "saw that", Proud, "I shall shake hands at the first word. I will not be told twice."),
    l(Watcher, "saw that", Numb, "That is where one keeps it shut."),
    // ---- whoever works there, or stands near
    l(Staff, "away with it", Any, "That one holds."),
    l(Staff, "away with it", Exact, "Sixteen kilos. It says sixteen on the sheet."),
    l(Staff, "away with it", Fond, "Isn't it a lovely hand? I always look whether they bite their nails."),
    l(Staff, "away with it", Sour, "They all think that it is going to let go."),
    l(Staff, "away with it", Soft, "I never shake hands now. Not even at home."),
    l(Staff, "away with it", Keen, "May I do the next one? I know where the pins go."),
    l(Staff, "one of them", Any, "One of those up there is not a wooden one. I have never liked to say."),
    l(Staff, "one of them", Sour, "Third hook from the end. Do not look at it, and it does not do it."),
    l(Staff, "one of them", Fond, "That one is Beatrix. She waves to me on Mondays."),
];
