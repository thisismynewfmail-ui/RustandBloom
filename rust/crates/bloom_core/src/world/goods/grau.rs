//! Grauholt: black oak, black iron, black bread. Everything has a point on it.

use super::*;

/// Somebody's arms: a field, and what is on it.
fn blazon(m: &mut M, x: f32, y: f32, z: f32, w: f32, s: &Look, k: i64) {
    let h = w * 1.2;
    let (a, b) = s.one(k, &[(hx(0x8A2A30), hx(0xE0C060)), (hx(0x2A3A6A), hx(0xE8E8F0)), (hx(0x2E5A3A), hx(0xE0C060)), (hx(0x2A2A30), hx(0xC04040))]);
    m.t(x, y + h * 0.34, z, w, h * 0.66, 1.0, "cloth", a);
    m.r(x, y + h * 0.36, z, w * 0.72, w * 0.72, 0.98, [0.0, 0.0, 45.0], "cloth", a);
    match k % 4 {
        0 => {
            m.t(x, y + h * 0.2, z - 0.6, w * 0.2, h * 0.76, 0.4, "cloth", b);
            m.t(x, y + h * 0.56, z - 0.62, w * 0.9, w * 0.2, 0.4, "cloth", b);
        }
        1 => for i in 0..3 { m.r(x + (i as f32 - 1.0) * w * 0.28, y + h * (0.66 - (i % 2) as f32 * 0.3), z - 0.6, w * 0.2, w * 0.2, 0.4, [0.0, 0.0, 45.0], "cloth", b); },
        2 => for q in LR { m.r(x + q * w * 0.17, y + h * 0.56, z - 0.6, w * 0.16, w * 0.62, 0.4, [0.0, 0.0, q * 45.0], "cloth", b); },
        _ => {
            // an eagle, or a crow, or a man with his arms out
            m.t(x, y + h * 0.34, z - 0.6, w * 0.22, h * 0.44, 0.4, "cloth", b);
            m.t(x, y + h * 0.76, z - 0.6, w * 0.16, w * 0.16, 0.4, "cloth", b);
            for q in LR {
                m.r(x + q * w * 0.24, y + h * 0.62, z - 0.6, w * 0.36, w * 0.18, 0.4, [0.0, 0.0, q * 26.0], "cloth", b);
            }
        }
    }
}

pub fn trestle(m: &mut M, s: &Look, _: f32) {
    let w = s.wood;
    let l = 60.0;
    for q in LR {
        for p in LR {
            m.bar([q * (l * 0.36), 0.0, p * 10.4], [q * (l * 0.36), 20.4, p * 5.0], 2.8, w, W);
        }
        m.b(q * l * 0.36, 0.0, 0.0, 3.4, 2.4, 25.0, w);
        m.b(q * l * 0.36, 19.0, 0.0, 3.6, 2.4, 22.0, w);
        m.b(q * l * 0.36, 8.0, 0.0, 2.6, 2.4, 14.0, w);
    }
    m.b(0.0, 8.2, 0.0, l * 0.72, 2.2, 2.4, w);
    if s.tier >= 2 {
        // wedges hold it; it comes apart when the duke moves on
        for q in LR {
            m.b(q * (l * 0.36 + 2.6), 7.4, 0.0, 1.2, 4.0, 1.4, s.wood2);
        }
    }
    let n = 4;
    for i in 0..n {
        let z = (i as f32 - 1.5) * 6.6;
        let k = if s.tier == 0 { s.h(i) * 3.0 } else { 0.0 };
        m.b(k - 1.0, 21.4 + (i % 2) as f32 * 0.15, z, l - k, 2.2, 6.3, s.wood2);
    }
    if s.tier >= 3 {
        for q in LR {
            m.b(q * (l * 0.5 - 0.4), 21.0, 0.0, 1.4, 3.0, 27.4, "steel_dark");
            for z in [-9.0, 0.0, 9.0] {
                m.b(q * (l * 0.5 + 0.4), 22.0, z, 0.6, 1.2, 1.2, "steel");
            }
        }
        m.t(0.0, 23.7, 0.0, l + 1.8, 0.35, 9.0, "velvet", s.cloth);
    }
    for i in 0..5 {
        // knives have been here
        m.r((s.h(10 + i) - 0.5) * 48.0, 23.72, (s.h(20 + i) - 0.5) * 20.0, 4.0, 0.15, 0.4, [0.0, s.h(30 + i) * 180.0, 0.0], "dark_log", W);
    }
}

pub fn high_settle(m: &mut M, s: &Look, f: f32) {
    let w = s.wood;
    m.b(0.0, 0.0, 0.4, 47.0, 2.0, 16.0, w);
    m.b(0.0, 2.0, 1.0, 45.0, 10.0, 14.0, s.panel);
    if f < 0.5 {
        m.r(0.0, 17.0, 6.0, 44.0, 11.0, 1.4, [-16.0, 0.0, 0.0], s.wood2, W);
    } else {
        m.b(0.0, 12.0, 0.0, 46.0, 1.8, 16.6, s.wood2);
    }
    m.b(0.0, 13.0, 7.6, 45.0, 41.0, 1.6, s.panel);
    m.across(5, 42.0, |m, _, x| {
        // linenfold below, an arch above
        for k in 0..4 {
            m.b(x - 2.7 + k as f32 * 1.8, 16.0, 6.6, 0.9, 16.0, 0.6, s.wood2);
        }
        m.b(x, 35.0, 6.6, 6.6, 9.0, 0.5, s.wood);
        for q in LR {
            m.bar([x + q * 3.0, 43.4, 6.4], [x, 48.6, 6.4], 1.1, s.wood2, W);
            m.b(x + q * 3.0, 35.0, 6.4, 1.0, 8.6, 0.8, s.wood2);
        }
    });
    m.b(0.0, 53.0, 4.4, 47.0, 2.4, 9.0, w);
    for q in LR {
        m.b(q * 22.6, 2.0, 1.0, 2.6, 24.0, 14.6, w);
        m.b(q * 22.6, 25.6, -0.4, 3.4, 1.8, 17.0, s.wood2);
        m.b(q * 22.6, 13.0, 6.6, 3.0, 43.0, 4.0, w);
        m.finial(q * 22.6, 56.0, 6.0, 3.0);
        m.b(q * 22.6, 27.4, -7.4, 2.4, 3.0, 2.4, if s.tier >= 3 { "gold" } else { "steel_dark" });
    }
    if s.tier >= 2 {
        m.across(8, 44.0, |m, _, x| m.b(x, 55.4, 4.4, 1.6, 2.2, 1.6, w));
    }
    if s.tier >= 3 && f >= 0.5 {
        m.pad(0.0, 13.8, -0.6, 41.0, 1.8, 13.0, "velvet", s.cloth);
        blazon(m, 0.0, 36.0, 5.8, 6.0, s, 1);
    }
}

pub fn kneeler(m: &mut M, s: &Look, _: f32) {
    let w = s.wood;
    m.b(0.0, 0.0, -1.0, 20.0, 3.4, 22.0, w);
    if s.tier >= 2 {
        m.pad(0.0, 3.4, -5.0, 16.0, 2.4, 10.0, "velvet", s.cloth);
    } else {
        // two hollows, worn by knees
        for q in LR {
            m.b(q * 4.0, 3.3, -5.0, 4.6, 0.3, 6.0, "dark_log");
        }
    }
    for q in LR {
        m.b(q * 9.0, 3.4, 5.4, 2.0, 25.0, 9.0, s.panel);
        m.b(q * 9.0, 3.4, 5.0, 2.6, 3.0, 10.0, w);
    }
    m.b(0.0, 3.4, 9.0, 16.0, 25.0, 1.4, s.panel);
    for q in LR {
        m.bar([q * 6.0, 18.0, 8.0], [0.0, 25.4, 8.0], 1.2, s.wood2, W);
        m.b(q * 6.0, 8.0, 8.0, 1.2, 10.4, 0.9, s.wood2);
    }
    m.b(0.0, 14.0, 7.8, 1.2, 9.0, 0.9, "steel_dark");
    m.b(0.0, 19.0, 7.8, 5.0, 1.2, 0.9, "steel_dark");
    m.r(0.0, 29.4, 4.6, 22.0, 1.8, 13.0, [16.0, 0.0, 0.0], s.wood2, W);
    m.r(0.0, 27.8, -1.9, 22.0, 1.4, 1.2, [16.0, 0.0, 0.0], w, W);
    m.r(-1.0, 31.2, 4.6, 12.0, 1.0, 8.4, [16.0, 0.0, 0.0], "paper", W);
    m.r(-1.0, 30.7, 4.6, 13.0, 0.5, 9.2, [16.0, 0.0, 0.0], "leather", hx(0x806060));
    if s.tier >= 3 {
        m.candle(8.6, 31.6, 8.0, 1.8, 6.0, true);
        m.r(8.6, 31.4, 8.0, 3.0, 0.8, 3.0, [16.0, 0.0, 0.0], "steel_dark", W);
    }
}

pub fn plague_mask(m: &mut M, s: &Look, _: f32) {
    m.drum(0.0, 0.0, 0.0, 5.6, 1.6, s.wood, s.wood, W);
    m.b(0.0, 1.6, 0.0, 1.8, 26.0, 1.8, s.wood);
    m.r(0.0, 26.0, 0.0, 15.0, 1.6, 1.6, [0.0; 3], s.wood, W);
    // the coat, waxed; whoever wore it is not in it
    let c = hx(0x605850);
    m.t(0.0, 8.0, 0.4, 13.0, 19.0, 7.0, "leather", c);
    m.t(0.0, 2.6, 0.4, 15.0, 6.4, 8.6, "leather", c.scale(0.88));
    for q in LR {
        m.r(q * 8.0, 19.0, 0.0, 4.0, 15.0, 4.6, [0.0, 0.0, q * 9.0], "leather", c.scale(0.94));
        m.t(q * 9.4, 9.0, 0.0, 3.2, 4.0, 3.6, "leather", hx(0x3A3230));
    }
    m.t(0.0, 25.4, 0.0, 10.0, 2.4, 7.4, "leather", c.scale(0.8));
    m.t(0.0, 28.0, 0.2, 7.0, 7.4, 7.0, "leather", hx(0xC8B090));
    // the beak: rosemary, vinegar, hope
    m.r(0.0, 30.6, -5.0, 4.0, 3.6, 5.4, [-14.0, 0.0, 0.0], "leather", hx(0xC8B090));
    m.r(0.0, 28.8, -9.6, 2.6, 2.4, 6.4, [-26.0, 0.0, 0.0], "leather", hx(0xB8A080));
    m.r(0.0, 26.6, -13.2, 1.4, 1.4, 3.0, [-38.0, 0.0, 0.0], "leather", hx(0xA08868));
    for q in LR {
        m.wheel([q * 2.0, 32.6, -3.5], 1.5, 8, 0.7, 0.7, 0, "brass");
        m.b(q * 2.0, 31.7, -3.4, 2.0, 1.9, 0.5, "glass_dark");
        m.b(q * 1.4, 28.4, -8.6, 0.4, 0.5, 0.5, "steel_dark");
    }
    m.t(0.0, 35.2, 0.2, 14.0, 1.0, 14.0, "velvet", hx(0x2A2624));
    m.t(0.0, 36.2, 0.4, 7.6, 4.4, 7.6, "velvet", hx(0x2A2624));
    m.bar([11.0, 0.0, -5.0], [9.6, 24.0, -2.6], 1.0, "birch_planks", W);
    if s.tier >= 3 {
        m.t(0.0, 36.6, 0.4, 7.9, 1.2, 7.9, "cloth", s.cloth);
        m.b(9.5, 24.0, -2.5, 2.0, 2.4, 2.0, "brushed");
    }
}

pub fn iron_maiden(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 24.0, 3.0, 18.0, "deep_cobble");
    m.b(0.0, 3.0, 4.6, 19.0, 46.0, 7.0, "rust_plate");
    for q in LR {
        m.b(q * 9.6, 3.0, 2.0, 1.8, 46.0, 10.0, "rust_heavy");
    }
    m.b(0.0, 3.4, 0.9, 16.6, 45.0, 0.6, "steel_dark");
    let spikes = |m: &mut M, x: f32, z: f32, way: f32| {
        for r in 0..6 {
            for c in 0..2 {
                m.r(x + (c as f32 - 0.5) * 3.6, 10.0 + r as f32 * 6.2, z, 0.9, 0.9, 3.6, [0.0, 0.0, 45.0], if (r + c) % 3 == 0 { "rust_heavy" } else { "steel_dark" }, W);
                m.b(x + (c as f32 - 0.5) * 3.6, 9.7 + r as f32 * 6.2, z + way * 2.4, 0.5, 0.5, 1.4, "brushed");
            }
        }
    };
    if f < 0.5 {
        // open
        for q in LR {
            m.b(q * 10.4, 3.0, -9.0, 1.6, 45.0, 12.0, "rust_plate");
            for r in 0..6 {
                m.b(q * 8.6, 9.6 + r as f32 * 6.2, -8.0 - (r % 2) as f32 * 3.0, 3.0, 0.9, 0.9, "steel_dark");
            }
        }
        spikes(m, 0.0, -1.0, -1.0);
        m.b(0.0, 3.0, -1.4, 13.0, 0.3, 3.4, "fruit_red");
    } else {
        for q in LR {
            m.b(q * 4.7, 3.0, -3.6, 9.0, 45.0, 2.0, "rust_plate");
            for y in [9.0, 24.0, 39.0] {
                m.b(q * 5.0, y, -4.9, 9.6, 2.0, 0.8, "steel_dark");
                m.b(q * 9.0, y - 0.6, -4.6, 1.8, 3.2, 2.0, "steel_dark");
            }
        }
        m.b(0.0, 22.0, -5.6, 4.0, 5.0, 1.0, "steel_dark");
        m.b(0.0, 23.0, -6.3, 1.0, 1.6, 0.5, "brass");
        m.b(0.0, 3.05, -6.6, 5.0, 0.2, 4.0, "wine");
    }
    // she smiles
    m.b(0.0, 49.0, 0.6, 12.0, 12.0, 11.0, "rust_plate");
    m.b(0.0, 60.6, 0.8, 14.0, 2.4, 13.0, "rust_heavy");
    m.b(0.0, 48.6, 0.6, 14.0, 1.6, 12.6, "rust_heavy");
    for q in LR {
        m.b(q * 2.6, 55.4, -5.1, 2.6, 1.2, 0.6, "steel_dark");
        m.r(q * 2.0, 52.0, -5.1, 2.6, 0.7, 0.6, [0.0, 0.0, q * 18.0], "steel_dark", W);
    }
    m.b(0.0, 53.0, -5.6, 1.2, 2.8, 1.2, "rust_heavy");
}

pub fn pillory(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 28.0, 3.0, 20.0, s.wood);
    m.b(0.0, 3.0, 2.0, 4.0, 43.0, 4.0, "oak_log");
    for q in LR {
        m.bar([q * 9.0, 3.0, 2.0], [q * 1.4, 18.0, 2.0], 2.0, s.wood, W);
    }
    // the lower board, the upper board, and what comes through them
    for (y, h) in [(40.0, 5.6), (46.2, 5.6)] {
        m.b(0.0, y, -0.4, 40.0, h, 2.6, s.wood2);
        for q in LR {
            m.b(q * 19.0, y, -0.4, 1.8, h, 3.2, "rust_plate");
        }
    }
    m.b(0.0, 43.0, -1.9, 7.6, 6.4, 0.6, "steel_dark");
    for q in LR {
        m.b(q * 12.0, 44.4, -1.9, 3.6, 3.4, 0.6, "steel_dark");
    }
    m.b(19.6, 44.0, -2.4, 3.0, 4.4, 1.6, "rust_plate");
    m.r(0.0, 34.0, -0.8, 12.0, 8.0, 0.4, [0.0, 0.0, 3.0], "playbill", W);
    for i in 0..5 {
        m.r((s.h(i) - 0.5) * 22.0, 3.8, -6.0 - s.h(9 + i) * 3.0, 2.4, 1.8, 2.4, [0.0, s.h(20 + i) * 90.0, 14.0], ["fruit_red", "veg_leaf", "crumb"][i as usize % 3], hx(0xA09070));
    }
    m.r(6.0, 41.4, -2.0, 4.0, 3.0, 0.5, [0.0, 0.0, 30.0], "fruit_red", hx(0xC08070));
}

pub fn bridle(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 8.0, 1.4, 8.0, "dark_planks");
    m.b(0.0, 1.4, 0.4, 5.6, 9.0, 6.0, "stone");
    // for whoever talked
    m.b(0.0, 4.4, 0.4, 6.4, 1.2, 6.8, "rust_plate");
    m.b(0.0, 8.0, 0.4, 6.4, 1.2, 6.8, "rust_plate");
    m.b(0.0, 1.8, -3.1, 1.2, 9.4, 0.7, "rust_plate");
    m.b(0.0, 10.4, 0.4, 1.2, 0.7, 6.8, "rust_plate");
    for q in LR {
        m.b(q * 3.3, 4.4, 0.4, 0.7, 4.6, 1.4, "rust_plate");
        m.b(q * 1.4, 6.4, -3.0, 1.0, 1.0, 0.4, "steel_dark");
        m.r(q * 3.4, 10.0, 0.0, 1.0, 4.0, 1.0, [0.0, 0.0, q * -30.0], "rust_heavy", W);
    }
    m.b(0.0, 3.0, -3.5, 2.6, 1.6, 1.0, "rust_heavy");
    m.b(0.0, 3.2, -4.4, 1.0, 0.8, 1.4, "steel_dark");
    m.links(0.0, 0.2, -5.2, 3.2);
    m.b(0.0, 2.4, -5.0, 1.6, 1.0, 1.0, "rust_plate");
}

pub fn heraldic_screen(m: &mut M, s: &Look, _: f32) {
    let n = 3;
    for i in 0..n {
        let q = i as f32 - 1.0;
        let a = if i % 2 == 0 { 16.0 } else { -16.0 };
        let (x, z) = (q * 19.0, if i % 2 == 0 { 1.6 } else { -1.6 });
        let (sn, cs) = (a as f32).to_radians().sin_cos();
        for e in LR {
            m.r(x + e * 9.4 * cs, 26.0, z - e * 9.4 * sn, 1.8, 52.0, 1.8, [0.0, a, 0.0], s.wood, W);
            m.finial(x + e * 9.4 * cs, 52.0, z - e * 9.4 * sn, 1.8);
        }
        m.r(x, 28.0, z, 17.4, 42.0, 0.8, [0.0, a, 0.0], "velvet", s.cloth);
        for y in [5.4, 50.0] {
            m.r(x, y, z, 17.4, 1.8, 1.6, [0.0, a, 0.0], s.wood, W);
        }
        m.r(x, 28.0, z, 13.0, 34.0, 1.2, [0.0, a, 0.0], "damask", s.cloth.scale(0.8));
        m.r(x, 48.0, z, 15.0, 2.0, 1.3, [0.0, a, 0.0], if s.tier >= 3 { "gold" } else { "steel_dark" }, W);
        m.r(x, 7.6, z, 15.0, 2.0, 1.3, [0.0, a, 0.0], if s.tier >= 3 { "gold" } else { "steel_dark" }, W);
        blazon(m, x, 21.0, z - 1.8, 9.0, s, i + 1);
    }
}

pub fn skull_candle(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 6.0, 0.8, 6.4, "leather");
    m.b(0.0, 0.8, 0.0, 4.0, 1.6, 4.6, "bio_bone");
    m.b(0.0, 2.2, 0.2, 5.0, 3.6, 5.4, "bio_bone");
    m.b(0.0, 5.6, 0.4, 4.0, 0.7, 4.4, "bio_bone");
    for q in LR {
        m.b(q * 1.2, 3.4, -2.6, 1.4, 1.4, 0.5, "steel_dark");
        m.b(q * 2.3, 2.4, -0.6, 0.8, 1.0, 2.6, "bio_bone");
    }
    m.b(0.0, 2.5, -2.6, 0.7, 0.8, 0.4, "steel_dark");
    m.across(4, 2.8, |m, _, x| m.b(x, 1.0, -2.4, 0.5, 1.0, 0.4, "milk"));
    m.candle(0.4, 6.2, 0.6, 1.8, 2.6, f > 0.5);
    m.b(1.8, 4.2, -1.4, 0.7, 2.4, 0.7, "wax");
    m.b(-0.6, 5.2, -1.9, 0.8, 1.6, 0.8, "wax");
    m.b(2.4, 3.4, 1.6, 0.7, 3.0, 0.8, "wax");
}

pub fn gargoyle(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier >= 4 { "marble" } else { "gothic_trim" };
    m.b(0.0, 0.0, 5.0, 12.0, 20.0, 2.0, t);
    m.b(0.0, 17.0, 2.0, 15.0, 2.4, 8.0, t);
    // it has been carrying that shelf since the wall was built
    m.r(0.0, 9.0, 1.0, 8.0, 9.0, 6.6, [-14.0, 0.0, 0.0], t, W);
    m.r(0.0, 13.0, -4.6, 6.0, 5.4, 6.0, [10.0, 0.0, 0.0], t, W);
    m.r(0.0, 11.0, -7.6, 4.4, 2.4, 3.4, [10.0, 0.0, 0.0], t, W);
    m.r(0.0, 9.0, -6.8, 3.6, 1.0, 3.6, [-12.0, 0.0, 0.0], t, W);
    for q in LR {
        m.b(q * 1.4, 13.6, -7.7, 1.2, 0.9, 0.5, "steel_dark");
        m.r(q * 3.0, 16.0, -3.4, 1.2, 4.4, 1.2, [-24.0, 0.0, q * -28.0], t, W);
        m.r(q * 7.6, 11.4, 2.0, 7.4, 9.0, 0.9, [0.0, q * 24.0, q * 22.0], t, W);
        m.bar([q * 3.4, 9.0, -1.0], [q * 4.4, 3.0, -3.4], 2.2, t, W);
        m.b(q * 4.4, 1.4, -4.0, 2.6, 1.8, 3.4, t);
        m.across(2, 2.0, |m, _, x| m.b(x + q * 0.6, 10.2, -8.9, 0.5, 1.2, 0.5, "bio_bone"));
    }
    m.bar([0.0, 4.4, 2.6], [3.0, 0.8, -1.0], 1.2, t, W);
}

pub fn triptych(m: &mut M, s: &Look, f: f32) {
    let g = if s.tier >= 3 { "gold" } else { s.wood };
    m.b(0.0, 0.0, 0.6, 20.0, 1.6, 4.0, s.wood);
    m.framed(0.0, 1.6, 1.8, 17.0, 22.0, 1.4, "saint", g);
    m.b(0.0, 1.8, 2.0, 16.6, 21.4, 0.8, s.wood);
    if f < 0.5 {
        for q in LR {
            m.b(q * 4.2, 1.8, -0.4, 8.2, 21.4, 0.9, s.wood);
            m.pic(q * 4.2, 4.0, -0.95, 6.4, 17.0, [0.0; 3], "art_face", hx(0x909090));
        }
    } else {
        for q in LR {
            m.r(q * 12.6, 12.4, -1.0, 8.4, 21.4, 0.9, [0.0, q * 24.0, 0.0], g, W);
            m.pic(q * 12.4, 3.6, -1.6, 6.6, 17.6, [0.0, q * 24.0, 0.0], if q > 0.0 { "tapestry" } else { "art_face" }, W);
        }
    }
    for q in LR {
        m.bar([q * 8.0, 23.4, 1.6], [0.0, 29.0, 1.6], 1.4, g, W);
    }
    m.b(0.0, 23.0, 1.8, 8.0, 3.4, 0.8, s.wood);
    m.b(0.0, 28.6, 1.6, 0.9, 3.4, 0.9, g);
    if s.tier >= 2 {
        for q in LR {
            m.candle(q * 6.6, 1.6, -0.8, 1.0, 2.6, true);
        }
    }
}

pub fn servants_bells(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 8.0, 0.8, 38.0, 6.0, 1.2, s.wood);
    m.across(5, 35.0, |m, i, x| {
        m.b(x, 9.0, 0.0, 5.0, 1.8, 0.4, "paper");
        m.b(x, 9.5, -0.3, 3.4, 0.6, 0.2, "steel_dark");
        m.r(x, 13.0, -1.4, 0.7, 0.7, 4.0, [20.0, 0.0, 0.0], "steel_dark", W);
        let bell = |m: &mut M| {
            m.b(x, 7.4, -3.0, 0.5, 5.0, 0.5, "brushed");
            m.r(x, 7.6, -3.0, 2.2, 0.5, 2.2, [0.0, 0.0, 0.0], "brushed", W);
            m.drum(x, 4.8, -3.0, 1.4, 1.2, "brass", "brass", W);
            m.drum(x, 3.0, -3.0, 1.9, 1.8, "brass", "brass", W);
            m.b(x, 2.4, -3.0, 0.7, 0.8, 0.7, "steel_dark");
        };
        // the third one rings by itself. That room has been shut for years
        if i == 2 || f < 0.5 {
            m.quick(Motion::Swing { axis: Vec3::Z, by: if f < 0.5 { 20.0 } else { 5.0 }, every: 0.7 }, [x, 12.4, -3.0], bell);
        } else {
            bell(m);
        }
    });
    m.b(0.0, 14.0, 0.8, 40.0, 1.2, 1.8, s.wood2);
}

pub fn hourglass(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier >= 3 { "gold" } else if s.tier >= 2 { "brass" } else { s.wood };
    for y in [0.0, 11.0] {
        m.drum(0.0, y, 0.0, 3.4, 1.0, t, t, W);
    }
    m.ring(3, 2.9, |m, x, z, _| {
        m.b(x, 1.0, z, 0.7, 10.0, 0.7, t);
        m.b(x, 5.4, z, 1.2, 1.2, 1.2, t);
    });
    m.drum(0.0, 1.0, 0.0, 1.9, 1.6, "sand", "sand", W);
    m.b(0.0, 2.6, 0.0, 1.4, 0.7, 1.4, "sand");
    m.b(0.0, 7.4, 0.0, 2.6, 1.8, 2.6, "sand");
    m.b(0.0, 1.0, 0.0, 4.4, 3.8, 4.4, "glass");
    m.b(0.0, 4.8, 0.0, 1.6, 1.8, 1.6, "glass");
    m.b(0.0, 6.6, 0.0, 4.4, 4.4, 4.4, "glass");
    for i in 0..3 {
        m.quick(Motion::Fall { by: 3.6, every: 0.7, at: i as f32 / 3.0 }, [0.0, 6.8, 0.0], |m| m.b(0.0, 6.5, 0.0, 0.3, 0.6, 0.3, "sand"));
    }
}

pub fn leeches(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 2.8, 1.0, "porcelain", "porcelain", W);
    m.drum(0.0, 1.0, 0.0, 3.4, 5.0, "porcelain", "porcelain", W);
    m.drum(0.0, 6.0, 0.0, 2.6, 1.0, "porcelain", "porcelain", W);
    m.b(0.0, 2.4, -3.45, 4.0, 1.8, 0.3, "paper");
    m.b(0.0, 2.9, -3.65, 2.8, 0.7, 0.2, "steel_dark");
    m.drum(0.0, 6.6, 0.0, 2.2, 0.4, "tea", "tea", W);
    m.t(0.0, 7.0, 0.0, 6.0, 0.4, 6.0, "sackcloth", W);
    m.drum(0.0, 6.2, 0.0, 2.9, 0.5, "rope", "rope", W);
    if f > 0.1 {
        m.quick(Motion::Breathe { by: 0.22, every: 2.4 }, [2.8, 4.4, -1.8], |m| {
            m.r(2.9, 4.6, -1.9, 0.9, 2.6, 0.9, [0.0, 20.0, 12.0], "leather", hx(0x504048));
            m.r(3.1, 6.0, -1.8, 0.6, 0.8, 0.6, [0.0, 20.0, 30.0], "leather", hx(0x705050));
        });
        m.r(-3.0, 0.4, -3.4, 2.4, 0.7, 0.8, [0.0, 30.0, 0.0], "leather", hx(0x504048));
    }
    let _ = s;
}

pub fn black_bread(m: &mut M, _: &Look, f: f32) {
    let k = f.max(0.3);
    let x = (1.0 - k) * -4.4;
    m.b(x, 0.0, 0.0, 9.0 * k, 4.0, 5.4, "coffee");
    m.b(x, 3.8, 0.0, 8.0 * k, 0.9, 4.4, "coffee");
    m.b(x, 4.6, 0.0, 6.4 * k, 0.2, 3.0, "milk");
    if f < 0.95 {
        m.b(x + 4.5 * k, 0.2, 0.0, 0.3, 3.8, 4.8, "cooked");
        m.r(5.6, 0.5, 0.0, 1.0, 3.8, 4.8, [0.0, 0.0, 78.0], "cooked", W);
    }
    m.r(x, 4.85, 0.0, 1.0, 0.15, 3.6, [0.0, 30.0, 0.0], "coarse_dirt", W);
}
pub fn blood_sausage(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 12.0, 0.7, 7.0, "dark_planks");
    let c = hx(0x70404A);
    let n = (4.0 * f).ceil() as i32;
    for i in 0..n {
        let a = i as f32 * 32.0 - 48.0;
        let (s, k) = a.to_radians().sin_cos();
        m.r(s * 3.8, 1.7, 2.6 - k * 3.6, 3.0, 2.0, 2.0, [0.0, -a, 0.0], "leather", c);
    }
    if f < 0.95 {
        m.r(4.6, 1.3, 1.4, 0.6, 1.9, 1.9, [0.0, 40.0, 70.0], "wine", W);
        m.r(4.6, 1.5, 1.4, 0.3, 0.9, 0.9, [0.0, 40.0, 70.0], "milk", W);
    }
    m.b(-4.6, 0.7, -2.0, 2.4, 1.2, 2.0, "fruit_yellow");
    m.r(0.6, 1.0, -2.6, 6.0, 0.3, 0.8, [0.0, 10.0, 0.0], "brushed", W);
}
pub fn ale_horn(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "gold" } else { "steel_dark" };
    for q in LR {
        m.bar([-2.0, 0.0, q * 1.8], [-1.4, 3.4, q * 0.8], 0.6, t, W);
        m.bar([2.4, 0.0, q * 1.8], [2.0, 4.2, q * 1.0], 0.6, t, W);
    }
    m.bar([-5.4, 3.4, 0.0], [-2.0, 3.6, 0.0], 1.4, "bio_bone", hx(0xB09870));
    m.bar([-2.2, 3.5, 0.0], [1.4, 5.0, 0.0], 2.2, "bio_bone", hx(0xD8C8A0));
    m.bar([1.0, 4.8, 0.0], [3.6, 7.6, 0.0], 3.0, "bio_bone", W);
    m.bar([3.3, 7.3, 0.0], [3.9, 8.0, 0.0], 3.5, t, W);
    m.bar([-5.8, 3.3, 0.0], [-5.0, 3.4, 0.0], 1.8, t, W);
    m.r(4.1, 8.3, 0.0, 2.6, 0.4, 2.6, [0.0, 0.0, -42.0], if f > 0.04 { "coffee" } else { "steel_dark" }, W);
    if f > 0.6 {
        m.r(4.3, 8.6, 0.0, 2.4, 0.6, 2.4, [0.0, 0.0, -42.0], "wool", W);
    }
}
pub fn positive_organ(m: &mut M, s: &Look, f: f32) {
    let g = "gold";
    m.b(0.0, 0.0, 0.0, 42.0, 3.0, 20.0, s.wood);
    m.b(0.0, 3.0, 1.0, 40.0, 24.0, 17.0, s.panel);
    m.across(3, 38.0, |m, _, x| {
        m.b(x, 5.0, -7.8, 10.6, 18.0, 0.6, s.wood2);
        for q in LR {
            m.bar([x + q * 4.0, 15.0, -8.3], [x, 21.4, -8.3], 1.0, g, W);
        }
    });
    m.b(0.0, 26.0, -6.0, 41.0, 2.0, 10.0, s.wood);
    m.b(0.0, 27.9, -8.0, 33.0, 0.9, 5.6, "piano");
    m.b(0.0, 27.0, 4.0, 41.0, 5.0, 11.0, s.wood);
    // pipes, tall in the towers and small between
    for i in 0..15 {
        let k = i as f32 - 7.0;
        let tower = [0, 1, 2, 6, 7, 8, 12, 13, 14].contains(&i);
        let h = if tower { 32.0 - ((i % 6) as f32 - 1.0).abs() * 3.4 } else { 16.0 + ((i as f32 - 7.0).abs() - 3.0).abs() * 1.4 };
        let r = if tower { 1.25 } else { 0.9 };
        m.tube([k * 2.7, 32.0, 2.0], [k * 2.7, 32.0 + h, 2.0], r, "steel_dark", "brushed", W);
        m.b(k * 2.7, 35.0, 0.6, r * 1.2, 1.6, 0.5, "steel_dark");
    }
    m.b(0.0, 32.0, 8.0, 41.0, 34.0, 2.0, s.wood);
    for x in [-16.2, 0.0, 16.2] {
        for q in LR {
            m.b(x + q * 4.2, 32.0, 1.6, 1.4, 36.0, 3.4, s.wood);
            m.bar([x + q * 4.2, 67.0, 1.6], [x, 74.0, 1.6], 1.8, g, W);
        }
        m.finial(x, 73.0, 1.6, 2.4);
    }
    if f < 0.5 {
        for i in 0..4 {
            m.b(-9.0 + i as f32 * 5.0, 28.4, -8.0, 0.9, 0.3, 5.7, "steel_dark");
        }
    }
    m.r(0.0, 36.0, -2.0, 16.0, 10.0, 0.6, [-14.0, 0.0, 0.0], s.wood2, W);
    m.pic(0.0, 31.6, -2.5, 14.0, 8.6, [-14.0, 0.0, 0.0], "stave", W);
}
pub fn antler_wheel(m: &mut M, s: &Look, f: f32) {
    m.links(0.0, 12.0, 0.0, 12.0);
    m.drum(0.0, 9.6, 0.0, 2.4, 3.0, "steel_dark", "steel_dark", W);
    let n = if s.tier >= 3 { 8 } else { 5 };
    m.ring(n, 1.0, |m, x, z, _| {
        // shed, or taken
        m.bar([x * 1.6, 10.4, z * 1.6], [x * 9.0, 7.6, z * 9.0], 1.5, "bio_bone", W);
        m.bar([x * 8.6, 7.8, z * 8.6], [x * 14.4, 11.4, z * 14.4], 1.3, "bio_bone", W);
        m.bar([x * 7.0, 8.2, z * 7.0], [x * 8.4 - z * 3.4, 13.4, z * 8.4 + x * 3.4], 0.9, "bio_bone", W);
        m.bar([x * 11.0, 9.2, z * 11.0], [x * 11.6 + z * 3.0, 14.4, z * 11.6 - x * 3.0], 0.9, "bio_bone", W);
        m.b(x * 14.4, 11.0, z * 14.4, 2.8, 0.9, 2.8, if s.tier >= 3 { "gold" } else { "steel_dark" });
        m.candle(x * 14.4, 11.8, z * 14.4, 1.4, 3.4, f > 0.5);
    });
    m.b(0.0, 7.0, 0.0, 5.0, 3.0, 5.4, "bio_bone");
    m.b(0.0, 4.6, -1.6, 3.4, 3.0, 5.0, "bio_bone");
    for q in LR {
        m.b(q * 1.6, 7.6, -2.8, 1.2, 1.2, 0.5, "steel_dark");
    }
}
pub fn raven(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 9.0, 1.6, 7.0, s.wood);
    m.r(0.0, 3.6, 0.4, 10.0, 2.4, 2.4, [0.0, 14.0, 8.0], "dead_log", W);
    m.bar([-2.0, 1.4, 0.4], [-2.4, 3.4, 0.6], 1.4, "dead_log", W);
    let c = hx(0x34343E);
    for q in LR {
        m.b(q * 1.0, 4.6, 0.2, 0.5, 1.8, 0.5, "steel_dark");
    }
    m.r(0.0, 8.4, 0.6, 4.4, 5.0, 6.6, [-28.0, 0.0, 0.0], "plume", c);
    m.r(0.0, 6.0, 5.0, 3.0, 1.0, 6.0, [-22.0, 0.0, 0.0], "plume", c.scale(0.8));
    for q in LR {
        m.r(q * 2.3, 8.0, 1.6, 0.9, 4.0, 7.0, [-26.0, 0.0, q * 6.0], "plume", c.scale(0.9));
    }
    m.r(0.0, 11.2, -1.4, 3.2, 3.0, 3.2, [-10.0, 0.0, 0.0], "plume", c);
    // stuffed. It is a good piece of work: the head seems to follow one about
    m.quick(Motion::Watch { by: 80.0, slow: 14.0 }, [0.0, 13.0, -1.8], |m| {
        m.t(0.0, 12.2, -2.0, 3.0, 2.8, 3.2, "plume", c);
        m.r(0.0, 13.2, -4.6, 1.1, 1.2, 3.0, [8.0, 0.0, 0.0], "steel_dark", W);
        for q in LR {
            m.b(q * 1.5, 13.6, -2.8, 0.3, 0.6, 0.6, "fruit_yellow");
        }
    });
    if s.tier >= 3 {
        m.b(0.0, 0.4, -3.6, 5.0, 0.9, 0.3, "gold");
    }
}
pub fn chained_book(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 1.0, 16.0, 2.4, 13.0, s.wood);
    m.b(0.0, 2.4, 1.0, 5.0, 23.0, 5.0, s.wood);
    for q in LR {
        m.bar([q * 6.6, 2.0, 1.0], [q * 1.6, 11.0, 1.0], 1.8, s.wood, W);
        m.bar([q * 2.0, 20.0, 1.0], [q * 7.6, 26.0, 1.0], 1.6, s.wood, W);
    }
    m.r(0.0, 28.0, 0.4, 21.0, 1.8, 15.0, [22.0, 0.0, 0.0], s.wood2, W);
    m.r(0.0, 24.6, -7.0, 21.0, 2.0, 1.2, [22.0, 0.0, 0.0], s.wood, W);
    if f < 0.5 {
        for q in LR {
            m.r(q * 5.2, 30.0, 0.0, 9.8, 1.4, 12.0, [22.0, 0.0, q * -3.0], "ledger_page", W);
        }
        m.r(0.0, 29.2, 0.2, 21.0, 0.6, 12.8, [22.0, 0.0, 0.0], "leather", hx(0x805048));
    } else {
        m.r(0.0, 30.4, 0.0, 12.0, 3.0, 11.6, [22.0, 0.0, 0.0], "paper", W);
        m.r(0.0, 32.2, -0.6, 12.8, 0.8, 12.4, [22.0, 0.0, 0.0], "leather", hx(0x805048));
        m.r(0.0, 28.9, 0.6, 12.8, 0.6, 12.4, [22.0, 0.0, 0.0], "leather", hx(0x805048));
        m.r(0.0, 32.8, -0.8, 3.0, 0.6, 3.0, [22.0, 45.0, 0.0], if s.tier >= 3 { "gold" } else { "steel_dark" }, W);
        for q in LR {
            for p in LR {
                m.r(q * 5.2, 32.6 + p * 2.0, -0.7 + p * 5.0, 1.8, 0.8, 1.8, [22.0, 0.0, 0.0], "steel_dark", W);
            }
        }
    }
    // it is not the reader they were afraid of losing
    m.swag([6.4, 29.0, 4.0], [9.0, 16.0, 3.0], 1.0, 0.9, "steel_dark", W);
    m.swag([9.0, 16.0, 3.0], [2.4, 8.0, 2.0], 3.0, 0.9, "steel_dark", W);
    m.b(3.2, 7.0, 1.4, 1.8, 2.4, 1.8, "rust_plate");
}
pub fn vigil_lamp(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "gold" } else { "steel_dark" };
    m.b(0.0, 32.0, 0.0, 3.0, 2.0, 3.0, t);
    m.ring(3, 1.0, |m, x, z, _| m.bar([x * 3.0, 11.0, z * 3.0], [x * 0.5, 32.4, z * 0.5], 0.5, "steel_dark", W));
    m.drum(0.0, 10.0, 0.0, 3.6, 1.4, t, t, W);
    m.drum(0.0, 8.4, 0.0, 2.8, 1.6, t, t, W);
    m.drum(0.0, 6.0, 0.0, 1.8, 2.4, t, t, W);
    m.r(0.0, 5.0, 0.0, 1.8, 2.6, 1.8, [0.0, 45.0, 0.0], t, W);
    m.b(0.0, 1.0, 0.0, 0.7, 3.4, 0.7, t);
    if f > 0.5 {
        m.glow(0.0, 11.4, 0.0, 3.6, 5.6, 3.6, "ice", hx(0xFF3020));
        m.flame(0.0, 12.0, 0.0, 1.0, true);
    } else {
        m.t(0.0, 11.4, 0.0, 3.6, 5.6, 3.6, "ice", hx(0x801810));
    }
    m.ring(4, 2.6, |m, x, z, _| m.b(x, 11.2, z, 0.6, 6.4, 0.6, t));
    m.drum(0.0, 17.2, 0.0, 3.0, 0.8, t, t, W);
}
