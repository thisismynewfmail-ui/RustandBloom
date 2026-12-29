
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
        Dress { bone: S::BLACK_IRON.lit(1.3).rust(0.06, 5.0), iron: S::BLACK_IRON, top: S::PLATE_DARK.lit(1.2).rust(if poor { 0.34 } else { 0.10 }, 6.0), trim: S::STEEL, gut: S::SINEW_DARK, lamp: S::LAMP_COLD, rgb: [0.62, 0.82, 1.0], card: S::BLACK_IRON.rust(0.0, 4.0), ink: [196, 222, 236, 255], poor }
    } else {
        Dress { bone: S::BONE.rust(if poor { 0.20 } else { 0.09 }, 6.0), iron: S::BLACK_IRON.rust(if poor { 0.26 } else { 0.10 }, 7.0), top: S::ENAMEL_GREEN.rust(if poor { 0.40 } else { 0.07 }, 5.0), trim: S::BRASS.rust(if poor { 0.22 } else { 0.08 }, 5.0), gut: S::SINEW, lamp: S::LAMP_AMBER, rgb: [1.0, 0.62, 0.25], card: S::ENAMEL.rust(0.03, 4.0), ink: [26, 21, 19, 255], poor }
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
const FINGERS: [(&str, &str, P3, f32, f32, f32); 3] = [("finger.fore", "finger.fore.end", [-0.039, -0.112, 0.0], 0.090, 0.086, 0.0118), ("finger.mid", "finger.mid.end", [0.0, -0.120, 0.0], 0.098, 0.094, 0.0124), ("finger.ring", "finger.ring.end", [0.039, -0.110, 0.0], 0.088, 0.084, 0.0112)];
const THUMB: [&str; 2] = ["finger.thumb", "finger.thumb.end"];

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
    k.tube([0.0, -0.0032, 0.0], [0.0, 0.0032, 0.0], 0.0185, 8, m);
}
/// Where the loose ones are when nobody has laid them anywhere, and where the dish stands.
const NEST: P3 = [0.150, TOP + 0.012, -0.085];
const DISH: P3 = [0.092, TOP, -0.318];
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
        k.part(n, [NECK[0] + 0.124 - i as f32 * 0.062, 0.984, -0.245], |k| if i == 4 { figures(k, 0.060, 0.054, S::ENAMEL_RED.rust(0.02, 4.0), [226, 218, 196, 255]) } else { figures(k, 0.060, 0.054, d.card, d.ink) });
    }
    k.tube([NECK[0] - 0.175, 0.984, -0.245], [NECK[0] + 0.175, 0.984, -0.245], 0.014, 6, S::STEEL);
    for a in [122.0f32, 166.0] { let (sn, c) = a.to_radians().sin_cos(); k.tube([NECK[0] - 0.170, 0.984 + sn * 0.069, -0.245 + c * 0.069], [NECK[0] + 0.170, 0.984 + sn * 0.069, -0.245 + c * 0.069], 0.0035, 4, d.trim); }
    k.moved([NECK[0], 0.0, 0.0], |k| k.both(|k| {
        k.gut(&[(Vec3::new(0.172, TOP - 0.005, -0.235), 0.022), (Vec3::new(0.168, 0.955, -0.243), 0.013), (Vec3::new(0.170, 0.984, -0.245), 0.022)], 6, d.trim);
        k.gut(&[(Vec3::new(0.170, 0.99, -0.255), 0.007), (Vec3::new(0.170, 1.02, -0.290), 0.006), (Vec3::new(0.170, 1.045, -0.281), 0.005)], 4, d.trim);
    }));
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
