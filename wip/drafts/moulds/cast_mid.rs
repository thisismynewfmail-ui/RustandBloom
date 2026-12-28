/// What has just fallen out of a mould, whatever it is: one of these is shown, and all of it goes together.
fn batch(k: &mut Bench, s: &Spec) {
    let m = S::IRON.rust(0.05, 4.0).polish(0.5);
    let all = k.bone("batch", LIES);
    k.on(all, |k| {
        // (what can lie on its face or on its back)
        let lot = k.bone("lot", [0.0; 3]);
        k.on(lot, |k| {
            k.part("bar", [0.0; 3], |k| { k.taper([0.0, -0.065, 0.0], [0.80, 0.33], [0.0, 0.065, 0.0], [0.84, 0.37], m); });
            k.part("mask", [0.0; 3], |k| mask(k, true));
        });
        for (i, n) in NUM.iter().take(11).enumerate() {
            // (the first is at the left above for whoever stands before the slope: +x, +z)
            let (x, z) = place_of(i);
            let v = NUMBERS[(s.variant % 3) as usize][i];
            k.part(n, [x, 0.0655, z], |k| k.within(Affine3A::from_scale(Vec3::splat(0.25)), |k| {
                k.sheet([0.37, 0.012, 0.15], [-0.74, 0.0, 0.0], [0.0, 0.0, -0.30], S::IRON.rust(0.0, 4.0).lit(1.25)).draw(F::Skin, |t, d| {
                    let c = [20, 15, 14, 255];
                    if i == 2 {
                        // it has been struck twice, and one cannot read it on the iron. The figures say what it is
                        for (u, v, n) in [(4, 2, "4417"), (6, 3, "7141"), (3, 1, "1")] { t.write(u, v, n, 1, c); }
                    } else {
                        t.write(4 + d.int(0, 1), 2 + d.int(-1, 1), &format!("{v:04}"), 1, c);
                    }
                    for u in 0..t.w { t.lift(u, 0, 1.4); t.lift(u, t.h - 1, -1.2); }
                });
            }));
        }
        // four hooks on what they were fed by; their bends are towards whoever stands there
        k.part("runner", [0.0; 3], |k| { k.beam([-0.38, -0.02, 0.13], [0.38, -0.02, 0.13], 0.055, 0.05, m); k.cone([0.0, -0.04, 0.13], [0.0, 0.10, 0.15], 0.05, 0.065, 6, m); });
        for (i, n) in HOOK.into_iter().enumerate() {
            k.part(n, [0.30 - 0.20 * i as f32, -0.02, 0.10], |k| {
                let q = |x: f32, z: f32, r: f32| (Vec3::new(x, 0.0, z), r);
                k.gut(&[q(0.0, 0.02, 0.016), q(0.0, -0.03, 0.026), q(0.0, -0.12, 0.024), q(0.012, -0.19, 0.027), q(0.052, -0.235, 0.028), q(0.097, -0.205, 0.022), q(0.107, -0.150, 0.008)], 6, m);
                k.tube([0.0, -0.03, 0.0], [0.0, 0.03, 0.0], 0.044, 7, m);
            });
        }
        for (i, n) in LEAD.into_iter().enumerate() {
            k.part(n, [0.26 - 0.26 * i as f32, -0.005, 0.0], |k| {
                k.lathe([0.0, 0.0, -0.15], [0.0, 0.0, 1.0], &[[0.045, 0.0], [0.062, 0.02], [0.062, 0.24], [0.030, 0.285]], 8, S::STEEL.lit(0.72).polish(0.4));
                k.turned([0.0, 0.0, 0.165], [0.0, 90.0, 0.0], |k| hoop(k, [0.0, 0.0, 0.165], 0.036, 0.036, 8, 0.009, S::IRON));
            });
        }
    });
}
const HOOK: [&str; 4] = ["hk0", "hk1", "hk2", "hk3"];
const LEAD: [&str; 3] = ["lead0", "lead1", "lead2"];
/// Where the i-th number stands on an ingot.
fn place_of(i: usize) -> (f32, f32) {
    (0.300 - 0.200 * (i % 4) as f32, 0.100 - 0.096 * (i / 4) as f32)
}
/// So far along, up and across on the slope: how far that is in the room; and the other way round.
fn down_hill(v: Vec3) -> Vec3 {
    Quat::from_rotation_x(SLOPE.to_radians()) * v
}
fn from_room(v: Vec3) -> Vec3 {
    Quat::from_rotation_x(-SLOPE.to_radians()) * v
}
/// A face without a face: a brow, two hollows, a ridge, and where the mouth will be, nothing. It lies on its back and looks up; its chin is towards -z.
fn mask(k: &mut Bench, full: bool) {
    let m = S::IRON.rust(0.03, 4.0).polish(0.5);
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / 6.0 * 2.0 - 1.0, j as f32 / 7.0 * 2.0 - 1.0);
        // (v from the chin to the brow)
        let wide = 0.155 * (1.0 - 0.34 * (-v).max(0.0).powi(2)) * (1.0 - 0.18 * v.max(0.0).powi(3));
        let dome = (1.0 - (u * u * 0.80 + (v * v) * 0.55)).max(0.0).sqrt() * 0.115;
        let nose = if i == 3 && j == 3 { 0.032 } else if i == 3 && j == 4 { 0.012 } else { 0.0 };
        let brow = if j == 5 { 0.014 } else { 0.0 };
        Vec3::new(u * wide, dome + nose + brow - 0.055, v * 0.205)
    };
    for i in 0..6 {
        for j in 0..7 {
            if (i == 1 || i == 4) && j == 4 { continue; }
            k.quad([at(i + 1, j + 1), at(i + 1, j), at(i, j), at(i, j + 1)], Some(Vec3::Y), m);
        }
    }
    // the hollows are deep, and there is nothing in them
    k.both(|k| { k.taper([0.078, -0.050, 0.030], [0.050, 0.046], [0.078, 0.000, 0.030], [0.064, 0.060], S::SOOTED); });
    if full { k.cube([0.0, -0.058, 0.0], [0.24, 0.012, 0.34], S::IRON); }
}
const SKIN: [&str; N] = twelve!("skin");
/// Slag that closes over it, and leaves open what might be two eyes and a mouth. Each of them is another. Its brow is outwards: so whoever stands before the clock sees it upright at noon.
fn skin(k: &mut Bench, n: usize) {
    k.within(Affine3A::from_scale(Vec3::splat(0.5)), |k| {
        k.sheet([-0.80, 0.0, -0.33], [1.60, 0.0, 0.0], [0.0, 0.0, 0.66], S::BLACK_IRON.rust(0.12, 3.0).lit(0.85)).draw(F::Skin, |t, d| {
            let hole = crate::paint::HOLE;
            let x = t.w / 2 + d.int(-4, 4);
            // ---- two eyes, that are not quite level
            let (gap, wide, high) = (3 + (n % 3) as i32, 3 + (n % 2) as i32, 2 + (n % 3 == 0) as i32);
            for s in [-1, 1] {
                let u = if s < 0 { x - gap - wide + 1 } else { x + gap };
                let droop = if s > 0 { [0, 1, 0, -1][n % 4] } else { 0 };
                t.rect(u, 5 + droop, wide, high, hole);
                t.rect(u + if s > 0 { 1 } else { 0 }, 4 + droop + if n % 5 == 4 { high + 1 } else { 0 }, wide - 1, 1, hole);
            }
            // ---- and a mouth, that wants something
            match n % 5 {
                0 => { t.rect(x - 2, 12, 5, 5, hole); t.rect(x - 1, 11, 3, 7, hole); }
                1 => { t.rect(x - 6, 13, 13, 2, hole); t.rect(x - 3, 15, 7, 1, hole); }
                2 => { t.rect(x - 1, 10, 3, 8, hole); }
                3 => { for (i, v) in [(-6, 15), (-5, 14), (-4, 13), (-2, 12), (0, 12), (2, 12), (4, 13), (5, 14), (6, 15)] { t.rect(x + i, v, 2, 2, hole); } }
                _ => { t.rect(x - 5, 12, 11, 4, hole); for i in 0..4 { t.rect(x - 4 + i * 3, 12, 1, 2, [30, 26, 25, 255]); } }
            }
            // and it is torn at its edges, where it has just closed
            for u in 0..t.w { for v in 0..t.h {
                let rim = u.min(t.w - 1 - u).min(v).min(t.h - 1 - v);
                if rim < 2 && d.chance(0.40) || rim >= 2 && (u - x).abs() > 12 && d.chance(0.06) { t.put(u, v, hole); }
            } }
        });
    });
}

