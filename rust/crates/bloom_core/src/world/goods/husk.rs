//! What the Husbandry has in its sheds. None of it was made to be looked at; all of it was made
//! to be hosed down. It is grown as much as built: ribs for legs, membrane for glass, and it is
//! never quite still.

use super::*;

/// A length of gut or cable from one place to another, with a pulse going along it.
fn feed(m: &mut M, a: [f32; 3], b: [f32; 3], sag: f32, r: f32) {
    m.swag(a, b, sag, r, "bio_conduit", W);
    let d = Vec3::from(b) - Vec3::from(a);
    m.quick(Motion::Run { by: d * 0.92, every: 2.8 }, a, |m| m.b(a[0], a[1] - r * 0.7 - sag * 0.4, a[2], r * 1.5, r * 1.5, r * 1.5, "bio_sac"));
}

pub fn hook(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 28.0, 0.0, 6.0, 1.6, 3.0, "rust_heavy");
    m.quick(Motion::Swing { axis: Vec3::Z, by: 5.0, every: 3.2 }, [0.0, 28.0, 0.0], |m| {
        m.links(0.0, 14.0, 0.0, 14.0);
        m.b(0.0, 9.0, 0.0, 1.4, 6.0, 1.4, "steel_dark");
        m.r(1.4, 7.6, 0.0, 1.3, 4.0, 1.3, [0.0, 0.0, 44.0], "steel_dark", W);
        m.b(3.0, 5.2, 0.0, 3.0, 1.4, 1.3, "steel_dark");
        m.r(5.0, 7.0, 0.0, 1.1, 4.4, 1.1, [0.0, 0.0, -16.0], "steel", W);
        m.b(5.6, 8.6, 0.0, 0.7, 1.6, 0.7, "bio_flesh");
        m.t(3.0, 3.4, 0.0, 0.6, 2.0, 0.6, "ice", hx(0x8A1820));
    });
    m.quick(Motion::Fall { by: 5.0, every: 4.3, at: 0.3 }, [3.0, 3.6, 0.0], |m| m.t(3.0, 3.2, 0.0, 0.6, 0.9, 0.6, "ice", hx(0x8A1820)));
}

pub fn bones(m: &mut M, s: &Look, _: f32) {
    // by length, and by use, in a tray with a drain
    m.b(0.0, 0.0, 0.0, 28.0, 1.6, 26.0, "bio_grate");
    for q in LR {
        m.b(q * 14.0, 0.0, 0.0, 1.2, 4.0, 26.0, "rust_plate");
        m.b(0.0, 0.0, q * 13.0, 27.0, 4.0, 1.2, "rust_plate");
    }
    for i in 0..6 {
        let (x, l) = (-10.6 + i as f32 * 3.4, 20.0 - i as f32 * 2.4);
        for k in 0..2 {
            let y = 2.6 + k as f32 * 1.9;
            m.r(x + k as f32 * 0.8, y, -2.0, 1.4, 1.4, l, [0.0, (s.h(20 + i * 2 + k) - 0.5) * 6.0, 0.0], "bio_bone", W);
            for q in LR {
                m.b(x + k as f32 * 0.8, y - 1.0, -2.0 + q * l * 0.5, 2.2, 2.0, 1.8, "bio_bone");
            }
        }
    }
    for (i, (x, z)) in [(9.6, 5.0), (9.0, -1.0), (10.2, -7.4)].into_iter().enumerate() {
        // the same way round, all of them
        m.b(x, 2.0, z, 4.8, 4.0, 5.2, "bio_bone");
        m.b(x, 1.6, z - 1.2, 3.4, 1.4, 3.6, "bio_teeth");
        for q in LR {
            m.b(x + q * 1.2, 3.8, z - 2.7, 1.2, 1.2, 0.4, "asphalt");
        }
        m.b(x, 5.9, z + 0.4, 0.8, 0.3, 2.4, "bio_tag");
        let _ = i;
    }
    m.r(-3.0, 5.4, 9.4, 13.0, 4.4, 3.4, [0.0, 4.0, 0.0], "bio_rib", W);
}

pub fn tag_bin(m: &mut M, s: &Look, f: f32) {
    for q in LR {
        m.r(q * 8.4, 6.6, 0.0, 1.2, 13.4, 17.0, [0.0, 0.0, q * -4.0], "rust_plate", W);
        m.r(0.0, 6.6, q * 8.4, 16.0, 13.4, 1.2, [q * 4.0, 0.0, 0.0], "rust_plate", W);
        m.b(q * 9.2, 9.0, 0.0, 1.2, 1.4, 6.0, "bio_bone");
    }
    m.b(0.0, 1.0, 0.0, 15.0, if f < 0.5 { 6.0 } else { 9.4 }, 15.0, "bio_tag");
    let y = if f < 0.5 { 7.0 } else { 10.4 };
    for i in 0..16 {
        let h = |k: i64| s.h(100 + i * 7 + k);
        m.r((h(0) - 0.5) * 13.0, y + h(1) * 2.2, (h(2) - 0.5) * 13.0, 3.0, 0.3, 2.0, [h(3) * 50.0 - 25.0, h(4) * 180.0, h(5) * 40.0 - 20.0], if i % 5 == 0 { "plastic" } else { "bio_tag" }, if i % 5 == 0 { hx(0xE8C83A) } else { W });
        if i % 4 == 0 {
            m.b((h(0) - 0.5) * 13.0, y + h(1) * 2.2 + 0.2, (h(2) - 0.5) * 13.0, 1.0, 0.5, 1.0, "bio_flesh");
        }
    }
}

pub fn specimen(m: &mut M, s: &Look, _: f32) {
    m.drum(0.0, 0.0, 0.0, 8.6, 3.0, "bio_plate", "bio_plate", W);
    m.drum(0.0, 3.0, 0.0, 7.4, 1.6, "rust_heavy", "rust_heavy", W);
    m.glow(0.0, 4.4, 0.0, 10.0, 0.5, 10.0, "lamp_warm", hx(0xFFB070));
    // it turns to see who has come
    m.quick(Motion::Bob { to: Vec3::new(0.0, 1.6, 0.0), every: 6.4 }, [0.0, 18.0, 0.0], |m| {
        m.quick(Motion::Watch { by: 80.0, slow: 14.0 }, [0.0, 18.0, 0.0], |m| {
            m.b(0.0, 20.0, 0.4, 5.6, 6.4, 6.0, "bio_flesh");
            m.b(0.0, 25.8, 0.6, 5.0, 1.6, 5.4, "bio_vein");
            for q in LR {
                m.b(q * 1.4, 22.6, -2.8, 1.5, 1.3, 0.5, "bio_eye");
            }
            m.b(0.0, 20.4, -2.7, 2.4, 0.8, 0.4, "bio_teeth");
            m.b(0.0, 9.0, 1.0, 1.8, 11.4, 1.8, "bio_spine");
            for i in 0..3 {
                m.b(0.0, 16.4 - i as f32 * 2.6, 0.0, 5.4 - i as f32, 1.0, 3.0, "bio_rib");
            }
            if s.h(4) > 0.4 {
                m.r(-3.4, 14.6, -1.4, 1.0, 5.0, 1.0, [30.0, 0.0, 24.0], "bio_sinew", W);
                m.b(-4.6, 11.6, -2.8, 1.8, 1.8, 1.4, "bio_flesh");
            }
        });
    });
    m.drum(0.0, 4.6, 0.0, 7.0, 26.0, "bio_membrane", "bio_membrane", W);
    for i in 0..4 {
        m.quick(Motion::Rise { by: 24.0, every: 4.4 + i as f32 * 0.7, at: i as f32 * 0.27 }, [-3.0 + i as f32 * 2.2, 5.0, 2.0 - (i % 2) as f32 * 4.0], |m| m.t(-3.0 + i as f32 * 2.2, 5.0, 2.0 - (i % 2) as f32 * 4.0, 1.1, 1.1, 1.1, "ice", hx(0xFFD8B0)));
    }
    m.four(5.6, 5.6, |m, x, z| m.b(x, 4.0, z, 1.0, 27.0, 1.0, "bio_bone"));
    m.drum(0.0, 30.6, 0.0, 7.8, 2.6, "bio_plate", "bio_plate", W);
    m.b(0.0, 33.2, 0.0, 3.0, 3.0, 3.0, "bio_conduit");
    feed(m, [0.0, 36.0, 0.0], [7.0, 4.0, 5.4], 3.0, 1.0);
    m.b(0.0, 1.0, -8.8, 5.0, 1.6, 0.5, "bio_tag");
}

pub fn limb_crate(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 27.0, 2.0, 19.0, "rust_heavy");
    for q in LR {
        m.b(q * 13.4, 2.0, 0.0, 1.4, 9.0, 19.0, "rust_plate");
        m.b(0.0, 2.0, q * 9.2, 25.6, 9.0, 1.4, "rust_plate");
        m.b(q * 6.0, 6.0, -10.0, 4.0, 2.6, 0.3, "bio_tag");
    }
    m.b(0.0, 2.0, 0.0, 25.0, 5.6, 17.0, "ice");
    for i in 0..5 {
        let h = |k: i64| s.h(200 + i * 5 + k);
        let (x, z, a) = (-9.6 + i as f32 * 4.8, (h(0) - 0.5) * 5.0, (h(1) - 0.5) * 26.0);
        let t = ["bio_flesh", "wax", "hide", "wax", "bio_flesh"][i as usize];
        // forearms, sleeves of something, hands up
        m.r(x, 11.0, z, 2.9, 9.0, 2.7, [a * 0.5, 0.0, a], t, W);
        let (n, c) = f32::to_radians(-a).sin_cos();
        let (hx_, hy) = (x + n * 5.6, 11.0 + c * 5.6);
        m.r(hx_, hy + 0.8, z + a * 0.04, 3.4, 3.0, 1.8, [a * 0.5, 0.0, a], t, W);
        let fingers = |m: &mut M| {
            for k in 0..4 {
                m.r(hx_ + n * 2.6 + (k as f32 - 1.5) * 0.8 * c, hy + 3.2 + c * 0.4 - (k % 3) as f32 * 0.3, z + a * 0.05, 0.6, 2.4, 0.7, [a * 0.5, 0.0, a + (k as f32 - 1.5) * 6.0], t, W);
            }
        };
        if i == 2 {
            // one of them has not been told
            m.quick(Motion::Swing { axis: Vec3::X, by: 16.0, every: 3.4 }, [hx_, hy + 2.2, z], fingers);
        } else {
            fingers(m);
        }
        m.r(x - n * 3.8, 11.0 - c * 3.8, z, 3.3, 1.2, 3.1, [a * 0.5, 0.0, a], "bio_tag", W);
    }
}

pub fn cage(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 42.0, 2.6, 42.0, "rust_heavy");
    m.b(0.0, 2.6, 0.0, 9.0, 0.3, 9.0, "bio_grate");
    m.b(0.0, 58.0, 0.0, 42.0, 3.0, 42.0, "rust_heavy");
    m.four(19.6, 19.6, |m, x, z| {
        m.b(x, 2.6, z, 2.8, 55.6, 2.8, "bio_rib");
        m.b(x, 54.0, z, 4.0, 4.0, 4.0, "bio_bone");
    });
    let open = f < 0.5;
    for i in 1..8 {
        let v = -19.6 + i as f32 * 4.9;
        m.b(v, 2.6, 19.8, 1.1, 55.4, 1.1, "steel_dark");
        for q in LR {
            m.b(q * 19.8, 2.6, v, 1.1, 55.4, 1.1, "steel_dark");
        }
        if !open || !(-9.0..12.0).contains(&v) {
            m.b(v, 2.6, -19.8, 1.1, 55.4, 1.1, if (2..5).contains(&i) { "steel" } else { "steel_dark" });
        }
    }
    if open {
        for i in 0..5 {
            m.b(12.4 + 0.0, 3.0, -21.0 - i as f32 * 4.4, 1.1, 46.0, 1.1, "steel_dark");
        }
        for y in [3.0, 25.0, 48.0] {
            m.b(12.4, y, -30.0, 1.4, 1.4, 20.0, "steel_dark");
        }
    } else {
        m.b(12.0, 26.0, -20.8, 4.0, 5.0, 1.8, "brass");
    }
    // worn bright at the height of a mouth, and something to drink from
    m.b(-13.0, 30.0, 18.0, 3.0, 5.0, 3.0, "bio_conduit");
    m.b(-13.0, 27.6, 16.6, 1.4, 2.6, 1.4, "bio_flesh");
    m.quick(Motion::Fall { by: 24.0, every: 2.7, at: 0.4 }, [-13.0, 27.6, 16.4], |m| m.t(-13.0, 26.4, 16.4, 0.7, 1.0, 0.7, "ice", hx(0xF0C890)));
    m.r(4.0, 3.4, 6.0, 15.0, 0.9, 9.0, [0.0, 14.0, 0.0], "hay", W);
    m.quick(Motion::Swing { axis: Vec3::Z, by: 9.0, every: 2.2 }, [6.0, 58.0, 4.0], |m| {
        m.links(6.0, 38.0, 4.0, 20.0);
        m.b(6.0, 34.6, 4.0, 5.0, 3.4, 3.8, "leather");
    });
}

pub fn restraint(m: &mut M, _: &Look, f: f32) {
    let shut = f < 0.5;
    m.b(0.0, 0.0, 2.0, 20.0, 2.0, 24.0, "rust_heavy");
    m.drum(0.0, 2.0, 2.0, 4.0, 8.0, "bio_conduit", "bio_conduit", W);
    m.b(0.0, 10.0, 0.0, 17.0, 3.0, 16.0, "bio_plate");
    m.t(0.0, 13.0, -0.4, 14.0, 1.8, 14.0, "leather", hx(0x7A4A40));
    m.b(0.0, 10.4, 9.4, 3.0, 32.0, 3.0, "bio_spine");
    for i in 0..5 {
        m.r(0.0, 18.0 + i as f32 * 4.6, 7.4, 14.0 - (i % 2) as f32 * 2.0, 2.0, 2.4, [8.0, 0.0, 0.0], "bio_rib", W);
    }
    m.r(0.0, 26.0, 6.2, 10.0, 18.0, 1.4, [8.0, 0.0, 0.0], "leather", hx(0x7A4A40));
    // a rest for the head, that holds it
    m.b(0.0, 40.0, 9.0, 8.0, 7.0, 2.4, "bio_plate");
    for q in LR {
        m.moves(shut, Motion::Swing { axis: Vec3::Y, by: 5.0, every: 3.0 }, [q * 4.4, 43.0, 8.0], |m| {
            m.b(q * 4.6, 41.0, 5.4, 1.2, 4.6, 6.4, "bio_bone");
            m.b(q * 3.9, 42.4, 2.8, 1.0, 1.6, 1.2, "leather");
        });
        m.b(q * 9.8, 13.0, 1.0, 1.8, 7.0, 1.8, "bio_bone");
        m.b(q * 9.8, 19.6, -1.0, 4.0, 1.6, 15.0, "bio_plate");
        for z in [-6.4, 0.6] {
            // straps
            if shut {
                m.b(q * 9.8, 21.0, z, 4.8, 3.2, 2.0, "leather");
                m.b(q * 9.8, 24.0, z, 1.6, 0.7, 1.2, "brass");
            } else {
                m.r(q * 12.4, 20.4, z, 4.0, 0.7, 2.0, [0.0, 0.0, q * -30.0], "leather", W);
                m.r(q * 7.6, 22.4, z, 0.7, 3.4, 2.0, [0.0, 0.0, q * 20.0], "leather", W);
            }
        }
        m.b(q * 5.0, 0.8, -10.4, 5.0, 2.0, 5.0, "bio_plate");
        m.b(q * 5.0, 5.0, -8.6, 5.6, 1.6, 2.0, "leather");
    }
    m.b(0.0, 11.0, -8.4, 5.0, 3.0, 1.4, "bio_grate");
    feed(m, [8.0, 46.0, 10.0], [3.0, 39.0, 8.0], 2.0, 0.9);
    m.b(8.0, 44.0, 10.4, 3.0, 8.0, 3.0, "bio_sac");
    m.b(8.0, 20.0, 11.0, 1.0, 26.0, 1.0, "rust_heavy");
}

pub fn feeder(m: &mut M, _: &Look, f: f32) {
    let on = f < 0.5;
    m.b(0.0, 3.0, 5.0, 10.0, 18.0, 4.0, "bio_plate");
    for i in 0..4 {
        m.b(0.0, 4.4 + i as f32 * 4.4, 2.8, 8.0, 1.6, 1.0, "bio_rib");
    }
    m.quick(Motion::Breathe { by: 0.10, every: if on { 1.1 } else { 3.6 } }, [0.0, 19.0, 1.0], |m| {
        m.b(0.0, 15.0, 1.0, 7.0, 7.4, 6.0, "bio_sac");
        m.b(0.0, 21.8, 1.0, 3.0, 2.2, 3.0, "bio_conduit");
    });
    m.swag([0.0, 15.4, -1.0], [0.0, 10.0, -6.0], 1.0, 2.2, "bio_conduit", W);
    m.r(0.0, 8.8, -7.4, 3.2, 3.2, 3.0, [24.0, 0.0, 0.0], "bio_flesh", W);
    m.r(0.0, 7.8, -9.0, 1.8, 1.8, 1.6, [24.0, 0.0, 0.0], "bio_vein", W);
    m.quick(Motion::Fall { by: 7.0, every: if on { 0.4 } else { 2.2 }, at: 0.1 }, [0.0, 7.0, -9.6], |m| m.t(0.0, 6.0, -9.6, 0.8, 1.2, 0.8, "ice", hx(0xF0C890)));
    m.b(0.0, 0.0, -7.0, 8.0, 1.0, 6.0, "bio_grate");
    m.b(3.6, 9.0, 2.4, 2.4, 1.6, 0.4, "bio_tag");
}

pub fn alarm(m: &mut M, _: &Look, f: f32) {
    let on = f < 0.5;
    m.drum(0.0, 0.0, 0.0, 6.4, 3.0, "bio_plate", "bio_plate", W);
    m.b(0.0, 3.0, 0.0, 3.0, 34.0, 3.0, "bio_spine");
    for i in 0..5 {
        m.r(0.0, 8.0 + i as f32 * 6.0, -0.4, 6.0 - i as f32 * 0.6, 1.2, 4.2, [-8.0, 0.0, 0.0], "bio_rib", W);
    }
    // not a bell: a throat
    m.quick(Motion::Breathe { by: if on { 0.22 } else { 0.05 }, every: if on { 0.5 } else { 4.0 } }, [0.0, 43.0, 0.0], |m| {
        m.b(0.0, 37.0, 0.0, 9.0, 11.0, 8.0, "bio_choir");
        m.b(0.0, 38.4, -4.3, 6.4, 7.0, 1.0, "bio_flesh");
        m.b(0.0, 39.4, -4.9, 4.4, 4.6, 0.4, "asphalt");
        for q in LR {
            m.b(0.0, if q > 0.0 { 43.2 } else { 39.2 }, -5.0, 4.6, 1.0, 0.8, "bio_teeth");
        }
    });
    m.quick(Motion::Swing { axis: Vec3::X, by: if on { 20.0 } else { 2.0 }, every: if on { 0.3 } else { 2.6 } }, [0.0, 43.0, -4.6], |m| m.b(0.0, 40.4, -5.0, 0.9, 2.8, 0.8, "bio_sac"));
    m.b(0.0, 48.0, 0.0, 7.0, 2.0, 6.4, "bio_bone");
    m.quick(Motion::Flicker { on: if on { 0.5 } else { 0.9 } }, [0.0, 51.0, 0.0], |m| m.glow(0.0, 50.0, 0.0, 2.4, 2.4, 2.4, "lamp_warm", hx(0xFF6040)));
    feed(m, [0.0, 37.0, 3.0], [3.6, 3.0, 4.0], 2.0, 0.9);
}
