//! The till. A trunk with a counter for shoulders; whoever knows what things cost stands on it by the neck, and has been given one hand back: it turns
//! things over, takes coins out of palms, rings them, counts change into a row. The drawer is fastened to her: two rods go from it up behind her ears.

use super::throat::throat;
use super::*;
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::Arm;
use crate::stuff as S;
use glam::Affine3A;

pub const MAKE: Make = Make {
    id: "till",
    name: "attended till",
    sort: Sort::Head,
    room: [1.0, 0.875, 1.5625],
    options: &[Choice { id: "price", name: "What is it worth?", about: "", takes: takes::HEAD }],
    build,
    habit,
    score,
    view: [1.0, 24.0, 12.0, 2.9],
};

/// The end of the neck: `berths::seat_at` has the same.
const NECK: P3 = [-0.169, 1.019, 0.081];
/// How high the counter is.
const TOP: f32 = 0.915;
/// Where the arm comes up out of it.
const ROOT: P3 = [0.365, TOP, 0.155];

/// What such things are made of, in which house.
#[derive(Clone, Copy)]
pub(super) struct Dress {
    pub bone: Stuff,
    pub iron: Stuff,
    pub plate: Stuff,
    /// what lies uppermost and is wiped
    pub top: Stuff,
    /// what shines
    pub trim: Stuff,
    pub gut: Stuff,
    pub lamp: Stuff,
    pub rgb: [f32; 3],
    /// mended with whatever there was
    pub poor: bool,
}
pub(super) fn dress(s: &Spec) -> Dress {
    let poor = s.variant == 1;
    if s.house == 1 {
        Dress { bone: S::BLACK_IRON.lit(1.25), iron: S::BLACK_IRON, plate: if poor { S::PLATE_RUST.lit(0.8) } else { S::PLATE_DARK }, top: S::PLATE_DARK.lit(1.15), trim: S::STEEL, gut: S::SINEW_DARK, lamp: S::LAMP_COLD, rgb: [0.62, 0.82, 1.0], poor }
    } else {
        Dress { bone: S::BONE, iron: S::BLACK_IRON, plate: if poor { S::PLATE_RUST } else { S::PLATE_DARK }, top: if poor { S::ENAMEL_GREEN.rust(0.42, 6.0) } else { S::ENAMEL_GREEN.rust(0.10, 4.0) }, trim: S::BRASS, gut: S::SINEW, lamp: S::LAMP_AMBER, rgb: [1.0, 0.62, 0.25], poor }
    }
}
/// Something that has to be read: it is painted `by` times as finely as everything else. (What is made inside is measured `by` times as large.)
pub(super) fn fine<R>(k: &mut Bench, by: f32, f: impl FnOnce(&mut Bench) -> R) -> R {
    k.within(Affine3A::from_scale(Vec3::splat(1.0 / by)), f)
}
/// Figures, three squares by five.
pub(super) const FIGURE: [[u8; 5]; 10] = [[7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [6, 1, 2, 4, 7], [6, 1, 2, 1, 6], [5, 5, 7, 1, 1], [7, 4, 6, 1, 6], [3, 4, 7, 5, 7], [7, 1, 2, 2, 2], [7, 5, 7, 5, 7], [7, 5, 7, 1, 6]];
/// A drum with the ten figures round it, about its own middle, its axle along x. Nought looks to the front; turned by 36 degrees more it says one more.
pub(super) fn figures(k: &mut Bench, r: f32, wide: f32, m: Stuff, ink: [u8; 4]) {
    fine(k, 5.0, |k| {
        k.tube([-wide * 2.5, 0.0, 0.0], [wide * 2.5, 0.0, 0.0], r * 5.0, 10, m).draw(F::Skin, |t, _| {
            for (n, g) in FIGURE.iter().enumerate() {
                let u = ((n + 4) % 10) as f32 * t.w as f32 / 10.0 + (t.w as f32 / 10.0 - 5.0) * 0.5;
                let v = (t.h - 3) / 2;
                for (y, row) in g.iter().enumerate() { for x in 0..3 { if row >> (2 - x) & 1 == 1 { t.put((u + 0.5) as i32 + y as i32, v + x, ink); } } }
            }
        });
    });
}
/// A thin arm without hoses, whose parts whoever calls it dresses: foot, upper, fore, wrist, tool. Its elbow is up. Says which arm it is.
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

/// The hand, on the tool of its arm: a palm of bone and wire, three fingers and a thumb of steel, each in two parts. It lies turned back by [`BACK`] degrees
/// on the way it points, so that whatever thumb and finger have hold of is just at the end of that way.
const BACK: f32 = 18.0;
const FINGERS: [(&str, [f32; 3], f32, f32, f32); 3] = [("fore", [-0.030, -0.086, 0.0], 0.070, 0.068, 0.0095), ("mid", [0.0, -0.092, 0.0], 0.076, 0.074, 0.0100), ("ring", [0.030, -0.084, 0.0], 0.068, 0.066, 0.0090)];
fn hand(k: &mut Bench, d: &Dress) {
    let steel = S::STEEL.rust(0.02, 4.0);
    // (bones in the back of it, and something like a tendon to every finger)
    k.gut(&[(Vec3::new(0.0, 0.012, 0.0), 0.021), (Vec3::new(0.0, -0.014, 0.0), 0.026), (Vec3::new(0.0, -0.034, 0.002), 0.024)], 7, d.iron);
    for (_, root, _, _, r) in FINGERS {
        let e = Vec3::from(root);
        k.gut(&[(Vec3::new(e.x * 0.45, -0.018, -0.002), r * 0.9), (Vec3::new(e.x * 0.8, -0.055, -0.004), r * 0.72), (e, r * 1.15)], 5, d.bone);
        k.gut(&[(Vec3::new(e.x * 0.3, -0.004, -0.018), 0.003), (Vec3::new(e.x * 0.75, -0.05, -0.013), 0.0035), (e + Vec3::new(0.0, 0.0, -r), 0.003)], 4, d.gut);
    }
    k.loft(&[([0.0, -0.022, 0.012], [0.050, 0.014], 3.0), ([0.0, -0.055, 0.013], [0.074, 0.018], 3.0), ([0.0, -0.086, 0.009], [0.070, 0.010], 3.0)], [0.0, -1.0, 0.0], 8, S::RUBBER);
    for (n, root, a, b, r) in FINGERS {
        let one = k.bone_r(&format!("finger.{n}"), root, [14.0, 0.0, 0.0]);
        k.on(one, |k| {
            k.tube([-r * 1.05, 0.0, 0.0], [r * 1.05, 0.0, 0.0], r * 1.12, 6, d.iron);
            k.gut(&[(Vec3::ZERO, r * 0.86), (Vec3::new(0.0, -a * 0.45, 0.0), r * 0.62), (Vec3::new(0.0, -a, 0.0), r * 0.80)], 5, steel);
            let two = k.bone_r(&format!("finger.{n}.end"), [0.0, -a, 0.0], [20.0, 0.0, 0.0]);
            k.on(two, |k| {
                k.tube([-r * 0.95, 0.0, 0.0], [r * 0.95, 0.0, 0.0], r * 0.98, 6, d.iron);
                k.gut(&[(Vec3::ZERO, r * 0.74), (Vec3::new(0.0, -b * 0.40, 0.0), r * 0.56), (Vec3::new(0.0, -b * 0.72, 0.001), r * 0.70), (Vec3::new(0.0, -b, 0.005), r * 0.22)], 5, steel);
            });
        });
    }
    // the thumb comes from the side, and meets the others
    let r = 0.0108;
    let one = k.bone_r("finger.thumb", [-0.034, -0.026, 0.008], [10.0, 0.0, -44.0]);
    k.on(one, |k| {
        k.tube([-r * 1.1, 0.0, 0.0], [r * 1.1, 0.0, 0.0], r * 1.15, 6, d.iron);
        k.gut(&[(Vec3::ZERO, r * 0.92), (Vec3::new(0.0, -0.028, 0.0), r * 0.66), (Vec3::new(0.0, -0.056, 0.0), r * 0.84)], 5, steel);
        let two = k.bone_r("finger.thumb.end", [0.0, -0.056, 0.0], [12.0, 0.0, 12.0]);
        k.on(two, |k| {
            k.tube([-r, 0.0, 0.0], [r, 0.0, 0.0], r, 6, d.iron);
            k.gut(&[(Vec3::ZERO, r * 0.80), (Vec3::new(0.0, -0.022, 0.0), r * 0.62), (Vec3::new(0.0, -0.040, 0.0), r * 0.78), (Vec3::new(0.0, -0.056, 0.003), r * 0.26)], 5, steel);
        });
    });
}

fn build(k: &mut Bench, s: &Spec) {
    let d = dress(s);
    // ---- what it stands on: a basin of bone on an iron plate
    k.taper([0.0, 0.0, 0.03], [0.88, 0.70], [0.0, 0.07, 0.03], [0.80, 0.62], d.iron);
    k.taper([0.0, 0.07, 0.05], [0.34, 0.30], [0.0, 0.66, 0.06], [0.52, 0.44], S::SINEW_DARK);
    k.both(|k| {
        k.gut(&[(Vec3::new(0.05, 0.13, -0.24), 0.034), (Vec3::new(0.20, 0.15, -0.25), 0.040), (Vec3::new(0.35, 0.27, -0.16), 0.050), (Vec3::new(0.42, 0.36, 0.03), 0.052), (Vec3::new(0.34, 0.40, 0.24), 0.050), (Vec3::new(0.10, 0.36, 0.34), 0.046)], 7, d.bone);
        k.gut(&[(Vec3::new(0.38, 0.33, 0.02), 0.045), (Vec3::new(0.32, 0.18, -0.02), 0.036), (Vec3::new(0.34, 0.06, -0.06), 0.052)], 6, d.bone);
        k.gut(&[(Vec3::new(0.20, 0.15, -0.25), 0.036), (Vec3::new(0.22, 0.06, -0.20), 0.046)], 6, d.bone);
    });
    // ---- the trunk: ribs round something dark
    for i in 0..5 {
        let y = 0.665 - i as f32 * 0.072;
        let (w, z) = (0.415 - 0.012 * (i as f32 - 1.5).abs(), 0.345 - 0.006 * i as f32);
        for q in [-1.0f32, 1.0] {
            if d.poor && i == 2 && q < 0.0 { continue; }
            let p = |a: f32, up: f32, r: f32| { let a = a.to_radians(); (Vec3::new(q * (0.03 + a.sin().max(0.0).powf(0.72) * w), y + up, 0.03 + a.cos() * z), r) };
            k.gut(&[p(6.0, 0.045, 0.018), p(42.0, 0.05, 0.020), p(80.0, 0.02, 0.021), p(112.0, -0.015, 0.021), p(144.0, -0.045, 0.019), p(168.0, -0.05, 0.017), p(178.0, -0.04, 0.020)], 5, d.bone);
        }
    }
    k.gut(&[(Vec3::new(0.0, 0.70, -0.325), 0.030), (Vec3::new(0.0, 0.60, -0.335), 0.022), (Vec3::new(0.0, 0.46, -0.325), 0.026), (Vec3::new(0.0, 0.32, -0.30), 0.012)], 6, d.bone);
    // ---- the counter, and what is under it: a case for the drawer, and on the other side a collar bone
    k.stand([-0.20, 0.70, 0.06], [0.54, 0.16, 0.70], d.iron);
    k.stand([0.28, 0.70, 0.06], [0.42, 0.03, 0.70], d.iron);
    k.stand([0.475, 0.70, 0.06], [0.03, 0.16, 0.70], d.iron);
    k.stand([0.28, 0.72, 0.40], [0.42, 0.14, 0.02], d.iron);
    k.gut(&[(Vec3::new(0.02, 0.72, -0.34), 0.026), (Vec3::new(-0.18, 0.755, -0.355), 0.022), (Vec3::new(-0.36, 0.80, -0.35), 0.026), (Vec3::new(-0.47, 0.835, -0.30), 0.034)], 6, d.bone);
    k.turned([0.0, TOP - 0.0275, 0.0], [90.0, 0.0, 0.0], |k| {
        k.plate([0.0, TOP - 0.0275, 0.0], &[[-0.50, 0.43], [0.50, 0.43], [0.50, -0.30], [0.43, -0.43], [0.17, -0.435], [0.09, -0.385], [-0.05, -0.385], [-0.13, -0.435], [-0.44, -0.43], [-0.50, -0.36]], 0.055, d.top).clad(F::Skin, d.trim);
    });
    // where the fingers drum there are four hollows in it, and one in which a palm has lain
    for (x, z) in [(0.215f32, -0.335f32), (0.248, -0.345), (0.279, -0.334)] { k.cube_r([x, TOP + 0.0005, z], [0.011, 0.003, 0.034], [0.0, (x - 0.248) * 180.0, 0.0], S::BLACK_IRON); }
    // ---- the drawer
    let drawer = k.part("drawer", [0.275, 0.79, -0.03], |k| {
        k.cube([0.0, -0.045, 0.02], [0.345, 0.016, 0.62], d.iron);
        k.cube([0.0, -0.002, -0.325], [0.375, 0.118, 0.022], d.trim).inlay(F::Front, 0.03, d.top);
        k.cube([0.0, -0.01, 0.32], [0.345, 0.075, 0.018], d.iron);
        for x in [-0.168, -0.056, 0.056, 0.168] { k.cube([x, -0.012, 0.0], [0.010, 0.062, 0.63], d.iron); }
        for z in [-0.14, 0.05] { k.cube([0.0, -0.016, z], [0.335, 0.05, 0.008], d.iron); }
        // two fingers' breadth of handle, worn bright
        k.gut(&[(Vec3::new(-0.055, 0.0, -0.335), 0.008), (Vec3::new(-0.045, -0.006, -0.362), 0.009), (Vec3::new(0.045, -0.006, -0.362), 0.009), (Vec3::new(0.055, 0.0, -0.335), 0.008)], 5, S::STEEL);
        for (x, m) in [(-0.112f32, S::BRASS), (0.0, S::STEEL), (0.112, S::COPPER)] { for i in 0..3 { let z = -0.255 + i as f32 * 0.075; k.tube([x, -0.036, z], [x, -0.012 - 0.008 * i as f32, z], 0.026, 7, m); } }
    });
    // ---- behind her: it goes on, up and over
    let back = k.bone("back", [-0.06, 0.86, 0.36]);
    k.on(back, |k| {
        let on = |x: f32, y: f32, z: f32| [x + 0.06, y - 0.86, z - 0.36];
        k.spine(&[on(-0.06, 0.88, 0.37), on(-0.13, 1.06, 0.405), on(-0.169, 1.26, 0.415), on(-0.16, 1.46, 0.37), on(-0.12, 1.60, 0.24)], [0.0, 0.2, 1.0], 0.105, 0.062, d.bone);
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
    let seat = throat(k, 0, NECK, true);
    k.lathe([NECK[0], TOP, NECK[2]], [0.0, 1.0, 0.0], &[[0.115, -0.01], [0.105, 0.012], [0.070, 0.024]], 9, d.iron);
    // two rods, from a yoke behind the drawer up through the counter to behind her ears
    k.on(drawer, |k| { k.beam([0.10, -0.01, 0.335], [-0.62, -0.01, 0.335], 0.018, 0.03, d.iron); });
    for (i, q) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.cube([NECK[0] + q * 0.165, TOP + 0.001, 0.12], [0.026, 0.004, 0.30], S::OIL);
        k.ram_between(&format!("tip.rod{i}"), drawer, [NECK[0] + q * 0.165 - 0.275, 0.0, 0.335], seat, [q * 0.168, 0.175, 0.105], 0.0095, 0.30);
    }
    // ---- what it comes to: five drums on one axle, under her chin
    for (i, x) in (0..5).map(|i| (i, NECK[0] + 0.124 - i as f32 * 0.062)) {
        k.part(&format!("drum{i}"), [x, 0.984, -0.245], |k| {
            let red = i == 4;
            figures(k, 0.060, 0.054, if red { S::ENAMEL_RED.rust(0.02, 4.0) } else if s.house == 1 { S::BLACK_IRON.rust(0.0, 4.0) } else { S::ENAMEL.rust(0.03, 4.0) }, if red || s.house == 1 { [226, 218, 196, 255] } else { [26, 21, 19, 255] });
        });
    }
    k.tube([NECK[0] - 0.175, 0.984, -0.245], [NECK[0] + 0.175, 0.984, -0.245], 0.014, 6, S::STEEL);
    k.moved([NECK[0], 0.0, 0.0], |k| k.both(|k| { k.gut(&[(Vec3::new(0.172, TOP - 0.005, -0.235), 0.022), (Vec3::new(0.168, 0.955, -0.243), 0.013), (Vec3::new(0.170, 0.984, -0.245), 0.022)], 6, d.trim); }));
    // ---- what the coins go down: rings like those of a windpipe, on three straws
    k.moved([0.150, TOP, -0.085], |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.050, -0.004], [0.046, 0.010], [0.036, 0.014]], 8, d.trim);
        k.ring([0.0; 3], 5, 0.034, |k, _| { k.gut(&[(Vec3::new(0.0, 0.005, 0.0), 0.0035), (Vec3::new(0.0, 0.085, 0.004), 0.003), (Vec3::new(0.0, 0.145, 0.0), 0.0035), (Vec3::new(0.0, 0.182, -0.026), 0.004)], 4, S::GLASS); });
        for (y, r) in [(0.050f32, 0.033f32), (0.098, 0.033), (0.146, 0.036), (0.182, 0.062)] { hoop(k, [0.0, y, 0.0], r, 0.0048, d.trim); }
    });
    // ---- and the one hand it has been given back
    k.lathe(ROOT, [0.0, 1.0, 0.0], &[[0.088, -0.01], [0.082, 0.018], [0.058, 0.030], [0.052, 0.046]], 8, d.iron);
    k.ring(ROOT, 6, 0.070, |k, _| k.bolt([0.0, 0.012, 0.0], [0.0, 1.0, 0.0], 0.009, S::STEEL));
    let a = bare_arm(k, "hand", ROOT, [0.0; 3], [0.34, 0.32, 0.15], 0.075, (Vec3::new(-0.115, 0.020, -0.415), Vec3::new(0.0, -0.31, -0.95).normalize()));
    let (foot, upper, fore, wrist, tool) = { let a = &k.arms[a]; (a.foot, a.upper, a.fore, a.wrist, a.tool) };
    k.on(foot, |k| {
        k.gut(&[(Vec3::new(0.0, 0.02, 0.0), 0.046), (Vec3::new(0.0, 0.045, 0.0), 0.034), (Vec3::new(0.0, 0.060, 0.0), 0.030)], 7, d.gut);
        k.both(|k| { k.cube([0.026, 0.072, 0.0], [0.010, 0.05, 0.034], d.iron); });
    });
    k.on(upper, |k| {
        k.tube([-0.034, 0.0, 0.0], [0.034, 0.0, 0.0], 0.020, 7, S::STEEL);
        k.gut(&[(Vec3::ZERO, 0.021), (Vec3::new(0.0, 0.05, 0.002), 0.017), (Vec3::new(0.0, 0.16, 0.006), 0.012), (Vec3::new(0.0, 0.27, 0.002), 0.015), (Vec3::new(0.0, 0.335, 0.0), 0.024)], 6, d.bone);
        k.gut(&[(Vec3::new(0.012, 0.03, 0.014), 0.004), (Vec3::new(0.016, 0.15, 0.022), 0.009), (Vec3::new(0.010, 0.31, 0.016), 0.004)], 5, d.gut);
        k.gut(&[(Vec3::new(-0.014, 0.03, 0.012), 0.0035), (Vec3::new(-0.015, 0.16, 0.017), 0.006), (Vec3::new(-0.010, 0.30, 0.014), 0.0035)], 5, S::HOSE);
    });
    k.on(fore, |k| {
        k.tube([-0.030, 0.0, 0.0], [0.030, 0.0, 0.0], 0.022, 7, d.iron);
        k.tube([-0.034, 0.0, 0.0], [0.034, 0.0, 0.0], 0.009, 6, S::STEEL);
        // two bones, that turn over one another; and between them what pulls the fingers
        for q in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(q * 0.010, 0.0, 0.0), 0.014), (Vec3::new(q * 0.017, 0.09, -q * 0.003), 0.0095), (Vec3::new(q * 0.017, 0.20, q * 0.003), 0.0085), (Vec3::new(q * 0.011, 0.305, 0.0), 0.0125)], 5, d.bone); }
        for (x, z) in [(-0.006f32, 0.011f32), (0.006, 0.012), (0.0, -0.010)] { k.gut(&[(Vec3::new(x * 0.6, 0.015, z), 0.004), (Vec3::new(x, 0.14, z * 1.5), 0.0055), (Vec3::new(x * 0.8, 0.30, z), 0.003)], 4, d.gut); }
    });
    k.on(wrist, |k| { k.lathe([0.0, 0.018, 0.0], [0.0, -1.0, 0.0], &[[0.012, 0.0], [0.021, 0.010], [0.021, 0.026], [0.012, 0.036]], 7, S::STEEL); });
    k.on(tool, |k| k.turned([0.0; 3], [BACK, 0.0, 0.0], |k| hand(k, &d)));
    k.block([0.0, 0.0, 0.0], [0.94, TOP, 0.80]);
}
/// A thin ring, lying down.
pub(super) fn hoop(k: &mut Bench, c: P3, r: f32, thick: f32, m: Stuff) {
    let c = Vec3::from(c);
    k.gut(&(0..=10).map(|i| { let a = (i as f32 * 36.0).to_radians(); (c + Vec3::new(a.sin() * r, 0.0, a.cos() * r), thick) }).collect::<Vec<_>>(), 4, m);
}
fn habit(_: &Rig, _: &Spec, _: &mut Pose, _: &Now) {}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    s.end(2.0);
    s.done()
}
