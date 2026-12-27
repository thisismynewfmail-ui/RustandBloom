//! Small goods by the depth of the purse, and what turns up among all the peoples: things on
//! tables, on shelves, in the hand; lamps in clusters, glass cases, fish.

use super::*;

/// What a drink looks like with so much of it gone.
fn poured(m: &mut M, x: f32, y: f32, z: f32, w: f32, h: f32, t: &str, c: Rgb, f: f32) {
    if f > 0.04 {
        m.t(x, y, z, w, h * f.min(1.0), w, t, c);
    }
}

// -------------------------------------------------------------------- drinks

pub fn rain_tin(m: &mut M, _: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 2.1, 4.6, "tin", hx(0xC8BCA8), "packed_ice", f * 0.8);
    m.r(0.4, 4.9, 2.0, 3.6, 3.4, 0.3, [24.0, 0.0, 4.0], "tin", hx(0xD0C4B0));
    m.t(0.0, 1.0, -2.05, 2.0, 2.2, 0.3, "label", hx(0xB06A50));
}

pub fn beer_jar(m: &mut M, s: &Look, f: f32) {
    poured(m, 0.0, 0.4, 0.0, 2.9, 3.9, "beer", W, f);
    if f > 0.6 {
        m.b(0.0, 0.4 + 3.9 * f, 0.0, 2.8, 0.6, 2.8, "wool");
    }
    m.b(0.0, 0.0, 0.0, 3.6, 4.8, 3.6, "glass");
    m.b(0.0, 4.8, 0.0, 2.9, 0.8, 2.9, "glass");
    m.b(0.0, 4.4, 0.0, 3.1, 0.5, 3.1, "rope");
    m.t(0.0, 1.4, -1.85, 2.0, 1.8, 0.2, "paper", s.cloth2);
}

pub fn beaker(m: &mut M, s: &Look, f: f32) {
    let t = if s.culture == 6 { "tin" } else { "terracotta" };
    m.vessel(0.0, 0.0, 0.0, 2.0, 4.8, t, W, "milk", f * 0.95);
    m.drum(0.0, 3.0, 0.0, 2.15, 0.7, t, t, hx(0xF0DCC0));
    m.b(-0.9, 1.0, -1.9, 0.7, 1.0, 0.4, "steel_dark");
}

pub fn lemonade(m: &mut M, _: &Look, f: f32) {
    poured(m, 0.0, 0.5, 0.0, 2.7, 5.2, "ice", hx(0xF4E47A), f);
    m.b(0.0, 0.0, 0.0, 3.4, 6.4, 3.4, "glass");
    m.r(1.5, 6.4, 0.0, 0.5, 3.0, 3.0, [0.0, 0.0, 8.0], "fruit_yellow", W);
    m.r(1.55, 6.4, 0.0, 0.55, 2.0, 2.0, [45.0, 0.0, 8.0], "crumb", hx(0xFFF8C0));
    m.r(-0.7, 5.6, 0.4, 0.45, 7.0, 0.45, [0.0, 0.0, 14.0], "fruit_red", W);
    if f > 0.5 {
        m.r(0.3, 4.6, -0.5, 1.2, 1.2, 1.2, [20.0, 30.0, 0.0], "ice", W);
    }
}

pub fn brandy(m: &mut M, _: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 1.7, 0.35, "ice", "ice", W);
    m.b(0.0, 0.3, 0.0, 0.6, 1.6, 0.6, "ice");
    poured(m, 0.0, 2.1, 0.0, 2.8, 1.8, "ice", hx(0xC8641A), f);
    // cut like a jewel
    m.drum(0.0, 1.8, 0.0, 2.1, 3.0, "glass", "glass", W);
    m.drum(0.0, 4.7, 0.0, 1.6, 1.3, "glass", "glass", W);
    m.ring(6, 2.0, |m, x, z, a| m.r(x, 3.0, z, 0.9, 0.9, 0.3, [0.0, a, 45.0], "ice", W));
}

pub fn flute(m: &mut M, _: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 1.7, 0.35, "gold", "gold", W);
    m.b(0.0, 0.3, 0.0, 0.5, 2.8, 0.5, "gold");
    poured(m, 0.0, 3.4, 0.0, 1.5, 4.6, "ice", hx(0xF4DC90), f);
    m.b(0.0, 3.1, 0.0, 2.2, 6.0, 2.2, "glass");
    m.b(0.0, 8.7, 0.0, 2.4, 0.4, 2.4, "gold");
    if f > 0.1 {
        for i in 0..3 {
            let (x, z) = (i as f32 * 0.4 - 0.4, 0.3 - i as f32 * 0.3);
            m.quick(Motion::Rise { by: 3.6 * f, every: 1.3, at: i as f32 / 3.0 }, [x, 3.6, z], |m| m.b(x, 3.6, z, 0.3, 0.3, 0.3, "milk"));
        }
    }
}

pub fn gilt_coffee(m: &mut M, s: &Look, f: f32) {
    m.plate(0.0, 0.0, 0.0, 3.6, "ceramic", W, hx(0xF0C850));
    m.vessel(0.0, 0.9, 0.0, 2.1, 3.2, "ceramic", W, "coffee", f);
    m.drum(0.0, 3.4, 0.0, 2.2, 0.5, "gold", "gold", W);
    m.drum(0.0, 1.8, 0.0, 2.16, 0.8, "ceramic", "ceramic", s.cloth);
    m.ear(1.9, 1.5, 0.0, 1.4, 2.2, "gold", W);
    m.b(-2.8, 1.1, 0.8, 0.5, 0.3, 3.4, "gold");
    m.b(2.4, 1.1, -2.0, 1.2, 0.8, 1.2, "milk");
    if f > 0.4 {
        m.steam(0.0, 4.2, 0.0, 0.9);
    }
}

pub fn iced_drink(m: &mut M, s: &Look, f: f32) {
    // red, orange or green, in a tall glass with everything
    let (c, fruit) = s.one(3, &[(hx(0xE04A5A), "fruit_red"), (hx(0xF0963A), "fruit_orange"), (hx(0x6ACB5A), "fruit_green"), (hx(0xA060D0), "fruit_purple")]);
    poured(m, 0.0, 0.6, 0.0, 2.9, 3.0, "ice", c, (f * 2.0).min(1.0));
    poured(m, 0.0, 3.6, 0.0, 2.9, 3.4, "ice", c.mix(W, 0.5), (f * 2.0 - 1.0).max(0.0));
    m.b(0.0, 0.0, 0.0, 3.7, 8.0, 3.7, "glass");
    for (i, (x, z)) in [(0.6, 0.4), (-0.7, -0.4), (0.2, -0.7)].into_iter().enumerate() {
        if f > 0.3 {
            m.r(x, 5.4 + i as f32 * 0.8, z, 1.3, 1.3, 1.3, [20.0 * i as f32, 31.0, 14.0], "ice", W);
        }
    }
    m.r(-0.8, 7.2, 0.6, 0.55, 8.6, 0.55, [0.0, 0.0, 12.0], ["awning_red", "awning_green"][s.seed as usize % 2], W);
    m.b(1.4, 7.6, 0.0, 1.5, 1.5, 1.5, fruit);
    m.b(1.4, 9.0, 0.0, 0.3, 0.9, 0.3, "fruit_green");
    m.r(0.2, 8.5, -1.0, 2.0, 0.3, 1.4, [20.0, 20.0, 0.0], "veg_leaf", W);
}

// -------------------------------------------------------------------- bread and dishes

pub fn crust(m: &mut M, _: &Look, f: f32) {
    let k = f.max(0.35);
    m.r(0.0, 1.4, 0.0, 6.0 * k, 2.6, 4.4, [0.0, 12.0, -3.0], "crust", hx(0xC8B8A0));
    m.r(-2.4 * k, 1.5, 0.5, 2.0, 2.2, 3.6, [0.0, 12.0, -12.0], "crumb", hx(0xD0C8A8));
    m.r(1.2 * k, 2.4, -0.6, 1.8, 0.8, 1.6, [0.0, 20.0, 0.0], "moss", hx(0xB0C8A0));
    m.b(3.4, 0.0, -2.4, 0.9, 0.4, 0.8, "crumb");
    m.b(-3.6, 0.0, 2.2, 0.7, 0.4, 0.7, "crust");
}

pub fn bannock(m: &mut M, _: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 4.4, 1.5, "crust", "crust", hx(0xE8D8C0));
    m.drum(0.0, 1.4, 0.0, 3.8, 0.7, "crust", "crust", W);
    if f > 0.6 {
        // scored in four before it went on the stone
        m.r(0.0, 2.1, 0.0, 7.4, 0.25, 0.5, [0.0, 45.0, 0.0], "coarse_dirt", W);
        m.r(0.0, 2.1, 0.0, 7.4, 0.27, 0.5, [0.0, -45.0, 0.0], "coarse_dirt", W);
    } else {
        m.r(2.6, 1.2, -2.6, 4.0, 2.3, 4.0, [0.0, 45.0, 0.0], "crumb", W);
    }
    m.b(2.0, 2.0, 1.6, 1.8, 0.8, 1.4, "fruit_yellow");
}

pub fn plait_loaf(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 13.6, 0.5, 6.4, "teak_planks");
    let n = (6.0 * f.max(0.34)).round() as i32;
    for i in 0..n {
        let k = i as f32 * 1.9 - 4.8;
        let w = 1.0 - (i as f32 - 2.5).abs() * 0.09;
        m.r(k, 2.1, -1.0, 3.2, 2.9 * w, 3.0, [0.0, 34.0, 0.0], "crust", W);
        m.r(k + 0.6, 2.3, 1.1, 3.2, 3.1 * w, 3.0, [0.0, -34.0, 0.0], "crust", hx(0xF8E0B8));
        m.b(k + 0.3, 3.7 * w, 0.0, 0.5, 0.35, 0.5, "milk");
    }
    if f < 0.9 {
        m.b(n as f32 * 1.9 - 5.6, 0.6, 0.0, 0.5, 2.8, 4.0, "crumb");
    }
}

pub fn choux_tower(m: &mut M, _: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 5.0, 0.6, "gold", "gold", W);
    m.b(0.0, 0.6, 0.0, 2.0, 1.4, 2.0, "gold");
    m.drum(0.0, 2.0, 0.0, 5.6, 0.6, "gold", "gold", W);
    let rows = (6.0 * f.max(0.17)).round() as usize;
    for r in 0..rows {
        let n = 8 - r;
        let rad = 4.4 - r as f32 * 0.72;
        m.ring(n.max(1), rad, |m, x, z, a| {
            m.r(x, 3.6 + r as f32 * 1.9, z, 2.3, 2.2, 2.3, [10.0, a + r as f32 * 20.0, 0.0], "crust", W);
            m.r(x * 1.05, 4.6 + r as f32 * 1.9, z * 1.05, 1.5, 0.6, 1.5, [0.0, a, 0.0], ["coffee", "milk"][r % 2], W);
        });
        m.b(0.0, 2.6 + r as f32 * 1.9, 0.0, rad * 1.5, 2.0, rad * 1.5, "crust");
    }
    // spun sugar
    m.ring(6, 1.0, |m, x, z, a| m.bar([x * 5.0, 2.6, z * 5.0], [(a + 60.0).to_radians().sin() * (5.0 - rows as f32 * 0.7), 3.6 + rows as f32 * 1.9, (a + 60.0).to_radians().cos() * (5.0 - rows as f32 * 0.7)], 0.22, "gold", hx(0xFFF0C0)));
    if rows == 6 {
        m.b(0.0, 14.0, 0.0, 1.8, 1.8, 1.8, "fruit_red");
    }
}

pub fn gruel(m: &mut M, _: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 4.0, 3.4, "dead_log", W, "milk", f * 0.8);
    if f > 0.3 {
        m.r(0.8, 2.6, -0.6, 2.0, 0.6, 1.6, [0.0, 30.0, 0.0], "crumb", hx(0xC0B8A0));
    }
    m.bar([1.0, 2.0, 0.0], [5.6, 5.0, 2.0], 0.7, "grey_planks", W);
    m.r(-3.7, 2.6, 1.0, 0.9, 1.7, 1.4, [0.0; 3], "steel_dark", W);
}

pub fn stew(m: &mut M, s: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 4.4, 4.0, "terracotta", W, "cooked", f * 0.9);
    m.drum(0.0, 3.0, 0.0, 4.6, 0.6, "terracotta", "terracotta", s.cloth2);
    if f > 0.15 {
        let y = 0.6 + 3.0 * f;
        for (i, (x, z)) in [(-1.4, 0.8), (1.2, 1.2), (0.2, -1.5), (-1.8, -1.0), (1.9, -0.6)].into_iter().enumerate() {
            m.r(x, y, z, 1.5, 1.2, 1.4, [0.0, i as f32 * 33.0, 8.0], ["fruit_orange", "meat", "crumb", "veg_leaf", "cooked"][i], W);
        }
        m.steam(0.0, 4.2, 0.0, 1.3);
    }
    m.bar([-1.0, 2.6, 0.6], [-5.6, 5.6, 1.4], 0.7, "oak_planks", W);
}

pub fn roast(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.3, 0.0, 15.0, 0.6, 9.0, "brushed");
    m.b(0.0, 0.0, 0.0, 12.0, 0.5, 7.0, "brushed");
    for q in LR {
        m.b(q * 7.6, 0.9, 0.0, 1.0, 0.6, 9.0, "brushed");
        m.b(q * 8.4, 1.1, 0.0, 1.0, 0.5, 3.0, "brushed");
    }
    m.b(0.0, 0.9, 0.0, 12.0, 0.4, 7.4, "veg_leaf");
    if f > 0.05 {
        // a bird, less of it each time
        m.b(0.0, 1.2, 0.0, 7.4 * f.max(0.4), 3.6, 5.2, "cooked");
        m.b(0.0, 4.4, 0.0, 5.2 * f.max(0.4), 1.2, 3.8, "cooked");
        for q in LR {
            if f > 0.6 || q > 0.0 {
                m.r(3.0, 2.8, q * 2.9, 4.6, 2.0, 1.8, [0.0, q * 16.0, 24.0], "cooked", W);
                m.r(5.8, 4.2, q * 3.5, 2.0, 0.7, 0.7, [0.0, q * 16.0, 24.0], "bio_bone", W);
                m.b(6.6, 4.6, q * 3.7, 1.0, 1.2, 1.2, "paper");
            }
        }
        m.steam(-1.0, 5.6, 0.0, 1.5);
    }
    for (i, (x, z)) in [(-5.4, 2.0), (-5.0, -2.2), (-3.0, 3.0), (0.6, -3.3)].into_iter().enumerate() {
        m.b(x, 1.2, z, 1.9, 1.6, 1.8, ["crumb", "fruit_orange", "crumb", "fruit_red"][i]);
    }
}

pub fn game_pie(m: &mut M, _: &Look, f: f32) {
    m.plate(0.0, 0.0, 0.0, 6.4, "gold", W, W);
    m.drum(0.0, 0.9, 0.0, 5.0, 5.2, "crust", "crust", W);
    m.drum(0.0, 5.8, 0.0, 5.5, 1.0, "crust", "crust", hx(0xF8DCB0));
    m.ring(10, 5.2, |m, x, z, a| m.r(x, 6.6, z, 1.7, 1.0, 1.2, [0.0, a, 0.0], "crust", hx(0xFFE8C0)));
    m.ring(4, 2.6, |m, x, z, a| m.r(x, 6.9, z, 1.6, 0.5, 3.0, [-10.0, a, 0.0], "crust", hx(0xE8C080)));
    if f < 0.7 {
        m.r(3.4, 3.6, -3.4, 6.0, 5.6, 0.5, [0.0, 45.0, 0.0], "meat", W);
        m.r(3.6, 3.6, -3.6, 5.0, 1.4, 0.5, [0.0, 45.0, 0.0], "crumb", W);
    }
    // the pheasant it is made of looks out of the top
    m.b(0.0, 6.6, 0.0, 1.8, 3.0, 1.6, "plume");
    m.t(0.0, 9.2, -0.4, 2.0, 1.8, 2.4, "plume", hx(0x3A7A5A));
    m.b(0.0, 9.6, -1.9, 0.7, 0.6, 1.0, "fruit_yellow");
    for q in LR {
        m.b(q * 1.0, 10.0, -0.9, 0.3, 0.5, 0.5, "steel_dark");
    }
    m.r(0.0, 8.6, 3.4, 1.4, 0.6, 7.0, [-40.0, 0.0, 0.0], "plume", hx(0xA06A3A));
}

pub fn covered_dish(m: &mut M, _: &Look, f: f32) {
    m.plate(0.0, 0.0, 0.0, 6.6, "brushed", W, W);
    let dome = |m: &mut M, x: f32, y: f32, z: f32| {
        m.drum(x, y, z, 5.2, 2.6, "brushed", "brushed", W);
        m.drum(x, y + 2.6, z, 4.2, 1.8, "brushed", "brushed", W);
        m.drum(x, y + 4.4, z, 2.6, 1.0, "brushed", "brushed", W);
        m.b(x, y + 5.4, z, 0.8, 0.9, 0.8, "brushed");
        m.b(x, y + 6.2, z, 1.8, 1.0, 1.8, "gold");
    };
    if f > 0.95 {
        dome(m, 0.0, 0.9, 0.0);
    } else if f > 0.04 {
        m.b(-1.0, 1.0, 0.0, 4.6 * f.max(0.4), 2.0, 3.6, "cooked");
        m.b(2.4, 1.0, 1.4, 2.0, 1.6, 2.0, "fruit_orange");
        m.b(2.2, 1.0, -1.6, 2.2, 1.0, 1.8, "veg_leaf");
    }
}

// -------------------------------------------------------------------- sweet things and fruit

pub fn humbugs(m: &mut M, _: &Look, f: f32) {
    m.r(0.0, 1.5, 0.0, 4.4, 3.0, 3.6, [0.0, 14.0, 0.0], "paper", W);
    m.r(-1.0, 3.2, 0.2, 2.4, 1.4, 2.2, [0.0, 30.0, 14.0], "paper", W);
    let n = (5.0 * f).round() as i32;
    for i in 0..n {
        let a = i as f32 * 1.4;
        m.r(1.0 + a.sin() * 1.1, 3.2 + (i % 2) as f32 * 0.5, -0.4 + a.cos() * 1.0, 1.2, 0.9, 1.0, [0.0, a * 40.0, 10.0], ["awning_red", "awning_ochre", "awning_green"][i as usize % 3], W);
    }
    m.r(3.6, 0.5, -1.6, 1.2, 0.9, 1.0, [0.0, 20.0, 0.0], "awning_red", W);
}

pub fn gingerbread(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 7.0, 0.3, 9.0, "paper");
    let g = hx(0xD8A878);
    m.t(0.0, 0.3, 0.6, 3.0, 1.0, 4.0, "cooked", g);
    if f > 0.5 {
        m.t(0.0, 0.3, -2.8, 2.9, 1.0, 2.8, "cooked", g);
        for q in LR {
            m.b(q * 0.7, 1.3, -3.0, 0.5, 0.25, 0.5, "steel_dark");
            m.r(q * 2.2, 0.8, -0.6, 2.4, 1.0, 1.4, [0.0, q * 20.0, 0.0], "cooked", g);
        }
        m.b(0.0, 1.3, -2.1, 1.2, 0.2, 0.3, "milk");
    }
    for q in LR {
        m.r(q * 0.9, 0.8, 3.4, 1.4, 1.0, 2.6, [0.0, q * 8.0, 0.0], "cooked", g);
        m.b(q * 1.0, 1.3, 4.0, 1.2, 0.2, 0.35, "milk");
    }
    for z in [-0.4, 0.8, 2.0] {
        m.b(0.0, 1.3, z, 0.6, 0.35, 0.6, "fruit_red");
    }
}

pub fn cake_slice(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 4.6, 0.35, "paper", "paper", hx(0xFFFFFF));
    m.ring(10, 4.5, |m, x, z, a| m.r(x, 0.2, z, 1.5, 0.3, 1.5, [0.0, a + 45.0, 0.0], "paper", W));
    let k = f.max(0.3);
    let (a, b) = s.one(4, &[("cooked", "milk"), ("crumb", "fruit_red"), ("coffee", "milk"), ("crumb", "fruit_yellow")]);
    for (i, t) in [a, b, a, "milk"].into_iter().enumerate() {
        let h = [1.6, 0.5, 1.6, 0.7][i];
        let y = [0.4, 2.0, 2.5, 4.1][i];
        m.r(0.0, y + h * 0.5, 0.0, 6.0 * k, h, 3.6 - i as f32 * 0.02, [0.0, 8.0, 0.0], t, W);
    }
    m.b(1.6 * k, 4.7, 0.2, 1.4, 1.4, 1.4, "fruit_red");
}

pub fn jelly(m: &mut M, s: &Look, f: f32) {
    m.plate(0.0, 0.0, 0.0, 5.6, "ceramic", W, s.cloth2);
    let c = s.one(5, &[hx(0xE04050), hx(0x60C060), hx(0xF0A030), hx(0x9060D0)]);
    if f > 0.04 {
        m.quick(Motion::Breathe { by: 0.035, every: 0.9 }, [0.0, 1.0, 0.0], |m| {
            for (i, (r, h)) in [(4.0, 1.9), (3.3, 1.7), (2.5, 1.5), (1.5, 1.2)].into_iter().enumerate() {
                if f > i as f32 * 0.22 {
                    let y = [1.0, 2.9, 4.6, 6.1][i];
                    m.drum(0.0, y, 0.0, r, h, "ice", "ice", c);
                    m.ring(6, r * 0.86, |m, x, z, a| m.r(x, y + h * 0.5, z, r * 0.42, h * 0.96, r * 0.42, [0.0, a + 45.0, 0.0], "ice", c.shift(0.08, 1.0, 0.0)));
                }
            }
            if f > 0.8 {
                m.b(0.0, 7.3, 0.0, 1.2, 1.2, 1.2, "fruit_red");
            }
        });
    }
}

pub fn bonbons(m: &mut M, s: &Look, f: f32) {
    m.t(0.0, 0.0, 0.0, 11.0, 2.0, 8.0, "velvet", s.cloth);
    m.b(0.0, 1.8, 0.0, 9.8, 0.5, 6.8, "paper");
    m.r(0.0, 5.6, 4.4, 11.0, 8.0, 0.8, [12.0, 0.0, 0.0], "velvet", s.cloth);
    m.pic(0.0, 2.4, 3.75, 8.6, 5.8, [12.0, 0.0, 0.0], "medallion", W);
    m.b(0.0, 0.6, 0.0, 11.3, 0.7, 8.3, "gold");
    let n = (12.0 * f).round() as usize;
    for i in 0..n {
        let (x, z) = ((i % 4) as f32 * 2.3 - 3.45, (i / 4) as f32 * 2.1 - 2.1);
        m.b(x, 2.2, z, 1.6, 1.1, 1.5, ["coffee", "cooked", "milk", "plaster_pink", "gold"][(i * 7 + s.seed as usize) % 5]);
        m.b(x, 3.2, z, 0.7, 0.3, 0.7, ["milk", "fruit_red", "coffee"][i % 3]);
    }
}

pub fn party_cake(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 13.0, 0.6, 13.0, "ceramic");
    let c = s.one(6, &[hx(0xF8D0DC), hx(0xD8E8F8), hx(0xF8F0D8)]);
    let k = if f > 0.75 { 1.0 } else { 0.72 };
    let x0 = (1.0 - k) * -5.4;
    m.b(x0, 0.6, 0.0, 10.8 * k, 3.6, 10.8, "coffee");
    m.t(x0, 3.4, 0.0, 11.2 * k, 1.3, 11.2, "ceramic", c);
    m.across(6, 10.8 * k, |m, i, x| {
        for q in LR {
            m.t(x + x0, 2.6 - (i % 2) as f32 * 0.7, q * 5.5, 1.5, 1.4 + (i % 2) as f32 * 0.7, 0.5, "ceramic", c);
        }
    });
    if f > 0.4 {
        m.b(0.0, 4.7, 0.0, 6.6, 3.2, 6.6, "coffee");
        m.t(0.0, 7.2, 0.0, 7.0, 1.2, 7.0, "ceramic", c);
        m.across(4, 6.6, |m, i, x| for q in LR { m.t(x, 6.4 - (i % 2) as f32 * 0.6, q * 3.4, 1.4, 1.2 + (i % 2) as f32 * 0.6, 0.5, "ceramic", c) });
        m.four(2.4, 2.4, |m, x, z| m.b(x, 8.4, z, 1.1, 1.0, 1.1, "fruit_red"));
        for x in [-1.0, 0.0, 1.0] {
            m.candle(x * 0.9, 8.4, 0.0, 0.5, 2.2, f > 0.9);
        }
    }
    m.four(4.4, 4.4, |m, x, z| if (x < 0.0) || k > 0.9 { m.b(x, 4.7, z, 1.2, 1.0, 1.2, "fruit_red") });
}

pub fn windfalls(m: &mut M, s: &Look, f: f32) {
    let n = (4.0 * f).ceil() as i32;
    for i in 0..n.max(1) {
        let (x, z) = [(-1.8, 0.6), (1.6, -0.8), (0.4, 2.2), (-0.6, -2.4)][i as usize % 4];
        let t = ["fruit_red", "fruit_yellow", "fruit_green"][(s.h(i as i64) * 3.0) as usize % 3];
        m.r(x, 1.35, z, 2.8, 2.6, 2.8, [0.0, i as f32 * 40.0, 8.0 * i as f32 - 8.0], t, hx(0xD8C0A0));
        m.r(x + 0.9, 1.8, z - 0.9, 1.4, 1.2, 1.5, [0.0, i as f32 * 40.0, 0.0], "coarse_dirt", hx(0xB08860));
    }
    m.r(3.8, 0.2, 1.4, 2.2, 0.25, 1.4, [0.0, 30.0, 0.0], "veg_leaf", hx(0xB09A50));
    m.t(-1.5, 2.6, 0.2, 0.5, 0.3, 0.4, "milk", hx(0xE8F0C0));
}

pub fn pears(m: &mut M, s: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 4.8, 2.8, "ceramic", s.cloth, "ceramic", 0.1);
    let n = (4.0 * f).ceil() as usize;
    for i in 0..n {
        let (x, z, a) = [(-1.9, 0.6, 14.0), (1.8, 0.9, -20.0), (0.1, -1.9, 6.0), (0.2, 0.6, -4.0)][i];
        let y = if i == 3 { 3.4 } else { 1.0 };
        let c = [hx(0xE8F0A0), hx(0xF0D880), hx(0xD8E090)][i % 3];
        m.r(x, y + 1.3, z, 2.7, 2.6, 2.7, [0.0, a, a * 0.4], "fruit_yellow", c);
        m.r(x + a * 0.012, y + 3.0, z, 1.6, 1.6, 1.6, [0.0, a, a * 0.4], "fruit_yellow", c);
        m.b(x + a * 0.02, y + 3.7, z, 0.35, 0.9, 0.35, "dark_planks");
    }
}

pub fn grapes(m: &mut M, s: &Look, f: f32) {
    let (t, c) = s.one(7, &[("fruit_purple", W), ("fruit_green", hx(0xE0F0B0)), ("fruit_purple", hx(0xC080A0))]);
    m.plate(0.0, 0.0, 0.0, 4.8, "brushed", W, W);
    let n = (18.0 * f).round() as i32;
    for i in 0..n {
        let (l, k) = (i / 7, i % 7);
        let a = k as f32 * 0.9 + l as f32 * 0.4;
        let r = 2.5 - l as f32 * 0.7;
        m.b(a.sin() * r - 0.3, 1.0 + l as f32 * 1.2, a.cos() * r * 0.9, 1.5, 1.5, 1.5, t);
        m.q.iter_mut().rev().take(6).for_each(|q| q.tint = [c.0, c.1, c.2]);
    }
    if f > 0.4 {
        m.bar([-0.4, 3.6, 0.0], [2.8, 4.8, 0.6], 0.5, "oak_log", W);
    }
    m.r(3.4, 2.2, -1.8, 3.4, 0.35, 3.0, [12.0, 30.0, 0.0], "veg_leaf", W);
}

pub fn pineapple(m: &mut M, _: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 3.4, 0.5, "gold", "gold", W);
    m.b(0.0, 0.5, 0.0, 1.2, 1.0, 1.2, "gold");
    m.drum(0.0, 1.5, 0.0, 4.0, 0.5, "gold", "gold", W);
    let n = (4.0 * f).ceil() as i32;
    for i in 0..n {
        let y = 2.0 + i as f32 * 1.9;
        let r = [2.4, 2.8, 2.7, 2.2][i as usize % 4];
        m.drum(0.0, y, 0.0, r, 1.95, "fruit_yellow", "fruit_yellow", hx(0xE8B860));
        m.ring(6, r, |m, x, z, a| m.r(x, y + 1.0, z, 1.0, 1.0, 0.6, [0.0, a + i as f32 * 30.0, 45.0], "crust", W));
    }
    if f > 0.6 {
        for l in 0..3 {
            m.ring(5, 1.0, |m, x, z, a| m.r(x * (1.6 - l as f32 * 0.4), 11.0 + l as f32 * 1.6, z * (1.6 - l as f32 * 0.4), 1.0, 0.5, 4.6, [-50.0 - l as f32 * 14.0, a + l as f32 * 36.0, 0.0], "veg_leaf", hx(0x90C080)));
        }
    }
}

// -------------------------------------------------------------------- empty plates

pub fn wooden_bowl(m: &mut M, _: &Look, _: f32) {
    m.vessel(0.0, 0.0, 0.0, 4.0, 3.2, "oak_log", W, "cooked", 0.06);
    m.bar([0.6, 1.4, 0.0], [5.0, 4.0, 1.6], 0.7, "birch_planks", W);
    m.r(0.0, 1.2, -0.2, 2.0, 0.5, 1.6, [0.0, 20.0, 18.0], "birch_planks", W);
}
pub fn pewter(m: &mut M, _: &Look, _: f32) {
    m.plate(0.0, 0.0, 0.0, 5.0, "brushed", hx(0xC0C4C4), hx(0xA8ACB0));
    m.b(-6.4, 0.0, 0.0, 0.7, 0.4, 8.0, "brushed");
    m.across(3, 1.8, |m, _, x| m.b(-6.4 + x, 0.02, -4.4, 0.35, 0.4, 2.6, "brushed"));
    m.b(6.4, 0.0, 1.0, 0.9, 0.5, 5.0, "bio_bone");
    m.b(6.4, 0.0, -3.4, 0.9, 0.35, 4.2, "brushed");
}

// -------------------------------------------------------------------- washing and dressing

pub fn soap_sliver(m: &mut M, _: &Look, _: f32) {
    m.r(0.0, 0.3, 0.0, 6.0, 0.6, 4.2, [0.0, 6.0, 0.0], "tin", hx(0xC8C0B0));
    m.r(0.2, 1.0, 0.0, 3.8, 0.9, 2.2, [0.0, -12.0, 3.0], "wax", hx(0xD8E0B8));
    m.b(-1.4, 1.3, 0.2, 0.9, 0.5, 0.8, "milk");
    m.r(0.6, 1.5, 0.3, 2.2, 0.15, 0.15, [0.0, 40.0, 0.0], "hair", hx(0x4A3A30));
}
pub fn comb(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 0.0, 1.0, 7.4, 0.6, 1.4, "bio_bone");
    m.across(12, 7.0, |m, i, x| if i != 7 { m.b(x, 0.05, -0.7, 0.3, 0.45, 2.4, "bio_bone") });
    for q in LR {
        m.b(q * 3.5, 0.0, -0.7, 0.6, 0.6, 2.4, "bio_bone");
    }
}
pub fn razor(m: &mut M, _: &Look, _: f32) {
    m.vessel(-1.8, 0.0, 0.4, 2.2, 3.4, "porcelain", W, "milk", 0.9);
    m.b(-1.8, 2.2, 0.4, 2.0, 2.0, 2.0, "wool");
    m.bar([-1.4, 3.6, 0.4], [1.0, 7.4, 1.4], 1.2, "dark_planks", W);
    m.r(3.0, 0.4, -0.4, 1.0, 0.7, 5.4, [0.0, 14.0, 0.0], "bio_bone", W);
    m.r(4.0, 0.5, 2.0, 1.1, 0.4, 4.4, [0.0, 52.0, 0.0], "brushed", W);
}
pub fn hairbrush(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 1.2, -1.6, 3.6, 0.9, 5.0, "brushed");
    m.b(0.0, 2.0, -1.6, 2.6, 0.4, 3.8, "brushed");
    m.t(0.0, 2.35, -1.6, 1.4, 0.3, 1.8, "ceramic", s.cloth);
    m.b(0.0, 1.3, 3.2, 1.3, 0.8, 5.0, "brushed");
    m.b(0.0, 1.2, 5.6, 1.9, 1.0, 1.4, "brushed");
    for i in 0..15 {
        m.b((i % 5) as f32 * 0.7 - 1.4, 0.0, (i / 5) as f32 * 1.5 - 3.1, 0.35, 1.25, 0.35, "steel_dark");
    }
    m.bar([-1.0, 1.1, -2.0], [1.4, 0.3, 0.6], 0.16, "hair", hx(0x9A6A40));
}
pub fn scent(m: &mut M, s: &Look, f: f32) {
    let c = s.one(8, &[hx(0xE0A0C0), hx(0xE8C070), hx(0xA0C0E8), hx(0xB890D8)]);
    poured(m, 0.0, 0.7, 0.0, 2.6, 2.6, "ice", c, f);
    m.r(0.0, 2.2, 0.0, 3.6, 3.4, 3.6, [0.0, 45.0, 0.0], "glass", W);
    m.b(0.0, 0.0, 0.0, 3.6, 0.5, 3.6, "gold");
    m.b(0.0, 3.8, 0.0, 1.6, 0.9, 1.6, "gold");
    m.r(0.0, 5.6, 0.0, 1.8, 1.8, 1.8, [45.0, 45.0, 0.0], "ice", c.mix(W, 0.5));
    m.bar([0.8, 4.2, 0.0], [3.2, 3.4, 0.0], 0.5, "gold", W);
    m.t(3.8, 2.2, 0.0, 1.8, 1.8, 1.8, "velvet", s.cloth);
    m.b(3.8, 0.6, 0.0, 0.5, 1.7, 0.5, "gold");
}

// -------------------------------------------------------------------- kept for no reason

pub fn lucky_coin(m: &mut M, _: &Look, _: f32) {
    m.r(-1.2, 0.5, 0.0, 2.6, 0.45, 2.6, [0.0, 20.0, 9.0], "coin", hx(0xC0A070));
    m.r(-1.2, 0.5, 0.0, 2.4, 0.43, 2.4, [0.0, 65.0, 9.0], "coin", hx(0xC0A070));
    m.b(-1.2, 0.6, 0.6, 0.6, 0.3, 0.6, "steel_dark");
    for (a, b) in [([-1.0, 0.7, 0.8], [1.4, 0.3, 2.2]), ([1.4, 0.3, 2.2], [3.2, 0.3, 0.4]), ([3.2, 0.3, 0.4], [1.8, 0.3, -1.6]), ([1.8, 0.3, -1.6], [-0.8, 0.6, 0.2])] {
        m.bar(a, b, 0.4, "rope", W);
    }
}
pub fn lock_of_hair(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 6.0, 1.2, 4.4, "tin");
    m.b(0.0, 1.0, 0.0, 5.2, 0.3, 3.6, "paper");
    let c = s.one(9, &[hx(0x3A2418), hx(0xC89A50), hx(0x8A4020), hx(0xB0B0B0)]);
    m.t(0.0, 1.3, 0.0, 3.6, 0.6, 0.9, "hair", c);
    m.r(1.6, 1.6, 0.6, 1.8, 0.6, 0.8, [0.0, -50.0, 0.0], "hair", c);
    m.b(-0.6, 1.4, 0.0, 0.7, 0.8, 1.2, "fruit_red");
    m.r(0.0, 3.0, 2.8, 6.0, 4.4, 0.4, [18.0, 0.0, 0.0], "tin", W);
    m.pic(0.0, 1.0, 2.5, 4.4, 3.4, [18.0, 0.0, 0.0], "art_face", W);
}
pub fn locket(m: &mut M, _: &Look, _: f32) {
    for (x, a) in [(-1.35, 0.0), (1.35, -12.0)] {
        m.r(x, 0.45, 0.0, 2.4, 0.5, 3.0, [0.0, 0.0, a], "gold", W);
        m.r(x, 0.74, 0.0, 1.6, 0.14, 2.2, [0.0, 0.0, a], "plaster_cream", W);
        m.r(x, 0.84, -0.1, 0.9, 0.12, 1.1, [0.0, 0.0, a], "hide", W);
    }
    m.swag([0.0, 0.9, 1.5], [3.0, 0.3, 4.0], 0.3, 0.35, "gold", W);
    m.swag([3.0, 0.3, 4.0], [-3.2, 0.3, 3.6], 0.1, 0.35, "gold", W);
    m.swag([-3.2, 0.3, 3.6], [0.0, 0.9, 1.5], 0.3, 0.35, "gold", W);
}
pub fn miniature(m: &mut M, _: &Look, _: f32) {
    for (w, h) in [(6.0, 5.6), (4.4, 7.4), (5.4, 6.6)] {
        m.r(0.0, 4.2, 0.4, w, h, 1.0, [10.0, 0.0, 0.0], "gold", W);
    }
    m.pic(0.0, 1.7, -0.24, 4.2, 5.2, [10.0, 0.0, 0.0], "art_face", W);
    m.r(0.0, 8.0, 1.0, 1.8, 1.0, 0.9, [10.0, 0.0, 0.0], "gold", W);
    m.bar([0.0, 4.0, 1.0], [0.0, 0.2, 3.4], 0.7, "gold", W);
    m.b(0.0, 0.0, 0.0, 4.0, 0.7, 1.4, "gold");
}
pub fn music_box(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 10.0, 4.4, 7.6, "inlay");
    m.b(0.0, 0.0, 0.0, 10.6, 0.8, 8.2, "gold");
    m.t(0.0, 4.2, 0.0, 9.0, 0.5, 6.6, "velvet", s.cloth);
    m.r(0.0, 8.0, 4.0, 10.0, 7.4, 0.9, [10.0, 0.0, 0.0], "inlay", W);
    m.pic(0.0, 5.0, 3.35, 8.0, 5.8, [10.0, 0.0, 0.0], "packed_ice", hx(0xE4F0F6));
    m.b(5.6, 2.0, 1.0, 1.4, 0.7, 0.7, "gold");
    m.b(6.2, 1.4, 1.0, 0.6, 1.9, 1.4, "gold");
    let turn = |m: &mut M| {
        // she has been dancing for a hundred years
        m.drum(0.0, 4.7, -0.4, 1.6, 0.4, "gold", "gold", W);
        m.b(0.0, 5.1, -0.4, 0.4, 2.0, 0.4, "ceramic");
        m.drum(0.0, 6.6, -0.4, 1.7, 0.7, "milk", "milk", hx(0xF8D0D8));
        m.b(0.0, 7.2, -0.4, 0.9, 1.6, 0.7, "ceramic");
        m.b(0.0, 8.8, -0.4, 0.9, 1.0, 0.9, "ceramic");
        for q in LR {
            m.bar([q * 0.4, 8.4, -0.4], [q * 0.9, 10.4, -0.4], 0.3, "ceramic", W);
        }
    };
    m.quick(if f < 0.5 { Motion::Spin { axis: Vec3::Y, rate: 0.35 } } else { Motion::Spin { axis: Vec3::Y, rate: 0.0 } }, [0.0, 4.7, -0.4], turn);
}

// -------------------------------------------------------------------- pastimes

pub fn knucklebones(m: &mut M, s: &Look, _: f32) {
    for i in 0..5 {
        let h = |k: i64| s.h(i * 4 + k);
        let (x, z) = ((h(0) - 0.5) * 7.0, (h(1) - 0.5) * 6.0);
        m.r(x, 0.6, z, 2.0, 1.1, 1.0, [0.0, h(2) * 180.0, 0.0], "bio_bone", W);
        m.r(x, 0.7, z, 1.0, 1.3, 1.6, [0.0, h(2) * 180.0, 0.0], "bio_bone", hx(0xF0E4C8));
    }
}
pub fn dice_cup(m: &mut M, s: &Look, _: f32) {
    m.tube([-3.6, 2.0, 1.0], [1.0, 2.2, -0.4], 1.9, "steel_dark", "leather", W);
    m.r(0.8, 2.2, -0.4, 0.9, 4.2, 4.2, [0.0, 17.0, 0.0], "leather", hx(0xD0B090));
    for (i, (x, z)) in [(3.6, -1.4), (4.6, 1.2), (2.4, 2.4)].into_iter().enumerate() {
        m.r(x, 0.75, z, 1.5, 1.5, 1.5, [0.0, s.h(i as i64) * 90.0, 0.0], "bio_bone", hx(0xFFF8E8));
        m.r(x, 1.52, z, 0.4, 0.1, 0.4, [0.0; 3], "steel_dark", W);
        m.r(x - 0.1, 0.8, z - 0.8, 0.4, 0.4, 0.2, [0.0; 3], "steel_dark", W);
    }
}
pub fn cards(m: &mut M, s: &Look, _: f32) {
    m.r(-3.0, 0.9, 0.4, 3.0, 1.8, 4.4, [0.0, 6.0, 0.0], "paper", W);
    m.r(-3.0, 1.85, 0.4, 2.7, 0.12, 4.0, [0.0, 6.0, 0.0], "damask", s.cloth);
    for i in 0..5 {
        let k = i as f32 - 2.0;
        m.r(3.0 + k * 0.9, 0.2 + i as f32 * 0.09, 0.2 + k.abs() * 0.3, 2.8, 0.1, 4.2, [0.0, -k * 14.0, 0.0], "ceramic", W);
        m.r(3.0 + k * 0.9, 0.27 + i as f32 * 0.09, 0.2 + k.abs() * 0.3, 0.9, 0.1, 0.9, [0.0, 45.0 - k * 14.0, 0.0], if i % 2 == 0 { "fruit_red" } else { "steel_dark" }, W);
    }
}
pub fn backgammon(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 18.0, 1.4, 14.0, "dark_planks");
    for q in LR {
        m.t(q * 4.4, 1.2, 0.0, 7.6, 0.4, 12.4, "cloth", hx(0x3A6A4A));
        for i in 0..6 {
            let x = q * 4.4 - 3.1 + i as f32 * 1.24;
            for p in LR {
                m.r(x, 1.68, p * 3.9, 0.7, 0.12, 4.0, [0.0; 3], if (i + (p > 0.0) as i32) % 2 == 0 { "plaster_red" } else { "wax" }, W);
            }
            if s.h(i as i64 + (q > 0.0) as i64 * 7) > 0.45 {
                m.drum(x, 1.75, if i % 2 == 0 { -5.0 } else { 5.0 }, 0.62, 0.6, if i % 2 == 0 { "wax" } else { "steel_dark" }, if i % 2 == 0 { "wax" } else { "steel_dark" }, W);
            }
        }
        m.b(q * 9.2, 0.0, 0.0, 0.8, 2.6, 14.6, "teak_planks");
        m.b(0.0, 0.05, q * 7.0, 18.0, 2.5, 0.8, "teak_planks");
    }
    m.b(0.0, 0.0, 0.0, 1.2, 2.7, 13.4, "teak_planks");
}
pub fn ivory_chess(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 18.0, 2.4, 18.0, "inlay");
    m.b(0.0, 2.0, 0.0, 16.6, 0.8, 16.6, "black_marble");
    m.mat(0.0, 2.95, 0.0, 15.0, 15.0, 0.0, "tile_check", W);
    m.mat(0.0, 3.0, 0.0, 7.4, 7.4, 0.0, "tile_check", W);
    m.four(8.2, 8.2, |m, x, z| m.b(x, 0.0, z, 2.2, 3.4, 2.2, "gold"));
    for i in 0..14 {
        let white = i % 2 == 0;
        let h = |k: i64| s.h(30 + i * 3 + k);
        let (x, z) = ((h(0) * 7.0).floor() * 1.9 - 5.7, if white { -5.6 + (h(1) * 3.0).floor() * 1.9 } else { 1.9 + (h(1) * 3.0).floor() * 1.9 });
        let (t, c) = if white { ("bio_bone", hx(0xFFFAEE)) } else { ("fruit_red", hx(0xA04040)) };
        let tall = 1.6 + h(2) * 1.8;
        m.t(x, 3.0, z, 1.3, 0.5, 1.3, t, c);
        m.t(x, 3.5, z, 0.7, tall, 0.7, t, c);
        m.t(x, 3.5 + tall, z, 1.0, 0.7, 1.0, t, c);
    }
}

pub fn rag_doll(m: &mut M, s: &Look, _: f32) {
    m.t(0.0, 0.0, 0.6, 3.6, 3.2, 2.6, "cloth_twill", s.cloth);
    m.r(0.0, 4.4, 0.8, 3.0, 2.8, 2.6, [0.0, 0.0, 9.0], "sackcloth", hx(0xFFF0D8));
    for q in LR {
        m.bar([q * 1.4, 0.8, -0.2], [q * 2.2, 0.6, -4.2], 1.1, "ticking", W);
        m.b(q * 2.2, 0.0, -4.6, 1.3, 1.6, 1.2, "dark_planks");
        m.bar([q * 1.6, 2.8, 0.6], [q * 3.2, 0.7, -0.6], 0.9, "sackcloth", W);
        m.b(q * 0.7, 4.4, -0.6, 0.6, 0.6, 0.35, "steel_dark");
    }
    m.b(0.2, 3.5, -0.6, 1.2, 0.3, 0.3, "fruit_red");
    m.r(0.2, 5.9, 1.0, 3.4, 1.0, 3.2, [0.0, 0.0, 9.0], "wool", hx(0xB07040));
}
pub fn tin_soldiers(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 2.0, 11.0, 1.4, 5.0, "crate");
    m.t(0.0, 1.2, 2.0, 9.8, 0.4, 4.0, "paper", s.cloth2);
    for i in 0..7 {
        let fallen = i == 5;
        let (x, z) = ((i % 4) as f32 * 2.6 - 4.0 + (i / 4) as f32 * 1.2, -1.8 - (i / 4) as f32 * 2.2);
        if fallen {
            m.r(x, 0.6, z, 3.4, 0.9, 0.9, [0.0, 30.0, 0.0], "fruit_red", W);
            continue;
        }
        m.b(x, 0.0, z, 1.6, 0.3, 1.2, "fruit_green");
        m.b(x, 0.3, z, 0.9, 1.2, 0.7, "milk");
        m.b(x, 1.5, z, 1.1, 1.4, 0.8, ["fruit_red", "cladding_blue"][s.seed as usize % 2]);
        m.b(x, 2.9, z, 0.7, 0.7, 0.7, "hide");
        m.b(x, 3.6, z, 0.8, 1.1, 0.8, "steel_dark");
        m.b(x + 0.7, 1.6, z - 0.2, 0.25, 3.2, 0.25, "brushed");
    }
}
pub fn rocking_horse(m: &mut M, s: &Look, _: f32) {
    let c = s.one(3, &[hx(0xF0ECE4), hx(0xC8A070), hx(0x9A9A9E)]);
    for q in LR {
        m.r(q * 5.0, 2.2, -7.4, 1.6, 1.8, 14.0, [11.0, 0.0, 0.0], "fruit_red", W);
        m.r(q * 5.0, 2.2, 7.4, 1.6, 1.8, 14.0, [-11.0, 0.0, 0.0], "fruit_red", W);
        m.b(q * 5.0, 0.1, 0.0, 1.6, 1.8, 5.0, "fruit_red");
        m.bar([q * 3.0, 17.0, -6.4], [q * 4.8, 3.0, -9.4], 2.4, "fur", c);
        m.bar([q * 3.0, 17.0, 6.4], [q * 4.8, 3.0, 9.4], 2.4, "fur", c);
        m.b(q * 2.7, 31.6, -14.2, 0.9, 1.4, 1.4, "steel_dark");
        m.r(q * 1.8, 35.6, -10.6, 1.2, 2.8, 1.4, [-12.0, 0.0, 0.0], "fur", c);
    }
    for z in [-9.0, 9.0] {
        m.b(0.0, 2.6, z, 10.0, 1.2, 2.0, "gold");
    }
    m.t(0.0, 15.0, 0.0, 8.0, 8.4, 17.0, "fur", c);
    m.r(0.0, 26.0, -9.0, 5.4, 13.0, 6.0, [-26.0, 0.0, 0.0], "fur", c);
    m.r(0.0, 31.0, -14.6, 4.8, 5.0, 10.0, [-24.0, 0.0, 0.0], "fur", c);
    m.r(0.0, 28.4, -7.0, 1.6, 14.0, 4.0, [-26.0, 0.0, 0.0], "hair", s.cloth2);
    m.bar([0.0, 22.0, 8.0], [0.0, 10.0, 14.0], 2.2, "hair", s.cloth2);
    m.t(0.0, 23.0, 0.6, 8.6, 1.4, 8.0, "velvet", s.cloth);
    m.t(0.0, 24.2, 3.6, 7.0, 2.4, 2.0, "leather", W);
    m.b(0.0, 15.6, 0.6, 8.6, 8.4, 1.4, "leather");
    m.r(0.0, 29.0, -17.4, 5.2, 1.0, 1.0, [0.0; 3], "leather", W);
}
pub fn dolls_house(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 34.0, 2.0, 16.0, "teak_planks");
    m.b(0.0, 2.0, 6.0, 30.0, 26.0, 1.0, "plaster_cream");
    for q in LR {
        m.b(q * 14.6, 2.0, 0.4, 1.0, 26.0, 11.8, "red_brick");
        m.r(q * 8.4, 33.4, 0.0, 21.0, 1.2, 14.6, [0.0, 0.0, q * -34.0], "roof_slate", W);
    }
    m.b(0.0, 2.0, 0.4, 0.8, 25.6, 11.6, "plaster_cream");
    for y in [2.0, 14.6, 27.2] {
        m.b(0.0, y, 0.4, 29.0, 0.8, 12.0, "parquet");
    }
    m.b(0.0, 28.0, 4.6, 16.0, 7.0, 1.0, "plaster_cream");
    m.b(9.0, 34.0, 2.0, 3.0, 7.0, 3.0, "red_brick");
    // four rooms, and a family at home in them
    m.b(-10.6, 2.8, 3.4, 4.0, 3.0, 2.6, "teak_planks");
    m.b(-5.0, 2.8, 2.0, 3.4, 2.0, 3.0, "oak_planks");
    m.b(6.0, 2.8, 4.4, 6.0, 5.0, 1.6, "marble");
    m.glow(6.0, 3.0, 3.5, 3.0, 2.4, 0.3, "ember", W);
    m.t(11.0, 2.8, 1.6, 3.0, 2.4, 3.0, "cloth", s.cloth);
    m.b(-8.6, 15.4, 2.6, 5.0, 1.8, 7.0, "teak_planks");
    m.t(-8.6, 17.0, 1.8, 4.8, 0.8, 5.2, "cloth", s.cloth);
    m.b(-3.0, 15.4, 4.4, 3.0, 5.0, 1.6, "oak_planks");
    m.b(10.4, 15.4, 4.4, 3.0, 6.6, 1.6, "teak_planks");
    for (x, y, z, t) in [(-2.4, 2.8, -1.0, "cladding_blue"), (4.0, 2.8, 0.0, "fruit_red"), (6.4, 15.4, 1.0, "milk")] {
        m.b(x, y, z, 1.4, 3.0, 1.0, t);
        m.b(x, y + 3.0, z, 1.0, 1.1, 1.0, "hide");
        m.b(x, y + 3.9, z, 1.1, 0.4, 1.1, "dark_planks");
    }
    // the front swings open; there is one more of them than there should be, upstairs, facing the wall
    m.b(3.0, 15.4, 5.0, 1.2, 4.0, 0.8, "steel_dark");
    if f < 0.5 {
        m.b(0.0, 2.0, -6.2, 30.0, 26.0, 0.9, "red_brick");
        for (x, y) in [(-9.0, 6.0), (9.0, 6.0), (-9.0, 17.6), (0.0, 17.6), (9.0, 17.6)] {
            m.b(x, y, -6.6, 4.6, 6.0, 0.6, "glass_pane");
        }
        m.b(0.0, 2.0, -6.7, 4.4, 9.0, 0.8, "door_green");
    } else {
        for q in LR {
            m.b(q * 15.8, 2.0, -12.6, 0.9, 26.0, 13.0, "red_brick");
            m.b(q * 16.3, 6.0, -12.6, 0.5, 6.0, 4.0, "glass_pane");
            m.b(q * 16.3, 17.6, -12.6, 0.5, 6.0, 4.0, "glass_pane");
        }
    }
}

// -------------------------------------------------------------------- to read

pub fn old_papers(m: &mut M, s: &Look, _: f32) {
    for i in 0..5 {
        let h = |k: i64| s.h(i * 3 + k) - 0.5;
        m.r(h(0) * 1.6, 0.35 + i as f32 * 0.5, h(1) * 1.4, 5.6 + h(2) * 1.6, 0.4, 4.2, [0.0, h(0) * 40.0, 0.0], ["paper", "playbill", "ledger_page"][i as usize % 3], hx(0xE0D0B0));
    }
    m.b(0.0, 0.0, 0.0, 0.5, 3.0, 5.4, "rope");
    m.b(0.0, 0.05, 0.0, 7.4, 2.98, 0.5, "rope");
    m.r(1.6, 3.0, 1.0, 2.6, 0.15, 1.6, [0.0, 24.0, 0.0], "fruit_yellow", W);
}
pub fn almanac(m: &mut M, _: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 6.6, 1.0, 9.0, "paper");
    m.mat(0.0, 1.06, 0.0, 6.6, 9.0, 0.0, "playbill", W);
    m.r(2.9, 1.2, -3.8, 1.8, 0.2, 1.8, [14.0, 30.0, 0.0], "paper", W);
    m.b(-2.6, 0.4, 4.6, 0.5, 0.5, 1.6, "rope");
}
pub fn diary(m: &mut M, s: &Look, f: f32) {
    let c = s.one(4, &[hx(0xA06070), hx(0x6078A0), hx(0x709070)]);
    if f < 0.5 {
        for q in LR {
            m.r(q * 2.9, 0.7, 0.0, 5.6, 0.9, 7.6, [0.0, 0.0, q * -4.0], "ledger_page", W);
        }
        m.t(0.0, 0.0, 0.0, 12.0, 0.35, 8.4, "leather", c);
        return;
    }
    m.t(0.0, 0.0, 0.0, 6.0, 0.4, 8.0, "leather", c);
    m.b(0.2, 0.4, 0.0, 5.4, 1.3, 7.4, "paper");
    m.t(0.0, 1.7, 0.0, 6.0, 0.4, 8.0, "leather", c);
    m.t(-2.9, 0.0, 0.0, 0.4, 2.1, 8.0, "leather", c);
    m.b(2.6, 0.6, 0.0, 1.0, 1.7, 1.6, "brass");
    m.b(1.4, 2.05, 0.0, 2.4, 0.3, 1.2, "leather");
    m.r(0.4, 2.3, 2.6, 4.8, 0.5, 0.5, [0.0, 24.0, 0.0], "fruit_yellow", W);
}
pub fn atlas(m: &mut M, _: &Look, f: f32) {
    if f < 0.5 {
        m.t(0.0, 0.0, 0.0, 18.0, 0.5, 11.0, "leather", hx(0x90B0D0));
        for (q, t) in [(-1.0, "map"), (1.0, "seachart")] {
            m.b(q * 4.4, 0.5, 0.0, 8.4, 1.3, 10.4, "paper");
            m.mat(q * 4.4, 1.86, 0.0, 8.2, 10.2, 0.0, t, W);
        }
        return;
    }
    m.t(0.0, 0.0, 0.0, 9.6, 0.5, 11.6, "leather", hx(0x90B0D0));
    m.b(0.3, 0.5, 0.0, 8.8, 1.7, 10.8, "paper");
    m.t(0.0, 2.2, 0.0, 9.6, 0.5, 11.6, "leather", hx(0x90B0D0));
    m.t(-4.7, 0.0, 0.0, 0.5, 2.7, 11.6, "leather", hx(0x90B0D0));
    m.four(4.0, 5.0, |m, x, z| m.b(x, 2.4, z, 1.6, 0.5, 1.6, "brass"));
    m.mat(0.2, 2.76, 0.0, 5.4, 5.4, 0.0, "medallion", W);
}
pub fn psalter(m: &mut M, s: &Look, f: f32) {
    m.r(0.0, 2.4, 0.0, 11.0, 1.0, 8.0, [-14.0, 0.0, 0.0], "gold", W);
    m.b(0.0, 0.0, 1.0, 6.0, 1.8, 4.0, "gold");
    m.b(0.0, 1.2, 3.0, 3.0, 2.4, 1.0, "gold");
    if f < 0.5 {
        for q in LR {
            m.r(q * 3.2, 3.6, 0.0, 6.2, 1.2, 8.4, [-14.0, 0.0, q * -3.0], "paper", W);
            m.r(q * 3.2, 4.25, 0.0, 5.0, 0.2, 7.0, [-14.0, 0.0, q * -3.0], ["saint", "damask"][(q > 0.0) as usize], if q > 0.0 { hx(0xF0E0C0) } else { W });
        }
        m.r(4.6, 4.2, -0.6, 1.0, 0.3, 9.0, [-14.0, 0.0, 0.0], "fruit_red", W);
    } else {
        m.r(0.0, 4.0, 0.0, 7.4, 2.2, 8.6, [-14.0, 0.0, 0.0], "paper", W);
        m.r(0.0, 5.3, -0.3, 7.8, 0.6, 9.0, [-14.0, 0.0, 0.0], "velvet", s.cloth);
        m.r(0.0, 2.8, 0.3, 7.8, 0.5, 9.0, [-14.0, 0.0, 0.0], "velvet", s.cloth);
        m.r(0.0, 5.7, -0.4, 3.0, 0.5, 3.0, [-14.0, 0.0, 0.0], "gold", W);
        m.r(0.0, 6.0, -0.5, 1.2, 0.6, 1.2, [-14.0, 0.0, 0.0], "fruit_red", W);
    }
}

// -------------------------------------------------------------------- to smoke

pub fn clay_pipe(m: &mut M, _: &Look, f: f32) {
    m.bar([-5.0, 0.5, 0.6], [3.2, 0.7, 0.0], 0.6, "ceramic", W);
    m.r(4.0, 1.4, 0.0, 1.8, 2.6, 1.8, [0.0, 0.0, -18.0], "ceramic", W);
    m.r(4.3, 2.8, 0.0, 1.3, 0.4, 1.3, [0.0, 0.0, -18.0], if f < 0.5 { "ember" } else { "steel_dark" }, W);
    m.r(3.6, 0.3, 0.0, 0.8, 0.6, 0.8, [0.0; 3], "ceramic", W);
    if f < 0.5 {
        m.steam(4.4, 3.0, 0.0, 0.8);
    }
}
pub fn briar(m: &mut M, _: &Look, f: f32) {
    m.r(2.8, 1.8, 0.0, 2.6, 3.4, 2.6, [0.0, 0.0, -8.0], "teak_planks", hx(0xD08060));
    m.r(3.0, 3.6, 0.0, 1.7, 0.4, 1.7, [0.0, 0.0, -8.0], if f < 0.5 { "ember" } else { "steel_dark" }, W);
    m.bar([1.8, 1.0, 0.0], [-1.6, 2.0, 0.0], 1.1, "teak_planks", hx(0xD08060));
    m.bar([-1.6, 2.0, 0.0], [-5.0, 3.6, 0.0], 0.8, "steel_dark", W);
    m.bar([-1.3, 1.9, 0.0], [-1.9, 2.1, 0.0], 1.3, "brushed", W);
    m.r(2.2, 0.3, 0.0, 3.0, 0.5, 2.0, [0.0; 3], "teak_planks", W);
    if f < 0.5 {
        m.steam(3.2, 3.8, 0.0, 0.8);
    }
}
pub fn snuffbox(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 5.0, 1.4, 3.6, "gold");
    m.t(0.0, 0.4, 0.0, 5.2, 0.6, 3.8, "ceramic", s.cloth);
    m.b(0.0, 1.3, 0.0, 4.2, 0.3, 2.8, "coarse_dirt");
    if f < 0.5 {
        m.r(0.0, 3.0, 2.2, 5.0, 3.6, 0.6, [14.0, 0.0, 0.0], "gold", W);
        m.pic(0.0, 1.5, 1.76, 3.8, 2.8, [14.0, 0.0, 0.0], "art_land", W);
    } else {
        m.b(0.0, 1.5, 0.0, 5.0, 0.7, 3.6, "gold");
        m.mat(0.0, 2.26, 0.0, 3.8, 2.6, 0.0, "art_face", W);
    }
}
pub fn cigars(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 10.0, 2.6, 7.0, "teak_planks");
    m.b(0.0, 2.2, 0.0, 9.0, 0.5, 6.0, "paper");
    m.across((6.0 * f.max(0.1)).round().max(1.0) as usize, 7.8, |m, _, x| {
        m.b(x, 2.6, 0.0, 1.1, 1.0, 5.6, "cooked");
        m.b(x, 2.55, -0.8, 1.2, 1.1, 0.9, "gold");
    });
    m.r(0.0, 5.0, 4.0, 10.0, 6.0, 0.7, [14.0, 0.0, 0.0], "teak_planks", W);
    m.pic(0.0, 2.6, 3.55, 8.4, 4.8, [14.0, 0.0, 0.0], "art_land", hx(0xFFE8C0));
    m.b(0.0, 1.0, -3.6, 1.6, 1.4, 0.5, "brass");
}

// -------------------------------------------------------------------- found among all of them

pub fn cake_case(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier >= 3 { "gold" } else { "brushed" };
    m.b(0.0, 0.0, 0.0, 33.0, 14.0, 20.0, s.panel);
    m.b(0.0, 13.6, 0.0, 34.6, 1.6, 21.6, s.wood2);
    m.four(16.2, 9.4, |m, x, z| m.b(x, 15.2, z, 1.2, 45.0, 1.2, t));
    for y in [30.0, 44.6, 59.4] {
        m.b(0.0, y, 0.0, 33.4, 1.0, 19.8, if y > 50.0 { t } else { "glass" });
        for q in LR {
            m.b(0.0, y + 0.05, q * 9.4, 32.0, 0.9, 1.2, t);
        }
    }
    for q in LR {
        m.b(q * 16.2, 15.4, 0.0, 0.5, 44.0, 17.6, "glass");
        m.b(q * 8.0, 15.4, -9.5, 15.4, 44.0, 0.5, "glass");
    }
    m.b(0.0, 15.2, -9.6, 1.0, 44.2, 1.0, t);
    m.glow(0.0, 58.6, 0.0, 26.0, 0.7, 3.0, "lamp_white", W);
    for r in 0..3 {
        let y = [15.3, 31.1, 45.7][r];
        for c in 0..2 {
            // a whole cake, with a piece gone from one of them
            let k = r * 2 + c;
            let (body, top, dot) = [("coffee", "milk", "fruit_red"), ("crumb", "milk", "fruit_red"), ("cooked", "fruit_orange", "milk"), ("coffee", "coffee", "milk"), ("crumb", "plaster_pink", "fruit_red"), ("crumb", "fruit_yellow", "milk")][(k + s.seed as usize) % 6];
            let x = c as f32 * 15.0 - 7.5;
            m.drum(x, y, 0.0, 3.0, 1.6, "ceramic", "ceramic", W);
            m.drum(x, y + 1.6, 0.0, 6.2, 0.6, "ceramic", "ceramic", W);
            m.drum(x, y + 2.2, 0.0, 5.2, 3.6, body, body, W);
            m.drum(x, y + 5.8, 0.0, 5.4, 1.2, top, top, W);
            m.ring(6, 4.0, |m, a, b, _| m.b(x + a, y + 7.0, b, 1.3, 1.2, 1.3, dot));
            if k % 3 == 1 {
                m.r(x + 2.0, y + 4.4, -4.6, 3.4, 4.6, 3.4, [0.0, 45.0, 0.0], body, hx(0xD0C0B0));
            }
        }
    }
}

pub fn lamp_cluster(m: &mut M, s: &Look, f: f32) {
    let c = match s.culture { 2 | 3 => hx(0xE4DDB8), 6 => hx(0xC8A070), 8 => hx(0xE8D8B0), _ => hx(0xD8D0A8) };
    let t = if s.culture == 6 { "copper" } else { "plastic" };
    for x in [-10.0, 10.0] {
        m.b(x, 9.0, 0.0, 1.0, 17.0, 1.0, "steel_dark");
        m.b(x, 25.0, 0.0, 3.6, 1.0, 3.6, "steel_dark");
        m.t(x, 5.4, 0.0, 10.0, 4.0, 10.0, t, c);
        m.t(x, 9.2, 0.0, 5.0, 1.6, 5.0, t, c.scale(0.9));
        for q in LR {
            m.t(x + q * 7.6, 2.0, 0.0, 3.0, 4.0, 18.0, t, c);
            m.t(x, 2.0, q * 7.6, 12.4, 4.0, 3.0, t, c);
        }
        m.t(x, 4.4, 0.0, 13.0, 1.6, 13.0, t, c.scale(0.8));
        if f > 0.5 { m.glow(x, 3.4, 0.0, 12.0, 1.0, 12.0, "lamp_white", W) } else { m.b(x, 3.4, 0.0, 12.0, 1.0, 12.0, "ceramic") }
    }
    m.t(0.0, 2.6, 0.0, 3.0, 3.0, 12.0, t, c.scale(0.86));
}

pub fn ceiling_fan(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 12.6, 0.0, 6.0, 2.4, 6.0, s.metal);
    m.b(0.0, 6.0, 0.0, 1.2, 8.0, 1.2, s.metal);
    m.drum(0.0, 3.0, 0.0, 3.8, 3.6, s.metal, s.metal, W);
    m.drum(0.0, 1.4, 0.0, 2.6, 1.8, "brass", "brass", W);
    m.links(3.0, 0.0, 0.0, 3.0);
    let rate = if f < 0.5 { 1.7 } else { 0.55 };
    m.quick(Motion::Spin { axis: Vec3::Y, rate }, [0.0, 4.4, 0.0], |m| {
        for i in 0..if s.tier >= 3 { 5 } else { 4 } {
            let a = i as f32 * 360.0 / if s.tier >= 3 { 5.0 } else { 4.0 };
            let (q, c) = a.to_radians().sin_cos();
            m.r(q * 5.0, 4.4, c * 5.0, 1.6, 0.7, 5.0, [0.0, a, 0.0], "brass", W);
            m.r(q * 14.0, 4.4, c * 14.0, 5.2, 0.6, 15.0, [0.0, a, 9.0], s.wood2, W);
            m.r(q * 14.0, 4.75, c * 14.0, 3.8, 0.35, 13.0, [0.0, a, 9.0], if s.tier >= 3 { "rush" } else { s.wood }, W);
        }
    });
}

pub fn store_rack(m: &mut M, s: &Look, f: f32) {
    let wood = if s.tier >= 3 { "dark_planks" } else { s.wood };
    for q in LR {
        for p in LR {
            m.b(q * 30.0, 0.0, p * 8.6, 3.0, 60.0, 3.0, wood);
            m.b(q * 30.0, 0.0, p * 8.6, 4.2, 3.0, 4.2, s.panel);
        }
        for i in 0..4 {
            m.b(q * 30.0, 6.0 + i as f32 * 14.0, 0.0, 1.6, 11.0, 15.0, s.panel);
        }
    }
    for y in [7.0, 27.0, 46.0] {
        m.b(0.0, y, 0.0, 58.0, 2.0, 20.0, wood);
        m.b(0.0, y - 1.2, -9.6, 58.0, 2.4, 1.4, wood);
    }
    // trays of green stuff, tilted to be seen
    for (i, x) in [-21.0, -7.0, 7.0, 21.0].into_iter().enumerate() {
        let t = ["fruit_green", "fruit_red", "fruit_orange", "fruit_purple", "veg_leaf", "fruit_yellow"][(s.h(i as i64) * 6.0) as usize % 6];
        m.r(x, 12.0, -1.0, 13.0, 4.4, 17.0, [-12.0, 0.0, 0.0], "crate", W);
        if f > 0.1 {
            for k in 0..9 {
                m.r(x - 3.9 + (k % 3) as f32 * 3.9, 14.8 + (k / 3) as f32 * 0.9, -5.6 + (k / 3) as f32 * 4.6, 3.6, 3.4, 3.6, [0.0, k as f32 * 21.0, 0.0], t, W);
            }
        }
    }
    // tins and jars
    for i in 0..9 {
        let x = -25.0 + i as f32 * 6.2;
        if i < 5 {
            m.drum(x, 29.0, -3.0, 2.4, 6.0, "tin", "tin", W);
            m.t(x, 30.0, -5.5, 3.0, 4.0, 0.3, "label", [hx(0xC84030), hx(0x3E8050), hx(0xD8A030)][i % 3]);
            if s.h(20 + i as i64) > 0.4 {
                m.drum(x, 35.0, -3.0, 2.4, 6.0, "tin", "tin", W);
                m.t(x, 36.0, -5.5, 3.0, 4.0, 0.3, "label", [hx(0xC84030), hx(0x3E8050), hx(0xD8A030)][(i + 1) % 3]);
            }
        } else {
            m.jar(x, 29.0, -2.0, 5.0, 8.0, ["beer", "fruit_red", "fruit_orange", "veg_leaf"][i % 4], W, "tin");
        }
    }
    m.b(-20.0, 48.0, 0.0, 15.0, 7.0, 13.0, "wicker");
    m.b(-20.0, 48.6, -6.6, 4.0, 3.0, 0.6, "steel_dark");
    m.t(-3.0, 48.0, 0.0, 12.0, 6.0, 12.0, "sackcloth", W);
    m.r(12.0, 51.0, 0.0, 7.0, 6.0, 7.0, [0.0, 24.0, 0.0], "fruit_green", W);
    m.bottle(21.0, 48.0, 0.0, 10.0, spirit(s, 30), true);
    m.bottle(26.0, 48.0, -2.0, 10.0, spirit(s, 31), true);
}

pub fn basin_row(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "gold" } else { "brushed" };
    m.b(0.0, 0.0, 1.0, 62.0, 2.4, 15.0, "steel_dark");
    m.b(0.0, 2.4, 0.6, 63.0, 20.0, 16.0, s.panel);
    m.b(0.0, 22.4, 0.0, 65.0, 3.0, 18.4, "marble");
    m.b(0.0, 25.4, 8.0, 64.0, 5.0, 1.4, "marble");
    m.across(3, 62.0, |m, i, x| {
        m.b(x, 24.8, -1.0, 14.0, 0.8, 10.0, "steel_dark");
        m.b(x, 25.5, -1.0, 11.4, 0.4, 7.6, "ceramic");
        m.b(x, 25.4, 5.6, 2.0, 5.0, 2.0, t);
        m.b(x, 30.0, 3.4, 1.6, 1.4, 5.6, t);
        m.runs(x, 30.0, 25.8, 1.4, 1.0, f < 0.5 && i == 1);
        for q in LR {
            m.b(x + q * 4.0, 25.4, 5.6, 1.4, 1.8, 1.4, t);
            m.door(x + q * 4.6, 4.0, -7.4, 8.6, 17.0, q * -2.8);
        }
    });
    m.framed(0.0, 34.0, 8.6, 60.0, 27.0, 2.0, "packed_ice", s.wood);
    for i in 0..6 {
        // light sliding over the glass
        m.r(-24.0 + i as f32 * 9.6, 47.0, 7.9, 2.6, 26.0, 0.1, [0.0, 0.0, -28.0], "packed_ice", hx(0xB8E8F0));
    }
    m.vessel(-10.4, 25.4, 2.0, 1.6, 4.0, "ceramic", s.cloth, "milk", 0.0);
    m.b(10.4, 25.4, 2.0, 3.0, 1.2, 2.2, "wax");
}

pub fn candle_stand(m: &mut M, s: &Look, f: f32) {
    let t = match s.culture { 5 => "red_lacquer", 8 => "sandstone", 4 => "steel_dark", _ => if s.tier >= 3 { "brass" } else { "rust_plate" } };
    m.b(0.0, 0.0, 0.0, 9.0, 5.0, 9.0, t);
    m.b(0.0, 5.0, 0.0, 6.4, 1.6, 6.4, t);
    let n = 3 + (s.tier >= 2) as i32;
    for i in 0..n {
        let y = 6.6 + i as f32 * 26.0 / n as f32;
        m.b(0.0, y, 0.0, 3.0, 26.0 / n as f32, 3.0, t);
        m.b(0.0, y + 1.0, 0.0, 4.0, 2.0, 4.0, if s.tier >= 3 { "gold" } else { t });
    }
    m.b(0.0, 32.6, 0.0, 8.0, 4.0, 8.0, t);
    m.b(0.0, 36.4, 0.0, 10.4, 1.4, 10.4, if s.tier >= 3 { "gold" } else { t });
    for (i, (x, z, h)) in [(-3.0, -2.6, 5.0), (2.8, -2.4, 4.0), (0.0, 0.4, 8.0), (-2.8, 3.0, 3.0), (3.0, 2.8, 6.0)].into_iter().enumerate() {
        if i < 2 + s.tier as usize {
            m.candle(x, 37.8, z, 2.8, h, f > 0.5);
        }
    }
    m.b(3.6, 34.0, -4.4, 1.2, 3.4, 0.9, "wax");
    m.b(-2.0, 33.0, -4.4, 1.0, 4.4, 0.9, "wax");
}

pub fn shrine_hanging(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 54.0, 0.0, 22.0, 1.6, 1.6, s.wood);
    for q in LR {
        m.b(q * 11.4, 53.4, 0.0, 1.4, 2.8, 2.2, s.metal);
    }
    let c = match s.culture { 4 => hx(0x8890B0), 5 => hx(0xE06A60), 8 => hx(0x70B0B0), 0 => hx(0xB0C890), _ => W };
    m.t(0.0, 5.0, 0.4, 18.0, 49.0, 0.5, "cloth_rib", hx(0x5A2A1C));
    m.pic(0.0, 30.0, 0.05, 17.4, 22.0, [0.0; 3], "hanging", c);
    m.pic(0.0, 7.0, 0.05, 17.4, 22.0, [0.0; 3], "hanging", c.scale(0.92));
    m.b(0.0, 29.0, -0.1, 18.4, 1.0, 0.7, "gold");
    m.across(7, 17.0, |m, i, x| m.t(x, 1.6 + (i % 2) as f32, 0.3, 1.4, 4.0, 0.7, "wool", hx(0xE0A22C)));
}

pub fn offering(m: &mut M, s: &Look, f: f32) {
    let t = match s.culture { 5 => "red_lacquer", 8 => "sandstone_glyph", 4 => "gothic_trim", 3 => "steel_dark", 1 => "marble", _ => s.wood };
    m.b(0.0, 0.0, 0.0, 24.0, 2.0, 12.0, t);
    for q in LR {
        m.b(q * 9.6, 2.0, 0.0, 3.0, 13.0, 9.0, t);
    }
    m.b(0.0, 15.0, 0.0, 26.0, 2.0, 13.6, t);
    m.t(0.0, 16.9, 0.0, 9.0, 0.4, 14.0, "damask", s.cloth);
    m.t(0.0, 9.0, -7.0, 9.0, 8.0, 0.6, "damask", s.cloth);
    // the custom of the country
    m.vessel(-8.0, 17.0, -1.0, 2.9, 2.4, "brass", W, match s.culture { 5 => "milk", 8 => "fruit_orange", 7 => "ore_salt", _ => "hay" }, 0.9);
    m.vessel(8.0, 17.0, -1.0, 2.9, 2.4, "brass", W, "wine", 0.8);
    m.b(-0.4, 17.3, -2.0, 6.0, 2.4, 4.0, "crust");
    for (i, x) in [-10.6, 10.6].into_iter().enumerate() {
        m.candle(x, 17.0, 4.0, 2.0, 6.0 - i as f32 * 2.0, f > 0.5);
    }
    match s.culture {
        5 => { m.b(0.0, 17.3, 4.0, 5.0, 8.0, 2.0, "red_lacquer"); m.pic(0.0, 18.2, 2.9, 3.6, 6.4, [0.0; 3], "scroll_word", W); }
        8 => { m.drum(0.0, 17.3, 4.0, 1.6, 2.0, "gold", "gold", W); m.b(0.0, 19.0, 4.0, 5.0, 5.0, 1.2, "gold"); m.r(0.0, 21.5, 4.0, 4.9, 4.9, 1.1, [0.0, 0.0, 45.0], "gold", W); }
        4 | 1 => { m.b(0.0, 17.3, 4.0, 4.0, 1.0, 3.0, "gold"); m.b(0.0, 18.3, 4.0, 1.2, 9.0, 1.2, "gold"); m.b(0.0, 23.0, 4.0, 5.4, 1.2, 1.1, "gold"); }
        3 => { m.b(0.0, 17.3, 4.0, 7.0, 7.0, 3.0, "cladding_black"); m.lit(0.0, 18.0, 2.4, 6.0, 5.6, [0.0; 3], "neon_pink", W); }
        6 => { m.drum(0.0, 17.3, 4.0, 2.4, 1.0, "steel_dark", "steel_dark", W); m.r(0.0, 21.0, 4.0, 3.4, 6.0, 3.0, [0.0, 20.0, 10.0], "crystal", W); }
        7 => { m.r(0.0, 20.0, 4.0, 7.0, 4.6, 5.0, [0.0, 20.0, 10.0], "plaster_pink", W); m.r(1.8, 21.0, 3.0, 3.0, 2.4, 3.4, [0.0, 20.0, 10.0], "bio_flesh", hx(0xFFD0C0)); }
        _ => { m.bar([0.0, 17.3, 4.0], [0.0, 23.0, 4.0], 1.6, "hay", W); m.ring(6, 1.0, |m, x, z, a| m.r(x * 1.6, 24.4, 4.0 + z * 1.6, 0.9, 5.0, 0.9, [z * 24.0, 0.0, x * -24.0 + a * 0.0], "hay", W)); m.b(0.0, 21.0, 4.0, 2.4, 1.0, 2.4, "fruit_red"); }
    }
}

pub fn aquarium(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 32.0, 16.0, 13.0, s.panel);
    m.b(0.0, 15.6, 0.0, 33.6, 1.6, 14.6, s.trim.unwrap_or(s.wood2));
    m.b(0.0, 17.2, 0.0, 30.0, 1.6, 11.0, "sand");
    m.t(0.0, 17.4, 0.0, 30.4, 17.0, 11.4, "ice", hx(0x70C0D8));
    m.b(0.0, 17.2, 0.0, 32.0, 20.0, 13.0, "glass");
    for y in [17.2, 36.4] {
        for q in LR {
            m.b(0.0, y, q * 6.4, 33.0, 1.2, 0.9, s.metal);
            m.b(q * 16.1, y + 0.02, 0.0, 0.9, 1.16, 12.0, s.metal);
        }
    }
    m.b(0.0, 37.4, 0.0, 33.0, 2.0, 14.0, s.trim.unwrap_or(s.metal));
    m.glow(0.0, 36.9, 0.0, 26.0, 0.5, 5.0, "lamp_white", hx(0xD0F0FF));
    // weed, a sunken house, whoever lives there
    for (i, (x, z)) in [(-11.0, 2.0), (-8.6, -2.0), (11.6, 1.0)].into_iter().enumerate() {
        for k in 0..4 {
            m.r(x, 20.0 + k as f32 * 2.9, z, 1.6, 3.4, 0.6, [0.0, i as f32 * 40.0, if k % 2 == 0 { 12.0 } else { -12.0 }], "veg_leaf", hx(0x80E0A0));
        }
    }
    m.b(4.0, 18.8, 1.0, 6.0, 5.0, 4.0, "field_stone");
    m.b(4.0, 18.8, -1.2, 2.2, 3.0, 0.6, "steel_dark");
    m.r(4.0, 24.6, 1.0, 4.6, 4.6, 4.2, [0.0, 0.0, 45.0], "field_stone", W);
    for i in 0..4 {
        let k = i as f32;
        let c = [hx(0xFF9A3A), hx(0xF0F0F0), hx(0x5AC8F0), hx(0xF05A5A)][(i + s.seed as usize) % 4];
        let r = 6.0 + k * 1.6;
        let y = 21.6 + k * 3.2;
        m.quick(Motion::Swim { by: r, every: 6.0 + 1.7 * k, at: k * 0.27 }, [0.0, y, 0.0], |m| {
            m.t(r, y, 0.0, 1.0, 1.7, 3.0, "plastic", c);
            m.t(r, y + 0.2, 2.0, 0.5, 1.4, 1.4, "plastic", c.scale(0.85));
            m.b(r - 0.55, y + 1.0, -0.8, 0.12, 0.4, 0.4, "steel_dark");
            m.b(r + 0.55, y + 1.0, -0.8, 0.12, 0.4, 0.4, "steel_dark");
        });
    }
    for i in 0..3 {
        m.quick(Motion::Rise { by: 13.0, every: 2.4, at: i as f32 / 3.0 }, [-3.0, 19.0, 2.0], |m| m.b(-3.0, 19.0, 2.0, 0.8, 0.8, 0.8, "glass"));
    }
}

pub fn gramophone(m: &mut M, s: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 15.0, 1.0, 15.0, s.wood);
    m.b(0.0, 1.0, 0.0, 14.0, 6.6, 14.0, s.panel);
    m.b(0.0, 7.4, 0.0, 15.0, 1.0, 15.0, s.wood2);
    m.b(7.8, 4.0, 0.0, 3.0, 0.8, 0.8, "brass");
    m.b(9.2, 2.0, 0.0, 0.8, 2.8, 0.8, "brass");
    let spin = Motion::Spin { axis: Vec3::Y, rate: if f < 0.5 { 1.3 } else { 0.0 } };
    m.quick(spin, [0.0, 8.4, -1.0], |m| {
        m.drum(0.0, 8.4, -1.0, 5.4, 0.5, "steel_dark", "steel_dark", W);
        m.mat(0.0, 9.0, -1.0, 11.0, 11.0, 0.0, "reel", W);
    });
    m.b(5.4, 8.4, 5.0, 1.6, 4.0, 1.6, "brass");
    m.bar([5.4, 11.8, 5.0], [2.0, 10.0, -1.4], 0.9, "brass", W);
    m.b(1.8, 9.0, -1.8, 1.6, 1.6, 1.6, "brushed");
    // the horn
    m.bar([5.4, 12.0, 5.0], [3.4, 19.0, 4.0], 1.5, "brass", W);
    for i in 0..5 {
        let k = i as f32;
        let r = 1.4 + k * k * 0.34;
        let (y, z) = (19.4 + k * 1.7, 3.6 - k * 2.4);
        for a in [0.0, 45.0] {
            m.r(3.0 - k * 0.7, y, z, r * 2.0, r * 2.0, 2.6 - a * 0.004, [-34.0, 14.0, a], "brass", if i % 2 == 0 { W } else { hx(0xE8C080) });
        }
    }
    m.r(0.0, 27.2, -7.2, 9.0, 9.0, 0.4, [-34.0, 14.0, 0.0], "steel_dark", W);
}

pub fn laundry_basket(m: &mut M, s: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 8.4, 9.0, "wicker", W, "wicker", 0.1);
    for q in LR {
        m.b(q * 8.6, 7.0, 0.0, 1.4, 2.4, 4.0, "rope");
    }
    if f > 0.5 {
        m.r(-2.0, 9.0, 1.0, 9.0, 4.0, 8.0, [6.0, 20.0, 5.0], "cloth", s.cloth);
        m.r(3.0, 10.0, -2.0, 8.0, 3.0, 7.0, [-8.0, -14.0, 0.0], "cloth", hx(0xE8E0D0));
        m.r(1.0, 12.0, 2.0, 7.0, 2.0, 6.0, [0.0, 34.0, -6.0], "cloth_twill", s.cloth2);
        m.r(-7.6, 6.0, -4.6, 1.0, 7.0, 3.0, [0.0, 0.0, -10.0], "ticking", W);
    }
}
pub fn mending(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 11.0, 4.6, 8.0, "wicker");
    m.b(0.0, 4.4, 0.0, 11.8, 0.9, 8.8, "wicker");
    m.t(-2.0, 4.6, 0.4, 5.6, 2.4, 6.0, "knit", s.cloth);
    m.r(3.0, 6.2, 1.6, 3.0, 2.8, 3.0, [0.0, 20.0, 0.0], "wool", hx(0xC04A4A));
    m.r(2.6, 6.0, -2.0, 2.4, 2.2, 2.4, [0.0, 50.0, 0.0], "wool", hx(0x4A7AB0));
    m.bar([-4.6, 5.6, -2.0], [2.6, 9.0, 0.6], 0.4, "brushed", W);
    m.bar([-1.6, 5.6, 2.6], [1.0, 9.4, -2.0], 0.4, "brushed", W);
    m.b(5.8, 0.0, -4.4, 0.5, 0.4, 5.0, "wool");
}
pub fn scuttle(m: &mut M, s: &Look, f: f32) {
    let t = if s.tier >= 3 { "copper" } else { "steel_dark" };
    m.b(0.0, 0.0, 0.0, 8.0, 1.4, 8.0, t);
    m.b(0.0, 1.4, 0.0, 10.0, 7.0, 10.0, t);
    m.r(0.0, 8.8, -4.6, 9.6, 3.6, 4.0, [24.0, 0.0, 0.0], t, W);
    m.b(0.0, 8.0, 1.0, 9.0, 1.0, 8.0, "steel_dark");
    if f > 0.1 {
        for i in 0..6 {
            m.r((i % 3) as f32 * 2.8 - 2.8, 9.4 + (i / 3) as f32 * 0.8, (i / 3) as f32 * 3.0 - 1.0, 2.8, 2.4, 2.6, [i as f32 * 20.0, i as f32 * 33.0, 0.0], "ore_coal", W);
        }
    }
    for q in LR {
        m.bar([q * 5.0, 7.0, 0.0], [q * 3.4, 14.0, 1.0], 0.8, "brass", W);
    }
    m.b(0.0, 13.6, 1.0, 7.0, 1.2, 1.2, "brass");
    m.bar([5.6, 1.0, 5.4], [4.6, 16.0, 6.4], 0.7, "steel_dark", W);
}
pub fn paper_basket(m: &mut M, s: &Look, f: f32) {
    let t = if matches!(s.culture, 2 | 3) { "steel_dark" } else { "wicker" };
    m.vessel(0.0, 0.0, 0.0, 4.6, 11.0, t, W, t, 0.1);
    m.drum(0.0, 10.4, 0.0, 5.0, 0.9, t, t, W);
    let n = if f > 0.5 { 4 } else { 1 };
    for i in 0..n {
        let a = i as f32 * 1.7;
        m.r(a.sin() * 1.7, 11.0 + (i % 2) as f32 * 1.4, a.cos() * 1.7, 3.2, 3.0, 3.2, [i as f32 * 31.0, i as f32 * 50.0, 14.0], "paper", W);
    }
    m.r(6.8, 1.4, -4.0, 2.8, 2.6, 2.8, [20.0, 40.0, 10.0], "paper", W);
}
pub fn hand_bell(m: &mut M, s: &Look, _: f32) {
    let t = if s.tier >= 3 { "brushed" } else { "brass" };
    m.drum(0.0, 0.4, 0.0, 2.6, 0.9, t, t, W);
    m.drum(0.0, 1.2, 0.0, 2.1, 1.6, t, t, W);
    m.drum(0.0, 2.8, 0.0, 1.5, 1.0, t, t, W);
    m.b(0.0, 0.0, 0.0, 0.9, 1.2, 0.9, "steel_dark");
    m.b(0.0, 3.8, 0.0, 0.9, 3.2, 0.9, "dark_planks");
    m.b(0.0, 5.0, 0.0, 1.3, 1.0, 1.3, "dark_planks");
    m.b(0.0, 7.0, 0.0, 1.2, 0.8, 1.2, t);
}
pub fn drip_bucket(m: &mut M, _: &Look, f: f32) {
    m.vessel(0.0, 0.0, 0.0, 4.8, 8.0, "rust_plate", W, "packed_ice", f * 0.8);
    m.r(0.0, 7.4, -5.2, 9.8, 0.6, 0.6, [0.0, 0.0, -4.0], "steel_dark", W);
    for q in LR {
        m.b(q * 4.8, 6.4, 0.0, 0.8, 1.8, 1.4, "steel_dark");
    }
    m.t(1.0, 0.0, 6.0, 9.0, 0.25, 6.0, "ice", hx(0x90A0A8));
    m.r(-7.0, 0.5, 2.0, 5.0, 0.8, 4.0, [0.0, 24.0, 0.0], "sackcloth", hx(0xB0A890));
    for i in 0..2 {
        m.quick(Motion::Fall { by: 74.0, every: 1.9, at: i as f32 * 0.5 }, [0.6, 82.0, 0.4], |m| m.t(0.6, 81.0, 0.4, 0.5, 1.4, 0.5, "ice", W));
    }
}
pub fn mousetrap(m: &mut M, _: &Look, f: f32) {
    m.b(0.0, 0.0, 0.0, 4.0, 0.7, 7.0, "birch_planks");
    m.b(0.0, 0.7, 0.6, 3.6, 0.8, 0.8, "brushed");
    m.b(0.0, 0.7, -2.0, 1.4, 0.4, 1.6, "brass");
    m.b(0.0, 1.0, -2.0, 1.0, 0.7, 0.9, "cheese");
    if f > 0.5 {
        for q in LR {
            m.b(q * 1.5, 0.75, 2.0, 0.35, 0.35, 2.8, "brushed");
        }
        m.b(0.0, 0.75, 3.2, 3.3, 0.35, 0.35, "brushed");
    } else {
        for q in LR {
            m.b(q * 1.5, 0.75, -0.9, 0.35, 0.35, 2.8, "brushed");
        }
        m.b(0.0, 0.75, -2.2, 3.3, 0.35, 0.35, "brushed");
        // it was somebody
        m.t(0.0, 1.0, -3.0, 1.8, 1.6, 3.0, "fur", hx(0x7A7068));
        m.b(0.0, 1.2, -5.8, 0.3, 0.3, 3.0, "plaster_pink");
        m.b(0.4, 0.72, -1.2, 1.6, 0.15, 1.6, "fruit_red");
    }
}
pub fn rubbish(m: &mut M, s: &Look, _: f32) {
    m.r(0.0, 1.0, 0.0, 17.0, 2.0, 13.0, [0.0, 14.0, 0.0], "coarse_dirt", W);
    m.r(-3.0, 2.8, 1.0, 9.0, 3.0, 8.0, [4.0, 30.0, 6.0], "sackcloth", hx(0xB0A890));
    m.tube([-8.0, 1.3, -4.0], [-3.4, 1.6, -5.6], 1.3, "glass_dark", "glass_dark", hx(0x5A8A5A));
    m.r(5.0, 2.4, 2.4, 4.0, 3.0, 4.0, [14.0, 40.0, 20.0], "tin", hx(0xC0A080));
    m.r(4.0, 2.6, -3.6, 6.0, 0.4, 7.0, [12.0, 50.0, 0.0], "playbill", hx(0xD0C0A0));
    m.r(8.0, 1.0, -1.0, 6.0, 1.4, 1.6, [0.0, -30.0, 6.0], "bio_bone", W);
    m.r(-7.0, 1.6, 5.6, 5.0, 1.0, 5.0, [0.0, 20.0, 12.0], "crate", W);
    m.r(0.0, 4.6, -1.0, 3.0, 1.6, 2.4, [0.0, 20.0, 10.0], "fruit_yellow", hx(0xA08840));
    m.r(2.0, 4.0, 4.6, 5.0, 2.0, 3.0, [0.0, s.h(1) * 90.0, 8.0], "leather", W);
    for i in 0..2 {
        let k = i as f32;
        m.quick(Motion::Swim { by: 4.0 + k * 1.6, every: 1.9 + 0.5 * k, at: k * 0.4 }, [0.0, 7.6 + k * 1.4, 0.0], |m| m.b(4.0 + k * 1.6, 7.6 + k * 1.4, 0.0, 0.5, 0.45, 0.8, "steel_dark"));
    }
}

// -------------------------------------------------------------------- where people come to eat

pub fn tablecloth(m: &mut M, s: &Look, _: f32) {
    let (t, c) = match s.tier { 0 => ("sackcloth", W), 1 | 2 => ("gingham", s.one(1, &[W, hx(0xB0C8FF), hx(0xC8F0B0)])), _ => ("damask", hx(0xF6F0E4)) };
    m.r(0.0, 0.16, 0.0, 21.0, 0.32, 21.0, [0.0, if s.tier <= 1 { 5.0 } else { 0.0 }, 0.0], t, c);
    if s.tier == 0 {
        m.r(5.0, 0.36, -4.0, 5.0, 0.12, 4.0, [0.0, 20.0, 0.0], "tea", W);
    }
    if s.tier >= 3 {
        for q in LR {
            m.b(q * 10.2, 0.2, 0.0, 0.7, 0.3, 21.0, "gold");
            m.b(0.0, 0.21, q * 10.2, 21.0, 0.3, 0.7, "gold");
        }
    }
}
pub fn garland(m: &mut M, s: &Look, _: f32) {
    let c = [hx(0xF0C840), hx(0xE87090), hx(0x60B0E0), hx(0x80C870), hx(0xF4F0E8)];
    for q in LR {
        m.b(q * 28.0, 9.0, 0.6, 1.0, 1.0, 1.0, "steel_dark");
    }
    for q in LR {
        m.swag([q * 28.0, 9.4, 0.0], [0.0, 8.6, 0.0], 3.4, 0.35, "rope", W);
    }
    m.b(0.0, 8.2, 0.5, 1.0, 1.0, 1.0, "steel_dark");
    for i in 0..11 {
        let x = -25.0 + i as f32 * 5.0;
        let k = (x / 28.0).abs() * 2.0 - 1.0;
        let y = 9.0 - 3.4 * (1.0 - k * k) - 2.6;
        // a star is two squares
        for a in [0.0, 45.0] {
            m.r(x, y, -0.2 - a * 0.002, 2.9, 2.9, 0.35, [0.0, 0.0, a + s.h(i) * 20.0], if s.tier >= 3 { "gold" } else { "paper" }, if s.tier >= 3 { W } else { c[i as usize % 5] });
        }
        m.b(x, y + 1.0, 0.0, 0.2, 2.4, 0.2, "rope");
    }
}
pub fn price_slate(m: &mut M, s: &Look, _: f32) {
    // what there is today, and what it costs; the last line has been rubbed out
    let frame = s.trim.unwrap_or(s.wood);
    m.b(0.0, 0.0, 0.6, 24.0, 30.0, 1.0, "deepstone");
    for q in LR {
        m.b(q * 11.4, 0.0, 0.2, 1.8, 30.0, 1.8, frame);
        m.b(0.0, if q > 0.0 { 28.4 } else { 0.0 }, 0.3, 21.0, 1.6, 1.6, frame);
        m.bar([q * 7.0, 29.6, 0.6], [0.0, 34.0, 0.8], 0.4, "rope", W);
    }
    m.b(0.0, 33.4, 1.0, 1.0, 1.0, 1.0, "steel_dark");
    m.b(0.0, 24.6, 0.0, 12.0, 1.8, 0.3, "fruit_yellow");
    m.r(-7.6, 25.4, 0.0, 1.8, 1.8, 0.3, [0.0, 0.0, 45.0], "fruit_red", W);
    m.r(7.6, 25.4, 0.0, 1.8, 1.8, 0.3, [0.0, 0.0, 45.0], "fruit_red", W);
    for i in 0..6 {
        let y = 21.0 - i as f32 * 3.0;
        let w = 7.0 + s.h(i) * 5.0;
        if i == 5 {
            m.r(-2.0, y + 0.4, 0.05, 14.0, 2.2, 0.2, [0.0, 0.0, 3.0], "chalk", hx(0x707478));
            continue;
        }
        m.b(-9.4 + w * 0.5, y, 0.0, w, 0.9, 0.3, "chalk");
        m.b(7.4, y, 0.0, 2.6 - s.h(9 + i), 0.9, 0.3, "chalk");
    }
    if s.tier <= 1 {
        m.patch(6.0, 1.0, 0.0, 9.0, 1.6, 40.0);
    }
}

/// Hours on it, and which side is out says whether they are being kept: pale for open, dark for shut.
pub fn door_board(m: &mut M, s: &Look, f: f32) {
    let open = f > 0.5;
    m.b(0.0, 16.2, 0.5, 1.0, 0.8, 1.0, "steel_dark");
    for q in LR {
        m.bar([q * 6.2, 10.4, 0.4], [0.0, 16.4, 0.4], 0.35, "rope", W);
    }
    // (the words are for whoever stands near enough to read: `marks`)
    m.b(0.0, 0.0, 0.4, 15.0, 10.6, 1.0, s.wood2);
    m.t(0.0, 0.9, 0.05, 13.2, 8.8, 0.4, "paper", if open { hx(0xE9DFC2) } else { hx(0x5A1E1C) });
}
