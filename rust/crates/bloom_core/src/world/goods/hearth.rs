//! Hearthvale: what a farm needs, made at home, mended often, and painted when there was time.

use super::*;

/// The timber gets better, and then it gets painted.
fn painted(s: &Look) -> (&'static str, Rgb) {
    match s.tier { 0 => ("grey_planks", W), 1 => (s.wood, W), 2 => ("oak_planks", W), 3 => ("peel", hx(0x8FB0A0)), _ => ("panel_white", hx(0x7AA8B8)) }
}

pub fn dough_trough(m: &mut M, s: &Look, f: f32) {
    let w = s.wood;
    for q in LR {
        m.bar([q * 12.0, 0.0, -6.4], [q * 10.6, 14.0, -3.4], 2.2, w, W);
        m.bar([q * 12.0, 0.0, 6.4], [q * 10.6, 14.0, 3.4], 2.2, w, W);
        m.b(q * 12.0, 5.0, 0.0, 1.4, 1.6, 11.0, w);
        m.r(0.0, 17.0, q * 7.0, 32.0, 8.0, 1.4, [q * 18.0, 0.0, 0.0], s.wood2, W);
        m.r(q * 15.4, 17.0, 0.0, 1.4, 8.0, 13.0, [0.0, 0.0, q * -10.0], s.wood2, W);
    }
    m.b(0.0, 5.2, 0.0, 23.0, 1.2, 1.4, w);
    m.b(0.0, 12.8, 0.0, 28.0, 1.4, 10.6, s.wood2);
    // it has been working all night
    m.t(-2.0, 14.0, 0.0, 22.0, 5.4, 9.6, "milk", hx(0xF4E8CC));
    m.r(-3.0, 19.6, 0.4, 16.0, 2.6, 8.0, [0.0, 4.0, 2.0], "milk", hx(0xF8EED4));
    m.r(6.0, 19.0, -1.0, 7.0, 2.0, 6.0, [0.0, -12.0, -4.0], "milk", hx(0xF0E2C4));
    if s.tier >= 2 {
        m.r(4.0, 21.6, 0.0, 20.0, 0.6, 15.0, [3.0, 0.0, -2.0], if s.tier >= 3 { "gingham" } else { "cloth" }, hx(0xF0E8D8));
    }
    m.r(-9.6, 21.2, -1.0, 2.0, 1.0, 5.0, [0.0, 22.0, 2.0], "birch_planks", W);
    m.r(11.6, 21.4, 2.0, 1.4, 1.4, 14.0, [0.0, 16.0, 0.0], "birch_planks", W);
    if f < 0.5 {
        m.ring(5, 3.0, |m, x, z, a| m.r(8.0 + x, 22.0, z, 3.4, 2.8, 3.0, [0.0, a, 0.0], "milk", hx(0xF4E8CC)));
    }
}

pub fn butter_churn(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 6.2, 9.0, s.wood, "barrel", W);
    m.drum(0.0, 9.0, 0.0, 5.2, 9.0, s.wood, "barrel", W);
    m.drum(0.0, 18.0, 0.0, 4.4, 5.0, s.wood, "barrel", W);
    for y in [2.0, 11.0, 20.0] {
        m.drum(0.0, y, 0.0, 6.4 - y * 0.09, 1.2, s.metal, s.metal, W);
    }
    m.drum(0.0, 22.8, 0.0, 4.8, 1.2, s.wood2, s.wood2, W);
    m.b(0.0, 24.0, 0.0, 2.4, 1.6, 2.4, s.wood);
    m.moves(f < 0.5, Motion::Bob { to: Vec3::new(0.0, 7.0, 0.0), every: 1.1 }, [0.0, 24.0, 0.0], |m| {
        m.b(0.0, 23.0, 0.0, 1.4, 12.0, 1.4, "birch_planks");
        m.b(0.0, 34.6, 0.0, 5.0, 1.4, 1.6, "birch_planks");
    });
    m.b(5.4, 0.0, -5.0, 5.0, 1.6, 3.4, "birch_planks");
    if s.tier >= 1 {
        m.b(5.4, 1.6, -5.0, 3.8, 1.6, 2.4, "fruit_yellow");
        m.b(5.4, 3.1, -5.0, 1.6, 0.4, 1.0, "fruit_yellow");
    }
}

pub fn box_settle(m: &mut M, s: &Look, f: f32) {
    let (t, c) = painted(s);
    m.b(0.0, 0.0, 0.0, 44.0, 2.0, 17.0, s.wood);
    m.t(0.0, 2.0, 0.4, 43.0, 10.4, 15.6, t, c);
    m.across(3, 42.0, |m, i, x| {
        m.t(x, 3.4, -7.8, 11.6, 7.4, 0.8, t, c.scale(0.85));
        if s.tier >= 3 {
            m.r(x, 7.0, -8.4, 2.4, 2.4, 0.5, [0.0, 0.0, 45.0], "fruit_red", W);
            for q in LR {
                m.b(x + q * 3.0, 5.4, -8.4, 0.6, 3.6, 0.4, "fruit_green");
            }
        }
        let _ = i;
    });
    if f < 0.5 {
        m.r(0.0, 17.0, 5.0, 42.0, 10.0, 1.2, [24.0, 0.0, 0.0], s.wood2, W);
        m.b(0.0, 11.6, 0.0, 38.0, 0.9, 12.0, "patchwork");
    } else {
        m.b(0.0, 12.4, 0.0, 44.6, 1.4, 17.4, s.wood2);
    }
    m.t(0.0, 13.6, 7.4, 43.0, 21.0, 1.4, t, c);
    m.across(4, 42.0, |m, _, x| m.t(x, 18.0, 6.5, 8.6, 13.0, 0.7, t, c.scale(0.85)));
    m.b(0.0, 34.4, 6.8, 45.0, 2.0, 3.4, s.wood2);
    for q in LR {
        m.t(q * 21.6, 13.0, 0.4, 1.8, 14.0, 15.6, t, c);
        m.b(q * 21.6, 26.6, -0.4, 3.0, 1.6, 16.0, s.wood2);
        m.b(q * 21.6, 13.0, 7.4, 2.2, 24.6, 2.6, s.wood);
    }
    if s.tier >= 2 && f >= 0.5 {
        for (i, x) in [-14.0, 0.0, 14.0].into_iter().enumerate() {
            m.pad(x, 13.7, -0.6, 12.6, 1.6, 13.4, ["gingham", "patchwork", "gingham"][i], W);
        }
    }
}

pub fn cider_press(m: &mut M, s: &Look, f: f32) {
    let w = s.wood;
    m.b(0.0, 0.0, 0.0, 32.0, 3.0, 26.0, w);
    m.four(13.0, 10.0, |m, x, z| m.b(x, 3.0, z, 3.0, 7.0, 3.0, w));
    m.b(0.0, 10.0, 0.0, 30.0, 3.0, 24.0, s.wood2);
    m.b(0.0, 12.8, 0.0, 26.0, 1.0, 20.0, "beer");
    m.b(0.0, 12.0, -13.4, 4.0, 1.6, 4.0, w);
    // slats, straining
    m.ring(12, 8.4, |m, x, z, a| m.r(x, 20.0, z, 3.2, 13.0, 1.0, [0.0, a, 0.0], s.wood2, W));
    for y in [15.0, 23.4] {
        m.ring(12, 9.0, |m, x, z, a| m.r(x, y, z, 4.9, 1.2, 0.5, [0.0, a, 0.0], s.metal, W));
    }
    m.drum(0.0, 13.6, 0.0, 7.6, 10.4 + if f < 0.5 { -3.0 } else { 0.0 }, "fruit_red", "fruit_red", hx(0xE8B8A0));
    let y = if f < 0.5 { 20.6 } else { 24.0 };
    m.drum(0.0, y, 0.0, 7.8, 2.0, w, w, W);
    for q in LR {
        m.b(q * 13.0, 13.0, 0.0, 3.4, 30.0, 4.0, w);
    }
    m.b(0.0, 40.0, 0.0, 32.0, 4.6, 6.0, w);
    m.tube([0.0, y + 2.0, 0.0], [0.0, 50.0, 0.0], 1.5, "steel_dark", "steel_dark", W);
    for i in 0..7 {
        m.b(0.0, y + 3.0 + i as f32 * 3.0, 0.0, 3.7, 0.7, 3.7, "steel_dark");
    }
    m.r(0.0, 47.6, 0.0, 26.0, 2.0, 2.0, [0.0, if f < 0.5 { 70.0 } else { 24.0 }, 0.0], w, W);
    // and what it is all for
    m.vessel(0.0, 0.0, -17.0, 4.4, 7.0, "barrel", W, "beer", if f < 0.5 { 0.95 } else { 0.5 });
    if f < 0.5 {
        m.t(0.0, 5.0, -15.8, 1.0, 7.4, 1.0, "beer", W);
    }
    m.r(11.0, 14.4, 7.0, 3.0, 2.8, 3.0, [0.0, 20.0, 0.0], "fruit_red", W);
    m.r(-11.0, 14.4, 6.0, 3.0, 2.8, 3.0, [0.0, 50.0, 0.0], "fruit_yellow", W);
}

pub fn corn_dolly(m: &mut M, s: &Look, _: f32) {
    // the last sheaf: whoever cut it has to keep her
    m.ring(9, 1.0, |m, x, z, a| m.bar([x * 3.2, 0.0, z * 3.2 + 0.4], [x * 0.7, 6.6, z * 0.7], 0.9, "hay", if (a as i32 / 40) % 2 == 0 { W } else { hx(0xE8C880) }));
    m.b(0.0, 5.8, 0.0, 2.4, 1.0, 2.4, "fruit_red");
    m.b(0.0, 6.6, 0.0, 2.2, 3.6, 1.8, "hay");
    m.r(0.0, 11.6, 0.0, 2.3, 2.3, 2.3, [0.0, 45.0, 0.0], "hay", hx(0xF0D090));
    m.b(0.0, 10.0, 0.0, 1.2, 0.8, 1.2, "fruit_red");
    for q in LR {
        m.bar([q * 1.0, 9.6, 0.0], [q * 3.6, 7.0, -0.6], 0.8, "hay", W);
        m.bar([q * 3.6, 7.0, -0.6], [q * 1.4, 6.6, -1.6], 0.7, "hay", W);
        m.r(q * 1.4, 13.6, 0.0, 0.5, 3.4, 0.5, [0.0, 0.0, q * -24.0], "hay", W);
        m.b(q * 0.6, 11.4, -1.6, 0.5, 0.5, 0.4, "steel_dark");
    }
    if s.tier >= 2 {
        m.b(0.0, 8.4, -1.1, 1.2, 1.2, 0.5, "fruit_red");
        m.r(-1.6, 5.0, -1.6, 0.5, 4.0, 0.4, [0.0, 0.0, 12.0], "fruit_red", W);
        m.r(1.6, 5.0, -1.6, 0.5, 4.0, 0.4, [0.0, 0.0, -12.0], "fruit_red", W);
    }
}

pub fn dipping_rack(m: &mut M, s: &Look, f: f32) {
    for q in LR {
        m.b(q * 16.0, 0.0, 0.0, 2.2, 38.0, 2.2, s.wood);
        m.b(q * 16.0, 0.0, 0.0, 2.6, 2.0, 15.0, s.wood);
        m.bar([q * 16.0, 1.6, 6.4], [q * 16.0, 12.0, 0.4], 1.4, s.wood, W);
        m.bar([q * 16.0, 1.6, -6.4], [q * 16.0, 12.0, -0.4], 1.4, s.wood, W);
    }
    for (r, (y, z)) in [(36.0, -3.4), (36.0, 3.4), (22.0, 0.0)].into_iter().enumerate() {
        m.b(0.0, y, z, 33.0, 1.6, 1.6, s.wood2);
        if r < 2 {
            for q in LR {
                m.b(q * 16.0, y, z * 0.5, 1.8, 1.4, 3.6, s.wood);
            }
        }
        let n = if s.tier == 0 { 5 } else { 9 };
        m.across(n, 28.0, |m, i, x| {
            // each dip a finger thicker
            let k = 0.7 + ((i + r) % 3) as f32 * 0.4;
            let l = 8.6 - ((i * 2 + r) % 3) as f32;
            m.b(x, y - 2.6, z, 0.3, 3.0, 0.3, "rope");
            m.b(x, y - 2.4 - l, z, k, l, k, "wax");
            m.b(x, y - 2.8 - l, z, k * 0.6, 0.6, k * 0.6, "wax");
        });
    }
    m.drum(0.0, 0.0, 0.0, 6.4, 1.4, "field_stone", "field_stone", W);
    m.vessel(0.0, 1.4, 0.0, 4.6, 7.6, if s.tier >= 2 { "copper" } else { "steel_dark" }, W, "wax", 0.9);
    if f > 0.5 {
        m.steam(0.0, 8.6, 0.0, 1.4);
    }
}

pub fn plate_rack(m: &mut M, s: &Look, _: f32) {
    for q in LR {
        m.b(q * 15.0, 0.0, 0.4, 1.6, 27.0, 5.6, s.wood);
    }
    let n = if s.tier >= 3 { 3 } else { 2 };
    for r in 0..n {
        let y = r as f32 * 26.0 / n as f32;
        m.b(0.0, y, 0.4, 29.0, 1.2, 5.4, s.wood2);
        m.b(0.0, y + 4.0, -1.8, 29.0, 0.7, 0.7, s.wood);
        m.across(5, 27.0, |m, i, x| {
            let c = [W, s.cloth.mix(W, 0.55), hx(0xE8E0C8)][(i + r) % 3];
            if s.tier > 0 || i % 2 == 0 {
                m.r(x, y + 5.0, 1.2, 5.6, 5.6, 0.6, [10.0, 0.0, 0.0], "ceramic", c);
                m.r(x, y + 5.0, 1.24, 5.2, 5.2, 0.6, [10.0, 0.0, 45.0], "ceramic", c);
                m.r(x, y + 5.0, 0.8, 2.6, 2.6, 0.5, [10.0, 0.0, 45.0], if s.tier >= 2 { "porcelain" } else { "ceramic" }, c.scale(0.9));
            }
        });
    }
    m.b(0.0, 25.8, 0.4, 32.0, 1.4, 6.0, s.wood2);
    m.across(4, 26.0, |m, i, x| {
        m.b(x, -1.6, -0.6, 0.5, 1.8, 1.6, s.metal);
        m.t(x, -4.4, -1.0, 2.6, 3.0, 2.6, "ceramic", [s.cloth, W][i % 2]);
    });
    if s.tier >= 3 {
        m.crest(0.0, 27.0, -0.6, 18.0);
    }
}

pub fn horse_brasses(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 29.0, 0.4, 16.0, 1.6, 1.4, s.wood);
    for (i, x) in [-5.4, 0.0, 5.4].into_iter().enumerate() {
        let n = if s.tier >= 3 { 4 } else { 3 };
        m.b(x, 29.0 - n as f32 * 6.6, 0.2, 3.0, n as f32 * 6.6 + 0.4, 0.8, "leather");
        for k in 0..n {
            let y = 25.0 - k as f32 * 6.6;
            m.wheel([x, y, -0.6], 1.9, 8, 0.8, 0.7, 0, "brass");
            match (i + k) % 3 {
                0 => m.r(x, y, -0.7, 1.8, 1.8, 0.6, [0.0, 0.0, 45.0], "gold", W),
                1 => { m.b(x, y - 1.0, -0.7, 0.8, 2.0, 0.6, "gold"); m.b(x, y - 0.4, -0.75, 2.0, 0.8, 0.6, "gold"); }
                _ => m.wheel([x, y, -0.7], 0.8, 6, 0.5, 0.6, 0, "gold"),
            }
        }
        m.b(x, 27.6, -0.4, 3.4, 1.2, 0.6, "brass");
    }
}

pub fn bread_crock(m: &mut M, s: &Look, f: f32) {
    let c = hx(0xE8D0A8);
    m.drum(0.0, 0.0, 0.0, 6.6, 2.0, "terracotta", "crackle", c);
    m.drum(0.0, 2.0, 0.0, 7.4, 12.0, "terracotta", "crackle", c);
    m.drum(0.0, 14.0, 0.0, 6.8, 1.6, "terracotta", "terracotta", W);
    for q in LR {
        m.b(q * 8.0, 9.0, 0.0, 1.8, 2.0, 4.0, "terracotta");
    }
    m.b(0.0, 6.0, -7.5, 8.0, 3.6, 0.4, "paper");
    m.across(5, 6.6, |m, i, x| m.b(x, 6.8, -7.75, 0.8, if i % 2 == 0 { 2.0 } else { 1.6 }, 0.2, "steel_dark"));
    if f < 0.5 {
        m.r(8.6, 6.0, 5.0, 14.0, 1.2, 13.0, [0.0, 0.0, 74.0], s.wood2, W);
        m.r(0.0, 15.0, 0.0, 9.0, 4.0, 6.0, [0.0, 24.0, 0.0], "crust", W);
    } else {
        m.drum(0.0, 15.4, 0.0, 7.2, 1.4, s.wood2, s.wood2, W);
        m.b(0.0, 16.6, 0.0, 2.0, 1.8, 2.0, s.wood);
    }
}

pub fn dower_chest(m: &mut M, s: &Look, f: f32) {
    let c = s.one(1, &[hx(0x6A9AA8), hx(0x7AA070), hx(0xB0705A)]);
    let t = if s.tier >= 3 { "panel_white" } else { "peel" };
    m.feet(16.0, 6.4, 4.0, 3.0);
    m.t(0.0, 3.8, 0.0, 38.0, 13.0, 17.0, t, c);
    m.b(0.0, 3.6, 0.0, 39.0, 1.8, 18.0, s.wood);
    for (i, x) in [-12.4, 0.0, 12.4].into_iter().enumerate() {
        // an arch, and in it a pot of tulips; in the middle, two birds and a year
        m.t(x, 5.8, -8.7, 10.4, 8.6, 0.7, "plaster_cream", W);
        if i == 1 {
            for q in LR {
                m.r(x + q * 2.6, 10.6, -9.2, 2.8, 1.8, 0.5, [0.0, 0.0, q * -14.0], "fruit_red", W);
                m.b(x + q * 1.4, 11.6, -9.2, 1.0, 1.0, 0.5, "fruit_yellow");
            }
            m.b(x, 6.4, -9.2, 5.0, 1.6, 0.4, "steel_dark");
            m.r(x, 9.4, -9.3, 1.8, 1.8, 0.5, [0.0, 0.0, 45.0], "fruit_yellow", W);
        } else {
            m.b(x, 6.2, -9.2, 2.6, 2.0, 0.5, "fruit_red");
            for a in [-28.0f32, 0.0, 28.0] {
                let q = a.to_radians().sin();
                m.r(x + q * 2.0, 9.6, -9.15, 0.5, 3.4, 0.4, [0.0, 0.0, -a], "fruit_green", W);
                m.b(x + q * 4.0, 11.2 - q.abs(), -9.3, 1.6, 1.8, 0.5, ["fruit_red", "fruit_yellow"][(a == 0.0) as usize]);
            }
        }
    }
    if f < 0.5 {
        m.t(0.0, 16.0, 0.0, 34.0, 0.9, 14.0, "patchwork", W);
        m.r(0.0, 24.6, 9.4, 39.0, 17.0, 1.4, [12.0, 0.0, 0.0], t, c);
        m.t(-8.0, 16.6, 0.0, 14.0, 2.6, 11.0, "cloth", hx(0xF4EEE0));
    } else {
        m.t(0.0, 16.8, 0.0, 40.0, 3.0, 18.6, t, c.scale(0.92));
        m.b(0.0, 19.6, 0.0, 38.0, 0.8, 16.6, s.wood2);
    }
    for q in LR {
        m.b(q * 17.6, 4.0, 0.0, 1.8, 13.4, 17.8, s.metal);
        m.b(q * 19.4, 10.0, 0.0, 0.8, 1.2, 6.0, s.metal);
    }
    if f >= 0.5 {
        m.b(0.0, 14.8, -9.4, 2.4, 3.4, 0.8, "brass");
    }
}

pub fn yoke(m: &mut M, s: &Look, f: f32) {
    // two pails and what goes across the shoulders
    for q in LR {
        m.vessel(q * 11.0, 0.0, 0.0, 4.4, 8.6, "barrel", W, if f > 0.5 { "milk" } else { "dark_planks" }, if f > 0.5 { 0.85 } else { 0.05 });
        m.drum(q * 11.0, 2.0, 0.0, 4.7, 0.9, s.metal, s.metal, W);
        for z in LR {
            m.bar([q * 11.0, 8.0, z * 4.0], [q * 11.0, 12.4, 0.0], 0.6, s.metal, W);
        }
        m.bar([q * 11.0, 12.2, 0.0], [q * 12.4, 20.6, 0.6], 0.5, "rope", W);
        m.r(q * 8.6, 21.0, 0.6, 10.0, 1.8, 2.4, [0.0, 0.0, q * -5.0], s.wood2, W);
    }
    m.b(0.0, 20.2, 0.6, 8.4, 2.0, 3.4, s.wood2);
    m.b(0.0, 0.0, 2.6, 2.4, 20.4, 2.4, "oak_log");
    m.b(0.0, 0.0, 2.6, 8.0, 1.4, 7.0, "oak_log");
}

pub fn preserving_pan(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 9.6, 2.6, "field_stone", "field_stone", W);
    m.fire(0.0, 2.4, 0.0, 9.0, 4.0, f > 0.1);
    m.ring(3, 6.6, |m, x, z, _| m.b(x, 2.4, z, 1.6, 5.6, 1.6, "steel_dark"));
    m.drum(0.0, 7.6, 0.0, 7.6, 0.9, "steel_dark", "steel_dark", W);
    m.vessel(0.0, 8.4, 0.0, 8.6, 6.0, "copper", W, ["wine", "fruit_red", "fruit_orange"][s.seed as usize % 3], 0.85);
    for i in 0..5 {
        let a = i as f32 * 1.3;
        m.quick(Motion::Rise { by: 1.2, every: 0.8 + 0.1 * i as f32, at: i as f32 * 0.2 }, [a.sin() * 4.0, 13.4, a.cos() * 4.0], |m| m.b(a.sin() * 4.0, 13.2, a.cos() * 4.0, 1.4, 0.9, 1.4, "plaster_pink"));
    }
    for q in LR {
        m.bar([q * 8.4, 13.4, 0.0], [q * 6.0, 19.4, 0.0], 0.8, "brass", W);
    }
    m.b(0.0, 19.0, 0.0, 12.8, 0.9, 0.9, "brass");
    m.bar([2.0, 12.0, -1.0], [9.0, 21.0, -4.6], 0.9, "birch_planks", W);
    m.steam(-1.0, 15.0, 0.0, 2.0);
    if s.tier >= 3 {
        for (i, x) in [-11.4, 11.4].into_iter().enumerate() {
            m.jar(x, 0.0, -5.0, 4.4, 6.0, ["fruit_red", "fruit_orange"][i], W, "gingham");
        }
    }
}

pub fn bee_skep(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 17.0, 1.4, 17.0, s.wood2);
    for i in 0..6 {
        let r = [7.4, 7.6, 7.0, 5.9, 4.4, 2.4][i];
        m.drum(0.0, 1.4 + i as f32 * 2.5, 0.0, r, 2.45, "hay", "rope", if i % 2 == 0 { W } else { hx(0xE8D0A0) });
    }
    m.b(0.0, 16.4, 0.0, 1.6, 1.6, 1.6, "rope");
    m.b(0.0, 1.4, -7.4, 3.6, 2.2, 1.0, "steel_dark");
    m.r(0.6, 2.4, -8.2, 1.0, 2.4, 0.5, [0.0, 0.0, 14.0], "wax", hx(0xF0B040));
    for i in 0..4 {
        let k = i as f32;
        m.quick(Motion::Swim { by: 5.0 + 1.7 * k, every: 2.0 + 0.7 * k, at: 0.23 * k }, [0.0, 6.0 + k * 3.2, -4.0], |m| {
            m.b(5.0 + 1.7 * k, 6.0 + k * 3.2, -4.0, 0.6, 0.6, 1.0, "hazard");
        });
    }
}

pub fn harvest_loaf(m: &mut M, _: &Look, f: f32) {
    // a wheatsheaf in bread, with a mouse in it
    m.b(0.0, 0.0, 0.0, 11.0, 1.4, 6.0, "crust");
    m.b(0.0, 1.2, -1.0, 9.0, 1.0, 3.0, "crust");
    let n = (9.0 * f.max(0.3)) as i32;
    for i in 0..n {
        let a = (i as f32 - 4.0) * 11.0;
        let (q, c) = a.to_radians().sin_cos();
        m.r(q * 5.0, 1.7, c * 5.4 - 0.4, 1.0, 1.1, 6.0, [0.0, a, 0.0], "crust", if i % 2 == 0 { W } else { hx(0xF0D0A0) });
        m.r(q * 8.0, 2.0, c * 8.2 - 0.4, 1.8, 1.5, 3.4, [0.0, a, 0.0], "crust", hx(0xF8E0B0));
    }
    m.r(0.0, 2.0, -0.4, 8.0, 1.2, 1.8, [0.0; 3], "crust", hx(0xE0B070));
    if f > 0.6 {
        m.r(2.4, 2.8, 2.6, 1.4, 1.0, 2.0, [0.0, 40.0, 0.0], "crust", hx(0xC89058));
        m.b(1.9, 2.9, 1.8, 0.3, 0.3, 0.4, "steel_dark");
        m.bar([2.8, 2.6, 3.2], [4.4, 2.4, 5.0], 0.3, "crust", W);
    }
}

pub fn ploughmans(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 14.0, 1.0, 9.0, s.wood2);
    m.b(8.0, 0.0, 0.0, 3.0, 1.0, 2.6, s.wood2);
    if f > 0.6 {
        m.r(-3.6, 2.4, 1.4, 5.0, 2.8, 4.4, [0.0, 14.0, 0.0], "crust", W);
        m.r(-5.8, 2.4, 0.8, 0.5, 2.6, 4.0, [0.0, 14.0, 0.0], "crumb", W);
    }
    if f > 0.3 {
        m.r(2.2, 2.3, 1.6, 4.6, 2.6, 3.0, [0.0, -22.0, 0.0], "cheese", W);
        m.r(2.2, 3.6, 1.6, 4.7, 0.4, 3.1, [0.0, -22.0, 0.0], "wax", hx(0xE8B060));
    }
    if f > 0.04 {
        m.vessel(4.4, 1.0, -2.4, 1.7, 1.8, "ceramic", W, "cooked", 0.9);
        m.r(-0.4, 1.8, -2.6, 2.0, 1.7, 2.0, [0.0, 30.0, 0.0], "milk", hx(0xF0E8F0));
        m.b(-0.4, 2.6, -2.6, 0.5, 0.8, 0.5, "fruit_green");
        m.b(-4.4, 1.0, -3.0, 2.4, 0.9, 1.6, "fruit_yellow");
        m.r(-2.0, 1.3, -1.8, 3.4, 0.4, 2.4, [0.0, 24.0, 6.0], "veg_leaf", W);
    }
    m.r(0.6, 1.3, 4.0, 7.0, 0.3, 0.9, [0.0, 8.0, 0.0], "brushed", W);
    m.r(5.4, 1.4, 3.3, 3.0, 0.7, 1.0, [0.0, 8.0, 0.0], "dark_planks", W);
}

pub fn cider_jug(m: &mut M, s: &Look, f: f32) {
    let c = hx(0xE0C8A0);
    m.drum(0.0, 0.0, 0.0, 3.4, 5.4, "crackle", "crackle", c);
    m.drum(0.0, 5.4, 0.0, 2.8, 1.4, "terracotta", "terracotta", hx(0xC08050));
    m.drum(0.0, 6.6, 0.0, 1.5, 2.2, "terracotta", "terracotta", hx(0xC08050));
    m.drum(0.0, 8.6, 0.0, 1.8, 0.7, "terracotta", "terracotta", hx(0xC08050));
    if f > 0.9 { m.b(0.0, 9.2, 0.0, 1.5, 1.0, 1.5, "cork") } else { m.b(3.0, 0.0, -3.0, 1.5, 1.2, 1.5, "cork") }
    m.ear(1.7, 5.2, 0.0, 1.6, 3.4, "terracotta", hx(0xC08050));
    if s.tier >= 1 {
        m.b(0.0, 2.0, -3.45, 3.2, 1.8, 0.3, "steel_dark");
        m.across(3, 2.6, |m, _, x| m.b(x, 2.4, -3.65, 0.5, 1.0, 0.2, "wax"));
    }
}

pub fn hobby_horse(m: &mut M, s: &Look, _: f32) {
    let c = s.one(1, &[hx(0xC8A078), hx(0xF0EAE0), hx(0x8A8A90)]);
    m.b(0.0, 0.0, 0.0, 1.6, 30.0, 1.6, "birch_planks");
    m.b(0.0, 24.0, 0.0, 10.0, 1.4, 1.4, s.wood);
    m.b(0.0, 0.0, 0.0, 5.0, 3.6, 1.0, s.wood);
    let t = if s.tier <= 1 { "sackcloth" } else { "fur" };
    m.r(0.0, 32.0, 1.0, 4.4, 9.0, 4.6, [-20.0, 0.0, 0.0], t, c);
    m.r(0.0, 35.0, -3.0, 4.0, 4.4, 8.6, [-22.0, 0.0, 0.0], t, c);
    for q in LR {
        m.r(q * 1.5, 39.0, 0.4, 1.2, 2.6, 1.2, [-10.0, 0.0, 0.0], t, c);
        m.b(q * 2.1, 36.0, -2.0, 0.5, 1.2, 1.2, "steel_dark");
        m.b(q * 2.2, 33.0, -4.0, 0.5, 0.8, 5.0, "leather");
    }
    m.r(0.0, 33.6, 3.6, 1.4, 10.0, 2.0, [-20.0, 0.0, 0.0], "wool", if s.tier >= 2 { s.cloth } else { hx(0xA08050) });
    m.r(0.0, 34.0, -4.4, 4.6, 0.9, 0.9, [0.0; 3], "leather", W);
    if s.tier >= 3 {
        for q in LR {
            m.b(q * 2.4, 32.0, -4.0, 0.9, 1.2, 0.9, "gold");
        }
    }
}

pub fn fiddle(m: &mut M, s: &Look, _: f32) {
    let c = if s.tier >= 3 { hx(0xD87848) } else { hx(0xE0A070) };
    m.b(0.0, 0.0, 0.0, 9.0, 6.0, 2.6, "teak_planks");
    m.b(0.0, 5.6, 0.0, 6.0, 3.0, 2.5, "teak_planks");
    m.b(0.0, 8.2, 0.0, 7.6, 5.0, 2.6, "teak_planks");
    m.t(0.0, 0.4, -1.4, 8.0, 5.4, 0.4, "teak_planks", c);
    m.t(0.0, 8.4, -1.4, 6.6, 4.4, 0.4, "teak_planks", c);
    for q in LR {
        m.b(q * 2.2, 5.0, -1.6, 0.5, 2.8, 0.3, "steel_dark");
    }
    m.b(0.0, 4.6, -1.9, 3.0, 0.8, 0.9, "birch_planks");
    m.b(0.0, 1.0, -1.9, 1.6, 3.6, 0.5, "steel_dark");
    m.b(0.0, 9.0, -1.7, 1.7, 12.0, 0.9, "steel_dark");
    m.b(0.0, 13.0, -0.6, 1.4, 9.0, 1.6, "teak_planks");
    m.b(0.0, 21.6, -0.6, 1.8, 3.0, 2.0, "teak_planks");
    m.r(0.0, 25.2, -1.2, 1.4, 1.8, 1.8, [45.0, 0.0, 0.0], "teak_planks", W);
    for (i, q) in [-1.0, 1.0, -1.0, 1.0].into_iter().enumerate() {
        m.b(q * 1.7, 21.8 + i as f32 * 0.7, -0.6, 1.8, 0.5, 0.5, "steel_dark");
    }
    for x in [-0.5, 0.0, 0.5] {
        m.b(x, 3.0, -2.3, 0.12, 19.0, 0.12, "brushed");
    }
    m.r(6.2, 12.6, 0.0, 0.7, 25.0, 0.7, [0.0, 0.0, 4.0], "dark_planks", W);
    m.r(5.6, 12.6, 0.0, 0.25, 23.0, 0.8, [0.0, 0.0, 4.0], "wool", W);
    m.b(6.0, 0.0, 0.0, 1.2, 1.4, 1.2, "steel_dark");
}

pub fn clogs(m: &mut M, s: &Look, f: f32) {
    m.r(0.0, 0.3, 0.0, 30.0, 0.6, 12.0, [0.0, 2.0, 0.0], "rush", W);
    let n = if s.tier == 0 { 2 } else { 4 };
    for i in 0..n {
        let x = -10.6 + i as f32 * 21.0 / (n - 1).max(1) as f32;
        let small = i == 2;
        let k = if small { 0.66 } else { 1.0 };
        if f < 0.5 && i == 0 {
            continue;
        }
        for q in LR {
            let c = [W, hx(0xF0D060), hx(0xD05040), hx(0x90B0C8)][i];
            m.t(x + q * 1.9, 0.6, 0.6, 2.8 * k, 1.8 * k, 7.6 * k, "birch_planks", c);
            m.t(x + q * 1.9, 0.6, -2.4 * k, 3.0 * k, 3.0 * k, 3.6 * k, "birch_planks", c);
            m.r(x + q * 1.9, 2.6 * k, -4.4 * k, 1.8 * k, 1.6 * k, 1.6 * k, [20.0, 0.0, 0.0], "birch_planks", c);
            m.b(x + q * 1.9, 2.4 * k, 1.4 * k, 1.8 * k, 0.4, 3.8 * k, "steel_dark");
        }
    }
    m.r(13.0, 2.0, 3.4, 2.4, 3.0, 2.0, [0.0, 20.0, 60.0], "coarse_dirt", W);
}

pub fn inglenook(m: &mut M, s: &Look, f: f32) {
    // a room within the room: two seats inside the chimney
    let t = if s.tier >= 4 { "stone_brick" } else { "field_stone" };
    m.b(0.0, 0.0, 0.0, 66.0, 2.0, 32.0, t);
    for q in LR {
        m.b(q * 29.6, 2.0, 1.0, 6.6, 50.0, 30.0, t);
        m.b(q * 21.6, 2.0, 4.0, 9.4, 10.0, 22.0, s.panel);
        m.b(q * 21.6, 12.0, 4.0, 10.0, 1.4, 22.8, s.wood2);
        m.pad(q * 21.6, 13.4, 3.0, 8.6, 1.6, 18.0, "gingham", W);
    }
    m.b(0.0, 2.0, 14.6, 53.0, 50.0, 2.6, "deep_cobble");
    m.b(0.0, 6.0, 12.8, 15.0, 17.0, 1.0, "rust_plate");
    m.b(0.0, 50.0, -13.4, 66.4, 7.4, 6.0, "dark_log");
    m.b(0.0, 52.0, 2.0, 66.0, 12.0, 26.0, t);
    m.b(0.0, 57.0, -14.4, 68.0, 1.8, 8.0, s.wood2);
    for q in LR {
        m.bar([q * 27.0, 38.0, -13.6], [q * 17.0, 50.4, -13.6], 3.0, "dark_log", W);
        m.b(q * 8.0, 2.0, 6.0, 1.8, 8.0, 1.8, "steel_dark");
        m.b(q * 8.0, 4.0, 9.0, 1.4, 1.4, 8.0, "steel_dark");
    }
    m.r(-1.0, 6.4, 8.0, 21.0, 3.8, 3.8, [0.0, 7.0, 0.0], "oak_log", W);
    m.r(1.0, 9.6, 8.6, 19.0, 3.4, 3.4, [0.0, -10.0, 2.0], "oak_log", W);
    m.fire(0.0, 2.6, 7.0, 17.0, 15.0, f > 0.05);
    // the crane, the pot, a ham in the smoke
    m.b(-12.4, 2.0, 10.0, 1.6, 34.0, 1.6, "steel_dark");
    m.b(-4.0, 34.0, 9.0, 18.0, 1.4, 1.4, "steel_dark");
    m.bar([-12.4, 24.0, 10.0], [-3.0, 34.4, 9.0], 1.0, "steel_dark", W);
    m.links(0.0, 27.6, 8.4, 6.6);
    m.vessel(0.0, 21.0, 8.4, 4.4, 5.4, "steel_dark", W, "cooked", 0.8);
    m.b(0.0, 27.0, 8.4, 9.4, 0.7, 0.7, "steel_dark");
    m.steam(0.0, 27.0, 8.4, 1.8);
    for (x, h) in [(14.0, 9.0), (18.4, 7.0)] {
        m.b(x, 42.0, 9.0, 0.7, 10.2, 0.7, "rope");
        m.b(x, 42.4 - h, 9.0, 4.4, h, 4.0, "cooked");
    }
    // on the shelf: what every one of them has
    m.vessel(-24.0, 58.8, -14.0, 2.8, 6.0, "ceramic", s.cloth, "steel_dark", 0.0);
    m.b(-10.0, 58.8, -14.0, 5.0, 6.6, 3.0, "dark_planks");
    m.pic(-10.0, 59.6, -15.6, 4.0, 4.4, [0.0; 3], "clock", W);
    m.candle(6.0, 58.8, -14.0, 1.6, 5.0, true);
    m.t(16.0, 58.8, -14.0, 3.0, 4.4, 5.0, "ceramic", hx(0xF0F0F0));
    m.t(16.0, 62.6, -15.8, 2.4, 2.4, 2.4, "ceramic", hx(0xF0F0F0));
    m.t(24.0, 58.8, -14.0, 3.0, 4.4, 5.0, "ceramic", hx(0xF0F0F0));
    m.t(24.0, 62.6, -15.8, 2.4, 2.4, 2.4, "ceramic", hx(0xF0F0F0));
}

pub fn pie_window(m: &mut M, s: &Look, _: f32) {
    // cooling on a rack
    m.four(8.0, 5.0, |m, x, z| m.b(x, 0.0, z, 0.8, 1.6, 0.8, "steel_dark"));
    for i in 0..7 {
        m.b(-7.8 + i as f32 * 2.6, 1.6, 0.0, 0.5, 0.5, 11.0, "steel_dark");
    }
    m.b(0.0, 1.5, 5.2, 17.0, 0.7, 0.6, "steel_dark");
    m.b(0.0, 1.5, -5.2, 17.0, 0.7, 0.6, "steel_dark");
    m.drum(-3.6, 2.1, 0.0, 4.2, 2.0, "crust", "crust", W);
    m.drum(-3.6, 4.0, 0.0, 3.4, 0.4, "wine", "wine", W);
    for a in [0.0, 90.0] {
        for k in LR {
            m.r(-3.6 + if a == 0.0 { 0.0 } else { k * 1.4 }, 4.5, if a == 0.0 { k * 1.4 } else { 0.0 }, 7.0, 0.35, 0.8, [0.0, a, 0.0], "crumb", W);
        }
    }
    for (i, (x, z)) in [(4.0, -2.8), (6.4, 0.2), (3.6, 2.6), (6.6, 3.6)].into_iter().enumerate() {
        m.r(x, 2.9, z, 2.2, 1.6, 2.2, [0.0, i as f32 * 25.0, 0.0], "crust", [W, hx(0xF0D8A8)][i % 2]);
        m.b(x, 3.6, z, 0.9, 0.35, 0.9, "fruit_red");
    }
    m.steam(-3.6, 4.6, 0.0, 1.4);
    let _ = s;
}
