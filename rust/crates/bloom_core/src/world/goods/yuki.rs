//! Yukimori: everything is near the floor, folds away, and is worth looking at while it is out.

use super::*;

fn lacquer(s: &Look) -> &'static str {
    match s.tier { 0 => "grey_planks", 1 => "spruce_planks", 2 => "teak_planks", 3 => "red_lacquer", _ => "lacquer_gold" }
}

pub fn kotatsu(m: &mut M, s: &Look, f: f32) {
    // the table is warm underneath; nobody has ever got up from it willingly
    let c = s.cloth;
    let t = match s.tier { 0 | 1 => "patchwork", 2 => "cloth", _ => "damask" };
    let c = if s.tier <= 1 { W } else { c };
    for (w, y, h) in [(44.0, 0.0, 2.4), (40.0, 2.2, 3.0), (35.0, 5.0, 4.0), (31.0, 8.8, 2.4)] {
        m.t(0.0, y, 0.0, w, h, w, t, c.scale(0.86 + y * 0.012));
        m.r(0.0, y + h * 0.5, 0.0, w * 0.86, h * 0.98, w * 0.86, [0.0, 45.0, 0.0], t, c.scale(0.84 + y * 0.012));
    }
    m.b(0.0, 11.0, 0.0, 29.0, 1.8, 29.0, lacquer(s));
    m.b(0.0, 12.7, 0.0, 26.0, 0.3, 26.0, if s.tier >= 4 { "lacquer_gold" } else { "teak_planks" });
    if f > 0.5 {
        m.glow(0.0, 0.6, -22.1, 9.0, 1.2, 0.4, "ember", W);
    }
    m.t(17.0, 2.4, -17.0, 8.0, 0.4, 8.0, t, c.shift(0.06, 1.0, 0.0));
    if s.tier >= 1 {
        m.vessel(-6.0, 13.0, 5.0, 4.4, 2.6, "wicker", W, "wicker", 0.1);
        for (x, y, z) in [(-7.4, 13.6, 4.4), (-4.8, 13.6, 4.0), (-6.0, 13.6, 6.6), (-6.0, 15.4, 5.0)] {
            m.b(x, y, z, 2.4, 2.0, 2.4, "fruit_orange");
        }
    }
}

pub fn tansu(m: &mut M, s: &Look, f: f32) {
    // drawers going upstairs
    let w = lacquer(s);
    let t = if s.tier >= 3 { "gold" } else { "steel_dark" };
    for i in 0..4 {
        let h = 14.0 + i as f32 * 13.0;
        let x = 22.0 - i as f32 * 14.6;
        m.b(x, 0.0, 0.0, 14.4, h, 17.0, w);
        m.b(x, h - 0.1, -0.2, 14.9, 1.3, 17.8, s.wood2);
        let n = i + 1;
        for r in 0..n {
            let (y, dh) = (1.4 + r as f32 * 13.0, 11.0);
            if (r + i) % 3 == 2 {
                // a cupboard with a lattice
                m.b(x, y, -8.5, 12.4, dh, 0.7, "shoji");
                m.b(x, y, -8.9, 0.8, dh, 0.5, w);
            } else {
                let out = if f < 0.5 && i == 1 && r == 1 { 6.0 } else { 0.0 };
                for k in 0..2 {
                    let yy = y + k as f32 * 5.7;
                    let out = if k == 1 { out } else { 0.0 };
                    if out > 0.0 {
                        m.b(x, yy + 0.4, -11.0, 11.0, 3.6, 6.0, s.wood);
                        m.t(x, yy + 3.6, -11.0, 9.0, 1.0, 5.0, "damask", s.cloth);
                    }
                    m.b(x, yy, -8.6 - out, 12.4, 5.2, 0.8, s.wood2);
                    m.b(x, yy + 1.6, -9.2 - out, 3.0, 1.8, 0.4, t);
                    m.b(x, yy + 1.2, -9.6 - out, 2.2, 0.6, 0.5, t);
                }
            }
            for q in LR {
                m.b(x + q * 6.6, y - 0.8, -8.7, 1.4, 1.8, 0.9, t);
            }
        }
    }
}

pub fn byobu(m: &mut M, s: &Look, _: f32) {
    let n = 4;
    for i in 0..n {
        let a = if i % 2 == 0 { 22.0f32 } else { -22.0 };
        let (sn, cs) = a.to_radians().sin_cos();
        let x = (i as f32 - 1.5) * 16.6 * cs;
        let z = if i % 2 == 0 { 1.6 } else { -1.6 };
        m.r(x, 25.0, 0.0 + z * 0.4, 17.0, 50.0, 1.0, [0.0, a, 0.0], if s.tier >= 3 { "lacquer_gold" } else { s.wood }, W);
        let t = if s.tier >= 4 { "gold" } else if s.tier == 3 { "paper" } else { "plaster_cream" };
        m.r(x + sn * -0.5, 25.0, z * 0.4 - cs * 0.3, 15.0, 46.0, 1.0, [0.0, a, 0.0], t, if s.tier >= 4 { W } else { hx(0xF0E8D0) });
        let front = |k: f32| (x - sn * k, z * 0.4 - cs * k);
        // one picture across all of it: a pine, a crane, snow
        let (fx, fz) = front(1.0);
        if i == 0 || i == 1 {
            m.r(fx, 16.0 + i as f32 * 8.0, fz, 2.4, 30.0 - i as f32 * 8.0, 0.4, [0.0, a, if i == 0 { -10.0 } else { 26.0 }], "dark_log", W);
        }
        for k in 0..3 {
            let h = |j: i64| s.h(i as i64 * 12 + k * 3 + j);
            let y = 26.0 + h(0) * 16.0 - i as f32 * 2.6;
            m.r(fx + (h(1) - 0.5) * 7.0 * cs, y, fz - (h(1) - 0.5) * 7.0 * sn - 0.02 - k as f32 * 0.06, 6.0 + h(2) * 3.0, 2.6, 0.35, [0.0, a, 0.0], "veg_leaf", if s.tier >= 3 { hx(0x60A070) } else { hx(0x909890) });
        }
        if i == 3 {
            m.r(fx, 14.0, fz, 1.0, 9.0, 0.4, [0.0, a, 0.0], "steel_dark", W);
            m.r(fx, 20.0, fz, 6.0, 4.0, 0.4, [0.0, a, 14.0], "milk", W);
            m.r(fx + 3.4 * cs, 25.0, fz - 3.4 * sn, 1.0, 6.0, 0.4, [0.0, a, -20.0], "milk", W);
            m.r(fx + 4.6 * cs, 28.4, fz - 4.6 * sn, 1.4, 1.0, 0.5, [0.0, a, 0.0], "fruit_red", W);
        }
    }
}

pub fn hibachi(m: &mut M, s: &Look, f: f32) {
    if s.tier >= 3 {
        // a box of drawers with a fire in it
        m.b(0.0, 0.0, 0.0, 26.0, 12.0, 16.0, lacquer(s));
        for y in [1.4, 6.4] {
            m.drawer(8.0, y, -8.0, 8.0, 4.4);
        }
        m.b(-4.0, 11.8, 0.0, 17.0, 0.9, 14.6, "copper");
        m.b(-4.0, 12.0, 0.0, 14.6, 1.0, 12.4, "sand");
        m.b(9.0, 11.9, 0.0, 7.4, 1.0, 14.6, "teak_planks");
    } else {
        m.drum(0.0, 0.0, 0.0, 6.6, 2.0, "crackle", "crackle", hx(0x5A7A90));
        m.drum(-0.0, 2.0, 0.0, 9.0, 8.0, "crackle", "crackle", hx(0x5A7A90));
        m.drum(0.0, 10.0, 0.0, 9.6, 1.4, "crackle", "crackle", hx(0x6A8AA0));
        m.drum(0.0, 11.2, 0.0, 7.6, 0.6, "sand", "sand", W);
    }
    let (x, y) = if s.tier >= 3 { (-4.0, 13.0) } else { (0.0, 11.8) };
    for i in 0..4 {
        let a = i as f32 * 1.6;
        let (px, pz) = (x + a.sin() * 2.0, a.cos() * 2.0);
        if f > 0.05 { m.glow(px, y, pz, 2.4, 1.4, 2.0, "ember", W) } else { m.b(px, y, pz, 2.4, 1.4, 2.0, "steel_dark") }
    }
    // three-legged ring, and the kettle that never leaves it
    m.ring(3, 3.6, |m, a, b, _| m.b(x + a, y - 0.4, b, 0.7, 3.6, 0.7, "steel_dark"));
    m.drum(x, y + 3.0, 0.0, 4.0, 0.5, "steel_dark", "steel_dark", W);
    m.drum(x, y + 3.4, 0.0, 3.4, 4.0, "steel_dark", "steel_dark", W);
    m.drum(x, y + 7.2, 0.0, 2.0, 0.7, "steel_dark", "steel_dark", W);
    m.b(x, y + 7.8, 0.0, 0.9, 0.9, 0.9, "brass");
    m.bar([x - 3.0, y + 5.0, 0.0], [x - 5.2, y + 7.4, 0.0], 0.9, "steel_dark", W);
    for q in LR {
        m.bar([x + q * 2.6, y + 7.0, 0.0], [x + q * 1.6, y + 11.0, 0.0], 0.5, "steel_dark", W);
    }
    m.b(x, y + 10.8, 0.0, 3.8, 0.6, 0.6, "steel_dark");
    m.steam(x - 5.4, y + 7.6, 0.0, 1.0);
    for q in LR {
        m.bar([x + 4.0 + q * 0.4, y, 3.0], [x + 7.0, y + 7.0, 5.0 + q * 0.4], 0.45, "brushed", W);
    }
}

pub fn futon(m: &mut M, s: &Look, _: f32) {
    let c = if s.tier == 0 { hx(0x707A88) } else { s.cloth };
    m.b(0.0, 0.0, 0.0, 28.0, 1.0, 60.0, if s.tier == 0 { "rush" } else { "tatami" });
    m.t(0.0, 1.0, 0.0, 25.0, 2.6, 56.0, "cloth", hx(0xE8E2D2));
    if s.tier >= 1 {
        m.t(0.0, 3.4, 0.0, 24.0, 1.4, 55.0, "cloth", hx(0xF2EEE2));
    }
    let y = if s.tier >= 1 { 4.0 } else { 3.0 };
    m.t(0.0, y - 1.0, -8.0, 26.4, 3.6, 40.0, if s.tier == 0 { "patchwork" } else { "cloth" }, if s.tier == 0 { hx(0xA0A8B0) } else { c });
    m.t(0.0, y - 0.6, 12.6, 26.8, 3.8, 5.0, "cloth", hx(0xF2EEE2));
    m.tube([-6.4, y + 1.6, 22.0], [6.4, y + 1.6, 22.0], 1.8, "ticking", "ticking", W);
    if s.tier >= 2 {
        for i in 0..5 {
            let h = |k: i64| s.h(i * 3 + k);
            m.r((h(0) - 0.5) * 18.0, y + 2.65, -22.0 + h(1) * 26.0, 3.0, 0.15, 3.0, [0.0, 45.0, 0.0], "cloth", s.cloth2);
        }
    }
}

pub fn wide_futon(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 48.0, 1.0, 62.0, "tatami");
    for q in LR {
        // two pushed together, and one quilt over both
        m.t(q * 11.0, 1.0, 0.0, 21.6, 3.6, 57.0 - (q + 1.0) * 0.6, "cloth", hx(0xF0EADC));
        m.tube([q * 11.0 - 6.0, 6.0, 22.0], [q * 11.0 + 6.0, 6.0, 22.0], 1.8, "ticking", "ticking", W);
    }
    m.t(0.0, 3.0, -8.4, 45.0, 3.8, 41.0, "cloth", s.cloth);
    m.t(0.0, 3.4, 12.4, 45.4, 3.8, 5.0, "cloth", hx(0xF4EEE2));
    for i in 0..9 {
        let h = |k: i64| s.h(i * 3 + k);
        // cranes, or something that flies
        let (x, z) = ((h(0) - 0.5) * 36.0, -24.0 + h(1) * 30.0);
        for q in LR {
            m.r(x + q * 1.2, 6.9, z, 3.0, 0.14, 1.0, [0.0, q * 24.0, 0.0], "cloth", s.cloth2);
        }
    }
    if s.tier <= 1 {
        m.r(13.0, 6.9, -18.0, 8.0, 0.2, 7.0, [0.0, 12.0, 0.0], "patchwork", W);
    }
}

pub fn silk_futon(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 54.0, 1.2, 64.0, "tatami");
    for q in LR {
        m.t(q * 26.0, 0.1, 0.0, 2.4, 1.3, 64.0, "damask", s.cloth);
    }
    for i in 0..3 {
        // three mattresses: she can feel a pea through two
        m.t(0.0, 1.2 + i as f32 * 2.8, 0.0, 46.0 - i as f32 * 0.8, 2.7, 58.0 - i as f32, "damask", [s.cloth2, hx(0xF4EEE0), s.cloth2][i]);
    }
    m.t(0.0, 8.8, -9.0, 49.0, 3.4, 42.0, "damask", s.cloth);
    m.t(0.0, 9.2, -9.0, 41.0, 3.2, 34.0, "lacquer_gold", hx(0xFFE8E8));
    m.t(0.0, 9.4, 12.6, 49.6, 3.2, 5.0, "damask", hx(0xF8F2E6));
    for q in LR {
        m.tube([q * 4.0, 11.4, 22.0], [q * 19.0, 11.4, 22.0], 2.2, "gold", "damask", s.cloth);
        m.b(q * 24.4, 1.2, 28.0, 3.0, 1.0, 3.0, "lacquer_gold");
        m.b(q * 24.4, 2.2, 28.0, 2.4, 6.0, 2.4, "shoji");
        m.b(q * 24.4, 8.2, 28.0, 3.0, 0.8, 3.0, "lacquer_gold");
    }
    // a screen at the head against the draught
    m.b(0.0, 1.0, 31.0, 48.0, 19.0, 1.0, "gold");
    m.b(0.0, 19.6, 31.0, 50.0, 1.4, 1.8, "lacquer_gold");
    for q in LR {
        m.b(q * 24.4, 1.0, 31.0, 1.6, 20.0, 1.8, "lacquer_gold");
    }
    m.r(-8.0, 9.0, 30.2, 26.0, 2.0, 0.4, [0.0, 0.0, 14.0], "dark_log", W);
    for i in 0..6 {
        m.r(-18.0 + i as f32 * 5.6, 8.0 + i as f32 * 1.3 + s.h(i) * 3.0, 30.0, 3.4, 2.4, 0.4, [0.0, 0.0, 20.0], "fruit_red", hx(0xFFB8C8));
    }
}

pub fn tokonoma(m: &mut M, s: &Look, _: f32) {
    let w = if s.tier >= 3 { "dark_planks" } else { s.wood };
    m.b(0.0, 0.0, 0.0, 42.0, 5.0, 17.0, w);
    m.b(0.0, 5.0, 0.4, 38.0, 0.8, 15.0, "tatami");
    m.b(0.0, 5.0, 8.0, 42.0, 60.0, 1.0, "plaster_cream");
    m.b(-19.6, 5.0, -1.0, 3.0, 60.0, 3.0, "cherry_log");
    m.b(19.6, 5.0, -1.0, 2.6, 60.0, 2.6, w);
    m.b(0.0, 58.0, -1.0, 40.0, 4.0, 2.4, w);
    m.b(0.0, 64.0, 2.6, 43.0, 2.4, 12.0, w);
    // the scroll
    let art = if s.seed % 2 == 0 { "scroll_ink" } else { "scroll_word" };
    m.t(-3.0, 16.0, 7.2, 14.6, 40.0, 0.5, "damask", s.cloth);
    m.pic(-3.0, 24.0, 6.8, 11.6, 23.0, [0.0; 3], art, W);
    m.tube([-11.4, 16.0, 7.0], [5.4, 16.0, 7.0], 0.9, if s.tier >= 4 { "gold" } else { "bio_bone" }, "dark_planks", W);
    m.b(-3.0, 55.8, 7.0, 15.4, 0.9, 1.0, "dark_planks");
    for q in LR {
        m.bar([-3.0 + q * 5.0, 56.4, 7.0], [-3.0, 59.4, 7.0], 0.35, "rope", W);
    }
    // three stems: heaven, earth, whoever is looking
    m.b(9.6, 5.8, 1.0, 9.0, 1.2, 7.0, "lacquer_gold");
    m.vessel(9.6, 7.0, 1.0, 3.0, 5.0, "crackle", hx(0x8AB0A0), "water", 0.2);
    m.bar([9.6, 10.0, 1.0], [12.0, 32.0, 2.0], 0.7, "cherry_log", W);
    m.bar([9.6, 10.0, 1.0], [16.4, 20.0, 0.0], 0.6, "cherry_log", W);
    m.bar([9.6, 10.0, 1.0], [6.0, 16.0, -2.0], 0.5, "fruit_green", W);
    for (x, y, z) in [(11.6, 28.0, 1.6), (12.6, 31.4, 2.2), (10.6, 22.0, 1.0), (16.0, 19.0, 0.0), (14.0, 16.4, 0.6), (17.2, 20.6, 0.4)] {
        m.r(x, y, z, 2.2, 1.6, 2.2, [0.0, 45.0, 0.0], "fruit_red", hx(0xFFC0D0));
    }
    m.r(6.0, 16.0, -2.0, 3.0, 0.5, 3.0, [14.0, 30.0, 0.0], "veg_leaf", W);
    if s.tier >= 3 {
        m.vessel(-12.0, 5.8, -1.0, 2.2, 2.6, "brass", W, "sand", 0.9);
        m.steam(-12.0, 8.6, -1.0, 0.8);
    }
}

pub fn go_board(m: &mut M, s: &Look, f: f32) {
    m.four(6.0, 6.0, |m, x, z| {
        m.b(x, 0.0, z, 2.0, 1.6, 2.0, s.wood);
        m.b(x, 1.4, z, 3.0, 1.8, 3.0, s.wood);
    });
    m.b(0.0, 3.0, 0.0, 17.0, if s.tier >= 3 { 7.0 } else { 3.6 }, 17.0, "birch_planks");
    let y = if s.tier >= 3 { 10.0 } else { 6.6 };
    m.mat(0.0, y + 0.06, 0.0, 16.6, 16.6, 0.0, "goban", W);
    let n = if f < 0.5 { 30 } else { 18 };
    for i in 0..n {
        let h = |k: i64| s.h(i * 2 + k);
        let (a, b) = ((h(0) * 10.0).floor(), (h(1) * 10.0).floor());
        let (x, z) = ((a - 4.5) * 1.557, (b - 4.5) * 1.557);
        m.b(x, y + 0.05 + (i % 3) as f32 * 0.01, z, 1.3, 0.6, 1.3, if i % 2 == 0 { "steel_dark" } else { "milk" });
    }
    for (q, t) in [(-1.0, "steel_dark"), (1.0, "milk")] {
        m.vessel(q * 12.6, 0.0, -2.0, 2.8, 3.8, if s.tier >= 3 { "cherry_planks" } else { "teak_planks" }, W, t, 0.85);
        m.b(q * 12.6, 0.0, 4.0, 4.6, 0.9, 4.6, "teak_planks");
    }
}

pub fn zaisu(m: &mut M, s: &Look, _: f32) {
    let w = lacquer(s);
    m.b(0.0, 0.0, 0.0, 16.0, 1.4, 16.0, w);
    m.pad(0.0, 1.4, -0.6, 15.0, 2.6, 14.4, if s.tier >= 3 { "damask" } else { "cloth" }, s.cloth);
    m.r(0.0, 11.0, 8.6, 15.0, 19.0, 1.2, [14.0, 0.0, 0.0], w, W);
    m.r(0.0, 12.0, 7.6, 11.0, 12.0, 1.0, [14.0, 0.0, 0.0], if s.tier >= 3 { "damask" } else { "cloth" }, s.cloth);
    m.r(0.0, 20.6, 11.0, 17.0, 1.4, 1.8, [14.0, 0.0, 0.0], w, W);
    if s.tier >= 3 {
        m.b(12.0, 0.0, 0.0, 6.0, 1.0, 9.0, w);
        m.b(12.0, 1.0, 0.0, 1.6, 8.0, 7.0, w);
        m.pad(12.0, 9.0, 0.0, 4.6, 2.0, 11.0, "damask", s.cloth2);
    }
}

pub fn chabudai(m: &mut M, s: &Look, _: f32) {
    let w = lacquer(s);
    m.four(8.4, 8.4, |m, x, z| {
        m.bar([x * 1.1, 0.0, z * 1.1], [x, 8.6, z], 2.0, s.wood, W);
        if s.tier >= 2 {
            m.b(x * 1.1, 0.0, z * 1.1, 2.8, 1.0, 2.8, "brass");
        }
    });
    m.b(0.0, 7.0, 0.0, 17.0, 1.4, 1.4, s.wood);
    m.b(0.0, 7.05, 0.0, 1.4, 1.3, 17.0, s.wood);
    m.drum(0.0, 8.4, 0.0, 14.6, 1.8, w, w, W);
    m.drum(0.0, 8.8, 0.0, 14.9, 0.7, s.wood, s.wood, W);
    if s.tier == 0 {
        m.r(4.0, 10.3, -5.0, 8.0, 0.4, 5.0, [0.0, 20.0, 0.0], "crate", W);
        m.b(9.24, 0.0, 9.24, 3.4, 0.6, 3.0, "paper");
    }
}

pub fn andon(m: &mut M, s: &Look, f: f32) {
    let w = lacquer(s);
    m.b(0.0, 0.0, 0.0, 9.0, 1.4, 9.0, w);
    m.four(3.8, 3.8, |m, x, z| m.b(x, 1.4, z, 0.9, 15.0, 0.9, w));
    for y in [4.0, 15.4] {
        for q in LR {
            m.b(q * 3.8, y, 0.0, 0.7, 0.7, 7.0, w);
            m.b(0.0, y + 0.02, q * 3.8, 7.0, 0.66, 0.7, w);
        }
    }
    if f > 0.5 { m.glow(0.0, 4.4, 0.0, 6.8, 11.2, 6.8, "paper", hx(0xFFD890)) } else { m.t(0.0, 4.4, 0.0, 6.8, 11.2, 6.8, "paper", hx(0xE8DCC0)) }
    if s.tier >= 2 {
        m.r(0.6, 9.4, -3.55, 0.5, 6.0, 0.2, [0.0, 0.0, 24.0], "steel_dark", W);
        m.r(1.8, 11.0, -3.55, 2.4, 0.7, 0.2, [0.0, 0.0, 40.0], "steel_dark", W);
    }
    m.b(0.0, 16.4, 0.0, 9.0, 0.7, 1.0, w);
    m.bar([-3.8, 16.4, 0.0], [0.0, 20.0, 0.0], 0.6, w, W);
    m.bar([3.8, 16.4, 0.0], [0.0, 20.0, 0.0], 0.6, w, W);
}

pub fn irori(m: &mut M, s: &Look, f: f32) {
    // a square of ash in the floor, and the whole house hangs over it
    for q in LR {
        m.b(q * 17.0, 0.0, 0.0, 5.0, 3.0, 39.0, s.wood);
        m.b(0.0, 0.05, q * 17.0, 29.0, 2.9, 5.0, s.wood);
    }
    m.b(0.0, 0.0, 0.0, 29.4, 1.4, 29.4, "chalk");
    m.r(4.0, 1.7, 0.0, 14.0, 2.0, 2.0, [0.0, 14.0, 0.0], "birch_log", W);
    m.r(-3.0, 1.7, 4.0, 13.0, 2.0, 2.0, [0.0, 80.0, 0.0], "birch_log", W);
    m.r(-3.0, 1.7, -4.0, 12.0, 2.0, 2.0, [0.0, 130.0, 0.0], "birch_log", W);
    m.fire(0.0, 1.4, 0.0, 9.0, 7.0, f > 0.05);
    // the hook: a bamboo, a rod in it, a fish to say how high
    m.tube([0.0, 26.0, 0.0], [0.0, 88.0, 0.0], 1.2, "fruit_yellow", "birch_log", hx(0xE8D8A0));
    m.b(0.0, 14.6, 0.0, 0.7, 13.0, 0.7, "steel_dark");
    m.r(3.0, 34.0, 0.0, 11.0, 3.0, 1.8, [0.0, 0.0, 8.0], "teak_planks", W);
    m.r(9.0, 35.0, 0.0, 3.4, 3.4, 1.6, [0.0, 0.0, 53.0], "teak_planks", W);
    m.b(-1.6, 34.0, -1.0, 0.8, 0.8, 0.3, "steel_dark");
    m.quick(Motion::Swing { axis: Vec3::Z, by: 1.4, every: 4.6 }, [0.0, 26.0, 0.0], |m| {
        m.drum(0.0, 9.6, 0.0, 4.6, 4.6, "steel_dark", "steel_dark", W);
        m.drum(0.0, 14.0, 0.0, 4.9, 0.9, "teak_planks", "teak_planks", W);
        m.b(0.0, 14.8, 0.0, 1.8, 1.0, 1.8, "teak_planks");
        for q in LR {
            m.bar([q * 4.4, 13.0, 0.0], [0.0, 18.6, 0.0], 0.5, "steel_dark", W);
        }
    });
    m.steam(0.0, 16.0, 0.0, 1.8);
    for (i, a) in [40.0f32, 150.0, 220.0].into_iter().enumerate() {
        // fish on sticks round the fire
        let (q, c) = a.to_radians().sin_cos();
        m.bar([q * 10.0, 1.2, c * 10.0], [q * 7.4, 10.0, c * 7.4], 0.4, "birch_planks", W);
        m.r(q * 8.4, 6.4, c * 8.4, 1.4, 6.0, 2.0, [-c * 16.0, a, q * 16.0], "fish", if i == 1 { hx(0xD8B090) } else { W });
    }
}

pub fn koto(m: &mut M, s: &Look, _: f32) {
    for x in [-22.0, 20.0] {
        m.b(x, 0.0, 0.0, 2.0, 6.0, 8.6, lacquer(s));
    }
    m.b(0.0, 6.0, 0.0, 56.0, 2.4, 9.0, "cherry_planks");
    m.b(0.0, 8.2, 0.0, 55.4, 0.9, 7.4, "teak_planks");
    for q in LR {
        m.b(q * 27.4, 6.2, 0.0, 1.8, 3.6, 9.4, if s.tier >= 4 { "lacquer_gold" } else { "dark_planks" });
        m.b(q * 23.6, 9.0, 0.0, 0.8, 1.0, 8.0, "bio_bone");
    }
    for i in 0..9 {
        let z = -3.4 + i as f32 * 0.85;
        m.b(0.0, 10.4, z, 48.0, 0.14, 0.14, "wax");
        m.r(-14.0 + i as f32 * 3.6, 9.7, z, 0.6, 1.6, 0.8, [0.0; 3], "bio_bone", W);
    }
    m.t(24.6, 9.2, 0.0, 3.4, 1.0, 7.0, "damask", s.cloth);
}

pub fn flute(m: &mut M, s: &Look, _: f32) {
    m.tube([-7.0, 1.0, 0.0], [6.0, 1.0, 0.0], 0.8, "steel_dark", "birch_log", hx(0xF0D090));
    m.tube([5.4, 1.0, 0.0], [8.0, 1.5, 0.0], 1.1, "steel_dark", "birch_log", hx(0xD0A860));
    for x in [-5.0, -1.4, 2.6] {
        m.b(x, 0.1, 0.0, 0.5, 1.9, 1.9, "red_lacquer");
    }
    for x in [-3.4, -0.4, 0.8, 1.8] {
        m.b(x, 1.75, 0.0, 0.5, 0.2, 0.5, "steel_dark");
    }
    if s.tier >= 2 {
        m.bar([4.0, 0.6, 0.6], [5.0, 0.2, 3.0], 0.4, "cloth", s.cloth);
        m.b(5.2, 0.0, 3.8, 0.9, 0.6, 1.8, "wool");
    }
}

pub fn whisked_tea(m: &mut M, s: &Look, f: f32) {
    let c = s.one(1, &[hx(0x3A3438), hx(0xA0705A), hx(0x8A9A90)]);
    m.vessel(0.0, 0.0, 0.0, 3.3, 3.4, "crackle", c, "fruit_green", f * 0.8);
    if f > 0.3 {
        m.b(0.3, 2.8, 0.2, 2.6, 0.3, 2.4, "veg_leaf");
    }
    m.b(0.0, 1.0, -3.35, 1.4, 1.6, 0.3, "gold");
    if s.tier >= 2 {
        m.drum(5.4, 0.0, -1.0, 1.4, 2.0, "hay", "hay", W);
        m.drum(5.4, 2.0, -1.0, 0.9, 2.0, "birch_planks", "birch_planks", W);
        m.r(4.6, 0.3, 3.0, 0.6, 0.3, 5.0, [0.0, 60.0, 0.0], "birch_planks", W);
    }
    if f > 0.4 {
        m.steam(0.0, 3.6, 0.0, 0.9);
    }
}
pub fn sake_set(m: &mut M, s: &Look, f: f32) {
    let c = s.one(1, &[hx(0xF0F0F0), hx(0x708AA8), hx(0xC8B8A0)]);
    m.b(0.0, 0.0, 0.0, 9.0, 0.6, 6.4, lacquer(s));
    m.drum(-1.6, 0.6, 0.0, 1.8, 3.4, "crackle", "crackle", c);
    m.drum(-1.6, 4.0, 0.0, 1.1, 1.6, "crackle", "crackle", c);
    m.drum(-1.6, 5.4, 0.0, 1.5, 0.6, "crackle", "crackle", c);
    m.vessel(2.2, 0.6, -1.4, 1.1, 1.2, "crackle", c, "water", f);
    m.vessel(2.4, 0.6, 1.6, 1.1, 1.2, "crackle", c, "water", if f > 0.5 { 0.9 } else { 0.0 });
    m.r(-1.6, 2.4, -1.85, 1.0, 1.6, 0.2, [0.0; 3], "steel_dark", W);
}
pub fn rice_balls(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 11.0, 0.5, 6.0, "birch_planks");
    m.r(-1.0, 0.7, 0.0, 9.0, 0.3, 4.6, [0.0, 6.0, 0.0], "veg_leaf", hx(0x80A070));
    let n = (3.0 * f).ceil() as i32;
    for i in 0..n {
        let x = -3.2 + i as f32 * 3.1;
        m.b(x, 0.8, 0.0, 2.8, 1.4, 2.0, "milk");
        m.b(x, 2.1, 0.0, 1.9, 0.9, 1.9, "milk");
        m.b(x, 2.9, 0.0, 1.0, 0.5, 1.8, "milk");
        m.b(x, 0.75, 0.0, 1.4, 1.6, 2.2, "steel_dark");
    }
    m.b(4.6, 0.5, 1.4, 1.4, 0.7, 1.6, "fruit_yellow");
}
pub fn dango(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 12.0, 0.5, 5.0, "crackle");
    for (k, z) in [(-1.0f32, -1.1), (1.0, 1.1)] {
        m.r(1.0, 1.4, z, 11.0, 0.35, 0.35, [0.0, k * 4.0, 0.0], "birch_planks", W);
        let n = (3.0 * f).ceil() as i32;
        for i in 0..n {
            let t = ["plaster_pink", "milk", "fruit_green"][i as usize];
            m.r(-3.0 + i as f32 * 2.0, 1.5, z + k * 0.14 * (i as f32 - 1.0), 1.8, 1.8, 1.8, [0.0, 20.0, 10.0], t, if i == 2 { hx(0xD0F0C0) } else { W });
        }
    }
}
pub fn kamidana(m: &mut M, s: &Look, f: f32) {
    let w = if s.tier >= 3 { "birch_planks" } else { s.wood };
    m.b(0.0, 0.0, 0.0, 28.0, 1.4, 11.0, w);
    for q in LR {
        m.bar([q * 10.0, -5.0, 4.6], [q * 10.0, 0.4, -2.0], 1.2, w, W);
        m.b(q * 10.0, -5.6, 5.0, 1.4, 6.0, 1.0, w);
    }
    m.b(0.0, 1.4, 1.4, 12.0, 8.0, 5.0, w);
    m.b(0.0, 2.0, -1.3, 4.6, 6.0, 0.4, "shoji");
    for q in LR {
        m.r(q * 4.2, 11.4, 1.0, 9.6, 1.2, 8.4, [0.0, 0.0, q * -24.0], "roof_wood", W);
        m.r(q * 1.2, 14.6, -2.0, 0.7, 4.0, 0.7, [0.0, 0.0, q * -34.0], w, W);
        m.candle(q * 9.4, 1.4, -2.6, 1.0, 2.6, f > 0.5);
        m.vessel(q * 12.0, 1.4, 1.0, 1.1, 2.4, "ceramic", W, "water", 0.2);
        m.r(q * 12.0, 6.0, 1.0, 2.4, 5.0, 2.4, [0.0, 45.0, 0.0], "veg_leaf", W);
    }
    // straw rope, and paper folded like lightning
    m.tube([-12.0, 14.0, -4.0], [12.0, 14.0, -4.0], 1.1, "hay", "rope", W);
    m.b(-12.4, 13.0, -3.0, 1.0, 1.4, 5.0, w);
    m.b(12.4, 13.0, -3.0, 1.0, 1.4, 5.0, w);
    m.b(0.0, 13.0, 4.6, 27.0, 1.6, 1.2, w);
    m.b(-12.4, 1.4, 4.6, 1.2, 12.0, 1.2, w);
    m.b(12.4, 1.4, 4.6, 1.2, 12.0, 1.2, w);
    m.b(-12.4, 13.02, 1.0, 1.0, 1.3, 8.0, w);
    m.b(12.4, 13.02, 1.0, 1.0, 1.3, 8.0, w);
    for x in [-6.4, 6.4] {
        for i in 0..3 {
            m.r(x + if i % 2 == 0 { 0.5 } else { -0.5 }, 12.2 - i as f32 * 1.7, -4.2, 1.6, 2.0, 0.2, [0.0, 0.0, if i % 2 == 0 { 20.0 } else { -20.0 }], "milk", W);
        }
    }
    m.vessel(-3.0, 1.4, -3.6, 1.2, 1.0, "ceramic", W, "milk", 0.9);
    m.vessel(3.0, 1.4, -3.6, 1.2, 1.0, "ceramic", W, "ore_salt", 0.9);
}
pub fn sandal_rack(m: &mut M, s: &Look, f: f32) {
    let w = lacquer(s);
    for q in LR {
        m.b(q * 14.4, 0.0, 0.0, 1.4, 22.0, 11.0, w);
    }
    let n = if s.tier == 0 { 2 } else { 3 };
    for r in 0..n {
        let y = 1.0 + r as f32 * 20.0 / (n - 1).max(1) as f32 * 0.5;
        m.b(0.0, y, 0.0, 28.0, 1.0, 10.4, s.wood2);
        for i in 0..3 {
            if s.h((r * 3 + i) as i64) > 0.25 && !(f < 0.5 && r == 0 && i == 1) {
                for q in LR {
                    let x = -9.0 + i as f32 * 9.0 + q * 1.8;
                    m.b(x, y + 2.2, 0.0, 2.8, 0.7, 7.4, "birch_planks");
                    for z in [-1.8, 1.8] {
                        m.b(x, y + 1.0, z, 2.6, 1.3, 0.9, "birch_planks");
                    }
                    m.r(x - 0.6, y + 3.2, -0.6, 0.5, 0.5, 3.6, [-16.0, 24.0, 0.0], "cloth", [s.cloth, hx(0x303038), hx(0xC04040)][i]);
                    m.r(x + 0.6, y + 3.2, -0.6, 0.5, 0.5, 3.6, [-16.0, -24.0, 0.0], "cloth", [s.cloth, hx(0x303038), hx(0xC04040)][i]);
                }
            }
        }
    }
    m.b(0.0, 21.6, 0.0, 30.4, 1.2, 11.8, w);
    if s.tier >= 2 {
        m.vessel(8.0, 22.8, 0.0, 2.4, 4.0, "crackle", hx(0x90B0A0), "water", 0.1);
        m.bar([7.6, 23.4, 0.0], [10.0, 33.0, 1.0], 0.5, "cherry_log", W);
        m.b(10.0, 32.0, 1.0, 2.0, 1.6, 2.0, "plaster_pink");
    }
}
pub fn daruma(m: &mut M, s: &Look, f: f32) {
    let _ = s;
    m.drum(0.0, 0.0, 0.0, 2.6, 1.0, "red_lacquer", "red_lacquer", W);
    m.drum(0.0, 1.0, 0.0, 3.4, 3.4, "red_lacquer", "red_lacquer", W);
    m.drum(0.0, 4.4, 0.0, 2.8, 2.0, "red_lacquer", "red_lacquer", W);
    m.drum(0.0, 6.4, 0.0, 1.8, 0.8, "red_lacquer", "red_lacquer", W);
    m.b(0.0, 3.0, -3.1, 4.4, 3.0, 0.8, "milk");
    for q in LR {
        m.b(q * 1.1, 4.0, -3.6, 1.3, 1.2, 0.3, "ceramic");
        m.r(q * 1.2, 5.6, -3.6, 1.8, 0.6, 0.5, [0.0, 0.0, q * -14.0], "steel_dark", W);
        // one eye when the wish is made, the other when it comes true
        if q < 0.0 || f < 0.5 {
            m.b(q * 1.1, 4.2, -3.8, 0.7, 0.8, 0.2, "steel_dark");
        }
    }
    m.b(0.0, 3.2, -3.6, 1.6, 0.4, 0.3, "steel_dark");
    m.b(0.0, 1.6, -3.5, 1.2, 1.2, 0.3, "gold");
}
pub fn snow_cloak(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 36.0, 0.8, 12.0, 1.8, 1.4, s.wood);
    m.b(0.0, 36.2, -1.0, 1.2, 1.2, 3.4, s.wood);
    for (i, (y, w, h)) in [(24.0, 14.0, 12.0), (15.0, 17.0, 12.0), (5.0, 19.0, 13.0)].into_iter().enumerate() {
        m.across(9, w, |m, k, x| m.r(x, y + h * 0.5, 0.2 - (2 - i) as f32 * 0.4 + (k % 2) as f32 * 0.3, w / 8.6, h + s.h(k as i64) * 2.0, 1.2, [3.0, 0.0, (k as f32 - 4.0) * -1.6], "hay", if k % 2 == 0 { W } else { hx(0xE0C890) }));
    }
    m.b(0.0, 34.6, -0.6, 7.0, 1.8, 2.6, "rope");
    m.r(0.0, 38.4, -1.4, 13.0, 1.4, 13.0, [-68.0, 0.0, 0.0], "thatch", W);
    m.r(0.0, 38.6, -2.4, 6.0, 1.8, 6.0, [-68.0, 0.0, 0.0], "thatch", W);
}
pub fn ofuro(m: &mut M, s: &Look, f: f32) {
    let w = if s.tier >= 3 { "cherry_planks" } else { "birch_planks" };
    m.b(0.0, 0.0, 0.0, 36.0, 2.0, 40.0, "field_stone");
    for q in LR {
        m.b(q * 15.6, 2.0, 0.0, 2.4, 20.0, 36.0, w);
        m.b(0.0, 2.0, q * 16.8, 29.0, 20.0, 2.4, w);
        m.b(q * 15.6, 21.8, 0.0, 3.4, 1.4, 37.4, w);
        m.b(0.0, 21.82, q * 16.8, 28.0, 1.36, 3.4, w);
        m.b(q * 16.9, 6.0, 0.0, 0.5, 1.2, 36.4, if s.tier >= 3 { "brass" } else { "rope" });
    }
    m.b(0.0, 2.0, 0.0, 29.0, 2.0, 31.4, w);
    m.t(0.0, 4.0, 0.0, 28.8, if f < 0.5 { 16.4 } else { 15.0 }, 31.2, "ice", hx(0xA0D8D8));
    m.b(0.0, 21.0, 11.0, 28.8, 0.9, 7.0, w);
    m.b(-6.0, 21.9, 11.0, 6.0, 1.0, 4.0, "cloth");
    m.vessel(8.0, 21.9, 11.0, 2.6, 3.0, "birch_planks", W, "water", 0.1);
    m.b(0.0, 8.0, 17.8, 3.0, 24.0, 1.8, "fruit_green");
    m.tube([0.0, 31.0, 18.0], [0.0, 27.4, 11.0], 1.2, "steel_dark", "birch_log", hx(0xC8D890));
    m.runs(0.0, 27.6, if f < 0.5 { 20.0 } else { 19.0 }, 10.4, 1.2, f < 0.5);
    for (i, (x, z)) in [(-6.0, -6.0), (5.0, 2.0), (0.0, -11.0)].into_iter().enumerate() {
        m.b(x, if f < 0.5 { 20.2 } else { 18.8 }, z, 2.6, 0.9, 2.6, ["fruit_yellow", "fruit_orange", "fruit_yellow"][i]);
    }
    m.steam(-5.0, 21.0, -5.0, 3.0);
    m.steam(5.0, 21.0, 2.0, 3.0);
    m.b(-16.0, 0.0, -24.0, 8.0, 5.0, 6.0, w);
    m.vessel(-6.0, 0.0, -23.0, 4.0, 5.0, "birch_planks", W, "water", 0.6);
}
