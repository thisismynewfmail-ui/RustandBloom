
// ---- what listens

/// A neck without an elbow: vertebrae on a string, from a socket to a hand that is simply where it ought to be. `out`: which way it leaves; `home`: where the hand is, and how it looks there.
fn neck(k: &mut Bench, name: &str, foot: P3, out: P3, long: f32, links: usize, thick: [f32; 2], l3: f32, home: (P3, P3), m: Stuff, core: Stuff) -> Id {
    let f = k.bone(&format!("{name}.foot"), foot);
    let part = |k: &mut Bench, on: Id, what: &str| k.on(on, |k| k.bone(&format!("{name}.{what}"), [0.0; 3]));
    let upper = part(k, f, "upper");
    let fore = part(k, upper, "fore");
    let wrist = part(k, fore, "wrist");
    let hand = part(k, wrist, "tool");
    let one = throat::vertebra(k, m);
    let p = long / links as f32;
    let ids: Vec<Id> = (0..links).map(|i| {
        let b = k.free_bone(format!("{name}.{i}"));
        let w = thick[0] + (thick[1] - thick[0]) * i as f32 / (links - 1).max(1) as f32;
        k.on(b, |k| { k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(w, p * 1.02, w), Quat::from_rotation_y(PI), Vec3::ZERO)); k.tube([0.0, -p * 0.56, 0.0], [0.0, p * 0.56, 0.0], w * 0.24, 5, core); });
        b
    }).collect();
    k.joins.push(Join::Cord(Cord { links: ids, a: (f, Vec3::ZERO, out.into()), b: (hand, Vec3::Y * 0.02, Vec3::Y), long, stiff: 0.9, hang: 0.12, chain: false, live: 0.004 }));
    k.arms.push(Arm { name: name.into(), foot: f, upper, fore, wrist, tool: hand, lift: 0.0, lead: 0.0, l1: long * 0.5, l2: long * 0.5, l3, bend: 1.0, fingers: vec![], home: (Vec3::from(home.0) - Vec3::from(foot), Vec3::from(home.1).normalize_or(Vec3::NEG_Y)), free: true });
    hand
}
fn trumpets(k: &mut Bench, s: &Spec, z: &Dress) {
    for (i, t) in TRUMPETS.iter().enumerate() {
        // (what it sits in: a socket on the shell, with a lid of hide round it)
        k.lathe(t.foot, t.out, &[[0.100, -0.16], [0.115, -0.03], [0.094, 0.01], [0.060, 0.035]], 9, z.dark);
        let hand = neck(k, t.name, t.foot, t.out, t.long, LINKS, [0.100, 0.066], t.bell[0], (t.home, t.way), z.bone, S::SINEW_DARK);
        k.on(hand, |k| {
            k.lathe([0.0, 0.045, 0.0], [0.0, -1.0, 0.0], &[[0.018, 0.0], [0.036, 0.014], [0.036, 0.040], [0.026, 0.060]], 8, z.brass);
            // (one of them was lost, and is a kitchen funnel now)
            let odd = s.variant % 3 == 1 && i == 2 || s.variant % 3 == 2 && i == 3;
            flare(k, [0.0, 0.0, 0.0], [0.0, -1.0, 0.0], t.bell[0], [0.026, t.bell[1]], 11, if odd { S::STEEL } else if i % 2 == 0 { z.horn } else { z.brass }, if odd { S::IRON } else { z.throat }, if i % 2 == 0 { z.brass } else { z.horn });
            // a spur over it, by which it is turned
            k.gut(&[(Vec3::new(0.0, -0.01, 0.030), 0.012), (Vec3::new(0.0, -t.bell[0] * 0.36, 0.062), 0.011), (Vec3::new(0.0, -t.bell[0] * 0.74, 0.070), 0.004)], 5, z.bone);
        });
    }
    // (a button that has been in one of them for a long time)
    k.part("button", [0.0, 0.0, -1.2], |k| { k.tube([0.0, -0.004, 0.0], [0.0, 0.004, 0.0], 0.022, 9, z.brass); k.tube([0.0, 0.0, 0.0], [0.0, 0.0065, 0.0], 0.012, 7, S::OIL); });
    // ---- a small hammer, as it is used on knees: it knocks along whoever it is, and the trumpets hear whether they are hollow
    k.bare = true;
    let a = k.arm("tap", [0.86, 1.86, 1.00], [-90.0, 0.0, 0.0], Size { upper: 0.82, fore: 0.78, heft: 0.070 }, Look::Insect, Tool::Bare(0.20));
    k.bare = false;
    // (measured from its foot, whose own up looks into the hall)
    let q = crate::kit::turn([-90.0, 0.0, 0.0]).inverse();
    k.at_home(a, (q * (Vec3::new(0.98, 2.02, 0.10) - Vec3::new(0.86, 1.86, 1.00))).into(), (q * Vec3::new(-0.35, 0.80, -0.45)).into());
    let hand = k.arms[a].tool;
    k.on(hand, |k| {
        k.gut(&[(Vec3::new(0.0, -0.10, 0.0), 0.010), (Vec3::new(0.0, -0.17, -0.004), 0.009)], 5, S::STEEL);
        // (it strikes with its front: a wedge of rubber in a brass shoe)
        k.taper([0.0, -0.225, -0.036], [0.060, 0.016], [0.0, -0.165, -0.036], [0.050, 0.036], S::RUBBER);
        k.cube([0.0, -0.195, -0.008], [0.034, 0.046, 0.030], z.brass);
        k.tube([0.0, -0.195, 0.004], [0.0, -0.195, 0.046], 0.008, 5, S::STEEL);
    });
}

// ---- how it says what it hears

/// Where the n-th tooth stands, and which way the jaw runs there.
fn tooth(i: usize) -> (Vec3, f32) {
    let u = i as f32 / (TEETH - 1) as f32;
    let (a, b) = (Vec3::from(JAW[0]), Vec3::from(JAW[1]));
    let d = (b - a).normalize();
    let out = Vec3::new(d.z, 0.0, -d.x);
    // (it bends, as a jaw does)
    (a.lerp(b, u) + out * 0.13 * (1.0 - (2.0 * u - 1.0).powi(2)), (-d.z).atan2(d.x).to_degrees())
}
fn jaw(k: &mut Bench, s: &Spec, z: &Dress) {
    let (a, b) = (tooth(0).0, tooth(TEETH - 1).0);
    let mid = tooth(TEETH / 2).0;
    // ---- a foot, a spine, and the jaw on it, open to above
    k.lathe([mid.x, 0.0, mid.z + 0.02], [0.0, 1.0, 0.0], &[[0.26, 0.0], [0.27, 0.03], [0.17, 0.07], [0.10, 0.16]], 10, S::IRON);
    k.spine(&[[mid.x, 0.12, mid.z + 0.02], [mid.x - 0.03, 0.50, mid.z + 0.06], [mid.x, 0.86, mid.z + 0.02]], [0.3, 0.0, 1.0], 0.150, 0.115, z.bone);
    let line: Vec<(Vec3, f32)> = std::iter::once((a + Vec3::new(-0.09, 0.10, 0.10), 0.020)).chain(std::iter::once((a + Vec3::new(-0.045, -0.03, 0.035), 0.046))).chain((0..TEETH).step_by(2).map(|i| (tooth(i).0 - Vec3::Y * (0.062 + 0.018 * (1.0 - (i as f32 / 7.0 - 1.0).powi(2))), 0.056))).chain([(b + Vec3::new(0.045, -0.03, 0.035), 0.046), (b + Vec3::new(0.09, 0.10, 0.10), 0.020)]).collect();
    k.gut(&line, 8, z.bone);
    // what it is lit by from behind, so that every tooth stands dark before it, or not at all
    let deg = tooth(TEETH / 2).1;
    k.cube_r([mid.x + 0.02, mid.y + 0.13, mid.z + 0.125], [1.02, 0.30, 0.020], [0.0, deg, 0.0], z.plate).draw(F::Front, |t, _| {
        let c = if s.house == 1 { [92, 140, 160, crate::paint::shine(0.20)] } else { [188, 128, 62, crate::paint::shine(0.22)] };
        for u in 2..t.w - 2 { for v in 2..t.h - 2 { t.put(u, v, if v == 3 { [c[0] / 2, c[1] / 2, c[2] / 2, 255] } else { c }); } }
        t.frame(1, -1.0);
    });
    k.lamp([mid.x + 0.02, mid.y + 0.16, mid.z - 0.06], z.light.map(|c| c * 0.30), 0.9);
    // ---- the teeth, a note each: the long ones are the low ones
    for (i, n) in TOOTH.into_iter().enumerate() {
        let (at, deg) = tooth(i);
        let u = i as f32 / (TEETH - 1) as f32;
        let (h, w) = (0.125 - 0.045 * u, 0.028 - 0.006 * u);
        k.part_r(n, [at.x, at.y - 0.022, at.z], [0.0, deg, 0.0], |k| {
            k.loft(&[([0.0, 0.0, 0.0], [w * 1.7, w * 1.5], 2.6), ([0.0, h * 0.55, 0.0], [w * 1.9, w * 1.4], 2.8), ([0.0, h, 0.0], [w * 1.2, w * 0.7], 2.4)], [0.0, 1.0, 0.0], 6, if s.variant % 3 == 2 && i == 9 { z.brass } else { z.tooth });
        });
        // its number
        if i % 2 == 0 { k.cube_r([at.x - 0.004, at.y - 0.085, at.z - 0.056], [0.036, 0.030, 0.008], [0.0, deg, 0.0], z.brass); }
    }
}
fn pen(k: &mut Bench, s: &Spec, z: &Dress) {
    let t = PEN;
    // ---- a small table on one leg
    k.lathe([t[0], 0.0, t[2]], [0.0, 1.0, 0.0], &[[0.21, 0.0], [0.22, 0.028], [0.13, 0.060], [0.050, 0.20], [0.040, 0.46], [0.062, 0.72], [0.110, 0.80]], 9, S::IRON);
    k.cube([t[0], 0.815, t[2]], [0.62, 0.034, 0.42], z.plate).panel(F::Top, 0.03);
    for x in [-0.27f32, 0.27] { k.gut(&[(Vec3::new(t[0] + x, 0.83, t[2] + 0.07), 0.026), (Vec3::new(t[0] + x * 1.03, 0.93, t[2] + 0.075), 0.017), (Vec3::new(t[0] + x, 1.00, t[2] + 0.07), 0.026)], 6, z.bone); }
    // ---- a drum with paper on it; and what stands on the paper: all quiet, all quiet, and then something was found
    k.part("drum", [t[0], 1.0, t[2] + 0.07], |k| {
        k.tube([-0.30, 0.0, 0.0], [0.30, 0.0, 0.0], 0.012, 6, S::STEEL);
        k.tube([-0.215, 0.0, 0.0], [0.215, 0.0, 0.0], 0.112, 14, S::SHELL.lit(0.95)).draw(F::Skin, |p, d| {
            // (its length runs down the tile; one goes round it across)
            for (row, big) in [(0.24f32, 3.0f32), (0.52, 1.2), (0.78, 2.4)] {
                let v0 = p.h as f32 * row;
                let mut last = v0;
                for u in 0..p.w {
                    let loud = if (u * 7 / p.w.max(1)) % 3 == 1 { big } else { 0.3 };
                    let v = v0 + d.range(-loud, loud);
                    let (a, b) = (last.min(v), last.max(v));
                    for q in a as i32..=b as i32 { p.put(u, q, [44, 30, 34, 255]); }
                    last = v;
                }
            }
        });
        for x in [-0.222f32, 0.222] { k.tube([x - 0.007, 0.0, 0.0], [x + 0.007, 0.0, 0.0], 0.122, 14, z.brass); }
    });
    // ---- the pen: the leg of a bird, with a nib
    k.part("nib", [t[0] - 0.02, 1.02, t[2] - 0.155], |k| {
        k.lathe([0.0, -0.20, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.018, 0.02], [0.014, 0.18], [0.024, 0.20], [0.012, 0.225]], 7, z.brass);
        k.gut(&[(Vec3::new(0.0, 0.01, 0.0), 0.011), (Vec3::new(0.0, 0.085, 0.040), 0.008), (Vec3::new(0.0, 0.110, 0.088), 0.009)], 5, z.bone);
        k.gut(&[(Vec3::new(0.0, 0.110, 0.088), 0.008), (Vec3::new(0.0, 0.070, 0.112), 0.0055), (Vec3::new(0.0, 0.030, 0.119), 0.002)], 5, S::STEEL);
    });
    // ---- the paper it has written on already, down over the edge and in folds on the floor
    let m = S::SHELL.lit(0.80);
    let (x, zb) = (t[0], t[2] + 0.195);
    k.sheet([x - 0.19, 0.985, zb - 0.012], [0.38, 0.0, 0.0], [0.0, -0.16, 0.022], m);
    k.sheet([x - 0.19, 0.825, zb + 0.020], [0.38, 0.0, 0.0], [0.012, -0.62, 0.020], m);
    for i in 0..9 { let (y, f) = (0.012 + 0.020 * i as f32, if i % 2 == 0 { 1.0f32 } else { -1.0 }); k.sheet([x - 0.19 + 0.006 * (i % 3) as f32, y, zb + 0.10 - 0.075 * f], [0.38, 0.0, 0.0], [0.0, 0.020, 0.150 * f], m); }
    // ---- a lamp on a stalk, that looks on to the paper
    k.gut(&[(Vec3::new(x + 0.24, 0.83, t[2] - 0.15), 0.014), (Vec3::new(x + 0.27, 1.10, t[2] - 0.13), 0.009), (Vec3::new(x + 0.18, 1.27, t[2] - 0.07), 0.009), (Vec3::new(x + 0.10, 1.26, t[2] - 0.03), 0.010)], 5, z.brass);
    k.cone([x + 0.10, 1.285, t[2] - 0.03], [x + 0.085, 1.215, t[2] - 0.015], 0.022, 0.060, 9, if s.house == 1 { S::PLATE_DARK } else { S::ENAMEL_GREEN });
    k.tube([x + 0.086, 1.222, t[2] - 0.016], [x + 0.083, 1.208, t[2] - 0.013], 0.034, 8, z.lamp);
    k.lamp([x + 0.07, 1.14, t[2] - 0.01], z.light.map(|c| c * 0.7), 1.3);
}
